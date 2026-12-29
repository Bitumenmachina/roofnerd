use super::*;

/// What can only be checked once every element is in: an opening is under a wall, a wall
/// and a floor are under a storey, a run and a placed thing are under a storey too, a type is under the job and says what it is a type of,
/// a type named is a type of the right sort, a top level named is a storey, and a system
/// named is a system in the job.
pub fn check_whole(job: &mut Job) -> Result<(), String> {
    // What is to be demolished is gone when the work is done: a new wall may stand
    // where it stood (call 148).
    let gone = crate::components::demolished(&mut job.world);
    let tree = Tree::of(&mut job.world);
    let kinds = &tree.kinds;
    let classed: HashMap<String, String> = {
        let mut q = job.world.query::<(&Node, &SystemInfo)>();
        q.iter(&job.world).map(|(n, s)| (n.path.clone(), s.classification.clone())).collect()
    };
    // Each wall's storey, its line, and how high it stands where that is entered outright.
    // Each wall with a line: its storey, its centre line, its thickness (none when its
    // type's is not known) and the heights it stands between, where both are known.
    let mut standing: Vec<(String, String, [P2; 2], f64, Option<(f64, f64)>)> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, Option<&InSystem>, Option<&Wall>, Option<&Opening>, Option<&Floor>, Option<&Segment>, Option<&Stood>)>();
    for (node, kind, in_system, wall, opening, floor, segment, column) in q.iter(&job.world) {
        let me = &node.path;
        let parent = node.parent.as_ref().and_then(|p| kinds.get(p)).copied();
        if kind.is_opening() && parent != Some(Kind::Wall) {
            return Err(format!("{me}: {kind:#} is an opening in a wall and has to be under one"));
        }
        if *kind == Kind::Room && parent != Some(Kind::Storey) {
            return Err(format!("{me}: a room is a space on a level and has to be directly under one"));
        }
        if *kind == Kind::RoomLine && parent != Some(Kind::Storey) {
            return Err(format!("{me}: a room line parts the rooms of a level and has to be directly under one"));
        }
        if matches!(kind, Kind::Wall | Kind::Floor | Kind::Footing) && parent != Some(Kind::Storey) {
            return Err(format!("{me}: {kind:#} stands on a level and has to be under one"));
        }
        if *kind == Kind::Drawing && parent != Some(Kind::Storey) {
            return Err(format!("{me}: a drawing is a plan of a level and has to be directly under one"));
        }
        if *kind == Kind::Prior && parent != Some(Kind::Job) {
            return Err(format!("{me}: a prior estimate is set against the whole job and has to be directly under it"));
        }
        if *kind == Kind::Bid && parent != Some(Kind::Job) {
            return Err(format!("{me}: a bid is on the job and has to be directly under it"));
        }
        if *kind == Kind::Storey && parent != Some(Kind::Job) {
            return Err(format!("{me}: a level is a floor of the building and has to be directly under the job, not under {}", node.parent.as_deref().unwrap_or("nothing")));
        }
        if *kind == Kind::Type {
            if parent != Some(Kind::Job) {
                return Err(format!("{me}: a type belongs to the whole job and has to be directly under it, not under {}", node.parent.as_deref().unwrap_or("nothing")));
            }
            let sorts = [tree.wall_types.contains_key(me), tree.floor_types.contains_key(me), tree.opening_types.contains_key(me), tree.segment_types.contains_key(me), tree.items.contains(me)].into_iter().filter(|x| *x).count();
            if sorts != 1 {
                return Err(format!("{me}: a type is one sort of type (of a wall, a floor, a door or a window, or a run) or an item to place; this one carries {sorts}"));
            }
        }
        if let Some(named) = in_system.and_then(|s| s.0.value.as_ref()) {
            if kinds.get(named) != Some(&Kind::System) {
                // The systems it has, by name, to pick one from (contract 542F).
                let mut have: Vec<(&String, &Kind)> = kinds.iter().filter(|(_, k)| **k == Kind::System).collect();
                have.sort_by(|a, b| a.0.cmp(b.0));
                let have = if have.is_empty() { "it has none".to_string() } else { format!("it has {}", have.iter().map(|(p, _)| format!("{:?}", tree.called(p))).collect::<Vec<_>>().join(", ")) };
                return Err(format!("{me}: says it belongs to {named:?}, which is not a system in this job: {have}"));
            }
            // A duct does not carry water. A fixture, equipment or a fitting can be on any system.
            let goes_on = run_goes_on(*kind);
            if let Some(class) = classed.get(named).filter(|c| !goes_on.is_empty() && !goes_on.contains(&c.as_str())) {
                return Err(format!("{me}: a {} is on {named}, which is a {class} system; a {} goes on: {}", kind.stem(), kind.stem(), goes_on.join(", ")));
            }
        }
        if let Some(w) = wall {
            if let (Some(line), Some(storey)) = (w.line_ft(), node.parent.as_ref()) {
                // Its body, not the line it was drawn on: the centre line lies to the
                // left of the drawn line by what its `location` says.
                let (thick, centre) = match wall_section(&tree, w) {
                    Ok((thickness, layers, _)) => {
                        let off = walls::centre(thickness, &layers, w.location);
                        let length = geom::dist(line[0], line[1]).max(1.0e-12);
                        let left = [-(line[1][1] - line[0][1]) / length * off, (line[1][0] - line[0][0]) / length * off];
                        (thickness, [[line[0][0] + left[0], line[0][1] + left[1]], [line[1][0] + left[0], line[1][1] + left[1]]])
                    }
                    Err(_) => (0.0, line),
                };
                // Where it stands, however its top is said: by a height or by a level.
                let heights = wall_heights(&tree, me, w);
                // A footing lies below its base by its depth; a wall stands up from it. So a
                // wall on its footing, on the same line, is two things one over the other.
                let stands = heights.base.ok().zip(heights.height.ok()).map(|(b, h)| if *kind == Kind::Footing { (b - h, b) } else { (b, b + h) });
                standing.push((me.clone(), storey.clone(), centre, thick, stands));
            }
            if let Some(p) = &w.type_name.value {
                if !tree.wall_types.contains_key(p) {
                    return Err(format!("{me}: its type is {p:?}, which is not a {} type in this job", if *kind == Kind::Footing { "footing" } else { "wall" }));
                }
            }
            if let Some(p) = w.top_level.as_ref().and_then(|t| t.value.as_ref()) {
                if kinds.get(p) != Some(&Kind::Storey) {
                    return Err(format!("{me}: its top level is {p:?}, which is not a level in this job"));
                }
            }
        }
        if let Some(p) = opening.and_then(|o| o.type_name.value.as_ref()) {
            match tree.opening_types.get(p) {
                None => return Err(format!("{me}: its type is {p:?}, which is not a door or window type in this job")),
                Some(t) if t.category != *kind => return Err(format!("{me}: is {kind:#}, but its type, {p}, is {:#}'s", t.category)),
                Some(t) => {
                    if let Some((opens, _)) = t.opens().filter(|_| opening.is_some_and(|o| o.hinge.is_some() || o.swing.is_some())) {
                        return Err(no_hand_as(me, opens));
                    }
                }
            }
        }
        if let Some(p) = floor.and_then(|f| f.type_name.value.as_ref()) {
            if !tree.floor_types.contains_key(p) {
                return Err(format!("{me}: its type is {p:?}, which is not a floor type in this job"));
            }
        }
        if let Some(p) = segment.and_then(|r| r.type_name.value.as_ref()) {
            match tree.segment_types.get(p) {
                None => return Err(format!("{me}: its type is {p:?}, which is not a run type in this job")),
                Some(t) if t.category != *kind => return Err(format!("{me}: is {kind:#}, but its type, {p}, is {:#}'s", t.category)),
                Some(_) => {}
            }
        }
        if let Some(p) = column.and_then(|c| c.type_name.value.as_ref()) {
            match tree.segment_types.get(p) {
                None => return Err(format!("{me}: its type is {p:?}, which is not a {} type in this job", kind.said())),
                Some(t) if t.category != *kind => return Err(format!("{me}: is {kind:#}, but its type, {p}, is {:#}'s", t.category)),
                Some(_) => {}
            }
        }
        // A run's heights and a placed thing's are above the storey it is under.
        if (kind.is_segment() || kind.is_placed() || kind.is_framing()) && tree.storey_of(me).is_none() {
            return Err(format!("{me}: {kind:#} is set at a height above a level and has to be under one"));
        }
    }
    // One wall drawn over another on a storey is the same wall counted twice. Two that
    // stand one over the other (a wall on a knee wall) are two walls.
    standing.sort_by(|x, y| x.0.cmp(&y.0));
    for (i, (a, storey, line, thick, stands)) in standing.iter().enumerate() {
        for (b, other, its, as_thick, theirs) in &standing[i + 1..] {
            let tol = crate::check::FIT_TOLERANCE_FT;
            if gone.contains(a) != gone.contains(b) {
                continue;
            }
            // Where each stands, above the datum: walls on two storeys are compared too
            // (a wall held up to the roof and another on the floor above, on one line).
            // Where that is not known, walls of one storey are taken to stand together
            // and walls of two storeys apart.
            match (stands, theirs) {
                (Some((lo, hi)), Some((lo2, hi2))) => {
                    if *hi <= lo2 + tol || *hi2 <= lo + tol {
                        continue;
                    }
                }
                _ if storey != other => continue,
                _ => {}
            }
            if let Some(shared) = bodies_overlap(*line, *thick, *its, *as_thick) {
                // Said in the words of what the two are (a footing is held as a wall is).
                let what = if b.starts_with("footing") { "footing" } else { "wall" };
                return Err(format!("{b}: lies along {a} for {}: one {what} drawn over another would be counted twice", crate::units::length_said(shared)));
            }
        }
    }
    Ok(())
}

