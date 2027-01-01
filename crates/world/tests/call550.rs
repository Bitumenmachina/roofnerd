//! Call 550 (contract 543V ruling 1): every dollar the estimate marks in doubt is on a row of the list to verify. The figures are
//! `demos/listwhole.md`'s, worked by hand on the made-up whole house.

use std::collections::BTreeSet;

use buildos_world::value::Status;
use buildos_world::{sample, view, vif, Job};

/// The priced lines the estimate marks for their thing alone (quantity and dollars Known, the thing not), and those of them on no row
/// of the list. A line at an Assumed price is not one: no tape makes it surer (call 83).
fn by_their_thing_and_left(job: &mut Job) -> (usize, Vec<(String, String)>) {
    job.derive();
    let estimate = view::estimate(job);
    let list = vif::vif(job);
    let on_rows: BTreeSet<(String, String)> = list.questions.iter().flat_map(|q| q.on_lines.iter().map(|l| (l.path.clone(), l.line.clone()))).collect();
    let by_thing = |l: &&view::SheetLine| l.in_the_price() && l.amount.value.is_some() && l.priced.status == Status::Known && l.unit_cost.as_ref().is_none_or(|u| u.status == Status::Known) && l.thing != Status::Known;
    let marked: Vec<(String, String)> = estimate.lines.iter().filter(by_thing).map(|l| (l.path.clone(), l.description.clone())).collect();
    let left = marked.iter().filter(|l| !on_rows.contains(l)).cloned().collect();
    (marked.len(), left)
}

#[test]
fn every_line_marked_for_its_thing_on_the_whole_house_is_on_a_row() {
    let (marked, left) = by_their_thing_and_left(&mut sample::house_priced());
    assert!(marked >= 39, "the ducts' and the cable's 39 lines, with others: {marked}");
    assert_eq!(left, Vec::<(String, String)>::new());
}

#[test]
fn every_line_marked_for_its_thing_on_the_assembled_house_is_on_a_row() {
    let (_, left) = by_their_thing_and_left(&mut sample::house_assembled());
    assert_eq!(left, Vec::<(String, String)>::new());
}

/// Call 83 stands: a base by a Known 40 LF at an Assumed $5.00 on a wall whose height is as traced does not ride on the height. At a
/// Known $5.00 its only doubt is the wall, and it does: $200.00.
#[test]
fn a_line_at_an_assumed_price_still_rides_on_no_measurement() {
    use buildos_world::components::Class;
    use buildos_world::editing::{self as ed, Entered, Reading, Top};
    let known = Entered { status: Status::Known, source: "made-up plan" };
    let traced = Entered { status: Status::Assumed, source: "scaled off a made-up plan" };
    for (price, rides) in [(Status::Assumed, None), (Status::Known, Some(200.00))] {
        let mut job = Job::new("What rides on a thing (not a real job)", "test", "test");
        let ground = ed::storey(&mut job, "ground", "0 ft", "9 ft", known).unwrap();
        let of = ed::wall_type(&mut job, "wall 6 in", "6 in", known).unwrap();
        let wall = ed::walls(&mut job, &ground, &of, &[[0.0, 0.0], [40.0, 0.0]], false, Top::Height("9 ft"), traced).unwrap().remove(0);
        ed::measure(&mut job, &wall, "wall line", Reading::Same, None, "JM on site").unwrap();
        ed::measure(&mut job, &wall, "type", Reading::Same, None, "JM on site").unwrap();
        job.add_line(&wall, "Base, along the wall", "plan_length", Some(Class::Material), false).unwrap();
        job.set_on_line(&wall, "unit_cost", Some("Base, along the wall"), Some("$5.00/LF"), price, "made-up").unwrap();
        job.derive();
        assert_eq!(vif::vif(&mut job).riding, rides, "at a price that is {price:?}");
    }
}

/// 90 items, $26,766.89 + $3,779.31 = $30,546.20 on 80 + 36 = 116 lines; and the six types' rows, each the sum of its things' lines.
/// Call 564 took eight doors' casing off their hands' rows, 8 x $120.00: $29,586.20 on 108 lines.
#[test]
fn the_whole_house_list_is_its_old_total_and_the_lines_that_were_left_off() {
    let mut job = sample::house_priced();
    job.derive();
    let list = vif::vif(&mut job);
    assert_eq!((list.questions.len(), list.riding, list.riding_lines), (90, Some(29_586.20), 108));
    let row = |name: &str| list.questions.iter().find(|q| q.name == name).map(|q| (q.dollars, q.lines)).expect(name);
    assert_eq!(row("Duct 6 in round, assumed"), (Some(1_501.20), 13));
    assert_eq!(row("Duct 12 in × 8 in, assumed"), (Some(1_043.10), 3));
    assert_eq!(row("Duct 16 in × 8 in, assumed"), (Some(511.20), 3));
    assert_eq!(row("Duct 20 in × 10 in, assumed"), (Some(399.55), 3));
    assert_eq!(row("Cable 0.4 in round, assumed"), (Some(389.85), 16));
    assert_eq!(row("Duct 14 in × 8 in, assumed"), (Some(342.00), 1));
}
