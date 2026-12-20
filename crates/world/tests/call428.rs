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

/// 6: a bearing no joist crosses says so and leaves the figures Assumed at best; one under the joists' ends is
/// crossed, cuts nothing, says so and is no contradiction (call 431, points 2 and 3).
#[test]
fn b4_a_bearing_that_cuts_nothing_is_said() {
    let (mut job, floor, ground, _) = floor();
    let out = wall(&mut job, &ground, [[50.0, 0.0], [50.0, 28.0]], KNOWN);
    let end = wall(&mut job, &ground, [[0.0, 0.25], [40.0, 0.25]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&out), Status::Known, "made up").unwrap();
    // What was said does not hold with what is drawn: Assumed at best, and said.
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
    assert!(figure(&mut job, &floor, "joists").note.contains(&format!("no joist crosses {out}")));
    job.set_on_line(&floor, "joists_bear_on", None, Some(&end), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Known));
    assert!(figure(&mut job, &floor, "joists").note.contains(&format!("no joist is cut at {end}: a piece there would be under 4 ft")));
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

/// Call 431, point 1: said and not known, the pieces are Assumed at best and say so; the band is as sure as it was.
#[test]
fn b10_a_bearing_said_unknown_leaves_the_pieces_assumed() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    job.set_on_line(&floor, "joists_bear_on", None, None, Status::Unknown, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
    for name in ["joists", "joist_length", "joist_longest"] {
        let d = figure(&mut job, &floor, name);
        assert_eq!(d.status, Status::Assumed, "{name}");
        assert!(d.note.contains("what these bear on is not known"), "{name}: {}", d.note);
    }
    let rim = figure(&mut job, &floor, "rim_length");
    assert_eq!(rim.status, Status::Known);
    assert!(!rim.note.contains("bear on"), "{}", rim.note);
}

/// Call 431, point 2: no piece under 4 ft. A wall 6 in from the joists' ends cuts nothing; of two walls 3 ft apart
/// (14 ft and 17 ft of 28) the cut at 17 is not made, since the 3 ft piece joins the shorter of its neighbours (the 11).
#[test]
fn b11_no_piece_is_cut_under_four_feet() {
    let (mut job, floor, ground, _) = floor();
    let near = wall(&mut job, &ground, [[0.0, 0.5], [40.0, 0.5]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&near), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Known));
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let w2 = wall(&mut job, &ground, [[0.0, 17.0], [40.0, 17.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&format!("{w}, {w2}")), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    let j = figure(&mut job, &floor, "joists");
    assert!(j.note.contains(&format!("no joist is cut at {w2}: a piece there would be under 4 ft")), "{}", j.note);
    assert!(!j.note.contains(&format!("no joist is cut at {w}:")), "{}", j.note);
    // A piece of 4 ft is made: walls at 14 ft and 18 ft give 14, 4 and 10.
    ed::remove(&mut job, &w2).unwrap();
    let w3 = wall(&mut job, &ground, [[0.0, 18.0], [40.0, 18.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&format!("{w}, {w3}")), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (93.0, 868.0, 14.0, 80.0, Status::Known));
}

/// Call 431, point 4: what does not reach the floor is refused: a wall that stops 5 ft under it, a beam on the
/// floor's own level that tops out 8 ft over it. A beam of that level whose top is at the floor is taken.
#[test]
fn b12_what_does_not_reach_the_floor_is_refused() {
    let (mut job, floor, ground, upper) = floor();
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let low = ed::walls(&mut job, &ground, &wt, &[[0.0, 14.0], [40.0, 14.0]], false, Top::Height("4 ft"), KNOWN).unwrap().remove(0);
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some(&low), Status::Known, "made up").unwrap_err();
    assert!(why.contains(&format!("{low} stops 5.00 ft under this floor")), "{why}");
    let bt = ed::segment_type(&mut job, "beam 3 1/2 x 11 7/8", Kind::Beam, "3 1/2 in", Some("11 7/8 in"), KNOWN).unwrap();
    let high = ed::beams(&mut job, &upper, &bt, &[[0.0, 14.0], [40.0, 14.0]], "8 ft", KNOWN).unwrap().remove(0);
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some(&high), Status::Known, "made up").unwrap_err();
    assert!(why.contains(&format!("{high} tops out 8.00 ft above this floor's level")), "{why}");
    let e = job.find(&floor).unwrap();
    assert!(job.world.get::<JoistsBear>(e).is_none());
    let flush = ed::beams(&mut job, &upper, &bt, &[[0.0, 14.0], [40.0, 14.0]], "0 ft", KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&flush), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
}

