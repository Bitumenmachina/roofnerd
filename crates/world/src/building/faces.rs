//! A wall's two faces (call 464): where each runs to, and which of it is out of doors and which in. Cladding, sheathing, wrap
//! and veneer are on the outside face, board and paint on each inside face; the frame stays on the wall's line.
//! A face runs to the corner the walls at its end make (`walls::cap`). A wall that ends on an inside face takes its thickness out
//! of it; one that ends on a face out of doors takes nothing: that face is as long as it is between its own two ends.
//! What is indoors is what the walls of its level enclose (`wall_faces::enclosed_of`, the outline a floor is laid by); a wall
//! that encloses nothing has out of doors the side its typed face says (call 476: outside or inside face, left or right), else
//! the side away from the turn its chain of walls makes (call 515 point 1), else, where that does not turn, its exterior side by
//! the direction it was drawn; each way that is Assumed, and said (call 483 point 4).
//! An outside wall is as long as its own line, and to the corner at each end where it makes one with another wall's end; a wall
//! that meets it along its length, or that it runs on past, adds nothing and takes nothing. An end that butts another wall's side
//! stops at that wall's near face (call 533).

use super::wall_faces::enclosed_of;
use super::*;
use crate::skeleton::P2 as V;

/// Said of a wall that encloses nothing and of which nothing but the way it was drawn says which side is out of doors.
pub(crate) const BY_DIRECTION: &str = "by the direction it was drawn (Assumed)";

/// A run of one face, along the wall's line from its first end, and whether it is out of doors. `side` is 0 for the
/// exterior side, 1 for the other.
pub(crate) struct Stretch {
    pub(crate) side: usize,
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) outside: bool,
}

/// A wall's faces, with the worst status among the lines and thicknesses that set where they end; or why they are not known.
pub(crate) struct Faced {
    pub(crate) stretches: Vec<Stretch>,
    pub(crate) status: Status,
    /// Which way out of doors was taken, where the wall encloses nothing.
    pub(crate) taken: Option<&'static str>,
    /// The first end and the far end of its face out of doors, on the wall's line.
    pub(crate) ends: Option<(V, V)>,
    /// Each side's own two ends along the line, whatever stands against it.
    own: [(f64, f64); 2],
    /// Where an outside wall runs on past the house: the back of that part, by side. It is out of doors and is no more of the wall.
    past: Vec<Stretch>,
}

impl Faced {
    pub(crate) fn length(&self, outside: bool) -> f64 {
        self.stretches.iter().filter(|s| s.outside == outside).map(|s| s.to - s.from).sum()
    }

    /// Is a place along the line, on one side, out of doors? The run that holds it, or the nearest where it lies past them.
    /// None on the back of a part that runs on past the house.
    pub(crate) fn at(&self, side: usize, along: f64) -> Option<bool> {
        if self.past.iter().any(|s| s.side == side && (s.from..=s.to).contains(&along)) {
            return None;
        }
        let gap = |s: &Stretch| (s.from - along).max(along - s.to).max(0.0);
        self.stretches.iter().filter(|s| s.side == side).min_by(|a, b| gap(a).total_cmp(&gap(b))).map(|s| s.outside)
    }

    /// A run out of doors goes on past a wall that ends on it: to the next run out of doors, and to the side's own end.
    fn run_past_what_butts(&mut self) {
        let mut out: Vec<Stretch> = Vec::with_capacity(self.stretches.len());
        for (side, &(from, to)) in self.own.iter().enumerate() {
            let first = out.len();
            for s in self.stretches.iter().filter(|s| s.side == side) {
                match out[first..].last_mut() {
                    Some(before) if before.outside && s.outside => before.to = s.to,
                    before => {
                        let from = if before.is_none() && s.outside { from } else { s.from };
                        out.push(Stretch { side, from, to: s.to, outside: s.outside });
                    }
                }
            }
            if let Some(last) = out[first..].last_mut().filter(|s| s.outside) {
                last.to = to;
            }
        }
        self.stretches = out;
    }

