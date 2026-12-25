//! A run across a floor's joists, and a thing in a door's way (call 462 part E).
//!
//! Ours. BIMCraft tests no solid against another (`clash.rs`, its head) and lays out no
//! joists (`members.rs`, its head). Both of these are places the solids do not say: a floor
//! is one solid in the clash test and its joists are what is priced on it; a door is a hole
//! in its wall, and what stands in front of it is in nothing.
//!
//! **Joists.** A floor whose lines name its joists ("Floor joists, 2x10 at 16 in") has them
//! where the count and the drawing have them (`frames::floor_joists`), hung from the top of
//! the floor as they are drawn. A run whose centre line crosses one, at a height the joist is
//! at, goes through it. The way they run not said, the short way is taken, Assumed, as the
//! count takes it, and so is what is found. A floor with no joists priced is as it was.
//!
//! What is said of the hole is the residential code's rule for sawn joists (IRC R502.8.1, as
//! the International Code Council gives it: iccsafe.org/building-safety-journal/bsj-technical/
//! codenotes-cutting-drilling-and-notching): a hole no wider than a third of the joist's depth
//! and no nearer than 2 in to its top or bottom; a notch no deeper than a sixth of the depth.
//! Where along the span it falls, and how near one hole is to the next, are not looked at.
//!
//! **A door's way** is its opening and as far out from each face of its wall as the door is
//! wide, from its sill to its head: either side, because the job holds no hand (call 118).

use std::collections::BTreeMap;

use super::frames::FloorJoists;
use super::members::MEMBER_THICKNESS_FT;
use super::{Placement, Shape, P2, P3};
use crate::check::FIT_TOLERANCE_FT;
use crate::components::Kind;
use crate::units;

/// How near to a joist's top or bottom the code lets a hole come: 2 in.
const HOLE_EDGE_FT: f64 = 2.0 / 12.0;
/// A run within a degree of the joists' own way runs along them.
const ALONG_SINE: f64 = 0.0175;
/// Two crossings nearer than this are one (two pieces of a joist cut there, or of a run).
const ONE_PLACE_FT: f64 = 0.5 / 12.0;

/// How a hole or a notch stands to the code's limits for a sawn joist, mildest first.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum Bored {
    Within,
    /// Nearer than 2 in to the joist's top or bottom.
    NearEdge,
    /// Wider than a third of the joist's depth.
    TooBig,
    /// Out of the joist's top or bottom: a notch, so deep in feet.
    Notch(f64),
}

/// The joists a run goes through.
#[derive(Clone, Debug, PartialEq)]
pub struct Joists {
    /// Where the run crosses each, in feet, in order along the run: one hole each.
    pub at: Vec<P3>,
    /// How deep a joist is, in feet: the priced line's own lumber.
    pub depth: f64,
    /// The worst of the holes.
    pub bored: Bored,
}

impl Joists {
    pub fn count(&self) -> usize {
        self.at.len()
    }
    /// The middle one of the joists crossed.
    pub fn middle(&self) -> Option<P3> {
        self.at.get(self.at.len().saturating_sub(1) / 2).copied()
    }
    /// The joists of another piece of the same run, taken in: a joist both pieces meet at one place is one hole.
    pub(super) fn take_in(&mut self, other: &Joists) {
        for p in &other.at {
            if !self.at.iter().any(|q| one_place(*p, *q)) {
                self.at.push(*p);
            }
        }
        if other.bored > self.bored {
            self.bored = other.bored;
        }
    }
    /// "across 15 joists, a hole in each, 12 in by 8 in; over the code's limit, 3 1/16 in in a 9 1/4 in joist": `size` is the run's.
    pub fn said(&self, size: &str) -> String {
        let n = self.count();
        let cut = if matches!(self.bored, Bored::Notch(_)) { "notch" } else { "hole" };
        let across = if n == 1 { format!("across 1 joist, a {cut} in it") } else { format!("across {n} joists, a {cut} in each") };
        let size = if size.is_empty() { String::new() } else { format!(", {size}") };
        // A limit is said to the sixteenth under it, never over.
        let limit = |part: f64| units::across_said((self.depth / part * 192.0 + 1.0e-6).floor() / 192.0);
        let joist = units::across_said(self.depth);
        let rule = match self.bored {
            Bored::Within => format!("within the code's limit, {} in a {joist} joist", limit(3.0)),
            Bored::NearEdge => "under 2 in from the joist's edge, and the code wants 2 in".to_string(),
            Bored::TooBig => format!("over the code's limit, {} in a {joist} joist", limit(3.0)),
            Bored::Notch(deep) => format!("{} deep, and the code allows {} in a {joist} joist", units::inches_said(deep), limit(6.0)),
        };
        format!("{across}{size}; {rule}")
    }
}

