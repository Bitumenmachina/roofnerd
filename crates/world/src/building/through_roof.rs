//! A run that goes up through the roof (contract 490D): where it comes out, and what closes the roof round it, a boot on a pipe
//! and a hood on a duct. A drawing and nothing else: no size, quantity, price or clash rests on any of it, and the roof's area
//! and the run's length are what they were.

use super::{Placement, Shape, P3};
use crate::roof::SolidPlane;
use crate::Kind;

const INCH: f64 = 1.0 / 12.0;
/// The most a run may lean from plumb and still be one that goes up through a roof: a duct laid flat that meets a roof's
/// slope is not a vent.
const PLUMB: f64 = 0.94;

/// Where a run comes out of the roof.
#[derive(Clone, Debug, PartialEq)]
pub struct ThroughRoof {
    /// The plane it comes out of, by path.
    pub plane: String,
    /// The place of its center line on the plane's surface.
    pub at: P3,
    /// Its open end, over the roof.
    pub end: P3,
    /// Up the slope on the plan, a unit vector.
    pub uphill: [f64; 2],
    /// The rise over the run: 8:12 is 0.667.
    pub slope: f64,
}

/// What closes the roof round a run, or ends it over the roof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closes {
    /// The flashing's flange, lying on the slope.
    Flange,
    /// The collar round a pipe.
    Collar,
    /// The run itself over the roof, as it is seen from outside.
    Stub,
    /// The hood over a duct's end.
    Hood,
}

/// One piece of it: its middle, its size (across the slope, up the slope, thick; a round's is its diameter twice and its height)
/// and whether it lies on the slope or stands plumb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoofPiece {
    pub what: Closes,
    pub at: P3,
    pub size: P3,
    pub round: bool,
    pub on_slope: bool,
}

/// Where a run comes out of a roof: it stands close to plumb, starts under a plane and ends over it. None for any other.
pub fn through_roof(planes: &[SolidPlane], shape: &Shape) -> Option<ThroughRoof> {
    let Shape::Run { a, b, .. } = shape else { return None };
    let (low, high) = if a[2] <= b[2] { (a, b) } else { (b, a) };
    let run: P3 = [high[0] - low[0], high[1] - low[1], high[2] - low[2]];
    let long = run.iter().map(|v| v * v).sum::<f64>().sqrt();
    if long < 1e-6 || run[2] / long < PLUMB {
        return None;
    }
    planes.iter().find_map(|plane| {
        let over = |p: &P3| p[2] - plane.height_at([p[0], p[1]]);
        let (under, out) = (over(low), over(high));
        if under >= 0.0 || out <= 0.5 * INCH {
            return None;
        }
        // The height of a plane is straight along a line, so the place it is met is by proportion.
        let t = under / (under - out);
        let at = [low[0] + t * run[0], low[1] + t * run[1], low[2] + t * run[2]];
        if !crate::vif::inside(&plane.points, [at[0], at[1]]) {
            return None;
        }
        Some(ThroughRoof { plane: plane.path.clone(), at, end: *high, uphill: plane.uphill(), slope: plane.pitch / 12.0 })
    })
}

/// The pieces a run is drawn with where it comes out of the roof: a pipe's flange, collar and stub; a duct's flange, stub and hood.
pub fn closed_round(kind: Kind, shape: &Shape, out: &ThroughRoof) -> Vec<RoofPiece> {
    let Shape::Run { round, rect, .. } = shape else { return Vec::new() };
    let Some((wide, deep)) = round.map(|d| (d, d)).or(*rect) else { return Vec::new() };
    let is_round = round.is_some();
    let duct = kind == Kind::Duct;
    let ThroughRoof { at, end, slope, .. } = out;
    let mut pieces = Vec::new();
    // The flange laps 4 in past the pipe each side, and 6 in up the slope and down it.
    let along = (1.0 + slope * slope).sqrt();
    pieces.push(RoofPiece { what: Closes::Flange, at: *at, size: [wide + 8.0 * INCH, deep * along + 12.0 * INCH, 0.75 * INCH], round: false, on_slope: true });
    let upright = |what, from: f64, to: f64, more: f64| {
        let size = [wide + more, deep + more, to - from];
        RoofPiece { what, at: [at[0], at[1], (from + to) / 2.0], size, round: is_round, on_slope: false }
    };
    let stub_top = end[2];
    // From the surface at its low side, so that nothing of the run's own color is seen under it.
    pieces.push(upright(Closes::Stub, at[2] - (deep / 2.0 + 0.125 * INCH) * slope, stub_top, 0.25 * INCH));
    let height = stub_top - at[2];
    if duct {
        let hood = (4.0 * INCH).min(0.5 * height);
        pieces.push(upright(Closes::Hood, stub_top - hood, stub_top + 0.5 * INCH, 5.0 * INCH));
    } else {
        // From under the surface at the collar's low side to 3 in over the surface at its high side.
        let half = (deep / 2.0 + INCH) * slope;
        let top = (at[2] + half + 3.0 * INCH).min(at[2] + 0.8 * height);
        pieces.push(upright(Closes::Collar, at[2] - half, top, 2.0 * INCH));
    }
    pieces
}

/// Whether a box comes up through a roof: its middle's foot is under a plane, and a corner of its top is over that plane.
fn box_through_roof(p: &Placement, planes: &[SolidPlane]) -> bool {
    let Shape::Box { at, size, angle } = &p.shape else { return false };
    let (sin, cos) = angle.to_radians().sin_cos();
    planes.iter().filter(|plane| crate::vif::inside(&plane.points, [at[0], at[1]]) && at[2] < plane.height_at([at[0], at[1]])).any(|plane| {
        [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].iter().any(|(u, v)| {
            let (x, y) = (u * size[0], v * size[1]);
            at[2] + size[2] - plane.height_at([at[0] + x * cos - y * sin, at[1] + x * sin + y * cos]) > 0.5 * INCH
        })
    })
}

/// The name a thing wears on the model while it is pointed at: a thing set down by its name, a run by its size and what it
/// carries, and "through roof" where it is seen coming out of one. None for a wall, a floor, a piece of the frame or a
/// fitting under the roof.
pub fn name_on_model(p: &Placement, planes: &[SolidPlane]) -> Option<String> {
    match p.kind {
        Kind::Equipment | Kind::Fixture | Kind::Furnishing => Some(p.name.clone()),
        k if k.is_segment() => {
            let said = p.tag.clone().unwrap_or_else(|| p.name.clone());
            Some(if through_roof(planes, &p.shape).is_some() { format!("{said} through roof") } else { said })
        }
        // A fitting is the run's it joins and says nothing, but for one that stands out of the roof: a duct's elbow there was a blue
        // block that nothing named (contract 500W, point 6).
        Kind::Fitting if box_through_roof(p, planes) => Some(format!("{} through roof", p.name)),
        _ => None,
    }
}
