//! One wall, one length and one area, everywhere it is read (contract 488F, call 505): an outside wall at its outside face, corner
//! to corner; a partition by its length and one face. And a room's clear width and depth, between the faces of its walls.
//! The figures on the wall's center line stay on the wall for what is framed between corners (`plan_length`, `face_area`, `net_area`).

use super::eaves::TAPE_FT;
use super::*;

/// On a wall that is read at its outside face. Worked out with the wall's figures and never saved.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutsideWall;

/// On one of those that only the direction it was drawn says is outside (standing alone, or in a run that does not turn). A line
/// typed on it keeps the figures typed (`is_outside_typed`), and so does an allowance (call 543).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OutsideByDirection;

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
    let walls: Vec<(Entity, bool, bool, bool)> = q
        .iter(world)
        .filter(|(_, _, k, _)| **k == Kind::Wall)
        .map(|(e, n, _, was)| {
            let is = matches!(faced.get(&n.path), Some(Ok(f)) if f.outside_wall());
            let by_direction = is && matches!(faced.get(&n.path), Some(Ok(f)) if f.taken == Some(super::faces::BY_DIRECTION));
            (e, is, was.is_some(), by_direction)
        })
        .collect();
    for (e, is, was, by_direction) in walls {
        if by_direction {
            world.entity_mut(e).insert(OutsideByDirection);
        } else {
            world.entity_mut(e).remove::<OutsideByDirection>();
        }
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
    read_as(world.get::<Measure>(e)?, world.get::<OutsideWall>(e).is_some())
}

/// The net area an outside wall's allowance is on, its outside face's (call 543). None where it is on the figure of its kind.
pub(crate) fn allowance_on(world: &World, e: Entity) -> Option<Derived> {
    wall_read(world, e).filter(|r| r.outside && world.get::<OutsideByDirection>(e).is_none()).map(|r| r.net)
}

/// The same from a wall's figures as they are worked, before the wall holds them.
pub(crate) fn read_as(m: &Measure, outside: bool) -> Option<WallRead> {
    let [length, face, net] = wall_figures(outside).map(|name| m.0.get(name).cloned());
    let mut net = net?;
    // A hole the BIM file gave and nothing cut (contract 461A2) is said on the net the wall is read by too.
    if let Some(center) = m.0.get("net_area").filter(|c| outside && net.value.is_some() && c.note.contains(crate::components::NOT_CUT_SAID)) {
        net.status = net.status.max(center.status);
        net.note = center.note.clone();
    }
    Some(WallRead { outside, length: length?, face: face?, net })
}

/// The length of each wall read at its outside face, by path, from the walls as they stand: before the job's figures are worked again.
pub fn outside_lengths(job: &mut Job) -> HashMap<String, f64> {
    let tree = Tree::of(&mut job.world);
    super::faces::all(&mut job.world, &tree).into_iter().filter_map(|(path, f)| f.ok().filter(|f| f.outside_wall()).map(|f| (path, f.length(true)))).collect()
}

/// A formula as it is written on an outside wall (call 511, ruling 1): the figures on its center line that it names are its outside
/// ones. None where it names none.
pub fn on_the_outside(quantity: &str) -> Option<String> {
    let outside = |name: &str| match name {
        "plan_length" => Some("outside_length".to_string()),
        "face_area" => Some("outside_area".to_string()),
        "net_area" => Some("outside_net_area".to_string()),
        "net_length" => Some("outside_net_length".to_string()),
        _ => name.strip_prefix(crate::formula::BELOW).map(|height| format!("{}{height}", crate::formula::OUTSIDE_BELOW)),
    };
    crate::formula::renamed(quantity, outside)
}

/// An assembly's lines as they are written onto a wall (call 511, ruling 1): on an outside one they name its outside figures. An
/// assembly that finishes both faces is a partition's, and goes on as it is written: laid before the walls round it, it would name a
/// face that is none once they close.
pub(crate) fn written_on(job: &mut Job, path: &str, lines: &[CostLine]) -> Vec<CostLine> {
    let both = |l: &CostLine| crate::formula::parse(&l.quantity).is_ok_and(|e| crate::formula::names(&e).iter().any(|n| n == "both_faces_net_area"));
    let quantity = |l: &CostLine| on_the_outside(&l.quantity).filter(|_| !by_center_line(l)).unwrap_or_else(|| l.quantity.clone());
    let as_outside: Vec<CostLine> = lines.iter().map(|l| CostLine { quantity: quantity(l), ..l.clone() }).collect();
    if as_outside == lines || lines.iter().any(both) || !is_outside(job, path) {
        return lines.to_vec();
    }
    as_outside
}

/// A line of Division 3 is taken on the wall's center line (call 521, ruling 2): concrete, forms and bars taken by the outside
/// dimensions count each corner twice.
pub(crate) fn by_center_line(line: &CostLine) -> bool {
    line.division == Some(crate::components::Division::Concrete)
}

