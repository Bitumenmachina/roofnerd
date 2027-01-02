use buildos_world::name::WORD;
use super::*;

/// What a page is measured in until its drawing has a scale.
/// A drawing's scale in words (call 88). A sheet of paper says it as a drawing does:
/// `1/4" = 1'-0"`. A picture has no paper size: it says how many of its dots make a
/// foot, and what the sheet covers on the ground.
pub(super) fn scale_words(d: &plans::Drawing, feet_per_unit: f64) -> String {
    let dots = view::num((1.0e4 / feet_per_unit).round() / 1.0e4);
    match d.scale_said() {
        Some(said) if said.starts_with("sheet covers") => format!("{dots} dots to the foot; the {said}"),
        Some(said) => said,
        None => format!("{dots} to the foot"),
    }
}

pub(super) use buildos_files::said::{lines_said, page_unit, pieces_said};

/// Each drawing in the job: its file and page, its scale, and whether the file is still
/// the one the drawing was made from. The file is read again here, so what it cannot
/// give is said again.
pub(super) fn drawings(job: &mut buildos_world::Job, path: &str) -> String {
    let folder = std::path::Path::new(path).parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(std::path::Path::new(".")).to_path_buf();
    let all: Vec<(String, String, plans::Drawing)> = {
        let mut q = job.world.query::<(&buildos_world::Node, &plans::Drawing)>();
        let mut all: Vec<(String, String, plans::Drawing)> = q.iter(&job.world).map(|(n, d)| (n.path.clone(), n.name.clone(), d.clone())).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    };
    let mut out = String::new();
    if all.is_empty() {
        let _ = writeln!(out, "No drawings: nothing is laid under the tracing.");
    }
    for (path, name, d) in all {
        let file = d.file.value.clone().unwrap_or_default();
        let _ = writeln!(out, "{} {name} [{path}]: page {} of {file}", d.status().flag(), d.page);
        match (&d.scale, d.feet_per_unit()) {
            (Some(s), Some(k)) => {
                let _ = writeln!(out, "    scale: {} between ({}, {}) and ({}, {}) on its page: {}  ({})", s.distance.value.as_ref().map(|l| units::show_length(l, &s.distance.unit)).unwrap_or_default(), view::num(s.from[0]), view::num(s.from[1]), view::num(s.to[0]), view::num(s.to[1]), scale_words(&d, k), s.distance.source);
            }
            _ => {
                let _ = writeln!(out, "    scale: none. Nothing can be traced over it until it is calibrated from one dimension.");
            }
        }
        for then in plans::stale(job, &path).unwrap_or_default() {
            if then.rescaled {
                let _ = writeln!(out, "    TRACED AT AN EARLIER SCALE ({} to the foot) and not moved: {}", view::num((1.0e4 / then.feet_per_unit).round() / 1.0e4), then.traced.join(", "));
            } else {
                let _ = writeln!(out, "    TRACED BEFORE THE SHEET WAS MOVED and not moved with it: {}", then.traced.join(", "));
            }
        }
        match std::fs::read(folder.join(&file)) {
            Err(e) => {
                let _ = writeln!(out, "    file: cannot be read ({e}). The drawing cannot be shown.");
            }
            Ok(bytes) => {
                if bytes.len() as u64 != d.bytes || buildos_plans::checksum(&bytes) != d.checksum {
                    let _ = writeln!(out, "    file: HAS CHANGED since this drawing was made from it. What was traced over it may no longer lie on it.");
                } else {
                    let _ = writeln!(out, "    file: as it was when the drawing was made");
                }
                match buildos_plans::read_with(&bytes, d.page, Some(&d.layers_off)) {
                    Err(why) => {
                        let _ = writeln!(out, "    page: cannot be read: {why}");
                    }
                    Ok(page) => {
                        let _ = writeln!(out, "    page: {}, {} by {} {}, {}", page.sort.said(), view::num(page.size[0]), view::num(page.size[1]), page_unit(page.sort), pieces_said(page.sort, page.lines.len()));
                        if (page.size[0] - d.size[0]).abs() > 0.01 || (page.size[1] - d.size[1]).abs() > 0.01 {
                            let _ = writeln!(out, "    page: IS NOT THE SIZE THIS DRAWING WAS MADE AT, {} by {}. The sheet does not fit what was traced over it; it is not shown.", view::num(d.size[0]), view::num(d.size[1]));
                        }
                        if !d.layers_off.is_empty() {
                            let _ = writeln!(out, "    layers off: {}", d.layers_off.join(", "));
                        }
                        for lost in &page.lost {
                            let _ = writeln!(out, "    not read: {lost}");
                        }
                    }
                }
            }
        }
    }
    out
}

