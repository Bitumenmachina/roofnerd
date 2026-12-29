//! Cut from `building.rs`. `floor_outline` is PORTED from BIMCraft (commit f202abd85d1cf165325e2f7b250da0b5e51f5b71, MIT);
//! `PORTMAP.md` says what, and the rest of the file is this project's own.

use super::*;

/// Each room's outline at the faces of the walls round its point, in feet on the plan,
/// counter-clockwise: the same outline its floor area is the area of. A room no walls
/// close round has none and is not in the map.
pub fn room_outlines(job: &mut Job) -> HashMap<String, Vec<P2>> {
    room_spaces(job).0
}

/// Each room that has no space of its own because one placed before it has it, by path, with that one's path (call 533).
pub(crate) fn rooms_in_another(job: &mut Job) -> HashMap<String, String> {
    room_spaces(job).1
}

/// The two together, the rooms worked out once.
pub(crate) fn room_spaces(job: &mut Job) -> (HashMap<String, Vec<P2>>, HashMap<String, String>) {
    let tree = Tree::of(&mut job.world);
    let (mut outlines, mut had) = (HashMap::new(), HashMap::new());
    room_measures(&mut job.world, &tree, &mut HashMap::new(), &mut outlines, &mut had, None);
    (outlines, had)
}

/// A wall's face on one room's side: where it is, which way the room lies from it, and
/// how much of it is clear to stand things against (call 155; BIMCraft hosts a thing on a
/// wall by the wall's path and a distance along it, `commands.rs` `host`: here the room's
/// outline at the faces of its walls gives the face and its corners).
#[derive(Clone, Debug, PartialEq)]
pub struct WallFace {
    /// The wall, and the room, as people call them.
    pub wall_called: String,
    pub room_called: String,
    /// The wall's line, first end and second, in feet on the plan.
    pub start: P2,
    pub end: P2,
    /// The way the wall runs, a unit vector, and the way the room lies from the face.
    pub along: P2,
    pub into: P2,
    /// How far the face is from the wall's line.
    pub off: f64,
    /// The stretches of the face along the wall's line, in feet from its first end, with
    /// no corner or cross wall in them, in order.
    pub clear: Vec<(f64, f64)>,
    /// The doors in the wall: path, and where each starts and ends along it.
    pub doors: Vec<(String, f64, f64)>,
    /// The windows in the wall that is to stay: path, what it is called, where it starts and
    /// ends along the wall, and its sill and head in feet above the wall's base (call 157).
    pub windows: Vec<(String, String, f64, f64, f64, f64)>,
    /// As sure as the wall's line and thickness.
    pub status: Status,
}

/// The face of `wall` that `room` has, or why it has none. Both must be on `storey`.
pub fn wall_face(job: &mut Job, storey: &str, wall: &str, room: &str) -> Result<WallFace, String> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let tree = Tree::of(&mut job.world);
    if job.kind(wall) != Some(Kind::Wall) {
        return Err(format!("{wall} is not a wall"));
    }
    if job.kind(room) != Some(Kind::Room) {
        return Err(format!("{room} is not a room"));
    }
    let (wall_called, room_called) = (tree.called(wall), tree.called(room));
    if tree.storey_of(wall) != Some(storey) {
        return Err(format!("{wall_called} ({wall}) is not on {}", tree.called(storey)));
    }
    if tree.storey_of(room) != Some(storey) {
        return Err(format!("{room_called} ({room}) is not on {}", tree.called(storey)));
    }
    let e = job.find(wall).ok_or_else(|| format!("no element {wall}"))?;
    let w = job.world.get::<Wall>(e).cloned().ok_or_else(|| format!("{wall_called} has no wall line entered"))?;
    let (pw, shape, _, _) = plan_wall(&tree, wall, &w).map_err(|why| format!("{wall_called} ({wall}) cannot be placed: {why}"))?;
    let outline = room_outlines(job).remove(room).ok_or_else(|| format!("no walls close round {room_called}'s point, so it has no faces to stand things against"))?;
    let (a, b) = ([pw.start.0, pw.start.1], [pw.end.0, pw.end.1]);
    let length = geom::dist(a, b);
    if length <= tol {
        return Err(format!("{wall_called} has no length"));
    }
    let u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
    let n = [-u[1], u[0]];
    let reach = pw.ext.abs() + pw.int.abs() + tol;
    // The room's sides that lie along this wall, on one side of its line.
    let mut found: Vec<(f64, f64, f64)> = Vec::new();
    for i in 0..outline.len() {
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        let (dp, dq) = ((p[0] - a[0]) * n[0] + (p[1] - a[1]) * n[1], (q[0] - a[0]) * n[0] + (q[1] - a[1]) * n[1]);
        if (dp - dq).abs() > tol || dp.abs() > reach || dp.abs() <= tol {
            continue;
        }
        let (sp, sq) = ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1], (q[0] - a[0]) * u[0] + (q[1] - a[1]) * u[1]);
        let (lo, hi) = (sp.min(sq).max(0.0), sp.max(sq).min(length));
        if hi - lo > tol {
            found.push((dp, lo, hi));
        }
    }
    let Some(&(first, _, _)) = found.first() else {
        return Err(format!("{wall_called} ({wall}) is not one of the walls round {room_called}: it has no face on that room's side"));
    };
    // Its first side's side of the wall; any that lie on the other side are left alone.
    let mut sides: Vec<(f64, f64)> = found.iter().filter(|(d, _, _)| (d.signum() - first.signum()).abs() < 0.5).map(|&(_, lo, hi)| (lo, hi)).collect();
    sides.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut clear: Vec<(f64, f64)> = Vec::new();
    for (lo, hi) in sides {
        match clear.last_mut() {
            Some(last) if lo <= last.1 + tol => last.1 = last.1.max(hi),
            _ => clear.push((lo, hi)),
        }
    }
    let gone = crate::components::demolished(&mut job.world);
    let mut doors: Vec<(String, f64, f64)> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, &Opening)>();
    let mut mine: Vec<(String, f64, f64, u64)> = Vec::new();
    for (node, kind, o) in q.iter(&job.world) {
        // A door, and an opening that goes to the floor, leave no face to set a thing against.
        if matches!(*kind, Kind::Door | Kind::Opening) && node.parent.as_deref() == Some(wall) && !gone.contains(&node.path) {
            if let Some([from, to, _, _]) = hole_of(&tree, &node.path, o).0.span.filter(|s| *kind == Kind::Door || s[2] <= tol) {
                mine.push((node.path.clone(), from, to, path_number(&node.path)));
            }
        }
    }
    mine.sort_by_key(|m| m.3);
    doors.extend(mine.into_iter().map(|(p, f, t, _)| (p, f, t)));
    let mut windows: Vec<(String, String, f64, f64, f64, f64, u64)> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, &Opening)>();
    for (node, kind, o) in q.iter(&job.world) {
        if matches!(*kind, Kind::Window | Kind::Opening) && node.parent.as_deref() == Some(wall) && !gone.contains(&node.path) {
            if let Some([from, to, sill, head]) = hole_of(&tree, &node.path, o).0.span.filter(|s| *kind == Kind::Window || s[2] > tol) {
                windows.push((node.path.clone(), tree.called(&node.path), from, to, sill, head, path_number(&node.path)));
            }
        }
    }
    windows.sort_by_key(|m| m.6);
    let windows = windows.into_iter().map(|(p, c, f, t, s, h, _)| (p, c, f, t, s, h)).collect();
    Ok(WallFace { wall_called, room_called, start: a, end: b, along: u, into: [first.signum() * n[0], first.signum() * n[1]], off: first.abs(), clear, doors, windows, status: shape })
}

