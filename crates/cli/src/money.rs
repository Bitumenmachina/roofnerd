use buildos_files::party;
use buildos_world::name::WORD;
use super::*;

pub(super) fn takeoff(job: &mut buildos_world::Job) -> String {
    use buildos_world::building;
    let said = |sum: &view::Sum| match (sum.value, sum.members) {
        (_, 0) => "none".to_string(),
        (Some(x), _) => format!("{} {}", view::figure(x, if sum.unit == "EA" { 0 } else { 2 }), sum.unit),
        (None, n) => format!("no total, {} of {n} missing", sum.missing.len()),
    };
    // Where something is not new work, a line is given three ways under itself, each the
    // sum of the same figures the line sums (call 158): the line itself stays the whole,
    // as it stands. Where nothing is marked it is not given, and the line is as it was.
    let parts = |out: &mut String, by: &Option<view::WorkSplit>, noun: Option<(&str, &str)>| {
        if let Some(by) = by {
            for (label, sum) in by.parts() {
                let count = match noun {
                    Some((one, many)) if sum.members > 0 => format!("{} {}  ", sum.members, if sum.members == 1 { one } else { many }),
                    _ => String::new(),
                };
                let _ = writeln!(out, "      {label:<18}  {count}{}", said(sum));
            }
        }
    };
    let counted = |by: &[usize; 3], unit: &str| -> String {
        let one = |n: usize| if n == 0 { "none".to_string() } else { format!("{n} {unit}") };
        format!("to build {}; existing to remain {}; to demolish {}", one(by[0]), one(by[1]), one(by[2]))
    };
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n");
    let mut gone: Vec<String> = buildos_world::components::demolished(&mut job.world).into_iter().collect();
    gone.sort();
    let under = job.children();
    let clear = building::clear_sizes(job);
    // Each thing's name by its path, for a total that says what it leaves out (call 319).
    let names = building::told_apart(job);
    for s in building::storey_totals(job) {
        let _ = writeln!(out, "\n{}  ({})", s.name, s.path);
        let stands = |by: &Option<view::WorkSplit>| if by.is_some() { " as it stands" } else { "" };
        let b = &s.by_work;
        let _ = writeln!(out, "  {} walls {:<12} {}{}", s.walls.status.flag(), s.walls.members, said(&s.walls), stands(&b.walls));
        parts(&mut out, &b.walls, Some(("wall", "walls")));
        let _ = writeln!(out, "  {} wall face, gross   {}{}{}", s.wall_face.status.flag(), said(&s.wall_face), stands(&b.wall_face), if s.walls.members > 0 { format!("  ({})", building::faces_said(s.walls_read)) } else { String::new() });
        parts(&mut out, &b.wall_face, None);
        let _ = writeln!(out, "  {} wall face, net     {}{}", s.wall_net.status.flag(), said(&s.wall_net), stands(&b.wall_net));
        parts(&mut out, &b.wall_net, None);
        for (label, sum, by) in [("outside face, net", &s.wall_outside_net, &b.wall_outside_net), ("inside faces, net", &s.wall_inside_net, &b.wall_inside_net)] {
            if sum.members > 0 {
                let _ = writeln!(out, "  {} {label:<20} {}{}", sum.status.flag(), said(sum), stands(by));
                parts(&mut out, by, None);
            }
        }
        // What is coming down is counted as it stands, and said (judged 2026-11-21).
        let down: Vec<String> = gone.iter().filter(|p| p.starts_with("wall-") && under.get(&s.path).is_some_and(|c| c.values().any(|x| x == *p))).cloned().collect();
        if !down.is_empty() {
            let _ = writeln!(out, "      of the walls, {} to demolish ({}): counted above as {} stand{}", down.len(), down.join(", "), if down.len() == 1 { "it" } else { "they" }, if down.len() == 1 { "s" } else { "" });
        }
        // By the type of wall, where a level has more than one.
        if s.walls_by_type.len() > 1 {
            for t in &s.walls_by_type {
                let _ = writeln!(out, "  {}   of them {}: {}, {}; face {}; net {}, {}", t.length.status.max(t.net.status).flag(), t.name, if t.length.members == 1 { "1 wall".to_string() } else { format!("{} walls", t.length.members) }, said(&t.length), said(&t.face), said(&t.net), t.face_said());
            }
        }
        // A level's footings, where it has any: their length and the concrete in them.
        if s.footings.members > 0 {
            let _ = writeln!(out, "  {} footings {:<9} {}{}", s.footings.status.flag(), s.footings.members, said(&s.footings), stands(&b.footings));
            parts(&mut out, &b.footings, Some(("footing", "footings")));
            let _ = writeln!(out, "  {} footing concrete   {}{}", s.footing_volume.status.flag(), said(&s.footing_volume), stands(&b.footing_volume));
            parts(&mut out, &b.footing_volume, None);
        }
        // Its pad footings, posts and beams, where it has any (call 319): each from the figures the model gives each of them.
        // The pads' concrete is not added to the strip footings': it is formed in a box and priced apart. A total that leaves
        // a pad out says which, by name.
        let left_out = |sum: &view::Sum| -> String {
            if sum.missing.is_empty() || sum.members == 0 {
                return String::new();
            }
            let named: Vec<String> = sum.missing.iter().map(|p| names.get(p).map(|n| format!("{n} ({p})")).unwrap_or_else(|| p.clone())).collect();
            format!(": {}", named.join(", "))
        };
        if s.pad_volume.members > 0 {
            let _ = writeln!(out, "    pad footings {}{}{}", s.sure.pads.flag().trim(), s.pad_volume.members, if b.pads.is_some() { " as they stand" } else { "" });
            if let Some(d) = &b.pads {
                let _ = writeln!(out, "      pad footings: {}", counted(d, "EA"));
            }
            let _ = writeln!(out, "  {} pad footing concrete {}{}{}", s.pad_volume.status.flag(), said(&s.pad_volume), left_out(&s.pad_volume), stands(&b.pad_volume));
            parts(&mut out, &b.pad_volume, None);
        }
        if s.posts > 0 {
            let _ = writeln!(out, "    posts {}{}{}", s.sure.posts.flag().trim(), s.posts, if b.posts.is_some() { " as they stand" } else { "" });
            if let Some(d) = &b.posts {
                let _ = writeln!(out, "      posts: {}", counted(d, "EA"));
            }
        }
        if s.beams.members > 0 {
            let _ = writeln!(out, "  {} beams {:<12} {}{}{}", s.beams.status.flag(), s.beams.members, said(&s.beams), left_out(&s.beams), stands(&b.beams));
            parts(&mut out, &b.beams, Some(("beam", "beams")));
        }
        let _ = writeln!(out, "  {} floors {:<11} {}{}", s.floors.status.flag(), s.floors.members, said(&s.floors), stands(&b.floors));
        parts(&mut out, &b.floors, Some(("floor", "floors")));
        // Each floor laid by its walls: its area, its edge and the line of the walls they are to (call 460 point 3).
        for (name, figures) in buildos_world::editing::floors_by_walls_said(job, &s.path) {
            let _ = writeln!(out, "      {name}: {figures}");
        }
        if s.rooms.members > 0 {
            let _ = writeln!(out, "  {} rooms {:<12} {}  (the floor inside the walls)", s.rooms.status.flag(), s.rooms.members, said(&s.rooms));
            // Each room's width and depth between its walls' faces (call 505), in the order they were drawn.
            let mut here: Vec<(u64, &String, &Result<building::ClearSize, &str>)> =
                clear.iter().filter(|(p, _)| under.get(&s.path).is_some_and(|c| c.values().any(|x| x == *p))).map(|(p, c)| (p.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(u64::MAX), p, c)).collect();
            here.sort_by_key(|h| h.0);
            for (_, path, size) in here {
                let name = names.get(path).unwrap_or(path);
                let _ = match size {
                    Ok(size) => writeln!(out, "  {}   {name}: {} clear", size.status.flag(), size.said()),
                    Err(why) => writeln!(out, "      {name}: no clear size, {why}"),
                };
            }
        }
        let mut open = String::new();
        for (n, sure, word) in [(s.cased_openings, s.sure.cased_openings, "cased openings"), (s.openings, s.sure.openings, "openings")] {
            if n > 0 {
                let _ = write!(open, ", {word} {}{n}", sure.flag().trim());
            }
        }
        let _ = writeln!(out, "    doors {}{}, windows {}{}{open}{}", s.sure.doors.flag().trim(), s.doors, s.sure.windows.flag().trim(), s.windows, if b.doors.is_some() || b.windows.is_some() || b.openings.is_some() { " as they stand" } else { "" });
        if let Some(d) = &b.doors {
            let _ = writeln!(out, "      doors: {}", counted(d, "EA"));
        }
        if let Some(d) = &b.windows {
            let _ = writeln!(out, "      windows: {}", counted(d, "EA"));
        }
        if let Some(d) = &b.openings {
            let _ = writeln!(out, "      openings: {}", counted(d, "EA"));
        }
        // A wall whose face is over, a hole the BIM file gave in it not having been cut (contract 461A2).
        for (name, said) in over_said(job, &s.path) {
            let _ = writeln!(out, "    ~ {name}: {said}");
        }
        // What is set down on the level, counted by the model (call 197 point 10), in the words the sheet window uses.
        let _ = writeln!(out, "  Placed on this level:");
        for line in s.set_down.said() {
            let _ = writeln!(out, "    {line}");
        }    }
    // Each roof: its planes, surface and squares, and its lines by kind (J27A-13: a
    // roof of 12 squares was not in the takeoff, and nothing said it was left out).
    let roofs: Vec<(String, String)> = view::elements(job).into_iter().filter(|e| e.kind == buildos_world::Kind::Roof).map(|e| (e.path, e.name)).collect();
    for (path, name) in roofs {
        let t = view::roof_totals(job, &path);
        let squares = view::in_squares(&t.surface);
        let _ = writeln!(out, "\n{name}  ({path})");
        let _ = writeln!(out, "  {} roof planes {:<6} {}, {}{}", t.surface.status.flag(), t.facets, said(&t.surface), said(&squares), if t.surface_by_work.is_some() { " as it stands" } else { "" });
        parts(&mut out, &t.surface_by_work, Some(("plane", "planes")));
        match t.predominant_pitch {
            Some((pitch, status)) => {
                let _ = writeln!(out, "  {} predominant pitch  {}", status.flag(), view::pitch_said(pitch));
            }
            None => {
                let _ = writeln!(out, "  ? predominant pitch  Unknown: {}", t.pitch_note);
            }
        }
        for ((kind, sum), by) in t.lines.iter().zip(&t.lines_by_work) {
            let _ = writeln!(out, "  {} {:<8} {:<9} {}{}", sum.status.flag(), kind.said(), sum.members, said(sum), if by.is_some() { " as it stands" } else { "" });
            parts(&mut out, by, Some(("line", "lines")));
        }
    }
    for t in building::takeoff(job) {
        let what = if !t.classification.is_empty() { t.classification.as_str() } else if t.flag == Status::Unknown { "which system is not known" } else { "no system" };
        // The length is no surer than the runs it is the sum of, and is marked so.
        let pieces = |n: usize| format!("{n} straight piece{}", if n == 1 { "" } else { "s" });
        // A thing on no run has no length to be sure of: it says how many straight pieces and nothing after (call 213 point 12).
        if t.runs.members == 0 {
            let _ = writeln!(out, "\n{}{}  ({what}; {})", if t.flag == Status::Known { String::new() } else { format!("{} ", t.flag.flag()) }, t.name, pieces(t.runs.members));
        } else {
            let _ = writeln!(out, "\n{}{}  ({what}; {}, {}{}{})", if t.flag == Status::Known { String::new() } else { format!("{} ", t.flag.flag()) }, t.name, pieces(t.runs.members), t.runs.status.flag().trim_end(), said(&t.runs), if t.runs_by_work.is_some() { " as it stands" } else { "" });
        }
        parts(&mut out, &t.runs_by_work, Some(("straight piece", "straight pieces")));
        for line in &t.lines {
            let _ = writeln!(out, "  {} {:<8} {:<16} {:>2} {:<6}  {:>10}", line.size_status.max(line.length.status).flag(), capital(line.kind.said()), said::size(&line.size), line.length.members, if line.length.members == 1 { "piece" } else { "pieces" }, said(&line.length));
            parts(&mut out, &line.length_by_work, Some(("piece", "pieces")));
        }
        // Each is counted as it stands, and given three ways where one is not new work.
        let marked = |by: &[usize; 3]| by[1] + by[2] > 0;
        for ((kind, what, count, status), by) in t.fittings.iter().zip(&t.fittings_by_work) {
            let _ = writeln!(out, "  {} {:<9} {}: {count} EA{}", status.flag(), kind.map(said::fitting).unwrap_or("Fitting"), said::size(what), if marked(by) { " as it stands" } else { "" });
            if marked(by) {
                let _ = writeln!(out, "      {}", counted(by, "EA"));
            }
        }
        for ((kind, what, count, status), by) in t.placed.iter().zip(&t.placed_by_work) {
            let _ = writeln!(out, "  {} {:<9} {what}: {count} EA{}", status.flag(), capital(kind.said()), if marked(by) { " as it stands" } else { "" });
            if marked(by) {
                let _ = writeln!(out, "      {}", counted(by, "EA"));
            }
        }
        // How it hangs together: said only where there are runs to join.
        let j = &t.joined;
        if t.runs.members > 0 {
            let plural = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
            let past = j.over_connection.iter().filter(|o| o.past.is_some()).count();
            let mut over = if j.over_connection.len() == past { String::new() } else { format!("; {}", plural(j.over_connection.len() - past, "place where a run passes over a thing's connection (joined to it)", "places where a run passes over a thing's connection (joined to it)")) };
            if past > 0 {
                over.push_str(&format!("; {}", plural(past, "place where a run passes a thing's connection and does not end on it", "places where a run passes a thing's connection and does not end on it")));
            }
            let _ = writeln!(out, "    joined: {}; {}; {}{over}", plural(j.networks, "network", "networks"), plural(j.open.len(), "open end", "open ends"), plural(j.no_fitting.len(), "place where a run meets another along its length with no fitting", "places where a run meets another along its length with no fitting"));
        }
        for o in &j.open {
            let _ = writeln!(out, "      open: {} at ({}, {}, {})", o.said, view::num(o.at[0]), view::num(o.at[1]), view::num(o.at[2]));
        }
        for at in &j.no_fitting {
            let _ = writeln!(out, "      no fitting at ({}, {}, {})", view::num(at[0]), view::num(at[1]), view::num(at[2]));
        }
        for o in &j.over_connection {
            let _ = writeln!(out, "      {} at ({}, {}, {}): {}", o.said, view::num(o.at[0]), view::num(o.at[1]), view::num(o.at[2]), o.past.as_deref().unwrap_or("joined to it, with no fitting"));
        }
        for warning in &j.warnings {
            let _ = writeln!(out, "      {warning}");
        }
        for (path, why) in &j.left_out {
            let _ = writeln!(out, "    ? not checked: {path}: {why}");
        }
    }
    // What stands wrong as it is drawn, last, in the words `check` has (contract 543K).
    let wrong = building::stands_wrong(job);
    if !wrong.is_empty() {
        let _ = writeln!(out);
    }
    for (_, said) in wrong {
        let _ = writeln!(out, "! {said}");
    }
    out
}