/// `buildos roof <file> <name> --points "x,y x,y ..." --pitch <p> --eave-height <len> [--overhang <len>] [--over] --status <S> --source <where>`
/// The drawing verbs: a job started from nothing, and a building put into it a storey, a
/// type, a wall, an opening, a run and a fixture at a time. Each is one call into
/// `buildos_world::editing`, which the window calls too.
pub(super) fn draw(args: &[String]) -> Result<(), String> {
    use buildos_world::editing as ed;
    use buildos_world::Kind;
    let cmd = args[0].as_str();
    let path = args.get(1).ok_or_else(usage)?;
    // What stands before the first flag, and the flags, each given once.
    let rest = &args[2..];
    let split = rest.iter().position(|a| a.starts_with("--")).unwrap_or(rest.len());
    let (plain, flags) = rest.split_at(split);
    let mut given: Vec<(String, String)> = Vec::new();
    let mut it = flags.iter();
    while let Some(flag) = it.next() {
        if given.iter().any(|(f, _)| f == flag) {
            return Err(format!("{flag} given twice"));
        }
        let value = if flag == "--closed" || flag == "--all" || flag == "--walls" || flag == "--countertop" || flag == "--clear" || flag == "--keep" || flag == "--alone" || (flag == "--anyway" && cmd == "measure") { String::new() } else { it.next().cloned().ok_or_else(|| format!("{flag} needs a value"))? };
        given.push((flag.clone(), value));
    }
    // What is read of the job by number or by name is read before anything else (contract 533G).
    let mut plain: Vec<String> = plain.to_vec();
    // A system taken by the name of its kind is said by its own (contract 542F).
    let mut on_system = String::new();
    if cmd != "new" {
        let (mut job, _) = read(path)?;
        let system = |given: &[(String, String)]| given.iter().find(|(f, _)| f == "--system").map(|(_, v)| v.clone());
        let typed = system(&given);
        by_names(&mut job, cmd, &mut plain, &mut given)?;
        if let Some(path) = system(&given).filter(|p| Some(p) != typed.as_ref()) {
            let name = job.find(&path).and_then(|e| job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or(path);
            if typed.is_some_and(|t| t.trim().to_lowercase() != name.to_lowercase()) {
                on_system = format!("\n  in {name}");
            }
        }
    }
    let plain = plain.as_slice();
    let mut used: Vec<&str> = Vec::new();
    let mut flag = |name: &'static str| -> Option<String> {
        used.push(name);
        given.iter().find(|(f, _)| f == name).map(|(_, v)| v.clone())
    };
    let need = |what: Option<String>, name: &str, like: &str| what.ok_or_else(|| format!("{name} is required, like {like}"));
    let points = |text: &str| points_typed(text);
    let kind_of = |word: &str| match word {
        "door" => Ok(Kind::Door),
        "window" => Ok(Kind::Window),
        "opening" => Ok(Kind::Opening),
        "duct" => Ok(Kind::Duct),
        "pipe" => Ok(Kind::Pipe),
        "conduit" => Ok(Kind::Conduit),
        "cable" => Ok(Kind::Cable),
        "fixture" => Ok(Kind::Fixture),
        "equipment" => Ok(Kind::Equipment),
        "furnishing" => Ok(Kind::Furnishing),
        other => Err(format!("{other:?} is not a kind this verb takes")),
    };
    if cmd == "new" {
        let [title] = plain else { return Err(usage()) };
        if std::path::Path::new(path).exists() {
            return Err(format!("{path} is already there; a new job is not written over a file"));
        }
        // The day it was started, from the machine's clock.
        let mut job = buildos_world::Job::new(title, WORD, &buildos_world::job::now()[..10]);
        std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
        say!("wrote {path}: a new job, {title:?}, with nothing in it");
        return Ok(());
    }
    // Every other verb says how sure what it enters is, and who says so.
    let (status, source) = (flag("--status"), flag("--source"));
    // A system is named, and a thing is removed: neither is entered with a status, and a
    // flag that would be ignored is refused, as any other is.
    if matches!(cmd, "system" | "remove") && (status.is_some() || source.is_some()) {
        return Err(format!("--status and --source are not something {cmd} takes; they would be ignored\n{}", usage()));
    }
    let how = |status: &Option<String>, source: &Option<String>| -> Result<(Status, String), String> {
        let status = said::status(status.as_deref(), &said::SURE)?;
        Ok((status, source.clone().ok_or("--source is required: say where it came from")?))
    };
    let (mut job, _) = read(path)?;
    let before = matches!(cmd, "door" | "window" | "measure").then(|| (buildos_world::view::BeforeCut::of(&mut job), ed::for_another_size(&mut job)));
    // What is traced over a drawing is Assumed and says which drawing. `--on <drawing>`
    // stands in place of --status and --source, and the points given are then places on
    // the drawing's page, turned into places on the plan by its scale.
    let on = if matches!(cmd, "wall" | "door" | "window" | "opening" | "room" | "run" | "place" | "floor") { flag("--on") } else { None };
    let traced = match &on {
        None => None,
        Some(d) => {
            if status.is_some() || source.is_some() {
                return Err("with --on, what is drawn is Assumed and its source is the drawing: --status and --source are not given".into());
            }
            let source = plans::traced_from(&mut job, d)?;
            let drawing = job.find(d).and_then(|e| job.world.get::<plans::Drawing>(e).cloned()).ok_or_else(|| format!("{d} is not a drawing"))?;
            // A drawing is a plan of one storey: what is traced over it is on that storey.
            let its = plans::storey_of(&mut job, d)?;
            let onto = match (cmd, plain.first()) {
                ("door" | "window" | "opening", Some(wall)) => job.find(wall).and_then(|e| job.world.get::<buildos_world::Node>(e).and_then(|n| n.parent.clone())),
                (_, Some(storey)) => Some(storey.to_string()),
                _ => None,
            };
            if let Some(onto) = onto.filter(|s| *s != its) {
                return Err(format!("{d} is a plan of {its}, not of {onto}: what is traced over a drawing is on the level it is a plan of"));
            }
            Some((drawing, source))
        }
    };
    let how = |status: &Option<String>, source: &Option<String>| -> Result<(Status, String), String> {
        match &traced {
            Some((_, source)) => Ok((Status::Assumed, source.clone())),
            None => how(status, source),
        }
    };
    let points = |text: &str| -> Result<Vec<[f64; 2]>, String> {
        let pts = points(text)?;
        match &traced {
            None => Ok(pts),
            Some((drawing, _)) => pts.into_iter().map(|p| drawing.to_plan(p).map(|q| q.map(|x| (x * 1.0e4).round() / 1.0e4 + 0.0)).ok_or_else(|| "the drawing's scale does not work out".to_string())).collect(),
        }
    };
    let said: String = match (cmd, plain) {
        ("drawing", [storey, name]) => {
            let (status, source) = how(&status, &source)?;
            let given = need(flag("--file"), "--file", "plans.pdf")?;
            let page = match flag("--page") {
                None => 1,
                Some(p) => p.parse::<usize>().map_err(|_| format!("--page {p:?} is not a page number"))?,
            };
            buildos_files::bring::plan(&mut job, path, storey, name, &given, page, status, &source)?
        }
        ("calibrate", [drawing]) => {
            let (status, source) = how(&status, &source)?;
            let one = |name: &'static str, text: Option<String>| -> Result<[f64; 2], String> {
                match points(&need(text, name, "\"126,90\" (a place on the page)")?)?.as_slice() {
                    [p] => Ok(*p),
                    _ => Err(format!("{name} is one point, x,y on the page")),
                }
            };
            let (from, to) = (one("--from", flag("--from"))?, one("--to", flag("--to"))?);
            let distance = need(flag("--distance"), "--distance", "\"30 ft\" (the dimension between the two points)")?;
            let done = plans::calibrate(&mut job, drawing, from, to, &distance, ed::Entered { status, source: &source })?;
            let k = done.feet_per_unit;
            // The scale as a drawing writes it (call 88), from the model.
            let scale = job.find(drawing).and_then(|e| job.world.get::<plans::Drawing>(e)).map(|d| scale_words(d, k)).unwrap_or_default();
            let mut said = format!("{drawing}: {} is {} on its page: {scale}", distance.trim(), view::num(((to[0] - from[0]).hypot(to[1] - from[1]) * 1.0e4).round() / 1.0e4));
            if let Some(caution) = job.find(drawing).and_then(|e| job.world.get::<plans::Drawing>(e)).and_then(|d| d.scale_question()) {
                said.push_str(&format!("\n  caution: {caution}"));
            }
            if done.lined_up_again {
                said.push_str("\n  it was lined up, and the place it was lined up by is where it was");
            }
            if !done.left_at_earlier_scale.is_empty() {
                // Walls laid from the sheet are named in the same words (call 191 item 15); where none was, the old words stand.
                let laid = plans::laid_from(&mut job, drawing).unwrap_or_default();
                let any_laid = done.left_at_earlier_scale.iter().any(|p| laid.contains(p));
                let (how_made, again) = if any_laid { ("traced over it or laid from its sheet", "trace or lay it again") } else { ("traced over it", "trace it again") };
                said.push_str(&format!("\n  NOT MOVED: {} {how_made} at the scale it had before: {}. Each is where that scale put it: check it against the sheet, or remove it and {again}", count(done.left_at_earlier_scale.len(), "thing was", "things were"), done.left_at_earlier_scale.join(", ")));
            }
            said
        }
        ("lineup", [drawing]) => {
            let (status, source) = how(&status, &source)?;
            let one = |name: &'static str, text: Option<String>, like: &str| -> Result<[f64; 2], String> {
                match points(&need(text, name, like)?)?.as_slice() {
                    [p] => Ok(*p),
                    _ => Err(format!("{name} is one point, x,y")),
                }
            };
            let on_page = one("--page-point", flag("--page-point"), "\"126,126\" (a place on the page)")?;
            let on_plan = one("--plan-point", flag("--plan-point"), "\"0,0\" (the place on the plan it is, in feet)")?;
            let left = plans::line_up(&mut job, drawing, on_page, on_plan, ed::Entered { status, source: &source })?;
            let mut said = format!("{drawing}: ({}, {}) on its page is ({}, {}) on the plan", view::num(on_page[0]), view::num(on_page[1]), view::num(on_plan[0]), view::num(on_plan[1]));
            if !left.is_empty() {
                let laid = plans::laid_from(&mut job, drawing).unwrap_or_default();
                let how_made = if left.iter().any(|p| laid.contains(p)) { "traced over it or laid from its sheet" } else { "traced over it" };
                said.push_str(&format!("\n  NOT MOVED: {} {how_made} where it lay before: {}. The sheet has moved and {} not; check {} against it", count(left.len(), "thing was", "things were"), left.join(", "), if left.len() == 1 { "it has" } else { "they have" }, if left.len() == 1 { "it" } else { "each" }));
            }
            said
        }
        // A level; "storey" is the word this verb had before and is still taken.
        ("level" | "storey", [name]) => {
            let (status, source) = how(&status, &source)?;
            let made = ed::storey(&mut job, name, &need(flag("--elevation"), "--elevation", "\"0 ft\"")?, &need(flag("--height"), "--height", "\"9 ft\"")?, ed::Entered { status, source: &source })?;
            format!("{made}: level {name:?}")
        }
        ("type", [what, name]) => {
            let (status, source) = how(&status, &source)?;
            let how = ed::Entered { status, source: &source };
            let made = match what.as_str() {
                "wall" => ed::wall_type(&mut job, name, &need(flag("--thickness"), "--thickness", "\"6 in\"")?, how)?,
                // A footing's type says how wide footings of it are.
                // (Held as a wall type is; what is wrong with it is said as a footing's.)
                "footing" => ed::footing_type(&mut job, name, &need(flag("--width"), "--width", "\"24 in\"")?, how)?,
                "floor" => ed::floor_type(&mut job, name, &need(flag("--thickness"), "--thickness", "\"4 in\"")?, how)?,
                "door" | "window" | "opening" => {
                    let opens = flag("--operation");
                    if opens.is_some() && what != "door" {
                        return Err(format!("--operation is how a door opens: it is a door's type's, not {} {what}'s", if what == "opening" { "an" } else { "a" }));
                    }
                    let made = ed::opening_type(&mut job, name, kind_of(what)?, &need(flag("--width"), "--width", "\"3 ft\"")?, &need(flag("--height"), "--height", "\"7 ft\"")?, how)?;
                    if let Some(opens) = opens {
                        job.set(&made, "operation", Some(&opens), status, &source)?;
                    }
                    made
                }
                "duct" | "pipe" | "conduit" | "cable" => {
                    let (round, width, depth) = (flag("--round"), flag("--width"), flag("--depth"));
                    match (round, width, depth) {
                        (Some(across), None, None) => ed::segment_type(&mut job, name, kind_of(what)?, &across, None, how)?,
                        (None, Some(width), Some(depth)) => ed::segment_type(&mut job, name, kind_of(what)?, &width, Some(&depth), how)?,
                        _ => return Err("a run's type is --round \"6 in\", or --width \"12 in\" --depth \"8 in\"".into()),
                    }
                }
                "beam" | "post" | "pad" => {
                    let kind = match what.as_str() {
                        "beam" => Kind::Beam,
                        "post" => Kind::Post,
                        _ => Kind::PadFooting,
                    };
                    let (round, width, depth, weight) = (flag("--round"), flag("--width"), flag("--depth"), flag("--weight"));
                    match (round, width, depth) {
                        (Some(across), None, None) => ed::framing_type(&mut job, name, kind, &across, None, weight.as_deref(), how)?,
                        (None, Some(width), Some(depth)) => ed::framing_type(&mut job, name, kind, &width, Some(&depth), weight.as_deref(), how)?,
                        _ => return Err(format!("a {what}'s type is --width \"3 1/2 in\" --depth \"11 7/8 in\"{}", if kind == Kind::PadFooting { "" } else { ", or --round \"6 in\"" })),
                    }
                }
                other => return Err(format!("{other:?} has no type here; a type is for a wall, floor, door, window, duct, pipe, conduit, cable, beam, post or pad")),
            };
            format!("{made}: {what} type {name:?}")
        }
        ("system", [name, classification]) => {
            let made = ed::system(&mut job, name, classification)?;
            format!("{made}: system {name:?}")
        }
        ("wall", [storey, type_path]) => {
            let type_path = &ed::type_tag(&mut job, type_path, Kind::Wall)?;
            let (status, source) = how(&status, &source)?;
            let pts = points(&need(flag("--points"), "--points", "\"0,0 20,0 20,10\" (feet)")?)?;
            let (height, top, closed) = (flag("--height"), flag("--top"), flag("--closed").is_some());
            let top = match (&height, &top) {
                (Some(h), None) => ed::Top::Height(h),
                (None, Some(level)) => ed::Top::Level(level),
                _ => return Err("say how tall the walls are: --height \"9 ft\", or --top <the level their top is held to>; one of them".into()),
            };
            // Which line of the walls the points are on (call 460 point 6): the center line, unless a face is said.
            let (face, side) = (flag("--face"), flag("--side"));
            let side = match side.as_deref() {
                None => None,
                Some("left") => Some(ed::Side::Left),
                Some("right") => Some(ed::Side::Right),
                Some(other) => return Err(format!("--side is left or right, the side of the points the walls are on, not {other:?}")),
            };
            let by = match face.as_deref() {
                None | Some("center") if side.is_some() => return Err("--side goes with --face outside or --face inside: with neither, the points are the walls' center lines".into()),
                None | Some("center") => None,
                Some("outside") => Some(ed::OnFace { face: ed::Face::Outside, side }),
                Some("inside") => Some(ed::OnFace { face: ed::Face::Inside, side }),
                Some(other) => return Err(format!("--face is outside, inside or center, the line of the walls the points are on, not {other:?}")),
            };
            let laid = ed::walls_laid(&mut job, storey, type_path, &pts, closed, by, top, ed::Entered { status, source: &source })?;
            let made: Vec<String> = laid.iter().map(|w| w.path.clone()).collect();
            // After what they are priced as, which stays the line under the walls (call 363).
            let lengths: String = laid.iter().map(|w| format!("\n  {}", w.said())).collect();
            format!("{} wall{}: {}{}{lengths}", made.len(), if made.len() == 1 { "" } else { "s" }, made.join(", "), priced_said(&mut job, &made))
        }
        ("mark", [paths @ .., word]) if !paths.is_empty() => {
            let (status, source) = how(&status, &source)?;
            let what = buildos_world::components::WorkStatus::read(word).ok_or_else(|| format!("{word:?} is not what the work does to a thing; say new, existing, demolish or temporary"))?;
            let its = match (flag("--clear").is_some(), flag("--keep").is_some()) {
                (true, true) => return Err("--clear and --keep are one or the other".into()),
                (true, false) => ed::ItsLines::Clear,
                (false, true) => ed::ItsLines::Keep,
                (false, false) => ed::ItsLines::Ask,
            };
            ed::mark(&mut job, paths, what, its, ed::Entered { status, source: &source }).map_err(|why| if why.contains("Say which:") { format!("{why}: --clear takes them off, --keep leaves them priced") } else { why })?.join("\n")
        }
        ("mark", _) => return Err(format!("mark takes the things to mark and then what the work does to them, before any flag: {WORD} mark <file> wall-0004 wall-0005 existing --status Known --source \"survey\" (new, existing, demolish or temporary)")),
        ("low-slope", [name]) => {
            let (status, source) = how(&status, &source)?;
            let pts = points(&need(flag("--points"), "--points", "\"0,0 48,0 48,48 0,48\" (feet)")?)?;
            let pitch = need(flag("--pitch"), "--pitch", "1/4:12")?;
            let height = need(flag("--height"), "--height", "\"11 ft\" (how high its deck is)")?;
            let made = ed::low_slope(&mut job, name, &pts, &pitch, &height, ed::Entered { status, source: &source })?;
            // The area is said alone: what its roof is priced as is the roof's, and is not read as the area's (call 367 point 5).
            format!("{made}: a low-slope area, {name:?}, at {pitch}{}", priced_said(&mut job, std::slice::from_ref(&made)))
        }
        ("drains", [area]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"24,24\", or \"12,24 36,24\" for two (feet)")?)?;
            let at_drain = need(flag("--at-drain"), "--at-drain", "\"1/2 in\" (how thick the insulation is at a drain)")?;
            let had = job.find(area).and_then(|e| job.world.get::<buildos_world::components::Taper>(e)).and_then(|t| t.drains.value.as_ref().map(Vec::len));
            ed::drains(&mut job, area, &at, &at_drain, ed::Entered { status, source: &source })?;
            let given = job.find(area).and_then(|e| job.world.get::<buildos_world::components::Taper>(e)).and_then(|t| t.at_drain.value.as_ref().map(|l| units::show_length(l, &t.at_drain.unit))).unwrap_or_else(|| at_drain.trim().to_string());
            job.derive();
            let figure = |job: &mut buildos_world::Job, name: &str| -> String {
                let d = job.find(area).and_then(|e| job.world.get::<buildos_world::components::Measure>(e)).and_then(|m| m.0.get(name).cloned());
                match d {
                    Some(d) => match d.value {
                        Some(v) => format!("{}{} {}", d.status.flag(), view::num(v), d.unit),
                        None => format!("none ({})", d.note),
                    },
                    None => "none".to_string(),
                }
            };
            format!(
                "{area}: {}{}, the insulation {} at a drain. Its taper: thickest {}, average {}, {}; valleys {}",
                buildos_world::view::so_many(at.len(), "drain"),
                had.map(|n| format!(" in place of the {} it had", buildos_world::view::so_many(n, "drain"))).unwrap_or_default(),
                given,
                figure(&mut job, "thickest"),
                figure(&mut job, "average_thickness"),
                figure(&mut job, "board_feet"),
                figure(&mut job, "valley_length"),
            )
        }
        ("footing", [storey, type_path]) => {
            let (status, source) = how(&status, &source)?;
            let pts = points(&need(flag("--points"), "--points", "\"0,0 40,0 40,28\" (feet)")?)?;
            let depth = need(flag("--depth"), "--depth", "\"12 in\"")?;
            let made = ed::footings(&mut job, storey, type_path, &pts, flag("--closed").is_some(), &depth, ed::Entered { status, source: &source })?;
            format!("{} footing{}: {}{}", made.len(), if made.len() == 1 { "" } else { "s" }, made.join(", "), priced_said(&mut job, &made))
        }
        ("beam", [storey, type_path]) => {
            let (status, source) = how(&status, &source)?;
            let pts = points(&need(flag("--points"), "--points", "\"12,0 12,16\" (feet)")?)?;
            let top = need(flag("--top"), "--top", "\"9 ft\" (the top of the beam above the level's floor)")?;
            let made = ed::beams(&mut job, storey, type_path, &pts, &top, ed::Entered { status, source: &source })?;
            format!("{} beam{}: {}", made.len(), if made.len() == 1 { "" } else { "s" }, made.join(", "))
        }
        ("post", [storey, type_path]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"12,0\" (feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            let made = ed::post(&mut job, storey, type_path, *at, flag("--height").as_deref(), flag("--base").as_deref(), ed::Entered { status, source: &source })?;
            let said = job.find(&made).and_then(|e| job.world.get::<buildos_world::Stood>(e)).map(|c| if c.height.status == Status::Assumed && c.height.source.starts_with("stands to its level's height") { format!(": it stands to its level's height, {} (Assumed): say how tall it is with --height", c.height.value.as_ref().map(|l| units::show_length(l, &c.height.unit)).unwrap_or_default()) } else { String::new() }).unwrap_or_default();
            format!("{made}: a post{said}")
        }
        ("pad", [storey, type_path]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"12,0\" (feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            let thickness = need(flag("--thickness"), "--thickness", "\"18 in\" (how thick the pad is: nobody's default is taken)")?;
            let top = need(flag("--top"), "--top", "\"-1 ft\" (its top above the level's floor; below it, a minus height)")?;
            let made = ed::pad(&mut job, storey, type_path, *at, &thickness, &top, ed::Entered { status, source: &source })?;
            format!("{made}: a pad footing")
        }
        ("door" | "window" | "opening", [wall, type_path]) => {
            let type_path = &ed::type_tag(&mut job, type_path, kind_of(cmd)?)?;
            let (status, source) = how(&status, &source)?;
            let (offset, at) = (flag("--offset"), flag("--at"));
            let point = at.as_deref().map(points).transpose()?;
            let place = match (&offset, &point) {
                (Some(o), None) => ed::OnWall::Offset(o),
                (None, Some(p)) if p.len() == 1 => ed::OnWall::Point(p[0]),
                _ => return Err("say where along the wall its center is: --offset \"5 ft\" from the wall's first end, or --at \"5,0\" a point on the plan; one of them".into()),
            };
            let (hinge, swing) = (flag("--hinge"), flag("--swing"));
            if cmd != "door" && (hinge.is_some() || swing.is_some()) {
                return Err(format!("{} {cmd} has no hand: --hinge and --swing are a door's", if cmd == "opening" { "an" } else { "a" }));
            }
            let made = ed::opening(&mut job, wall, kind_of(cmd)?, type_path, place, &need(flag("--sill"), "--sill", "\"0 ft\" for a door, \"3 ft\" for a window")?, ed::Entered { status, source: &source });
            let made = made.map_err(|why| overlapped_named(&mut job, why))?;
            for (field, word) in [("hinge", &hinge), ("swing", &swing)] {
                if let Some(word) = word {
                    job.set(&made, field, Some(word), status, &source)?;
                }
            }
            let along = job.find(&made).and_then(|e| job.world.get::<buildos_world::Opening>(e)).and_then(|o| o.offset.feet());
            // What its offset is measured from, and from the corner a tape is hooked on where that is another (call 533).
            let whence = along.map(|ft| {
                let corner = buildos_world::building::from_outside_corner(&mut job, wall, ft).map(|c| format!("; {} from the outside corner", units::length_said(c)));
                format!(", its center {} along the wall from its first point{}", units::length_said(ft), corner.unwrap_or_default())
            });
            let whence = whence.unwrap_or_default();
            format!("{made}: {} {cmd} in {wall}{whence}{}", if cmd == "opening" { "an" } else { "a" }, priced_said(&mut job, std::slice::from_ref(&made)))
        }
        ("floor", [storey, type_path]) => {
            let (status, source) = how(&status, &source)?;
            let entered = ed::Entered { status, source: &source };
            let by_walls = given.iter().any(|(f, _)| f == "--walls");
            let made = match (by_walls, flag("--points")) {
                (true, None) => {
                    let _ = flag("--walls");
                    let at = match flag("--at").map(|t| points(&t)).transpose()?.as_deref() {
                        None => None,
                        Some([p]) => Some(*p),
                        Some(_) => return Err("--at is one point, x,y in feet".into()),
                    };
                    let open = flag("--open").map(|t| points(&t)).transpose()?.unwrap_or_default();
                    let edge = flag("--edge");
                    ed::floor(&mut job, storey, type_path, ed::FloorBy::WallsAs(ed::ByWalls { at, open: &open, edge: edge.as_deref() }), entered).map_err(|why| if why.contains("a courtyard inside") || why.contains("courtyards inside") { format!("{why}. To leave one open: --open \"x,y\", a point in it") } else { why })?
                }
                (false, Some(text)) => ed::floor(&mut job, storey, type_path, ed::FloorBy::Points(&points(&text)?), entered)?,
                _ => return Err("a floor is given by --walls (the outline its level's walls enclose) or by --points \"0,0 30,0 30,20 0,20\" (its corners, in feet): one of the two".into()),
            };
            let mut out = format!("{}: a floor on {storey}, {}{}", made.path, made.said, priced_said(&mut job, std::slice::from_ref(&made.path)));
            for note in made.notes {
                out.push_str(&format!("\n  NOTE: {note}"));
            }
            for p in made.others {
                out.push_str(&format!("\n  to lay the one round {0},{1}: --walls --at \"{0},{1}\"", view::num((p[0] * 10.0).round() / 10.0), view::num((p[1] * 10.0).round() / 10.0)));
            }
            out
        }
        ("room", [storey, name]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"6,8\" (a point inside it, in feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            let made = ed::room(&mut job, storey, name, *at, ed::Entered { status, source: &source })?;
            format!("{made}: room {name:?}{}", priced_said(&mut job, std::slice::from_ref(&made)))
        }
        ("room-line", [storey]) => {
            let (status, source) = how(&status, &source)?;
            let pts = points(&need(flag("--points"), "--points", "\"24,0 24,16\" (feet)")?)?;
            let made = ed::room_lines(&mut job, storey, &pts, ed::Entered { status, source: &source })?;
            let mut said = format!("{} room divider{}: {}", made.len(), if made.len() == 1 { "" } else { "s" }, made.join(", "));
            for note in ed::room_lines_unreached_said(&mut job, &made).into_iter().chain(ed::room_lines_part_said(&mut job, &made)) {
                said.push_str(&format!("\n  {note}"));
            }
            said
        }
        ("run", [storey, what, type_path]) => {
            let type_path = &ed::type_tag(&mut job, type_path, kind_of(what)?)?;
            let (status, source) = how(&status, &source)?;
            let pts = points(&need(flag("--points"), "--points", "\"2,2 14,2 14,7\" (feet)")?)?;
            // A riser: one piece standing upright at one point, from its height up to --rises-to.
            if let Some(to) = flag("--rises-to") {
                let [at] = pts.as_slice() else { return Err("a riser stands at one point: --points \"6,5\"".into()) };
                let height = need(flag("--height"), "--height", "\"6 ft\" above the level's floor, where the riser starts")?;
                let made = ed::riser(&mut job, storey, kind_of(what)?, type_path, *at, &height, &to, flag("--system").as_deref(), ed::Entered { status, source: &source })?;
                format!("1 upright piece: {made}")
            } else {
            let made = ed::runs(&mut job, storey, kind_of(what)?, type_path, &pts, &need(flag("--height"), "--height", "\"8 ft\" above the level's floor")?, flag("--system").as_deref(), ed::Entered { status, source: &source })?;
            format!("{} straight piece{}: {}", made.len(), if made.len() == 1 { "" } else { "s" }, made.join(", "))
            }
        }
        // One of an item (made from a maker's sheet): its size is the item's.
        ("place", [storey, item]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"14,7\" (feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            // What is set and is no item of the job is not "not in the job": it is said for what it is (contract 533G).
            if job.find(item).is_none() {
                let wanted = buildos_world::check::plain_name(item);
                let stem = |n: &str| buildos_world::check::plain_name(n.trim_end_matches(|c: char| c.is_ascii_digit()).trim());
                let mut q = job.world.query::<(&buildos_world::Node, &Kind, Option<&buildos_world::Item>)>();
                let items = q.iter(&job.world).any(|(n, _, it)| it.is_some() && buildos_world::check::plain_name(&n.name) == wanted);
                let mut set: Vec<String> = q.iter(&job.world).filter(|(n, k, _)| matches!(k, Kind::Fixture | Kind::Equipment | Kind::Furnishing) && (buildos_world::check::plain_name(&n.name) == wanted || stem(&n.name) == wanted)).map(|(n, _, _)| n.path.clone()).collect();
                set.sort();
                if let (false, Some(one)) = (items, set.first()) {
                    return Err(format!("No item is called {item:?}; {} set: `copy {path} {one} --by \"3 ft east\"` puts one more, with its line items", if set.len() == 1 { "1 such thing is".to_string() } else { format!("{} such things are", set.len()) }));
                }
            }
            let (made, notes) = ed::place_item_said(&mut job, storey, item, *at, &flag("--offset").unwrap_or_default(), ed::Entered { status, source: &source })?;
            if let Some(system) = flag("--system") {
                let on = Val { value: Some(system), unit: String::new(), status, source: source.clone() };
                let kind = job.kind(&made).unwrap_or(Kind::Fixture);
                let on = buildos_world::building::InSystem(on);
                buildos_world::building::check_in_system(&made, kind, &on)?;
                job.put(&made, on)?;
            }
            let size = job.find(&made).and_then(|e| job.world.get::<buildos_world::Placed>(e)).map(|p| match p.size_ft() {
                Some([w, d, h]) => format!("{} wide, {} deep, {} high{}", units::feet_as_ft_in(w, 16), units::feet_as_ft_in(d, 16), units::feet_as_ft_in(h, 16), if p.size.status == Status::Known { "" } else { " (as its sheet says; not yet checked)" }),
                None => format!("no size yet, so it has no shape and is not tested for clashes: {}", p.size.source),
            });
            // The assembly its item is priced as, which it took (call 196).
            let priced = job.find(&made).and_then(|e| job.world.get::<buildos_world::components::Condition>(e)).and_then(|c| c.0.value.clone()).map(|a| format!("; priced as {a:?}")).unwrap_or_default();
            let notes: String = notes.iter().map(|n| format!("; {n}")).collect();
            let money = placed_price_said(&mut job, &made);
            let no_system = no_system_said(&mut job, &made);
            format!("{made}: one of {item}{}{priced}{money}{notes}{no_system}", size.map(|s| format!(", {s}")).unwrap_or_default())
        }
        // A run of cabinet boxes along the face a wall has on a room's side, by their codes (call 155).
        ("cabinets", [storey, wall]) => {
            let (status, source) = how(&status, &source)?;
            let room = need(flag("--in"), "--in", "room-1 (the room the boxes stand in)")?;
            let from = need(flag("--from"), "--from", "\"1 ft\" (how far along the wall from its first end the run starts)")?;
            let codes = need(flag("--boxes"), "--boxes", "\"B18 SB36 B24\" (the boxes' codes, in order along the wall)")?;
            let codes: Vec<String> = ed::box_list(&codes)?;
            let top = flag("--countertop").is_some();
            let made = ed::cabinets(&mut job, storey, wall, &room, &from, &codes, top, ed::Entered { status, source: &source })?;
            let mut out = format!(
                "set {} along {wall} in {room}: a run of {} ft, from {} ft to {} ft along the wall; {} ft left to the corner",
                if made.boxes.len() == 1 { "1 box".to_string() } else { format!("{} boxes", made.boxes.len()) },
                view::num(made.run),
                view::num(made.from),
                view::num(made.from + made.run),
                view::num(made.left)
            );
            for (path, code, at, width) in &made.boxes {
                let division = job.find(path).and_then(|e| job.world.get::<buildos_world::components::Cost>(e)).and_then(|c| c.lines.first().and_then(|l| l.division)).map(|d| d.number()).unwrap_or(12);
                out.push_str(&format!("\n  {path}: {code}, {} wide, middle at {}, {}{}; one line, {code}, 1 EA, Division {division}, no price", units::feet_as_ft_in(*width, 16), view::num(at[0]), view::num(at[1]), made.hung.map(|up| format!(", hung {} up", units::feet_as_ft_in(up, 16))).unwrap_or_default()));
            }
            if let Some((path, at)) = &made.countertop {
                let mut figure = |name: &str| job.find(path).and_then(|e| job.world.get::<buildos_world::components::Measure>(e)).and_then(|m| m.0.get(name).and_then(|d| d.worked()));
                let (long, area) = (figure("width"), figure("plan_area"));
                out.push_str(&format!(
                    "\n  {path}: countertop, {} long by 25 1/2 in deep, 34 1/2 in up, middle at {}, {}; {} SF, front edge {} LF",
                    long.map(|x| format!("{} ft", view::num(x))).unwrap_or_else(|| "unknown".into()),
                    view::num(at[0]),
                    view::num(at[1]),
                    area.map(view::num).unwrap_or_else(|| "unknown".into()),
                    long.map(view::num).unwrap_or_else(|| "unknown".into())
                ));
                out.push_str("; one line, Countertop, by its area, Division 12, no price");
                // What its area leaves out (the leg over a box that turns a corner), and
                // what is in the price twice (call 162).
                let note = job.find(path).and_then(|e| job.world.get::<buildos_world::components::Measure>(e)).and_then(|m| m.0.get("plan_area").map(|d| d.note.clone())).unwrap_or_default();
                if !note.is_empty() {
                    out.push_str(&format!("\n  {path}: {note}"));
                }
            }
            // Each box a cabinet rule made because the tool chest had not its code (call 215).
            for said in &made.made {
                out.push_str(&format!("\n  {said}"));
            }
            for lump in view::lump_lines(&mut job).into_iter().filter(|l| l.room == room) {
                out.push_str(&format!("\n  ! {}", lump.said()));
            }
            out
        }
        ("place", [storey, what, name]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"14,7\" (feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            let size = match flag("--size") {
                None => None,
                Some(text) => match text.split(',').map(units::parse_number).collect::<Result<Vec<f64>, String>>()?.as_slice() {
                    [a, b, c] => Some([*a, *b, *c]),
                    _ => return Err("--size is along,across,up in feet, like \"2,2,6\"".into()),
                },
            };
            let made = ed::place(&mut job, storey, kind_of(what)?, name, *at, &need(flag("--offset"), "--offset", "\"0 ft\" above the level's floor")?, size, flag("--system").as_deref(), ed::Entered { status, source: &source })?;
            format!("{made}: {name:?}{}{}", placed_price_said(&mut job, &made), no_system_said(&mut job, &made))
        }
        // A thing turned (call 211 needed it at the command line; the window turns one with a key): so many degrees further,
        // counter-clockwise from east. What is joined to its connections is not moved: the reply is what the model says.
        ("turn", [element]) => {
            let (status, source) = how(&status, &source)?;
            let by: f64 = need(flag("--by"), "--by", "\"90\" (degrees counter-clockwise from east; 90 is a quarter turn)")?.trim().trim_end_matches("deg").trim().parse().map_err(|_| "--by is a number of degrees, like 90 or -45".to_string())?;
            let (now, left) = ed::turn_said(&mut job, element, by, ed::Entered { status, source: &source })?;
            // Said from 0 up to 360, as everywhere (call 213 point 7).
            format!("{element} is rotated {} degrees from east now{}", view::num(ed::turned_said(now)), left.map(|l| format!("\n  {l}")).unwrap_or_default())
        }
        ("move", [element]) => {
            let (status, source) = how(&status, &source)?;
            let (east, north) = ed::read_move(&need(flag("--by"), "--by", "\"4 ft west\", \"3 ft 6 in north and 2 ft east\", or \"3,2\" (feet east, feet north)")?)?;
            // What a wall's move does to the price is said with it (contract 542B).
            let priced = |job: &mut buildos_world::Job| view::estimate(job).price.value;
            let is_wall = job.kind(element) == Some(Kind::Wall);
            let before = if is_wall { priced(&mut job) } else { None };
            // A wall takes the ends that meet it with it unless moved alone (call 170).
            let moved = ed::move_wall(&mut job, element, east, north, ed::Entered { status, source: &source }, flag("--alone").is_some())?;
            let mut out = format!("{element} moved {}", ed::way_said(east, north));
            for line in moved.said() {
                out.push_str(&format!("\n  {line}"));
            }
            let after = if is_wall { priced(&mut job) } else { None };
            if before.is_some() || after.is_some() {
                out.push_str(&format!("\n  {}", buildos_world::fieldsheet::price_said((before, after))));
            }
            out
        }
        ("measure", [element, what, reading]) => {
            // What is measured is Known: that is what a measurement is. It still says who
            // measured, or with what.
            if status.is_some() {
                return Err("a measurement is Known; --status is not given. Say who measured, or with what, with --source".into());
            }
            let source = source.clone().ok_or("--source is required: say who measured it, or with what")?;
            let to = match flag("--to").as_deref() {
                None => None,
                Some("bottom") => Some(buildos_world::Justify::Bottom),
                Some("centre" | "center") => Some(buildos_world::Justify::Centre),
                Some("top") => Some(buildos_world::Justify::Top),
                Some(other) => return Err(format!("--to {other:?}: a run's height is measured to its bottom, its center or its top")),
            };
            let reading = if reading.trim().eq_ignore_ascii_case("same") { ed::Reading::Same } else { ed::Reading::Length(reading) };
            let line = flag("--line");
            // A reading over twice or under half what the job has is asked about first (call 462 part D).
            if flag("--anyway").is_none() {
                let named = if line.is_some() { what.trim().replace(' ', "_") } else { what.trim().to_string() };
                if let Some(why) = ed::far_off(&mut job, element, &named, line.as_deref(), reading, to, &source) {
                    return Err(why);
                }
            }
            let before = buildos_world::fieldsheet::Before::of(&mut job);
            // A value entered on a cost line (call 159) is named with the line.
            // The day it was taken: today, or the day said (call 462).
            let on = flag("--on").unwrap_or_else(|| buildos_world::job::now().chars().take(10).collect());
            let done = buildos_world::measured::on_day(&mut job, &on, |job| match &line {
                Some(line) => ed::measure_on_line(job, element, line, &what.trim().replace(' ', "_"), reading, &source),
                None => ed::measure(job, element, what, reading, to, &source),
            })?;
            let mut out = done.said;
            // What the price and the clashes did, as the field's sheet says it when it is brought in.
            for also in done.also.into_iter().chain(before.did_on(&mut job, element)) {
                out.push_str(&format!("\n  {also}"));
            }
            out
        }
        ("remove", [element]) => {
            let mut before = view::estimate(&mut job);
            // What is set against a wall's faces still stands when the wall goes (call 157).
            let against = ed::set_against_said(&mut job, element);
            let priced = ed::prices_that_go(&mut job, element);
            let (names, stood) = (buildos_world::copyback::names(&mut job), before.clone());
            let ed::TakenOut { gone, said: more, open, .. } = ed::take_out(&mut job, element, &mut before)?;
            // Who took it out, for the job a copy goes back to (contract 544T point 6).
            if let Some(who) = crate::copyback::who() {
                buildos_world::copyback::note_removed(&mut job, &who, &gone, None, &names, &stood);
            }
            let mut said = match view::went_with_said(&before, &mut job) {
                Some(went) => format!("removed {}\n  {went}", gone.join(", ")),
                None => format!("removed {}", gone.join(", ")),
            };
            if let Some(moved) = view::went_and_moved_said(&before, &mut job) {
                said.push_str(&format!("\n  {moved}"));
            }
            for line in open.into_iter().chain(more) {
                said.push_str(&format!("\n  {line}"));
            }
            if let Some(against) = against {
                said.push_str(&format!("\n  {against}"));
            }
            if let Some(priced) = priced {
                said.push_str(&format!("\n  {priced}"));
            }
            said
        }
        ("size", [run, size]) => {
            let (status, source) = how(&status, &source)?;
            ed::run_size(&mut job, run, size, ed::Entered { status, source: &source })?.said.join("\n  ")
        }
        ("split", [run]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"6,2\" (a point on the run, in feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            let new = ed::split(&mut job, run, *at, ed::Entered { status, source: &source })?;
            format!("{run} cut at ({}, {}); its second piece is {new}", view::num(at[0]), view::num(at[1]))
        }
        ("fitting", []) => {
            let (status, source) = how(&status, &source)?;
            if flag("--all").is_none() {
                return Err(format!("say where: {WORD} fitting <file> <level> --at \"10,2\", or --all for every joint that has none"));
            }
            let (made, passed) = ed::fit_all(&mut job, flag("--system").as_deref(), ed::Entered { status, source: &source })?;
            let mut out = format!("{} fitting{}", made.len(), if made.len() == 1 { "" } else { "s" });
            for f in &made {
                out.push_str(&format!("\n  {}: {}{}", f.path, with_article(&said::fitting(f.kind).to_lowercase()), f.cut.iter().map(|(run, new)| format!("; {run} was cut there, its second piece is {new}")).collect::<String>()));
            }
            for p in &passed {
                out.push_str(&format!("\n  passed over on {} at ({}, {}, {}): {}", p.storey, view::num(p.at[0]), view::num(p.at[1]), view::num(p.at[2]), p.why));
            }
            out
        }
        ("fitting", [storey]) => {
            let (status, source) = how(&status, &source)?;
            let at = points(&need(flag("--at"), "--at", "\"10,2\" (where the runs meet, in feet)")?)?;
            let [at] = at.as_slice() else { return Err("--at is one point, x,y in feet".into()) };
            let kind = match flag("--kind").as_deref() {
                None => None,
                Some("elbow" | "bend") => Some(buildos_world::FittingKind::Bend),
                Some("tee") => Some(buildos_world::FittingKind::Tee),
                Some("cross") => Some(buildos_world::FittingKind::Cross),
                Some("transition") => Some(buildos_world::FittingKind::Transition),
                Some("coupling") => Some(buildos_world::FittingKind::Coupling),
                Some(other) => return Err(format!("{other:?} is not a kind of fitting; there are: elbow, tee, cross, transition, coupling")),
            };
            let f = ed::fitting(&mut job, storey, *at, flag("--height").as_deref(), kind, ed::Entered { status, source: &source })?;
            format!("{}: {} at ({}, {}){}", f.path, with_article(&said::fitting(f.kind).to_lowercase()), view::num(at[0]), view::num(at[1]), f.cut.iter().map(|(run, new)| format!("; {run} was cut there, its second piece is {new}")).collect::<String>())
        }
        ("connect", [thing, run]) => {
            let (status, source) = how(&status, &source)?;
            let which = ed::connect(&mut job, thing, run, ed::Entered { status, source: &source })?;
            format!("{thing} is joined to {run} by its connection {which}")
        }
        _ => return Err(usage()),
    };
    // The floors laid by the walls this changed, each worked again from them (call 460).
    let mut said = said;
    // What a door or a window took out of the price unsaid, and what is now priced as another thickness (contract 533A).
    if let Some((before, sizes)) = &before {
        job.derive();
        said.extend(before.cut_out_said(&mut job).map(|cut| format!("\n  ! {cut}")));
        said.extend(ed::newly_for_another_size(sizes, &ed::for_another_size(&mut job)).iter().map(|now| format!("\n  ! {now}")));
    }
    for line in ed::floors_followed_said(&mut job) {
        said.push_str(&format!("\n  {line}"));
    }
    if let Some((unused, _)) = given.iter().find(|(f, _)| !used.contains(&f.as_str())) {
        return Err(format!("{unused} is not something {cmd} takes; it would be ignored\n{}", usage()));
    }
    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
    say!("{said}{on_system}");
    Ok(())
}

