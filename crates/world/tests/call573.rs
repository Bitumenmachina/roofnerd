//! Call 573: a run's size seen to be as drawn is checked on that run alone, and a window is told what a reading did to the clashes
//! without the price's line. Every name and figure is made up.

use buildos_world::editing::{run_size_now, run_size_same};
use buildos_world::value::Status;
use buildos_world::{fieldsheet, sample, vif, Job, Node};

const JM: &str = "checked on site: JM";

fn house() -> Job {
    let mut job = sample::house_priced();
    job.derive();
    job
}

fn path_of(job: &mut Job, name: &str) -> String {
    let mut q = job.world.query::<&Node>();
    q.iter(&job.world).find(|n| n.name == name).map(|n| n.path.clone()).unwrap_or_else(|| panic!("no {name}"))
}

#[test]
fn a_duct_seen_to_be_as_drawn_is_known_alone() {
    let mut job = house();
    let (one, other) = (path_of(&mut job, "return riser, piece 1 of 2"), path_of(&mut job, "first-floor return"));
    let done = run_size_same(&mut job, &one, JM).unwrap();
    assert_eq!(done.said, "return riser, piece 1 of 2: size is 20 in × 10 in, found as drawn");
    assert!(done.also.iter().any(|l| l.starts_with("it is duct 20 in × 10 in now, a type of its own")), "{:?}", done.also);
    assert!(done.also.iter().any(|l| l.starts_with("2 ducts stay Duct 20 in × 10 in, assumed, as they were")), "{:?}", done.also);
    assert!(!done.also.iter().any(|l| l.contains("still to measure") || l.contains("of this type and")), "{:?}", done.also);
    assert_eq!(run_size_now(&job, &one).map(|s| s.1), Some(Status::Known));
    assert_eq!(run_size_now(&job, &other).map(|s| s.1), Some(Status::Assumed));
    // The others are still asked; the one read is not.
    let list = vif::vif(&mut job);
    assert!(list.questions.iter().any(|q| q.name == "Duct 20 in × 10 in, assumed"), "the type is still asked");
    assert!(!list.questions.iter().any(|q| q.name == "duct 20 in × 10 in"), "the one checked is not");
}

#[test]
fn a_round_run_is_checked_by_its_diameter_and_a_wall_is_refused() {
    let mut job = house();
    let stack = path_of(&mut job, "soil stack");
    let done = run_size_same(&mut job, &stack, JM).unwrap();
    assert!(done.said.starts_with("soil stack: size is ") && done.said.ends_with(", found as drawn"), "{}", done.said);
    assert_eq!(run_size_now(&job, &stack).map(|s| s.1), Some(Status::Known));
    let wall = path_of(&mut job, "south wall");
    let before = buildos_world::file::save(&mut job);
    let why = run_size_same(&mut job, &wall, JM).unwrap_err();
    assert!(why.contains("a size is checked on one of those"), "{why}");
    assert_eq!(buildos_world::file::save(&mut job), before);
}

#[test]
fn the_clashes_a_reading_moved_are_said_without_the_price() {
    let mut job = house();
    let one = path_of(&mut job, "return riser, piece 1 of 2");
    let before = fieldsheet::Before::of(&mut job);
    run_size_same(&mut job, &one, JM).unwrap();
    let said = before.clashes_did_on(&mut job, &one);
    assert!(said.iter().any(|l| l.starts_with("clash confirmed, now a finding: north wall and return riser, piece 1 of 2")), "{said:?}");
    assert!(!said.iter().any(|l| l.contains("the price")), "{said:?}");
}