/// How far a wall is clear along its line, between the near faces of the walls it meets at its ends, in feet from its first end;
/// and which wall stands at each. An end nothing meets is clear to the end.
struct Clear<'a> {
    from: f64,
    to: f64,
    met: [Option<&'a str>; 2],
}

/// The same for one wall of those that stand: where they are cut at its ends (`walls::cap`). None where it cannot be placed.
fn clear_of_what_it_meets<'a>(standing: &[(&'a str, Option<&str>, walls::PlanWall)], wall: &str, tol: f64) -> Option<Clear<'a>> {
    let (_, level, me) = standing.iter().find(|s| s.0 == wall)?;
    let here: Vec<&(&str, Option<&str>, walls::PlanWall)> = standing.iter().filter(|s| s.1 == *level).collect();
    let list: Vec<walls::PlanWall> = here.iter().map(|s| s.2.clone()).collect();
    let i = here.iter().position(|s| s.0 == wall)?;
    let way = (me.end - me.start).unit();
    let along = |at_end: bool| walls::cap(&list, i, at_end, tol).into_iter().map(move |p| (p - me.start).dot(way));
    let met = |at_end: bool| walls::meets(&list, i, at_end, tol).into_iter().find(|&j| (list[j].end - list[j].start).unit().cross(way).abs() > 0.05).map(|j| here[j].0);
    let (from, to) = (along(false).fold(0.0, f64::max), along(true).fold(me.start.dist(me.end), f64::min));
    Some(Clear { from, to, met: [met(false), met(true)] })
}