/// What is set against a wall's faces and would stand when the wall is gone: each thing
/// set in place (furnishing, equipment, fixture) on the wall's storey that is not itself to
/// demolish, whose plan is along the wall and touches the wall's thickness or a face of it.
/// Path and name, in the order the job holds them (call 157). Nothing is moved or removed.
pub fn things_against(job: &mut Job, wall: &str) -> Result<Vec<(String, String)>, String> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let tree = Tree::of(&mut job.world);
    if job.kind(wall) != Some(Kind::Wall) {
        return Err(format!("{wall} is not a wall"));
    }
    let e = job.find(wall).ok_or_else(|| format!("no element {wall}"))?;
    let w = job.world.get::<Wall>(e).cloned().ok_or_else(|| format!("{wall} has no wall line entered"))?;
    let Ok((pw, _, _, _)) = plan_wall(&tree, wall, &w) else { return Ok(Vec::new()) };
    let storey = tree.storey_of(wall).map(str::to_string);
    let (a, b) = ([pw.start.0, pw.start.1], [pw.end.0, pw.end.1]);
    let length = geom::dist(a, b);
    if length <= tol {
        return Ok(Vec::new());
    }
    let u = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
    let n = [-u[1], u[0]];
    let band = pw.ext.abs().max(pw.int.abs()) + tol;
    let gone = crate::components::demolished(&mut job.world);
    let (drawn, _) = placements(job);
    let mut found = Vec::new();
    for p in drawn {
        let Shape::Box { at, size, angle } = p.shape else { continue };
        if !matches!(p.kind, Kind::Furnishing | Kind::Equipment | Kind::Fixture) || p.storey != storey || gone.contains(&p.path) {
            continue;
        }
        let (sin, cos) = angle.to_radians().sin_cos();
        let (mut s_lo, mut s_hi, mut d_lo, mut d_hi) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let (lx, ly) = (sx * size[0] / 2.0, sy * size[1] / 2.0);
            let (x, y) = (at[0] + lx * cos - ly * sin - a[0], at[1] + lx * sin + ly * cos - a[1]);
            let (s, d) = (x * u[0] + y * u[1], x * n[0] + y * n[1]);
            (s_lo, s_hi, d_lo, d_hi) = (s_lo.min(s), s_hi.max(s), d_lo.min(d), d_hi.max(d));
        }
        if s_hi.min(length) - s_lo.max(0.0) > tol && d_hi >= -band && d_lo <= band {
            found.push((p.path.clone(), p.name.clone()));
        }
    }
    Ok(found)
}

