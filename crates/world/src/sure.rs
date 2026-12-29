//! How sure a line is, and how sure the thing it is on (DECISIONS.md call 482 point 1). The one rule: a line is no surer
//! than the worst of its quantity, its price and its thing; a thing is no surer than the worst of where it is and what
//! size it is. Every printing of a line reads it here: the estimate, its CSV and its workbook, the lenses, the pages.
//! It is worked out from what the job says and is never kept in the job.

use std::collections::{HashMap, HashSet};

use bevy_ecs::prelude::{Or, With, Without};

use crate::value::Status;
use crate::{view, Job, Kind};

/// How sure a line is: the worst of its quantity's, its price's and its thing's. `price` is None on a sheet that shows no
/// price of ours (the yard's list, the bid request): what it asks for is no less sure for a price it does not say.
pub fn line_sure(quantity: Status, price: Option<Status>, thing: Status) -> Status {
    quantity.max(price.unwrap_or(Status::Known)).max(thing)
}

/// How sure a sum of dollars is that has a figure, from the worst of what is in it: Assumed at worst. Unknown is a sum
/// with no figure, as one that leaves a line out is Assumed and not Unknown.
pub(crate) fn sum_sure(worst: Status) -> Status {
    worst.min(Status::Assumed)
}

/// What the builder worked out or typed of a thing's size, and what it was placed by, by the words `view::elements` lists
/// it under. Everything else a thing lists is its price, or says nothing of where it is and how big.
const SIZES: [&str; 9] = ["what it is", "type", "pitch", "plan length", "true length", "height", "plan area", "floor area", "surface area"];
const PLACED_BY: [&str; 12] = ["type", "center, along the wall", "sill", "a point inside it", "outline", "footprint", "boundary", "eave line", "eave height", "pitch", "line ends", "height"];

/// How sure each thing drawn is, by its path: what the architect's page marks it, and what no line on it is surer than
/// (calls 469 and 482). As the window colours it: the worst of what its shape is drawn from, its place and its size. A
/// thing with no shape of its own there (a door, a room, a roof's plane) is the worst of what it was placed by and what
/// it measures; a door's, a window's and an opening's size is its type's. One with none of these is Unknown. The job, a
/// level, a system and an item have none here: no thing is drawn.
pub(crate) fn things_sure(job: &mut Job, elements: &[view::ElementRows]) -> HashMap<String, Status> {
    let drawn = drawn_sure(job);
    elements
        .iter()
        .filter(|e| is_drawn(e.kind) && !job.find(&e.path).is_some_and(|at| job.world.get::<crate::Item>(at).is_some()))
        .map(|e| (e.path.clone(), drawn.get(&e.path).copied().unwrap_or_else(|| listed_sure(e))))
        .collect()
}

/// The same of the things the estimate has something on, and no other: what the estimate reads each time it is worked.
pub(crate) fn priced_things_sure(job: &mut Job) -> HashMap<String, Status> {
    let priced: HashSet<String> = {
        let mut q = job.world.query_filtered::<(&crate::components::Node, &Kind), (Or<(With<crate::Cost>, With<crate::components::Allowance>)>, Without<crate::Item>)>();
        q.iter(&job.world).filter(|(_, k)| is_drawn(**k)).map(|(n, _)| n.path.clone()).collect()
    };
    if priced.is_empty() {
        return HashMap::new();
    }
    let mut sure = drawn_sure(job);
    sure.retain(|path, _| priced.contains(path));
    let rest: HashSet<String> = priced.into_iter().filter(|p| !sure.contains_key(p)).collect();
    if !rest.is_empty() {
        sure.extend(view::elements_at(job, Some(&rest)).iter().map(|e| (e.path.clone(), listed_sure(e))));
    }
    sure
}

/// Whether a kind is a thing drawn: the job, a level, a system, a type and what is in the tables are not.
fn is_drawn(k: Kind) -> bool {
    !matches!(k, Kind::Job | Kind::Storey | Kind::System | Kind::Type | Kind::Condition | Kind::Material | Kind::Drawing | Kind::Prior | Kind::Bid | Kind::RoomLine)
}

/// How sure what has a shape is, and each opening in a wall.
pub(crate) fn drawn_sure(job: &mut Job) -> HashMap<String, Status> {
    let mut sure = crate::building::openings_sure(job);
    sure.extend(crate::building::placements(job).0.into_iter().map(|p| (p.path, p.status)));
    sure
}

/// How sure a thing with no shape of its own is, by what it lists.
fn listed_sure(e: &view::ElementRows) -> Status {
    e.rows.iter().filter(|r| PLACED_BY.contains(&r.label.as_str()) || SIZES.contains(&r.label.as_str())).map(|r| r.status).max().unwrap_or(Status::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Status::{Assumed, Known, Unknown};

    #[test]
    fn a_line_is_the_worst_of_its_quantity_its_price_and_its_thing() {
        assert_eq!(line_sure(Known, Some(Known), Known), Known);
        for (q, p, t) in [(Assumed, Known, Known), (Known, Assumed, Known), (Known, Known, Assumed)] {
            assert_eq!(line_sure(q, Some(p), t), Assumed);
        }
        assert_eq!(line_sure(Assumed, Some(Known), Unknown), Unknown);
        // A sheet that shows no price of ours.
        assert_eq!(line_sure(Known, None, Known), Known);
        assert_eq!(line_sure(Known, None, Assumed), Assumed);
    }

    #[test]
    fn a_sum_with_a_figure_is_assumed_at_worst() {
        assert_eq!([Known, Assumed, Unknown].map(sum_sure), [Known, Assumed, Assumed]);
    }
}