fn one_place(p: P3, q: P3) -> bool {
    (p[0] - q[0]).hypot(p[1] - q[1]) <= ONE_PLACE_FT
}

/// What a run meets of a floor's joists: those it goes through, and, for one laid along them,
/// how far to the side it has to go to clear a joist it lies on, in feet.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Met {
    pub(super) across: Option<Joists>,
    pub(super) on_a_joist: Option<f64>,
}

pub(super) fn joists_met(run: &Shape, floor_top: f64, laid: &FloorJoists) -> Met {
    let Shape::Run { a, b, round, rect } = run else { return Met::default() };
    let Some((wide, deep)) = round.map(|d| (d, d)).or(*rect) else { return Met::default() };
    let d = [b[0] - a[0], b[1] - a[1]];
    let long = d[0].hypot(d[1]);
    if long <= FIT_TOLERANCE_FT {
        return Met::default();
    }
    let u = [d[0] / long, d[1] / long];
    let (joist_low, joist_high) = (floor_top - laid.depth, floor_top);
    let half = MEMBER_THICKNESS_FT / 2.0;
    let mut crossed: Vec<(f64, P3)> = Vec::new();
    let mut bored = Bored::Within;
    let mut on_a_joist: Option<f64> = None;
    for [p, q] in &laid.members {
        let e = [q[0] - p[0], q[1] - p[1]];
        let joist_long = e[0].hypot(e[1]);
        if joist_long <= 1.0e-9 {
            continue;
        }
        let v = [e[0] / joist_long, e[1] / joist_long];
        let sine = u[0] * v[1] - u[1] * v[0];
        let from = [p[0] - a[0], p[1] - a[1]];
        let height = |t: f64| a[2] + (b[2] - a[2]) * (t / long).clamp(0.0, 1.0);
        let in_height = |z: f64| (z + deep / 2.0).min(joist_high) - (z - deep / 2.0).max(joist_low) > FIT_TOLERANCE_FT;
        if sine.abs() < ALONG_SINE {
            // Along it: side by side for some of its length, and the two in one place.
            let ends = [from[0] * u[0] + from[1] * u[1], (q[0] - a[0]) * u[0] + (q[1] - a[1]) * u[1]];
            let (lo, hi) = (ends[0].min(ends[1]).max(0.0), ends[0].max(ends[1]).min(long));
            let off = ((from[0] * u[1] - from[1] * u[0]).abs() - half - wide / 2.0).min(0.0).abs();
            if hi - lo > FIT_TOLERANCE_FT && off > FIT_TOLERANCE_FT && in_height(height((lo + hi) / 2.0)) {
                on_a_joist = Some(on_a_joist.map_or(off, |was| was.max(off)));
            }
            continue;
        }
        // How far along the run it meets the joist's middle, and how far along the joist.
        let t = (from[0] * v[1] - from[1] * v[0]) / sine;
        let s = (from[0] * u[1] - from[1] * u[0]) / sine;
        let reach = half / sine.abs();
        if t + reach <= FIT_TOLERANCE_FT || t - reach >= long - FIT_TOLERANCE_FT || s < -1.0e-6 || s > joist_long + 1.0e-6 {
            continue;
        }
        let z = height(t);
        if !in_height(z) {
            continue;
        }
        let at = [a[0] + u[0] * t, a[1] + u[1] * t, z];
        if crossed.iter().any(|(_, was)| one_place(*was, at)) {
            continue;
        }
        crossed.push((t, at));
        let (over, under) = (joist_high - (z + deep / 2.0), (z - deep / 2.0) - joist_low);
        // To a sixteenth of an inch: a hole that comes to 2 in is 2 in.
        const NEAR: f64 = 1.0 / 192.0;
        let this = if over.min(under) < -FIT_TOLERANCE_FT {
            Bored::Notch((z + deep / 2.0).min(joist_high) - (z - deep / 2.0).max(joist_low))
        } else if wide.max(deep) > laid.depth / 3.0 + 1.0e-6 {
            Bored::TooBig
        } else if over.min(under) < HOLE_EDGE_FT - NEAR {
            Bored::NearEdge
        } else {
            Bored::Within
        };
        if this > bored {
            bored = this;
        }
    }
    crossed.sort_by(|x, y| x.0.total_cmp(&y.0));
    let across = (!crossed.is_empty()).then(|| Joists { at: crossed.into_iter().map(|c| c.1).collect(), depth: laid.depth, bored });
    Met { across, on_a_joist }
}