/// An opening refused at an end of its wall, by its place in the list of faults, and where its center can go, along the wall's line.
struct Stopped {
    at: usize,
    wall: String,
    /// Or, where it is wider than what is clear, how much is.
    goes: Result<f64, f64>,
    far: bool,
}

impl Stopped {
    fn of(at: usize, wall: &str, clear: &Option<Clear>, wide: f64, far: bool) -> Option<Stopped> {
        let c = clear.as_ref()?;
        let goes = if c.to - c.from < wide - 1.0e-9 { Err(c.to - c.from) } else { Ok(if far { c.to - wide / 2.0 } else { c.from + wide / 2.0 }) };
        Some(Stopped { at, wall: wall.to_string(), goes, far })
    }

    /// "; its center can be 33 ft 9 in along the wall at most, 34 ft from the outside corner".
    fn said(&self, outside: &HashMap<String, crate::editing::taped::OutsideFace>) -> String {
        let said = crate::units::length_said;
        match self.goes {
            Err(clear) => format!("; the wall is clear for {} and it does not fit", said(clear)),
            Ok(center) => {
                let corner = outside.get(&self.wall).filter(|f| f.before > crate::check::FIT_TOLERANCE_FT).map(|f| format!(", {} from the outside corner", said(center + f.before))).unwrap_or_default();
                format!("; its center can be {} along the wall at {}{corner}", said(center), if self.far { "most" } else { "least" })
            }
        }
    }
}

