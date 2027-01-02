//! Call 569 (contract 543M ruling 5): a clash that still stands after a reading is said. A duct read where it is still overlaps the
//! soil stack; the reply named only what cleared. Every name and figure is made up.

use buildos_world::building::clash::clashes;
use buildos_world::editing::{measure, Reading};
use buildos_world::{fieldsheet, sample, Job, Node, SegmentType};

const JM: &str = "JM, tape";
const STANDS: &str = "clash still stands: first-floor trunk, west, piece 2 of 3 and soil stack, overlap 3 1/2 in";

fn house() -> Job {
    let mut job = sample::house_priced();
    job.derive();
    job
}

/// The piece of the west trunk that is in the soil stack.
fn trunk(job: &mut Job) -> String {
    let found = clashes(job, None).unwrap().found;
    let c = found.iter().find(|c| c.a_name == "first-floor trunk, west, piece 2 of 3" && c.b_name == "soil stack").expect("the sample's trunk is in its soil stack");
    c.a.clone()
}

#[test]
fn a_duct_read_where_it_is_still_clashes_and_is_told_so() {
    let mut job = house();
    let duct = trunk(&mut job);
    let before = fieldsheet::Before::of(&mut job);
    measure(&mut job, &duct, "height above its level", Reading::Same, None, JM).unwrap();
    let said = before.did_on(&mut job, &duct);
    assert!(said.iter().any(|l| l == STANDS), "{said:?}");
    assert_eq!(said.iter().filter(|l| l.starts_with("clash still stands")).count(), 1, "only its own: {said:?}");
}

#[test]
fn a_reading_on_its_type_says_it_of_each_run_of_the_type() {
    let mut job = house();
    let mut q = job.world.query::<(&Node, &SegmentType)>();
    let of = q.iter(&job.world).find(|(n, _)| n.name == "Duct 16 in × 8 in, assumed").map(|(n, _)| n.path.clone()).expect("the trunk's type");
    let before = fieldsheet::Before::of(&mut job);
    measure(&mut job, &of, "depth", Reading::Same, None, JM).unwrap();
    let said = before.did_on(&mut job, &of);
    assert!(said.iter().any(|l| l == STANDS), "{said:?}");
}

#[test]
fn the_sheet_says_it_on_the_row() {
    let mut job = house();
    let mut table = fieldsheet::make(&mut job).table();
    let row = table.iter_mut().find(|r| r.len() > 9 && r[1] == "Duct 16 in × 8 in, assumed" && r[2].contains("its depth")).expect("the type's depth is asked");
    (row[6], row[7], row[8]) = ("same".to_string(), "JM".to_string(), "2026-12-30".to_string());
    let numbers: Vec<usize> = (1..=table.len()).collect();
    let brought = fieldsheet::bring(&mut job, &table, &numbers, "walk.csv", false).unwrap();
    assert_eq!(brought.done.len(), 1);
    assert!(brought.done[0].clashes.iter().any(|l| l == STANDS), "{:?}", brought.done[0].clashes);
}

#[test]
fn a_reading_on_something_else_says_nothing_of_it() {
    let mut job = house();
    let duct = trunk(&mut job);
    let before = fieldsheet::Before::of(&mut job);
    let mut q = job.world.query::<&Node>();
    let level = q.iter(&job.world).find(|n| n.name == "first floor").map(|n| n.path.clone()).expect("a first floor");
    measure(&mut job, &level, "elevation", Reading::Same, None, JM).unwrap();
    let said = before.did_on(&mut job, &level);
    assert!(!said.iter().any(|l| l.starts_with("clash still stands")), "{said:?}");
    let _ = duct;
}
