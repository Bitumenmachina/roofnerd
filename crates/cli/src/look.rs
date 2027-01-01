use super::*;

/// What is in the same space as what, what passes through a wall or a floor, and, when a
/// clearance is asked for, what is closer than it. Lengths are in inches, to a sixteenth; a hole's size is the
/// model's own writing of it for a list, to two places.
/// The verify-in-field list as text: each question, where it is, what to measure or
/// check, and its cost impact, largest first.
pub(super) fn vif(job: &mut buildos_world::Job) -> String {
    let list = buildos_world::vif::vif(job);
    let money = |dollars: Option<f64>, status: Status| match dollars {
        Some(x) => format!("{}${}", status.flag().trim(), view::figure(x, 2)),
        None => "not worked out".to_string(),
    };
    let lines = |n: usize| buildos_world::view::so_many(n, "line");
    let overlap = |c: &buildos_world::vif::Between| match c.by {
        Some(by) if c.door_way.is_none() && c.joists.is_none() => format!("overlap {}", units::inches_said(by)),
        None if c.door_way.is_none() && c.joists.is_none() => "overlap Unknown".to_string(),
        _ => c.meets_said(|_| String::new()),
    };
    let mut out = String::new();
    let n = list.questions.len();
    let _ = match (n, list.riding) {
        (0, _) => writeln!(out, "VIF list (verify in field): nothing. Every value that can be measured is Known, and no clash is left to verify."),
        (_, Some(x)) => writeln!(out, "VIF list (verify in field): {}, {} cost impact on {}, each counted once.", buildos_world::view::so_many(n, "item"), money(Some(x), list.riding_status), buildos_world::view::so_many(list.riding_lines, "line item")),
        (_, None) if list.riding_unpriced > 0 => writeln!(out, "VIF list (verify in field): {}, cost impact not worked out: nothing on it comes to a figure yet.", buildos_world::view::so_many(n, "item")),
        (_, None) => writeln!(out, "VIF list (verify in field): {}, no cost impact yet: nothing on it is priced.", buildos_world::view::so_many(n, "item")),
    };
    // A room with no size: its lines have no quantity, whatever their prices are (call 533).
    let no_size: std::collections::HashMap<&str, usize> = list.questions.iter().filter(|q| q.kind == buildos_world::Kind::Room).filter_map(|q| Some((q.path.as_str(), lines_of_no_size(job, &q.path)?.min(q.unpriced)))).filter(|(_, n)| *n > 0).collect();
    // Those of them the list has not itself counted as having no quantity (contract 533C counts a line whose quantity cannot be worked out
    // for another reason; one line is never counted twice).
    let more_no_quantity: usize = list.questions.iter().map(|q| no_size.get(q.path.as_str()).copied().unwrap_or(0).saturating_sub(q.no_quantity)).sum();
    let all_no_quantity = (list.riding_no_quantity + more_no_quantity).min(list.riding_unpriced);
    let no_quantity = no_size.values().sum::<usize>().min(list.riding_unpriced);
    // What rides on a question and has no price yet is in no figure above, and is said.
    let no_price = list.riding_unpriced - all_no_quantity;
    if no_price > 0 {
        let _ = writeln!(out, "  Not in that: {} with no price yet.", buildos_world::view::so_many(no_price, "line item"));
    }
    if all_no_quantity > 0 && no_quantity == all_no_quantity {
        // Every one of them is a room's with no size (call 533, contract 533B): say why.
        let _ = writeln!(out, "  Not in that: {} with no quantity, on {}.", buildos_world::view::so_many(no_quantity, "line item"), if no_size.len() == 1 { "a room with no size" } else { "rooms with no size" });
    } else if all_no_quantity > 0 {
        let _ = writeln!(out, "  Not in that: {} with no quantity yet.", buildos_world::view::so_many(all_no_quantity, "line item"));
    }
    if let Some(why) = &list.clashes_not_tested {
        let _ = writeln!(out, "  The clashes are not on this list: they could not be worked out ({why}).");
    }
    for q in &list.questions {
        let on = if q.storey.is_empty() || q.kind == buildos_world::Kind::Storey { String::new() } else { format!(", on {}", q.storey) };
        // A thing with two rows says on each which of its values it asks (call 533).
        let name = q.asks.as_ref().map_or_else(|| q.name.clone(), |asks| format!("{}: {asks}", q.name));
        // A room with no size: its lines have no quantity, and the row says why (contract 533B).
        let gone = no_size.get(q.path.as_str()).copied().unwrap_or(0);
        let why = |said: String| if gone > 0 { said.replace("no quantity yet", "no quantity: the room has no size") } else { said };
        let riding = match (q.dollars, buildos_world::vif::waits_said(q.unpriced, q.no_quantity.max(gone).min(q.unpriced), "line")) {
            (Some(_), None) => format!("{}, {}", money(q.dollars, q.dollars_status), lines(q.lines)),
            (Some(_), Some(more)) => format!("{}, {}; {}", money(q.dollars, q.dollars_status), lines(q.lines), why(more)),
            (None, Some(more)) if gone > 0 => format!("not worked out: {}", why(more)),
            (None, _) => q.no_dollars_said(),
        };
        // Dollars already on a row above are said as that row's (contract 490E, point 5).
        let riding = match q.with_said() {
            Some(with) => format!("{with} ({riding})"),
            None => riding,
        };
        // Where it is, as the clash list says a place, or the things a type's row stands for (call 566).
        let at = q.at.as_ref().map(|at| format!("      at: {}", at.said())).or_else(|| q.stands_for_said().map(|things| format!("      on: {things}")));
        if let Some(w) = &q.in_the_way {
            let _ = writeln!(out, "  {name} [{}] ({}){on}: {riding}", q.path, q.kind.said());
            let _ = writeln!(out, "      {}", w.said());
            if let Some(at) = &at {
                let _ = writeln!(out, "{at}");
            }
            continue;
        }
        match &q.clash {
            Some(c) => {
                let by = match (c.how, c.by) {
                    _ if c.joists.is_some() => format!("{} (to verify)", c.joists.as_deref().unwrap_or_default()),
                    _ if c.door_way.is_some() => format!("in the door's way, {}", c.door_way.as_deref().unwrap_or_default()),
                    _ if c.through => "penetration, verify location".to_string(),
                    (buildos_world::building::clash::ClashKind::Hard, _) => overlap(c),
                    (_, Some(by)) => format!("{} apart", units::inches_said(by)),
                    (_, None) => "too close".to_string(),
                };
                let riding = if c.through { "no cost on the hole itself".to_string() } else { riding };
                let _ = writeln!(out, "  {} [{}] and {} [{}] {by}{on}, at ({}, {}, {}): {riding}", q.name, q.path, c.other_name, c.other, view::num(c.at[0]), view::num(c.at[1]), view::num(c.at[2]));
                if let Some(at) = &at {
                    let _ = writeln!(out, "{at}");
                }
            }
            None => {
                let what = |length: bool| q.values.iter().filter(|v| v.2 == length).map(|v| format!("{}{}", v.1.flag().trim(), buildos_world::vif::shown_as(&v.0))).collect::<Vec<_>>().join(", ");
                let (measure, check) = (what(true), what(false));
                let mut to_do = Vec::new();
                if !check.is_empty() {
                    to_do.push(format!("check: {check}"));
                }
                if !measure.is_empty() {
                    to_do.push(format!("measure: {measure}"));
                }
                let _ = writeln!(out, "  {name} [{}] ({}){on}: {riding}", q.path, q.kind.said());
                if !to_do.is_empty() {
                    let _ = writeln!(out, "      {}", to_do.join("; "));
                }
                // Under what is asked of it, so that a row's first two lines are what they were.
                if let Some(at) = &at {
                    let _ = writeln!(out, "{at}");
                }
                // What stands on a wall the work opens, and its headers (call 176).
                for said in &q.also {
                    let _ = writeln!(out, "      {said}");
                }
            }
        }
    }
    // What was confirmed in the field is off the list and not settled: it is said, with its dollars (call 462),
    // after the questions, so that each count is followed by its own rows (call 477).
    if !list.findings.is_empty() {
        let both = list.on_both.map(|x| format!(" {} of that is on the list too.", view::money(x))).unwrap_or_default();
        let _ = match list.on_findings {
            Some(x) => writeln!(out, "Hard clashes, all of it Known: {}. {} cost impact on {}.{both}", list.findings.len(), money(Some(x), list.on_findings_status), view::so_many(list.on_findings_lines, "line item")),
            None if list.findings.iter().any(|q| q.unpriced > 0) => writeln!(out, "Hard clashes, all of it Known: {}. Cost impact not worked out: nothing on them comes to a figure yet.", list.findings.len()),
            None => writeln!(out, "Hard clashes, all of it Known: {}. No cost impact: nothing on them is priced.", list.findings.len()),
        };
        for q in &list.findings {
            let Some(c) = &q.clash else { continue };
            let met = overlap(c);
            let on = if q.storey.is_empty() { String::new() } else { format!(", on {}", q.storey) };
            let _ = writeln!(out, "  {} [{}] and {} [{}] {met}{on}: {}", q.name, q.path, c.other_name, c.other, if q.dollars.is_some() { format!("{}, {}", money(q.dollars, q.dollars_status), lines(q.lines)) } else { q.no_dollars_said() });
            if let Some(at) = &q.at {
                let _ = writeln!(out, "      at: {}", at.said());
            }
        }
    }
    out
}

