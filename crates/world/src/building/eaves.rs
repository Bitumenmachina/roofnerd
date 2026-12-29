//! A roof's eave and the walls under it (contracts 487R2, 499R and 488F; calls 487, 490, 499 and 505): the eave line worked from the walls'
//! corners and an overhang, and whether a roof meets its walls. Nothing is moved to make them meet: both figures are a person's.

use bevy_ecs::prelude::*;

use super::{body_ring, shared_ground, walls::wall_faces, Tree, Wall, WallType};
use crate::carries::{self, Body};
use crate::check::{FIT_TOLERANCE_FT, MIN_FOOTPRINT_EDGE_FT};
use crate::components::*;
use crate::job::Job;
use crate::trim::{body, lies_over, path_number, walls_of, WallRec};
use crate::units::{length_said, Len, FT};
use crate::value::{Status, Val};

type Side = (P2, P2);

/// How near a tape reads a roof against the walls' top, in feet: one within 1/4 in of it is not a question (call 499). The figure
/// is the call's; no survey in `record/research/` gives one.
pub(crate) const TAPE_FT: f64 = 0.25 / 12.0;

/// How the overhang an eave line was drawn with is written in its source, before the length and after it (`EaveLine::said`).
const OVERHANG_SAID: (&str, &str) = ("overhang ", " from ");

/// Where a height above plate comes from when none was said (call 505): 0 ft, Assumed.
const NO_PLATE_SAID: &str = "none said, taken as 0 ft";

/// How far past its walls the eave line was drawn (call 505): the roof's own value; of a job saved before it had one, what the
/// outline's source says, as sure as the outline. None where neither says.
pub fn overhang_of(roof: &Footprint) -> Option<Val<Len>> {
    let said = || {
        roof.points
            .source
            .split("; ")
            .filter_map(|said| {
                let (typed, _) = said.strip_prefix(OVERHANG_SAID.0)?.split_once(OVERHANG_SAID.1)?;
                let (len, unit) = crate::units::parse_length(typed).ok()?;
                Some((len.feet(unit).ok()?, Val { value: Some(len), unit: unit.into(), status: roof.points.status, source: roof.points.source.clone() }))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, v)| v)
    };
    roof.overhang.clone().or_else(said)
}

/// The height above plate (call 505): the roof's own value, or 0 ft, Assumed, where none was said.
pub fn plate_of(roof: &Footprint) -> Val<Len> {
    roof.height_above_plate.clone().unwrap_or_else(|| Val { value: Some(Len::One(0.0)), unit: FT.into(), status: Status::Assumed, source: NO_PLATE_SAID.to_string() })
}

/// How far outside a wall's outside face this roof's eave may be and the wall go with it, in feet: 4 ft, or the overhang the roof
/// was drawn with where that is more (call 499; `overhang_of`). The one distance every reader of a roof and its walls goes by: trim's
/// overhangs, the gables, what is under an eave, what a wall carries, what goes with a wall that is moved, and what `check` calls out
/// of reach.
pub fn eave_reach(roof: &Footprint) -> f64 {
    overhang_of(roof).and_then(|v| v.feet()).map_or(carries::ROOF_REACH_FT, |x| x.max(carries::ROOF_REACH_FT))
}

fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn less(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn along(p: P2, u: P2, d: f64) -> P2 {
    [p[0] + u[0] * d, p[1] + u[1] * d]
}
fn way(a: P2, b: P2) -> P2 {
    let (d, long) = (less(b, a), crate::geom::dist(a, b));
    [d[0] / long, d[1] / long]
}
/// The outside of a side that runs counter-clockwise is to its right.
fn right(u: P2) -> P2 {
    [u[1], -u[0]]
}

/// A roof's eave line, worked from its walls' corners and an overhang.
#[derive(Clone, Debug, PartialEq)]
pub struct EaveLine {
    /// Its corners in turn, counter-clockwise, in feet.
    pub points: Vec<P2>,
    /// How many of its sides have no wall under them.
    pub loose: usize,
    /// Which those are, by the way each looks: "north". Where two look one way, with their ends as given.
    pub off: Vec<String>,
    /// As sure as the least sure of the walls it is worked from; Known where it is worked from none.
    pub sure: Status,
    overhang: f64,
}

impl EaveLine {
    /// What the overhang is and from what, as the outline's source says it. `typed` is the overhang as a person gave it, `how` says
    /// whether they typed it or it is a tool's starting figure, and `line` is what a side with no wall is worked from.
    pub fn said(&self, typed: &str, how: &str, line: &str) -> String {
        let from = if self.loose == self.points.len() { line } else { "the walls' outside face" };
        let mut said = if self.overhang == 0.0 { format!("no overhang from {from}") } else { format!("{}{typed}{}{from}, {how}", OVERHANG_SAID.0, OVERHANG_SAID.1) };
        if self.loose == self.points.len() {
            said.push_str(&format!("; no wall under any side ({})", self.off.join(", ")));
        } else if self.loose > 0 {
            said.push_str(&format!("; no wall under {} side{} ({}), worked from {line}", self.loose, if self.loose == 1 { "" } else { "s" }, self.off.join(", ")));
        }
        said
    }
}

/// The eave line over these corners, given either way round. A side along a wall, anywhere in its thickness, is that wall's outside
/// face and the overhang; one along no wall is the line given and the overhang. The wall under a side is the one the eave's overhang
/// is read from (`trim::OVERHANG`): the one it shares most length with, and of equal ones the highest.
pub fn eave_line(job: &mut Job, corners: &[P2], overhang: f64) -> Result<EaveLine, String> {
    if !overhang.is_finite() || overhang < 0.0 {
        return Err("an overhang is a length out from the walls, zero or more".to_string());
    }
    let n = corners.len();
    if n < 3 {
        return Err("a roof has at least 3 corners".to_string());
    }
    if let Some(i) = (0..n).find(|&i| crate::geom::dist(corners[i], corners[(i + 1) % n]) < MIN_FOOTPRINT_EDGE_FT) {
        return Err(format!("corners {} and {} are the same place", i + 1, (i + 1) % n + 1));
    }
    let mut corners = corners.to_vec();
    if (0..n).map(|i| cross(corners[i], corners[(i + 1) % n])).sum::<f64>() < 0.0 {
        corners.reverse();
    }
    let walls = carries::bodies(job);
    let tree = Tree::of(&mut job.world);
    let recs = walls_of(&mut job.world, &tree).0;
    let (mut off, mut sure): (Vec<usize>, Status) = (Vec::new(), Status::Known);
    let mut sides: Vec<Side> = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        let u = way(a, b);
        let under = walls
            .iter()
            .enumerate()
            .filter_map(|(k, w)| {
                let others: Vec<&Body> = walls.iter().filter(|o| o.path != w.path).collect();
                carries::edge_on(w, [a, b], &others, &corners).filter(|on| on.across <= w.thick + FIT_TOLERANCE_FT)?;
                let (v, long) = (way(w.line[0], w.line[1]), crate::geom::dist(w.line[0], w.line[1]));
                let (s, t) = (dot(less(a, w.line[0]), v), dot(less(b, w.line[0]), v));
                Some((s.max(t).min(long) - s.min(t).max(0.0), k, w, v))
            })
            .max_by(|x, y| x.0.total_cmp(&y.0).then(x.2.top.total_cmp(&y.2.top)).then(y.1.cmp(&x.1)));
        let face = under.and_then(|(_, _, w, v)| {
            let at = job.find(&w.path)?;
            let wall = job.world.get::<Wall>(at)?.clone();
            let of = job.find(wall.type_name.value.as_deref()?)?;
            let of = job.world.get::<WallType>(of)?;
            let layers: Vec<_> = of.layers.iter().filter_map(|l| Some((l.function, l.thickness.feet()?))).collect();
            // How far to the left of its line its two faces are.
            let (left, other) = wall_faces(w.thick, &layers, wall.location);
            let (v, off) = if dot(v, u) > 0.0 { (v, -other) } else { ([-v[0], -v[1]], left) };
            let rests = recs.iter().find(|r| r.path == w.path).map_or(Status::Assumed, |r| r.status);
            Some((along(w.line[0], right(v), off), v, rests))
        });
        let (on, v) = match face {
            Some((on, v, rests)) => {
                sure = sure.max(rests);
                (on, v)
            }
            None => {
                off.push(i);
                (a, u)
            }
        };
        sides.push((along(on, right(v), overhang), v));
    }
    // A corner given partway along a straight side leaves the eave straight: both sides are the one farther out.
    let straight = |i: usize| {
        let (u, v) = (way(corners[(i + n - 1) % n], corners[i]), way(corners[i], corners[(i + 1) % n]));
        cross(u, v).abs() < 1.0_f64.to_radians().sin() && dot(u, v) > 0.0
    };
    for i in (0..n).chain(0..n).filter(|&i| straight(i)) {
        let before = (i + n - 1) % n;
        let out = |side: Side| dot(less(side.0, corners[i]), right(side.1));
        let farther = if out(sides[before]) >= out(sides[i]) { sides[before] } else { sides[i] };
        (sides[before], sides[i]) = (farther, farther);
    }
    let kept = |x: f64| (x * 1.0e6).round() / 1.0e6 + 0.0;
    let points = (0..n)
        .map(|i| {
            let ((p, u), (q, v)) = (sides[(i + n - 1) % n], sides[i]);
            let turn = cross(u, v);
            let at = if turn.abs() < 1.0e-9 { along(q, v, dot(less(corners[i], q), v)) } else { along(p, u, cross(less(q, p), v) / turn) };
            [kept(at[0]), kept(at[1])]
        })
        .collect();
    let looks = |i: usize| crate::finish::compass(right(way(corners[i], corners[(i + 1) % n])));
    let at = |p: P2| format!("{},{}", crate::view::num(p[0]), crate::view::num(p[1]));
    let named = |i: usize| match (0..n).filter(|&j| looks(j) == looks(i)).count() {
        1 => looks(i).to_string(),
        _ => format!("{} from {} to {}", looks(i), at(corners[i]), at(corners[(i + 1) % n])),
    };
    Ok(EaveLine { points, loose: off.len(), off: off.into_iter().map(named).collect(), sure, overhang })
}