/// Call 431, point 5: a wall said not bearing is refused as a bearing; said not bearing after the floor named it,
/// the joists are whole there (call 434 point 3), Assumed at best and say so, and the cautions hold the pair.
#[test]
fn b13_a_wall_said_not_bearing_is_not_what_joists_bear_on() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&w, "bearing", None, Some("not bearing"), Status::Known, "made up").unwrap();
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap_err();
    assert!(why.contains(&format!("{w} is said not bearing")), "{why}");
    job.set_on_line(&w, "bearing", None, Some("bearing"), Status::Known, "made up").unwrap();
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    job.set_on_line(&w, "bearing", None, Some("not bearing"), Status::Known, "made up").unwrap();
    // What cannot be the bearing does not cut (call 434 point 3): whole joists, Assumed, and said.
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
    assert!(figure(&mut job, &floor, "joists").note.contains(&format!("{w} is said not bearing")));
    assert!(building::bearing_cautions(&mut job).iter().any(|(path, said)| *path == floor && said.contains(&format!("{w} is said not bearing"))));
    let cautions = carries::cautions(&mut job);
    assert!(cautions.iter().any(|(path, said)| *path == w && said.contains("is said not bearing, and") && said.contains("says its joists bear on it")), "{cautions:?}");
}

/// Call 431, point 6: a bearing marked to demolish still cuts, and the pieces are Assumed at best and say so.
#[test]
fn b14_a_bearing_that_comes_down_is_said() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    ed::mark(&mut job, &[w.clone()], WorkStatus::Demolish, ed::ItsLines::Keep, KNOWN).unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
    assert!(figure(&mut job, &floor, "joists").note.contains(&format!("{w} comes down")));
}

/// Call 431, point 9: a bearing is named by its path or by what it is called, in any capitals, and held by its path.
#[test]
fn b15_a_bearing_is_named_as_the_screen_names_it() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let called = {
        let e = job.find(&w).unwrap();
        job.world.get::<Node>(e).unwrap().name.clone()
    };
    assert!(!called.is_empty() && called != w);
    let held = |job: &mut Job| {
        let e = job.find(&floor).unwrap();
        job.world.get::<JoistsBear>(e).unwrap().0.value.clone()
    };
    for typed in [called.clone(), called.to_uppercase(), w.to_uppercase(), format!("{called}, {w}")] {
        job.set_on_line(&floor, "joists_bear_on", None, Some(&typed), Status::Known, "made up").unwrap();
        assert_eq!(held(&mut job).as_deref(), Some(w.as_str()), "{typed}");
    }
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
}

/// Call 431, points 7, 8 and 11: cut joists say what an EA is and that the lap is left out; whole joists do not;
/// the band takes neither the bearing's notes nor its doubt.
#[test]
fn b16_cut_joists_say_what_an_ea_is_and_what_is_left_out() {
    let (mut job, floor, ground, _) = floor();
    job.derive();
    assert!(!figure(&mut job, &floor, "joists").note.contains("an EA is one piece"));
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Assumed, "usual").unwrap();
    job.derive();
    for name in ["joists", "joist_length", "joist_longest"] {
        let d = figure(&mut job, &floor, name);
        assert!(d.note.contains("an EA is one piece between bearings"), "{name}: {}", d.note);
        assert!(d.note.contains("the lap over a bearing is not in these lengths"), "{name}: {}", d.note);
        assert_eq!(d.status, Status::Assumed, "{name}");
    }
    let rim = figure(&mut job, &floor, "rim_length");
    assert_eq!(rim.status, Status::Known);
    assert!(!rim.note.contains("an EA is one piece"), "{}", rim.note);
}