/// What may not be drawn, and is said of a job that already has it (call 179, B5 and B6): an
/// opening past the end of its wall or over another opening in it; two floors of one level in
/// each other; two beams, two posts or two pad footings in one place. Each is a thing counted
/// twice, or hung where there is no wall, as two walls on one line are. Each comes as a key
/// (the thing and which fault) and the sentence. A job saved before that holds one still opens
/// and still says it (`check` prints these); what an edit may not do is bring one in
/// (`editing::all_or_nothing` refuses a fault the job did not have).
pub fn drawn_faults(job: &mut Job) -> Vec<(String, String)> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let gone = crate::components::demolished(&mut job.world);
    let tree = Tree::of(&mut job.world);
    let w = &job.world;
    let mut out: Vec<(String, String)> = Vec::new();
    let mut nodes: Vec<(&Node, Entity)> = job.order.iter().filter_map(|&e| w.get::<Node>(e).map(|n| (n, e))).collect();
    nodes.sort_by(|x, y| x.0.path.cmp(&y.0.path));
    // Openings: within the wall, clear of the walls it meets at its ends (contract 538A), clear of one another.
    let standing: Vec<(&str, Option<&str>, walls::PlanWall)> = nodes
        .iter()
        .filter(|(n, e)| w.get::<Kind>(*e) == Some(&Kind::Wall) && !gone.contains(&n.path))
        .filter_map(|(n, e)| Some((n.path.as_str(), tree.storey_of(&n.path), plan_wall(&tree, &n.path, w.get::<Wall>(*e)?).ok()?.0)))
        .collect();
    let mut stopped: Vec<Stopped> = Vec::new();
    // And clear of the end of a wall that ends on the side of its wall (contract 543K).
    let ended_on = standing::ends_on(&standing, tol);
    let apart = standing::apart_in(&tree);
    let mut across: Vec<standing::Across> = Vec::new();
    for (n, e) in &nodes {
        if w.get::<Kind>(*e) != Some(&Kind::Wall) {
            continue;
        }
        let Some(line) = w.get::<Wall>(*e).and_then(|c| c.line_ft()) else { continue };
        let length = geom::dist(line[0], line[1]);
        let wall_high = w.get::<Wall>(*e).and_then(|c| plan_wall(&tree, &n.path, c).ok()).map(|(placed, _, _, _)| placed.top - placed.base);
        let mut spans: Vec<(&str, [f64; 4])> = Vec::new();
        let clear = clear_of_what_it_meets(&standing, &n.path, tol);
        for (c, ce) in &nodes {
            if c.parent.as_deref() != Some(n.path.as_str()) || !w.get::<Kind>(*ce).is_some_and(|k| k.is_opening()) {
                continue;
            }
            // (An opening to demolish is no hole in the wall that is built: the wall's figures leave it out,
            // and a new one may stand where it stood.)
            if gone.contains(&c.path) {
                continue;
            }
            let Some(o) = w.get::<Opening>(*ce) else { continue };
            let Some(span) = hole_of(&tree, &c.path, o).0.span else { continue };
            let [from, to, _, head] = span;
            // A door or a window does not go above the top of its wall (call 180, C5).
            if let Some(high) = wall_high {
                if head > high + tol {
                    out.push((format!("{} over the top", c.path), format!("{}: head at {}, wall is {}", c.path, ft_in_said(head), ft_in_said(high))));
                }
            }
            if from < -tol {
                out.push((format!("{} off the start", c.path), format!("{} starts {} before the start of its wall: an opening lies within its wall", c.path, crate::units::length_said(-from))));
                stopped.extend(Stopped::of(out.len() - 1, &n.path, &clear, to - from, false));
            } else if to > length + tol {
                out.push((format!("{} off the end", c.path), format!("{} ends {} along a wall {} long: an opening lies within its wall", c.path, crate::units::length_said(to), crate::units::length_said(length))));
                stopped.extend(Stopped::of(out.len() - 1, &n.path, &clear, to - from, true));
            } else if let Some(open) = clear.as_ref().filter(|open| from < open.from - tol || to > open.to + tol) {
                let (far, by, met) = if from < open.from - tol { (false, open.from - from, open.met[0]) } else { (true, to - open.to, open.met[1]) };
                out.push((format!("{} in the wall its wall meets", c.path), format!("{}: its jamb is {} inside {}", c.path, crate::units::length_said(by), met.map_or("the wall its wall meets".to_string(), |p| tree.called(p)))));
                stopped.extend(Stopped::of(out.len() - 1, &n.path, &clear, to - from, far));
            }
            for (other, s) in &spans {
                if from < s[1] && s[0] < to && span[2] < s[3] && s[2] < span[3] {
                    out.push((format!("{} over {other}", c.path), format!("{} overlaps {other}", c.path)));
                }
            }
            spans.push((c.path.as_str(), span));
        }
        let base = standing.iter().find(|s| s.0 == n.path).map_or(0.0, |s| s.2.base);
        let ends = ended_on.get(&n.path).map(Vec::as_slice).unwrap_or(&[]);
        for (path, span) in &spans {
            let at_its_height = |low: f64, high: f64| low < span[3] - tol && high > span[2] + tol;
            let there = |e: &&standing::EndsOn| at_its_height(e.base - base, e.top - base);
            for met in ends.iter().filter(there).filter(|e| span[0] < e.to - tol && span[1] > e.from + tol) {
                let taken: Vec<(f64, f64)> = ends.iter().filter(there).map(|e| (e.from, e.to)).chain(spans.iter().filter(|(p, s)| p != path && at_its_height(s[2], s[3])).map(|(_, s)| (s[0], s[1]))).collect();
                out.push((format!("{path} across {}", met.wall), format!("{path}: {} ends in it", standing::with_a_verb(&apart, &tree, &met.wall))));
                across.push(standing::Across::of(out.len() - 1, &n.path, (span[0] + span[1]) / 2.0, span[1] - span[0], clear.as_ref().map_or((0.0, length), |c| (c.from, c.to)), &taken, tol));
            }
        }
    }
    // Floors of one level: none in another.
    let floors: Vec<(&str, Option<&str>, Vec<P2>)> = nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&Kind::Floor)).filter_map(|(n, e)| Some((n.path.as_str(), n.parent.as_deref(), w.get::<Floor>(*e)?.boundary_ft()?))).collect();
    for (i, (a, level, ring)) in floors.iter().enumerate() {
        for (b, other, its) in &floors[i + 1..] {
            if level == other && gone.contains(*a) == gone.contains(*b) && rings_overlap(ring, its) {
                out.push((format!("{b} over {a}"), format!("{b} and {a} cover the same ground on one level: two floors in one place would be counted twice")));
            }
        }
    }
    // Beams, posts and pad footings: not two in one place.
    // (Call 180, C4: for the length they share a line, within the width of the beam, and not only where one lies exactly on the other.)
    let beams: Vec<(&str, Option<&str>, [P2; 2], (f64, f64), f64)> = nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&Kind::Beam)).filter_map(|(n, e)| {
        let s = w.get::<Segment>(*e)?;
        let wide = tree.segment_types.get(s.type_name.value.as_deref()?).and_then(|t| t.width.feet()).unwrap_or(0.0);
        Some((n.path.as_str(), n.parent.as_deref(), s.line_ft()?, s.offsets_ft()?, wide))
    }).collect();
    for (i, (a, level, line, top, wide_a)) in beams.iter().enumerate() {
        for (b, other, its, their_top, wide_b) in &beams[i + 1..] {
            if level != other || gone.contains(*a) != gone.contains(*b) {
                continue;
            }
            let (la, lb) = (geom::dist(line[0], line[1]), geom::dist(its[0], its[1]));
            if la <= tol || lb <= tol {
                continue;
            }
            let (u, v) = ([(line[1][0] - line[0][0]) / la, (line[1][1] - line[0][1]) / la], [(its[1][0] - its[0][0]) / lb, (its[1][1] - its[0][1]) / lb]);
            // On one line: running within a degree of the same way, their lines within a beam's width of one another.
            if (u[0] * v[1] - u[1] * v[0]).abs() > 0.017_452_406_437_283_512 {
                continue;
            }
            let (along, across) = (|p: P2| (p[0] - line[0][0]) * u[0] + (p[1] - line[0][1]) * u[1], |p: P2| ((p[1] - line[0][1]) * u[0] - (p[0] - line[0][0]) * u[1]).abs());
            if across(its[0]).max(across(its[1])) > wide_a.max(*wide_b).max(tol) + tol {
                continue;
            }
            let (lo, hi) = (along(its[0]).min(along(its[1])).max(0.0), along(its[0]).max(along(its[1])).min(la));
            if hi - lo <= tol {
                continue;
            }
            // And at one height over what they share: the top of each at the two ends of the stretch.
            let height = |t: (f64, f64), len: f64, at: f64| t.0 + (t.1 - t.0) * (at / len);
            let flip = along(its[0]) > along(its[1]);
            let (theirs_at_lo, theirs_at_hi) = {
                let (s0, s1) = (along(its[0]), along(its[1]));
                let (first, second) = if flip { (their_top.1, their_top.0) } else { (their_top.0, their_top.1) };
                let (s_lo, s_hi) = (s0.min(s1), s0.max(s1));
                let on = |at: f64| first + (second - first) * ((at - s_lo) / (s_hi - s_lo).max(1.0e-12));
                (on(lo), on(hi))
            };
            if (height(*top, la, lo) - theirs_at_lo).abs() > tol || (height(*top, la, hi) - theirs_at_hi).abs() > tol {
                continue;
            }
            out.push((format!("{b} over {a}"), format!("{b} shares a line with {a} for {}: two beams in one place would be counted twice", ft_in_said(hi - lo))));
        }
    }
    for kind in [Kind::Post, Kind::PadFooting] {
        let columns: Vec<(&str, Option<&str>, P2, (f64, f64), [f64; 2])> = nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&kind)).filter_map(|(n, e)| {
            let c = w.get::<Stood>(*e)?;
            let (base, height) = (c.base_offset.feet()?, c.height.feet()?);
            // Its footprint: its type's width by its depth, or across for a round one or one with no depth.
            let t = tree.segment_types.get(c.type_name.value.as_deref()?);
            let across = t.and_then(|t| t.width.feet()).unwrap_or(0.0);
            let deep = t.and_then(|t| t.depth.as_ref().and_then(|d| d.feet())).unwrap_or(across);
            Some((n.path.as_str(), n.parent.as_deref(), c.at_ft()?, (base, base + height), [across, deep]))
        }).collect();
        for (i, (a, level, at, span, size)) in columns.iter().enumerate() {
            for (b, other, its, theirs, their_size) in &columns[i + 1..] {
                if level != other || gone.contains(*a) != gone.contains(*b) || !(span.0 < theirs.1 - tol && theirs.0 < span.1 - tol) {
                    continue;
                }
                // (Call 180, C4: pad footings whose plan areas overlap, not only the same point.)
                let overlap = if kind == Kind::PadFooting { (at[0] - its[0]).abs() < (size[0] + their_size[0]) / 2.0 - tol && (at[1] - its[1]).abs() < (size[1] + their_size[1]) / 2.0 - tol } else { false };
                if geom::dist(*at, *its) <= tol || overlap {
                    out.push((format!("{b} over {a}"), format!("{b} lies where {a} is: two {} in one place would be counted twice", if kind == Kind::Post { "posts" } else { "pad footings" })));
                }
            }
        }
    }
    if !stopped.is_empty() || !across.is_empty() {
        let outside = crate::editing::taped::outside_faces(job);
        for a in &across {
            out[a.at].1.push_str(&a.said(&outside));
        }
        for s in &stopped {
            let said = s.said(&outside);
            out[s.at].1.push_str(&said);
        }
    }
    out
}