    /// An outside wall read by its one face out of doors (call 533): the back of what runs on past the house is no second length of it.
    fn by_its_own_line(&mut self) {
        let out = |side: usize| self.stretches.iter().any(|s| s.side == side) && self.stretches.iter().all(|s| s.side != side || s.outside);
        let side = match (out(0), out(1)) {
            (true, false) => 0,
            (false, true) => 1,
            _ => return,
        };
        let (past, kept) = std::mem::take(&mut self.stretches).into_iter().partition(|s: &Stretch| s.side != side && s.outside);
        (self.past, self.stretches) = (past, kept);
    }

    fn set_ends(&mut self, w: &walls::PlanWall) {
        let t = (w.end - w.start).unit();
        let (lo, hi) = self.stretches.iter().filter(|s| s.outside).fold((f64::MAX, f64::MIN), |m, s| (m.0.min(s.from), m.1.max(s.to)));
        self.ends = (lo <= hi).then(|| (w.start + t * lo, w.start + t * hi));
    }

    /// Whether the wall is an outside one: one whole side of it out of doors and none of the other (`one_wall`).
    pub(crate) fn outside_wall(&self) -> bool {
        (0..2).any(|side| self.stretches.iter().any(|s| s.side == side) && self.stretches.iter().all(|s| s.outside == (s.side == side)))
    }

    /// Each run's length on one kind of face, as a person writes them.
    pub(crate) fn said(&self, outside: bool) -> String {
        let runs: Vec<String> = self.stretches.iter().filter(|s| s.outside == outside).map(|s| crate::units::length_said(s.to - s.from)).collect();
        let runs = if runs.is_empty() { "none".into() } else { runs.join(" + ") };
        match self.taken {
            Some(t) => format!("{runs}; it encloses nothing, so its outside is {t}"),
            None => runs,
        }
    }
}

struct One {
    path: String,
    level: String,
    wall: walls::PlanWall,
    status: Status,
    bounding: bool,
    face: Option<TypedFace>,
    /// Why it cannot be placed: it is then held by its line alone, with no thickness.
    unplaced: Option<String>,
}

/// The faces of every wall that has a line, by path: why not, where they cannot be had.
pub(crate) fn all(world: &mut World, tree: &Tree) -> HashMap<String, Result<Faced, String>> {
    among(world, tree, &|_| true)
}

