//! The figures that price a house's outside trim (call 185): how far an eave or a rake overhangs the wall
//! under it, a wall's outside corners and the length of corner board they take, and the length of casing
//! round an opening. Fascia and soffit on an eave or a rake, corner boards on a wall, exterior casing on
//! a window or a door are priced by them.
//!
//! Ours. One arithmetic for each: it is worked here, from what is drawn, and the command line (`buildos
//! trim`) and a cost line's quantity both read it from here. Each rests on the positions it was worked from
//! and is only as sure as the worst of them; where it cannot be worked it is Unknown, with the reason.
//!
//! Given only where a line names it (as a wall's `net_length` is): a thing no line asks the figure of does not
//! carry it, so a job saved before opens and saves the same and nothing in it is reported stale. `figures`
//! works all of them out for a reader that asks (the `trim` verb), whether a line names them or not.
//!
//! The rules, each the call's:
//!
//! * **Overhang** is how far the roof's edge lies outside the outside face of the wall under it, on the plan:
//!   the edge's distance from the wall's line, less the distance from that line to the wall's face on the edge's
//!   side. The wall under an edge is found as a roof is found over a wall (call 180, A2: `carries::edge_on`, by the
//!   plan alone: along the edge within the wall's thickness, or outside its face by no more than the roof's reach, 4 ft or the
//!   overhang it was drawn with (`building::eave_reach`, call 499), with no other wall between). Where several walls lie under an edge the one it shares most length with is taken, and of equal ones
//!   the highest. An edge that lies inside the wall's outside face has no overhang and says so.
//! * **Outside corners.** A corner is where two walls of one level end at one point (within the half of their
//!   thicknesses added, and 0.05 ft). It is an outside corner when it points out of the ring of walls it is in:
//!   the ring is followed round from wall to wall, and a corner is outside where the ring turns the way it goes
//!   round (a left turn going counter-clockwise). A straight join (within 1 degree) is no corner; a wall's end
//!   on the middle of another (a tee) or on nothing is no corner. A ring that is not closed, or a point where
//!   three walls end, leaves its corners not worked, and said, only where the walls do not close round it with each
//!   wall parted where another ends on its side or crosses it (contract 542C): a wall run on past a corner, or a wing
//!   built against a side, closes the house as well as an end does. A ring lying wholly inside another ring (a closet)
//!   points out of that closet, not out of the house: it has none. A corner is counted on both its walls.
//! * **Casing.** A window's is its head, its two legs and the sill's apron: twice its width and its height. A
//!   door's is its head and its two legs: its width and twice its height.

use std::collections::{HashMap, HashSet};

pub mod lay;
pub use lay::{lay, pieces, Kind as PieceKind, Laid, Piece};

use bevy_ecs::prelude::*;

use crate::building::{self, plan_wall, wall_heights, Tree, Wall};
use crate::carries::{self, Body};
use crate::components::*;
use crate::job::Job;
use crate::value::{Derived, Status};

/// One figure of one thing.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub path: String,
    pub name: &'static str,
    pub figure: Derived,
}

/// The figure of an eave or a rake.
pub const OVERHANG: &str = "overhang";
/// The figures of a wall.
pub const OUTSIDE_CORNERS: &str = "outside_corners";
pub const CORNER_BOARD_LENGTH: &str = "corner_board_length";
/// The start of the corner boards' figure above a height a line enters (call 194).
pub const CORNER_BOARD_ABOVE: &str = crate::formula::ABOVE;
/// The figure of a window or a door.
pub const CASING_LENGTH: &str = "casing_length";

const TOL: f64 = crate::check::FIT_TOLERANCE_FT;
/// The sine of 1 degree: walls that join within it join straight.
const STRAIGHT: f64 = 0.017_452_406_437_283_512;

/// The figures given only where a line names them.
pub(crate) const GIVEN_WHERE_NAMED: [&str; 5] = [OVERHANG, OUTSIDE_CORNERS, CORNER_BOARD_LENGTH, CASING_LENGTH, crate::gable::GABLE_AREA];

/// The paths of the things of these kinds that have a line naming one of these figures.
pub(crate) fn naming(world: &mut World, kinds: &[Kind], figures: &[&str]) -> HashSet<String> {
    let mut q = world.query::<(&Node, &Kind, &Cost)>();
    q.iter(world).filter(|(_, k, c)| kinds.contains(k) && figures.iter().any(|f| names(Some(c), f))).map(|(n, _, _)| n.path.clone()).collect()
}

/// Does a line of this thing name the figure?
pub(crate) fn names(cost: Option<&Cost>, figure: &str) -> bool {
    cost.is_some_and(|c| c.lines.iter().any(|l| !l.off && crate::formula::parse(&l.quantity).is_ok_and(|e| names_figure(&crate::formula::names(&e), figure))))
}

/// Do these names (a formula's) name the figure? A line priced by the corner boards above a height the line enters
/// (`corner_board_length_above_wainscot`, call 194) names the corner boards' figure too: it is a corner-board line to
/// everything that asks.
pub(crate) fn names_figure(used: &[String], figure: &str) -> bool {
    used.iter().any(|n| n == figure || (figure == CORNER_BOARD_LENGTH && n.starts_with(crate::formula::ABOVE) && n.len() > crate::formula::ABOVE.len()))
}

pub(crate) fn path_number(path: &str) -> u64 {
    path.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(u64::MAX)
}

// ------------------------------------------------------------------------------------------ walls as drawn

pub(crate) struct WallRec {
    pub(crate) path: String,
    pub(crate) storey: String,
    /// Its line, first end and second, in feet.
    pub(crate) line: [P2; 2],
    pub(crate) thick: f64,
    /// Its faces: how far to its left its left face is, and its right face (the same number, less the thickness).
    pub(crate) ext: f64,
    pub(crate) int: f64,
    pub(crate) top: f64,
    pub(crate) base: f64,
    /// As sure as its line and its section.
    pub(crate) status: Status,
    /// Its height, or why it has none; as sure as that.
    pub(crate) height: Result<f64, String>,
    pub(crate) height_status: Status,
}