/// The ends of a room line that meet no wall and no other room line of its storey, in feet
/// on the plan: an end meets a wall where it lies in the wall's outline or on its edge, and
/// another room line where it lies on it. Such a line parts nothing until it does (call 157).
pub fn room_line_unreached(job: &mut Job, line: &str) -> Vec<P2> {
    use crate::skeleton::P2 as V;
    let tol = crate::check::FIT_TOLERANCE_FT;
    let tree = Tree::of(&mut job.world);
    let Some(storey) = tree.storey_of(line).map(str::to_string) else { return Vec::new() };
    let gone = crate::components::demolished(&mut job.world);
    let mine = job.find(line).and_then(|e| job.world.get::<RoomLine>(e).and_then(|r| r.line_ft()));
    let Some([a, b]) = mine else { return Vec::new() };
    let mut others: Vec<(V, V)> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, &RoomLine)>();
    for (n, k, r) in q.iter(&job.world) {
        if *k == Kind::RoomLine && n.path != line && tree.storey_of(&n.path) == Some(storey.as_str()) {
            if let Some([c, d]) = r.line_ft() {
                others.push((V(c[0], c[1]), V(d[0], d[1])));
            }
        }
    }
    let mut pws: Vec<walls::PlanWall> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
    for (n, k, w) in q.iter(&job.world) {
        if *k == Kind::Wall && !gone.contains(&n.path) && tree.storey_of(&n.path) == Some(storey.as_str()) {
            if let Ok((pw, _, _, _)) = plan_wall(&tree, &n.path, w) {
                pws.push(pw);
            }
        }
    }
    let rings: Vec<Vec<V>> = (0..pws.len()).map(|i| walls::outline(&pws, i, tol)).collect();
    let reaches = |p: V| {
        rings.iter().any(|ring| rooms::contains(ring, p) || ring.iter().zip(ring.iter().cycle().skip(1)).any(|(x, y)| on_line(p, *x, *y, tol))) || others.iter().any(|(x, y)| on_line(p, *x, *y, tol))
    };
    [a, b].into_iter().filter(|p| !reaches(V(p[0], p[1]))).collect()
}

/// The number at the end of a path: paths are numbered in the order elements were added,
/// and a number is never given twice.
pub(super) fn path_number(path: &str) -> u64 {
    path.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(u64::MAX)
}

/// A wall as the walls round it see it on the plan; the worst status among what its line
/// and its thickness were worked out from; and the worst among what its base and top rest
/// on. Or why it cannot be placed.
pub(crate) fn plan_wall(tree: &Tree, me: &str, w: &Wall) -> Result<(walls::PlanWall, Status, Status, Status), String> {
    use crate::skeleton::P2 as V;
    let [a, b] = w.line_ft().ok_or("its line is not known")?;
    let heights = wall_heights(tree, me, w);
    let base = heights.base.clone()?;
    let height = heights.height.clone()?;
    let (thickness, layers, section_status) = wall_section(tree, w)?;
    let (ext, int) = walls::wall_faces(thickness, &layers, w.location);
    Ok((walls::PlanWall { start: V(a[0], a[1]), end: V(b[0], b[1]), ext, int, base, top: base + height, join: w.join }, w.line.status.max(section_status), heights.span, heights.base_status))
}

/// The outline a floor on a storey has when none is given, and what else the walls
/// enclose there.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorOutline {
    /// The outer outline of a piece the storey's walls make, along their
    /// centre lines, counter-clockwise from its south-west corner, in feet.
    pub boundary: Vec<P2>,
    /// The same outline to the outside face of those walls, their whole thickness, in the same
    /// order: what a slab on grade is measured to (DECISIONS.md call 455).
    pub outside: Vec<P2>,
    /// Loops of walls standing free inside it, joined to none of the outer walls and
    /// with no room in them: courtyards, which a floor would be cut round.
    pub courtyards: usize,
    /// Other pieces the storey's walls enclose, apart from this one.
    pub others: usize,
    /// The worst status among what the lines and thicknesses of the walls it runs along rest on.
    pub status: Status,
    /// The walls it runs along, by path, in the order they were drawn.
    pub walls: Vec<String>,
    /// Every space the walls close inside it, in the order the walls close them.
    pub spaces: Vec<ClosedSpace>,
}

/// A space the walls of a storey close all round, as a floor over it sees it (call 460 point 4).
#[derive(Clone, Debug, PartialEq)]
pub struct ClosedSpace {
    /// Round it along the walls' center lines, counter-clockwise, in feet.
    pub boundary: Vec<P2>,
    /// Round it at the walls' faces inside it: what is left when the walls are taken off.
    pub inside: Vec<P2>,
    /// The walls round it, by path, in the order they were drawn, and how sure they are.
    pub walls: Vec<String>,
    pub status: Status,
    /// No room of the storey is in it.
    pub roomless: bool,
    /// One of the walls round it is a wall of the outline.
    pub on_the_outline: bool,
    /// Its walls stand free: they meet none of the outline's walls, nor any wall that does.
    pub free: bool,
}

impl ClosedSpace {
    /// The ground inside its walls, in SF.
    pub fn area(&self) -> f64 {
        geom::plan_area(&self.inside)
    }
    pub fn holds(&self, p: P2) -> bool {
        in_ring(&self.boundary, p)
    }
}