/// The same with only the walls `stands` takes standing: a sheet of the house as it stands, or as the work leaves it.
pub(crate) fn among(world: &mut World, tree: &Tree, stands: &dyn Fn(&str) -> bool) -> HashMap<String, Result<Faced, String>> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let mut q = world.query::<(&Node, &Kind, &Wall)>();
    let mut every: Vec<(&Node, &Wall)> = q.iter(world).filter(|(n, k, _)| **k == Kind::Wall && stands(&n.path)).map(|(n, _, w)| (n, w)).collect();
    every.sort_by_key(|(n, _)| path_number(&n.path));
    let ones: Vec<One> = every
        .into_iter()
        .filter_map(|(n, w)| {
            let level = tree.storey_of(&n.path).unwrap_or_default().to_string();
            let (wall, status, unplaced) = match plan_wall(tree, &n.path, w) {
                Ok((pw, shape, _, _)) => (pw, shape, None),
                Err(why) => {
                    let [a, b] = w.line_ft()?;
                    (walls::PlanWall { start: V(a[0], a[1]), end: V(b[0], b[1]), ext: 0.0, int: 0.0, base: f64::MIN, top: f64::MAX, join: w.join }, Status::Unknown, Some(why))
                }
            };
            Some(One { path: n.path.clone(), level, wall, status, bounding: w.room_bounding, face: w.face.clone(), unplaced })
        })
        .collect();
    let mut rq = world.query::<(&Node, &Room)>();
    let rooms: Vec<(String, V)> = rq.iter(world).filter_map(|(n, r)| Some((n.parent.clone()?, r.point_ft().map(|p| V(p[0], p[1]))?))).collect();
    let mut levels: Vec<&str> = ones.iter().map(|o| o.level.as_str()).collect();
    levels.sort_unstable();
    levels.dedup();
    let mut out = HashMap::new();
    for level in levels {
        // Every wall of the level, one to come down among them (`all`), as a floor and a room take them: a mark of work moves no face.
        let here: Vec<&One> = ones.iter().filter(|o| o.level == level).collect();
        let placed: Vec<walls::PlanWall> = here.iter().map(|o| o.wall.clone()).collect();
        let bounding: Vec<usize> = (0..here.len()).filter(|&i| here[i].bounding).collect();
        let points: Vec<V> = rooms.iter().filter(|r| r.0 == level).map(|r| r.1).collect();
        let enclosed = enclosed_of(&placed, &bounding, &points);
        let mut faced: Vec<Result<Faced, String>> = (0..here.len()).map(|i| faces_of(tree, &here, &placed, i, &enclosed, tol)).collect();
        // The walls that enclose nothing, and of each the side taken as out of doors.
        let open: Vec<usize> = (0..here.len()).filter(|&i| faced[i].as_ref().is_ok_and(|f| f.stretches.iter().all(|s| s.outside))).collect();
        for &i in &open {
            let (side, said) = match &here[i].face {
                Some(f) => {
                    let typed = usize::from(f.side != "left");
                    (if f.face.value.as_deref() == Some(OUTSIDE_FACE) { typed } else { 1 - typed }, "by the face it was typed by (Assumed)")
                }
                None => match away_from_the_turn(&placed, &open, i, tol) {
                    Some(side) => (side, "away from the turn its walls make (Assumed)"),
                    None => (0, BY_DIRECTION),
                },
            };
            if let Ok(f) = &mut faced[i] {
                f.stretches.iter_mut().for_each(|s| s.outside = s.side == side);
                f.status = f.status.max(Status::Assumed);
                f.taken = Some(said);
            }
        }
        for (me, mut faced) in here.iter().zip(faced) {
            if let Ok(f) = &mut faced {
                f.run_past_what_butts();
                f.by_its_own_line();
                f.set_ends(&me.wall);
            }
            out.insert(me.path.clone(), faced);
        }
    }
    out
}

/// Does `o` end on the body of `w`, between its ends? Where along it, if so.
fn ends_on(w: &walls::PlanWall, o: &walls::PlanWall, at_end: bool, tol: f64) -> bool {
    let length = w.start.dist(w.end);
    if length <= tol || !(w.join && o.join && walls::stacked(w, o)) {
        return false;
    }
    let t = (w.end - w.start) * (1.0 / length);
    let node = if at_end { o.end } else { o.start };
    let (s, across) = ((node - w.start).dot(t), (node - w.start).dot(t.perp()));
    s > tol && s < length - tol && (w.int - tol..=w.ext + tol).contains(&across)
}

/// Where a wall that crosses `w` between the ends of both stands on `w`'s face `off` from its line: from and to along the line.
fn crosses(w: &walls::PlanWall, o: &walls::PlanWall, off: f64, tol: f64) -> Option<(f64, f64)> {
    let (long, other) = (w.start.dist(w.end), o.start.dist(o.end));
    if long <= tol || other <= tol || !(w.join && o.join && walls::stacked(w, o)) {
        return None;
    }
    let (t, u) = ((w.end - w.start) * (1.0 / long), (o.end - o.start) * (1.0 / other));
    let lean = t.dot(u.perp());
    // Two walls nearly in line cross nowhere a face could be cut at.
    if lean.abs() < 0.05 {
        return None;
    }
    let s = (o.start - w.start).dot(u.perp()) / lean;
    let on_other = (w.start + t * s - o.start).dot(u);
    if s <= tol || s >= long - tol || on_other <= tol || on_other >= other - tol {
        return None;
    }
    let from = w.start + t.perp() * off - o.start;
    let at = |face: f64| (face - from.dot(u.perp())) / lean;
    let (a, b) = (at(o.ext), at(o.int));
    Some((a.min(b), a.max(b)))
}