/// One row of the list opened (contract 538E): the line items its dollars are, each once, and what they add to. `asked` is its place on
/// the list, from the top, or its name or tag as the list has them.
pub(super) fn vif_row(job: &mut buildos_world::Job, asked: &str) -> Result<String, String> {
    let list = buildos_world::vif::vif(job);
    let n = list.questions.len();
    let is = |q: &buildos_world::vif::Question| [&q.path, &q.name].into_iter().any(|x| x.eq_ignore_ascii_case(asked.trim())) || q.what().eq_ignore_ascii_case(asked.trim());
    let found: Vec<usize> = match asked.trim().parse::<usize>() {
        Ok(at) if (1..=n).contains(&at) => vec![at - 1],
        Ok(_) => Vec::new(),
        Err(_) => (0..n).filter(|&i| is(&list.questions[i])).collect(),
    };
    let [at] = found.as_slice() else {
        let which: Vec<String> = found.iter().map(|i| format!("{} ({}, {})", i + 1, list.questions[*i].what(), if list.questions[*i].storey.is_empty() { "no level" } else { &list.questions[*i].storey })).collect();
        return Err(if which.is_empty() { format!("no row {asked:?}: the list has {}", view::so_many(n, "row")) } else { format!("{asked:?} is {} rows: say which by its place on the list, {}", which.len(), view::listed(&which)) });
    };
    let q = &list.questions[*at];
    let on = if q.storey.is_empty() || q.kind == buildos_world::Kind::Storey { String::new() } else { format!(", on {}", q.storey) };
    let mut out = format!("Row {} of {n}: {} [{}]{on}\n", at + 1, q.what(), q.path);
    let sum = match q.dollars {
        Some(x) => format!("{}${}, {}", q.dollars_status.flag().trim(), view::figure(x, 2), view::so_many(q.lines, "line")),
        None => q.no_dollars_said(),
    };
    let _ = writeln!(out, "  {sum}{}", buildos_world::vif::waits_said(q.unpriced, q.no_quantity, "line").filter(|_| q.dollars.is_some()).map(|more| format!("; {more}")).unwrap_or_default());
    if let Some(with) = q.with_said() {
        let _ = writeln!(out, "  {with}: the same lines, counted once");
    }
    let names: std::collections::HashMap<String, String> = view::elements(job).into_iter().map(|e| (e.path, e.name)).collect();
    let whole = |l: &buildos_world::vif::RowLine| format!("{}: {}", names.get(&l.path).map(|n| if *n == l.path { n.clone() } else { format!("{n} [{}]", l.path) }).unwrap_or_else(|| l.path.clone()), l.line);
    let wide = q.on_lines.iter().map(|l| whole(l).chars().count()).max().unwrap_or(0).min(80);
    for l in &q.on_lines {
        let amount = l.amount.map_or_else(|| if l.why.is_empty() { "not priced".to_string() } else { l.why.clone() }, |x| format!("{}${}", l.status.flag().trim(), view::figure(x, 2)));
        let _ = writeln!(out, "    {:<wide$}  {amount}", whole(l));
    }
    if q.on_lines.is_empty() {
        let _ = writeln!(out, "    no line item rides on it");
    }
    Ok(out)
}