/// Even-odd point in an outline.
pub(crate) fn in_ring(ring: &[P2], p: P2) -> bool {
    use crate::skeleton::P2 as V;
    rooms::contains(&ring.iter().map(|q| V(q[0], q[1])).collect::<Vec<_>>(), V(p[0], p[1]))
}

/// A place inside an outline, well in from its edges: the middle of the largest triangle it cuts into.
pub(crate) fn inside_point(ring: &[P2]) -> Option<P2> {
    let of = |t: &[usize; 3]| [ring[t[0]], ring[t[1]], ring[t[2]]];
    let largest = geom::triangles(ring).0.iter().map(of).max_by(|a, b| geom::plan_area(a).total_cmp(&geom::plan_area(b)))?;
    Some([(largest[0][0] + largest[1][0] + largest[2][0]) / 3.0, (largest[0][1] + largest[1][1] + largest[2][1]) / 3.0])
}

/// The outline `floor` gives a floor on `storey` by default (BIMCraft `floor_outline`,
/// `commands.rs:2467`): along the centre lines of the walls that bound its rooms, the
/// outer outline of the largest piece they make, and the same to the walls' outside faces.
/// None when no walls enclose an area.
/// A wall of the storey that cannot be placed is why not.
pub fn floor_outline(job: &mut Job, storey: &str) -> Result<Option<FloorOutline>, String> {
    Ok(floor_outlines(job, storey)?.into_iter().next())
}

/// Each outline the walls of a storey make that lies in no other, the largest first: the first is
/// what `floor_outline` gives, and a floor laid by a point has the one the point is in (call 460 point 5).
pub fn floor_outlines(job: &mut Job, storey: &str) -> Result<Vec<FloorOutline>, String> {
    use crate::skeleton::P2 as V;
    let tol = crate::check::FIT_TOLERANCE_FT;
    let tree = Tree::of(&mut job.world);
    let mut q = job.world.query::<(&Node, &Kind, Option<&Wall>)>();
    let mut all: Vec<(&Node, Option<&Wall>)> = q.iter(&job.world).filter(|(n, k, _)| **k == Kind::Wall && n.parent.as_deref() == Some(storey)).map(|(n, _, w)| (n, w)).collect();
    all.sort_by_key(|(n, _)| path_number(&n.path));
    let (mut placed, mut bounding) = (Vec::new(), Vec::new());
    for (n, w) in all {
        let w = w.ok_or_else(|| format!("{} has no wall line entered, so what the walls of this level enclose is not known", tree.called(&n.path)))?;
        let (wall, shape, _, _) = plan_wall(&tree, &n.path, w).map_err(|why| format!("{} cannot be placed ({why}), so what the walls of this level enclose is not known", tree.called(&n.path)))?;
        if w.room_bounding {
            bounding.push((placed.len(), n.path.clone(), shape));
        }
        placed.push(wall);
    }
    let lines: Vec<(V, V)> = bounding.iter().map(|(i, _, _)| walls::centre_line(&placed, *i, tol)).map(|[a, b]| (a, b)).collect();
    // Each piece's outline, clockwise, the largest first; and the spaces the walls close.
    let (pieces, spaces): (Vec<Vec<V>>, Vec<Vec<V>>) = rooms::faces(&lines, tol).into_iter().filter(|f| rooms::area(f).abs() > tol * tol).partition(|f| rooms::area(f) < 0.0);
    // A wall that runs on outside the house (a wing wall, a garden wall) is no part of its outline, and two houses that
    // one wall joins, or that touch at a corner, are two outlines.
    let mut pieces: Vec<Vec<V>> = pieces.iter().flat_map(|f| closed_loops(f)).filter(|f| rooms::area(f) < -tol * tol).collect();
    pieces.sort_by(|a, b| rooms::area(a).total_cmp(&rooms::area(b)));
    let within = |a: &[V], b: &[V]| a.iter().all(|q| rooms::contains(b, *q));
    let outer: Vec<usize> = (0..pieces.len()).filter(|&a| !(0..pieces.len()).any(|b| b != a && within(&pieces[a], &pieces[b]))).collect();
    let mut rq = job.world.query::<(&Node, &Room)>();
    let rooms_at: Vec<V> = rq.iter(&job.world).filter(|(n, _)| n.parent.as_deref() == Some(storey)).filter_map(|(_, r)| r.point_ft()).map(|p| V(p[0], p[1])).collect();
    // The walls that run along one side of an outline.
    let along = |a: V, b: V| -> Vec<usize> { (0..lines.len()).filter(|&i| on_line(a, lines[i].0, lines[i].1, 2.0 * tol) && on_line(b, lines[i].0, lines[i].1, 2.0 * tol)).collect() };
    // Half the thickness of the wall each side of an outline runs along: the thickest, where
    // two walls lie one on the other. And every wall the outline runs along.
    let sides_of = |ring: &[V]| -> (Vec<(V, f64)>, std::collections::BTreeSet<usize>) {
        let mut on = std::collections::BTreeSet::new();
        let sides = (0..ring.len())
            .map(|i| {
                let these = along(ring[i], ring[(i + 1) % ring.len()]);
                on.extend(these.iter().copied());
                (ring[i], these.iter().map(|&w| &placed[bounding[w].0]).map(|w| (w.ext - w.int).abs() / 2.0).fold(0.0, f64::max))
            })
            .collect();
        (sides, on)
    };
    let paths = |on: &std::collections::BTreeSet<usize>| -> Vec<String> { on.iter().map(|&w| bounding[w].1.clone()).collect() };
    let status = |on: &std::collections::BTreeSet<usize>| on.iter().map(|&w| bounding[w].2).max().unwrap_or(Status::Known);
    let mut out = Vec::new();
    for &me in &outer {
        let piece = &pieces[me];
        // The loops standing free inside the outline: the other pieces, inside it.
        let loops: Vec<&Vec<V>> = (0..pieces.len()).filter(|&b| b != me).map(|b| &pieces[b]).filter(|f| within(f, piece)).collect();
        let nested = |a: usize| (0..loops.len()).any(|b| b != a && within(loops[a], loops[b]));
        let around = |p: V| (0..loops.len()).filter(|&a| rooms::contains(loops[a], p)).max_by(|&a, &b| rooms::area(loops[a]).total_cmp(&rooms::area(loops[b])));
        let indoors: Vec<usize> = rooms_at.iter().filter_map(|p| around(*p)).collect();
        let courtyards = (0..loops.len()).filter(|&a| !nested(a) && !indoors.contains(&a)).count();
        let house: Vec<V> = piece.iter().rev().copied().collect();
        let (sides, on) = sides_of(&house);
        let spaces = spaces
            .iter()
            .filter(|s| within(s, piece) || s.iter().all(|q| rooms::contains(piece, *q) || (0..piece.len()).any(|i| on_line(*q, piece[i], piece[(i + 1) % piece.len()], 2.0 * tol))))
            .filter_map(|s| {
                let ring = without_tips(s.clone(), tol);
                // Round it the other way, its outside is the space itself: the same rule gives its faces.
                let (_, round) = sides_of(&ring);
                let back: Vec<V> = ring.iter().rev().copied().collect();
                let inside: Vec<V> = to_the_outside(&sides_of(&back).0).into_iter().rev().collect();
                (rooms::area(&inside) > tol * tol).then(|| ClosedSpace {
                    boundary: kept_ring(&ring),
                    inside: kept_to(&inside, 1.0e6),
                    walls: paths(&round),
                    status: status(&round),
                    roomless: !rooms_at.iter().any(|p| rooms::contains(s, *p)),
                    on_the_outline: round.intersection(&on).next().is_some(),
                    free: loops.iter().any(|l| s.iter().all(|q| l.iter().any(|c| c.dist(*q) <= tol) || rooms::contains(l, *q))),
                })
            })
            .collect();
        out.push(FloorOutline { boundary: kept_ring(&house), outside: kept_to(&to_the_outside(&sides), 1.0e6), courtyards, others: outer.len() - 1, status: status(&on), walls: paths(&on), spaces });
    }
    Ok(out)
}