/// Every wall that can be placed, and why each that cannot be is not.
pub(crate) fn walls_of(world: &mut World, tree: &Tree) -> (Vec<WallRec>, HashMap<String, String>) {
    let mut q = world.query::<(&Node, &Kind, &Wall)>();
    let mut all: Vec<(String, Wall)> = q.iter(world).filter(|(_, k, _)| **k == Kind::Wall).map(|(n, _, w)| (n.path.clone(), w.clone())).collect();
    all.sort_by_key(|(p, _)| path_number(p));
    let (mut out, mut not) = (Vec::new(), HashMap::new());
    for (path, w) in all {
        let Some(storey) = tree.storey_of(&path).map(str::to_string) else {
            not.insert(path, "it is under no level".to_string());
            continue;
        };
        let (placed, status, span, base_status) = match plan_wall(tree, &path, &w) {
            Ok(x) => x,
            Err(why) => {
                not.insert(path, why);
                continue;
            }
        };
        let heights = wall_heights(tree, &path, &w);
        out.push(WallRec {
            storey,
            line: [[placed.start.0, placed.start.1], [placed.end.0, placed.end.1]],
            thick: placed.ext - placed.int,
            ext: placed.ext,
            int: placed.int,
            top: placed.top,
            base: placed.base,
            status,
            height: heights.height.clone(),
            height_status: heights.status.max(span).max(base_status),
            path,
        });
    }
    (out, not)
}

pub(crate) fn body(w: &WallRec) -> Body {
    Body { path: w.path.clone(), storey: w.storey.clone(), line: w.line, thick: w.thick, ext: w.ext, base: w.base, top: w.top }
}

pub(crate) fn feet_said(x: f64) -> String {
    crate::view::figure_shown(x, 2)
}

// ------------------------------------------------------------------------------------------ overhang

/// Does this roof edge (of the roof whose footprint is `ring`) lie over this wall, by the plan alone (call 180, A2)? Along the edge
/// within the wall's thickness, or outside its face by no more than the roof's `reach` (`building::eave_reach`) with no other wall between. The one rule trim's overhangs and a
/// gable's wall (call 192) both find the wall under an edge by.
pub(crate) fn lies_over(w: &WallRec, bodies: &[Body], edge: [P2; 2], ring: &[P2], reach: f64) -> Option<carries::EdgeOn> {
    let b = body(w);
    let others: Vec<&Body> = bodies.iter().filter(|o| o.path != w.path).collect();
    let on = carries::edge_on(&b, edge, &others, ring)?;
    on.goes_with_eave(w.thick, reach).then_some(on)
}


/// The overhang of each eave and rake that has a figure asked (`wanted`: their paths; None for every one), by path.
pub(crate) fn overhangs(world: &mut World, wanted: Option<&HashSet<String>>) -> HashMap<String, Derived> {
    let mut edges: Vec<(String, Run)> = {
        let mut q = world.query::<(&Node, &Kind, &Run)>();
        q.iter(world).filter(|(n, k, _)| matches!(**k, Kind::Eave | Kind::Rake) && wanted.is_none_or(|w| w.contains(&n.path))).map(|(n, _, r)| (n.path.clone(), r.clone())).collect()
    };
    edges.sort_by_key(|(p, _)| path_number(p));
    if edges.is_empty() {
        return HashMap::new();
    }
    let tree = Tree::of(world);
    let (walls, _) = walls_of(world, &tree);
    let bodies: Vec<Body> = walls.iter().map(body).collect();
    let parents: HashMap<String, Option<String>> = {
        let mut q = world.query::<&Node>();
        q.iter(world).map(|n| (n.path.clone(), n.parent.clone())).collect()
    };
    let rings: HashMap<String, Option<(Vec<P2>, f64)>> = {
        let mut q = world.query::<(&Node, &Footprint)>();
        q.iter(world).map(|(n, f)| (n.path.clone(), f.points_ft().map(|ring| (ring, building::eave_reach(f))))).collect()
    };
    let formula = "how far the roof's edge lies outside the outside face of the wall under it, on the plan: its distance from the wall's line, less the distance from that line to the wall's face on its side";
    let mut out = HashMap::new();
    for (path, run) in edges {
        let mine = vec![format!("{path}#{K_RUN}")];
        let refused = |why: &str| Derived::refused("ft", formula, &mine, why);
        let Some(line) = run.ends_ft() else {
            out.insert(path.clone(), refused("its ends are not known"));
            continue;
        };
        let roof = run.planes.first().and_then(|p| parents.get(p)).cloned().flatten();
        let Some(Some((ring, reach))) = roof.as_ref().and_then(|r| rings.get(r)).cloned() else {
            out.insert(path.clone(), refused("its roof has no footprint on the plan to find the wall under it by"));
            continue;
        };
        // The walls under it: by the plan alone, with the length each shares with it.
        let mut under: Vec<(f64, &WallRec, f64)> = Vec::new();
        for w in &walls {
            let Some(on) = lies_over(w, &bodies, line, &ring, reach) else { continue };
            let (dx, dy) = (w.line[1][0] - w.line[0][0], w.line[1][1] - w.line[0][1]);
            let long = dx.hypot(dy);
            let s = |p: P2| ((p[0] - w.line[0][0]) * dx + (p[1] - w.line[0][1]) * dy) / long;
            let shared = (s(line[0]).max(s(line[1])).min(long) - s(line[0]).min(s(line[1])).max(0.0)).max(0.0);
            under.push((shared, w, on.across));
        }
        under.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.top.total_cmp(&a.1.top)).then(path_number(&a.1.path).cmp(&path_number(&b.1.path))));
        let Some((_, w, _)) = under.first() else {
            out.insert(path.clone(), refused(&format!("no wall is found under this edge: none lies along it within {} with no other wall between", building::ft_in_said(reach))));
            continue;
        };
        let (dx, dy) = (w.line[1][0] - w.line[0][0], w.line[1][1] - w.line[0][1]);
        let long = dx.hypot(dy);
        let lateral = |p: P2| (dx * (p[1] - w.line[0][1]) - dy * (p[0] - w.line[0][0])) / long;
        let across = (lateral(line[0]) + lateral(line[1])) / 2.0;
        // The wall's face on the edge's side of its line.
        let face = if across >= 0.0 { w.ext } else { -w.int };
        let over = across.abs() - face;
        let inputs = vec![format!("{path}#{K_RUN}"), format!("{}#{}", w.path, building::K_WALL)];
        out.insert(
            path.clone(),
            if over < -TOL {
                let mut d = Derived::refused("ft", formula, &inputs, &format!("this edge lies {} ft inside the wall's outside face ({}): a roof edge is outside the wall it sits over", feet_said(-over), w.path));
                d.status = Status::Unknown;
                d
            } else {
                Derived::new(Some(over.max(0.0)), "ft", &[run.ends.status, w.status], formula, &inputs)
            },
        );
    }
    out
}

// ------------------------------------------------------------------------------------------ soffit at a corner