/// Call 434, point 1: what reach rests on is in how sure the pieces are. A wall 9 ft high on a level whose elevation
/// is Assumed, under a Known floor: Assumed. A wall whose top is held to the floor's own level reaches as drawn: Known.
#[test]
fn b17_the_pieces_are_no_surer_than_what_reach_rests_on() {
    let mut job = Job::new("Bearing (not a real job)", "test", "2026-12-20");
    let ground = ed::storey(&mut job, "ground", "0 ft", "9 ft", SCALED).unwrap();
    let upper = ed::storey(&mut job, "upper", "9 ft", "9 ft", KNOWN).unwrap();
    let ft = ed::floor_type(&mut job, "floor 10 in", "10 in", KNOWN).unwrap();
    let floor = ed::floor(&mut job, &upper, &ft, ed::FloorBy::Points(&[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]]), KNOWN).unwrap().path;
    job.add_line(&floor, "Floor joists, 2x10 at 16 in", "joists", None, false).unwrap();
    job.set_on_line(&floor, "joists_span", None, Some("the short way"), Status::Known, "made-up plan").unwrap();
    let tall = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&tall), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
    assert_eq!(figure(&mut job, &floor, "rim_length").status, Status::Known);
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let held = ed::walls(&mut job, &ground, &wt, &[[0.0, 18.0], [40.0, 18.0]], false, Top::Level(&upper), KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&held), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 18.0, 80.0, Status::Known));
}

/// Call 434, points 2 and 4: reach is measured by the floor's thickness (a 7 ft wall under a 10 in floor at 9 ft
/// stops 2 ft under it and is refused; one 8 ft 2 in high is taken), and shoring named cuts, Assumed, and is said.
#[test]
fn b18_reach_is_the_floors_thickness_and_shoring_is_said() {
    let (mut job, floor, ground, _) = floor();
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let short = ed::walls(&mut job, &ground, &wt, &[[0.0, 20.0], [40.0, 20.0]], false, Top::Height("7 ft"), KNOWN).unwrap().remove(0);
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some(&short), Status::Known, "made up").unwrap_err();
    assert!(why.contains(&format!("{short} stops 2.00 ft under this floor")), "{why}");
    let under = ed::walls(&mut job, &ground, &wt, &[[0.0, 14.0], [40.0, 14.0]], false, Top::Height("8 ft 2 in"), KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&under), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    ed::mark(&mut job, &[under.clone()], WorkStatus::Temporary, ed::ItsLines::Keep, KNOWN).unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
    assert!(figure(&mut job, &floor, "joists").note.contains(&format!("{under} is temporary")));
    assert!(building::bearing_cautions(&mut job).iter().any(|(_, said)| said.contains(&format!("{under} is temporary"))));
}

/// Call 434, points 6 and 7: a piece of exactly 4 ft on a skewed wall is cut, and a wall under the joists' ends says
/// nothing. A joist stands 3/4 in past its mark (its side is on the mark): the joist of mark k is at 16k + 3/4 in.
/// The wall from 0,-3/64 ft to 40,29 61/64 ft rises 3/4 ft a foot and crosses the joist of mark 4 (5 ft 4 3/4 in) at
/// 4 ft exactly and that of mark 24 (32 ft 0 3/4 in) at 24 ft, leaving 4 ft exactly: marks 4 to 24 are cut, 21 of
/// them, and 31 + 21 = 52. (The same wall through 0,0 cuts 20: mark 24 would leave 3 ft 11 7/16 in.)
#[test]
fn b19_four_feet_is_four_feet_and_an_end_wall_says_nothing() {
    let (mut job, floor, ground, _) = floor();
    let through = wall(&mut job, &ground, [[0.0, 0.0], [40.0, 30.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&through), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor).0, 51.0);
    ed::remove(&mut job, &through).unwrap();
    let skew = wall(&mut job, &ground, [[0.0, -0.046875], [40.0, 29.953125]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&skew), Status::Known, "made up").unwrap();
    let (count, length, _, rim, sure) = four(&mut job, &floor);
    assert_eq!((count, rim, sure), (52.0, 80.0, Status::Known));
    assert!((length - 868.0).abs() < 1.0e-9);
    let end = wall(&mut job, &ground, [[0.0, 0.0], [40.0, 0.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&end), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Known));
    let note = figure(&mut job, &floor, "joists").note;
    assert!(!note.contains("no joist"), "{note}");
}