/// The loops of an outline that comes back to a corner it has been at: each on its own, and a wall gone out along and back
/// along in none of them.
fn closed_loops(ring: &[crate::skeleton::P2]) -> Vec<Vec<crate::skeleton::P2>> {
    let (mut left, mut out): (Vec<crate::skeleton::P2>, Vec<Vec<crate::skeleton::P2>>) = (Vec::new(), Vec::new());
    for &p in ring {
        if let Some(at) = left.iter().position(|q| *q == p) {
            out.push(left.drain(at..).collect());
        }
        left.push(p);
    }
    out.push(left);
    out.retain(|l| l.len() > 2);
    out
}

/// An outline without the walls that run out from it and stop: out to the tip and back to the
/// same place, the tip goes, and one of the two.
fn without_tips(mut ring: Vec<crate::skeleton::P2>, tol: f64) -> Vec<crate::skeleton::P2> {
    while let Some(tip) = (0..ring.len()).find(|&i| ring.len() > 3 && ring[(i + ring.len() - 1) % ring.len()].dist(ring[(i + 1) % ring.len()]) <= tol) {
        let back = (tip + 1) % ring.len();
        for i in [tip.max(back), tip.min(back)] {
            ring.remove(i);
        }
    }
    ring
}

/// The two walls whose loose ends are nearest closing on a storey, where nothing is enclosed:
/// what each is called, and how far one's end is from the other. None where no wall has a loose end near another.
pub fn nearest_gap(job: &mut Job, storey: &str) -> Option<(String, String, f64)> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let bodies: Vec<crate::carries::Body> = crate::carries::bodies(job).into_iter().filter(|b| b.storey == storey).collect();
    let tree = Tree::of(&mut job.world);
    let loose = |i: usize, p: P2| !(0..bodies.len()).any(|j| j != i && geom::point_to_segment(p, bodies[j].line[0], bodies[j].line[1]) <= tol);
    let mut best: Option<(usize, usize, f64)> = None;
    for i in 0..bodies.len() {
        for (k, p) in bodies[i].line.into_iter().enumerate().filter(|(_, p)| loose(i, *p)) {
            for j in (0..bodies.len()).filter(|&j| j != i) {
                // From a loose end to the other wall wherever it is nearest; not where the two run
                // on from a corner they share already.
                let met = geom::point_to_segment(bodies[i].line[1 - k], bodies[j].line[0], bodies[j].line[1]) <= tol || bodies[j].line.iter().any(|q| geom::point_to_segment(*q, bodies[i].line[0], bodies[i].line[1]) <= tol);
                let apart = geom::point_to_segment(p, bodies[j].line[0], bodies[j].line[1]);
                if !met && best.is_none_or(|b| apart < b.2 - 1.0e-9) {
                    best = Some((i, j, apart));
                }
            }
        }
    }
    let (i, j, apart) = best?;
    let (a, b) = if path_number(&bodies[i].path) <= path_number(&bodies[j].path) { (i, j) } else { (j, i) };
    Some((tree.names.get(&bodies[a].path)?.clone(), tree.names.get(&bodies[b].path)?.clone(), apart))
}