/// The outline with each side moved out by its own distance (in where it is below zero), each corner to where its two sides then
/// meet, to a millionth of a foot. None where a side would close up.
fn moved_out(ring: &[P2], by: impl Fn(usize) -> f64) -> Option<Vec<P2>> {
    let n = ring.len();
    // Out is to the right of a side that runs counter-clockwise.
    let turned = (0..n).map(|i| cross(ring[i], ring[(i + 1) % n])).sum::<f64>() < 0.0;
    let out = |u: P2| if turned { [-right(u)[0], -right(u)[1]] } else { right(u) };
    let sides: Vec<Side> = (0..n).map(|i| (i, ring[i], way(ring[i], ring[(i + 1) % n]))).map(|(i, p, u)| (along(p, out(u), by(i)), u)).collect();
    let kept = |x: f64| (x * 1.0e6).round() / 1.0e6 + 0.0;
    let moved: Vec<P2> = (0..n)
        .map(|i| {
            let ((p, u), (q, v)) = (sides[(i + n - 1) % n], sides[i]);
            let turn = cross(u, v);
            let at = if turn.abs() < 1.0e-9 { q } else { along(p, u, cross(less(q, p), v) / turn) };
            [kept(at[0]), kept(at[1])]
        })
        .collect();
    (0..n).all(|i| dot(less(moved[(i + 1) % n], moved[i]), sides[i].1) >= MIN_FOOTPRINT_EDGE_FT).then_some(moved)
}

/// Carry the eave line of a roof already drawn to the overhang it holds now, from the one it had (call 511, ruling 2): each side goes
/// out, or in, by the change, and the eave's edge drops, or rises, by the change times the pitch, so that the roof's plane stays where
/// it is at the walls. Says what moved, or why nothing did; None where the two are one. Refused where one eave height cannot do it:
/// sides at more than one pitch.
pub(crate) fn carry_overhang(roof: &mut Footprint, was: Option<Val<Len>>) -> Result<Option<String>, String> {
    carry_overhang_by(roof, was, false)
}

