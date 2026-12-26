//! A roof's eave and the walls under it (contracts 487R2 and 499R; calls 487, 490 and 499): the eave line worked from the walls' corners and an
//! overhang, and whether an eave stands at its walls' tops. Nothing is moved to make them meet: both figures are a person's.

use bevy_ecs::prelude::*;

use super::{walls::wall_faces, Tree, Wall, WallType};
use crate::carries::{self, Body};
use crate::check::{FIT_TOLERANCE_FT, MIN_FOOTPRINT_EDGE_FT};
use crate::components::*;
use crate::job::Job;
use crate::trim::{body, lies_over, path_number, walls_of, WallRec};
use crate::units::length_said;
use crate::value::Status;

type Side = (P2, P2);

/// How near a tape reads an eave against the walls' top, in feet: an eave within 1/4 in of it is not a question (call 499). The figure
/// is the call's; no survey in `record/research/` gives one.
const TAPE_FT: f64 = 0.25 / 12.0;

/// How the overhang an eave line was drawn with is written in its source, before the length and after it (`EaveLine::said`).
const OVERHANG_SAID: (&str, &str) = ("overhang ", " from ");

/// How far outside a wall's outside face this roof's eave may be and the wall go with it, in feet: 4 ft, or the overhang the roof
/// was drawn with where that is more (call 499). The one distance every reader of a roof and its walls goes by: trim's overhangs, the
/// gables, what is under an eave, what a wall carries, what goes with a wall that is moved, and what `check` calls out of reach.
pub fn eave_reach(roof: &Footprint) -> f64 {
    let drawn_with = roof.points.source.split("; ").filter_map(|said| {
        let (typed, _) = said.strip_prefix(OVERHANG_SAID.0)?.split_once(OVERHANG_SAID.1)?;
        crate::units::parse_length(typed).and_then(|(len, unit)| len.feet(unit)).ok()
    });
    drawn_with.fold(carries::ROOF_REACH_FT, f64::max)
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

/// A roof whose eave is not at the tops of the walls under it.
#[derive(Clone, Debug, PartialEq)]
pub struct EaveOff {
    pub roof: String,
    /// The walls it does not meet, in the job's order.
    pub walls: Vec<String>,
    /// As sure as the less sure of the eave's height and those walls' tops.
    pub status: Status,
    /// The eave's height, in feet above the job's zero, as a wall's top is.
    eave: f64,
    /// Each height those walls' tops are at, with the names of the walls at it.
    tops: Vec<(f64, Vec<String>)>,
    /// None of the walls under it meets it, and their tops are all at one height.
    all: bool,
}

impl EaveOff {
    /// "eave 1 ft 2 in above the walls' top". Where it meets some of its walls, or misses them by different heights, the walls are named.
    pub fn said(&self) -> String {
        let each = self.tops.iter().map(|(top, names)| {
            let by = format!("{} {}", length_said((self.eave - top).abs()), if self.eave > *top { "above" } else { "below" });
            if self.all { format!("{by} the walls' top") } else { format!("{by} the top of {}", names.join(", ")) }
        });
        format!("eave {}", each.collect::<Vec<_>>().join("; "))
    }

    /// The two figures it is worked from: "eave height 10 ft 2 in; walls' top 9 ft".
    pub fn drawn(&self) -> String {
        let tops = self.tops.iter().map(|(top, names)| if self.all { format!("walls' top {}", length_said(*top)) } else { format!("top of {} {}", names.join(", "), length_said(*top)) });
        std::iter::once(format!("eave height {}", length_said(self.eave))).chain(tops).collect::<Vec<_>>().join("; ")
    }
}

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

/// Every roof worked out from its outline whose eave is not at the tops of the walls under it. An eave whose height is not known, and
/// a wall that cannot be placed, are asked for where they stand and are not compared.
pub fn eaves_off(job: &mut Job) -> Vec<EaveOff> {
    let mut roofs: Vec<(String, Vec<P2>, Vec<bool>, f64, Status, f64)> = {
        let mut q = job.world.query::<(&Node, &Footprint)>();
        q.iter(&job.world)
            .filter_map(|(node, f)| {
                let eave = f.eave_height.feet()?;
                let sloped = f.edges.iter().map(|e| matches!(e.value, Some(Rise::Pitch(_)))).collect();
                Some((node.path.clone(), f.points_ft()?, sloped, eave, f.eave_height.status, eave_reach(f)))
            })
            .collect()
    };
    if roofs.is_empty() {
        return Vec::new();
    }
    roofs.sort_by_key(|r| path_number(&r.0));
    let tree = Tree::of(&mut job.world);
    let coming_down: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(&Node, &Work)>();
        q.iter(&job.world).filter(|(_, w)| w.status.value == Some(WorkStatus::Demolish)).map(|(n, _)| n.path.clone()).collect()
    };
    let mut walls = walls_of(&mut job.world, &tree).0;
    walls.retain(|w| !coming_down.contains(&w.path) && w.height.is_ok());
    let bodies: Vec<Body> = walls.iter().map(body).collect();
    let mut out = Vec::new();
    for (roof, ring, sloped, eave, sure, reach) in &roofs {
        let (eave, sure, reach) = (*eave, *sure, *reach);
        // Walls taller than this eave with a higher roof over them carry that one, and this roof runs up to them (call 499).
        let over = |w: &WallRec, ring: &[P2]| {
            let mid = along(w.line[0], less(w.line[1], w.line[0]), 0.5);
            crate::vif::inside(ring, mid) || crate::geom::point_to_outline(mid, ring) <= w.thick + FIT_TOLERANCE_FT
        };
        let up_to: Vec<&WallRec> = walls.iter().filter(|w| w.top > eave + TAPE_FT && roofs.iter().any(|o| o.0 != *roof && o.3 > eave + TAPE_FT && over(w, &o.1))).collect();
        let mut under: Vec<&WallRec> = Vec::new();
        for i in (0..ring.len()).filter(|&i| sloped.get(i) == Some(&true)) {
            for w in under_eave(&walls, &bodies, [ring[i], ring[(i + 1) % ring.len()]], ring, reach, &up_to) {
                if !under.iter().any(|u| u.path == w.path) {
                    under.push(w);
                }
            }
        }
        under.sort_by_key(|w| path_number(&w.path));
        let missed: Vec<&WallRec> = under.iter().copied().filter(|w| (eave - w.top).abs() > TAPE_FT + 1.0e-9).collect();
        if missed.is_empty() {
            continue;
        }
        let mut tops: Vec<(f64, Vec<String>)> = Vec::new();
        for w in &missed {
            match tops.iter_mut().find(|t| (t.0 - w.top).abs() <= FIT_TOLERANCE_FT) {
                Some(t) => t.1.push(tree.called(&w.path)),
                None => tops.push((w.top, vec![tree.called(&w.path)])),
            }
        }
        out.push(EaveOff {
            roof: roof.clone(),
            all: missed.len() == under.len() && tops.len() == 1,
            walls: missed.iter().map(|w| w.path.clone()).collect(),
            status: missed.iter().map(|w| w.height_status).fold(sure, Status::max),
            eave,
            tops,
        });
    }
    out
}
