//! A house whose outside walls do not close (contract 538E, call 538): which of its walls are partitions all the same, and where taking a
//! wall out opened it. Ours. What is out of doors is worked from what the walls enclose (`faces`), and with an outside wall gone the
//! open part encloses nothing: its partitions then read as outside walls. Here the house is closed again across its free ends, on a
//! copy and only to ask the question: a wall that is indoors then, and that ends on the side of an outside wall or of another such
//! wall, is a partition.

use super::*;
use crate::skeleton::P2 as V;

/// More free ends than this and the walls are no house with an opening in it: they are being drawn, and nothing is said of them.
const MOST_FREE_ENDS: usize = 12;

struct Drawn {
    path: String,
    of: Option<String>,
    wall: walls::PlanWall,
    bounds: bool,
    outside: bool,
}

/// The partitions of every level that read as outside walls because the house is open, by path. Only a wall of a type that no wall round
/// the house is of, and no thicker than the thinnest of those: where the two are of one type the drawing does not tell them apart.
pub(crate) fn partitions_of_an_open_house(job: &mut Job) -> HashSet<String> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let tree = Tree::of(&mut job.world);
    let gone = crate::components::demolished(&mut job.world);
    let mut by_level: BTreeMap<String, Vec<Drawn>> = BTreeMap::new();
    let mut q = job.world.query::<(&Node, &Kind, &Wall, Option<&OutsideWall>)>();
    for (n, _, w, outside) in q.iter(&job.world).filter(|(n, k, ..)| **k == Kind::Wall && !gone.contains(&n.path)) {
        let (Some(level), Ok((wall, ..))) = (tree.storey_of(&n.path), plan_wall(&tree, &n.path, w)) else { continue };
        by_level.entry(level.to_string()).or_default().push(Drawn { path: n.path.clone(), of: w.type_name.value.clone(), wall, bounds: w.room_bounding, outside: outside.is_some() });
    }
    let mut out = HashSet::new();
    for mut here in by_level.into_values() {
        if here.iter().filter(|w| w.outside).map(|w| &w.of).collect::<HashSet<_>>().len() < 2 {
            continue;
        }
        here.sort_by_key(|w| path_number(&w.path));
        let thick = |w: &Drawn| (w.wall.ext - w.wall.int).abs();
        // Does this place lie on the body of that wall?
        let on = |p: V, w: &Drawn, near: f64| geom::point_to_segment([p.0, p.1], [w.wall.start.0, w.wall.start.1], [w.wall.end.0, w.wall.end.1]) <= near + tol;
        let reach = |a: &Drawn, b: &Drawn| (thick(a) + thick(b)) / 2.0;
        let free: Vec<V> = here.iter().enumerate().filter(|(_, w)| w.bounds).flat_map(|(i, w)| [w.wall.start, w.wall.end].into_iter().map(move |p| (i, p))).filter(|(i, p)| !here.iter().enumerate().any(|(k, o)| k != *i && on(*p, o, reach(&here[*i], o)))).map(|(_, p)| p).collect();
        if free.len() < 2 || free.len() > MOST_FREE_ENDS {
            continue;
        }
        let mut placed: Vec<walls::PlanWall> = here.iter().map(|w| w.wall.clone()).collect();
        let mut bounding: Vec<usize> = (0..here.len()).filter(|&i| here[i].bounds).collect();
        for (i, a) in free.iter().enumerate() {
            for b in free[i + 1..].iter().filter(|b| a.dist(**b) > tol) {
                bounding.push(placed.len());
                placed.push(walls::PlanWall { start: *a, end: *b, ext: 0.0, int: 0.0, base: f64::MIN, top: f64::MAX, join: false });
            }
        }
        let closed = enclosed_of(&placed, &bounding, &[]);
        let indoors: Vec<bool> = here.iter().map(|w| w.outside && closed.wall_is_inside([w.wall.start.0, w.wall.start.1], [w.wall.end.0, w.wall.end.1])).collect();
        // From a wall that ends on the side of an outside wall, away from that wall's own ends, to every wall that meets one of those.
        let on_the_side = |i: usize, k: usize| {
            [here[i].wall.start, here[i].wall.end].into_iter().any(|p| on(p, &here[k], reach(&here[i], &here[k])) && [here[k].wall.start, here[k].wall.end].iter().all(|e| e.dist(p) > reach(&here[i], &here[k]) + tol))
        };
        let meets = |i: usize, k: usize| [(i, k), (k, i)].into_iter().any(|(x, y)| [here[x].wall.start, here[x].wall.end].into_iter().any(|p| on(p, &here[y], reach(&here[x], &here[y]))));
        let mut set: Vec<usize> = (0..here.len()).filter(|&i| indoors[i] && (0..here.len()).any(|k| k != i && here[k].outside && !indoors[k] && on_the_side(i, k))).collect();
        let mut at = 0;
        while at < set.len() {
            let more: Vec<usize> = (0..here.len()).filter(|&i| indoors[i] && !set.contains(&i) && meets(i, set[at])).collect();
            set.extend(more);
            at += 1;
        }
        let round: Vec<&Drawn> = here.iter().enumerate().filter(|(i, w)| w.outside && !set.contains(i)).map(|(_, w)| w).collect();
        let thinnest = round.iter().map(|w| thick(w)).fold(f64::INFINITY, f64::min);
        out.extend(set.into_iter().map(|i| &here[i]).filter(|w| !round.is_empty() && thick(w) <= thinnest + tol && !round.iter().any(|r| r.of == w.of)).map(|w| w.path.clone()));
    }
    out
}

/// An outside wall before it is taken out: its level, how long it is at its outside face, and the place just indoors of its middle.
pub(crate) struct Closing {
    storey: String,
    name: String,
    length: f64,
    indoors: P2,
}

/// That of a wall that closes the house: out of doors on one side of its middle and indoors on the other. None of any other.
pub(crate) fn closing(job: &mut Job, wall: &str) -> Option<Closing> {
    let tree = Tree::of(&mut job.world);
    let storey = tree.storey_of(wall)?.to_string();
    let [a, b] = job.find(wall).and_then(|e| job.world.get::<Wall>(e))?.line_ft()?;
    let house = enclosed(job, &storey).ok()?;
    let (long, off) = (geom::dist(a, b), 2.0 * house.half + 0.25);
    let side = |by: f64| [(a[0] + b[0]) / 2.0 - (b[1] - a[1]) / long * by, (a[1] + b[1]) / 2.0 + (b[0] - a[0]) / long * by];
    let indoors = match (house.indoors(side(off)), house.indoors(side(-off))) {
        (true, false) => side(off),
        (false, true) => side(-off),
        _ => return None,
    };
    let length = outside_lengths(job).get(wall).copied().unwrap_or(long);
    Some(Closing { storey, name: tree.called(wall).to_string(), length, indoors })
}

impl Closing {
    /// What to say once the wall is gone: "The house is open where wall 2 was, 20 ft: ...". None where the walls still close there.
    pub(crate) fn open_said(&self, job: &mut Job) -> Option<String> {
        let shut = enclosed(job, &self.storey).ok()?.indoors(self.indoors);
        (!shut).then(|| format!("The house is open where {} was, {}: draw the wall that closes it, or its rooms and its floor there have no size", self.name, ft_in_said(self.length)))
    }
}