/// The same; with `eave_read`, the eave height was measured on site and stands as read (call 551): the eave line moves, and the plane
/// is that much higher or lower at the walls.
pub(crate) fn carry_overhang_by(roof: &mut Footprint, was: Option<Val<Len>>, eave_read: bool) -> Result<Option<String>, String> {
    let Some(now) = roof.overhang.clone() else { return Ok(None) };
    let Some(to) = now.feet() else { return Ok(None) };
    let Some(from) = was.and_then(|v| v.feet()) else {
        return Ok(Some("The eave line stays where it is drawn: no overhang was known for it before".to_string()));
    };
    let by = to - from;
    if by.abs() < 1.0e-9 {
        return Ok(None);
    }
    let Some(ring) = roof.points_ft() else { return Ok(None) };
    let n = ring.len();
    if n < 3 {
        return Ok(None);
    }
    let mut pitches: Vec<f64> = Vec::new();
    let mut sure = now.status;
    for e in &roof.edges {
        match e.value {
            Some(Rise::Pitch(p)) => {
                sure = sure.max(e.status);
                if !pitches.iter().any(|q| (q - p).abs() < 1.0e-9) {
                    pitches.push(p);
                }
            }
            Some(Rise::Gable) => {}
            None => return Err("the overhang cannot be moved: a side's pitch is not known".to_string()),
        }
    }
    if pitches.len() > 1 {
        let said: Vec<String> = pitches.iter().map(|p| format!("{}:12", crate::view::num(*p))).collect();
        return Err(format!("the overhang cannot be moved: the sides rise at {}, and one eave height cannot drop by each. Move each side and set the eave height", crate::view::listed(&said)));
    }
    let Some(moved) = moved_out(&ring, |_| by) else {
        return Err("the overhang cannot be moved so far: a side of the eave line would close up".to_string());
    };
    let kept = |x: f64| (x * 1.0e6).round() / 1.0e6 + 0.0;
    let drop = pitches.first().map_or(0.0, |p| by * p / 12.0);
    // Written in the unit it was drawn in.
    let per = crate::units::coord_divisor(&roof.points.unit)?;
    let typed = now.value.as_ref().map(|len| crate::units::show_length(len, &now.unit)).unwrap_or_default();
    // What the outline's source said of the overhang is said again of the new one.
    let mut said: Vec<String> = roof.points.source.split("; ").filter(|s| !s.starts_with(OVERHANG_SAID.0) && !s.starts_with("no overhang from ")).map(str::to_string).collect();
    said.push(if to == 0.0 { "no overhang from the walls' outside face".to_string() } else { format!("{}{typed}{}the walls' outside face, typed", OVERHANG_SAID.0, OVERHANG_SAID.1) });
    roof.points = Val { value: Some(moved.iter().map(|p| [kept(p[0] * per), kept(p[1] * per)]).collect()), unit: roof.points.unit.clone(), status: roof.points.status.max(now.status), source: said.join("; ") };
    let went = format!("The eave line moved {} {}", length_said(by.abs()), if by > 0.0 { "out" } else { "in" });
    let Some(eave) = roof.eave_height.feet().filter(|_| drop != 0.0) else { return Ok(Some(went)) };
    if eave_read {
        return Ok(Some(format!("{went}; eave height stays {} as measured: the roof is {} {} at the walls", length_said(eave), length_said(drop.abs()), if drop > 0.0 { "higher" } else { "lower" })));
    }
    let height = kept(eave - drop);
    roof.eave_height = Val { value: Some(Len::One(height)), unit: FT.into(), status: roof.eave_height.status.max(sure), source: format!("{}; moved with the overhang", roof.eave_height.source.trim_end_matches("; moved with the overhang")) };
    Ok(Some(format!("{went}; eave height {}, was {}", length_said(height), length_said(eave))))
}

/// Walls a roof does not meet, by one difference.
#[derive(Clone, Debug, PartialEq)]
struct Miss {
    /// The roof's plane over their outside face, in feet above the job's zero, as a wall's top is.
    at: f64,
    top: f64,
    names: Vec<String>,
}

/// A roof that does not meet the walls under it: its plane, at a wall's outside face, is not at the wall's top and the height above
/// plate (call 505).
#[derive(Clone, Debug, PartialEq)]
pub struct EaveOff {
    pub roof: String,
    /// The walls it does not meet, in the job's order.
    pub walls: Vec<String>,
    /// As sure as the least sure of what it is worked from: the eave's height, the outline, the pitch, the walls' faces and tops, and
    /// the height above plate.
    pub status: Status,
    /// The eave's height, in feet above the job's zero.
    eave: f64,
    /// The height above plate, in feet.
    plate: f64,
    missed: Vec<Miss>,
    /// None of the walls under it meets it, and all miss it alike.
    all: bool,
    /// None of the walls under it meets it.
    none_met: bool,
}

impl EaveOff {
    /// How far clear of the walls under it the roof stands, in feet: over the nearest of them, where it meets none. None where it meets
    /// one, or is no higher than one (contract 543K).
    pub(super) fn clear_by(&self) -> Option<f64> {
        let least = self.missed.iter().map(|m| m.at - m.top - self.plate).reduce(f64::min)?;
        (self.none_met && least > 0.0).then_some(least)
    }