/// A corner where two roof edges (eaves or rakes) of one roof meet and their soffits overlap (call 191 item 12): the soffit taken off as
/// the total length of the edges times the overhang counts the square at the corner in both runs. That is how soffit is taken off
/// (BYU-Idaho's construction estimating text, books.byui.edu/construction_estimat/exterior_finishes_es; Angi's and Hunker's soffit
/// guides), with waste added on top: the formula stays, and the figure says how much of it is corner counted twice.
#[derive(Clone, Debug, PartialEq)]
pub struct Corner {
    pub a: String,
    pub b: String,
    /// Where the two edges meet, in feet.
    pub at: P2,
    /// The area both runs count, in SF; at an inside corner, the area neither counts.
    pub area: f64,
    /// An inside corner (the roof's edge turns in): the two runs leave the square at it uncovered, and count it in neither.
    pub inside: bool,
}

/// The intersection of two convex polygons (Sutherland-Hodgman), as a polygon.
fn clip(subject: Vec<P2>, clipper: &[P2]) -> Vec<P2> {
    let mut out = subject;
    for k in 0..clipper.len() {
        let (a, b) = (clipper[k], clipper[(k + 1) % clipper.len()]);
        let side = |p: P2| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
        let input = std::mem::take(&mut out);
        for i in 0..input.len() {
            let (p, q) = (input[i], input[(i + 1) % input.len()]);
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp >= 0.0) != (sq >= 0.0) {
                let t = sp / (sp - sq);
                out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
            }
        }
        if out.is_empty() {
            break;
        }
    }
    out
}

fn area_of(poly: &[P2]) -> f64 {
    (0..poly.len()).map(|k| poly[k][0] * poly[(k + 1) % poly.len()][1] - poly[(k + 1) % poly.len()][0] * poly[k][1]).sum::<f64>().abs() / 2.0
}

/// Every corner where the soffits of two edges of one roof lie over one another, worked from the overhangs and the plan alone.
pub fn soffit_corners(world: &mut World) -> Vec<Corner> {
    let overhang = overhangs(world, None);
    let mut edges: Vec<(String, [P2; 2], Option<String>, f64)> = Vec::new();
    {
        let parents: HashMap<String, Option<String>> = {
            let mut q = world.query::<&Node>();
            q.iter(world).map(|n| (n.path.clone(), n.parent.clone())).collect()
        };
        let rings: HashMap<String, Option<Vec<P2>>> = {
            let mut q = world.query::<(&Node, &Footprint)>();
            q.iter(world).map(|(n, f)| (n.path.clone(), f.points_ft())).collect()
        };
        let mut q = world.query::<(&Node, &Kind, &Run)>();
        let mut all: Vec<(String, Run)> = q.iter(world).filter(|(_, k, _)| matches!(**k, Kind::Eave | Kind::Rake)).map(|(n, _, r)| (n.path.clone(), r.clone())).collect();
        all.sort_by_key(|(p, _)| path_number(p));
        for (path, run) in all {
            let (Some(line), Some(d)) = (run.ends_ft(), overhang.get(&path).and_then(|o| o.worked())) else { continue };
            if d <= TOL {
                continue;
            }
            let roof = run.planes.first().and_then(|p| parents.get(p)).cloned().flatten();
            let ring = roof.as_ref().and_then(|r| rings.get(r)).cloned().flatten();
            // Which side of the edge is the roof: the side a short step in from its middle lies inside the footprint.
            let Some(ring) = ring else { continue };
            let (dx, dy) = (line[1][0] - line[0][0], line[1][1] - line[0][1]);
            let long = dx.hypot(dy);
            if long < TOL {
                continue;
            }
            let n = [-dy / long, dx / long];
            let mid = [(line[0][0] + line[1][0]) / 2.0, (line[0][1] + line[1][1]) / 2.0];
            let step = 0.02_f64.min(long / 4.0);
            let inward = if crate::vif::inside(&ring, [mid[0] + n[0] * step, mid[1] + n[1] * step]) { n } else { [-n[0], -n[1]] };
            edges.push((path, line, roof, d));
            let last = edges.len() - 1;
            // Keep the inward side with the edge by turning the line's ends so that (end 1 - end 0) rotated left is inward.
            if inward != n {
                edges[last].1 = [line[1], line[0]];
            }
        }
    }
    let mut out = Vec::new();
    for i in 0..edges.len() {
        for j in (i + 1)..edges.len() {
            if edges[i].2 != edges[j].2 || edges[i].2.is_none() {
                continue;
            }
            for ea in 0..2 {
                for eb in 0..2 {
                    let (p, q) = (edges[i].1[ea], edges[j].1[eb]);
                    if (p[0] - q[0]).hypot(p[1] - q[1]) > 0.05 {
                        continue;
                    }
                    // The soffit of an edge from the corner: along it to its far end, and in from it by its overhang.
                    let rect = |k: usize, e: usize| -> Vec<P2> {
                        let (line, d) = (edges[k].1, edges[k].3);
                        let (near, far) = (line[e], line[1 - e]);
                        let (dx, dy) = (far[0] - near[0], far[1] - near[1]);
                        let long = dx.hypot(dy);
                        // Left of the edge's own direction (end 0 to end 1) is in; going from end 1, in is to the right.
                        let left = [-dy / long, dx / long];
                        let n = if e == 0 { left } else { [-left[0], -left[1]] };
                        vec![near, far, [far[0] + n[0] * d, far[1] + n[1] * d], [near[0] + n[0] * d, near[1] + n[1] * d]]
                    };
                    let (ra, rb) = (rect(i, ea), rect(j, eb));
                    // Both rectangles are wound the same way for the clip: make each counter-clockwise.
                    let ccw = |mut r: Vec<P2>| {
                        let signed: f64 = (0..4).map(|k| r[k][0] * r[(k + 1) % 4][1] - r[(k + 1) % 4][0] * r[k][1]).sum();
                        if signed < 0.0 {
                            r.reverse();
                        }
                        r
                    };
                    let (ra, rb) = (ccw(ra), ccw(rb));
                    let both = clip(ra, &rb);
                    let area = if both.len() >= 3 { area_of(&both) } else { 0.0 };
                    if area > 1e-6 {
                        out.push(Corner { a: edges[i].0.clone(), b: edges[j].0.clone(), at: p, area, inside: false });
                    } else {
                        // Edge `j` leaving the corner on the outer side of edge `i`'s soffit: the roof turns in, and the strips each side
                        // of the two edges leave the parallelogram between them (d x d at a right angle) in neither (call 191 item 17).
                        let unit = |k: usize, e: usize| {
                            let (near, far) = (edges[k].1[e], edges[k].1[1 - e]);
                            let (dx, dy) = (far[0] - near[0], far[1] - near[1]);
                            let long = dx.hypot(dy);
                            [dx / long, dy / long]
                        };
                        let (ui, uj) = (unit(i, ea), unit(j, eb));
                        let left = [-ui[1], ui[0]];
                        let inward = if ea == 0 { left } else { [-left[0], -left[1]] };
                        let sin = (ui[0] * uj[1] - ui[1] * uj[0]).abs();
                        if sin > 1e-3 && uj[0] * inward[0] + uj[1] * inward[1] < -1e-3 {
                            out.push(Corner { a: edges[i].0.clone(), b: edges[j].0.clone(), at: p, area: edges[i].3 * edges[j].3 / sin, inside: true });
                        }
                    }
                }
            }
        }
    }
    out
}

