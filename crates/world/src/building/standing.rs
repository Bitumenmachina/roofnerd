//! What stands wrong in a house as it is drawn (contract 543K, call 543): a roof clear of its walls, an outside wall with nothing under
//! it, a level with no floor, a house with no roof, a wall up into the floor over it, a corner left open. Each is said by `check` and by
//! the takeoff, with its level and its figure; none stops the job from opening or pricing. And where a wall ends on the side of another,
//! for the door or the window that may not go across it. Ours.

use super::eaves::TAPE_FT;
use super::*;
use crate::carries::Body;
use crate::skeleton::P2 as V;

/// A roof's eave this far clear of the walls under it, in feet, is off its walls: nearer, the list to verify asks of it.
const CLEAR_OF_WALLS_FT: f64 = 2.0;
/// Two loose ends farther apart than this, in feet, are a corner only where one wall still points at the other's end.
const CORNER_FT: f64 = 10.0;

/// What each thing is called where two are to be told apart: its name, and its level after it where a thing of that name is on
/// another level ("wall 1, First floor"). A thing on no level has its name alone.
pub fn told_apart(job: &mut Job) -> HashMap<String, String> {
    apart_in(&Tree::of(&mut job.world))
}

pub(super) fn apart_in(tree: &Tree) -> HashMap<String, String> {
    let mut levels: HashMap<&str, HashSet<&str>> = HashMap::new();
    for (path, name) in tree.names.iter().filter(|(_, n)| !n.is_empty()) {
        if let Some(level) = tree.storey_of(path) {
            levels.entry(name).or_default().insert(level);
        }
    }
    let said = |path: &str, name: &str| match tree.storey_of(path) {
        Some(level) if levels.get(name).is_some_and(|l| l.len() > 1) => format!("{name}, {}", tree.called(level)),
        _ => tree.called(path),
    };
    tree.names.iter().map(|(path, name)| (path.clone(), said(path, name))).collect()
}

/// The same with a verb after it: "wall 1, First floor," and "wall 1".
pub(super) fn with_a_verb(apart: &HashMap<String, String>, tree: &Tree, path: &str) -> String {
    let name = tree.called(path);
    match apart.get(path) {
        Some(told) if *told != name => format!("{told},"),
        _ => name,
    }
}

/// Where a wall ends on the side of another: how much of that wall it covers, in feet along that wall's line, and from what height to what.
pub(super) struct EndsOn {
    pub wall: String,
    pub from: f64,
    pub to: f64,
    pub base: f64,
    pub top: f64,
}

/// The walls that end on the side of each, of those that stand (each with its level).
pub(super) fn ends_on(standing: &[(&str, Option<&str>, walls::PlanWall)], tol: f64) -> HashMap<String, Vec<EndsOn>> {
    let mut out: HashMap<String, Vec<EndsOn>> = HashMap::new();
    let mut levels: Vec<Option<&str>> = standing.iter().map(|s| s.1).collect();
    levels.sort_unstable();
    levels.dedup();
    for level in levels {
        let here: Vec<&(&str, Option<&str>, walls::PlanWall)> = standing.iter().filter(|s| s.1 == level).collect();
        let list: Vec<walls::PlanWall> = here.iter().map(|s| s.2.clone()).collect();
        for (j, its) in list.iter().enumerate() {
            for at_end in [false, true] {
                let node = if at_end { its.end } else { its.start };
                for i in walls::meets(&list, j, at_end, tol) {
                    let me = &list[i];
                    // At its own end the two make a corner, and `clear_of_what_it_meets` has that.
                    if me.start.dist(node) <= tol || me.end.dist(node) <= tol {
                        continue;
                    }
                    if let Some((from, to)) = covered(me, its, at_end) {
                        out.entry(here[i].0.to_string()).or_default().push(EndsOn { wall: here[j].0.to_string(), from, to, base: its.base, top: its.top });
                    }
                }
            }
        }
    }
    out
}

