//! A maker's model that is an OBJ file or a STEP file that is not an IFC model, imported as an item (call 307, piece F1b; the design is
//! call 214's, clause by clause, for IFC). The item is made by the road an IFC maker's model takes (`editing::item`), so that it is in the
//! saved job what an item from an IFC model is: its three sizes the extent of its body, each Assumed and naming the file; maker and model
//! Unknown, "not said in the model"; no connection rows; drawn as a box of its sizes.
//!
//! A file of these kinds does not say what the thing is, so the person says it (`--as`). An OBJ file states no unit and none is given it:
//! the person says it (`--unit`) and the sizes are Assumed, their source saying the person said it; without, the three sizes are Unknown.
//! Which way is up is taken as z and said; `--up y` is for a file that stands on y. The body is read apart, under a limit (call 302).

use buildos_world::name::WORD;
use std::fmt::Write as _;
use std::path::Path;

use buildos_bodies::{read_apart_said, Body, Format, Limits, Program, Unit};
use buildos_world::units::{self, Len};
use buildos_world::value::{Status, Val};
use buildos_world::{editing as ed, Item, Job, Kind, Node};

use crate::bring::{Done, Flags};

fn round4(x: f64) -> f64 {
    (x * 1.0e4).round() / 1.0e4 + 0.0
}