/// Each word of a verb that names a thing of the job, turned into its number by the one lookup (contract 533G): what
/// stands before the flags, and the flags that name a thing. The words that name something new are left as they are.
pub(crate) fn by_names(job: &mut buildos_world::Job, cmd: &str, plain: &mut [String], flags: &mut [(String, String)]) -> Result<(), String> {
    use buildos_world::editing::Wanted::{self, Any, Of, TypeOf};
    use buildos_world::Kind;
    const LEVEL: Wanted = Of(&[Kind::Storey]);
    const WALL: Wanted = Of(&[Kind::Wall]);
    const RUN: Wanted = Of(&[Kind::Duct, Kind::Pipe, Kind::Conduit, Kind::Cable]);
    // A wall's, a door's, a window's or a run's type is read by `type_tag`, which says two of one name itself.
    const TAGGED: Wanted = TypeOf(&[Kind::Wall, Kind::Door, Kind::Window, Kind::Opening, Kind::Duct, Kind::Pipe, Kind::Conduit, Kind::Cable]);
    let wanted: &[Option<Wanted>] = match (cmd, plain.len()) {
        ("drawing" | "room" | "room-line" | "fitting", _) => &[Some(LEVEL)],
        ("calibrate" | "lineup", _) => &[Some(Of(&[Kind::Drawing]))],
        ("wall", _) => &[Some(LEVEL), Some(TAGGED)],
        ("footing", _) => &[Some(LEVEL), Some(TypeOf(&[Kind::Footing]))],
        ("floor", _) => &[Some(LEVEL), Some(TypeOf(&[Kind::Floor]))],
        ("beam", _) => &[Some(LEVEL), Some(TypeOf(&[Kind::Beam]))],
        ("post", _) => &[Some(LEVEL), Some(TypeOf(&[Kind::Post]))],
        ("pad", _) => &[Some(LEVEL), Some(TypeOf(&[Kind::PadFooting]))],
        ("run", _) => &[Some(LEVEL), None, Some(TAGGED)],
        ("place", _) => &[Some(LEVEL)],
        ("cabinets", _) => &[Some(LEVEL), Some(WALL)],
        ("door" | "window" | "opening", _) => &[Some(WALL), Some(TAGGED)],
        ("drains", _) => &[Some(Of(&[Kind::LowSlopeArea]))],
        ("move" | "turn" | "measure" | "remove" | "copy" | "repeat", _) => &[Some(Any)],
        ("size" | "split", _) => &[Some(RUN)],
        ("connect", _) => &[Some(Any), Some(RUN)],
        _ => &[],
    };
    let count = plain.len();
    for (i, word) in plain.iter_mut().enumerate() {
        // `mark` takes any number of things and then what the work does to them.
        let takes = if cmd == "mark" { (i + 1 < count).then_some(Any) } else { wanted.get(i).copied().flatten() };
        let Some(takes) = takes else { continue };
        if takes != TAGGED || !buildos_world::editing::is_called(job, word) {
            *word = buildos_world::editing::thing_named(job, word, takes)?;
        }
    }
    for (flag, value) in flags.iter_mut() {
        // A flag is read only for the verbs where it names a thing: a beam's `--top` is a height, a measurement's `--on` a day.
        let takes = match (cmd, flag.as_str()) {
            ("wall", "--top") => LEVEL,
            ("run" | "place" | "fitting", "--system") => Of(&[Kind::System]),
            ("cabinets", "--in") => Of(&[Kind::Room]),
            ("wall" | "door" | "window" | "opening" | "room" | "run" | "place" | "floor", "--on") => Of(&[Kind::Drawing]),
            ("move", "--to") => WALL,
            _ => continue,
        };
        *value = buildos_world::editing::thing_named(job, value, takes)?;
    }
    Ok(())
}