/// How much of `me` the end of `its` covers, where its two faces reach the near face of `me`. None where they run one way.
fn covered(me: &walls::PlanWall, its: &walls::PlanWall, at_end: bool) -> Option<(f64, f64)> {
    let (way, other) = ((me.end - me.start).unit(), (its.end - its.start).unit());
    let (left, across) = (V(-way.1, way.0), way.cross(other));
    if across.abs() <= 0.05 {
        return None;
    }
    let far = if at_end { its.start } else { its.end };
    let near = if (far - me.start).dot(left) > 0.0 { me.ext.max(me.int) } else { me.ext.min(me.int) };
    let side = V(-other.1, other.0);
    let reaches = |face: f64| {
        let on = its.start + side * face - me.start;
        // Along its face to the line `near` off mine.
        let t = (near - on.dot(left)) / other.dot(left);
        (on + other * t).dot(way)
    };
    let (a, b) = (reaches(its.ext), reaches(its.int));
    Some((a.min(b), a.max(b)))
}

/// A door or a window across the end of a wall that ends on its wall: its place in the list of faults, and the nearest its center can
/// go on either side, in feet along the wall's line.
pub(super) struct Across {
    pub at: usize,
    wall: String,
    below: Option<f64>,
    above: Option<f64>,
}

impl Across {
    /// `clear`: from where to where the wall is clear at its ends. `taken`: what else its center may not be between, for each thing that
    /// has a part of the wall at its height, from and to along the wall.
    pub(crate) fn of(at: usize, wall: &str, center: f64, wide: f64, clear: (f64, f64), taken: &[(f64, f64)], tol: f64) -> Across {
        let half = wide / 2.0;
        let (least, most) = (clear.0 + half, clear.1 - half);
        let fits = |c: &f64| *c >= least - 1.0e-9 && *c <= most + 1.0e-9 && !taken.iter().any(|(from, to)| c - half < to - tol && c + half > from + tol);
        let places: Vec<f64> = taken.iter().flat_map(|(from, to)| [from - half, to + half]).chain([least, most]).filter(fits).collect();
        Across { at, wall: wall.to_string(), below: places.iter().copied().filter(|c| *c < center).reduce(f64::max), above: places.iter().copied().filter(|c| *c >= center).reduce(f64::min) }
    }

    /// "; its center can go to 18 ft 3/4 in or 21 ft 5 1/4 in along the wall (18 ft 3 3/4 in or 21 ft 8 1/4 in from the outside corner)".
    pub fn said(&self, outside: &HashMap<String, crate::editing::taped::OutsideFace>) -> String {
        let places: Vec<f64> = self.below.into_iter().chain(self.above).collect();
        if places.is_empty() {
            return "; the wall has no other place it fits".to_string();
        }
        let said = |by: f64| places.iter().map(|c| units::length_said(c + by)).collect::<Vec<_>>().join(" or ");
        let corner = outside.get(&self.wall).filter(|f| f.before > crate::check::FIT_TOLERANCE_FT).map(|f| format!(" ({} from the outside corner)", said(f.before))).unwrap_or_default();
        format!("; its center can go to {} along the wall{corner}", said(0.0))
    }
}

/// Things of one level that share a fault: "wall 1, wall 2 and wall 3, First floor,".
fn together(tree: &Tree, level: &str, paths: &[&str]) -> String {
    let names: Vec<String> = paths.iter().map(|p| tree.called(p)).collect();
    format!("{}, {},", view::listed(&names), tree.called(level))
}

fn one_or_many<'a>(n: usize, one: &'a str, many: &'a str) -> &'a str {
    if n == 1 { one } else { many }
}

