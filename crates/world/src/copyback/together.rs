//! Walls that end on walls, before a copy's changes are made and after (contract 544T point 3): one left past the wall it ended
//! on, or short of it, is named. Ours; what ends on what is read as `walls::arms` reads it, off each wall's own body on the plan.

use super::*;
use crate::building::walls::{stacked, PlanWall};
use crate::building::{plan_wall, Tree};
use crate::check::FIT_TOLERANCE_FT as TOL;
use crate::skeleton::P2 as V;

struct Stands {
    path: String,
    name: String,
    level: Option<String>,
    wall: PlanWall,
}

/// The walls of a job that stand, and which end of which is on which.
pub(super) struct Ends {
    walls: Vec<Stands>,
    /// A wall, whether it is its far end, and the wall that end is on, by path.
    on: Vec<(String, bool, String)>,
}

/// Whether a place on the plan is in the body of a wall, its two ends counted.
fn in_body(p: V, o: &PlanWall) -> bool {
    let u = (o.end - o.start).unit();
    let (s, across) = ((p - o.start).dot(u), (p - o.start).dot(u.perp()));
    let half = (o.ext - o.int) / 2.0;
    (-half - TOL..=o.start.dist(o.end) + half + TOL).contains(&s) && (o.int - TOL..=o.ext + TOL).contains(&across)
}

fn square(a: &PlanWall, b: &PlanWall) -> f64 {
    (a.end - a.start).unit().cross((b.end - b.start).unit())
}

fn end_of(w: &PlanWall, far: bool) -> V {
    if far { w.end } else { w.start }
}

impl Ends {
    pub(super) fn of(job: &mut Job) -> Ends {
        let tree = Tree::of(&mut job.world);
        let gone = crate::components::demolished(&mut job.world);
        let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
        let mut walls: Vec<Stands> = q
            .iter(&job.world)
            .filter(|(n, k, _)| **k == Kind::Wall && !gone.contains(&n.path))
            .filter_map(|(n, _, w)| Some(Stands { path: n.path.clone(), name: n.name.clone(), level: tree.storey_of(&n.path).map(str::to_string), wall: plan_wall(&tree, &n.path, w).ok()?.0 }))
            .collect();
        walls.sort_by(|a, b| a.path.cmp(&b.path));
        let mut on = Vec::new();
        for w in walls.iter().filter(|w| w.wall.join) {
            for o in walls.iter().filter(|o| o.path != w.path && o.level == w.level && o.wall.join && stacked(&w.wall, &o.wall) && square(&w.wall, &o.wall).abs() > 0.05) {
                on.extend([false, true].into_iter().filter(|far| in_body(end_of(&w.wall, *far), &o.wall)).map(|far| (w.path.clone(), far, o.path.clone())));
            }
        }
        Ends { walls, on }
    }
    fn wall(&self, path: &str) -> Option<&Stands> {
        self.walls.iter().find(|w| w.path == path)
    }
    /// Each wall that ended on another in this job and does not in `now`; and of a wall that came with the copy, one that did in
    /// the copy (`theirs`, by the job's paths in `paths`).
    pub(super) fn left_off(&self, now: &Ends, theirs: &Ends, paths: &HashMap<String, String>) -> Vec<String> {
        let came = |p: &String| self.wall(p).is_none();
        let copys = theirs.on.iter().filter_map(|(w, far, o)| Some((paths.get(w)?.clone(), *far, paths.get(o)?.clone()))).filter(|(w, _, o)| came(w) || came(o));
        let mut said: Vec<String> = Vec::new();
        let mut told: HashSet<(String, String)> = HashSet::new();
        for (w, far, o) in self.on.iter().cloned().chain(copys) {
            let (Some(a), Some(b)) = (now.wall(&w), now.wall(&o)) else { continue };
            let end = end_of(&a.wall, far);
            if in_body(end, &b.wall) || told.contains(&(o.clone(), w.clone())) || !told.insert((w, o)) {
                continue;
            }
            let how = match past(&a.wall, far, &b.wall) {
                Some(x) if x > 0.0 => format!("runs {} past", units::length_said(x)),
                Some(x) => format!("stops {} short of", units::length_said(-x)),
                None => "no longer meets".into(),
            };
            said.push(format!("{} ({}) {how} {} ({}), which it ended on", a.name, a.path, b.name, b.path));
        }
        said
    }
}

/// How far a wall's end is past the line of the wall it ended on, less than nothing where it stops short; None where the two would
/// not meet however long it were, or it is past that wall altogether.
fn past(w: &PlanWall, far: bool, o: &PlanWall) -> Option<f64> {
    let end = end_of(w, far);
    let back = (end_of(w, !far) - end).unit();
    let along = (o.end - o.start).unit();
    let den = back.cross(along);
    if den.abs() < 0.05 {
        return None;
    }
    let mid = o.start + along.perp() * ((o.ext + o.int) / 2.0);
    let x = (mid - end).cross(along) / den;
    (x < w.start.dist(w.end) && in_body(end + back * x, o)).then_some(x)
}