/// The walls of a storey that run on past an outline by more than their own thickness, each with how
/// far: from its last crossing with the outline to its end, along the line it was drawn on; and whether a wall is missing there: another
/// wall runs on the same way with nothing to close the two, or it ends at a wall that is in no outline. `outside` is the outline at the
/// walls' outside faces: a wall that ends within it, or at it, does not run past (538E).
pub fn walls_past(job: &mut Job, storey: &str, boundary: &[P2], outside: &[P2]) -> Vec<(String, f64, bool)> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let bodies = crate::carries::bodies(job);
    let tree = Tree::of(&mut job.world);
    // Each with how far, where it ends and which way it goes.
    let mut out: Vec<(String, f64, P2, P2)> = Vec::new();
    for b in bodies.iter().filter(|b| b.storey == storey) {
        // Only a wall that meets the outline runs on past it. (It may be drawn on its face: the outline is along its center.)
        let near = b.thick / 2.0 + tol;
        let off = |p: P2| if in_ring(boundary, p) { 0.0 } else { geom::point_to_outline(p, boundary) };
        let past = b
            .line
            .iter()
            .filter(|p| off(**p) > near && !in_ring(outside, **p) && geom::point_to_outline(**p, outside) > tol)
            .map(|p| {
                let corners = boundary.iter().filter(|c| geom::point_to_segment(**c, b.line[0], b.line[1]) <= near);
                corners.chain(b.line.iter().filter(|q| off(**q) <= near)).map(|c| (geom::dist(*c, *p), *p, *c)).min_by(|x, y| x.0.total_cmp(&y.0))
            })
            .flatten()
            .max_by(|x, y| x.0.total_cmp(&y.0));
        if let Some((far, end, from)) = past.filter(|p| p.0 > b.thick + tol) {
            out.push((b.path.clone(), far, end, [(end[0] - from[0]) / far, (end[1] - from[1]) / far]));
        }
    }
    let missing = |(path, _, end, way): &(String, f64, P2, P2)| {
        out.iter().any(|(other, _, _, its)| other != path && way[0] * its[0] + way[1] * its[1] > 0.7)
            || bodies.iter().any(|b| b.storey == storey && b.path != *path && geom::point_to_segment(*end, b.line[0], b.line[1]) <= b.thick + tol)
    };
    out.iter().map(|p| (tree.names.get(&p.0).cloned().unwrap_or_else(|| p.0.clone()), p.1, missing(p))).collect()
}