/// The job priced both ways and the two set against each other: each element that has an
/// allowance or a cost line, then the totals, each saying what it rests on and what it
/// leaves out. Every figure is worked out in the world; this only prints them.
pub(super) fn price(job: &mut buildos_world::Job) -> String {
    let p = view::pricing(job);
    let money = view::money;
    let amount = |d: &Option<buildos_world::Derived>| match d {
        None => "none".to_string(),
        Some(d) => match d.value {
            Some(x) if d.unit == "$" => format!("{}{}", d.status.flag().trim_end(), money(x)).trim().to_string(),
            Some(x) if d.unit == "%" => format!("{}{}%", d.status.flag().trim_end(), view::figure(x, 2)).trim().to_string(),
            Some(x) => format!("{}${} per {}", d.status.flag().trim_end(), view::rate(x), d.unit.trim_start_matches("$/")).trim().to_string(),
            None => "Unknown".to_string(),
        },
    };
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n");
    if p.elements.is_empty() {
        out.push_str("\nNothing in this job has an allowance or a line item.\n");
    }
    for e in &p.elements {
        let word = view::called(job, &e.path).unwrap_or(e.kind.said());
        let _ = writeln!(out, "\n{}  [{word}]  ({})", e.name, e.path);
        if let Some((name, unit, d)) = &e.figure {
            let _ = writeln!(out, "    priced by its {}: {}", view::words(name), d.value.map(|x| format!("{}{} {unit}", d.status.flag().trim_end(), view::figure(x, 2))).unwrap_or_else(|| format!("Unknown ({})", if d.note.is_empty() { "a value it is worked out from is not known" } else { d.note.as_str() })));
        }
        // A floor its walls do not close round (call 543).
        if let Some(said) = job.find(&e.path).and_then(|f| job.world.get::<buildos_world::Floor>(f)).and_then(|f| f.last_outline_said()) {
            let _ = writeln!(out, "      ! {said}");
        }
        let rate = e.rate.as_ref().map(|r| match r.value {
            Some(x) => format!(" at {}${} per {}{}", r.status.flag().trim_end(), view::rate(x), r.unit.trim_start_matches("$/"), if e.figure.as_ref().is_some_and(|(name, ..)| name == buildos_world::building::wall_figures(true)[2]) { " of its outside net area" } else { "" }),
            None => format!(" (rate not known: {})", r.source),
        });
        let _ = writeln!(out, "    allowance   {}{}", amount(&e.allowance), rate.unwrap_or_default());
        let detail = if e.all_off { "none: every line item it has is switched off".to_string() } else { amount(&e.detail) };
        let _ = writeln!(out, "    detail      {detail}{}", e.detail_rate.as_ref().filter(|d| d.value.is_some()).map(|d| format!(", which is {}{}", amount(&Some(d.clone())), if d.formula.ends_with(buildos_world::building::wall_figures(true)[2]) { " of its outside net area" } else { "" })).unwrap_or_default());
        if let Some(d) = e.detail.as_ref().filter(|d| d.value.is_none() || !d.note.is_empty()) {
            let _ = writeln!(out, "      {} {}", if d.value.is_none() { "?" } else { "!" }, d.note);
        }
        // Which of the two is the thing's price (call 462).
        if let Some(said) = e.carry_said() {
            let _ = writeln!(out, "      ! {said}");
        }
        // A detail with a figure and no rate: the rate was refused, and says why.
        if let (Some(d), Some(r)) = (&e.detail, &e.detail_rate) {
            if d.value.is_some() && r.value.is_none() {
                let _ = writeln!(out, "      ? it is not given as a rate: {}", r.note);
            }
        }
        if let Some(d) = e.allowance.as_ref().filter(|d| d.value.is_none()) {
            let _ = writeln!(out, "      ? {}", d.note);
        }
        if let (Some(diff), Some(pct)) = (&e.difference, &e.difference_percent) {
            if let Some(x) = diff.value {
                let flag = diff.status.flag().trim_end();
                // Where some of a room's lines are not under its allowance, what is set against it is not the whole detail (call 539).
                let of = if e.beside.is_some() { "the lines under it are" } else { "the detail is" };
                if x == 0.0 {
                    let _ = writeln!(out, "    {of} {flag}the same as the allowance");
                } else {
                    let word = if x > 0.0 { "over" } else { "under" };
                    let _ = writeln!(out, "    {of} {flag}{} {word} the allowance{}", money(x.abs()), pct.value.map(|v| format!(" ({}{}%)", pct.status.flag().trim_end(), view::figure(v, 2))).unwrap_or_default());
                }
            }
        }
    }
    let none_allowed = p.elements.iter().all(|e| e.rate.is_none());
    let total = |name: &str, t: &view::MoneyTotal, what: &str| {
        let mut s = String::new();
        match t.value {
            None if name == "allowances" && none_allowed => {
                let _ = writeln!(s, "  Allowances: none.");
            }
            None => {
                let _ = writeln!(s, "  {name:<12} none: no element has {what}");
            }
            Some(x) => {
                let _ = writeln!(s, "  {name:<12} {}{} over {} element{}", t.status.flag().trim_end(), money(x), t.members, if t.members == 1 { "" } else { "s" });
                if t.assumed != 0.0 {
                    let _ = writeln!(s, "               of which {} Assumed", money(t.assumed));
                }
                if t.unknown != 0.0 {
                    let _ = writeln!(s, "               of which {} Unknown", money(t.unknown));
                }
            }
        }
        for (path, why) in &t.left_out {
            let _ = writeln!(s, "             ? left out: {path}: {why}");
        }
        s
    };
    out.push_str("\nThe job\n");
    out.push_str(&total("allowances", &p.allowance, if p.allowance_not_carried.is_empty() { "an allowance that comes to a figure" } else { "an allowance in the price" }));
    // The estimate's own total of them, and what is not in it by name (call 480 point 9).
    for (name, sum, why) in &p.allowance_not_carried {
        let _ = writeln!(out, "             ! not carried: {} on {name} ({why})", sum.as_deref().unwrap_or("Unknown"));
    }
    // What each total does not cover at all, by name: a total says what it leaves out.
    let named = |list: Vec<&view::PricedElement>| list.iter().map(|e| e.path.clone()).collect::<Vec<_>>().join(", ");
    let no_allowance: Vec<&view::PricedElement> = p.elements.iter().filter(|e| e.rate.is_none()).collect();
    if !no_allowance.is_empty() && !none_allowed {
        let _ = writeln!(out, "             ? no allowance on {} element{} with line items: {}", no_allowance.len(), if no_allowance.len() == 1 { "" } else { "s" }, named(no_allowance));
    }
    out.push_str(&total("detail", &p.detail, "a detail that is whole"));
    let no_lines: Vec<&view::PricedElement> = p.elements.iter().filter(|e| e.detail.is_none() && e.rate.is_some() && !e.all_off).collect();
    if !no_lines.is_empty() {
        let _ = writeln!(out, "             ? no line item on {} element{} with an allowance: {}", no_lines.len(), if no_lines.len() == 1 { "" } else { "s" }, named(no_lines));
    }
    match p.both {
        None => out.push_str("  like for like: no element has both an allowance and a whole detail to compare\n"),
        Some((a, d, status, n)) => {
            // Each amount carries its own flag, and the difference and the percentage the
            // worse of the two.
            let (fa, fd) = (a.1.flag().trim_end().to_string(), d.1.flag().trim_end().to_string());
            let (a, d) = (a.0, d.0);
            // The difference and the percentage are the model's (`like_for_like`).
            let (diff, percent) = p.like_for_like().unwrap_or((0.0, None));
            let flag = status.flag().trim_end();
            let said = if diff == 0.0 {
                format!("the detail is {flag}the same")
            } else {
                let pct = percent.map(|x| format!(" ({flag}{}%)", view::figure(x, 2))).unwrap_or_default();
                format!("the detail is {flag}{} {}{pct}", money(diff.abs()), if diff > 0.0 { "over" } else { "under" })
            };
            let _ = writeln!(out, "  like for like, over the {n} element{} that have both: allowances {fa}{}, detail {fd}{}: {said}", if n == 1 { "" } else { "s" }, money(a), money(d));
        }
    }
    if !p.not_priced.is_empty() {
        let n: usize = p.not_priced.iter().map(|x| x.1).sum();
        let kinds: Vec<String> = p.not_priced.iter().map(|(k, n)| k.so_many(*n)).collect();
        let _ = writeln!(out, "  {n} with no line items ({})", kinds.join(", "));
    }
    for said in p.counted_twice_said() {
        let _ = writeln!(out, "  ! {said}");
    }
    out
}

