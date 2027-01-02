//! A roof and its walls, what the checks get wrong (contract 499R; call 499). The figures are worked by hand in
//! `demos/roofmeets.md`, sections 3 to 7. Made-up houses: walls 6 in thick, laid by their center lines.

use buildos_world::building::{self, eave_line, eaves_off};
use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::value::{Status, Val};
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
/// 24 ft by 16 ft to the outside faces.
const HOUSE: [[f64; 2]; 4] = [[0.25, 0.25], [23.75, 0.25], [23.75, 15.75], [0.25, 15.75]];
const OUTSIDE: [[f64; 2]; 4] = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
/// An L to its outside faces, and the center lines of its walls.
const ELL: [[f64; 2]; 6] = [[0.0, 0.0], [40.0, 0.0], [40.0, 20.0], [20.0, 20.0], [20.0, 34.0], [0.0, 34.0]];
const ELL_LINES: [[f64; 2]; 6] = [[0.25, 0.25], [39.75, 0.25], [39.75, 19.75], [19.75, 19.75], [19.75, 33.75], [0.25, 33.75]];

struct Made {
    job: Job,
    level: String,
    six: String,
}

fn empty() -> Made {
    let mut job = Job::new("A roof and its walls (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    Made { job, level, six }
}

fn walls(m: &mut Made, line: &[[f64; 2]], closed: bool, high: &str) -> Vec<String> {
    let made = ed::walls(&mut m.job, &m.level, &m.six, line, closed, Top::Height(high), KNOWN).unwrap();
    m.job.derive();
    made
}

fn house() -> Made {
    let mut m = empty();
    walls(&mut m, &HOUSE, true, "9 ft");
    m
}

/// A roof on this eave line, at 6:12, whose outline's source is what is given.
fn roofed(job: &mut Job, name: &str, points: Vec<[f64; 2]>, source: &str, eave: f64) -> String {
    let val = |x| Val { value: Some(x), unit: units::PITCH.into(), status: Status::Known, source: "made-up plan".to_string() };
    let footprint = Footprint {
        overhang: None,
        height_above_plate: None,
        edges: points.iter().map(|_| val(Rise::Pitch(6.0))).collect(),
        points: Val { value: Some(points), unit: units::FT.into(), status: Status::Known, source: source.to_string() },
        eave_height: Val { value: Some(units::Len::One(eave)), unit: units::FT.into(), status: Status::Known, source: "made-up plan".to_string() },
    };
    let roof = solve::new_roof(job, name, footprint).unwrap().0;
    job.derive();
    roof
}

/// The roof as `roof --overhang` draws it: the eave line out from the walls, and what it was drawn with in its source.
fn drawn_with(job: &mut Job, name: &str, corners: &[[f64; 2]], typed: &str, eave: f64) -> String {
    let out = units::parse_length(typed).and_then(|(len, unit)| len.feet(unit)).unwrap();
    let line = eave_line(job, corners, out).unwrap();
    let source = format!("made-up plan; {}", line.said(typed, "typed", "the line given"));
    roofed(job, name, line.points, &source, eave)
}

fn off(job: &mut Job) -> Vec<String> {
    eaves_off(job).iter().map(|o| o.said()).collect()
}

fn cautions(job: &mut Job) -> Vec<String> {
    building::reach_cautions(job).into_iter().map(|c| c.1).collect()
}

/// The overhang of each eave, as trim works it, to a ten-thousandth.
fn overhangs(job: &mut Job) -> Vec<Option<f64>> {
    trim::figures(job).into_iter().filter(|f| f.name == trim::OVERHANG).map(|f| f.figure.value.map(|x| (x * 1.0e4).round() / 1.0e4)).collect()
}

/// The line `out` past the outside faces of the 24 by 16 house.
fn ring_out(out: f64) -> Vec<[f64; 2]> {
    vec![[-out, -out], [24.0 + out, -out], [24.0 + out, 16.0 + out], [-out, 16.0 + out]]
}

// ---------------------------------------------------------------- 1. one reach

#[test]
fn every_reader_finds_the_walls_under_a_deep_overhang() {
    // At 6:12 the roof is half the overhang over its 12 ft eave at the walls' outside face (call 505).
    for (typed, by_hand, over, at) in [("3 ft 6 in", 3.5, "4 ft 9 in", "13 ft 9 in"), ("3 ft 10 in", 3.8333, "4 ft 11 in", "13 ft 11 in"), ("4 ft", 4.0, "5 ft", "14 ft"), ("5 ft", 5.0, "5 ft 6 in", "14 ft 6 in"), ("6 ft", 6.0, "6 ft", "15 ft")] {
        let mut m = house();
        drawn_with(&mut m.job, "R", &OUTSIDE, typed, 12.0);
        assert_eq!(off(&mut m.job), vec![format!("roof {over} above the walls' top: {at} at the outside face, top at 9 ft")], "{typed}");
        assert_eq!(overhangs(&mut m.job), vec![Some(by_hand); 4], "{typed}");
        assert_eq!(cautions(&mut m.job), Vec::<String>::new(), "{typed}");
    }
}

#[test]
fn a_roof_that_holds_no_overhang_keeps_the_4_ft_rule_from_the_outside_face() {
    // 4 ft past the face is within it (4 ft 3 in from the wall's line).
    let mut m = house();
    roofed(&mut m.job, "R", ring_out(4.0), "made-up plan", 12.0);
    assert_eq!((overhangs(&mut m.job), cautions(&mut m.job)), (vec![Some(4.0); 4], Vec::new()));
    // 5 ft is not, and check says the 5 ft it is.
    let mut m = house();
    roofed(&mut m.job, "R", ring_out(5.0), "made-up plan", 12.0);
    assert_eq!(overhangs(&mut m.job), vec![None; 4]);
    let said = cautions(&mut m.job);
    assert_eq!(said.len(), 4, "{said:#?}");
    assert_eq!(said[0], "R reaches 5 ft past wall 1: more than 4 ft, the most a roof's eave is drawn out from a wall that goes with it");
}

#[test]
fn an_eave_moved_out_past_the_overhang_it_was_drawn_with_is_said() {
    let mut m = house();
    let roof = drawn_with(&mut m.job, "R", &OUTSIDE, "5 ft", 9.0);
    solve::edit(&mut m.job, &roof, solve::Change::MoveEdge { edge: 1, by_ft: 2.0, status: Status::Known, source: "made-up plan".into() }).unwrap();
    m.job.derive();
    assert_eq!(cautions(&mut m.job), vec!["R reaches 7 ft past wall 1: more than 5 ft, the overhang it was drawn with".to_string()]);
}

#[test]
fn a_wall_moved_takes_its_deep_eave_with_it() {
    let mut m = empty();
    let made = walls(&mut m, &HOUSE, true, "9 ft");
    let roof = drawn_with(&mut m.job, "R", &OUTSIDE, "5 ft", 9.0);
    // The east wall 4 ft east: the plan was 34 x 26 = 884 SF and is 38 x 26 = 988.
    ed::move_wall(&mut m.job, &made[1], 4.0, 0.0, KNOWN, false).unwrap();
    m.job.derive();
    let ring = m.job.find(&roof).and_then(|e| m.job.world.get::<Footprint>(e)).and_then(|f| f.points_ft()).unwrap();
    let east = ring.iter().map(|p| p[0]).fold(f64::MIN, f64::max);
    assert!((east - 33.0).abs() < 1.0e-6, "{ring:?}");
}

// ---------------------------------------------------------------- 2. an L

#[test]
fn an_l_shaped_roof_is_not_called_wrong() {
    let mut m = empty();
    walls(&mut m, &ELL_LINES, true, "9 ft");
    drawn_with(&mut m.job, "R", &ELL, "18 in", 9.0);
    assert_eq!(cautions(&mut m.job), Vec::<String>::new());
    assert_eq!(overhangs(&mut m.job), vec![Some(1.5); 6]);
    // The same line given by hand, with no overhang said.
    let mut m = empty();
    walls(&mut m, &ELL_LINES, true, "9 ft");
    roofed(&mut m.job, "R", vec![[-1.5, -1.5], [41.5, -1.5], [41.5, 21.5], [21.5, 21.5], [21.5, 35.5], [-1.5, 35.5]], "made-up plan", 9.0);
    assert_eq!(cautions(&mut m.job), Vec::<String>::new());
}

#[test]
fn an_l_with_one_eave_too_far_out_is_still_said_and_by_its_own_edge() {
    let mut m = empty();
    walls(&mut m, &ELL_LINES, true, "9 ft");
    // The eave over the wall at y = 20 is 6 ft out; every other is 18 in.
    roofed(&mut m.job, "R", vec![[-1.5, -1.5], [41.5, -1.5], [41.5, 26.0], [21.5, 26.0], [21.5, 35.5], [-1.5, 35.5]], "made-up plan", 9.0);
    assert_eq!(cautions(&mut m.job), vec!["R reaches 6 ft past wall 3: more than 4 ft, the most a roof's eave is drawn out from a wall that goes with it".to_string()]);
}

// ---------------------------------------------------------------- 3. two roofs

/// The house and a garage 16 ft by 16 ft on its east side: three walls, 8 ft high, and a roof each with a foot of overhang.
fn with_garage() -> Made {
    let mut m = house();
    walls(&mut m, &[[24.0, 0.25], [39.75, 0.25], [39.75, 15.75], [24.0, 15.75]], false, "8 ft");
    drawn_with(&mut m.job, "House roof", &OUTSIDE, "1 ft", 8.5);
    drawn_with(&mut m.job, "Garage roof", &[[24.0, 0.0], [40.0, 0.0], [40.0, 16.0], [24.0, 16.0]], "1 ft", 7.5);
    m
}

#[test]
fn a_wall_is_not_held_to_a_roof_it_never_went_with() {
    let mut m = with_garage();
    assert_eq!(cautions(&mut m.job), Vec::<String>::new());
}

#[test]
fn a_garage_standing_clear_of_the_house_is_not_held_to_the_houses_roof() {
    // 2 ft between the two: the garage's west wall is a foot outside the house's eave, and under its own roof.
    let mut m = house();
    walls(&mut m, &[[26.25, 0.25], [41.75, 0.25], [41.75, 15.75], [26.25, 15.75]], true, "9 ft");
    drawn_with(&mut m.job, "House roof", &OUTSIDE, "1 ft", 9.0);
    drawn_with(&mut m.job, "Garage roof", &[[26.0, 0.0], [42.0, 0.0], [42.0, 16.0], [26.0, 16.0]], "6 in", 9.0);
    assert_eq!(cautions(&mut m.job), Vec::<String>::new());
}

#[test]
fn a_wall_moved_out_from_under_its_only_roof_is_still_said() {
    let mut m = empty();
    let made = walls(&mut m, &HOUSE, true, "9 ft");
    drawn_with(&mut m.job, "R", &OUTSIDE, "1 ft", 9.0);
    ed::move_wall(&mut m.job, &made[1], 4.0, 0.0, KNOWN, true).unwrap();
    m.job.derive();
    // Its line at 27.75 is 2 ft 9 in outside the eave at 25.
    let said = cautions(&mut m.job);
    assert!(said.contains(&"wall 2 stands 2 ft 9 in outside R: R no longer reaches it".to_string()), "{said:#?}");
}

// ---------------------------------------------------------------- 4. no wall under a side

#[test]
fn every_side_with_no_wall_is_said_and_named() {
    let said = |m: &mut Made, corners: &[[f64; 2]]| {
        let line = eave_line(&mut m.job, corners, 1.5).unwrap();
        (line.loose, line.said("18 in", "typed", "the line given"))
    };
    let mut m = house();
    assert_eq!(said(&mut m, &OUTSIDE), (0, "overhang 18 in from the walls' outside face, typed".to_string()));
    // Clicked 1 ft outside the walls, and with no walls at all.
    let none = "overhang 18 in from the line given, typed; no wall under any side (south, east, north, west)";
    assert_eq!(said(&mut m, &ring_out(1.0)), (4, none.to_string()));
    assert_eq!(said(&mut empty(), &OUTSIDE), (4, none.to_string()));
    // One corner a foot off: the north side runs 2.4 degrees off its wall.
    let skewed = said(&mut m, &[[0.0, 0.0], [24.0, 0.0], [24.0, 17.0], [0.0, 16.0]]);
    assert_eq!(skewed, (1, "overhang 18 in from the walls' outside face, typed; no wall under 1 side (north), worked from the line given".to_string()));
    // Two sides that face one way are told apart by their ends.
    let mut ell = empty();
    let (_, two) = said(&mut ell, &ELL);
    assert!(two.contains("north from 40,20 to 20,20, ") && two.contains("north from 20,34 to 0,34, "), "{two}");
}

// ---------------------------------------------------------------- 5. smaller

#[test]
fn an_eave_a_quarter_inch_off_is_not_a_question() {
    for (inches, asked) in [(0.125, None), (0.25, None), (-0.25, None), (0.375, Some("roof 3/8 in above the walls' top: 9 ft 3/8 in at the outside face, top at 9 ft")), (-0.375, Some("roof 3/8 in below the walls' top: 8 ft 11 5/8 in at the outside face, top at 9 ft"))] {
        let mut m = house();
        drawn_with(&mut m.job, "R", &OUTSIDE, "1 ft", 8.5 + inches / 12.0);
        assert_eq!(off(&mut m.job).first().map(String::as_str), asked, "{inches}");
    }
}

#[test]
fn a_lower_roof_is_not_asked_of_the_taller_wall_it_runs_up_to() {
    let mut m = with_garage();
    assert_eq!(off(&mut m.job), Vec::<String>::new());
    // The garage's own walls are still asked, and the house's wall is not among them.
    let mut m = house();
    walls(&mut m, &[[24.0, 0.25], [39.75, 0.25], [39.75, 15.75], [24.0, 15.75]], false, "8 ft");
    drawn_with(&mut m.job, "House roof", &OUTSIDE, "1 ft", 8.5);
    drawn_with(&mut m.job, "Garage roof", &[[24.0, 0.0], [40.0, 0.0], [40.0, 16.0], [24.0, 16.0]], "1 ft", 8.0);
    assert_eq!(off(&mut m.job), vec!["roof 6 in above the walls' top: 8 ft 6 in at the outside face, top at 8 ft".to_string()]);
}

#[test]
fn a_house_roof_set_low_is_still_asked_beside_a_lower_one() {
    let mut m = house();
    walls(&mut m, &[[24.0, 0.25], [39.75, 0.25], [39.75, 15.75], [24.0, 15.75]], false, "8 ft");
    drawn_with(&mut m.job, "House roof", &OUTSIDE, "1 ft", 8.0);
    drawn_with(&mut m.job, "Garage roof", &[[24.0, 0.0], [40.0, 0.0], [40.0, 16.0], [24.0, 16.0]], "1 ft", 7.5);
    assert_eq!(off(&mut m.job), vec!["roof 6 in below the walls' top: 8 ft 6 in at the outside face, top at 9 ft".to_string()]);
}

#[test]
fn the_field_sheet_has_a_line_to_write_the_eave_height_on() {
    let mut m = house();
    let roof = drawn_with(&mut m.job, "Main roof", &OUTSIDE, "1 ft", 10.5);
    let sheet = fieldsheet::make(&mut m.job);
    assert_eq!((sheet.questions, sheet.rows.len(), sheet.left.len()), (1, 1, 0), "{sheet:#?}");
    let row = &sheet.rows[0];
    assert_eq!(row.to_do, "Eave height, Main roof: ____ (drawn 2 ft above the walls' top: 11 ft at the outside face, top at 9 ft)");
    assert_eq!((row.had.as_str(), row.how_sure), ("10.5 ft", Status::Known));
    assert!(row.reference.ends_with(" eave height"), "{}", row.reference);
    // Assumed, its own question asks for the height too: one row for it, not two.
    let e = m.job.find(&roof).unwrap();
    m.job.world.get_mut::<Footprint>(e).unwrap().eave_height.status = Status::Assumed;
    m.job.derive();
    let sheet = fieldsheet::make(&mut m.job);
    let eaves: Vec<_> = sheet.rows.iter().filter(|r| r.reference.ends_with(" eave height")).collect();
    assert_eq!((eaves.len(), sheet.left.len()), (1, 0), "{sheet:#?}");
    assert!(eaves[0].to_do.starts_with("Eave height, Main roof: ____"), "{}", eaves[0].to_do);
    // What is written on it comes back.
    let mut table = sheet.table();
    let at = table.iter().position(|r| r.last() == Some(&eaves[0].reference)).unwrap();
    table[at][6] = "8 ft 6 in".to_string();
    table[at][7] = "JM".to_string();  // a row that names no one is not taken (call 567)
    let numbers: Vec<usize> = (1..=table.len()).collect();
    let brought = fieldsheet::bring(&mut m.job, &table, &numbers, "filled.csv", false).unwrap();
    assert_eq!((brought.done.len(), brought.questions_left), (1, 0), "{brought:#?}");
    assert_eq!(off(&mut m.job), Vec::<String>::new());
}