/// A floor's outline with each hole cut in it, kept as one line round: out along a cut to the hole, round it the
/// other way and back along the same cut, so that what the line goes round is the floor and nothing else.
/// None where a hole does not lie clear inside the outline.
pub fn with_holes(outline: &[P2], holes: &[Vec<P2>]) -> Option<Vec<P2>> {
    let signed = |r: &[P2]| (0..r.len()).map(|i| r[i][0] * r[(i + 1) % r.len()][1] - r[(i + 1) % r.len()][0] * r[i][1]).sum::<f64>();
    let mut ring: Vec<P2> = outline.to_vec();
    if signed(&ring) < 0.0 {
        ring.reverse();
    }
    let holes: Vec<Vec<P2>> = holes.iter().map(|h| if signed(h) > 0.0 { h.iter().rev().copied().collect() } else { h.clone() }).collect();
    for (n, hole) in holes.iter().enumerate() {
        let clear = |a: P2, b: P2| {
            let crossed = |r: &[P2]| (0..r.len()).any(|i| {
                let (c, d) = (r[i], r[(i + 1) % r.len()]);
                c != a && c != b && d != a && d != b && geom::segments_meet(a, b, c, d)
            }) || r_corner_on(r, a, b);
            !crossed(&ring) && !holes[n..].iter().any(|h| crossed(h))
        };
        let (_, i, j) = (0..ring.len()).flat_map(|i| (0..hole.len()).map(move |j| (i, j))).filter(|&(i, j)| ring.iter().filter(|p| **p == ring[i]).count() == 1 && clear(ring[i], hole[j])).map(|(i, j)| (geom::dist(ring[i], hole[j]), i, j)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        let mut cut: Vec<P2> = ring[..=i].to_vec();
        cut.extend(hole[j..].iter().chain(&hole[..=j]));
        cut.extend(&ring[i..]);
        ring = cut;
    }
    floor_rings(&ring).map(|_| ring)
}

/// A corner of `r`, neither end of a cut, that the cut runs through.
fn r_corner_on(r: &[P2], a: P2, b: P2) -> bool {
    r.iter().any(|c| *c != a && *c != b && geom::point_to_segment(*c, a, b) <= 1.0e-6)
}

/// A floor's outline read back as the line round it and the line round each hole in it (`with_holes`). An outline
/// with no hole is itself. None for one that is neither: its edges cross, or a hole is not inside it.
pub fn floor_rings(ring: &[P2]) -> Option<(Vec<P2>, Vec<Vec<P2>>)> {
    let mut left: Vec<P2> = Vec::new();
    let (mut holes, mut cuts): (Vec<Vec<P2>>, usize) = (Vec::new(), 0);
    for &p in ring {
        if let Some(at) = left.iter().position(|q| *q == p) {
            // Back where it was: what lies between is a hole, or the cut that goes to one.
            let round: Vec<P2> = left.drain(at..).collect();
            match round.len() {
                2 => cuts += 1,
                0 | 1 => return None,
                _ => holes.push(round),
            }
        }
        left.push(p);
    }
    let signed = |r: &[P2]| (0..r.len()).map(|i| r[i][0] * r[(i + 1) % r.len()][1] - r[(i + 1) % r.len()][0] * r[i][1]).sum::<f64>();
    let sound = cuts == holes.len()
        && geom::outline_fault(&left).is_none()
        && holes.iter().enumerate().all(|(n, h)| {
            let clear_of = |r: &[P2]| !(0..h.len()).any(|i| (0..r.len()).any(|k| geom::segments_meet(h[i], h[(i + 1) % h.len()], r[k], r[(k + 1) % r.len()])));
            geom::outline_fault(h).is_none() && signed(h) * signed(&left) < 0.0 && in_ring(&left, h[0]) && clear_of(&left) && holes.iter().enumerate().all(|(m, o)| m == n || (clear_of(o) && !in_ring(o, h[0])))
        });
    sound.then_some((left, holes))
}

/// An outline as a floor keeps it: its corners only, to a ten-thousandth of a foot, from its
/// south-west corner.
fn kept_ring(ccw: &[crate::skeleton::P2]) -> Vec<P2> {
    kept_to(ccw, 1.0e4)
}

/// The same, to so many parts of a foot: at the walls' faces to a millionth, for half a 10 in wall is 0.416667 ft, and to
/// a ten-thousandth a house slab came out a cent of a square foot over.
fn kept_to(ccw: &[crate::skeleton::P2], parts: f64) -> Vec<P2> {
    let mut ring: Vec<P2> = rooms::corners(ccw).into_iter().map(|p| [(p.0 * parts).round() / parts + 0.0, (p.1 * parts).round() / parts + 0.0]).collect();
    if let Some(first) = ring.iter().enumerate().min_by(|(_, a), (_, b)| (a[1], a[0]).partial_cmp(&(b[1], b[0])).unwrap_or(std::cmp::Ordering::Equal)).map(|(i, _)| i) {
        ring.rotate_left(first);
    }
    ring
}

/// The outline moved out to the walls' outside faces: `sides` is each corner of the outline,
/// counter-clockwise, with how far the side that leaves it moves out. Two sides meet where their
/// faces cross. Where one wall runs on straight from another as thick (or the wall is one, and a partition
/// ends on it there) their faces are one line and it has one point there, not two worked from the two sides a hair apart
/// (call 543). Where it runs on from another of a different thickness the outline steps at the joint.
/// At an outside corner so sharp that the faces cross farther from it than the wall is thick, the walls end square (`walls::cap`), and the outline is cut straight across.
fn to_the_outside(sides: &[(crate::skeleton::P2, f64)]) -> Vec<crate::skeleton::P2> {
    let n = sides.len();
    let way = |i: usize| (sides[(i + 1) % n].0 - sides[i].0).unit();
    let mut out = Vec::new();
    for i in 0..n {
        let ((corner, off), before) = (sides[i], sides[(i + n - 1) % n].1);
        let (u, v) = (way((i + n - 1) % n), way(i));
        // The outside is to the right of a counter-clockwise side.
        let (p, q) = (corner + u.perp() * -before, corner + v.perp() * -off);
        let turn = u.cross(v);
        let crossing = (turn.abs() > 1.0e-9).then(|| p + u * ((q - p).cross(v) / turn));
        match crossing {
            Some(c) if turn < -1.0e-3 => out.push(c),
            Some(c) if (c - corner).dot(u).abs() <= 2.0 * before.max(off) => out.push(c),
            None if u.dot(v) > 0.0 && (before - off).abs() <= 1.0e-9 => out.push(p),
            _ => out.extend([p, q]),
        }
    }
    out
}

/// What a level's walls enclose, for telling an outside face from an inside one: the
/// outline of every separate piece the walls make (a house, and a garage that stands
/// apart from it), and the courtyards inside them (a loop of walls standing free inside
/// a piece, with no room in it). Each ring is in feet. A place is indoors when it is
/// inside a piece and in none of its courtyards. Walls that cannot be placed are why not.
pub struct Enclosed {
    pub pieces: Vec<Vec<P2>>,
    pub courtyards: Vec<Vec<P2>>,
    /// Half the thickness of the thickest of the walls that close them, in feet.
    pub half: f64,
}

impl Enclosed {
    pub fn indoors(&self, p: P2) -> bool {
        let within = |ring: &Vec<P2>| {
            let mut odd = false;
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
                    odd = !odd;
                }
            }
            odd
        };
        // In more pieces than courtyards: a shed standing in a courtyard is indoors again.
        self.pieces.iter().filter(|r| within(r)).count() > self.courtyards.iter().filter(|r| within(r)).count()
    }

    /// Whether a place is indoors or on one of the walls round it, to that wall's outside face.
    pub fn holds(&self, p: P2) -> bool {
        self.indoors(p) || self.on_its_walls(p)
    }

    fn on_its_walls(&self, p: P2) -> bool {
        let reach = self.half + crate::check::FIT_TOLERANCE_FT;
        self.pieces.iter().chain(&self.courtyards).any(|r| (0..r.len()).any(|i| geom::point_to_segment(p, r[i], r[(i + 1) % r.len()]) <= reach))
    }

    /// Whether a wall from `a` to `b` is inside the house (calls 475 and 487): it starts and ends on or inside the outside
    /// walls, and between them it runs indoors. One along an outside wall, or from wing to wing outside, is not.
    pub fn wall_is_inside(&self, a: P2, b: P2) -> bool {
        let at = |t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let between = || (1..16).map(|i| at(f64::from(i) / 16.0));
        self.holds(a) && self.holds(b) && between().all(|p| self.holds(p)) && between().any(|p| self.indoors(p) && !self.on_its_walls(p))
    }
}

