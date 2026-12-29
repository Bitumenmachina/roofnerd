//! What a thing is called where another has its name (contract 542H point 7): its level with it, and its room, or the wall it is in, where
//! that is still not enough. "west window, first floor, living room". One arithmetic, for the owner's page and the builder's replies.

use crate::building::{placements, room_outlines, Shape};
use crate::components::P2;
use crate::components::Node;
use crate::{Job, Kind};
use std::collections::{BTreeMap, HashMap};

/// Whether it is a thing on the house, and not what others go by.
fn is_a_thing(kind: Kind) -> bool {
    !matches!(kind, Kind::Job | Kind::Type | Kind::System | Kind::Material | Kind::Condition | Kind::Storey | Kind::Drawing | Kind::RoomLine | Kind::Prior | Kind::Bid)
}

/// The rooms at each side of every door, window and opening, and the room each thing set down stands in, by path.
fn rooms_at(job: &mut Job) -> HashMap<String, String> {
    let outlines = room_outlines(job);
    let named = |path: &str| job.world.iter_entities().find_map(|e| e.get::<Node>().filter(|n| n.path == path).map(|n| (n.name.clone(), n.parent.clone())));
    let rooms: BTreeMap<String, (String, Option<String>, Vec<P2>)> = outlines.into_iter().filter_map(|(path, ring)| named(&path).map(|(name, on)| (path, (name, on, ring)))).collect();
    let at = |storey: &Option<String>, points: &[P2]| -> Option<String> {
        let mut its: Vec<&str> = rooms.values().filter(|r| r.1 == *storey && points.iter().any(|p| crate::vif::inside(&r.2, *p))).map(|r| r.0.as_str()).collect();
        its.dedup();
        (!its.is_empty()).then(|| super::listed(&its))
    };
    let mut out = HashMap::new();
    for p in placements(job).0 {
        match &p.shape {
            Shape::Wall { a, b, thickness, holes, .. } => {
                let long = (b[0] - a[0]).hypot(b[1] - a[1]);
                if long <= 0.0 {
                    continue;
                }
                let along = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
                for (path, _, [from, to, _, _]) in holes {
                    // Half a foot in from each face, at the middle of it.
                    let (mid, off) = ((from + to) / 2.0, thickness / 2.0 + 0.5);
                    let side = |s: f64| [a[0] + along[0] * mid - along[1] * off * s, a[1] + along[1] * mid + along[0] * off * s];
                    out.extend(at(&p.storey, &[side(1.0), side(-1.0)]).map(|r| (path.clone(), r)));
                }
            }
            Shape::Box { at: [x, y, _], .. } => out.extend(at(&p.storey, &[[*x, *y]]).map(|r| (p.path.clone(), r))),
            _ => {}
        }
    }
    out
}

/// What each thing on the house is called, by path: its own name where no other has it, and else told apart.
pub fn names_apart(job: &mut Job) -> HashMap<String, String> {
    let nodes: Vec<(Node, Kind)> = job.order.iter().filter_map(|&e| Some((job.world.get::<Node>(e)?.clone(), *job.world.get::<Kind>(e)?))).collect();
    let by_path: HashMap<&str, usize> = nodes.iter().enumerate().map(|(i, n)| (n.0.path.as_str(), i)).collect();
    let over = |n: &Node| n.parent.as_deref().and_then(|p| by_path.get(p)).map(|&i| &nodes[i]);
    let level = |n: &Node| std::iter::successors(over(n), |x| over(&x.0)).find(|x| x.1 == Kind::Storey).map(|x| x.0.name.clone());
    let wall = |n: &Node| over(n).filter(|x| x.1 == Kind::Wall).map(|x| x.0.name.clone());
    let mut groups: BTreeMap<String, Vec<&Node>> = BTreeMap::new();
    for (n, _) in nodes.iter().filter(|n| is_a_thing(n.1)) {
        groups.entry(n.name.trim().to_lowercase()).or_default().push(n);
    }
    let mut rooms: Option<HashMap<String, String>> = None;
    let mut out = HashMap::new();
    for all in groups.into_values() {
        if let [one] = all.as_slice() {
            out.insert(one.path.clone(), one.name.clone());
            continue;
        }
        let with = |more: &dyn Fn(&Node) -> Vec<Option<String>>| -> Vec<String> { all.iter().map(|n| std::iter::once(n.name.clone()).chain(more(n).into_iter().flatten()).collect::<Vec<_>>().join(", ")).collect() };
        let alone = |said: &[String], i: usize| said.iter().filter(|s| **s == said[i]).count() == 1;
        let on_level = with(&|n| vec![level(n)]);
        let mut tries = vec![on_level.clone()];
        if (0..all.len()).any(|i| !alone(&on_level, i)) {
            let rooms = rooms.get_or_insert_with(|| rooms_at(job));
            let room = |n: &Node| rooms.get(&n.path).cloned();
            tries.push(with(&|n| vec![level(n), room(n)]));
            tries.push(with(&|n| vec![level(n), wall(n)]));
            tries.push(with(&|n| vec![level(n), room(n), wall(n)]));
        }
        for (i, n) in all.iter().enumerate() {
            // The first that no other goes by. Two that nothing tells apart are counted, in the job's order.
            let said = tries.iter().find(|t| alone(t, i)).map(|t| t[i].clone()).unwrap_or_else(|| {
                let last = &tries[tries.len() - 1];
                let its = last.iter().filter(|s| **s == last[i]).count();
                format!("{}, {} of {its}", last[i], last[..=i].iter().filter(|s| **s == last[i]).count())
            });
            out.insert(n.path.clone(), said);
        }
    }
    out
}