/// How many of a room's lines have no quantity because the room has no size. None where it has one.
fn lines_of_no_size(job: &mut buildos_world::Job, room: &str) -> Option<usize> {
    let e = job.find(room)?;
    if job.world.get::<buildos_world::Measure>(e)?.0.get("floor_area")?.value.is_some() {
        return None;
    }
    let off = |name: &str| job.world.get::<buildos_world::Cost>(e).is_some_and(|c| c.lines.iter().any(|l| l.off && l.description == name));
    Some(job.world.get::<buildos_world::LineQuantities>(e)?.0.iter().filter(|(name, q)| q.quantity.value.is_none() && !off(name)).count())
}

pub(super) fn clashes(job: &mut buildos_world::Job, clearance: Option<f64>) -> Result<String, String> {
    use buildos_world::building::clash::{self, ClashKind};
    let found = clash::clashes(job, clearance)?;
    // Where each is, as both windows say it (call 490); the figures in brackets are the model's own, in feet, for whoever draws it.
    let (at, holes_at) = clash::places_of(job, &found);
    let nth = |c: &clash::Clash| found.found.iter().position(|x| std::ptr::eq(x, c));
    let sited = |c: &clash::Clash| nth(c).and_then(|i| at.get(i)).map(|w| format!("; {}", w.said())).unwrap_or_default();
    let inches = units::inches_said;
    let place = |c: &clash::Clash| format!("({}, {}, {})", view::num(c.at[0]), view::num(c.at[1]), view::num(c.at[2]));
    let pairs = |c: &clash::Clash| format!("{} {} [{}] and {} [{}]", c.status.flag(), c.a_name, c.a, c.b_name, c.b);
    // Between things that are Known a clash is Known; where either rests on something
    // assumed it is to verify.
    let assumed = |list: &[&clash::Clash]| {
        let field = list.iter().filter(|c| c.status != Status::Known).count();
        let found = list.len() - field;
        let mut parts = Vec::new();
        if found > 0 {
            parts.push(format!("{found} Known"));
        }
        if field > 0 {
            parts.push(format!("{field} to verify"));
        }
        if parts.is_empty() { String::new() } else { format!(" ({})", parts.join(", ")) }
    };
    let mut out = String::new();
    let hard: Vec<&clash::Clash> = found.found.iter().filter(|c| c.how == ClashKind::Hard && !c.through && !c.set_against).collect();
    let against: Vec<&clash::Clash> = found.found.iter().filter(|c| c.how == ClashKind::Hard && !c.through && c.set_against).collect();
    // A hole is counted once (call 175): the first piece of a run that passes through a wall or
    // a floor stands for the hole.
    let through: Vec<&clash::Clash> = {
        let mut seen: Vec<usize> = Vec::new();
        found.found.iter().filter(|c| c.how == ClashKind::Hard && c.through && !c.laid_in).filter(|c| match c.hole {
            Some(h) if seen.contains(&h) => false,
            Some(h) => {
                seen.push(h);
                true
            }
            None => true,
        }).collect()
    };
    let close: Vec<&clash::Clash> = found.found.iter().filter(|c| c.how == ClashKind::Clearance).collect();
    let _ = writeln!(out, "Hard clashes: {}{}", hard.len(), assumed(&hard));
    for c in &hard {
        let by = c.by.map(|by| format!("overlap {}", inches(by))).unwrap_or_else(|| "overlap Unknown".to_string());
        // Where a run ends inside a thing that says where it connects: which connection is open and how far away (call 211).
        let connection = clash::connection_words(job, c).map(|words| format!("; {words}")).unwrap_or_default();
        let _ = writeln!(out, "  {}: {by}, at {}{connection}{}", pairs(c), place(c), sited(c));
    }
    // A thing standing against a wall, hung on it or set in it, and a run at its joint, by no
    // more than two inches: not two things in one place, and counted apart (call 175).
    let _ = writeln!(out, "Within tolerance ({} or less, not a clash): {}{}", inches(clash::SET_AGAINST_FT), against.len(), assumed(&against));
    for c in &against {
        let _ = writeln!(out, "  {}: overlap {}, at {}{}", pairs(c), inches(c.by.unwrap_or(0.0)), place(c), sited(c));
    }
    // In no one's space, and in a door's way: listed apart (call 462, E).
    let ways = found.in_a_door_way();
    let _ = writeln!(out, "In a door's way (in its opening, or in front of it within its own width, either side): {}{}", ways.len(), assumed(&ways));
    for c in &ways {
        let _ = writeln!(out, "  {}: {}, at {}{}", pairs(c), c.door_way.as_ref().map(clash::DoorWay::said).unwrap_or_default(), place(c), sited(c));
    }
    // A run across a floor's joists is a hole in each, and each is counted.
    let each: Vec<&clash::Clash> = through.iter().flat_map(|c| std::iter::repeat_n(*c, found.holes_at(c))).collect();
    let _ = writeln!(out, "Penetrations (a hole to cut): {}{}", each.len(), assumed(&each));
    for c in &through {
        match c.hole.and_then(|h| found.holes.get(h)) {
            Some(h) => {
                let mut names: Vec<String> = h.pieces.iter().take(3).map(|(p, n)| format!("{n} [{p}]")).collect();
                if h.pieces.len() > 3 {
                    names.push(format!("{} more", h.pieces.len() - 3));
                }
                let of = if h.pieces.len() > 1 { format!(", through {} pieces of the run", h.pieces.len()) } else { String::new() };
                let _ = writeln!(out, "  {} {} and {} [{}]: {}{of}, at {}{}", h.status.flag(), names.join(", "), h.through_name, h.through, h.said(), place(c), c.hole.and_then(|h| holes_at.get(h)).map(|w| format!("; {}", w.said())).unwrap_or_default());
            }
            None => {
                let _ = writeln!(out, "  {}, at {}{}", pairs(c), place(c), sited(c));
            }
        }
    }
    // A run that lies in a floor or a wall along its length is no hole: it never comes out (call 179, C5).
    let laid = found.laid_in();
    let _ = writeln!(out, "Embedded in a floor or a wall (no hole to cut): {}{}", laid.len(), assumed(&laid));
    for c in &laid {
        let joist = c.on_a_joist.map(|by| format!("; it lies on a joist, {} to clear it", buildos_world::units::inches_said(by))).unwrap_or_default();
        let _ = writeln!(out, "  {}, at {}{joist}{}", pairs(c), place(c), sited(c));
    }
    // What is in the way of a wall that comes down is not a clash (it is gone when the work
    // is done); it is counted apart, and only where a wall is to demolish (call 160).
    let in_the_way = clash::in_the_way(job)?;
    if !in_the_way.is_empty() {
        let _ = writeln!(out, "In the way of demolition: {}", in_the_way.len());
        for w in &in_the_way {
            let _ = writeln!(out, "  {} [{}] is in {} [{}], which comes down, at ({}, {}, {}): cap it, reroute it or take it out", w.thing_name, w.thing, w.wall_name, w.wall, view::num(w.at[0]), view::num(w.at[1]), view::num(w.at[2]));
        }
    }
    match clearance {
        None => {
            let _ = writeln!(out, "Closer than a clearance: not asked for (--clearance \"2 in\")");
        }
        Some(asked) => {
            let _ = writeln!(out, "Closer than {}: {}{}", inches(asked), close.len(), assumed(&close));
            for c in &close {
                let _ = writeln!(out, "  {}: {} apart, at {}{}", pairs(c), inches(c.by.unwrap_or(0.0)), place(c), sited(c));
            }
        }
    }
    let _ = writeln!(out, "Tested: {} element{}", found.tested, if found.tested == 1 { "" } else { "s" });
    if !found.left_out.is_empty() {
        let _ = writeln!(out, "Not tested: {}", found.left_out.len());
        for (path, why) in &found.left_out {
            let _ = writeln!(out, "  {path}: {why}");
        }
    }
    let _ = writeln!(out, "Never tested:");
    for note in clash::NEVER_TESTED {
        let _ = writeln!(out, "  {note}");
    }
    if clash::has_framing(job) {
        let _ = writeln!(out, "  {}", clash::FRAMING_NOT_TESTED);
    }
    Ok(out)
}