/// The words of `import scan` with its `--level` given by name turned into its number (contract 533G).
pub(crate) fn scan_level_by_name(args: &[String]) -> Result<Vec<String>, String> {
    let mut args = args.to_vec();
    let at = args.iter().position(|a| a == "--level").map(|i| i + 1).filter(|i| *i < args.len());
    if let (Some(at), Some("scan"), Some(path)) = (at, args.get(1).map(String::as_str), args.get(2)) {
        let (mut job, _) = read(path)?;
        args[at] = buildos_world::editing::thing_named(&mut job, &args[at], buildos_world::editing::Wanted::Of(&[buildos_world::Kind::Storey]))?;
    }
    Ok(args)
}

/// Whether what was just set down is in the price, and from where; where it is not, why, in one line (contract 533G).
fn placed_price_said(job: &mut buildos_world::Job, made: &str) -> String {
    job.derive();
    let lines: Vec<Option<f64>> = view::estimate(job).lines.iter().filter(|l| l.path == made && !l.off).map(|l| l.amount.value).collect();
    if lines.is_empty() {
        let kind = job.kind(made);
        let name = job.find(made).and_then(|e| job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or_default();
        // One of the same name but for its number that has line items: copying it carries them.
        let stem = |n: &str| n.trim_end_matches(|c: char| c.is_ascii_digit()).trim().to_lowercase();
        let like = {
            let mut q = job.world.query::<(&buildos_world::Node, &buildos_world::Kind, &buildos_world::components::Cost)>();
            let mut like: Vec<String> = q.iter(&job.world).filter(|(n, k, c)| n.path != made && Some(**k) == kind && !c.lines.is_empty() && stem(&n.name) == stem(&name)).map(|(n, _, _)| n.path.clone()).collect();
            like.sort();
            like.into_iter().next()
        };
        return format!("; no line item, so no price{}", like.map(|p| format!(": {p} has one, and `copy` of it carries it")).unwrap_or_default());
    }
    let none = lines.iter().filter(|a| a.is_none()).count();
    if none > 0 {
        return format!("; {} of its {} with no price yet", none, view::so_many(lines.len(), "line item"));
    }
    format!("; {} in the estimate from its {}", view::money(lines.iter().flatten().sum()), view::so_many(lines.len(), "line item"))
}

/// Whose request a fixture or a device just set down with no system is on, and how to give it one (contract 538F point 2).
fn no_system_said(job: &mut buildos_world::Job, made: &str) -> String {
    use buildos_world::Kind;
    let on_one = job.find(made).is_some_and(|e| job.world.get::<buildos_world::building::InSystem>(e).is_some());
    if on_one || !matches!(job.kind(made), Some(Kind::Fixture | Kind::Equipment)) {
        return String::new();
    }
    let give = "`remove` it and `place` it with --system \"<the system's name>\"";
    match buildos_world::export::division_asked(job, made) {
        Some(d) => format!("; in no system: on the request for division {} alone. To give it one, {give}", d.number()),
        None => format!("; in no system, so on no trade's request: {give}"),
    }
}

/// What the things just drawn are priced as by their type or their kind, a line for each rule (call 363 point 5); nothing
/// where no rule is said.
fn priced_said(job: &mut buildos_world::Job, made: &[String]) -> String {
    buildos_world::editing::drawn_said(job, made).into_iter().map(|said| format!("\n  {said}")).collect()
}

pub(super) fn new_roof(args: &[String]) -> Result<(), String> {
    let [_, path, name, rest @ ..] = args else { return Err(usage()) };
    let (mut points, mut pitch, mut eave, mut overhang, mut plate, mut status, mut source) = (None, None, None, None, None, None, None);
    // Over a roof that is there, on purpose (call 542).
    let mut over = false;
    let mut it = rest.iter();
    while let Some(flag) = it.next() {
        let slot = match flag.as_str() {
            "--over" if over => return Err("--over given twice".to_string()),
            "--over" => {
                over = true;
                continue;
            }
            "--points" => &mut points,
            "--pitch" => &mut pitch,
            "--eave-height" => &mut eave,
            "--overhang" => &mut overhang,
            "--height-above-plate" => &mut plate,
            "--status" => &mut status,
            "--source" => &mut source,
            other => return Err(format!("unexpected {other:?}\n{}", usage())),
        };
        if slot.is_some() {
            return Err(format!("{flag} given twice"));
        }
        *slot = Some(it.next().cloned().ok_or_else(|| format!("{flag} needs a value"))?);
    }
    let status = said::status(status.as_deref(), &said::SURE)?;
    let source = source.ok_or("--source is required: say where the footprint came from")?;
    let mut pts = Vec::new();
    for pair in points.ok_or("--points is required: the footprint's corners in feet, like \"0,0 40,0 40,30 0,30\"")?.split_whitespace() {
        let (x, y) = pair.split_once(',').ok_or_else(|| format!("{pair:?} is not a corner; write it x,y in feet"))?;
        pts.push([units::parse_number(x)?, units::parse_number(y)?]);
    }
    let rise = units::parse_pitch(&pitch.ok_or("--pitch is required: the pitch every edge starts at, like 6:12")?)?;
    let (len, unit) = units::parse_length(&eave.ok_or("--eave-height is required, like \"10 ft\"")?)?;
    // The overhang and the height above plate are values of their own, written only where said (call 505).
    let held = |typed: &Option<String>| -> Result<Option<Val<Len>>, String> {
        typed.as_ref().map(|typed| units::parse_length(typed).map(|(len, unit)| Val { value: Some(len), unit: unit.into(), status, source: source.clone() })).transpose()
    };
    let (held_overhang, held_plate) = (held(&overhang)?, held(&plate)?);
    let (mut job, _) = read(path)?;
    // With an overhang the points are the walls' corners, as the window's Roof tool takes them, and the eave line goes out from
    // the walls; with none they are the eave line. The outline is no surer than the walls it is worked from.
    let (mut outline_status, mut outline_source, mut went_out) = (status, source.clone(), None);
    if let Some(typed) = &overhang {
        let out = units::parse_length(typed).and_then(|(len, unit)| len.feet(unit))?;
        let line = buildos_world::building::eave_line(&mut job, &pts, out)?;
        let said = line.said(typed.trim(), "typed", "the line given");
        outline_status = status.max(line.sure);
        outline_source = format!("{source}; {said}");
        went_out = Some(said);
        pts = line.points;
    }
    let footprint = Footprint {
        overhang: held_overhang,
        height_above_plate: held_plate,
        edges: pts.iter().map(|_| Val { value: Some(Rise::Pitch(rise)), unit: units::PITCH.into(), status, source: source.clone() }).collect(),
        points: Val { value: Some(pts), unit: units::FT.into(), status: outline_status, source: outline_source },
        eave_height: Val { value: Some(len), unit: unit.into(), status, source: source.clone() },
    };
    let (roof_path, report) = if over {
        solve::new_roof_over(&mut job, name, footprint)?
    } else {
        // What to do instead goes with a roof refused for the ground it is over (call 542).
        let there = buildos_world::building::roofs_there(&mut job, &footprint);
        solve::new_roof(&mut job, name, footprint).map_err(|why| match there.first().filter(|_| buildos_world::building::roofs_there_said(&there).as_ref() == Some(&why)) {
            Some(first) => {
                let on = &first.path;
                format!("{why}. Change that roof ({WORD} set {path} {on} overhang \"1 ft\", or eave_height), remove it ({WORD} remove {path} {on}), or give --over to draw one above or below it on purpose, like a dormer")
            }
            None => why,
        })?
    };
    std::fs::write(path, file::save(&mut job)).map_err(|e| format!("cannot write {path}: {e}"))?;
    say!("{roof_path} {name:?} solved from its footprint");
    if let Some(said) = went_out {
        say!("  {said}");
    }
    say_solve(&report);
    let made: Vec<String> = std::iter::once(roof_path.clone()).chain(report.added.iter().cloned()).collect();
    for said in buildos_world::editing::drawn_said(&mut job, &made) {
        say!("  {said}");
    }
    let _: Option<Len> = None;
    Ok(())
}

/// `plan-set <file> <level> <out.pdf> [--scale ..] [--paper ..] [--date ..] [--list]` (call 168).
pub(super) fn plan_set_verb(args: &[String]) -> Result<(), String> {
    let (mut plain, mut scale, mut paper, mut date, mut list) = (Vec::new(), None, None, None, false);
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--list" => list = true,
            f @ ("--scale" | "--paper" | "--date") => {
                let v = args.get(i + 1).ok_or_else(|| format!("{f} needs a value after it"))?.clone();
                let slot = match f {
                    "--scale" => &mut scale,
                    "--paper" => &mut paper,
                    _ => &mut date,
                };
                if slot.is_some() {
                    return Err(format!("{f} is given twice"));
                }
                *slot = Some(v);
                i += 1;
            }
            f if f.starts_with("--") => return Err(format!("plan-set does not take {f}\n{}", usage())),
            a => plain.push(a.to_string()),
        }
        i += 1;
    }
    let [path, level, out] = plain.as_slice() else {
        return Err(format!("plan-set takes the job's file, the level and the PDF to write\n{}", usage()));
    };
    let opts = buildos_files::write::plan_set_options(scale, paper, date)?;
    let over = buildos_files::write::plan_set_refuse(path, out)?;
    let (mut job, _) = read(path)?;
    let said = buildos_files::write::plan_set(&mut job, level, out, &opts, over, list)?;
    let _ = std::io::stdout().write_all(said.as_bytes());
    Ok(())
}

