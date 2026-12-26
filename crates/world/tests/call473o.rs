//! The job's counts are the job's (call 473 point 5, contract 473O). Every figure made up.

use buildos_world::{editing as ed, starter, view, Job, Status};

const ASSUMED: ed::Entered<'static> = ed::Entered { status: Status::Assumed, source: "made-up sketch" };

fn counts(job: &mut Job) -> view::Tallies {
    let elements = view::elements(job);
    view::tallies(job, &elements)
}

/// A new job as the window starts one: the starter's assemblies and the materials they are made of, nothing drawn. Nothing of
/// it is the job's yet; a wall brings its level, its type and itself, and nothing else of the tables.
#[test]
fn a_new_job_counts_what_it_holds_and_not_the_price_list() {
    let mut job = Job::new("Counts (not a real job)", "test", "test");
    starter::start(&mut job).unwrap();
    let new = counts(&mut job);
    assert_eq!(new.building, (0, 0, 0), "nothing is drawn");
    assert!(new.chest.2 > 0, "the price list's prices are the tables'");

    // A level (elevation, height) and a type nothing is drawn of yet.
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", ASSUMED).unwrap();
    let wt = ed::wall_type(&mut job, "Wall 6 in", "6 in", ASSUMED).unwrap();
    let typed = counts(&mut job);
    assert_eq!(typed.building, (0, 2, 0));
    assert_eq!(typed.chest, (new.chest.0, new.chest.1 + 1, new.chest.2));

    // One wall of it: the type's thickness is now the job's, with the wall's own 8 Assumed and 1 Known, and the seven figures on its faces (call 464).
    ed::walls(&mut job, &level, &wt, &[[0.0, 0.0], [20.0, 0.0]], false, ed::Top::Height("8 ft"), ASSUMED).unwrap();
    let drawn = counts(&mut job);
    assert_eq!(drawn.building, (1, 18, 0));
    assert_eq!(drawn.chest, new.chest);
    let elements = view::elements(&mut job);
    assert_eq!(drawn.total(), view::tally(&elements), "the two make the whole count");
}