/// Call 434, points 8 and 9: a not bearing that is only Assumed says so in the refusal; spaces inside a name are
/// read as one; the name of a level is refused as a level, not as missing.
#[test]
fn b20_names_and_how_sure_a_not_bearing_is() {
    let (mut job, floor, ground, _) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    let called = {
        let e = job.find(&w).unwrap();
        job.world.get::<Node>(e).unwrap().name.clone()
    };
    job.set_on_line(&floor, "joists_bear_on", None, Some(&format!("  {}  ", called.replace(' ', "   "))), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor).0, 62.0);
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some("ground"), Status::Known, "made up").unwrap_err();
    assert!(why.contains("joists bear on a wall or a beam") && !why.contains("not in the job"), "{why}");
    let w2 = wall(&mut job, &ground, [[0.0, 20.0], [40.0, 20.0]], KNOWN);
    job.set_on_line(&w2, "bearing", None, Some("not bearing"), Status::Assumed, "usual").unwrap();
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some(&w2), Status::Known, "made up").unwrap_err();
    assert!(why.contains(&format!("{w2} is said not bearing (Assumed)")), "{why}");
}

/// Call 435, point 1: an Unknown under reach is no surer than an Assumed. The floor's type gives no thickness (as a
/// file brought in may leave it): a wall 8 ft high stops 1 ft under the floor at 9 ft and is taken by the 2 ft
/// allowance, so the 62 pieces of 14 ft are Assumed, not Known. The band does not turn on it.
#[test]
fn b21_a_type_with_no_thickness_leaves_the_pieces_assumed() {
    let (mut job, floor, ground, _) = floor();
    let types: Vec<_> = job.world.query::<(bevy_ecs::entity::Entity, &building::FloorType)>().iter(&job.world).map(|(e, _)| e).collect();
    for e in types {
        job.world.get_mut::<building::FloorType>(e).unwrap().thickness = Val::unknown("in", "not said");
    }
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let low = ed::walls(&mut job, &ground, &wt, &[[0.0, 14.0], [40.0, 14.0]], false, Top::Height("8 ft"), KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&low), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
    assert_eq!(figure(&mut job, &floor, "rim_length").status, Status::Known);
}

/// Call 435, point 1: where the level a wall stands on has no elevation, how high its top is cannot be worked out.
/// The wall still cuts (62 of 14 ft), Assumed, the figures and `check` say whether it reaches is not known. A wall
/// whose top is held to the floor's own level reaches by how it is drawn: 62 pieces, the longest 18 ft, Known.
#[test]
fn b22_a_level_with_no_elevation_leaves_reach_not_known() {
    let (mut job, floor, ground, upper) = floor();
    let w = wall(&mut job, &ground, [[0.0, 14.0], [40.0, 14.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    let e = job.find(&ground).unwrap();
    job.world.get_mut::<building::Level>(e).unwrap().elevation = Val::unknown("ft", "not said");
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
    let words = format!("whether {w} reaches this floor is not known");
    assert!(figure(&mut job, &floor, "joists").note.contains(&words));
    assert!(building::bearing_cautions(&mut job).iter().any(|(path, said)| *path == floor && said.contains(&words)));
    assert_eq!(figure(&mut job, &floor, "rim_length").status, Status::Known);
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let held = ed::walls(&mut job, &ground, &wt, &[[0.0, 18.0], [40.0, 18.0]], false, Top::Level(&upper), KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&held), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 18.0, 80.0, Status::Known));
    assert!(building::bearing_cautions(&mut job).is_empty());
}

/// Call 435, points 2 to 4. Reach is held to a sixteenth of an inch: under a 10 in floor at 9 ft a wall's top may be
/// 11 in under, 8 ft 1 in, and 8.0833333 ft typed for it is taken (62 of 14 ft, Known), where 8 ft 0 7/8 in, 11 1/8 in
/// under, is refused. `carries` does not say joists bear on a wall then said not bearing. A wall 10 ft off the floor,
/// named, crosses no joist: 31 whole, Assumed, and `check` cautions it as the count says it.
#[test]
fn b23_reach_to_a_sixteenth_and_what_carries_and_check_say() {
    let (mut job, floor, ground, _) = floor();
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let short = ed::walls(&mut job, &ground, &wt, &[[0.0, 10.0], [40.0, 10.0]], false, Top::Height("8 ft 0 7/8 in"), KNOWN).unwrap().remove(0);
    let why = job.set_on_line(&floor, "joists_bear_on", None, Some(&short), Status::Known, "made up").unwrap_err();
    assert!(why.contains(&format!("{short} stops 0.93 ft under this floor")), "{why}");
    let w = ed::walls(&mut job, &ground, &wt, &[[0.0, 14.0], [40.0, 14.0]], false, Top::Height("8.0833333 ft"), KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&w), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Known));
    let said = carries::of(&mut job, &w).unwrap().carries_said();
    assert!(said.iter().any(|l| l.ends_with(&format!("[{floor}] bear on it, as that floor says"))), "{said:?}");

    job.set_on_line(&w, "bearing", None, Some("not bearing"), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
    let said = carries::of(&mut job, &w).unwrap().carries_said();
    assert!(said.iter().any(|l| l.ends_with(&format!("[{floor}] says its joists bear on it and they do not: {w} is said not bearing"))), "{said:?}");
    assert!(!said.iter().any(|l| l.ends_with("bear on it, as that floor says")), "{said:?}");

    let off = wall(&mut job, &ground, [[50.0, 0.0], [50.0, 28.0]], KNOWN);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&off), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (31.0, 868.0, 28.0, 80.0, Status::Assumed));
    let cautions = building::bearing_cautions(&mut job);
    assert!(cautions.iter().any(|(path, said)| *path == floor && said.contains(&format!("no joist crosses {off}"))), "{cautions:?}");
}

