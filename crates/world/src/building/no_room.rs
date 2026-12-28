//! What the walls and the room lines of a level close all round that no room is in (contract 538E, call 538). Ours (BIMCraft's
//! source was not at hand to look in). The spaces are the rooms' own (`rooms::Plan`), found among the
//! same walls at the same height, so that the rooms and these come to the clear area together.

use super::*;
use crate::skeleton::P2 as V;

/// A space a level's walls and room lines close all round, at the faces of the walls, that no room of the level is in.
#[derive(Clone, Debug, PartialEq)]
pub struct NoRoom {
    /// The level it is on, by path.
    pub storey: String,
    /// The ground in it, in SF.
    pub area: f64,
    /// A place in it, for a room to be put there.
    pub at: P2,
    /// The walls and the room lines round it, by path, in the order they were drawn.
    pub round: Vec<String>,
}

/// What is smaller is the gap between two walls and not a space, in SF.
const LEAST_SF: f64 = 1.0;

/// Every such space of every level that has a room, level by level. A level with no room drawn is not asked for them.
pub fn in_no_room(job: &mut Job) -> Vec<NoRoom> {
    let tree = Tree::of(&mut job.world);
    let mut out = Vec::new();
    room_measures(&mut job.world, &tree, &mut HashMap::new(), &mut HashMap::new(), &mut HashMap::new(), Some(&mut out));
    out
}

/// Those of one level: of its walls (`walls`, each with its path, of which those at `bounding` bound its rooms), its room lines and its
/// rooms' points.
pub(super) fn left_over(storey: &str, walls: &[(&str, &walls::PlanWall)], bounding: &[usize], lines: &[(&str, (V, V))], points: &[V], tol: f64) -> Vec<NoRoom> {
    let plan_walls: Vec<walls::PlanWall> = walls.iter().map(|w| w.1.clone()).collect();
    let room_lines: Vec<(V, V)> = lines.iter().map(|l| l.1).collect();
    let plan = rooms::Plan::of_walls(&plan_walls, bounding, &room_lines, rooms::RoomArea::Finish, tol);
    let mut out = Vec::new();
    for (space, at) in plan.spaces(tol) {
        if space.area() < LEAST_SF || points.iter().any(|p| plan.space_at(*p, tol).is_some_and(|its| its.outer == space.outer)) {
            continue;
        }
        let mids: Vec<V> = std::iter::once(&space.outer).chain(&space.holes).flat_map(|ring| ring.iter().zip(ring.iter().cycle().skip(1)).map(|(a, b)| (*a + *b) * 0.5)).collect();
        let along = |a: V, b: V| mids.iter().any(|m| on_line(*m, a, b, tol));
        let mut round: Vec<String> = bounding
            .iter()
            .filter(|&&i| {
                let ring = walls::outline(&plan_walls, i, tol);
                ring.iter().zip(ring.iter().cycle().skip(1)).any(|(a, b)| along(*a, *b))
            })
            .map(|&i| walls[i].0.to_string())
            .collect();
        round.extend(lines.iter().filter(|l| along(l.1.0, l.1.1)).map(|l| l.0.to_string()));
        out.push(NoRoom { storey: storey.to_string(), area: space.area(), at: [at.0, at.1], round });
    }
    out
}

/// One as it is said: "L1: 40.22 SF at 4,3.25 is in no room (inside wall 1, wall 4 and room line 1): add a room there".
pub(crate) fn in_no_room_said(job: &mut Job, space: &NoRoom) -> String {
    let mut name = |path: &String| job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| path.clone());
    let level = name(&space.storey);
    let round: Vec<String> = space.round.iter().map(&mut name).collect();
    let near = |x: f64| view::num((x * 100.0).round() / 100.0);
    format!("{level}: {} SF at {},{} is in no room (inside {}): add a room there", view::figure(space.area, 2), near(space.at[0]), near(space.at[1]), view::listed(&round))
}