    /// "roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft": by how much, and the two heights compared. Where it
    /// meets some of its walls, or misses them by different heights, the walls are named; a height above plate that was said is too.
    pub fn said(&self) -> String {
        let plate = if self.plate == 0.0 { String::new() } else { format!(" plus {} above plate", length_said(self.plate)) };
        let each = self.missed.iter().map(|m| {
            let off = m.at - m.top - self.plate;
            let by = format!("{} {}", length_said(off.abs()), if off > 0.0 { "above" } else { "below" });
            let what = if self.all { "the walls' top".to_string() } else { format!("the top of {}", m.names.join(", ")) };
            format!("{by} {what}{plate}: {} at the outside face, top at {}", length_said(m.at), length_said(m.top))
        });
        format!("{ROOF_OFF}{}", each.collect::<Vec<_>>().join("; "))
    }

    /// The figures it is worked from: "eave height 9 ft; at the walls' outside face 9 ft 6 in; walls' top 9 ft".
    pub fn drawn(&self) -> String {
        let each = self.missed.iter().map(|m| {
            let (at, top) = (length_said(m.at), length_said(m.top));
            if self.all { format!("at the walls' outside face {at}; walls' top {top}") } else { format!("at the outside face of {} {at}; top {top}", m.names.join(", ")) }
        });
        let plate = (self.plate != 0.0).then(|| format!("height above plate {}", length_said(self.plate)));
        std::iter::once(format!("eave height {}", length_said(self.eave))).chain(each).chain(plate).collect::<Vec<_>>().join("; ")
    }
}

/// How the sentence of a roof off its walls opens (`EaveOff::said`): then a length.
pub(crate) const ROOF_OFF: &str = "roof ";

/// The walls an eave stands over: at each place along it, the highest wall there. A wall that comes down carries nothing, and one
/// whose line is outside the roof's outline (the house a lower roof runs up to) is not under it. Nor is one of `up_to`: a taller wall
/// under a higher roof, that this one runs up to; nor a wall in line under such a one.
fn under_eave<'a>(walls: &'a [WallRec], bodies: &[Body], edge: [P2; 2], ring: &[P2], reach: f64, up_to: &[&WallRec]) -> Vec<&'a WallRec> {
    let long = crate::geom::dist(edge[0], edge[1]);
    if long <= FIT_TOLERANCE_FT {
        return Vec::new();
    }
    let u = way(edge[0], edge[1]);
    let in_ring = |p: P2| crate::vif::inside(ring, p) || crate::geom::point_to_outline(p, ring) <= FIT_TOLERANCE_FT;
    let over: Vec<(f64, f64, &WallRec)> = walls
        .iter()
        .filter(|w| !up_to.iter().any(|t| t.path == w.path || (t.top > w.top && carries::over(t.line, t.thick, w.line).is_some())))
        .filter(|w| in_ring(along(w.line[0], less(w.line[1], w.line[0]), 0.5)) && lies_over(w, bodies, edge, ring, reach).is_some())
        .map(|w| {
            let (s, t) = (dot(less(w.line[0], edge[0]), u), dot(less(w.line[1], edge[0]), u));
            (s.min(t).max(0.0), s.max(t).min(long), w)
        })
        .collect();
    let mut cuts: Vec<f64> = over.iter().flat_map(|(s, t, _)| [*s, *t]).collect();
    cuts.sort_by(f64::total_cmp);
    let mut found: Vec<&WallRec> = Vec::new();
    for piece in cuts.windows(2).filter(|c| c[1] - c[0] > FIT_TOLERANCE_FT) {
        let mid = (piece[0] + piece[1]) / 2.0;
        let highest = over.iter().filter(|(s, t, _)| *s < mid && mid < *t).map(|o| o.2).reduce(|a, b| if b.top > a.top { b } else { a });
        if let Some(w) = highest.filter(|w| !found.iter().any(|f| f.path == w.path)) {
            found.push(w);
        }
    }
    found
}

/// A roof as `eaves_off` compares it, in feet.
struct Compared {
    path: String,
    /// Its outline, counter-clockwise, and each side's pitch, in 12, with how sure it is; None for a gable.
    ring: Vec<P2>,
    pitch: Vec<Option<(f64, Status)>>,
    eave: f64,
    plate: f64,
    /// As sure as the eave's height, the outline and the height above plate.
    sure: Status,
    reach: f64,
}