/// What stands wrong, each as a key and a sentence. What is not drawn yet is not asked for: a missing floor, footing or roof is said only
/// where the level or the house has one of that kind already.
pub fn stands_wrong(job: &mut Job) -> Vec<(String, String)> {
    let gone = crate::components::demolished(&mut job.world);
    let tree = Tree::of(&mut job.world);
    let bodies: Vec<Body> = crate::carries::bodies(job).into_iter().filter(|b| !gone.contains(&b.path)).collect();
    let mut levels: Vec<(&String, f64)> = tree.levels.iter().map(|(p, l)| (p, l.elevation.feet().unwrap_or(f64::MAX))).collect();
    levels.sort_by(|a, b| a.1.total_cmp(&b.1).then(path_number(a.0).cmp(&path_number(b.0))));
    // The corners first: with one open, the walls indoors read as out of doors until it is closed.
    let (corners, indoors) = open_corners(job, &tree, &bodies, &levels);
    let mut out = roofs_clear_of_walls(job, &tree);
    out.extend(nothing_under(job, &tree, &bodies, &levels, &gone, &indoors));
    let of_kind = |kind: Kind, level: Option<&str>| tree.kinds.iter().any(|(p, k)| *k == kind && !gone.contains(p) && level.is_none_or(|l| tree.storey_of(p) == Some(l)));
    if of_kind(Kind::Floor, None) {
        for (level, _) in &levels {
            if bodies.iter().any(|b| b.storey == **level) && of_kind(Kind::Room, Some(level)) && !of_kind(Kind::Floor, Some(level)) {
                out.push((format!("{level} no floor"), format!("{} has walls and rooms and no floor", tree.called(level))));
            }
        }
    }
    // A roof taken out leaves nothing in the job but what its roofs are priced as: that is read as the house having had one, or being to
    // have one, once there is more to it than walls.
    let root = job.root();
    let roofs_priced = job.world.get::<PricedAs>(root).is_some_and(|p| p.0.keys().any(|k| PricedAs::kind_of(k) == Some(Kind::Roof)));
    let roofed = [Kind::Roof, Kind::RoofPlane, Kind::LowSlopeArea].into_iter().any(|k| of_kind(k, None));
    if roofs_priced && !roofed && !bodies.is_empty() && (of_kind(Kind::Floor, None) || of_kind(Kind::Room, None)) {
        out.push(("no roof".to_string(), "the house has walls and no roof".to_string()));
    }
    out.extend(into_the_floor_above(job, &tree, &bodies, &levels));
    out.extend(corners);
    out
}

/// Each roof whose eave is clear of the top of every wall under it by more than 2 ft.
fn roofs_clear_of_walls(job: &mut Job, tree: &Tree) -> Vec<(String, String)> {
    eaves_off(job).iter().filter_map(|off| Some((off, off.clear_by().filter(|by| *by > CLEAR_OF_WALLS_FT + TAPE_FT)?))).map(|(off, by)| (format!("{} clear of its walls", off.roof), format!("{} stands {} above its walls", tree.called(&off.roof), units::length_said(by)))).collect()
}

/// Each outside wall with no footing, no slab and no wall or beam under it, on a level whose other outside walls have a footing or a slab.
fn nothing_under(job: &mut Job, tree: &Tree, bodies: &[Body], levels: &[(&String, f64)], gone: &HashSet<String>, indoors: &HashSet<String>) -> Vec<(String, String)> {
    let outside = outside_lengths(job);
    let lowest = levels.first().map(|l| l.0.clone());
    let mut slabs: Vec<(String, Vec<P2>)> = Vec::new();
    let floors: Vec<(String, Option<String>, Vec<P2>)> = {
        let mut q = job.world.query::<(&Node, &Kind, &Floor)>();
        q.iter(&job.world).filter(|(n, k, _)| **k == Kind::Floor && !gone.contains(&n.path)).filter_map(|(n, _, f)| Some((n.path.clone(), f.type_name.value.clone(), f.boundary_ft()?))).collect()
    };
    for (path, of, ring) in floors {
        let Some(level) = tree.storey_of(&path).map(str::to_string) else { continue };
        if of.is_some_and(|of| crate::editing::slab_on_grade(job, &path, &of, lowest.as_ref() == Some(&level))) {
            slabs.push((level, ring));
        }
    }
    // What each stands on: on the ground (a footing or a slab), on something else, or on nothing.
    let mut on: HashMap<String, (bool, bool)> = HashMap::new();
    for c in crate::carries::all(job) {
        let stands = |footing: bool| c.stands_on.iter().any(|u| !u.beside && !u.comes_down && (u.kind == Kind::Footing) == footing);
        on.insert(c.path.clone(), (stands(true), stands(false)));
    }
    let mut out = Vec::new();
    for (level, _) in levels {
        let here: Vec<&Body> = bodies.iter().filter(|b| b.storey == **level && outside.contains_key(&b.path) && !indoors.contains(&b.path)).collect();
        let grounded = |b: &Body| {
            let middle = [(b.line[0][0] + b.line[1][0]) / 2.0, (b.line[0][1] + b.line[1][1]) / 2.0];
            on.get(&b.path).is_some_and(|o| o.0) || slabs.iter().any(|(l, ring)| *l == b.storey && (crate::vif::inside(ring, middle) || geom::point_to_outline(middle, ring) <= b.thick))
        };
        if !here.iter().any(|b| grounded(b)) {
            continue;
        }
        let bare: Vec<&str> = here.iter().filter(|b| !grounded(b) && !on.get(&b.path).is_some_and(|o| o.1)).map(|b| b.path.as_str()).collect();
        if !bare.is_empty() {
            out.push((format!("{} on nothing", bare.join(" ")), format!("{} {} no footing or slab under {}", together(tree, level, &bare), one_or_many(bare.len(), "has", "have"), one_or_many(bare.len(), "it", "them"))));
        }
    }
    out
}