/// A number as it lies in a file: no more figures than there are.
fn figure(x: f64) -> String {
    let s = format!("{:.4}", round4(x));
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// A whole number with its thousands marked; beyond a thousand million million, said as more than that.
fn whole(x: f64) -> String {
    if !(x < 1.0e15) {
        return "more than 1,000,000,000,000,000".to_string();
    }
    let digits = format!("{:.0}", x.round());
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn many(n: usize, one: &str, more: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { more })
}

/// The program that reads a body apart. The command line answers the reader's hidden verb and the window's program does not (it would open
/// another window), so the window has the command line's program beside it read; with none there it is said, and nothing is started.
fn reader() -> Result<Program, String> {
    let mut program = Program::this_one()?;
    if program.exe.file_stem().and_then(|s| s.to_str()) == Some(&format!("{WORD}-app")) {
        program.exe.set_file_name(format!("{WORD}{}", std::env::consts::EXE_SUFFIX));
        if !program.exe.is_file() {
            return Err("the part of the program that reads a model is not beside it: the file was not read".to_string());
        }
    }
    Ok(program)
}

/// Bring the file in as an item. `job_file` is the job's file as it is said, for the line that enters a size; `file` is the file.
pub fn bring_body(job: &mut Job, job_file: &str, file: &str, format: Format, flags: &Flags) -> Result<Done, String> {
    bring_body_read(job, job_file, file, format, flags, |said_unit| {
        let program = reader()?;
        read_apart_said(&program, Path::new(file), format, Limits::default(), said_unit).map_err(|why| format!("{file}: {why}"))
    })
}

/// Bring the file in as an item, its body read by `read` with the unit the person said: `bring_body` reads it apart; a test gives the body
/// a reader would give.
pub fn bring_body_read(job: &mut Job, job_file: &str, file: &str, format: Format, flags: &Flags, read: impl FnOnce(Option<Unit>) -> Result<Body, String>) -> Result<Done, String> {
    flags.only(&["--as", "--unit", "--up", "--name"])?;
    let kind = match flags.get("--as") {
        Some("equipment") => Kind::Equipment,
        Some("fixture") => Kind::Fixture,
        Some("furnishing") => Kind::Furnishing,
        Some(other) => return Err(format!("--as {other:?}: a thing of no stated kind is equipment, a fixture or a furnishing")),
        None => return Err(format!("{file}: a file of this kind does not say what the thing is. Say which with --as fixture, --as equipment or --as furnishing")),
    };
    let said_unit = match flags.get("--unit") {
        Some(word) => Some(Unit::from_word(word).ok_or_else(|| format!("--unit {word:?}: the unit is in, ft, mm, cm or m"))?),
        None => None,
    };
    let up_is_y = match flags.get("--up").map(|w| (w, w.trim().to_ascii_lowercase())) {
        Some((_, w)) if w == "y" => true,
        Some((_, w)) if w == "z" => false,
        Some((other, _)) => return Err(format!("--up {other:?}: up is z or y")),
        None => false,
    };
    let called = Path::new(file).file_name().and_then(|s| s.to_str()).unwrap_or(file).to_string();
    let name = match flags.get("--name") {
        Some(n) if n.trim().is_empty() => return Err("--name is empty: an item needs a name".to_string()),
        Some(n) => n.trim().to_string(),
        None => Path::new(file).file_stem().and_then(|s| s.to_str()).unwrap_or(file).to_string(),
    };

    let body = read(said_unit)?;

    // The unit: the file's where it states one, else the person's, else none.
    if said_unit.is_some() && (body.unit.is_some() || body.unit_unread.is_some()) {
        let stated = match (body.unit, &body.unit_unread) {
            (Some(u), _) => format!("this one states {}", u.said()),
            (None, Some(said)) => format!("the file {said}"),
            _ => String::new(),
        };
        return Err(format!("{file}: --unit is for a file that states no unit, and {stated}"));
    }
    let (unit, unit_by) = match (body.unit, said_unit) {
        (Some(u), _) => (Some(u), format!("the file states {}", u.said())),
        (None, Some(u)) => (Some(u), format!("the unit ({}) was said by the person, not by the file", u.short())),
        (None, None) => (None, String::new()),
    };
    // A body more than a job can hold, in the unit read or said, is a unit to check (call 312, N9).
    if let (Some(u), None, 0) = (unit, &body.unit_unread, body.unread) {
        let longest = body.extent().into_iter().fold(0.0_f64, f64::max);
        if longest * u.inches() > buildos_world::check::MAX_COORDINATE_FT * 12.0 {
            return Err(format!("{file}: no item was made: its body is {} {} at its longest, more than a job can hold (1,000,000 ft); check the unit", whole(longest), u.short()));
        }
    }

    // The names the tool chest has already.
    let taken: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(&Node, &Item)>();
        q.iter(&job.world).map(|(n, _)| buildos_world::check::plain_name(&n.name)).collect()
    };
    if taken.contains(&buildos_world::check::plain_name(&name)) {
        return Err(format!("{file}: no item was made\n  refused: {name}: the catalog already has an item of that name; it is left as it is"));
    }

    // The three axes of the item: across x, front to back y, up z; or, for a file that stands on y, up y and front to back z.
    let axes: [(usize, &str, &str); 3] = if up_is_y { [(0, "width", "across"), (2, "depth", "front to back"), (1, "height", "up")] } else { [(0, "width", "across"), (1, "depth", "front to back"), (2, "height", "up")] };
    let letter = |i: usize| ["x", "y", "z"][i];
    let extent = body.extent();
    let mut told = String::new();
    let mut read: Vec<(String, String, String)> = Vec::new();
    let mut unknown: Vec<(String, String)> = Vec::new();
    let mut notes: Vec<String> = Vec::new();

    // Why the sizes cannot be given, where they cannot.
    let dwg = body.dwg.clone();
    let why_not: Option<String> = if let Some(said) = &body.unit_unread {
        Some(format!("the file {said}, so its sizes are not given"))
    } else if format == Format::Dwg && body.unread > 0 {
        // A thing named and not read that could be part of the body (call 320): no size is given from part of a thing. Xrefs alone are
        // brought into the file by binding them (call 325).
        let first = body.unread_first.clone().unwrap_or_default();
        let xrefs = dwg.as_ref().map_or(0, |d| d.xrefs);
        // Damaged parts alone take the damage's advice (call 327, point 10).
        let damaged = dwg.as_ref().map_or(0, |d| d.damaged);
        Some(if xrefs == body.unread {
            format!("{first} not read: bind {} in the CAD program and save", if xrefs == 1 { "it" } else { "them" })
        } else if damaged == body.unread {
            format!("{first} not read: save it again from the program that made it")
        } else {
            format!("{first} not read: export the model as STEP or OBJ")
        })
    } else if let Some(d) = dwg.as_ref().filter(|d| d.old_meshes > 0) {
        // Call 320, decided 5: a mesh in a 2000 file read short in the trial with no word.
        Some(format!("a mesh in a DWG saved as {} is not vouched for: save it as AutoCAD 2004 or later", d.saved_as))
    } else if body.unread > 0 {
        // A line the reader does not know: a point may have been lost and every face after it read one point off (call 314, T1).
        let first = body.unread_first.clone().unwrap_or_default();
        // "the first" is said only where there are more than one (call 316, U5).
        Some(if body.unread == 1 { format!("1 line of the file was not read ({first}), so its sizes are not given") } else { format!("{} of the file were not read (the first, {first}), so its sizes are not given", many(body.unread, "line", "lines")) })
    } else if unit.is_none() {
        Some(format!("the file states no unit: its body is {} x {} x {} in the file's own numbers (x, y, z). Say the unit with --unit in, ft, mm, cm or m", figure(extent[0]), figure(extent[1]), figure(extent[2])))
    } else if body.unmeshed > 0 {
        Some(format!("{} of its {} could not be read, so the extent of its body is not to be vouched for", many(body.unmeshed.min(body.faces).max(1), "face", "faces"), many(body.faces, "face", "faces")))
    } else {
        None
    };

    let mut vals: Vec<Val<Len>> = Vec::new();
    for (i, what, how) in axes {
        match (&why_not, unit) {
            (None, Some(_)) if body.read_two_ways[i] => {
                let why = "the file's points were read two ways and do not agree".to_string();
                unknown.push((what.to_string(), why.clone()));
                vals.push(Val::unknown("in", &why));
            }
            (None, Some(u)) => {
                let v = round4(extent[i] * u.inches());
                if v <= 0.0 {
                    // A flat body keeps the two sizes it has: this one comes to nothing. A body with extent under the four places sizes are held
                    // at is not flat (call 327, point 12).
                    let why = if extent[i] > 0.0 {
                        format!("its body is under 0.0001 in in that direction (the file's {})", letter(i))
                    } else {
                        format!("its body is flat in that direction (the file's {})", letter(i))
                    };
                    unknown.push((what.to_string(), why.clone()));
                    vals.push(Val::unknown("in", &why));
                    continue;
                }
                // A STEP body is read to 0.1 mm of the thing, whatever unit the file states (call 312, N8).
                let curves = if format == Format::Step { format!("; curves read to within {} mm", figure(buildos_bodies::STEP_MESH_MM)) } else { String::new() };
                let source = format!("{called}: the extent of its body, {how} (the file's {}); {unit_by}{curves}", letter(i));
                read.push((what.to_string(), units::show_length(&Len::One(v), "in"), source.clone()));
                vals.push(Val { value: Some(Len::One(v)), unit: "in".to_string(), status: Status::Assumed, source });
            }
            (why, _) => {
                let why = why.clone().unwrap_or_default();
                unknown.push((what.to_string(), why.clone()));
                vals.push(Val::unknown("in", &why));
            }
        }
    }
    let has_shape = vals.iter().all(|v| v.value.is_some());
    let mut vals = vals.into_iter();
    let (width, depth, height) = (vals.next().unwrap(), vals.next().unwrap(), vals.next().unwrap());
    let missing = |what: &str, unknown: &mut Vec<(String, String)>| {
        unknown.push((what.to_string(), "not said in the model".to_string()));
        Val::unknown("", "not said in the model")
    };
    let maker = missing("maker", &mut unknown);
    let model = missing("model", &mut unknown);
    let item = Item { category: kind, maker, model, width, depth, height, weight: None, sheet: called.clone(), division: None, form: Some("box".to_string()), priced_as: None };
    let path = ed::item(job, &name, item).map_err(|why| format!("{file}: {why}"))?;

    // The reply.
    let stated = match (body.unit, said_unit) {
        _ if body.unit_unread.is_some() => format!("the file {}", body.unit_unread.clone().unwrap_or_default()),
        (Some(u), _) => format!("the file states {}", u.said()),
        (None, Some(u)) => format!("no unit stated; {} as you said", u.said()),
        (None, None) => "no unit stated".to_string(),
    };
    let kind_said = match &dwg {
        Some(d) => format!("{} saved as {}", format.said(), d.saved_as),
        None => format.said().to_string(),
    };
    let _ = writeln!(told, "{called}: a maker's model ({kind_said}, {stated}): 1 item made");
    let _ = writeln!(told, "{path}: {name}, {} (as you said), from {called}", kind.a());
    // Which way is up was taken, and said before the sizes it decides.
    let _ = writeln!(told, "  {}", if up_is_y {
        "taken as standing on y, as you said: across x, up y, front to back z".to_string()
    } else {
        "taken as standing on z: across x, front to back y, up z (say --up y for a file that stands on y)".to_string()
    });
    if body.solids > 1 {
        let what = match format {
            Format::Obj => "objects",
            Format::Step => "solids",
            Format::Dwg => "bodies",
        };
        // Of a DWG, the box round all of them is said only where a size is given (call 325).
        if format == Format::Dwg && read.is_empty() {
            let _ = writeln!(told, "  the file holds {} {what}", body.solids);
        } else {
            let _ = writeln!(told, "  the file holds {} {what}, and the sizes are of the box round all of them", body.solids);
        }
    }
    if !read.is_empty() {
        let _ = writeln!(told, "  read off the model, each Assumed until it is checked against the thing:");
        for (what, value, from) in &read {
            let _ = writeln!(told, "    ~ {what:<7} {value:<22} {from}");
        }
    }
    if !unknown.is_empty() {
        let _ = writeln!(told, "  not in the model, or not read, and Unknown until entered:");
        for (what, why) in &unknown {
            let _ = writeln!(told, "    ? {what:<7} {why}");
        }
    }
    if !has_shape {
        let _ = writeln!(told, "  Without all three sizes it has no shape: placed, it is not drawn solid and not tested for clashes. Enter one with: {WORD} measure {job_file} {path} <width|depth|height> \"34 in\" --source \"<where from>\"");
    }
    match format {
        Format::Obj if body.triangles == 0 && body.unread > 0 => {}
        Format::Obj => notes.push(format!("{} read", many(body.triangles, "triangle", "triangles"))),
        Format::Step => notes.push(format!("{}, {} read", many(body.solids, "solid", "solids"), many(body.faces, "face", "faces"))),
        Format::Dwg => {
            let d = dwg.clone().unwrap_or(buildos_bodies::Dwg { saved_as: String::new(), meshes: 0, blocks: 0, sheets: 0, left_out: Vec::new(), old_meshes: 0, hidden: Vec::new(), xrefs: 0, hidden_self: Vec::new(), damaged: 0 });
            let mut read_parts = Vec::new();
            if body.faces > 0 {
                read_parts.push(many(body.faces, "face", "faces"));
            }
            // A mesh not vouched for is not said read (call 327, point 9).
            if d.meshes > 0 && d.old_meshes == 0 {
                read_parts.push(many(d.meshes, "mesh", "meshes"));
            }
            let blocks = if d.blocks > 0 { format!(", in {} set in the model", many(d.blocks, "block", "blocks")) } else { String::new() };
            if !read_parts.is_empty() {
                notes.push(format!("{} read{blocks}", buildos_bodies::joined(&read_parts)));
            }
            if d.old_meshes > 0 {
                notes.push(format!("{}, not vouched for{}", many(d.meshes, "mesh", "meshes"), if read_parts.is_empty() { blocks.as_str() } else { "" }));
            }
            if !d.left_out.is_empty() {
                notes.push(format!("left out of its sizes: {}", buildos_bodies::joined(&d.left_out)));
            }
            if !d.hidden.is_empty() {
                notes.push(format!("left out, on layers not shown: {}", buildos_bodies::joined(&d.hidden)));
            }
            // Hidden in the CAD program by its own mark (call 327, point 7).
            if !d.hidden_self.is_empty() {
                notes.push(format!("left out, hidden: {}", buildos_bodies::joined(&d.hidden_self)));
            }
            if d.sheets > 0 {
                notes.push(format!("{} left out", many(d.sheets, "layout sheet", "layout sheets")));
            }
        }
    }
    if body.weighted > 0 {
        // Call 314, T4: a builder's words, not "a weight".
        notes.push(format!("{} a fourth number, which is not used", if body.weighted == 1 { "1 point has".to_string() } else { format!("{} points have", body.weighted) }));
    }
    if body.unused > 0 {
        notes.push(format!("{} no face uses {} left out of the extent", many(body.unused, "point", "points"), if body.unused == 1 { "is" } else { "are" }));
    }
    notes.push("no connection is read from this kind of file".to_string());
    if has_shape {
        notes.push("it is drawn as a box of its sizes, and the body's own shape was not kept".to_string());
    } else {
        notes.push("it is not drawn until it has sizes".to_string());
    }
    notes.push("nothing is placed".to_string());
    notes.push("its weight, its material, its price and what it is classified as are not read".to_string());
    for n in notes {
        let _ = writeln!(told, "  {n}");
    }
    Ok(Done { said: told, changed: true })
}