impl Compared {
    fn of(path: &str, f: &Footprint) -> Option<Compared> {
        let (eave, plate) = (f.eave_height.feet()?, plate_of(f));
        let mut ring = f.points_ft()?;
        let mut pitch: Vec<Option<(f64, Status)>> = f.edges.iter().map(|e| if let Some(Rise::Pitch(p)) = e.value { Some((p, e.status)) } else { None }).collect();
        let n = ring.len();
        if pitch.len() != n || n < 3 {
            return None;
        }
        if (0..n).map(|i| cross(ring[i], ring[(i + 1) % n])).sum::<f64>() < 0.0 {
            // Side i runs from corner i to the next: turned round, the sides follow, and the last stays last.
            ring.reverse();
            pitch[..n - 1].reverse();
        }
        Some(Compared { path: path.to_string(), sure: f.eave_height.status.max(f.points.status).max(plate.status), eave, plate: plate.feet()?, ring, pitch, reach: eave_reach(f) })
    }

    fn side(&self, i: usize) -> [P2; 2] {
        [self.ring[i], self.ring[(i + 1) % self.ring.len()]]
    }

    /// How high the roof is over a place on the plan: up from the eave of the side it is nearest by height.
    fn over(&self, p: P2) -> f64 {
        let up = self.pitch.iter().enumerate().filter_map(|(i, x)| x.map(|(rise, _)| crate::geom::point_to_segment(p, self.side(i)[0], self.side(i)[1]) * rise / 12.0));
        self.eave + up.fold(f64::INFINITY, f64::min)
    }

    fn covers(&self, w: &WallRec, p: P2) -> bool {
        crate::vif::inside(&self.ring, p) || crate::geom::point_to_outline(p, &self.ring) <= w.thick + FIT_TOLERANCE_FT
    }
}

/// How far a wall's outside face is in from this side of an outline that runs counter-clockwise: its overhang there, below zero where
/// the face is past it.
fn face_in_from(w: &WallRec, side: [P2; 2]) -> f64 {
    let (out, v) = (right(way(side[0], side[1])), way(w.line[0], w.line[1]));
    let left = dot([-v[1], v[0]], out);
    let line = dot(less(along(w.line[0], less(w.line[1], w.line[0]), 0.5), side[0]), out);
    -(line + (w.ext * left).max(w.int * left))
}

/// The most ground two roofs share that is no roof over a roof (call 542), in SF: they meet along a line, or lap by a sliver.
const SLIVER_SF: f64 = 1.0;

/// A roof on the plan, at its walls: its outline less its own overhang (call 542).
struct AtWalls {
    path: String,
    name: String,
    ring: Vec<P2>,
}

/// A roof's outline at its walls: each side in by the overhang the roof was drawn with, or, where none was said, by how far it is
/// past the outside face of the wall under it; a side with no wall under it as it is drawn. Counter-clockwise.
fn at_walls(roof: &Footprint, walls: &[WallRec], bodies: &[Body]) -> Option<Vec<P2>> {
    let mut ring = roof.points_ft().filter(|r| r.len() >= 3)?;
    if (0..ring.len()).map(|i| cross(ring[i], ring[(i + 1) % ring.len()])).sum::<f64>() < 0.0 {
        ring.reverse();
    }
    let said = overhang_of(roof).and_then(|v| v.feet());
    let reach = eave_reach(roof);
    let past: Vec<f64> = (0..ring.len())
        .map(|i| {
            said.unwrap_or_else(|| {
                let side = [ring[i], ring[(i + 1) % ring.len()]];
                let past = under_eave(walls, bodies, side, &ring, reach, &[]).into_iter().map(|w| face_in_from(w, side)).fold(f64::INFINITY, f64::min);
                if past.is_finite() { past.max(0.0) } else { 0.0 }
            })
        })
        .collect();
    let moved = moved_out(&ring, |i| -past[i]);
    Some(moved.unwrap_or(ring))
}

/// What of this ground, in SF, is walls, a wall over a wall once.
fn walls_in(a: &[P2], b: &[P2], bodies: &[Body]) -> f64 {
    let mut seen: Vec<&Body> = Vec::new();
    for w in bodies {
        let same = |o: &&Body| (0..2).any(|k| crate::geom::dist(o.line[0], w.line[k]) <= FIT_TOLERANCE_FT && crate::geom::dist(o.line[1], w.line[1 - k]) <= FIT_TOLERANCE_FT);
        if crate::geom::dist(w.line[0], w.line[1]) > FIT_TOLERANCE_FT && !seen.iter().any(same) {
            seen.push(w);
        }
    }
    seen.into_iter().map(|w| shared_ground(&[a, b, &body_ring(w)])).sum()
}

