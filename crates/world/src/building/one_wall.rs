//! One wall, one length and one area, everywhere it is read (contract 488F, call 505): an outside wall at its outside face, corner
//! to corner; a partition by its length and one face. And a room's clear width and depth, between the faces of its walls.
//! The figures on the wall's center line stay on the wall for what is framed between corners (`plan_length`, `face_area`, `net_area`).

use super::eaves::TAPE_FT;
use super::*;

/// On a wall that is read at its outside face. Worked out with the wall's figures and never saved.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsideWall;

/// A wall as it is read.
#[derive(Clone, Debug)]
pub struct WallRead {
    /// Read at its outside face; else by its length and one face.
    pub outside: bool,
    pub length: Derived,
    pub face: Derived,
    pub net: Derived,
}

/// Which face those are, as every screen says it.
pub fn face_said(outside: bool) -> &'static str {
    if outside { "outside face" } else { "one face" }
}

/// The names of the figures a wall is read by: length, face, net.
pub fn wall_figures(outside: bool) -> [&'static str; 3] {
    if outside { ["outside_length", "outside_area", "outside_net_area"] } else { ["plan_length", "face_area", "net_area"] }
}

/// Which of a wall's figures are on its center line.
pub fn on_center_line(kind: Kind, figure: &str) -> bool {
    kind == Kind::Wall && matches!(figure, "plan_length" | "face_area" | "net_area")
}

impl WallRead {
    pub fn face_said(&self) -> &'static str {
        face_said(self.outside)
    }
}

/// Mark each wall read at its outside face: one whole side of it out of doors and none of the other. A wall out of doors along part
/// of a side, or on both, is read by its length and one face, as a partition is.
pub(super) fn mark(world: &mut World, faced: &HashMap<String, Result<super::faces::Faced, String>>) {
    let mut q = world.query::<(Entity, &Node, &Kind, Option<&OutsideWall>)>();
    let walls: Vec<(Entity, bool, bool)> = q
        .iter(world)
        .filter(|(_, _, k, _)| **k == Kind::Wall)
        .map(|(e, n, _, was)| {
            let is = matches!(faced.get(&n.path), Some(Ok(f)) if (0..2).any(|side| {
                f.stretches.iter().any(|s| s.side == side) && f.stretches.iter().all(|s| s.outside == (s.side == side))
            }));
            (e, is, was.is_some())
        })
        .collect();
    for (e, is, was) in walls {
        match (is, was) {
            (true, false) => drop(world.entity_mut(e).insert(OutsideWall)),
            (false, true) => drop(world.entity_mut(e).remove::<OutsideWall>()),
            _ => {}
        }
    }
}

/// A wall's length, face and net as every takeoff, total, tag and panel reads them. None for what is no wall, or has no figures yet.
pub fn wall_read(world: &World, e: Entity) -> Option<WallRead> {
    if world.get::<Kind>(e) != Some(&Kind::Wall) {
        return None;
    }
    let (m, outside) = (world.get::<Measure>(e)?, world.get::<OutsideWall>(e).is_some());
    let [length, face, net] = wall_figures(outside).map(|name| m.0.get(name).cloned());
    let mut net = net?;
    // A hole the BIM file gave and nothing cut (contract 461A2) is said on the net the wall is read by too.
    if let Some(center) = m.0.get("net_area").filter(|c| outside && net.value.is_some() && c.note.contains(crate::components::NOT_CUT_SAID)) {
        net.status = net.status.max(center.status);
        net.note = center.note.clone();
    }
    Some(WallRead { outside, length: length?, face: face?, net })
}

/// A room's clear size: its width, the side nearer left to right on the plan, and its depth, in feet, as sure as its floor area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClearSize {
    pub width: f64,
    pub depth: f64,
    pub status: Status,
}

impl ClearSize {
    /// "11 ft 4 in × 15 ft".
    pub fn said(&self) -> String {
        format!("{} × {}", units::length_said(self.width), units::length_said(self.depth))
    }
}

/// Why a room has no clear size.
pub const NOT_A_RECTANGLE: &str = "not a rectangle";

/// Each room's clear size by path, or why it has none (call 505): a room that is a rectangle to a tape's quarter inch has one.
pub fn clear_sizes(job: &mut Job) -> BTreeMap<String, Result<ClearSize, &'static str>> {
    let mut q = job.world.query::<(&Node, &Kind, Option<&Measure>)>();
    let rooms: Vec<(String, Option<(f64, Status)>)> =
        q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Room).map(|(n, _, m)| (n.path.clone(), m.and_then(|m| m.0.get("floor_area")).and_then(|d| Some((d.value?, d.status))))).collect();
    if rooms.is_empty() {
        return BTreeMap::new();
    }
    let outlines = room_outlines(job);
    rooms
        .into_iter()
        .map(|(path, floor)| {
            let size = match (outlines.get(&path), floor) {
                (Some(ring), Some((area, status))) => rectangle(ring, area).map(|[width, depth]| ClearSize { width, depth, status }).ok_or(NOT_A_RECTANGLE),
                _ => Err("no walls close round it"),
            };
            (path, size)
        })
        .collect()
}

/// The two sides of an outline that is a rectangle to a tape's quarter inch, the one nearer left to right first. `area` is the
/// floor inside it: less than the outline's where something stands free in the room, which then has no one clear size.
fn rectangle(ring: &[P2], area: f64) -> Option<[f64; 2]> {
    let n = ring.len();
    let side = |i: usize| (ring[i], ring[(i + 1) % n]);
    let far = |(a, b): (P2, P2)| (b[0] - a[0]).hypot(b[1] - a[1]);
    let longest = (0..n).map(side).max_by(|a, b| far(*a).total_cmp(&far(*b)))?;
    let long = far(longest);
    if n < 4 || long <= TAPE_FT {
        return None;
    }
    let u = [(longest.1[0] - longest.0[0]) / long, (longest.1[1] - longest.0[1]) / long];
    // The outline measured along its longest side and square to it, and the box it fills.
    let over = |dir: P2| ring.iter().map(|p| p[0] * dir[0] + p[1] * dir[1]).collect::<Vec<f64>>();
    let (along, across) = (over(u), over([-u[1], u[0]]));
    let ends = |v: &[f64]| v.iter().fold((f64::MAX, f64::MIN), |m, x| (m.0.min(*x), m.1.max(*x)));
    let ((a0, a1), (b0, b1)) = (ends(&along), ends(&across));
    let on = |x: f64, (lo, hi): (f64, f64)| (x - lo).min(hi - x) <= TAPE_FT;
    let boxed = (0..n).all(|i| on(along[i], (a0, a1)) || on(across[i], (b0, b1)));
    let (l, w) = (a1 - a0, b1 - b0);
    if !boxed || l * w - area > TAPE_FT * 2.0 * (l + w) {
        return None;
    }
    Some(if u[0].abs() >= u[1].abs() { [l, w] } else { [w, l] })
}