// ------------------------------------------------------------------------------------------ corners

/// How every reason begins that is a ring of walls with a gap in it.
const NOT_CLOSED: &str = "its ring of walls is not closed: ";

/// A length of a wall between two points where walls meet: the whole of it, or a part (542C).
struct Part {
    wall: usize,
    line: [P2; 2],
}

/// A wall's two ends, and the walls that end near each.
struct Ends {
    /// Whether the walls are parted where another ends on their side or crosses them.
    parted: bool,
    /// Every wall in order, each whole or in its parts from its first end.
    parts: Vec<Part>,
    /// For each part and each end: the (part, end) pairs that end at the same point.
    meets: Vec<[Vec<(usize, usize)>; 2]>,
    /// The outline of each group of walls joined at their ends, from out of doors: the walls in it and its points.
    outlines: Vec<(HashSet<usize>, Vec<P2>)>,
}

/// Where two walls cross between the ends of both: how far along each line, from its first end.
fn crossing(a: &WallRec, b: &WallRec) -> Option<(f64, f64)> {
    let (u, v) = (way(a.line[0], a.line[1]), way(b.line[0], b.line[1]));
    let lean = u[0] * v[1] - u[1] * v[0];
    if lean.abs() <= STRAIGHT || a.top.min(b.top) - a.base.max(b.base) <= TOL {
        return None;
    }
    let d = [b.line[0][0] - a.line[0][0], b.line[0][1] - a.line[0][1]];
    let (on_a, on_b) = ((d[0] * v[1] - d[1] * v[0]) / lean, (d[0] * u[1] - d[1] * u[0]) / lean);
    let between = |at: f64, w: &WallRec| at > TOL && at < length(w) - TOL;
    (between(on_a, a) && between(on_b, b)).then_some((on_a, on_b))
}

/// One wall ending on the side of another, between its ends: the other wall, and how far along that wall's line from its first end.
fn stands_on(walls: &[&WallRec], ends: &Ends, b: usize, end: usize) -> Vec<(usize, f64)> {
    let p = walls[b].line[end];
    let mut out = Vec::new();
    for (a, w) in walls.iter().enumerate() {
        if a == b || ends.meets[b][end].iter().any(|m| m.0 == a) || w.top.min(walls[b].top) - w.base.max(walls[b].base) <= TOL {
            continue;
        }
        let ((s, across), long) = (along(w, p), length(w));
        if s > TOL && s < long - TOL && (w.int - TOL..=w.ext + TOL).contains(&across) {
            out.push((a, s));
        }
    }
    out
}

fn length(w: &WallRec) -> f64 {
    (w.line[1][0] - w.line[0][0]).hypot(w.line[1][1] - w.line[0][1])
}

/// Where a point is by a wall's line: how far along it from its first end, and how far to its left.
fn along(w: &WallRec, p: P2) -> (f64, f64) {
    let u = way(w.line[0], w.line[1]);
    let d = [p[0] - w.line[0][0], p[1] - w.line[0][1]];
    (d[0] * u[0] + d[1] * u[1], u[0] * d[1] - u[1] * d[0])
}

fn way(a: P2, b: P2) -> P2 {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
    [(b[0] - a[0]) / len, (b[1] - a[1]) / len]
}

fn direction_out(line: &[P2; 2], end: usize) -> P2 {
    // Unit vector along the wall pointing away from `end`.
    way(line[end], line[1 - end])
}

/// A place along a wall where it is parted: the ends of other walls that stand there, and the crossings that are there.
struct Cut {
    at: f64,
    ends: Vec<(usize, usize)>,
    crossings: Vec<usize>,
}

impl Ends {
    /// Every wall whole, met only at its ends.
    fn of(walls: &[&WallRec]) -> Ends {
        let mut meets = vec![[Vec::new(), Vec::new()]; walls.len()];
        for (i, a) in walls.iter().enumerate() {
            for (j, b) in walls.iter().enumerate() {
                if i == j {
                    continue;
                }
                let near = (a.thick + b.thick) / 2.0 + 0.05;
                for ea in 0..2 {
                    for eb in 0..2 {
                        let (p, q) = (a.line[ea], b.line[eb]);
                        if (p[0] - q[0]).hypot(p[1] - q[1]) <= near {
                            meets[i][ea].push((j, eb));
                        }
                    }
                }
            }
        }
        let parts = walls.iter().enumerate().map(|(wall, w)| Part { wall, line: w.line }).collect();
        let mut ends = Ends { parted: false, parts, meets, outlines: Vec::new() };
        ends.outlines = ends.outlined();
        ends
    }