fn faces_of(tree: &Tree, set: &[&One], list: &[walls::PlanWall], i: usize, enclosed: &Enclosed, tol: f64) -> Result<Faced, String> {
    let me = set[i];
    if let Some(why) = &me.unplaced {
        return Err(why.clone());
    }
    let w = &list[i];
    let length = w.start.dist(w.end);
    if length <= tol {
        return Err("it has no length".into());
    }
    let t = (w.end - w.start) * (1.0 / length);
    let along = |p: V| (p - w.start).dot(t);
    let mut status = me.status;
    let meets: Vec<usize> = (0..set.len())
        .filter(|&j| j != i)
        .filter(|&j| {
            let o = &list[j];
            let shared = [w.start, w.end].iter().any(|p| p.dist(o.start) <= tol || p.dist(o.end) <= tol);
            (shared && w.join && o.join && walls::stacked(w, o)) || ends_on(w, o, false, tol) || ends_on(w, o, true, tol) || ends_on(o, w, false, tol) || ends_on(o, w, true, tol)
        })
        .collect();
    for &j in &meets {
        if let Some(why) = &set[j].unplaced {
            return Err(format!("{} cannot be placed ({why}), so where this face ends is not known", tree.called(&set[j].path)));
        }
        status = status.max(set[j].status);
    }
    let (start, end) = (walls::cap(list, i, false, tol), walls::cap(list, i, true, tol));
    let ([Some(s_int), Some(s_ext)], [Some(e_ext), Some(e_int)]) = ([start.first(), start.last()], [end.first(), end.last()]) else {
        return Err("its ends cannot be worked out".into());
    };
    let mut stretches = Vec::new();
    let own = [(along(*s_ext), along(*e_ext)), (along(*s_int), along(*e_int))];
    for (side, (from, to), off) in [(0, own[0], w.ext), (1, own[1], w.int)] {
        // What the walls ending on this side of it take out of it.
        let mut cut: Vec<(f64, f64)> = Vec::new();
        for &j in &meets {
            for at_end in [false, true] {
                if !ends_on(w, &list[j], at_end, tol) {
                    continue;
                }
                let corners = walls::cap(list, j, at_end, tol);
                let across = |p: &V| (*p - w.start).dot(t.perp());
                if corners.len() >= 2 && corners.iter().all(|p| (across(p) - off).abs() <= tol) {
                    let (a, b) = corners.iter().map(|p| along(*p)).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                    cut.push((a, b));
                }
            }
        }
        cut.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut at = from;
        let mut runs = Vec::new();
        for (a, b) in cut {
            if a - at > tol {
                runs.push((at, a.min(to)));
            }
            at = at.max(b);
        }
        if to - at > tol {
            runs.push((at, to));
        }
        let away = if side == 0 { 0.05 } else { -0.05 };
        let outside = |a: f64, b: f64| {
            let p = w.start + t * ((a + b) / 2.0) + t.perp() * (off + away);
            !enclosed.indoors([p.0, p.1])
        };
        let mut crossing: Vec<(f64, f64)> = (0..list.len()).filter(|&j| j != i && !meets.contains(&j) && set[j].unplaced.is_none()).filter_map(|j| crosses(w, &list[j], off, tol)).collect();
        crossing.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (a, b) in runs {
            // A wall that crosses it parts what is out of doors from what is in; between two rooms, or two yards, it parts nothing.
            let (mut at, mut parts) = (a, Vec::<Stretch>::new());
            for (from, to) in crossing.iter().copied().filter(|c| c.0 > a && c.1 < b).chain([(b, b)]) {
                if from - at > tol {
                    let outside = outside(at, from);
                    match parts.last_mut() {
                        Some(before) if before.outside == outside => before.to = from,
                        _ => parts.push(Stretch { side, from: at, to: from, outside }),
                    }
                }
                at = at.max(to);
            }
            // Nothing parted: the run is what it was, taken at its middle.
            match parts.len() {
                0 | 1 => stretches.push(Stretch { side, from: a, to: b, outside: outside(a, b) }),
                _ => {
                    // Where the parts end is no surer than the walls that part them.
                    status = (0..list.len()).filter(|&j| j != i && !meets.contains(&j) && set[j].unplaced.is_none() && crosses(w, &list[j], off, tol).is_some()).map(|j| set[j].status).fold(status, Status::max);
                    stretches.extend(parts);
                }
            }
        }
    }
    Ok(Faced { stretches, status, taken: None, ends: None, own, past: Vec::new() })
}