/// Call 437 (the judge's findings 4 and 12). `carries` says what `check` says of a bearing no joist crosses: a wall
/// 10 ft off the floor, named, has no joist over it. And a floor whose type gives no thickness, with a wall 1 ft
/// under it taken by the allowance: the 62 pieces are Assumed and the figures and `check` say why.
#[test]
fn b24_carries_says_no_joist_crosses_and_an_allowance_is_said() {
    {
        let (mut job, over, ground, _) = floor();
        let off = wall(&mut job, &ground, [[50.0, 0.0], [50.0, 28.0]], KNOWN);
        job.set_on_line(&over, "joists_bear_on", None, Some(&off), Status::Known, "made up").unwrap();
        job.derive();
        let said = carries::of(&mut job, &off).unwrap().carries_said();
        assert!(said.iter().any(|l| l.ends_with(&format!("[{over}] says its joists bear on it and they do not: no joist crosses {off}"))), "{said:?}");
        assert!(!said.iter().any(|l| l.ends_with("bear on it, as that floor says")), "{said:?}");
    }
    let (mut job, floor, ground, _) = floor();
    let types: Vec<_> = job.world.query::<(bevy_ecs::entity::Entity, &building::FloorType)>().iter(&job.world).map(|(e, _)| e).collect();
    for e in types {
        job.world.get_mut::<building::FloorType>(e).unwrap().thickness = Val::unknown("in", "not said");
    }
    let wt = ed::wall_type_for(&mut job, "4 1/2 in", KNOWN).unwrap();
    let low = ed::walls(&mut job, &ground, &wt, &[[0.0, 14.0], [40.0, 14.0]], false, Top::Height("8 ft"), KNOWN).unwrap().remove(0);
    job.set_on_line(&floor, "joists_bear_on", None, Some(&low), Status::Known, "made up").unwrap();
    assert_eq!(four(&mut job, &floor), (62.0, 868.0, 14.0, 80.0, Status::Assumed));
    let words = format!("whether {low} reaches this floor is not known");
    assert!(figure(&mut job, &floor, "joists").note.contains(&words));
    assert!(building::bearing_cautions(&mut job).iter().any(|(path, said)| *path == floor && said.contains(&words)));
    // `carries` says the same doubt on the wall's row (call 438), and of a wall that comes down.
    let said = carries::of(&mut job, &low).unwrap().carries_said();
    assert!(said.iter().any(|l| l.ends_with(&format!("[{floor}] bear on it, as that floor says: {words}"))), "{said:?}");
}