    /// The same walls, `whole`, each parted where another ends on its side or crosses it (542C); of them only the walls as sure as `sure`.
    fn parted(walls: &[&WallRec], whole: &Ends, sure: Status) -> Ends {
        let stands = |i: usize| walls[i].status <= sure;
        let mut cuts: Vec<Vec<Cut>> = walls.iter().map(|_| Vec::new()).collect();
        // The walls that meet already, at an end or on a side, do not cross.
        let mut met: HashSet<(usize, usize)> = HashSet::new();
        for b in (0..walls.len()).filter(|&b| stands(b)) {
            for eb in 0..2 {
                met.extend(whole.meets[b][eb].iter().flat_map(|m| [(b, m.0), (m.0, b)]));
                for (a, at) in stands_on(walls, whole, b, eb).into_iter().filter(|on| stands(on.0)) {
                    met.extend([(a, b), (b, a)]);
                    // A wall lying along the other parts nothing.
                    let (u, v) = (way(walls[a].line[0], walls[a].line[1]), way(walls[b].line[0], walls[b].line[1]));
                    if (u[0] * v[1] - u[1] * v[0]).abs() > STRAIGHT {
                        cuts[a].push(Cut { at, ends: vec![(b, eb)], crossings: Vec::new() });
                    }
                }
            }
        }
        let mut crossings = 0;
        for a in (0..walls.len()).filter(|&a| stands(a)) {
            for b in (a + 1..walls.len()).filter(|&b| stands(b) && !met.contains(&(a, b))) {
                if let Some((on_a, on_b)) = crossing(walls[a], walls[b]) {
                    cuts[a].push(Cut { at: on_a, ends: Vec::new(), crossings: vec![crossings] });
                    cuts[b].push(Cut { at: on_b, ends: Vec::new(), crossings: vec![crossings] });
                    crossings += 1;
                }
            }
        }
        let mut parts: Vec<Part> = Vec::new();
        // The first and the last part of each wall, and what is at each cut: the two parts it lies between, the walls' ends, the crossings.
        let mut of_wall: Vec<(usize, usize)> = Vec::new();
        let mut points: Vec<(Vec<(usize, usize)>, Cut)> = Vec::new();
        for (i, w) in walls.iter().enumerate() {
            let mut mine = std::mem::take(&mut cuts[i]);
            mine.sort_by(|a, b| a.at.total_cmp(&b.at));
            // Walls that end at one point part it once.
            let mut kept: Vec<Cut> = Vec::new();
            for c in mine {
                match kept.last_mut() {
                    Some(k) if c.at - k.at <= TOL || c.ends.iter().any(|&(b, eb)| k.ends.iter().any(|x| whole.meets[b][eb].contains(x))) => {
                        k.ends.extend(c.ends);
                        k.crossings.extend(c.crossings);
                    }
                    _ => kept.push(c),
                }
            }
            let (first, u, mut from) = (parts.len(), way(w.line[0], w.line[1]), w.line[0]);
            for c in kept {
                let to = [w.line[0][0] + u[0] * c.at, w.line[0][1] + u[1] * c.at];
                points.push((vec![(parts.len(), 1), (parts.len() + 1, 0)], c));
                parts.push(Part { wall: i, line: [from, to] });
                from = to;
            }
            of_wall.push((first, parts.len()));
            parts.push(Part { wall: i, line: [from, w.line[1]] });
        }
        let end_part = |(wall, end): (usize, usize)| (if end == 0 { of_wall[wall].0 } else { of_wall[wall].1 }, end);
        let mut meets = vec![[Vec::new(), Vec::new()]; parts.len()];
        let mut join = |a: (usize, usize), b: (usize, usize)| {
            let at: &mut Vec<(usize, usize)> = &mut meets[a.0][a.1];
            if a != b && !at.contains(&b) {
                at.push(b);
            }
        };
        for i in (0..walls.len()).filter(|&i| stands(i)) {
            for e in 0..2 {
                for &m in whole.meets[i][e].iter().filter(|m| stands(m.0)) {
                    join(end_part((i, e)), end_part(m));
                }
            }
        }
        for crossing in 0..crossings {
            let (at, rest): (Vec<_>, Vec<_>) = points.into_iter().partition(|(_, c)| c.crossings.contains(&crossing));
            points = rest;
            let mut one = (Vec::new(), Cut { at: 0.0, ends: Vec::new(), crossings: Vec::new() });
            for (between, c) in at {
                one.0.extend(between);
                one.1.ends.extend(c.ends);
                one.1.crossings.extend(c.crossings);
            }
            points.push(one);
        }
        for (mut all, c) in points {
            for (b, eb) in c.ends {
                all.push(end_part((b, eb)));
                all.extend(whole.meets[b][eb].iter().filter(|m| stands(m.0)).map(|&m| end_part(m)));
            }
            for &a in &all {
                for &b in &all {
                    join(a, b);
                }
            }
        }
        let mut ends = Ends { parted: true, parts, meets, outlines: Vec::new() };
        ends.outlines = ends.outlined();
        ends
    }

    /// The part of a wall at one of its ends.
    fn part_at(&self, wall: usize, end: usize) -> usize {
        let mut mine = (0..self.parts.len()).filter(|&p| self.parts[p].wall == wall);
        (if end == 0 { mine.next() } else { mine.next_back() }).expect("every wall has a part")
    }

    /// Follow the face of wall `start`, leaving it by its end `out`, on the left hand of the way walked or on the right: at each point the
    /// next wall round it, turning back at a free end, to `start` again. The walls in order, each with the end it is entered at, and the
    /// first that ends free (538E): a wall's own end before what runs on past the last wall it meets. Where it does not come back, the wall.
    fn round(&self, start: usize, out: usize, left: bool) -> Result<(Vec<(usize, usize)>, Option<usize>), usize> {
        let mut round = vec![(start, 1 - out)];
        let mut free = None;
        let (mut at, mut leave) = (start, out);
        while round.len() <= 2 * self.parts.len() {
            let here = &self.meets[at][leave];
            if here.is_empty() {
                let runs_past = |p: usize| self.parts.iter().filter(|o| o.wall == self.parts[p].wall).count() > 1;
                match free {
                    Some(before) if runs_past(at) || !runs_past(before) => {}
                    _ => free = Some(at),
                }
            }
            let back = direction_out(&self.parts[at].line, leave);
            // How far round the point from the way it came, on the side walked: the least is next.
            let next = here.iter().copied().min_by(|&a, &b| {
                let turn = |(j, ej): (usize, usize)| {
                    let to = direction_out(&self.parts[j].line, ej);
                    if left { round_from(to, back) } else { round_from(back, to) }
                };
                turn(a).total_cmp(&turn(b))
            });
            let (next, entered) = next.unwrap_or((at, leave));
            if (next, entered) == (start, 1 - out) {
                return Ok((round, free));
            }
            round.push((next, entered));
            at = next;
            leave = 1 - entered;
        }
        Err(self.parts[start].wall)
    }

    fn outlined(&self) -> Vec<(HashSet<usize>, Vec<P2>)> {
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        let mut out = Vec::new();
        for start in 0..self.parts.len() {
            for leave in 0..2 {
                if seen.contains(&(start, 1 - leave)) {
                    continue;
                }
                let Ok((round, _)) = self.round(start, leave, true) else { continue };
                seen.extend(round.iter().copied());
                let points = self.points(&round);
                if signed_area(&points) < -TOL {
                    out.push((round.iter().map(|(p, _)| self.parts[*p].wall).collect(), points));
                }
            }
        }
        out
    }

    fn points(&self, round: &[(usize, usize)]) -> Vec<P2> {
        round.iter().map(|(w, entered)| self.parts[*w].line[*entered]).collect()
    }
}

/// How far counter-clockwise from `a` to `b`, over nothing and up to a whole turn.
fn round_from(a: P2, b: P2) -> f64 {
    let by = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
    if by <= 1e-9 { by + std::f64::consts::TAU } else { by }
}