/// How a thing is in a door's way.
#[derive(Clone, Debug, PartialEq)]
pub struct DoorWay {
    /// How far off the wall's face the thing begins, in feet; none where it stands in the opening itself.
    pub off: Option<f64>,
    /// How much of the door's width it is across, and that width, in feet.
    pub across: f64,
    pub width: f64,
}

impl DoorWay {
    /// "in front of it, 0.9 in off the wall, across 3 ft of its 3 ft width".
    pub fn said(&self) -> String {
        let stands = match self.off {
            None => "in its opening".to_string(),
            Some(off) if off <= FIT_TOLERANCE_FT => "in front of it, against the wall".to_string(),
            Some(off) => format!("in front of it, {} off the wall", units::length_said(off)),
        };
        format!("{stands}, across {} of its {} width", units::length_said(self.across), units::length_said(self.width))
    }
}

/// One thing in one door's way.
pub(super) struct InDoorWay {
    /// Which of the drawn things it is, and which the door's wall is.
    pub(super) thing: usize,
    pub(super) wall: usize,
    pub(super) door: String,
    pub(super) way: DoorWay,
    pub(super) at: P3,
}

/// Every thing set in place that is in a door's way, among those `counts` says are tested.
pub(super) fn in_door_ways(drawn: &[Placement], counts: impl Fn(usize, &str) -> bool) -> Vec<InDoorWay> {
    let mut out = Vec::new();
    for (w, wall) in drawn.iter().enumerate() {
        let Shape::Wall { a, b, base, thickness, holes, .. } = &wall.shape else { continue };
        let long = (b[0] - a[0]).hypot(b[1] - a[1]);
        if long <= 1.0e-9 || !counts(w, &wall.path) {
            continue;
        }
        let u = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        for (door, _, [from, to, sill, head]) in holes.iter().filter(|h| h.1 == Kind::Door) {
            if !counts(w, door) {
                continue;
            }
            let (width, face) = (to - from, thickness / 2.0);
            for (i, thing) in drawn.iter().enumerate() {
                let Shape::Box { at, size, angle } = &thing.shape else { continue };
                if !matches!(thing.kind, Kind::Furnishing | Kind::Equipment | Kind::Fixture) || !counts(i, &thing.path) {
                    continue;
                }
                let (low, high) = (at[2].max(base + sill), (at[2] + size[2]).min(base + head));
                if high - low <= FIT_TOLERANCE_FT {
                    continue;
                }
                // The thing's outline along the wall and out from its middle, cut to the door's way.
                let (sin, cos) = angle.to_radians().sin_cos();
                let corner = |x: f64, y: f64| -> P2 {
                    let p = [at[0] + x * cos - y * sin - a[0], at[1] + x * sin + y * cos - a[1]];
                    [p[0] * u[0] + p[1] * u[1], p[1] * u[0] - p[0] * u[1]]
                };
                let (x, y) = (size[0] / 2.0, size[1] / 2.0);
                let mut cut = vec![corner(-x, -y), corner(x, -y), corner(x, y), corner(-x, y)];
                for (axis, limit, below) in [(0, *from, false), (0, *to, true), (1, -face - width, false), (1, face + width, true)] {
                    cut = clip(&cut, axis, limit, below);
                }
                let span = |axis: usize| cut.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[axis]), hi.max(p[axis])));
                let ((u0, u1), (v0, v1)) = (span(0), span(1));
                if cut.len() < 3 || u1 - u0 <= FIT_TOLERANCE_FT || v1 - v0 <= FIT_TOLERANCE_FT {
                    continue;
                }
                let nearest = if v0 > 0.0 { v0 } else if v1 < 0.0 { -v1 } else { 0.0 };
                let off = (nearest >= face - FIT_TOLERANCE_FT).then(|| (nearest - face).max(0.0));
                let (mu, mv) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
                out.push(InDoorWay {
                    thing: i,
                    wall: w,
                    door: door.clone(),
                    way: DoorWay { off, across: u1 - u0, width },
                    at: [a[0] + u[0] * mu - u[1] * mv, a[1] + u[1] * mu + u[0] * mv, (low + high) / 2.0],
                });
            }
        }
    }
    out
}

/// A convex outline cut to one side of a line square to an axis.
fn clip(ring: &[P2], axis: usize, limit: f64, below: bool) -> Vec<P2> {
    let inside = |p: &P2| if below { p[axis] <= limit } else { p[axis] >= limit };
    let mut out = Vec::new();
    for (i, p) in ring.iter().enumerate() {
        let q = &ring[(i + 1) % ring.len()];
        if inside(p) {
            out.push(*p);
        }
        if inside(p) != inside(q) {
            let t = (limit - p[axis]) / (q[axis] - p[axis]);
            out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
    out
}

/// The joists of each floor, by its path.
pub(super) type JoistsOf = BTreeMap<String, FloorJoists>;