/// The side of an open wall away from the turn its chain makes (call 515 point 1): its chain is the walls end to end from it, and
/// what they and a line between the chain's two free ends close is indoors. Side 0 is its left, 1 its right. None where the chain
/// does not turn. `open` is the walls that enclose nothing.
fn away_from_the_turn(list: &[walls::PlanWall], open: &[usize], i: usize, tol: f64) -> Option<usize> {
    // The walls whose end is at this end of wall `j`, each with its far end.
    let at = |j: usize, end: bool| -> Vec<(usize, bool)> {
        let w = &list[j];
        let node = if end { w.end } else { w.start };
        let meets = |k: &usize| *k != j && w.join && list[*k].join && walls::stacked(w, &list[*k]);
        open.iter().copied().filter(meets).filter_map(|k| if list[k].start.dist(node) <= tol { Some((k, true)) } else { (list[k].end.dist(node) <= tol).then_some((k, false)) }).collect()
    };
    let far = |j: usize, end: bool| if end { list[j].end } else { list[j].start };
    // On from one end of the wall: where more than one wall meets there, the one that goes on to another; else the chain stops.
    let walk = |mut j: usize, mut end: bool| {
        let (mut seen, mut points) = (vec![i], Vec::new());
        loop {
            let mut next = at(j, end);
            if next.len() > 1 {
                next.retain(|&(k, e)| !at(k, e).is_empty());
            }
            let [(k, e)] = next[..] else { return points };
            if seen.contains(&k) {
                return points;
            }
            seen.push(k);
            points.push(far(k, e));
            (j, end) = (k, e);
        }
    };
    let mut ring: Vec<V> = walk(i, false);
    ring.reverse();
    ring.extend([list[i].start, list[i].end]);
    ring.extend(walk(i, true));
    // A chain that comes back on itself is walked both ways round: once is the ring.
    let mut once: Vec<V> = Vec::new();
    for p in ring {
        if !once.iter().any(|q| q.dist(p) <= tol) {
            once.push(p);
        }
    }
    let (first, last) = (*once.first()?, *once.last()?);
    let span = first.dist(last);
    if once.len() < 3 || !once.iter().any(|p| (last - first).unit().cross(*p - first).abs() > tol) || span <= tol {
        return None;
    }
    let (a, b) = (list[i].start, list[i].end);
    let off = (b - a).unit().perp() * 0.01;
    // A chain that turns both ways has some of the wall on either side of the line between its ends: the side most of it has indoors.
    let within = |by: V| (1..16).filter(|k| rooms::contains(&once, a + (b - a) * (f64::from(*k) / 16.0) + by)).count();
    let (left, right) = (within(off), within(off * -1.0));
    let area = rooms::area(&once);
    match left.cmp(&right) {
        std::cmp::Ordering::Greater => Some(1),
        std::cmp::Ordering::Less => Some(0),
        std::cmp::Ordering::Equal if area.abs() > tol * span => Some(usize::from(area > 0.0)),
        std::cmp::Ordering::Equal => None,
    }
}