fn signed_area(points: &[P2]) -> f64 {
    (0..points.len()).map(|k| points[k][0] * points[(k + 1) % points.len()][1] - points[(k + 1) % points.len()][0] * points[k][1]).sum::<f64>() / 2.0
}

/// How each part's ends are, one level at a time: for part `i`, end `e`: is it an outside corner (the wall across
/// it and the end that wall meets it by), and what walls the answer rests on, or why it is not worked. Worked from the walls that meet at that end and nothing else (538E): the corner is open more than
/// half round on one side, this wall is one of the two that side lies between, and that side is out of doors. `house` is the walls of the
/// level parted where they meet, whose outlines say what stands indoors.
fn end_of(ends: &Ends, house: &Ends, all: &[&WallRec], i: usize, e: usize) -> Result<(Option<(usize, usize)>, Vec<usize>), String> {
    let u = direction_out(&ends.parts[i].line, e);
    let wall = |part: usize| ends.parts[part].wall;
    let met = &ends.meets[i][e];
    match met.as_slice() {
        // Free, or on the middle of another wall: no corner.
        [] => return Ok((None, Vec::new())),
        // A straight join is no corner.
        [(j, ej)] => {
            let v = direction_out(&ends.parts[*j].line, *ej);
            if (u[0] * v[1] - u[1] * v[0]).abs() <= STRAIGHT {
                return Ok((None, Vec::new()));
            }
        }
        _ => {}
    }
    // The gap each side of this wall, to the next wall round the point: is either more than half round?
    let gap = |left: bool| {
        let to = |&(j, ej): &(usize, usize)| if left { round_from(u, direction_out(&ends.parts[j].line, ej)) } else { round_from(direction_out(&ends.parts[j].line, ej), u) };
        met.iter().map(|m| (to(m), *m)).min_by(|a, b| a.0.total_cmp(&b.0)).filter(|g| g.0 > std::f64::consts::PI + STRAIGHT).map(|g| g.1)
    };
    let (left, across) = match (gap(true), gap(false)) {
        (Some(m), _) => (true, m),
        (_, Some(m)) => (false, m),
        // The walls run on past it here, or it is shut in between two others.
        _ => return Ok((None, std::iter::once(i).chain(met.iter().map(|m| m.0)).map(wall).collect())),
    };
    let twice = |round: &[(usize, usize)], w: usize| round.contains(&(w, 0)) && round.contains(&(w, 1));
    let (round, free) = ends.round(i, 1 - e, left).map_err(|w| format!("{NOT_CLOSED}going round from {} does not come back to it", all[w].path))?;
    if twice(&round, i) {
        return Err(match free {
            Some(w) => format!("{NOT_CLOSED}{} ends free", all[wall(w)].path),
            None => "it is in no ring of walls: it stands between two".to_string(),
        });
    }
    let points = ends.points(&round);
    let area = signed_area(&points);
    if area.abs() <= TOL {
        return Err("its ring of walls encloses nothing".to_string());
    }
    // Out of doors is the side that goes round the walls and not round a room.
    let outdoors = (area < 0.0) == left;
    // Inside another ring (a closet): it points out of that, not out of the house.
    let mine: HashSet<usize> = round.iter().map(|(p, _)| wall(*p)).collect();
    let inside_another = house.outlines.iter().any(|(walls, outline)| walls.is_disjoint(&mine) && points.iter().all(|p| crate::vif::inside(outline, *p)));
    // It rests on the ring this corner is of: the walls round what is indoors of it, where one ring turns here, and never on a wall that
    // only runs out from it. Where the walls are parted it is the ring gone round, which no partition is in.
    let ring = match ends.round(i, 1 - e, !left) {
        Ok((inner, _)) if !ends.parted && met.len() == 1 && !twice(&inner, i) && (signed_area(&ends.points(&inner)) > 0.0) != left => inner,
        _ => round,
    };
    let mut rests: Vec<usize> = Vec::new();
    for &(w, _) in &ring {
        if !twice(&ring, w) && !rests.contains(&wall(w)) {
            rests.push(wall(w));
        }
    }
    Ok(((outdoors && !inside_another).then_some((wall(across.0), across.1)), rests))
}

/// The walls of one level, whole and parted where they meet.
struct Level {
    whole: Ends,
    house: Ends,
}

impl Level {
    fn of(walls: &[&WallRec]) -> Level {
        let whole = Ends::of(walls);
        let house = Ends::parted(walls, &whole, Status::Unknown);
        Level { whole, house }
    }
}

/// Is wall `i`'s end `e` an outside corner, as `end_of` says it, and the walls the answer rests on, or why it is not worked. By the walls that meet at their
/// ends; where those do not close round it, by the walls parted where one ends on another's side or crosses it (542C), and there by the
/// surest walls that give the same answer: a wing that is Assumed makes no corner of the house less sure.
fn corner_at(level: &Level, all: &[&WallRec], i: usize, e: usize) -> Result<(Option<(usize, usize)>, Vec<usize>), String> {
    let (whole, house) = (&level.whole, &level.house);
    if let Ok(told) = end_of(whole, house, all, i, e) {
        return Ok(told);
    }
    let told = end_of(house, house, all, house.part_at(i, e), e).map_err(|why| match why.strip_prefix(NOT_CLOSED) {
        // This wall ends on another's side: that is said, and never that it ends free.
        Some(rest) => {
            let on: Vec<String> = (0..2).filter_map(|e| Some(format!("{} {}; ", all[i].path, ends_on_said(all, whole, i, e, &|w| all[w].path.clone())?))).collect();
            format!("{NOT_CLOSED}{}{rest}", on.concat())
        }
        None => why,
    })?;
    let worst = |rests: &[usize]| rests.iter().map(|&w| all[w].status).fold(all[i].status, Status::max);
    for sure in [Status::Known, Status::Assumed].into_iter().filter(|s| *s >= all[i].status && *s < worst(&told.1)) {
        let surer = Ends::parted(all, whole, sure);
        if let Ok(same) = end_of(&surer, house, all, surer.part_at(i, e), e) {
            if same.0 == told.0 {
                return Ok(same);
            }
        }
    }
    Ok(told)
}

/// "ends on south wall's side, 4 ft from its east end", for a wall that ends on another's side at this end.
fn ends_on_said(all: &[&WallRec], whole: &Ends, i: usize, e: usize, name: &dyn Fn(usize) -> String) -> Option<String> {
    let &(on, at) = stands_on(all, whole, i, e).first()?;
    let long = length(all[on]);
    let (near, end) = if at <= long - at { (at, 0) } else { (long - at, 1) };
    let looks = way(all[on].line[1 - end], all[on].line[end]);
    Some(format!("ends on {}'s side, {} from its {} end", name(on), crate::units::length_said(near), crate::finish::compass(looks)))
}