/// Feet as a builder says them aloud: "4 ft", "11 ft 6 in".
pub(crate) fn ft_in_said(feet: f64) -> String {
    if (feet - feet.round()).abs() < 1.0e-6 {
        format!("{} ft", feet.round())
    } else {
        units::feet_as_ft_in(feet, 16).replacen("' ", " ft ", 1).replacen('"', " in", 1).trim_start_matches("0 ft ").to_string()
    }
}

/// What is drawn out of reach of what should carry it (call 179, B1): a room that reaches
/// past the floor of its level, and a wall that stands off a footing that has no wall on it.
/// Cautions, never refusals: the drawing may be what is meant, and `move --alone` leaves
/// exactly this. Each comes as a key and the sentence. A level with no floor drawn says
/// nothing of its rooms, and a footing with no wall near it says nothing.
pub fn reach_cautions(job: &mut Job) -> Vec<(String, String)> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let gone = crate::components::demolished(&mut job.world);
    let tree = Tree::of(&mut job.world);
    let outlines = room_outlines(job);
    let bodies = crate::carries::bodies(job);
    let apart = told_apart(job);
    let unroomed: Vec<(NoRoom, String)> = in_no_room(job).into_iter().map(|s| { let said = in_no_room_said(job, &s); (s, said) }).collect();
    let roofed_twice = roofed_twice_in(job);
    let w = &job.world;
    let mut out: Vec<(String, String)> = Vec::new();
    let mut nodes: Vec<(&Node, Entity)> = job.order.iter().filter_map(|&e| w.get::<Node>(e).map(|n| (n, e))).collect();
    nodes.sort_by(|x, y| x.0.path.cmp(&y.0.path));
    // Rooms and floors of one level.
    let floors: Vec<(&Node, Vec<P2>)> = nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&Kind::Floor)).filter_map(|(n, e)| Some((*n, w.get::<Floor>(*e)?.boundary_ft()?))).filter(|(n, _)| !gone.contains(&n.path)).collect();
    let inside = |p: P2, ring: &[P2]| crate::vif::inside(ring, p) || geom::point_to_outline(p, ring) <= tol;
    for (n, _) in nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&Kind::Room)) {
        let Some(poly) = outlines.get(&n.path) else { continue };
        let there: Vec<&(&Node, Vec<P2>)> = floors.iter().filter(|(f, _)| f.parent == n.parent).collect();
        if there.is_empty() || gone.contains(&n.path) {
            continue;
        }
        // How far each corner of the room is outside every floor of its level.
        let reach = |ring: Option<&Vec<P2>>| -> f64 {
            poly.iter()
                .map(|p| {
                    let rings: Vec<&Vec<P2>> = match ring {
                        Some(r) => vec![r],
                        None => there.iter().map(|(_, r)| r).collect(),
                    };
                    if rings.iter().any(|r| inside(*p, r)) { 0.0 } else { rings.iter().map(|r| geom::point_to_outline(*p, r)).fold(f64::MAX, f64::min) }
                })
                .fold(0.0, f64::max)
        };
        let past = reach(None);
        if past > tol {
            let nearest = there.iter().min_by(|a, b| reach(Some(&a.1)).total_cmp(&reach(Some(&b.1)))).map(|(f, _)| apart[&f.path].clone()).unwrap_or_default();
            out.push((format!("{} past its floor", n.path), format!("{} reaches {} past {nearest}: the floor is drawn smaller than the room (a wall was moved, or the floor was drawn short)", standing::with_a_verb(&apart, &tree, &n.path), ft_in_said(past))));
        }
    }
    // A space closed all round that no room of its level is in (538E).
    for space in &unroomed {
        out.push((format!("{} in no room at {},{}", space.0.storey, view::num(space.0.at[0]), view::num(space.0.at[1])), space.1.clone()));
    }
    // A floor or a roof that no longer reaches the walls under it, or reaches past them (call 180, B1): an edge
    // along a wall with no other wall between, the wall outside it by more than its thickness, or the edge
    // beyond a wall inside it by more than a floor's 2 ft or an eave's reach. A floor is looked at against the
    // walls of its own level, a roof against the walls that go with it (`held_to_roof`).
    {
        let roofs: Vec<(&Node, Vec<P2>)> = nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&Kind::Roof)).filter_map(|(n, e)| Some((*n, w.get::<Footprint>(*e)?.points_ft()?))).filter(|(n, _)| !gone.contains(&n.path)).collect();
        let several = bodies.iter().map(|b| b.storey.as_str()).collect::<std::collections::BTreeSet<_>>().len() > 1;
        let called = |path: &str, storey: &str| match (tree.names.get(path), tree.names.get(storey)) {
            (Some(n), Some(l)) if several && !l.is_empty() => format!("{n} on {l}"),
            (Some(n), _) => n.clone(),
            _ => path.to_string(),
        };
        // A floor laid by its walls that they no longer close round (call 460), and one that lies past every wall of its
        // level by more than a floor's 2 ft: where, and no wall blamed for it.
        for (n, e) in nodes.iter().filter(|(n, _)| !gone.contains(&n.path)) {
            let Some(f) = w.get::<Floor>(*e).filter(|f| f.follows() && !f.enclosed()) else { continue };
            let why = f.boundary.source.rsplit("; ").next().unwrap_or_default();
            let level = n.parent.as_deref().and_then(|l| tree.names.get(l)).filter(|l| !l.is_empty()).map(|l| format!(" on {l}")).unwrap_or_default();
            out.push((format!("{} by its walls", n.path), format!("{}{level} is on its last outline: {why}", n.name)));
        }
        let standing: Vec<crate::carries::Body> = bodies.iter().filter(|b| !gone.contains(&b.path)).cloned().collect();
        // Two roofs over the same ground: both are in the takeoff and in the price (call 542).
        for twice in &roofed_twice {
            out.push((format!("{} over {}", twice.roof.0, twice.over.0), twice.said()));
        }
        // One on its last outline is named once, above (call 543).
        let kept = |path: &str| nodes.iter().any(|(m, e)| m.path == path && w.get::<Floor>(*e).is_some_and(|f| f.last_outline_said().is_some()));
        for (n, ring) in floors.iter().filter(|(n, _)| !kept(&n.path)) {
            let walls: Vec<&crate::carries::Body> = standing.iter().filter(|b| Some(b.storey.as_str()) == n.parent.as_deref()).collect();
            // How far each edge is from the line of the wall it is beyond, by which it is called out, and from that wall's
            // outside face, which is what is said (calls 455 and 542).
            let mut past: Vec<Option<(f64, f64)>> = vec![None; ring.len()];
            for b in &walls {
                for (i, e) in crate::carries::edges_all(b, ring, &standing, false).into_iter().filter(|(_, e)| e.wall_inside && e.outward) {
                    past[i] = Some(past[i].map_or((e.across, e.past), |x| (x.0.min(e.across), x.1.min(e.past))));
                }
            }
            for (i, far) in past.iter().enumerate() {
                // No farther than the nearest wall of all, whichever way it runs: the back wall is not what an edge along a
                // slanted front lies past.
                let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                let nearest = |off: &dyn Fn(P2, &crate::carries::Body) -> f64| [p, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0], q].into_iter().map(|p| walls.iter().map(|b| off(p, b)).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
                let Some((_, face)) = far.filter(|(line, _)| line.min(nearest(&|p, b| geom::point_to_segment(p, b.line[0], b.line[1]))) > crate::carries::FLOOR_REACH_FT + tol) else { continue };
                let far = face.min(nearest(&|p, b| geom::point_to_outline(p, &body_ring(b))));
                let at = |p: P2| format!("{},{}", view::num(p[0]), view::num(p[1]));
                out.push((format!("{} past its walls at edge {}", n.path, i + 1), format!("{} reaches {} past its walls from {} to {}", standing::with_a_verb(&apart, &tree, &n.path), ft_in_said(far), at(p), at(q))));
            }
        }
        // A floor its walls still close round lies to them: a wall that stands past it is at no fault, and none is named for it.
        let at_its_walls = |path: &str| nodes.iter().any(|(m, e)| m.path == path && w.get::<Floor>(*e).is_some_and(|f| f.follows() && f.enclosed()));
        let things: Vec<(&Node, &Vec<P2>, bool)> = floors.iter().filter(|(n, _)| !at_its_walls(&n.path)).map(|(n, r)| (*n, r, false)).chain(roofs.iter().map(|(n, r)| (*n, r, true))).collect();
        for (thing, ring, is_roof) in things {
            let reach = nodes.iter().find(|(m, _)| m.path == thing.path).and_then(|(_, e)| w.get::<Footprint>(*e)).map_or(crate::carries::ROOF_REACH_FT, eave_reach);
            let others: Vec<&Vec<P2>> = roofs.iter().filter(|(n, _)| n.path != thing.path).map(|(_, r)| r).collect();
            for b in bodies.iter().filter(|b| !gone.contains(&b.path) && (is_roof || Some(b.storey.as_str()) == thing.parent.as_deref())) {
                let found = crate::carries::edges_all(b, ring, &bodies.iter().filter(|o| !gone.contains(&o.path)).cloned().collect::<Vec<_>>(), is_roof);
                let wrong = if is_roof { held_to_roof(b, ring, &found, reach, &others) } else { found.iter().map(|(_, e)| e).filter(|e| !e.wall_inside && e.across > b.thick + tol).min_by(|x, y| x.across.total_cmp(&y.across)) };
                let Some(e) = wrong else { continue };
                let name = &apart[&thing.path];
                let wall = called(&b.path, &b.storey);
                out.push((format!("{} off {}", b.path, thing.path), if e.wall_inside {
                    let most = if reach > crate::carries::ROOF_REACH_FT { "the overhang it was drawn with" } else { "the most a roof's eave is drawn out from a wall that goes with it" };
                    format!("{name} reaches {} past {wall}: more than {}, {most}", ft_in_said(e.past), ft_in_said(reach))
                } else {
                    format!("{wall} stands {} outside {name}: {name} no longer reaches it", ft_in_said(e.across))
                }));
            }
        }
    }
    // Footings with no wall on them, and a wall that stands off one.
    let several = bodies.iter().map(|b| b.storey.as_str()).collect::<std::collections::BTreeSet<_>>().len() > 1;
    let called = |path: &str, storey: &str| match (tree.names.get(path), tree.names.get(storey)) {
        (Some(n), Some(l)) if several && !l.is_empty() => format!("{n} on {l}"),
        (Some(n), _) => n.clone(),
        _ => path.to_string(),
    };
    for (n, e) in nodes.iter().filter(|(_, e)| w.get::<Kind>(*e) == Some(&Kind::Footing)) {
        let Some(line) = w.get::<Wall>(*e).and_then(|c| c.line_ft()) else { continue };
        let Some(level) = n.parent.as_deref() else { continue };
        if gone.contains(&n.path) {
            continue;
        }
        let flen = geom::dist(line[0], line[1]);
        if flen <= tol {
            continue;
        }
        let on_it = bodies.iter().any(|b| b.storey == level && !gone.contains(&b.path) && crate::carries::over(b.line, b.thick, line).is_some());
        if on_it {
            continue;
        }
        let (ux, uy) = ((line[1][0] - line[0][0]) / flen, (line[1][1] - line[0][1]) / flen);
        // The nearest wall of its level that runs along it, within 10 ft, and overlaps it.
        let mut near: Option<(f64, &crate::carries::Body)> = None;
        for b in bodies.iter().filter(|b| b.storey == level && !gone.contains(&b.path)) {
            let (bx, by) = (b.line[1][0] - b.line[0][0], b.line[1][1] - b.line[0][1]);
            let blen = bx.hypot(by);
            if blen <= tol || (ux * by - uy * bx).abs() / blen > 0.017_452_406_437_283_512 {
                continue;
            }
            let along = |p: P2| ux * (p[0] - line[0][0]) + uy * (p[1] - line[0][1]);
            let (lo, hi) = (along(b.line[0]).min(along(b.line[1])).max(0.0), along(b.line[0]).max(along(b.line[1])).min(flen));
            if hi - lo <= tol {
                continue;
            }
            let lateral = (ux * (b.line[0][1] - line[0][1]) - uy * (b.line[0][0] - line[0][0])).abs();
            if lateral <= 10.0 && near.map(|(l, _)| lateral < l).unwrap_or(true) {
                near = Some((lateral, b));
            }
        }
        if let Some((lateral, b)) = near {
            out.push((format!("{} off {}", b.path, n.path), format!("{} stands {} off {}, which has no wall on it: the footing was left where it was", called(&b.path, &b.storey), ft_in_said(lateral), apart[&n.path])));
        }
    }
    out
}

