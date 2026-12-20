//! A floor says what its joists bear on (call 428). The figures are worked by hand in
//! `demos/bearing.md`: a floor 40 ft by 28 ft, joists 2x10 at 16 in the short way, 31 of 28 ft.

use buildos_world::building;
use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const SCALED: Entered = Entered { status: Status::Assumed, source: "scaled off a made-up plan" };

fn figure(job: &mut Job, path: &str, name: &str) -> Derived {
    let e = job.find(path).unwrap();
    job.world.get::<Measure>(e).unwrap().0.get(name).cloned().unwrap()
}

/// The floor of the page on an upper level, its joists said the short way, and a ground level under it.
fn floor() -> (Job, String, String, String) {
    let mut job = Job::new("Bearing (not a real job)", "test", "2026-12-20");
    let ground = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let upper = ed::storey(&mut job, "upper", "9 ft", "9 ft", KNOWN).unwrap();
    let ft = ed::floor_type(&mut job, "floor 10 in", "10 in", KNOWN).unwrap();
    let floor = ed::floor(&mut job, &upper, &ft, ed::FloorBy::Points(&[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]]), KNOWN).unwrap().path;
    job.add_line(&floor, "Floor joists, 2x10 at 16 in", "joists", None, false).unwrap();
    job.set_on_line(&floor, "joists_span", None, Some("the short way"), Status::Known, "made-up plan").unwrap();
    job.derive();
    (job, floor, ground, upper)
}

fn wall(job: &mut Job, level: &str, line: [[f64; 2]; 2], how: Entered) -> String {
    let wt = ed::wall_type_for(job, "4 1/2 in", KNOWN).unwrap();
    ed::walls(job, level, &wt, &line, false, Top::Height("9 ft"), how).unwrap().remove(0)
}

fn four(job: &mut Job, floor: &str) -> (f64, f64, f64, f64, Status) {
    job.derive();
    let j = figure(job, floor, "joists");
    (j.value.unwrap(), figure(job, floor, "joist_length").value.unwrap(), figure(job, floor, "joist_longest").value.unwrap(), figure(job, floor, "rim_length").value.unwrap(), j.status)
}

/// 1 and 2: nothing said, 31 of 28 ft; a wall down the middle named, 62 of 14 ft, and the sum is the same.
#[test]
fn b1_a_bearing_wall_named_cuts_each_joist_in_two() {
    let (mut job, floor, ground, _) = floor();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Known));
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "the framing sheet, made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    let j = figure(&mut job, &floor, "joists");
    assert!(j.formula.ends_with(&format!("; each cut where it bears on {w}")), "{}", j.formula);
    assert!(j.inputs.iter().any(|i| i.starts_with(&format!("{w}#"))), "{:?}", j.inputs);
}

/// 5: two bearings, 14, 7 and 7; the second wall's line is Assumed and so are the figures.
#[test]
fn b2_two_bearings_and_a_figure_is_as_sure_as_the_least_sure_line() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let w2 = wall(&mut job, &ground, [[0.0, 21.0], [40.0, 21.0]], SCALED);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&format!("{w},{w2} , {w}")), Status::Known, "made up").unwrap();
    // Said twice, a name is held once.
    let e = job.find(&floor).unwrap();
    assert_eq!(job.world.get::<JoistsBear>(e).unwrap().0.value.as_deref(), Some(format!("{w}, {w2}").as_str()));
    assert_eq!(four(&mut job, &floor), (93.0, 868.0, 14.0, 80.0, Status::Assumed));
    // The bearing itself Assumed, on a Known line: Assumed.
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Assumed, "usual").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
}

/// 4: a beam under part of the floor, its line taken 6 in past its end: 16 joists cut, 15 not.
#[test]
fn b3_a_beam_under_part_of_the_floor_cuts_the_joists_over_it() {
    let (mut job, floor, ground, _) = floor();
    let bt = ed::segment_type(&mut job, "beam 3 1/2 x 11 7/8", Kind::Beam, "3 1/2 in", Some("11 7/8 in"), KNOWN).unwrap();
    let beam = ed::beams(&mut job, &ground, &bt, &[[0.0, 14.0], [20.0, 14.0]], "9 ft", KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&beam), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (47.0, 868.0, 28.0, 80.0, Status::Known));
}