/// Each wall's outside corners, where a line asks for them and they are worked: to be told by `corners_moved` what a change did to them.
pub fn corner_counts(job: &Job) -> HashMap<String, f64> {
    let of = |e: Entity| Some((job.world.get::<Node>(e)?.path.clone(), job.world.get::<Measure>(e)?.0.get(OUTSIDE_CORNERS)?.value?));
    job.order.iter().filter_map(|&e| of(e)).collect()
}

/// The walls whose outside corners are not as many as they were, by name, each with why where the walls at its ends say it (542C).
pub fn corners_moved(before: &HashMap<String, f64>, job: &mut Job) -> Vec<String> {
    let now = corner_counts(job);
    let moved = |path: &str| before.get(path).zip(now.get(path)).filter(|(was, is)| was != is);
    if !before.keys().any(|p| moved(p).is_some()) {
        return Vec::new();
    }
    let names: HashMap<String, String> = job.order.iter().filter_map(|&e| job.world.get::<Node>(e)).map(|n| (n.path.clone(), n.name.clone())).collect();
    let tree = Tree::of(&mut job.world);
    let (walls, _) = walls_of(&mut job.world, &tree);
    let mut out = Vec::new();
    for w in &walls {
        let Some((was, is)) = moved(&w.path) else { continue };
        let level: Vec<&WallRec> = walls.iter().filter(|o| o.storey == w.storey).collect();
        let whole = Ends::of(&level);
        let name = |k: usize| names.get(&level[k].path).unwrap_or(&level[k].path).clone();
        let i = level.iter().position(|o| o.path == w.path).expect("a wall is on its own level");
        // On past the nearest wall that ends on this one or crosses it, where that wall's corners moved as well.
        let past = |e: usize| {
            let from_end = |at: f64| if e == 0 { at } else { length(w) - at };
            let there = |b: usize| (0..2).flat_map(|eb| stands_on(&level, &whole, b, eb)).find(|on| on.0 == i).map(|on| on.1).or_else(|| crossing(w, level[b]).map(|c| c.0));
            let near = (0..level.len()).filter(|&b| b != i && moved(&level[b].path).is_some()).filter_map(|b| Some((from_end(there(b)?), b))).min_by(|a, b| a.0.total_cmp(&b.0))?;
            Some(format!("runs on {} past {}", crate::units::length_said(near.0), name(near.1)))
        };
        let why: Vec<String> = (0..2).filter(|&e| whole.meets[i][e].is_empty()).filter_map(|e| ends_on_said(&level, &whole, i, e, &name).or_else(|| past(e))).collect();
        let why = if why.is_empty() { String::new() } else { format!(": it {}", why.join(" and ")) };
        out.push(format!("{}: {} outside corner{}, was {}{why}", names.get(&w.path).unwrap_or(&w.path), crate::view::num(*is), if *is == 1.0 { "" } else { "s" }, crate::view::num(*was)));
    }
    out
}

/// A wall's outside corners and the corner boards they take (call 204).
#[derive(Clone, Debug)]
pub(crate) struct Corners {
    pub(crate) count: Derived,
    pub(crate) board: Derived,
    /// The board at each outside corner, in feet, by end (the wall's first end first): as long as the wall is tall there.
    pub(crate) up: Vec<(usize, f64)>,
}

/// How tall a wall is at one of its ends, from its foot: its own height, or, where it has a gable (call 192's line, worked nowhere
/// else), the height of its top there. The second is the status of the roof it rests on, where it rests on one.
pub(crate) fn height_at_end(w: &WallRec, gable: Option<&crate::gable::Gable>, end: usize) -> Result<(f64, Option<Status>), String> {
    let own = w.height.clone()?;
    let Some(g) = gable else { return Ok((own, None)) };
    if g.area.worked().is_none() {
        let why = if g.area.note.is_empty() { "the roof over it is not worked".to_string() } else { g.area.note.clone() };
        return Err(format!("the wall's top at its corner is not known: {why}"));
    }
    if g.top.is_empty() {
        return Ok((own, None));
    }
    let long = (w.line[1][0] - w.line[0][0]).hypot(w.line[1][1] - w.line[0][1]);
    Ok((crate::gable::top_over(&g.top, if end == 0 { 0.0 } else { long }).map_or(own, |z| z - w.base), Some(g.area.status)))
}