/// Each wall whose top is above the underside of a floor over it, with how far; those of one level by one distance together.
fn into_the_floor_above(job: &mut Job, tree: &Tree, bodies: &[Body], levels: &[(&String, f64)]) -> Vec<(String, String)> {
    struct Over {
        outline: Vec<P2>,
        holes: Vec<Vec<P2>>,
        underside: f64,
        top: f64,
    }
    let floors: Vec<Over> = placements(job)
        .0
        .into_iter()
        .filter_map(|p| match p.shape {
            Shape::Floor { boundary, top, thickness } => {
                let (outline, holes) = floor_rings(&boundary).unwrap_or((boundary, Vec::new()));
                Some(Over { outline, holes, underside: top - thickness, top })
            }
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for (level, _) in levels {
        // By how far, and whether out through the top of the floor.
        let mut found: Vec<(f64, bool, Vec<&str>)> = Vec::new();
        for b in bodies.iter().filter(|b| b.storey == **level) {
            let at = |t: f64| [b.line[0][0] + (b.line[1][0] - b.line[0][0]) * t, b.line[0][1] + (b.line[1][1] - b.line[0][1]) * t];
            let under = |f: &Over| (1..32).map(|i| at(f64::from(i) / 32.0)).any(|p| crate::vif::inside(&f.outline, p) && geom::point_to_outline(p, &f.outline) > crate::check::FIT_TOLERANCE_FT && !f.holes.iter().any(|h| crate::vif::inside(h, p) || geom::point_to_outline(p, h) <= b.thick));
            let over = floors.iter().filter(|f| f.underside > b.base + TAPE_FT && b.top > f.underside + TAPE_FT && under(f)).min_by(|x, y| x.underside.total_cmp(&y.underside));
            let Some(f) = over else { continue };
            let (by, through) = (b.top - f.underside, b.top > f.top + TAPE_FT);
            match found.iter_mut().find(|x| (x.0 - by).abs() <= TAPE_FT && x.1 == through) {
                Some(x) => x.2.push(&b.path),
                None => found.push((by, through, vec![&b.path])),
            }
        }
        for (by, through, walls) in found {
            let (who, by) = (together(tree, level, &walls), units::length_said(by));
            let said = if through { format!("{who} {} up through the floor above, {by} past its underside", one_or_many(walls.len(), "runs", "run")) } else { format!("{who} {} {by} into the floor above", one_or_many(walls.len(), "stands", "stand")) };
            out.push((format!("{} into the floor above", walls.join(" ")), said));
        }
    }
    out
}

/// Each corner of the house left open: a loose end of one wall and a loose end of another that runs another way, each the nearest to the
/// other, with out of doors on one side of both once the gap is closed. Walls still being drawn, with ends far apart, are no corner.
/// With them, the walls that are indoors once those corners are closed.
fn open_corners(job: &mut Job, tree: &Tree, bodies: &[Body], levels: &[(&String, f64)]) -> (Vec<(String, String)>, HashSet<String>) {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let mut placed: HashMap<String, (walls::PlanWall, bool)> = {
        let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
        q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Wall).filter_map(|(n, _, w)| Some((n.path.clone(), (plan_wall(tree, &n.path, w).ok()?.0, w.room_bounding)))).collect()
    };
    let (mut out, mut indoors) = (Vec::new(), HashSet::new());
    for (level, _) in levels {
        let here: Vec<(&Body, walls::PlanWall, bool)> = bodies.iter().filter(|b| b.storey == **level).filter_map(|b| placed.remove(&b.path).map(|(w, bounds)| (b, w, bounds))).collect();
        // Is this place in the body of that wall?
        let on = |p: P2, k: usize| geom::point_to_segment(p, here[k].0.line[0], here[k].0.line[1]) <= here[k].0.thick / 2.0 + tol;
        // Each loose end: its wall, and where it is.
        let loose: Vec<(usize, P2)> = (0..here.len()).flat_map(|i| here[i].0.line.into_iter().map(move |p| (i, p))).filter(|(i, p)| !(0..here.len()).any(|k| k != *i && on(*p, k))).collect();
        let long = |i: usize| geom::dist(here[i].0.line[0], here[i].0.line[1]);
        let a_corner = |&(i, p): &(usize, P2), &(j, q): &(usize, P2)| -> bool {
            let (a, b) = ((here[i].1.end - here[i].1.start).unit(), (here[j].1.end - here[j].1.start).unit());
            let gap = geom::dist(p, q);
            // One wall still points at the other's end.
            let off = |line: [P2; 2], p: P2| geom::point_to_line(p, line[0], line[1]).unwrap_or(f64::MAX);
            let points_at = off(here[i].0.line, q).min(off(here[j].0.line, p)) <= tol;
            a.cross(b).abs() > 0.05 && gap < long(i).min(long(j)) && (gap <= CORNER_FT || points_at) && !here[i].0.line.iter().any(|e| on(*e, j)) && !here[j].0.line.iter().any(|e| on(*e, i))
        };
        let nearest = |x: usize| (0..loose.len()).filter(|&y| loose[y].0 != loose[x].0 && a_corner(&loose[x], &loose[y])).min_by(|&y, &z| geom::dist(loose[x].1, loose[y].1).total_cmp(&geom::dist(loose[x].1, loose[z].1)));
        let pairs: Vec<(usize, usize)> = (0..loose.len()).filter_map(|x| nearest(x).filter(|&y| x < y && nearest(y) == Some(x)).map(|y| (x, y))).collect();
        if pairs.is_empty() {
            continue;
        }
        // The house with each of them closed: a passage between two partitions is indoors, and no corner of it.
        let mut shut: Vec<walls::PlanWall> = here.iter().map(|w| w.1.clone()).collect();
        let mut bounding: Vec<usize> = (0..here.len()).filter(|&i| here[i].2).collect();
        for (x, y) in &pairs {
            bounding.push(shut.len());
            let v = |p: P2| V(p[0], p[1]);
            shut.push(walls::PlanWall { start: v(loose[*x].1), end: v(loose[*y].1), ext: 0.0, int: 0.0, base: f64::MIN, top: f64::MAX, join: false });
        }
        let house = enclosed_of(&shut, &bounding, &[]);
        indoors.extend(here.iter().filter(|w| house.wall_is_inside(w.0.line[0], w.0.line[1])).map(|w| w.0.path.clone()));
        for (x, y) in pairs {
            let ((i, p), (j, q)) = (loose[x], loose[y]);
            if [i, j].iter().any(|&w| indoors.contains(&here[w].0.path)) {
                continue;
            }
            let (one, other) = (here[i].0, here[j].0);
            out.push((format!("{} {} open", one.path, other.path), format!("the corner of {} is open, {} apart", together(tree, level, &[&one.path, &other.path]), units::length_said(geom::dist(p, q)))));
        }
    }
    (out, indoors)
}