/// What the building comes to: each storey's walls and floors, then each system's runs by
/// kind and size, its fittings by kind, and what is set on it. The same figures the sheet window shows.
/// What the soffit taken off as length times overhang counts at its corners (call 191 items 12 and 17): corners where two runs meet are in
/// both, an inside corner is in neither, and the net is how much more the formula gives than the roof has.
pub(super) fn soffit_corner_figures(corners: &[buildos_world::trim::Corner]) -> (usize, f64, usize, f64) {
    let (twice, none): (Vec<_>, Vec<_>) = corners.iter().partition(|c| !c.inside);
    (twice.len(), twice.iter().map(|c| c.area).sum(), none.len(), none.iter().map(|c| c.area).sum())
}

pub(super) fn corner_count(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}

pub(super) fn soffit_corners_said(corners: &[buildos_world::trim::Corner]) -> String {
    let (n, a, m, b) = soffit_corner_figures(corners);
    if m == 0 {
        return format!("each corner where two runs meet in both: {}, {} SF in all", corner_count(n, "corner"), view::figure2(a));
    }
    format!("each corner where two runs meet in both ({}, {} SF in two runs) and the square at each inside corner in neither ({}, {} SF), so it gives {} SF more than the roof has", corner_count(n, "corner"), view::figure2(a), corner_count(m, "inside corner"), view::figure2(b), view::figure2(a - b))
}