/// Every wall's outside corners and corner-board length, by path (`wanted`: their paths; None for every wall).
pub(crate) fn corners(world: &mut World, wanted: Option<&HashSet<String>>) -> HashMap<String, Corners> {
    let tree = Tree::of(world);
    let (walls, not_placed) = walls_of(world, &tree);
    let gables = crate::gable::gables(world, wanted);
    let mut out = HashMap::new();
    let f_count = "the ends of this wall that are outside corners of the ring of walls it is in, a corner that points out of the house: counted on both its walls";
    // Said as it always was where the wall stands at its own height at every corner (the saved job holds the words: a job saved before
    // opens and saves the same); said new only where the wall's top line carries a corner up to the roof (call 204).
    let f_board = "outside_corners × height: a board up each outside corner, one on each wall's face";
    let f_board_up = "for each outside corner, how tall the wall is there (the height of its top at that end, where a rake or the high edge of a shed roof carries the wall up to the roof): a board up each outside corner, one on each wall's face";
    for (path, why) in &not_placed {
        if wanted.is_none_or(|x| x.contains(path)) {
            let mine = vec![format!("{path}#{}", building::K_WALL)];
            let why = format!("the wall cannot be placed ({why})");
            out.insert(path.clone(), Corners { count: Derived::refused("EA", f_count, &mine, &why), board: Derived::refused("LF", f_board, &mine, &why), up: Vec::new() });
        }
    }
    for storey in walls.iter().map(|w| w.storey.clone()).collect::<std::collections::BTreeSet<_>>() {
        let level: Vec<&WallRec> = walls.iter().filter(|w| w.storey == storey).collect();
        let ends = Level::of(&level);
        for (i, w) in level.iter().enumerate() {
            if wanted.is_some_and(|x| !x.contains(&w.path)) {
                continue;
            }
            let mine = vec![format!("{}#{}", w.path, building::K_WALL)];
            let mut count = 0.0;
            let mut statuses = vec![w.status];
            let mut inputs = mine.clone();
            let mut fault: Option<String> = None;
            let mut outside_ends: Vec<usize> = Vec::new();
            for e in 0..2 {
                match corner_at(&ends, &level, i, e) {
                    Ok((outside, ring)) => {
                        if outside.is_some() {
                            count += 1.0;
                            outside_ends.push(e);
                        }
                        for r in ring {
                            statuses.push(level[r].status);
                            let input = format!("{}#{}", level[r].path, building::K_WALL);
                            if !inputs.contains(&input) {
                                inputs.push(input);
                            }
                        }
                    }
                    Err(why) => {
                        fault.get_or_insert(why);
                    }
                }
            }
            let n = match &fault {
                Some(why) => Derived::refused("EA", f_count, &mine, why),
                None => Derived::new(Some(count), "EA", &statuses, f_count, &inputs),
            };
            let mut up: Vec<(usize, f64)> = Vec::new();
            let l = match (&n.value, &w.height) {
                (None, _) => Derived::refused("LF", f_board, &mine, &n.note),
                (_, Err(why)) => Derived::refused("LF", f_board, &mine, why),
                (Some(_), Ok(_)) => {
                    // Each outside corner's board: the wall's height at that end.
                    let mut st = vec![n.status, w.height_status];
                    let mut rests = inputs.clone();
                    let mut why: Option<String> = None;
                    let mut rises = false;
                    for &e in &outside_ends {
                        match height_at_end(w, gables.get(&w.path), e) {
                            Ok((h, roof)) => {
                                up.push((e, h));
                                if let Some(r) = roof {
                                    rises = true;
                                    st.push(r);
                                    if let Some(g) = gables.get(&w.path) {
                                        rests.extend(g.area.inputs.iter().filter(|x| !rests.contains(x)).cloned().collect::<Vec<_>>());
                                    }
                                }
                            }
                            Err(e) => {
                                why.get_or_insert(e);
                            }
                        }
                    }
                    match why {
                        Some(why) => {
                            up.clear();
                            Derived::refused("LF", f_board, &rests, &why)
                        }
                        None => Derived::new(Some(up.iter().map(|(_, h)| h).sum()), "LF", &st, if rises { f_board_up } else { f_board }, &rests),
                    }
                }
            };
            out.insert(w.path.clone(), Corners { count: n, board: l, up });
        }
    }
    out
}

/// Why a line priced by a wall's outside corners has no quantity, and how to give it one: None where the corners are worked, or the line
/// is not priced by them (538E). The walls are said by name; the figure's own note keeps the words it was saved with.
pub(crate) fn corners_not_known(job: &crate::Job, wall: bevy_ecs::prelude::Entity, line: &crate::CostLine) -> Option<String> {
    let used = crate::formula::names(&crate::formula::parse(&line.quantity).ok()?);
    if line.off || !(names_figure(&used, OUTSIDE_CORNERS) || names_figure(&used, CORNER_BOARD_LENGTH)) {
        return None;
    }
    let count = job.world.get::<Measure>(wall)?.0.get(OUTSIDE_CORNERS)?;
    if count.value.is_some() || count.note.is_empty() || count.note.starts_with("the wall cannot be placed") {
        return None;
    }
    let name = |word: &str| {
        let (path, of) = word.strip_suffix("'s").map_or((word, ""), |path| (path, "'s"));
        job.order.iter().filter_map(|&e| job.world.get::<Node>(e)).find(|n| n.path == path).map_or(word.to_string(), |n| format!("{}{of}", n.name))
    };
    let why: Vec<String> = count.note.split(' ').map(name).collect();
    Some(format!("outside corners not known ({}): type the LF as the line's quantity", why.join(" ").trim_start_matches(NOT_CLOSED)))
}

// ------------------------------------------------------------------------------------------ casing

/// An opening's casing length from its width and height (as figured by `building::measures`).
pub(crate) fn casing(kind: Kind, sill: Option<f64>, width: Option<&Derived>, height: Option<&Derived>, inputs: &[String]) -> Derived {
    // A window is cased all round, a door to the floor. An opening with no leaf goes by where its sill is (contract 461A2).
    let all_round = match kind {
        Kind::Window => true,
        Kind::Opening => match sill {
            Some(s) => s > crate::check::FIT_TOLERANCE_FT,
            None => return Derived::refused("LF", "by where its sill is", inputs, "where its sill is is not known"),
        },
        _ => false,
    };
    let f = if all_round { "2 × (width + height): the head, the two legs and the sill's apron" } else { "width + 2 × height: the head and the two legs" };
    let (Some(w), Some(h)) = (width, height) else { return Derived::refused("LF", f, inputs, "it has no size") };
    match (w.worked(), h.worked()) {
        (Some(w_ft), Some(h_ft)) => Derived::new(Some(if all_round { 2.0 * (w_ft + h_ft) } else { w_ft + 2.0 * h_ft }), "LF", &[w.status, h.status], f, inputs),
        _ => Derived::refused("LF", f, inputs, if !w.note.is_empty() { &w.note } else if !h.note.is_empty() { &h.note } else { "its width or its height is not known" }),
    }
}

// ------------------------------------------------------------------------------------------ for a reader

/// Every figure of every eave, rake, wall, window and door in the job, in the order of their paths, worked out
/// whether a line names it or not.
pub fn figures(job: &mut Job) -> Vec<Figure> {
    let mut out: Vec<Figure> = Vec::new();
    let overhangs = overhangs(&mut job.world, None);
    let corners = corners(&mut job.world, None);
    let mut q = job.world.query::<(&Node, &Kind, Option<&Measure>)>();
    let mut things: Vec<(String, Kind, Option<Measure>)> = q.iter(&job.world).map(|(n, k, m)| (n.path.clone(), *k, m.cloned())).collect();
    things.sort_by_key(|(p, ..)| path_number(p));
    for (path, kind, measure) in things {
        match kind {
            Kind::Eave | Kind::Rake => {
                if let Some(d) = overhangs.get(&path) {
                    out.push(Figure { path, name: OVERHANG, figure: d.clone() });
                }
            }
            Kind::Wall => {
                if let Some(c) = corners.get(&path) {
                    out.push(Figure { path: path.clone(), name: OUTSIDE_CORNERS, figure: c.count.clone() });
                    out.push(Figure { path, name: CORNER_BOARD_LENGTH, figure: c.board.clone() });
                }
            }
            Kind::Window | Kind::Door => {
                let m = measure.unwrap_or_default();
                let inputs = vec![format!("{path}#{}", building::K_OPENING)];
                out.push(Figure { path, name: CASING_LENGTH, figure: casing(kind, None, m.0.get("width"), m.0.get("height"), &inputs) });
            }
            _ => {}
        }
    }
    out
}
