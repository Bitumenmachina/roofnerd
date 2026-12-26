//! Contract 464M2 (calls 462, 480, 481): a kind carried at once, and the allowances against the lines in one line. The
//! walls are those of `demos/carry.md`, c11 and c12, worked there by hand. Every figure is made up.

use buildos_world::components::Carry;
use buildos_world::editing as ed;
use buildos_world::editing::{Entered, Top};
use buildos_world::export::{self, values, Lens};
use buildos_world::value::Status;
use buildos_world::*;

const MADE_UP: Entered = Entered { status: Status::Known, source: "made-up" };

fn line(job: &mut Job, path: &str, what: &str, class: Option<Class>, price: Option<&str>) {
    job.add_line(path, what, "net_area", class, false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

fn allowance(job: &mut Job, path: &str, rate: &str) {
    job.set(path, "allowance", Some(rate), Status::Known, "made-up").unwrap();
    job.derive();
}

/// Wall 1, 180 SF at $24.00 with Siding at $8.00, 1,440.00; wall 2, 90 SF at $20.00 with Siding at $6.00, 540.00; wall 3,
/// 45 SF at $30.00 with no line; wall 4, 45 SF with Paint at $2.00 and no allowance.
fn walls() -> (Job, Vec<String>) {
    let mut job = Job::new("A kind at once (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let mut wall = |y: f64, long: f64| ed::walls(&mut job, &level, &of, &[[0.0, y], [long, y]], false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0);
    let all = vec![wall(0.0, 20.0), wall(10.0, 10.0), wall(20.0, 5.0), wall(30.0, 5.0)];
    for (path, rate) in all.iter().zip(["24", "20", "30"]) {
        allowance(&mut job, path, rate);
    }
    line(&mut job, &all[0], "Siding", Some(Class::Material), Some("8"));
    line(&mut job, &all[1], "Siding", Some(Class::Material), Some("6"));
    line(&mut job, &all[3], "Paint", Some(Class::Material), Some("2"));
    (job, all)
}

fn cost(job: &mut Job) -> Option<f64> {
    view::estimate(job).job_cost.value
}

fn in_all(job: &mut Job) -> Option<String> {
    view::estimate(job).carried_in_all
}

#[test]
fn a_kind_at_once_is_each_thing_one_at_a_time() {
    let (mut job, all) = walls();
    let was = file::save(&mut job);
    assert_eq!(cost(&mut job), Some(7560.0), "4,320 + 1,800 + 1,350 + 90");
    let (mut one, _) = file::load(&was).unwrap();
    for path in &all[..2] {
        one.set(path, "carry", Some("lines"), Status::Known, "").unwrap();
    }
    one.derive();
    let done = view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap();
    assert_eq!(done.changed, all[..2]);
    assert_eq!(done.said(), "2 walls now carried by their lines; 2 left as they were: wall 3 has no line that is on, 1 with no allowance");
    assert!(file::save(&mut job) == file::save(&mut one), "the saved job is not the same byte for byte");
    assert_eq!(cost(&mut job), Some(3420.0), "1,440 + 540 + 1,350 + 90");
    let again = view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap();
    assert_eq!(again.said(), "no wall changed; 4 left as they were: 2 already so, wall 3 has no line that is on, 1 with no allowance");
    let back = view::carry_kind(&mut job, Kind::Wall, Carry::Allowance).unwrap();
    assert_eq!(back.said(), "2 walls now carried by their allowances; 2 left as they were: 1 already so, 1 with no allowance");
    assert!(file::save(&mut job) == was, "back at the allowances the job is not as it was");
}

#[test]
fn a_kind_is_all_or_none() {
    let (mut job, all) = walls();
    line(&mut job, &all[1], "Trim", Some(Class::Material), None);
    line(&mut job, &all[2], "Stucco", None, Some("11"));
    let was = file::save(&mut job);
    let why = view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap_err();
    assert!(why.starts_with("no wall changed: the lines of 2 walls cannot carry them yet"), "{why}");
    assert!(why.contains("wall 2: \"Trim\" has no price") && why.contains("wall 3: \"Stucco\" has no cost type"), "{why}");
    assert!(file::save(&mut job) == was, "a refusal changed the job");
    // A kind that takes no allowance, and one the job has none of.
    let why = view::carry_kind(&mut job, Kind::Door, Carry::Lines).unwrap_err();
    assert_eq!(why, "a door takes no allowance: in this job walls do");
    assert_eq!(view::carry_kind(&mut job, Kind::Floor, Carry::Lines).unwrap_err(), "this job has no floor");
}

#[test]
fn the_differences_are_in_one_line_everywhere() {
    let (mut job, all) = walls();
    assert_eq!(in_all(&mut job), None, "nothing is carried by its lines");
    view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap();
    let said = "carried by lines, in all: allowances $6,120.00, in no total; lines $1,980.00; $4,140.00 under";
    assert_eq!(in_all(&mut job).as_deref(), Some(said));
    for (what, sheets) in [("the workbook", export::estimate_out(&mut job, true)), ("the PM's", export::lens_out(&mut job, Lens::Pm))] {
        let times = values(&sheets).into_iter().flatten().filter(|cell| cell == said).count();
        assert_eq!(times, 1, "{what}");
    }
    // 180.00 + 90.00 = 270.00 against 1,980.00; then to the dollar what the lines come to: 180 x 8 and 90 x 6.
    allowance(&mut job, &all[0], "1");
    allowance(&mut job, &all[1], "1");
    assert_eq!(in_all(&mut job).as_deref(), Some("carried by lines, in all: allowances $270.00, in no total; lines $1,980.00; $1,710.00 over"));
    allowance(&mut job, &all[0], "8");
    allowance(&mut job, &all[1], "6");
    assert_eq!(in_all(&mut job).as_deref(), Some("carried by lines, in all: allowances $1,980.00, in no total; lines $1,980.00; the same"));
}

#[test]
fn a_difference_not_worked_is_counted_and_never_added() {
    let (mut job, all) = walls();
    view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap();
    // One line to price: its $540.00 so far and its $1,800.00 are in neither figure.
    line(&mut job, &all[1], "Trim", Some(Class::Material), None);
    assert_eq!(in_all(&mut job).as_deref(), Some("carried by lines, in all: allowance $4,320.00, in no total; lines $1,440.00; $2,880.00 under; 1 not counted: wall 2 has a line with no price"));
    // An allowance of no figure as well: nothing is left to add, and no $0.00 is said.
    job.set(&all[0], "allowance", None, Status::Unknown, "made-up").unwrap();
    job.derive();
    assert_eq!(in_all(&mut job).as_deref(), Some("carried by lines, in all: 2 not counted: wall 1 has no figure for its allowance, wall 2 has a line with no price"));
}