/// A word with its first letter a capital, for the head of a column or a row.
pub(super) fn capital(word: &str) -> String {
    let mut c = word.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A refusal as a builder reads it (J17A-16, J17B-21; call 465, row 28): without the machine's number for why a file could not be read,
/// and, where a thing was named that is not in the job, that it is not in this job, with what is typed for it: where what was typed
/// is the name of one thing, that thing's number.
pub(super) fn plainly(why: &str, args: &[String]) -> String {
    let mut said = why.to_string();
    while let Some(i) = said.find(" (os error ") {
        let end = said[i..].find(')').map(|j| i + j + 1).unwrap_or(said.len());
        said.replace_range(i..end, "");
    }
    if let Some(short) = not_a_figure(&said) {
        return short;
    }
    const NONE: &str = "no element ";
    if let Some(i) = said.find(NONE) {
        let typed: String = said[i + NONE.len()..].chars().take_while(|c| !c.is_whitespace() && *c != ':' && *c != ',').collect();
        said.replace_range(i..i + NONE.len(), if i == 0 { "Not in this job: " } else { "not in this job: " });
        let job = args.get(1).and_then(|file| std::fs::read_to_string(file).ok()).and_then(|text| file::load(&text).ok());
        if let (false, Some((mut job, _))) = (typed.is_empty(), job) {
            let named: Vec<String> = view::elements(&mut job).into_iter().filter(|e| e.name.eq_ignore_ascii_case(&typed)).map(|e| e.path).collect();
            let hint = match named.as_slice() {
                [one] => format!("\n  {typed:?} is the name of {one}: type {one}"),
                [] => format!("\n  `{WORD} show <file>` lists everything in the job, each with its number"),
                many => format!("\n  {} things are called {typed:?}; type the number of one: {}", many.len(), many.join(", ")),
            };
            said.push_str(&hint);
        }
    }
    said
}

/// A quantity that names what a thing has not (call 465, row 39): `No "foo area" on a wall. Try net area.` The figures named are those
/// of the thing that share a word with what was typed; where none does, all it has.
fn not_a_figure(why: &str) -> Option<String> {
    let (typed, rest) = why.split_once(", which is not a figure of this thing (")?;
    let typed = typed.rsplit_once("uses \"")?.1.strip_suffix('"')?;
    let (has, _) = rest.split_once(") and is not a value entered on the line")?;
    let Some((thing, figures)) = has.split_once(" has ").filter(|(_, f)| !f.starts_with("no figure of its own")) else {
        return Some(format!("No {typed:?} on {}: it has no figure of its own. Type a count or a measure, like 60 SF.", has.split(" has ").next().unwrap_or_default()));
    };
    let figures: Vec<&str> = figures.split(", ").collect();
    let alike: Vec<&str> = figures.iter().copied().filter(|f| f.split(' ').any(|w| typed.split(' ').any(|t| t.trim_end_matches('s').eq_ignore_ascii_case(w.trim_end_matches('s'))))).collect();
    let tries = if alike.contains(&"net area") { "net area".to_string() } else if alike.is_empty() { figures.join(", ") } else { alike.join(", ") };
    Some(format!("No {typed:?} on {thing}. Try {tries}."))
}

/// The awarded bids at the estimate's head, each in the price or beside it (call 538).
fn awards_said(est: &view::Estimate, out: &mut String) {
    for a in &est.awards {
        let _ = writeln!(out, "  ! {}", a.said());
    }
}

/// The estimate read item by item: every line of one description, one cost type, one
/// unit and one division on one row, division by division (`Estimate::by_item`; the
/// estimate window's "The estimate, by item"). The same lines and the same money as
/// `estimate`, added up; nothing is worked out here.
pub(super) fn estimate_by_item(job: &mut buildos_world::Job) -> String {
    let est = view::estimate(job);
    let money = view::money;
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n");
    awards_said(&est, &mut out);
    let items = est.by_item();
    let standing = |out: &mut String| {
        for said in est.allowances_standing.iter().chain(est.carried_rows()).chain(est.allowances_out.iter().map(|out| &out.2)) {
            let _ = writeln!(out, "  ! {said}");
        }
    };
    if items.is_empty() {
        out.push_str(if est.allowances_standing.is_empty() { "\nNothing in this job has a line item.\n" } else { "\nNo line item is in the price yet.\n" });
        standing(&mut out);
        // What is set down and has nothing priced on it is in no total, and is said so (call 196).
        if let Some(said) = view::not_priced_named_said(job) {
            let _ = writeln!(out, "  ! {said}");
        }
        // A bearing wall the work opens says what that needs, priced or not (call 167).
        for (_, said) in buildos_world::hidden::cautions(&mut job.world) {
            let _ = writeln!(out, "  ! {said}");
        }
        return out;
    }
    let on = est.lines.iter().filter(|l| l.counts()).count();
    let _ = writeln!(out, "\nTHE ESTIMATE, BY ITEM: {} from {}", view::so_many(items.len(), "item"), view::so_many(on, "line"));
    let _ = writeln!(out, "{:<50}{:<20}{:>6} {:>16} {:>14} {:>15}", "", "cost type", "places", "quantity", "unit cost", "amount");
    let total = |t: &view::MoneyTotal| match t.value {
        Some(x) => format!("{}{}", t.status.flag().trim_end(), money(x)),
        None => "Unknown".to_string(),
    };
    let mut division: Option<Option<u8>> = None;
    for it in &items {
        let d = it.division.map(|d| d.number());
        if division != Some(d) {
            division = Some(d);
            let (heading, sum) = match it.division {
                Some(d) => (format!("Division {}  {}", d.number(), d.title()), est.divisions.iter().find(|x| x.division == d).map(|x| total(&x.total)).unwrap_or_default()),
                None => ("No division".to_string(), total(&est.no_division)),
            };
            let _ = writeln!(out, "{heading:<108}{sum:>15}");
        }
        let quantity = match it.quantity_said() {
            Some(q) => format!("{}{}", it.quantity_status.flag().trim_end(), said::counted(&q, q.replace(',', "").parse().unwrap_or_default(), &it.unit)),
            None => "Unknown".to_string(),
        };
        let at = match it.unit_cost {
            Some(x) => format!("${}/{}", view::rate(x), it.unit),
            None => it.no_one_price_said(),
        };
        let class = it.class.map(buildos_world::Class::title).unwrap_or("no cost type");
        // A long name is cut and says it is cut; `buildos estimate` has it whole.
        let name: String = if it.description.chars().count() > 46 { format!("{}...", it.description.chars().take(43).collect::<String>()) } else { it.description.clone() };
        let _ = writeln!(out, "  {name:<48}{class:<20}{:>6} {quantity:>16} {at:>14} {:>15}", it.places, total(&it.amount));
    }
    let _ = writeln!(out, "{:<108}{:>15}", format!("Job cost, as `{WORD} estimate` has it (with what is carried as allowances)"), total(&est.job_cost));
    standing(&mut out);
    out
}

pub(super) fn estimate(job: &mut buildos_world::Job) -> String {
    use buildos_world::{Class, Column, Derived};
    let est = view::estimate(job);
    // On a copy sent without the price, what the builder kept back is said once, where the price stands, and not of each thing (contract
    // 538I point 4). What the party itself left with no price is still said.
    let not_sent = buildos_world::copyback::price_not_sent(job);
    let kept = |why: &str| not_sent && why.contains(buildos_world::copyback::KEPT);
    let money = view::money;
    let flagged = |d: &Derived| match d.value {
        Some(x) => format!("{}{}", d.status.flag().trim_end(), money(x)),
        None => "Unknown".to_string(),
    };
    let mut out = String::from("flags:  ~ Assumed    ? Unknown    (no mark) Known\n");
    awards_said(&est, &mut out);
    if est.lines.is_empty() && est.allowance_on.is_empty() {
        // An allowance that is not in the price is said where nothing else is either (call 480 points 2 and 11).
        let not_in = est.carried_rows().chain(est.allowances_out.iter().map(|out| &out.2)).collect::<Vec<_>>();
        out.push_str(if not_in.is_empty() { "\nNothing in this job has a line item.\n" } else { "\nNothing in this job is in the price.\n" });
        for said in not_in {
            let _ = writeln!(out, "  ! {said}");
        }
        // What is set down and has nothing priced on it is in no total, and is said so (call 196).
        if let Some(said) = view::not_priced_named_said(job) {
            let _ = writeln!(out, "  ! {said}");
        }
        // A bearing wall the work opens says what that needs, priced or not (call 167).
        for (_, said) in buildos_world::hidden::cautions(&mut job.world) {
            let _ = writeln!(out, "  ! {said}");
        }
        return out;
    }
    let _ = writeln!(out, "\n{:<58}{:>14} {:>16} {:>13} {:>13} {:>13}", "THE ESTIMATE", "priced", "at", "MATERIAL", "LABOR", "SUB, GENERAL");
    let mut last = String::new();
    // A thing priced as an assembly for another thickness (contract 533A point 2): said on each line of it.
    let other_sizes = buildos_world::editing::for_another_size(job);
    // Joists longer than lumber comes, said on their line; and two things of one name told apart by their level (contract 543K).
    let long_joists = buildos_world::export::joists_over_longest(job, &est);
    let apart = buildos_world::building::told_apart(job);
    // The lines the marks of a marked-up PDF made stand under the file's name (call 227 point 4).
    let from_marks: std::collections::HashMap<String, (String, usize)> = buildos_world::marks::lines_from_marks(job).into_iter().map(|(d, _, s)| (d, (s.file, s.page))).collect();
    let mut last_marks: Option<(String, usize)> = None;
    // What the field found to be another thing and is at the price of what it was (contract 542E).
    let still_priced = buildos_world::found_other::still_priced(job, &est);
    for l in &est.lines {
        if l.path != last {
            // The job itself is "the job", as the workbook has it, not its place in the file.
            let word = view::called(job, &l.path).unwrap_or(l.kind.said());
            let _ = writeln!(out, "{}  [{word}]  ({})", if l.kind == buildos_world::Kind::Job { "the job" } else { apart.get(&l.path).map_or(l.element.as_str(), String::as_str) }, l.path);
            last = l.path.clone();
            last_marks = None;
        }
        let src = if l.kind == buildos_world::Kind::Job { from_marks.get(&l.description).cloned() } else { None };
        if src != last_marks {
            if let Some((file, page)) = &src {
                let n = est.lines.iter().filter(|o| o.kind == buildos_world::Kind::Job && from_marks.get(&o.description) == src.as_ref()).count();
                let _ = writeln!(out, "  from {file}, page {page}: {} of its marks, each Assumed, not priced, no division set", count(n, "line", "lines"));
            }
            last_marks = src;
        }
        // Hours are shown to the four places they are held and added to: at two, a line's
        // hours would not multiply to its amount, or add to its class.
        // Anything else is shown to two places unless, at two, it would not multiply by
        // its price to its amount on a calculator (J17A-9): then to the four it is held to.
        // (The rule is the model's, `SheetLine::priced_places`: the window shows the same.)
        let places = |_: &str, _: f64| l.priced_places(4);
        let priced = match l.priced.value {
            Some(x) => format!("{}{}", l.priced.status.flag().trim_end(), said::counted(&view::figure(x, places(&l.priced.unit, x)), x, &l.priced.unit)),
            None => "Unknown".to_string(),
        };
        let at = match l.unit_cost.as_ref() {
            Some(v) => match v.value {
                Some(x) => format!("{}${}/{}", v.status.flag().trim_end(), view::rate(x), v.unit.trim_start_matches("$/")),
                None => "no price".to_string(),
            },
            None => "no price".to_string(),
        };
        let amount = match (l.off, (l.under_allowance || l.under_bid) && l.amount.value.is_some()) {
            (true, _) => format!("off ({})", flagged(&l.amount)),
            (_, true) => format!("({})", flagged(&l.amount)),
            _ => flagged(&l.amount),
        };
        let (mut m, mut b, mut g) = (String::new(), String::new(), String::new());
        match l.class.map(Class::column) {
            Some(Column::Material) => m = amount,
            Some(Column::Labor) => b = amount,
            Some(Column::General) => g = amount,
            // A line with no class stands in no column: its amount is said under it.
            None => {}
        }
        let mut what = l.description.clone();
        if let Some(c) = l.class.filter(|c| !matches!(c, Class::Material | Class::Labor)) {
            what.push_str(&format!(" [{}]", c.title()));
        }
        // A unit written plural is a letter or two longer: it takes them from the gap before it, and no column moves.
        let gap = 70usize.saturating_sub(priced.chars().count().max(14)).max((what.chars().count() + 1).min(56));
        let _ = writeln!(out, "  {what:<gap$}{priced:>14} {at:>16} {m:>13} {b:>13} {g:>13}");
        // A quantity that holds waste says how much, where "made of" is said (call 421 point 4).
        let waste = l.waste_said().map(said::waste);
        if let Some(material) = &l.material {
            let average = l.average_said().map(|a| format!(", unit cost {a}")).unwrap_or_default();
            let _ = writeln!(out, "      made of {}{average}{}", if material.is_empty() { "the element's material, Unknown".to_string() } else { format!("{material:?}") }, waste.as_ref().map(|w| format!(", {w}")).unwrap_or_default());
        } else if let Some(w) = &waste {
            let _ = writeln!(out, "      {w}");
        }
        // Whose crew does it, where the line names another trade than its division's (call 464 part B).
        if let (true, Some(trade)) = (l.names_trade, &l.trade) {
            let _ = writeln!(out, "      {trade} crew");
        }
        if l.amount.value.is_none() && kept(&l.amount.note) {
            // Said once, with the price.
        } else if l.amount.value.is_none() {
            let _ = writeln!(out, "      ? {}", l.amount.note);
        } else if !l.amount.note.is_empty() {
            let _ = writeln!(out, "      ! {}", l.amount.note);
        }
        if let Some(said) = buildos_world::found_other::on_line(&still_priced, l) {
            let _ = writeln!(out, "      ! {said}");
        }
        for other in other_sizes.iter().filter(|o| o.is_of(&l.path, &l.description)) {
            let _ = writeln!(out, "      ! {}", other.said);
        }
        for long in long_joists.iter().filter(|j| j.path == l.path && j.line == l.description) {
            let _ = writeln!(out, "      ! {}", long.said);
        }
        if let Some(said) = l.under_allowance_said() {
            let _ = writeln!(out, "      ! {said}");
        }
        if l.class.is_none() && !l.off {
            let _ = writeln!(out, "      ? no cost type: it is in no column and no row of the recap{}", l.amount.value.map(|_| format!(" (it comes to {})", flagged(&l.amount))).unwrap_or_default());
        }
        if !l.quantity.note.is_empty() && l.quantity.value.is_some() {
            let _ = writeln!(out, "      ! its quantity: {}", l.quantity.note);
        }
    }
    // Each thing carried at an allowance, by name: what it is on and its rate (call 543).
    if !est.allowance_on.is_empty() {
        let _ = writeln!(out, "carried at an allowance");
        let elements = view::pricing(job).elements;
        for (path, name, d) in &est.allowance_on {
            let e = elements.iter().find(|e| e.path == *path);
            let on = match e.and_then(|e| e.figure.as_ref()) {
                Some((_, unit, f)) => f.value.map(|x| format!("{}{}", f.status.flag().trim_end(), said::counted(&view::figure(x, 2), x, unit))).unwrap_or_else(|| "Unknown".into()),
                None => "1 EA".to_string(),
            };
            let at = e.and_then(|e| e.rate.as_ref()).and_then(|r| r.value.map(|x| format!("{}${}/{}", r.status.flag().trim_end(), view::rate(x), r.unit.trim_start_matches("$/")))).unwrap_or_else(|| "no price".into());
            let gap = 70usize.saturating_sub(on.chars().count().max(14)).max((name.chars().count() + 1).min(56));
            let comes = if d.value.is_some() { format!("allowance, {}", flagged(d)) } else { format!("allowance: Unknown ({})", d.note) };
            let _ = writeln!(out, "  {name:<gap$}{on:>14} {at:>16}   {comes}");
        }
    }
    let col = |c: Column| est.columns.iter().find(|x| x.0 == c).map(|x| &x.1);
    let shown = |t: Option<&view::MoneyTotal>| t.and_then(|t| t.value.map(|x| format!("{}{}", t.status.flag().trim_end(), money(x)))).unwrap_or_else(|| "none".to_string());
    let _ = writeln!(out, "  {:<56}{:>14} {:>16} {:>13} {:>13} {:>13}", "column totals", "", "", shown(col(Column::Material)), shown(col(Column::Labor)), shown(col(Column::General)));

    let _ = writeln!(out, "\nTHE RECAP");
    for c in &est.classes {
        let hours = c.hours.filter(|_| c.total.value.is_some()).map(|(h, s)| format!("   {}{}", s.flag().trim_end(), said::counted(&view::figure(h, 4), h, "hr"))).unwrap_or_default();
        match c.total.value {
            Some(x) => {
                let _ = writeln!(out, "  {:<20}{:>14}   {} line{}{hours}", c.class.title(), format!("{}{}", c.total.status.flag().trim_end(), money(x)), c.total.members, if c.total.members == 1 { "" } else { "s" });
                if c.total.assumed != 0.0 {
                    let _ = writeln!(out, "  {:<20}{:>14}   of it Assumed", "", money(c.total.assumed));
                }
                if c.total.unknown != 0.0 {
                    let _ = writeln!(out, "  {:<20}{:>14}   of it Unknown", "", money(c.total.unknown));
                }
            }
            // Lines of this cost type that come to no figure are not "none": a labor
            // row read "none" over four labor lines with no production rate (J23-4).
            None => {
                let _ = writeln!(out, "  {:<20}{:>14}{}", c.class.title(), said::absent(&c.total), c.total.to_price_said().map(|n| format!("   ? {n}")).unwrap_or_default());
            }
        }
        if c.total.value.is_some() && c.total.left_out.iter().any(|(_, why)| !kept(why)) {
            let _ = writeln!(out, "  {:<20}{:>14}   ? leaves out {} of this cost type: Unknown", "", "", view::so_many(c.total.left_out.len(), "line"));
        }
        if let Some(said) = est.under_allowance_said(|l| l.class == Some(c.class)) {
            let _ = writeln!(out, "  {:<20}{:>14}   ! {said}", "", "");
        }
        if let Some(said) = c.hours_unpriced_said() {
            let _ = writeln!(out, "  {:<20}{:>14}   ? {said}: in neither the dollars nor the hours above", "", "");
        }
    }
    let line = |name: &str, d: &Derived| {
        let mut s = String::new();
        let _ = writeln!(s, "  {:<20}{:>14}{}", name, flagged(d), if d.value.is_none() { format!("   ? {}", d.note) } else { String::new() });
        s
    };
    // Allowances carried in the price, on a row of their own (call 114).
    if !est.allowance_on.is_empty() {
        let things = view::so_many(est.allowance_on.len(), "thing");
        match est.allowances.value {
            Some(x) => {
                let _ = writeln!(out, "  {:<20}{:>14}   {}", "Allowances", format!("{}{}", est.allowances.status.flag().trim_end(), money(x)), est.allowances_over_said());
            }
            None => {
                let _ = writeln!(out, "  {:<20}{:>14}   ? {things} priced by an allowance, all Unknown", "Allowances", "Unknown");
            }
        }
    }
    let pricing = view::pricing(job);
    for said in pricing.allowances_at_nothing_said() {
        let _ = writeln!(out, "  {:<20}{:>14}   ! {said}", "", "");
    }
    // What is priced and in no price for want of a cost type, beside the two figures it is not in (contract 533A point 1).
    let no_type = est.no_type_left_out_said().map(|said| format!("  {:<20}{:>14}   ! {said}\n", "", "")).unwrap_or_default();
    match est.job_cost.value {
        Some(x) => {
            let _ = writeln!(out, "  {:<20}{:>14}   {}", "Job cost", format!("{}{}", est.job_cost.status.flag().trim_end(), money(x)), est.job_cost_over_said());
        }
        None => {
            let _ = writeln!(out, "  {:<20}{:>14}   no line with a cost type comes to a figure", "Job cost", "none");
        }
    }
    out.push_str(&no_type);
    // Lines at $0.00 as entered, counted once by the model (call 389 point 6).
    match est.at_nothing {
        0 => {}
        1 => {
            let _ = writeln!(out, "  {:<20}{:>14}   ! 1 line is priced at $0.00", "", "");
        }
        n => {
            let _ = writeln!(out, "  {:<20}{:>14}   ! {n} lines are priced at $0.00", "", "");
        }
    }
    // And those of a quantity of 0, which wait for no price (call 482 point 3).
    if est.of_nothing > 0 {
        let _ = writeln!(out, "  {:<20}{:>14}   {} with a quantity of 0", "", "", view::so_many(est.of_nothing, "line"));
    }
    let rate = |v: Option<&buildos_world::Val<f64>>| v.and_then(|v| v.value.map(|x| format!(" at {}{}%", v.status.flag().trim_end(), view::num(x)))).unwrap_or_default();
    let marked_up = [&est.overhead, &est.profit, &est.price].iter().any(|d| d.value.is_some());
    if not_sent && !marked_up {
        let _ = writeln!(out, "  {}", buildos_world::owner::NOT_SENT);
    } else {
        out.push_str(&line(&format!("Overhead{}", rate(est.markup.as_ref().map(|m| &m.overhead))), &est.overhead));
        // What profit is taken on, said on its row after the figure, as the allowances' row says its own (call 410, E5): the
        // job cost and the overhead together. The figure stays in the column of the others.
        let profit_rate = rate(est.markup.as_ref().map(|m| &m.profit));
        let profit_row = line(&format!("Profit{profit_rate}"), &est.profit);
        out.push_str(&if profit_rate.is_empty() || est.profit.value.is_none() { profit_row } else { format!("{}   on cost and overhead\n", profit_row.trim_end()) });
        out.push_str(&line("PRICE", &est.price));
    }
    if est.price.value.is_some() && !est.price.note.is_empty() {
        let _ = writeln!(out, "  {:<20}{:>14}   ! {}", "", "", est.price.note);
    }
    if let Some(said) = view::at_the_old_price_said(&view::at_the_old_price(job, &est)) {
        let _ = writeln!(out, "  {:<20}{:>14}   ! {said}", "", "");
    }
    out.push_str(&no_type);
    if let Some(said) = pricing.openings_left_out_said() {
        let _ = writeln!(out, "  {:<20}{:>14}   ! {said}", "", "");
    }
    // What buying whole adds above the exact Material, worked in the model by the yard's sheet's own rule (call 411
    // point 5): said under the price, since it is in no total (call 424 point 2), with each material it is made of.
    let whole = buildos_world::export::whole_adds(&est);
    if let Some(said) = whole.said().filter(|_| !not_sent || whole.dollars.is_some()) {
        let plus = |x: Option<f64>, status: buildos_world::Status| x.map(|x| format!("{}+{}", status.flag().trim_end(), money(x))).unwrap_or_else(|| "Unknown".to_string());
        let _ = writeln!(out, "  {:<20}{:>14}", "", buildos_world::export::ROUNDING_UP);
        let _ = writeln!(out, "  {:<20}{:>14}   {}{said}", "Bought whole", plus(whole.dollars, whole.status), if whole.dollars.is_none() { "? " } else { "" });
        for row in &whole.rows {
            let _ = writeln!(out, "  {:<20}{:>14}     {}{}", "", plus(row.adds, row.status), row.said(), if row.adds.is_none() { ": a line has no price" } else { "" });
        }
    }
    // What is built and has nothing priced on it is in no line above and no total:
    // the price is not the price of the building until it is, and says so (J17A-19).
    if let Some(said) = view::not_priced_named_said(job) {
        let _ = writeln!(out, "  ! {said}");
    }
    if let Some(said) = buildos_world::export::receptacles_said(job) {
        let _ = writeln!(out, "  {said}");
    }
    for said in pricing.counted_twice_said() {
        let _ = writeln!(out, "  ! {said}");
    }
    if let Some(said) = pricing.allowances_alone_said() {
        let _ = writeln!(out, "  ! {said}");
    }
    for said in est.allowances_standing.iter().chain(est.carried_rows()) {
        let _ = writeln!(out, "  ! {said}");
    }
    for (_, said) in buildos_world::hidden::cautions(&mut job.world) {
        let _ = writeln!(out, "  ! {said}");
    }
    for lump in &pricing.lumps {
        let _ = writeln!(out, "  ! {}", lump.said());
    }
    if !est.allowances_out.is_empty() {
        let mut heading = est.allowances_out_said();
        heading.replace_range(..1, "l");
        let _ = writeln!(out, "  {heading}");
        for (_, _, said) in &est.allowances_out {
            let _ = writeln!(out, "    ! {said}");
        }
    }
    let left_out: Vec<_> = est.job_cost.left_out.iter().filter(|(_, why)| !kept(why)).collect();
    if !left_out.is_empty() {
        let _ = writeln!(out, "  left out of the job cost, and of everything taken on it: {}", if not_sent { view::so_many(left_out.len(), "line") } else { est.left_out_said() });
        for (who, why) in left_out {
            let _ = writeln!(out, "    ? {who}: {why}");
        }
    }
    let off: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.off).collect();
    if !off.is_empty() {
        let _ = writeln!(out, "  switched off, on the sheet and out of every total: {}", off.iter().map(|l| format!("{}: {:?} ({})", l.path, l.description, flagged(&l.amount))).collect::<Vec<_>>().join("; "));
    }

    // The job cost again, division by division: all sixteen, and what is in none.
    if est.divisions.iter().any(|d| d.total.members > 0) || !est.allowance_on.is_empty() || est.no_division.members > 0 || !est.no_division.left_out.is_empty() || est.divisions.iter().any(|d| !d.total.left_out.is_empty()) {
        let _ = writeln!(out, "\nBY DIVISION");
        let lines = |n: usize| buildos_world::view::so_many(n, "line");
        for d in &est.divisions {
            // "none": no work in it. "no figure": work in it, and none of it priced
            // yet (the same two words the workbook and the PM's lens use, J17C-7).
            let said = match d.total.value {
                Some(x) => format!("{}{}", d.total.status.flag().trim_end(), money(x)),
                None => said::absent(&d.total).to_string(),
            };
            let name = format!("{:>2} {}", d.division.number(), d.division.title());
            let _ = writeln!(out, "  {name:<36}{said:>14}   {}", if d.total.members == 0 { String::new() } else { lines(d.total.members) });
            for (who, why) in d.total.left_out.iter().filter(|(_, why)| !kept(why)) {
                let _ = writeln!(out, "      ? left out: {who}: {why}");
            }
            if let Some(said) = est.under_allowance_said(|l| l.division == Some(d.division)) {
                let _ = writeln!(out, "      ! {said}");
            }
        }
        // The sixteen together: no surer than the least sure division, and saying how
        // many lines the divisions above leave out (J17A-2).
        let (in_all, status, out_of_them) = est.sixteen();
        let said = match in_all {
            None => "none".to_string(),
            Some(x) => format!("{}{}", status.flag().trim_end(), money(x)),
        };
        let _ = writeln!(out, "  {:<36}{said:>14}{}", "the sixteen divisions", if out_of_them == 0 || not_sent { String::new() } else { format!("   leaves out {}, named above", lines(out_of_them)) });
        let none = &est.no_division;
        if none.members > 0 || !none.left_out.is_empty() {
            let said = none.value.map(|x| format!("{}{}", none.status.flag().trim_end(), money(x))).unwrap_or_else(|| "Unknown".to_string());
            let _ = writeln!(out, "  in no division: {}, {said}: in the job cost, and in none of the sixteen", lines(none.members));
            for l in est.lines.iter().filter(|l| l.counts() && l.class.is_some() && l.division.is_none()) {
                match l.amount.value {
                    Some(x) => {
                        let _ = writeln!(out, "    {}{}  {}: {:?}", l.amount.status.flag().trim_end(), money(x), l.path, l.description);
                    }
                    None if kept(&l.amount.note) => {}
                    None => {
                        let _ = writeln!(out, "    ? left out: {}: {:?}: {}", l.path, l.description, l.amount.note);
                    }
                }
            }
        }
        // What is carried as an allowance, named as one: the sixteen, what is in no
        // division and this come to the job cost (call 123).
        if !est.allowance_on.is_empty() {
            let a = &est.allowances;
            match a.value {
                Some(x) => {
                    let _ = writeln!(out, "  allowances: {}, {}{}: carried in the job cost as allowances, and in none of the sixteen", view::so_many(a.members, "allowance"), a.status.flag().trim_end(), money(x));
                }
                None => {
                    let _ = writeln!(out, "  allowances: Unknown: {} left out, named above", view::so_many(a.left_out.len(), "allowance"));
                }
            }
        }
    }

    // The lines made of a material, those in the totals and, under a heading that says so, those under an allowance (call
    // 480 point 8).
    let tables = [(false, "SUPPLIERS, SIDE BY SIDE (the lines made of a material)", &est.at_generic, &est.at_supplier), (true, "SUPPLIERS, SIDE BY SIDE: NOT IN THE PRICE (the lines under an allowance)", &est.under_generic, &est.under_supplier)];
    for (under, heading, at_generic, at_supplier) in tables {
        let made: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.material.is_some() && if under { l.under_allowance } else { l.counts() }).collect();
        // The builder's own prices are not in the copy: the party's own are side by side, and with none there is no table.
        let no_generic = not_sent && at_generic.members == 0;
        let named = buildos_world::export::named_rows(&est, under);
        if made.is_empty() && named.is_empty() || no_generic && est.suppliers.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n{}", if named.is_empty() { heading.to_string() } else { heading.replace(" (the lines made of a material)", "") });
        if est.suppliers.is_empty() {
            let _ = writeln!(out, "  no supplier has quoted a material of this job");
            continue;
        }
        let mut head = format!("  {:<42}{:>14}", "", if no_generic { "" } else { "ours" });
        for s in &est.suppliers {
            let _ = write!(head, " {:>14}", s);
        }
        let _ = writeln!(out, "{head}");
        for l in &made {
            let mut row = format!("  {:<42}{:>14}", format!("{}: {}", l.element, l.description), if no_generic { String::new() } else { flagged(&l.amount) });
            for s in &est.suppliers {
                let _ = write!(row, " {:>14}", l.quotes.get(s).map(|d| if view::held(d) { format!("{} held", flagged(d)) } else { flagged(d) }).unwrap_or_else(|| "no quote".to_string()));
            }
            let _ = writeln!(out, "{row}");
        }
        // What a yard quoted by its own words on the sheet, ours beside it (call 542).
        for n in &named {
            let money = |x: Option<(f64, Status)>, none: &str| x.map(|(x, sure)| format!("{}{}", sure.flag().trim_end(), view::money(x))).unwrap_or_else(|| none.to_string());
            let mut row = format!("  {:<42}{:>14}", n.called, if no_generic { String::new() } else { money(n.ours.map(|x| (x, n.status)), "Unknown") });
            for x in &n.at {
                let _ = write!(row, " {:>14}", money(*x, "no quote"));
            }
            let _ = writeln!(out, "{row}");
        }
        let whole: Vec<Option<f64>> = est.suppliers.iter().enumerate().map(|(k, s)| buildos_world::export::less_named(view::to_whole(&est, s, under), &named, k)).collect();
        if whole.iter().any(|w| w.is_some()) {
            let mut row = format!("  {:<42}{:>14}", buildos_world::export::TO_WHOLE.to_lowercase(), "");
            for w in whole {
                let _ = write!(row, " {:>14}", w.map(view::money).unwrap_or_default());
            }
            let _ = writeln!(out, "{}", row.trim_end());
        }
        // Those rows' lines are in the totals, and in how many each is over.
        let of_named: usize = named.iter().map(|n| n.lines).sum();
        let add = |t: &view::MoneyTotal, value: Option<f64>, its: Vec<(usize, Status)>| view::MoneyTotal { value, status: its.iter().map(|x| x.1).chain((t.members > 0).then_some(t.status)).max().unwrap_or(t.status), members: t.members + its.iter().map(|x| x.0).sum::<usize>(), ..t.clone() };
        let at_generic = &add(at_generic, buildos_world::export::with_named(at_generic.value, &named), named.iter().filter(|n| n.ours.is_some()).map(|n| (n.lines, n.status)).collect());
        let at_supplier: Vec<(String, view::MoneyTotal)> = at_supplier.iter().enumerate().map(|(k, (s, t))| (s.clone(), add(t, t.value, named.iter().filter_map(|n| Some((n.lines, n.at[k]?.1))).collect()))).collect();
        let over = made.len() + of_named;
        let mut row = format!("  {:<42}{:>14}", "total", if no_generic { String::new() } else { shown(Some(at_generic)) });
        for (_, t) in &at_supplier {
            let _ = write!(row, " {:>14}", shown(Some(t)));
        }
        let _ = writeln!(out, "{row}");
        // How many of the lines each total is over: a total over fewer is not the same job.
        let mut row = format!("  {:<42}{:>14}", "lines in the total", if no_generic { String::new() } else { format!("{} of {over}", at_generic.members) });
        for (_, t) in &at_supplier {
            let _ = write!(row, " {:>14}", format!("{} of {over}", t.members));
        }
        let _ = writeln!(out, "{row}");
        for (s, t) in std::iter::once((&"ours".to_string(), at_generic)).chain(at_supplier.iter().map(|(s, t)| (s, t))) {
            for (who, why) in t.left_out.iter().filter(|(_, why)| !kept(why)) {
                let _ = writeln!(out, "    ? {s} leaves out {who}: {why}");
            }
        }
        let _ = writeln!(out, "    {}", buildos_world::export::TOTALS_ARE);
        for held in buildos_world::pricelist::held_on(&est) {
            let _ = writeln!(out, "    {held}");
        }
    }
    out
}