/// The ground two roofs cover, in SF; None where that is a sliver, or no more than the wall both of them come to.
fn roofed_twice(a: &[P2], b: &[P2], bodies: &[Body]) -> Option<f64> {
    let ground = shared_ground(&[a, b]);
    (ground > SLIVER_SF && ground - walls_in(a, b, bodies) > SLIVER_SF).then_some(ground)
}

/// Every roof of the job drawn from an outline that is not coming down, at its walls, in the job's order; and the walls.
fn roofs_at_walls(job: &mut Job) -> (Vec<AtWalls>, Vec<WallRec>, Vec<Body>) {
    let gone = crate::components::demolished(&mut job.world);
    let tree = Tree::of(&mut job.world);
    let mut walls = walls_of(&mut job.world, &tree).0;
    walls.retain(|w| !gone.contains(&w.path) && w.height.is_ok());
    let bodies: Vec<Body> = walls.iter().map(body).collect();
    let mut q = job.world.query::<(&Node, &Footprint)>();
    let mut roofs: Vec<AtWalls> = q
        .iter(&job.world)
        .filter(|(n, _)| !gone.contains(&n.path))
        .filter_map(|(n, f)| Some(AtWalls { path: n.path.clone(), name: if n.name.is_empty() { n.path.clone() } else { n.name.clone() }, ring: at_walls(f, &walls, &bodies)? }))
        .collect();
    roofs.sort_by_key(|r| path_number(&r.path));
    (roofs, walls, bodies)
}

/// A roof already over the ground another is drawn on (call 542).
#[derive(Clone, Debug, PartialEq)]
pub struct RoofThere {
    pub path: String,
    pub name: String,
    /// The ground under both, at their walls, in SF.
    pub ground: f64,
}

/// The roofs of the job already over the ground this outline would roof, the most of it first (call 542). Two that meet along a line,
/// on one wall, or that lap by their overhangs alone, are over other ground.
pub fn roofs_there(job: &mut Job, new: &Footprint) -> Vec<RoofThere> {
    let (roofs, walls, bodies) = roofs_at_walls(job);
    let Some(ring) = at_walls(new, &walls, &bodies) else { return Vec::new() };
    let mut there: Vec<RoofThere> = roofs.into_iter().filter_map(|r| Some(RoofThere { ground: roofed_twice(&ring, &r.ring, &bodies)?, path: r.path, name: r.name })).collect();
    there.sort_by(|a, b| b.ground.total_cmp(&a.ground));
    there
}

/// "Main roof is already over 832 SF of this ground: a second roof there would be counted twice"; None where none is there.
pub fn roofs_there_said(there: &[RoofThere]) -> Option<String> {
    let (first, rest) = there.split_first()?;
    let more: String = rest.iter().map(|r| format!(", and {} over {}", r.name, ground_said(r.ground))).collect();
    Some(format!("{} is already over {} of this ground{more}: a second roof there would be counted twice", first.name, ground_said(first.ground)))
}

/// An area on the plan as these sentences say it: "1,120 SF", "48.25 SF".
pub(crate) fn ground_said(sf: f64) -> String {
    let figure = crate::view::figure_shown(sf, 2);
    format!("{} SF", if figure.contains('.') { figure.trim_end_matches('0').trim_end_matches('.') } else { &figure })
}

/// Two roofs of the job over the same ground (call 542): drawn so on purpose, brought in, or saved so by an older program.
#[derive(Clone, Debug, PartialEq)]
pub struct RoofedTwice {
    /// The two, by path and name: the later one, and the one it is over.
    pub roof: (String, String),
    pub over: (String, String),
    /// The ground under both, at their walls, in SF.
    pub ground: f64,
    /// Whether something is priced on each of the two.
    pub priced: bool,
}

impl RoofedTwice {
    /// "R2 is over Main roof: 832 SF is under both, and both are priced".
    pub fn said(&self) -> String {
        format!("{} is over {}: {} is under both, and both are {}", self.roof.1, self.over.1, ground_said(self.ground), if self.priced { "priced" } else { "counted" })
    }
}

