//! Call 487, contract 452C5 point 5: the line of its walls a floor is measured to, on the field's sheet and back.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::{fieldsheet, vif, Job, Status};

const HOW: Entered = Entered { status: Status::Known, source: "made-up plan" };

/// Walls on center lines 32 by 24, 6 in thick, and a floor called "Wood floor" laid by them: 768 SF to the center lines, a
/// guess from its name; 32.5 by 24.5 = 796.25 SF to the outside face.
fn a_wood_floor() -> (Job, String) {
    let mut job = Job::new("A made-up house", "test", "test");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", HOW).unwrap();
    let t = ed::wall_type_for(&mut job, "6 in", HOW).unwrap();
    ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [32.0, 0.0], [32.0, 24.0], [0.0, 24.0]], true, Top::Height("9 ft"), HOW).unwrap();
    let t = ed::floor_type(&mut job, "Wood floor", "4 in", HOW).unwrap();
    let floor = ed::floor(&mut job, &level, &t, ed::FloorBy::Walls, HOW).unwrap().path;
    job.derive();
    (job, floor)
}

fn area(job: &mut Job, floor: &str) -> f64 {
    job.derive();
    let e = job.find(floor).unwrap();
    job.world.get::<buildos_world::Measure>(e).unwrap().0["plan_area"].value.unwrap()
}

/// The sheet as it is written, `found` put in the edge's row.
fn filled(job: &mut Job, found: &str) -> Vec<Vec<String>> {
    let sheet = fieldsheet::make(job);
    let rows: Vec<_> = sheet.rows.iter().filter(|r| r.reference.ends_with(" edge")).collect();
    let [row] = rows[..] else { panic!("the one floor's edge is one row of the field's sheet: {rows:?}") };
    assert_eq!((row.had.as_str(), row.how_sure), ("outside face", Status::Assumed));
    assert!(row.to_do.contains("outside face or centerline"), "{}", row.to_do);
    let cells = ["", "", "", "outside face", "Assumed", "", found, "R. Made-Up", "", &row.reference];
    vec![fieldsheet::HEADINGS.map(String::from).to_vec(), cells.map(String::from).to_vec()]
}

#[test]
fn the_edge_goes_out_and_its_answer_comes_back_known() {
    for (found, sf) in [("outside face", 796.25), ("Centerline", 768.0), ("same", 796.25)] {
        let (mut job, floor) = a_wood_floor();
        // The program's own line is the outside face, 32.5 x 24.5 (call 488; the center lines, 768 SF, before contract 488F2).
        assert_eq!(area(&mut job, &floor), 796.25);
        let table = filled(&mut job, found);
        let brought = fieldsheet::bring(&mut job, &table, &[1, 2], "field.csv", false).unwrap_or_else(|why| panic!("{found}: {why:?}"));
        assert_eq!((brought.done.len(), brought.noted.len()), (1, 0), "{found}: {:?}", brought.not_taken);
        assert_eq!(area(&mut job, &floor), sf, "{found}");
        assert!(!vif::vif(&mut job).questions.iter().any(|q| q.path == floor && q.values.iter().any(|v| v.0 == "edge")), "{found}: it is asked no more");
        assert!(fieldsheet::make(&mut job).rows.iter().all(|r| !r.reference.ends_with(" edge")), "{found}");
        // The same sheet brought in twice changes nothing.
        let _ = fieldsheet::bring(&mut job, &table, &[1, 2], "field.csv", false);
        assert_eq!(area(&mut job, &floor), sf, "{found}, again");
    }
}

#[test]
fn words_that_are_neither_line_are_the_fields_note() {
    let (mut job, floor) = a_wood_floor();
    let table = filled(&mut job, "not as drawn, steps down at the porch");
    let brought = fieldsheet::bring(&mut job, &table, &[1, 2], "field.csv", false).unwrap();
    assert_eq!((brought.done.len(), brought.noted.len()), (0, 1), "{:?}", brought.not_taken);
    assert_eq!(area(&mut job, &floor), 796.25);
}

/// What tells a wall inside the house from one outside (calls 475 and 487), on a U of 6 in walls whose center lines run round
/// 30 ft by 20 ft with a bay 10 ft wide open to the north from 10 ft up.
#[test]
fn a_wall_is_inside_where_it_starts_and_ends_on_or_in_the_outside_walls_and_runs_indoors() {
    let mut job = Job::new("made up", "test", "test");
    let how = ed::Entered { status: Status::Known, source: "made-up plan" };
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how).expect("a level");
    let t = ed::wall_type(&mut job, "ext", "6 in", how).expect("a type");
    let u = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [20.0, 20.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0]];
    ed::walls(&mut job, &level, &t, &u, true, ed::Top::Height("9 ft"), how).expect("the walls");
    let e = buildos_world::building::enclosed(&mut job, &level).expect("what they enclose");
    let inside = |a: [f64; 2], b: [f64; 2]| (e.wall_is_inside(a, b), e.wall_is_inside(b, a));
    assert_eq!(inside([15.0, 0.0], [15.0, 10.0]), (true, true), "middle of a wall to the middle of a wall");
    assert_eq!(inside([15.0, -0.25], [15.0, 10.25]), (true, true), "outside face to outside face");
    assert_eq!(inside([3.0, 3.0], [8.0, 3.0]), (true, true), "standing free in a room");
    assert_eq!(inside([15.0, -0.4], [15.0, 10.0]), (false, false), "it begins past the outside face");
    assert_eq!(inside([10.0, 18.0], [20.0, 18.0]), (false, false), "from wing to wing, across the bay");
    assert_eq!(inside([5.0, 15.0], [25.0, 15.0]), (false, false), "from room to room, across the bay");
    assert_eq!(inside([0.0, 0.0], [30.0, 0.0]), (false, false), "along an outside wall");
    assert_eq!(inside([30.0, 5.0], [40.0, 5.0]), (false, false), "from the house out");
}