pub(super) fn soffit_corners_said_priced(corners: &[buildos_world::trim::Corner]) -> String {
    let (n, a, m, b) = soffit_corner_figures(corners);
    if m == 0 {
        return format!("{} SF is corner counted in two runs ({})", view::figure2(a), corner_count(n, "corner"));
    }
    format!("{} SF is corner counted in two runs ({}) and {} SF at the {} is counted in neither: the lines price {} SF more than the roof has", view::figure2(a), corner_count(n, "corner"), view::figure2(b), corner_count(m, "inside corner"), view::figure2(a - b))
}

/// The outside trim's figures, each as the model works it out (call 185): the same figures a cost line's quantity reads.
pub(super) fn trim_said(job: &mut buildos_world::Job) -> String {
    use buildos_world::trim;
    use buildos_world::{Kind, Measure, Node};
    let figures = trim::figures(job);
    let corners = trim::soffit_corners(&mut job.world);
    let shown = |d: &buildos_world::Derived, unit: &str| match d.value {
        Some(v) => format!("{}{} {unit}", d.status.flag().trim_end(), view::num(v)),
        None => format!("? Unknown ({})", if d.note.is_empty() { "not worked out" } else { d.note.as_str() }),
    };
    // Each thing's name, its kind and, for an eave or a rake, its length.
    let mut info: std::collections::HashMap<String, (String, Kind, String)> = std::collections::HashMap::new();
    for f in &figures {
        if info.contains_key(&f.path) {
            continue;
        }
        let Some(e) = job.find(&f.path) else { continue };
        let name = job.world.get::<Node>(e).map(|n| n.name.clone()).unwrap_or_else(|| f.path.clone());
        let kind = job.world.get::<Kind>(e).copied().unwrap_or(Kind::Wall);
        let length = match job.world.get::<Measure>(e).and_then(|m| m.0.get("true_length")) {
            Some(d) => shown(d, "LF"),
            None => "? Unknown".to_string(),
        };
        info.insert(f.path.clone(), (name, kind, length));
    }
    let mut out = String::new();
    let _ = writeln!(out, "Outside trim, from what is drawn. Not priced here: a line item names the figure it is priced by.");
    let _ = writeln!(out, "(~ is assumed, ? is not known; a corner is counted on both its walls.)");
    let section = |out: &mut String, title: &str, names: &[&str], kinds: &[Kind]| {
        let mine: Vec<&trim::Figure> = figures.iter().filter(|f| names.contains(&f.name) && info.get(&f.path).is_some_and(|i| kinds.contains(&i.1))).collect();
        if mine.is_empty() {
            return;
        }
        let _ = writeln!(out, "{title}");
        let mut seen: Vec<&str> = Vec::new();
        for f in mine {
            if seen.contains(&f.path.as_str()) {
                continue;
            }
            seen.push(&f.path);
            let of = |name: &str| figures.iter().find(|g| g.path == f.path && g.name == name).map(|g| &g.figure);
            let said = match f.name {
                trim::OVERHANG => {
                    let d = &f.figure;
                    // Where two runs of soffit meet, the square at the corner is in both when soffit is taken as length times overhang; at an
                    // inside corner it is in neither.
                    let at = |inside: bool| corners.iter().filter(|c| c.inside == inside && (c.a == f.path || c.b == f.path)).map(|c| c.area).collect::<Vec<_>>();
                    let square = |areas: &[f64]| view::num((areas.iter().sum::<f64>() * 10_000.0).round() / 10_000.0);
                    let mut said = match d.value {
                        Some(feet) => format!("{}, {}{} overhang.", info[&f.path].2, d.status.flag().trim_end(), units::length_said(feet)),
                        None => format!("{}, overhang {}.", info[&f.path].2, shown(d, "ft")),
                    };
                    for (areas, what) in [(at(false), "Corners counted twice"), (at(true), "Inside corners not counted")] {
                        if !areas.is_empty() {
                            said.push_str(&format!(" {what}: {} SF.", square(&areas)));
                        }
                    }
                    // The wall the overhang is measured from, by its number.
                    if let Some(wall) = d.inputs.iter().find(|i| i.starts_with("wall-")).and_then(|i| i.split('#').next()).filter(|_| d.value.is_some()) {
                        said.push_str(&format!(" Overhang from {wall}."));
                    }
                    said
                }
                trim::OUTSIDE_CORNERS => {
                    let (n, l) = (of(trim::OUTSIDE_CORNERS), of(trim::CORNER_BOARD_LENGTH));
                    format!("outside corners {}; corner board {}", n.map(|d| shown(d, "EA")).unwrap_or_default(), l.map(|d| shown(d, "LF")).unwrap_or_default())
                }
                _ => format!("casing {}", shown(&f.figure, "LF")),
            };
            let _ = writeln!(out, "  {} [{}]: {said}", info[&f.path].0, f.path);
        }
    };
    section(&mut out, "Eaves and rakes:", &[trim::OVERHANG], &[Kind::Eave, Kind::Rake]);
    if !corners.is_empty() {
        let _ = writeln!(out, "  Soffit is length times overhang, plus waste. That counts {}.", soffit_corners_said(&corners));
    }
    section(&mut out, "Walls:", &[trim::OUTSIDE_CORNERS], &[Kind::Wall]);
    section(&mut out, "Windows and doors:", &[trim::CASING_LENGTH], &[Kind::Window, Kind::Door]);
    if figures.is_empty() {
        let _ = writeln!(out, "Nothing drawn has outside trim to work out: no eave, rake, wall, window or door.");
    }
    out
}