/// The words of a command less `--good-until <date>`, and the date where one is given (call 463).
pub(super) fn with_good_until(args: &[String]) -> Result<(Vec<String>, Option<String>), String> {
    let (mut plain, mut date) = (Vec::new(), None);
    let mut rest = args.iter();
    while let Some(a) = rest.next() {
        if a != "--good-until" {
            plain.push(a.clone());
        } else if date.replace(rest.next().ok_or("--good-until needs a date after it: 2027-01-31")?.clone()).is_some() {
            return Err("--good-until is given twice".into());
        }
    }
    Ok((plain, date))
}

/// `buildos proposal <job> [--good-until <date>]`: the homeowner's page, printed.
pub(super) fn proposal(args: &[String]) -> Result<(), String> {
    let (args, date) = with_good_until(args)?;
    let [_, path] = args.as_slice() else {
        return Err(format!("proposal takes the job's file, and the date the price is good until: {WORD} proposal <job> [--good-until 2027-01-31]"));
    };
    let (mut job, _) = read(path)?;
    let page = party::proposed(&mut job, date.as_deref())?;
    let _ = std::io::stdout().write_all(page.text().as_bytes());
    if let Some(why) = party::no_price_said(&mut job).filter(|_| !page.not_sent) {
        eprintln!("{why}");
    }
    if let Some(said) = view::estimate(&mut job).no_type_left_out_said() {
        eprintln!("the price {said}");
    }
    for said in party::twice_said(&mut job) {
        eprintln!("{said}");
    }
    if date.is_none() {
        eprintln!("{}", party::NO_DATE);
    }
    if let Some(said) = page.past_said() {
        eprintln!("{said}");
    }
    Ok(())
}