/// The edge of a roof that a wall going with it is wrongly placed from, of those that run along the wall (`found`); None where the
/// two are right, or where the wall does not go with this roof (call 499). A wall under the roof's plan is measured to the edge nearest
/// it, not to a far wing's: wrong where that is past the roof's reach. A wall outside the plan went with the roof only where it stands
/// off the outer side of an eave within the reach, and is under no other roof (`others`: their outlines).
fn held_to_roof<'a>(wall: &crate::carries::Body, ring: &[P2], found: &'a [(usize, crate::carries::EdgeOn)], reach: f64, others: &[&Vec<P2>]) -> Option<&'a crate::carries::EdgeOn> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let mid = [(wall.line[0][0] + wall.line[1][0]) / 2.0, (wall.line[0][1] + wall.line[1][1]) / 2.0];
    // To the left of a side is inside an outline that runs counter-clockwise.
    let left = |a: P2, b: P2, p: P2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let turns: f64 = (0..ring.len()).map(|i| ring[i][0] * ring[(i + 1) % ring.len()][1] - ring[(i + 1) % ring.len()][0] * ring[i][1]).sum();
    let outer = |i: usize| left(ring[i], ring[(i + 1) % ring.len()], mid) * turns < 0.0;
    let (_, e) = found.iter().filter(|(i, e)| e.wall_inside || outer(*i)).min_by(|x, y| x.1.across.total_cmp(&y.1.across))?;
    let wrong = if e.wall_inside {
        e.outward && !e.goes_with_eave(wall.thick, reach)
    } else {
        e.across > wall.thick + tol && e.past <= reach + tol && !others.iter().any(|o| crate::vif::inside(o, mid) || geom::point_to_outline(mid, o) <= wall.thick + tol)
    };
    wrong.then_some(e)
}