/// 6: a bearing that cuts nothing says so, and one within 6 in of the joists' ends cuts nothing.
#[test]
fn b4_a_bearing_that_cuts_nothing_is_said() {
    let (mut job, floor, ground, _) = floor();
    let out = wall(&mut job, &ground, [[50.0, 0.0], [50.0, 28.0]], KNOWN);
    let end = wall(&mut job, &ground, [[0.0, 0.25], [40.0, 0.25]], KNOWN);
    for w in [&out, &end] {
        job.set_on_line(&floor, "joists_bear_on", None, Some(w), Status::Known, "made up").unwrap();
        // What was said does not hold with what is drawn: Assumed at best, and said.
        assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
        assert!(figure(&mut job, &floor, "joists").note.contains(&format!("{w} cuts none of these joists")));
    }
}

/// 7: what is refused, and nothing is changed by it.
#[test]
fn b5_what_cannot_be_named_is_refused() {
    let (mut job, floor, ground, upper) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let up = wall(&mut job, &upper, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let said = |job: &mut Job, on: &str, what: &str| job.set_on_line(on, "joists_bear_on", None, Some(what), Status::Known, "made up").unwrap_err();
    assert!(said(&mut job, &floor, "wall-9999").contains("wall-9999 is not in the job"));
    assert!(said(&mut job, &floor, &ground).contains("joists bear on a wall or a beam"));
    assert!(said(&mut job, &floor, &up).contains("stands on this level: joists bear on a wall of a level below, or on a beam"));
    assert!(said(&mut job, &floor, " , ").contains("name the wall or the beam"));
    let e = job.find(&floor).unwrap();
    assert!(job.world.get::<JoistsBear>(e).is_none());
    // Said of a wall, it is not taken.
    assert!(job.set_on_line(&w, "joists_bear_on", None, Some(&up), Status::Known, "made up").is_err());
}

/// 9: the wall taken out of the job: whole joists, Assumed at best, and said.
#[test]
fn b6_a_bearing_no_longer_in_the_job_is_said_and_the_joists_are_whole() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor).0, 62.0);
    ed::remove(&mut job, &w).unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
    assert!(figure(&mut job, &floor, "joists").note.contains(&format!("{w} is not in the job: say what these bear on")));
}

/// 9: saved and read back the same; a job that says nothing of bearing has no word of it in its file.
#[test]
fn b7_the_saved_job_holds_it_only_where_it_is_said() {
    let (mut job, floor, ground, _) = floor();
    assert!(!file::save(&mut job).contains("joists_bear"));
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    job.derive();
    let text = file::save(&mut job);
    assert!(text.contains("pl::joists_bear"));
    let (mut back, _) = file::load(&text).unwrap();
    assert_eq!(four(&mut back, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    assert_eq!(file::save(&mut back), text);
}

/// 10: the frame as drawn is the pieces counted: 62 members, none longer than 14 ft.
#[test]
fn b8_the_frame_drawn_is_cut_as_the_count_is() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    job.derive();
    let laid = building::frames::frames(&mut job).remove(0);
    assert_eq!(laid.members.len(), 62);
    assert!(laid.members.iter().all(|[a, b]| ((b[0] - a[0]).hypot(b[1] - a[1]) - 14.0).abs() < 1.0e-9));
    let total: f64 = laid.members.iter().map(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1])).sum();
    assert!((total - 868.0).abs() < 1.0e-9);
}

/// What the wall says of itself agrees with the floor: `carries` names the floor whose joists bear on it, and the wall
/// counts as carrying something.
#[test]
fn b9_the_wall_named_says_the_floors_joists_bear_on_it() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let before = carries::of(&mut job, &w).unwrap();
    assert!(before.bears_joists_of.is_empty());
    assert!(before.carries_said().contains(&"the joists of the floor above cross it".to_string()));
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    let after = carries::of(&mut job, &w).unwrap();
    assert_eq!(after.bears_joists_of.len(), 1);
    let said = after.carries_said();
    assert!(said.iter().any(|l| l.starts_with("the joists of ") && l.ends_with(&format!("[{floor}] bear on it, as that floor says"))), "{said:?}");
    assert!(!said.contains(&"the joists of the floor above cross it".to_string()));
    assert!(after.is_carrying());
}