/// `buildos export owner <job> <file.pdf>`: the same page as a PDF.
pub(super) fn export_owner(args: &[String]) -> Result<(), String> {
    let (args, date) = with_good_until(args)?;
    let [_, _, path, out] = args.as_slice() else {
        return Err(format!("export owner takes the job's file and the PDF to write: {WORD} export owner <job> <file.pdf>"));
    };
    let over = party::owner_refuse(path, out)?;
    let (mut job, _) = read(path)?;
    let said = party::owner(&mut job, out, date.as_deref(), over)?;
    let _ = std::io::stdout().write_all(said.as_bytes());
    if let Some(said) = view::estimate(&mut job).no_type_left_out_said() {
        say!("  the price {said}");
    }
    Ok(())
}

/// What the reply says of a line just typed or priced that is in no price until it has a cost type, and how to give it one (contract
/// 533A point 1). Nothing where the line has one.
pub(super) fn wants_a_cost_type_said(job: &mut buildos_world::Job, file: &str, thing: &str, line: Option<&str>) -> Option<String> {
    let est = view::estimate(job);
    let l = est.wants_a_cost_type(thing, line)?;
    Some(format!("  in no price until it has a cost type: {WORD} cost-type {file} {thing} \"<cost type>\" --line {:?}", l.description))
}

/// Each wall of a level whose net face is over by a hole that was not cut, with what its own line says of it.
fn over_said(job: &mut buildos_world::Job, level: &str) -> Vec<(String, String)> {
    let mut q = job.world.query::<(&buildos_world::Node, &buildos_world::Kind, &buildos_world::Wall)>();
    let mut found: Vec<(String, String)> = q
        .iter(&job.world)
        .filter(|(n, k, _)| **k == buildos_world::Kind::Wall && n.parent.as_deref() == Some(level))
        .filter_map(|(n, _, w)| w.line.source.split("; ").find(|s| s.contains(buildos_world::components::NOT_CUT_SAID)).map(|s| (n.name.clone(), s.to_string())))
        .collect();
    found.sort();
    found
}