/// A wall on the plan: the four corners of its two faces, counter-clockwise.
pub(crate) fn body_ring(b: &crate::carries::Body) -> [P2; 4] {
    let long = geom::dist(b.line[0], b.line[1]).max(1.0e-9);
    let left = [-(b.line[1][1] - b.line[0][1]) / long, (b.line[1][0] - b.line[0][0]) / long];
    let at = |p: P2, off: f64| [p[0] + left[0] * off, p[1] + left[1] * off];
    [at(b.line[0], b.ext - b.thick), at(b.line[1], b.ext - b.thick), at(b.line[1], b.ext), at(b.line[0], b.ext)]
}

/// The ground all of these outlines cover, in SF: each cut into triangles, and what is in one of each summed.
pub(crate) fn shared_ground(rings: &[&[P2]]) -> f64 {
    let pieces = |ring: &[P2]| -> Vec<Vec<P2>> { geom::triangles(ring).0.iter().map(|t| t.iter().map(|&k| ring[k]).collect()).collect() };
    // What of a convex piece is in a triangle that runs counter-clockwise.
    let cut = |piece: &[P2], by: &[P2]| -> Vec<P2> {
        let mut piece = piece.to_vec();
        for k in 0..by.len() {
            let (a, b) = (by[k], by[(k + 1) % by.len()]);
            let side = |p: P2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            let was = std::mem::take(&mut piece);
            for i in 0..was.len() {
                let (p, q) = (was[i], was[(i + 1) % was.len()]);
                let (sp, sq) = (side(p), side(q));
                if sp >= 0.0 {
                    piece.push(p);
                }
                if (sp >= 0.0) != (sq >= 0.0) {
                    let t = sp / (sp - sq);
                    piece.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
                }
            }
        }
        piece
    };
    let Some((first, rest)) = rings.split_first() else { return 0.0 };
    let mut shared = pieces(first);
    for ring in rest {
        let by = pieces(ring);
        shared = shared.iter().flat_map(|s| by.iter().map(|t| cut(s, t))).filter(|s| s.len() >= 3).collect();
    }
    shared.iter().map(|s| geom::plan_area(s).abs()).sum()
}