/// `page <file> [--page n] [--lines [--longer-than pt]] [--png out.png]`: what a page of a
/// PDF holds, as this program's own reader sees it.
pub(super) fn page_verb(args: &[String]) -> Result<(), String> {
    let (mut plain, mut page, mut lines, mut longer, mut png) = (Vec::new(), 1usize, false, 0.0f64, None);
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--lines" => lines = true,
            f @ ("--page" | "--longer-than" | "--png") => {
                let v = args.get(i + 1).ok_or_else(|| format!("{f} needs a value after it"))?;
                match f {
                    "--page" => page = v.parse().map_err(|_| format!("--page is a page number, not {v:?}"))?,
                    "--longer-than" => longer = units::parse_number(v)?,
                    _ => png = Some(v.clone()),
                }
                i += 1;
            }
            f if f.starts_with("--") => return Err(format!("page does not take {f}\n{}", usage())),
            a => plain.push(a.to_string()),
        }
        i += 1;
    }
    let [file] = plain.as_slice() else {
        return Err(format!("page takes one file\n{}", usage()));
    };
    let bytes = std::fs::read(file).map_err(|e| said::not_read(file, &e))?;
    if let Some(why) = buildos_plans::dxf::closed_format(&bytes, file) {
        return Err(why);
    }
    let got = buildos_plans::read(&bytes, page)?;
    if got.sort == buildos_plans::Sort::Dxf {
        say!("{file}: {}, {} by {} {}, {}", got.sort.said(), view::num(got.size[0]), view::num(got.size[1]), page_unit(got.sort), pieces_said(got.sort, got.lines.len()));
    } else {
    say!("{file}, page {page} of {}: {}, {} by {} {} ({} by {} in), {}", got.pages, got.sort.said(), view::num(got.size[0]), view::num(got.size[1]), page_unit(got.sort), view::num(got.size[0] / 72.0), view::num(got.size[1] / 72.0), lines_said(got.lines.len()));
    }
    if lines {
        for [a, b] in got.lines.iter().filter(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1]) >= longer) {
            say!("line {:.2},{:.2} to {:.2},{:.2}: {:.2} points ({:.4} in)", a[0], a[1], b[0], b[1], (b[0] - a[0]).hypot(b[1] - a[1]), (b[0] - a[0]).hypot(b[1] - a[1]) / 72.0);
        }
    }
    if let Some(out) = png {
        std::fs::write(&out, buildos_plans::png(&got.picture)?).map_err(|e| format!("cannot write {out}: {e}"))?;
        say!("wrote {out}: {} by {} dots", got.picture.width, got.picture.height);
    }
    Ok(())
}