/// Each wall's gable, as the model works it out (call 192): the same figure a cost line's quantity reads.
pub(super) fn gable_said(job: &mut buildos_world::Job) -> String {
    use buildos_world::{gable, Node};
    let figures = gable::figures(job);
    let mut out = String::new();
    let _ = writeln!(out, "Gable ends, from what is drawn: each wall under a rake, or under the high edge of a shed roof. Price one with \"net area + gable area\" on a line item. The frame of a gable is not counted.");
    let _ = writeln!(out, "(~ is assumed, ? is not known; a top is how far along the wall's line from its first end, and how high above the datum.)");
    if figures.is_empty() {
        let _ = writeln!(out, "Nothing drawn has a wall.");
    }
    for g in &figures {
        let name = job.find(&g.path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| g.path.clone());
        let d = &g.area;
        match d.value {
            Some(v) if g.top.is_empty() => {
                let _ = writeln!(out, "  {name} [{}]: {}", g.path, if g.why.is_empty() { format!("{}{} SF", d.status.flag().trim_end(), view::num(v)) } else { format!("{}none: {}", match d.status.flag().trim_end() { "" => String::new(), flag => format!("{flag} ") }, g.why) });
            }
            Some(v) => {
                let top: Vec<String> = g.top.iter().map(|(s, z)| format!("({}, {})", view::num((s * 10_000.0).round() / 10_000.0), view::num((z * 10_000.0).round() / 10_000.0))).collect();
                let _ = writeln!(out, "  {name} [{}]: gable {}{} SF; top {} ft", g.path, d.status.flag().trim_end(), view::num(v), top.join(" "));
                if !d.note.is_empty() {
                    let _ = writeln!(out, "      ! {}", d.note);
                }
                let _ = writeln!(out, "      rests on: {}", d.inputs.join(", "));
            }
            None => {
                let _ = writeln!(out, "  {name} [{}]: ? Unknown ({})", g.path, if d.note.is_empty() { "not worked out" } else { d.note.as_str() });
            }
        }
    }
    out
}