/// See [`Enclosed`]. The pieces and loops are found as `floor_outline` finds them, and
/// a loop is a courtyard by the same test: it stands free inside a piece, inside no
/// other loop, and no room of the level is in it.
pub fn enclosed(job: &mut Job, storey: &str) -> Result<Enclosed, String> {
    use crate::skeleton::P2 as V;
    let tree = Tree::of(&mut job.world);
    let mut q = job.world.query::<(&Node, &Kind, Option<&Wall>)>();
    let mut all: Vec<(&Node, Option<&Wall>)> = q.iter(&job.world).filter(|(n, k, _)| **k == Kind::Wall && n.parent.as_deref() == Some(storey)).map(|(n, _, w)| (n, w)).collect();
    all.sort_by_key(|(n, _)| path_number(&n.path));
    let (mut placed, mut bounding) = (Vec::new(), Vec::new());
    for (n, w) in all {
        let w = w.ok_or_else(|| format!("{} has no wall line entered", tree.called(&n.path)))?;
        let (wall, _, _, _) = plan_wall(&tree, &n.path, w).map_err(|why| format!("{} cannot be placed ({why})", tree.called(&n.path)))?;
        if w.room_bounding {
            bounding.push(placed.len());
        }
        placed.push(wall);
    }
    let mut rq = job.world.query::<(&Node, &Room)>();
    let rooms_at: Vec<V> = rq.iter(&job.world).filter(|(n, _)| n.parent.as_deref() == Some(storey)).filter_map(|(_, r)| r.point_ft()).map(|p| V(p[0], p[1])).collect();
    Ok(enclosed_of(&placed, &bounding, &rooms_at))
}

/// The pieces and courtyards of walls already placed; `bounding` is which of them bound rooms, by place in `placed`.
pub(super) fn enclosed_of(placed: &[walls::PlanWall], bounding: &[usize], rooms_at: &[crate::skeleton::P2]) -> Enclosed {
    use crate::skeleton::P2 as V;
    let tol = crate::check::FIT_TOLERANCE_FT;
    let lines: Vec<(V, V)> = bounding.iter().map(|&i| walls::centre_line(&placed, i, tol)).map(|[a, b]| (a, b)).collect();
    let outlines: Vec<Vec<V>> = rooms::faces(&lines, tol).into_iter().filter(|f| rooms::area(f) < -tol * tol).collect();
    // How many other outlines each lies wholly inside: none, it is a piece; one, it is a
    // loop standing free inside a piece.
    let inside_of = |a: usize| (0..outlines.len()).filter(|&b| b != a && outlines[a].iter().all(|q| rooms::contains(&outlines[b], *q))).count();
    let depth: Vec<usize> = (0..outlines.len()).map(inside_of).collect();
    let ring = |f: &Vec<V>| -> Vec<P2> { f.iter().map(|p| [p.0, p.1]).collect() };
    let half = bounding.iter().map(|&i| (placed[i].ext - placed[i].int).abs() / 2.0).fold(0.0, f64::max);
    let mut out = Enclosed { pieces: Vec::new(), courtyards: Vec::new(), half };
    for (i, f) in outlines.iter().enumerate() {
        // A loop standing free inside a piece with no room in it is a courtyard, as the
        // floor's outline takes it; what stands free inside a courtyard is a piece again.
        let roomless = !rooms_at.iter().any(|p| rooms::contains(f, *p));
        match depth[i] {
            0 => out.pieces.push(ring(f)),
            1 if roomless => out.courtyards.push(ring(f)),
            2 if outlines.iter().enumerate().any(|(j, o)| j != i && depth[j] == 1 && f.iter().all(|q| rooms::contains(o, *q)) && !rooms_at.iter().any(|p| rooms::contains(o, *p))) => out.pieces.push(ring(f)),
            _ => {}
        }
    }
    out
}