/// A coordinate as it is typed: a plain number of feet, or a length with its unit, feet and inches as everywhere (38'-5").
fn coordinate(text: &str) -> Result<f64, String> {
    units::parse_number(text).or_else(|why| units::parse_length(text).ok().and_then(|(len, unit)| len.feet(unit).ok()).ok_or(why))
}

/// Points typed as "0,0 38'-5\",0 38'-5\",27'-9 1/2\"": parted by spaces, a piece with no comma being the rest of the one
/// before it (the half inch).
pub(crate) fn points_typed(text: &str) -> Result<Vec<[f64; 2]>, String> {
    let mut pairs: Vec<String> = Vec::new();
    for piece in text.split_whitespace() {
        match pairs.last_mut() {
            Some(last) if !piece.contains(',') && piece.contains(['/', '"']) => {
                last.push(' ');
                last.push_str(piece);
            }
            _ => pairs.push(piece.to_string()),
        }
    }
    pairs
        .iter()
        .map(|pair| {
            let (x, y) = pair.split_once(',').ok_or_else(|| format!("{pair:?} is not a point; write it x,y in feet"))?;
            Ok([coordinate(x)?, coordinate(y)?])
        })
        .collect()
}

/// "the new door overlaps door-0009", with the one it overlaps called by its name: "the new door overlaps door 1 [door-0009]".
fn overlapped_named(job: &mut buildos_world::Job, why: String) -> String {
    let Some((new, path)) = why.split_once(" overlaps ") else { return why };
    match view::elements(job).into_iter().find(|e| e.path == path) {
        Some(other) => format!("{new} overlaps {} [{path}]", other.name),
        None => why,
    }
}