/// Where each piece of outside trim lies, one by one (call 184, step 1): only what a cost line prices.
pub(super) fn trim_pieces_said(job: &mut buildos_world::Job) -> String {
    use buildos_world::trim::{self, PieceKind};
    let laid = trim::lay(job);
    let flag = |s: Status| s.flag().trim_end();
    let point = |p: [f64; 3]| format!("({}, {}, {})", view::num(p[0]), view::num(p[1]), view::num(p[2]));
    let compass = |x: f64, y: f64| if x.abs() >= y.abs() { if x > 0.0 { "east" } else { "west" } } else if y > 0.0 { "north" } else { "south" };
    let looks = |f: [f64; 3]| {
        let (h, flat) = (f[0].hypot(f[1]), f[2].abs() < 1e-6);
        if flat {
            format!("looks {}", compass(f[0], f[1]))
        } else if h < 0.05 {
            if f[2] < 0.0 { "looks down".to_string() } else { "looks up".to_string() }
        } else {
            format!("looks {} and out toward the {}", if f[2] < 0.0 { "down" } else { "up" }, compass(f[0], f[1]))
        }
    };
    let mut out = String::new();
    let _ = writeln!(out, "Outside trim, piece by piece. A piece is drawn only where a line item prices it, and the pieces of a kind add up to what the line prices.");
    let _ = writeln!(out, "(~ is assumed, ? is not known. Places are in feet: east, north, up. A piece's from and to are the middle of its back, the side against what it is fixed to; width is across its face, thick is out from the wall or roof.)");
    for kind in PieceKind::ALL {
        let mine: Vec<&trim::Piece> = laid.pieces.iter().filter(|p| p.kind == kind).collect();
        if mine.is_empty() {
            continue;
        }
        let _ = writeln!(out, "{}:", { let w = kind.words(); let mut c = w.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() });
        for p in mine {
            let name = job.find(&p.of).and_then(|e| job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| p.of.clone());
            let long = ((p.to[0] - p.from[0]).powi(2) + (p.to[1] - p.from[1]).powi(2) + (p.to[2] - p.from[2]).powi(2)).sqrt();
            let _ = writeln!(out, "  {name} [{}], priced by \"{}\": {}{} LF from {} to {}; {}; {} wide, {} thick ({})", p.of, p.line, flag(p.status), view::num((long * 10_000.0).round() / 10_000.0), point(p.from), point(p.to), looks(p.face), trim::lay::inches_said(p.width), trim::lay::inches_said(p.thickness), p.sized_from);
        }
    }
    let mut any = false;
    for kind in PieceKind::ALL {
        let priced = laid.priced.iter().find(|(k, _)| *k == kind).and_then(|(_, q)| *q);
        let no_figure = laid.no_figure_of(kind);
        let mine: Vec<&trim::Piece> = laid.pieces.iter().filter(|p| p.kind == kind).collect();
        if priced.is_none() && no_figure == 0 {
            continue;
        }
        if !any {
            let _ = writeln!(out, "Each kind's pieces beside what its lines price:");
            any = true;
        }
        let area = kind.unit() == "SF";
        let sum: f64 = mine.iter().map(|p| ((p.to[0] - p.from[0]).powi(2) + (p.to[1] - p.from[1]).powi(2) + (p.to[2] - p.from[2]).powi(2)).sqrt() * if area { p.width } else { 1.0 }).sum();
        let drawn = format!("{} piece{} {} to {} {}", mine.len(), if mine.len() == 1 { "" } else { "s" }, if mine.len() == 1 { "comes" } else { "come" }, view::figure2(sum), kind.unit());
        let lacking = if no_figure == 0 { String::new() } else { format!("; {} of its lines Unknown", no_figure) };
        match priced {
            // The lines price it and every one has no figure: "no figure", not nothing (call 191 item 11).
            None => {
                let _ = writeln!(out, "  {}: {drawn}; the lines price Unknown: {no_figure} of its lines Unknown (see what is left out)", kind.words());
            }
            Some(priced) => {
                // The same to the cent is the same: both are said as the estimate says them, to 2 places (call 191 item 13).
                let cents = |x: f64| (x * 100.0).round();
                let same = cents(sum) == cents(priced);
                let short = if !same && priced > sum { format!(": {} {} of what the lines price is not drawn", view::figure2(priced - sum), kind.unit()) } else { String::new() };
                let _ = writeln!(out, "  {}: {drawn}; the lines price {} {}{lacking}{}{short}", kind.words(), view::figure2(priced), kind.unit(), if same { "" } else { " (they differ: see what is left out)" });
            }
        }
    }
    // Where two runs of soffit meet at a corner, the soffit taken off as length times overhang counts the corner in both (call 191 item 12).
    {
        let drawn_soffit: std::collections::HashSet<&str> = laid.pieces.iter().filter(|p| matches!(p.kind, PieceKind::Soffit | PieceKind::RakeSoffit)).map(|p| p.of.as_str()).collect();
        let both: Vec<_> = trim::soffit_corners(&mut job.world).into_iter().filter(|c| drawn_soffit.contains(c.a.as_str()) && drawn_soffit.contains(c.b.as_str())).collect();
        if !both.is_empty() {
            let _ = writeln!(out, "  Of the soffit the lines price, {}: that is how soffit is taken off, the length of the edges times the overhang, and the pieces drawn overlap at the corners that are counted twice.", soffit_corners_said_priced(&both));
        }
    }
    if laid.pieces.is_empty() && laid.left_out.is_empty() {
        let _ = writeln!(out, "No line item prices any outside trim here, so no piece is drawn.");
    }
    if !laid.left_out.is_empty() {
        let _ = writeln!(out, "Left out:");
        for l in &laid.left_out {
            let _ = writeln!(out, "  {l}");
        }
    }
    out
}