/// Whether two outlines have any area in common: their edges cross, one has a corner strictly
/// inside the other, or a piece of one (the middle of a triangle of it) is strictly inside the
/// other. Outlines that only touch along an edge, or at a corner, do not.
pub(crate) fn rings_overlap(a: &[P2], b: &[P2]) -> bool {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let strictly_in = |p: P2, ring: &[P2]| {
        if geom::point_to_outline(p, ring) <= tol {
            return false;
        }
        let mut inside = false;
        for i in 0..ring.len() {
            let (u, v) = (ring[i], ring[(i + 1) % ring.len()]);
            if (u[1] > p[1]) != (v[1] > p[1]) && p[0] < u[0] + (p[1] - u[1]) / (v[1] - u[1]) * (v[0] - u[0]) {
                inside = !inside;
            }
        }
        inside
    };
    let side = |p: P2, q: P2, r: P2| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    for i in 0..a.len() {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        for j in 0..b.len() {
            let (r, t) = (b[j], b[(j + 1) % b.len()]);
            // Crossing, each edge clear of the other's ends by more than the tolerance.
            let (d1, d2, d3, d4) = (side(p, q, r), side(p, q, t), side(r, t, p), side(r, t, q));
            let (lp, lr) = (geom::dist(p, q).max(1.0e-9), geom::dist(r, t).max(1.0e-9));
            if d1 * d2 < 0.0 && d3 * d4 < 0.0 && d1.abs() / lp > tol && d2.abs() / lp > tol && d3.abs() / lr > tol && d4.abs() / lr > tol {
                return true;
            }
        }
    }
    let middles = |ring: &[P2]| -> Vec<P2> { geom::triangles(ring).0.iter().map(|t| [(ring[t[0]][0] + ring[t[1]][0] + ring[t[2]][0]) / 3.0, (ring[t[0]][1] + ring[t[1]][1] + ring[t[2]][1]) / 3.0]).collect() };
    a.iter().any(|p| strictly_in(*p, b)) || b.iter().any(|p| strictly_in(*p, a)) || middles(a).into_iter().any(|p| strictly_in(p, b)) || middles(b).into_iter().any(|p| strictly_in(p, a))
}