/// Every two roofs of the job over the same ground.
pub fn roofed_twice_in(job: &mut Job) -> Vec<RoofedTwice> {
    let (roofs, _, bodies) = roofs_at_walls(job);
    if roofs.len() < 2 {
        return Vec::new();
    }
    let priced: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(&Node, Option<&Cost>, Option<&Allowance>)>();
        let on = |(n, cost, allowance): (&Node, Option<&Cost>, Option<&Allowance>)| (allowance.is_some() || cost.is_some_and(|c| !c.lines.is_empty())).then(|| [Some(n.path.clone()), n.parent.clone()]);
        q.iter(&job.world).filter_map(on).flatten().flatten().collect()
    };
    let mut out = Vec::new();
    for (i, b) in roofs.iter().enumerate() {
        for a in &roofs[..i] {
            if let Some(ground) = roofed_twice(&a.ring, &b.ring, &bodies) {
                let of = |r: &AtWalls| (r.path.clone(), r.name.clone());
                out.push(RoofedTwice { roof: of(b), over: of(a), ground, priced: priced.contains(&a.path) && priced.contains(&b.path) });
            }
        }
    }
    out
}

/// Every roof worked out from its outline that does not meet the walls under it (call 505). It meets a wall where its plane, at the
/// wall's outside face, stands at the wall's top and the height above plate, within what a tape reads; the eave's edge is lower by the
/// overhang times the pitch of its side. A roof with a figure not known, and a wall that cannot be placed, are asked for where they
/// stand and are not compared.
pub fn eaves_off(job: &mut Job) -> Vec<EaveOff> {
    let mut roofs: Vec<Compared> = {
        let mut q = job.world.query::<(&Node, &Footprint)>();
        q.iter(&job.world).filter_map(|(node, f)| Compared::of(&node.path, f)).collect()
    };
    if roofs.is_empty() {
        return Vec::new();
    }
    roofs.sort_by_key(|r| path_number(&r.path));
    let tree = Tree::of(&mut job.world);
    let coming_down: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(&Node, &Work)>();
        q.iter(&job.world).filter(|(_, w)| w.status.value == Some(WorkStatus::Demolish)).map(|(n, _)| n.path.clone()).collect()
    };
    let mut walls = walls_of(&mut job.world, &tree).0;
    walls.retain(|w| !coming_down.contains(&w.path) && w.height.is_ok());
    let bodies: Vec<Body> = walls.iter().map(body).collect();
    let mut out = Vec::new();
    for roof in &roofs {
        // Walls taller than this roof with a higher roof over them carry that one, and this roof runs up to them (call 499).
        let up_to: Vec<&WallRec> = walls
            .iter()
            .filter(|w| {
                let mid = along(w.line[0], less(w.line[1], w.line[0]), 0.5);
                let here = roof.over(mid) + TAPE_FT;
                w.top + roof.plate > here && roofs.iter().any(|o| o.path != roof.path && o.covers(w, mid) && o.over(mid) > here)
            })
            .collect();
        // Each wall under an eave, with the height of the roof's plane at its outside face and how sure its pitch is.
        let mut under: Vec<(&WallRec, f64, Status)> = Vec::new();
        for (i, rise) in roof.pitch.iter().enumerate() {
            let Some((rise, sure)) = rise else { continue };
            for w in under_eave(&walls, &bodies, roof.side(i), &roof.ring, roof.reach, &up_to) {
                if !under.iter().any(|u| u.0.path == w.path) {
                    under.push((w, roof.eave + face_in_from(w, roof.side(i)) * rise / 12.0, *sure));
                }
            }
        }
        under.sort_by_key(|u| path_number(&u.0.path));
        let off: Vec<&(&WallRec, f64, Status)> = under.iter().filter(|(w, at, _)| (at - w.top - roof.plate).abs() > TAPE_FT + 1.0e-9).collect();
        if off.is_empty() {
            continue;
        }
        let mut missed: Vec<Miss> = Vec::new();
        for (w, at, _) in &off {
            match missed.iter_mut().find(|m| (m.at - at).abs() <= FIT_TOLERANCE_FT && (m.top - w.top).abs() <= FIT_TOLERANCE_FT) {
                Some(m) => m.names.push(tree.called(&w.path)),
                None => missed.push(Miss { at: *at, top: w.top, names: vec![tree.called(&w.path)] }),
            }
        }
        out.push(EaveOff {
            roof: roof.path.clone(),
            all: off.len() == under.len() && missed.len() == 1,
            none_met: off.len() == under.len(),
            walls: off.iter().map(|(w, ..)| w.path.clone()).collect(),
            status: off.iter().map(|(w, _, pitch)| w.height_status.max(w.status).max(*pitch)).fold(roof.sure, Status::max),
            eave: roof.eave,
            plate: roof.plate,
            missed,
        });
    }
    out
}