/// What carries the building, for the engineer: what the world says, shown.
pub(super) fn structure(job: &mut buildos_world::Job) -> String {
    use buildos_world::structure::{self, word};
    let s = structure::structure(job);
    let mut out = String::new();
    let _ = writeln!(out, "What carries the building. Every size here is what was typed on a type: nothing in this program sizes a beam, a post or a footing.");
    for level in &s.levels {
        if level.walls.is_empty() && level.members.is_empty() {
            continue;
        }
        let _ = writeln!(out, "Level {} [{}]", level.name, level.path);
        for w in &level.walls {
            let _ = writeln!(out, "  {} [{}] {}; bearing: {}", w.name, w.path, w.how, w.bearing);
        }
        for m in &level.members {
            let _ = writeln!(out, "  {} [{}] ({}): {}", capital(&m.name), m.path, m.type_called, m.what);
            let _ = writeln!(out, "    size {} ({}: {})", m.size, word(m.status), m.source);
        }
    }
    if s.members == 0 {
        let _ = writeln!(out, "No beam, post or pad footing is in the job.");
    } else if s.to_size == 0 {
        let _ = writeln!(out, "Members whose size is not Known: none. All {} sizes are Known.", s.members);
    } else {
        let _ = writeln!(out, "Members whose size is not Known: {} of {}: to be sized by an engineer before it is built or priced firm.", s.to_size, s.members);
    }
    out
}