/// The lines a person typed on an outside wall that were put in its outside figures, by name, each as it was typed. Never saved: it
/// stands for as long as the job is open, so that a line put in Division 3 after it is typed goes back to the center line.
#[derive(Component, Clone, Debug, Default)]
pub(crate) struct AsTyped(pub(crate) BTreeMap<String, String>);

/// Whether the walls as they stand have this one read at its outside face.
pub(crate) fn is_outside(job: &mut Job, path: &str) -> bool {
    job.kind(path) == Some(Kind::Wall) && outside_lengths(job).contains_key(path)
}

/// The same for a line typed by a person: not on a wall standing alone, or in a run that does not turn, of which only the direction
/// it was drawn says it is an outside one. A partition is drawn so before the walls round it: a line on it that named its outside
/// face would come to nothing, without a word, once they close.
pub(crate) fn is_outside_typed(job: &mut Job, path: &str) -> bool {
    let tree = Tree::of(&mut job.world);
    job.kind(path) == Some(Kind::Wall) && super::faces::all(&mut job.world, &tree).remove(path).and_then(Result::ok).is_some_and(|f| f.outside_wall() && f.taken != Some(super::faces::BY_DIRECTION))
}

/// An assembly's line as it stands on a thing that has it as `has`: in the outside figures where `has` was written in them.
pub(crate) fn as_it_has(of: &CostLine, has: &CostLine) -> CostLine {
    let outside = on_the_outside(&of.quantity).filter(|q| !by_center_line(of) && *q == has.quantity);
    CostLine { quantity: outside.unwrap_or_else(|| of.quantity.clone()), ..of.clone() }
}

/// What a wall's cost over its area is worked by (call 515 point 3): what its lines come to over the net area it is read by. None
/// where it is not read at its outside face: its rate is over its one figure already.
pub fn outside_rate(world: &World, e: Entity, rate: &Derived) -> Option<Derived> {
    let read = wall_read(world, e).filter(|r| r.outside)?;
    let detail = world.get::<Priced>(e)?.0.get("detail")?;
    let f = format!("detail ÷ {}", wall_figures(true)[2]);
    Some(match (detail.value, read.net.value) {
        (Some(amount), Some(net)) if net > 0.0 => Derived::new(Some(amount / net), &rate.unit, &[detail.status, read.net.status], &f, &rate.inputs),
        (None, _) => Derived::refused(&rate.unit, &f, &rate.inputs, &detail.note),
        (_, None) => Derived::refused(&rate.unit, &f, &rate.inputs, "its outside net area has no figure"),
        _ => Derived::refused(&rate.unit, &f, &rate.inputs, "its outside net area is nothing, and a price cannot be spread over nothing"),
    })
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

/// Why a room has no clear size: its walls close round it, and a room placed before it has the space they close (call 533).
pub const ANOTHER_HAS_IT: &str = "another room has its space";

/// How far a place on a wall is from the outside corner its line starts in from, in feet: `along` is from the line's first point.
/// None where the wall was not laid by its outside face, or its outside face makes no such corner there (call 533).
pub fn from_outside_corner(job: &mut Job, wall: &str, along: f64) -> Option<f64> {
    let e = job.find(wall)?;
    let w = job.world.get::<Wall>(e)?;
    if w.face.as_ref()?.face.value.as_deref() != Some(OUTSIDE_FACE) {
        return None;
    }
    let [a, _] = w.line_ft()?;
    let tree = Tree::of(&mut job.world);
    let faced = super::faces::all(&mut job.world, &tree).remove(wall)?.ok().filter(|f| f.outside_wall())?;
    let (corner, far) = faced.ends?;
    let start = crate::skeleton::P2(a[0], a[1]);
    let past = (start - corner).dot((far - corner).unit());
    (past > crate::check::FIT_TOLERANCE_FT).then_some(along + past)
}

/// Each room's clear size by path, or why it has none (call 505): a room that is a rectangle to a tape's quarter inch has one.
pub fn clear_sizes(job: &mut Job) -> BTreeMap<String, Result<ClearSize, &'static str>> {
    let mut q = job.world.query::<(&Node, &Kind, Option<&Measure>)>();
    let rooms: Vec<(String, Option<(f64, Status)>)> =
        q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Room).map(|(n, _, m)| (n.path.clone(), m.and_then(|m| m.0.get("floor_area")).and_then(|d| Some((d.value?, d.status))))).collect();
    if rooms.is_empty() {
        return BTreeMap::new();
    }
    let (outlines, in_another) = room_spaces(job);
    rooms
        .into_iter()
        .map(|(path, floor)| {
            let size = match (outlines.get(&path), floor) {
                (Some(ring), Some((area, status))) => rectangle(ring, area).map(|[width, depth]| ClearSize { width, depth, status }).ok_or(NOT_A_RECTANGLE),
                _ if in_another.contains_key(&path) => Err(ANOTHER_HAS_IT),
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
