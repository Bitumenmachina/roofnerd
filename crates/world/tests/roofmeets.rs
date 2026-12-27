//! A roof and its walls say when they do not meet (contract 487R2): the eave line past the walls, and the sentence for an
//! eave that is not at its walls' tops. The figures are worked by hand in `demos/roofmeets.md`. A made-up house.

use buildos_world::building::{eave_line, eaves_off};
use buildos_world::editing::{self as ed, Entered, Reading, Top};
use buildos_world::value::{Status, Val};
use buildos_world::vif::vif;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const TRACED: Entered = Entered { status: Status::Assumed, source: "scaled off a made-up plan" };
const BOX: [[f64; 2]; 4] = [[0.25, 0.25], [23.75, 0.25], [23.75, 15.75], [0.25, 15.75]];

/// One level and four 6 in walls, 24 ft by 16 ft to their outside faces, 9 ft high: the walls run round from the south one.
fn walled(how: Entered) -> (Job, String, String, Vec<String>) {
    let mut job = Job::new("A roof and its walls (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    let walls = ed::walls(&mut job, &level, &six, &BOX, true, Top::Height("9 ft"), how).unwrap();
    job.derive();
    (job, level, six, walls)
}

fn roofed(job: &mut Job, name: &str, points: &[[f64; 2]], eave: f64) -> String {
    let val = |x| Val { value: Some(x), unit: units::PITCH.into(), status: Status::Known, source: "made-up plan".to_string() };
    let footprint = Footprint {
        overhang: None,
        height_above_plate: None,
        edges: points.iter().map(|_| val(Rise::Pitch(6.0))).collect(),
        points: Val { value: Some(points.to_vec()), unit: units::FT.into(), status: Status::Known, source: "made-up plan".to_string() },
        eave_height: Val { value: Some(units::Len::One(eave)), unit: units::FT.into(), status: Status::Assumed, source: "made-up plan".to_string() },
    };
    let roof = solve::new_roof(job, name, footprint).unwrap().0;
    job.derive();
    roof
}

fn said(job: &mut Job) -> Vec<String> {
    eaves_off(job).iter().map(|o| o.said()).collect()
}

#[test]
fn the_eave_line_is_the_walls_outside_face_and_the_overhang() {
    let (mut job, _, _, _) = walled(KNOWN);
    let hand = vec![[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]];
    let outside = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
    for clicked in [BOX, outside, [[0.5, 0.5], [23.5, 0.5], [23.5, 15.5], [0.5, 15.5]]] {
        let line = eave_line(&mut job, &clicked, 1.0).unwrap();
        assert_eq!((line.points, line.loose, line.sure), (hand.clone(), 0, Status::Known), "{clicked:?}");
    }
    // Taken the other way round, the same outline.
    let mut backwards = outside;
    backwards.reverse();
    let mut points = eave_line(&mut job, &backwards, 1.0).unwrap().points;
    points.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(points, vec![[-1.0, -1.0], [-1.0, 17.0], [25.0, -1.0], [25.0, 17.0]]);
    // The plan 26 x 18 = 468 SF.
    let roof = roofed(&mut job, "Main roof", &hand, 9.0);
    let area = job.find(&roof).and_then(|e| job.world.get::<Measure>(e)).and_then(|m| m.0.get("plan_area").and_then(|d| d.value));
    assert!(area.is_none_or(|a| (a - 468.0).abs() < 1.0e-6), "{area:?}");
}

#[test]
fn a_side_with_no_wall_goes_out_from_its_line_and_the_outline_is_no_surer_than_the_walls() {
    let (mut job, _, _, _) = walled(TRACED);
    let line = eave_line(&mut job, &[[0.0, 0.0], [32.0, 0.0], [32.0, 16.0], [0.0, 16.0]], 1.0).unwrap();
    assert_eq!((line.loose, line.sure), (1, Status::Assumed));
    assert_eq!(line.points[1], [33.0, -1.0]);
    assert_eq!(line.said("1 ft", "typed", "the line given"), "overhang 1 ft from the walls' outside face, typed; no wall under 1 side (east), worked from the line given");
    // No wall at all: worked from the points alone, and it rests on none.
    let far = eave_line(&mut job, &[[60.0, 0.0], [70.0, 0.0], [70.0, 10.0], [60.0, 10.0]], 0.0).unwrap();
    assert_eq!((far.loose, far.sure), (4, Status::Known));
    assert_eq!(far.said("0", "typed", "the line given"), "no overhang from the line given; no wall under any side (south, east, north, west)");
    for (points, over) in [(&[[0.0, 0.0], [0.0, 0.0], [24.0, 0.0], [24.0, 16.0]][..], 1.0), (&[[0.0, 0.0], [24.0, 0.0]][..], 1.0), (&BOX[..], -1.0)] {
        assert!(eave_line(&mut job, points, over).is_err(), "{points:?} {over}");
    }
}

#[test]
fn an_eave_off_its_walls_tops_is_said_as_sure_as_its_two_figures() {
    let hand = [[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]];
    let (mut job, _, _, walls) = walled(KNOWN);
    // 6:12 and 1 ft out: the roof is 6 in over its eave at the walls' outside face (call 505).
    let roof = roofed(&mut job, "Main roof", &hand, 8.5);
    assert!(eaves_off(&mut job).is_empty());
    // 10 ft 2 in and 6 in, less 9 ft.
    ed::measure(&mut job, &roof, "eave height", Reading::Length("10' 2\""), None, "laser").unwrap();
    job.derive();
    let off = eaves_off(&mut job);
    assert_eq!(off.len(), 1);
    // Assumed while no height above plate is said: that 0 ft is Assumed (call 505). Said and Known, both figures are.
    let words = "roof 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft";
    assert_eq!((off[0].said().as_str(), off[0].status, &off[0].roof), (words, Status::Assumed, &roof));
    assert_eq!(off[0].walls, walls);
    ed::measure(&mut job, &roof, "height above plate", Reading::Length("0 in"), None, "tape").unwrap();
    job.derive();
    let off = eaves_off(&mut job);
    assert_eq!((off[0].said().as_str(), off[0].status), (words, Status::Known));
    // The walls are where they were, and the roof is where it was put.
    assert_eq!(job.find(&walls[0]).and_then(|e| job.world.get::<Measure>(e)).and_then(|m| m.0["height"].value), Some(9.0));
    // Known walls and an Assumed eave: Assumed.
    let (mut job, _, _, _) = walled(KNOWN);
    roofed(&mut job, "Main roof", &hand, 8.0);
    let off = eaves_off(&mut job);
    assert_eq!((off[0].said().as_str(), off[0].status), ("roof 6 in below the walls' top: 8 ft 6 in at the outside face, top at 9 ft", Status::Assumed));
}

#[test]
fn a_wall_the_eave_is_not_over_or_that_comes_down_is_not_asked_of() {
    let hand = [[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]];
    let (mut job, level, six, walls) = walled(KNOWN);
    // A low partition inside, and a taller house beside the west wall, whose wall is not under this roof.
    ed::walls(&mut job, &level, &six, &[[12.0, 0.5], [12.0, 15.5]], false, Top::Height("4 ft"), KNOWN).unwrap();
    ed::walls(&mut job, &level, &six, &[[-1.25, -10.0], [-1.25, 30.0]], false, Top::Height("20 ft"), KNOWN).unwrap();
    job.derive();
    roofed(&mut job, "Main roof", &hand, 8.5);
    assert_eq!(said(&mut job), Vec::<String>::new());
    // One wall higher than the rest: the walls it does not meet are named.
    let second = ed::storey(&mut job, "second", "9 ft", "8 ft", KNOWN).unwrap();
    let upper = ed::walls(&mut job, &second, &six, &[BOX[0], BOX[1]], false, Top::Height("8 ft"), KNOWN).unwrap();
    job.derive();
    let name = |job: &mut Job, p: &str| job.find(p).and_then(|e| job.world.get::<Node>(e)).unwrap().name.clone();
    // Over the south wall stands one 8 ft high from 9 ft: its top is at 17 ft and it is the one under the eave there.
    let (up, low) = (name(&mut job, &upper[0]), name(&mut job, &walls[0]));
    assert_eq!(said(&mut job), vec![format!("roof 8 ft below the top of {up}: 9 ft at the outside face, top at 17 ft")], "not {low}");
    // Marked to come down, it carries nothing.
    ed::mark(&mut job, std::slice::from_ref(&upper[0]), WorkStatus::Demolish, ed::ItsLines::Keep, KNOWN).unwrap();
    job.derive();
    assert_eq!(said(&mut job), Vec::<String>::new());
}

#[test]
fn a_gables_wall_is_not_asked_to_meet_the_eave() {
    let hand = [[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]];
    let (mut job, _, _, walls) = walled(KNOWN);
    let roof = roofed(&mut job, "Main roof", &hand, 10.0);
    for edge in [2, 4] {
        solve::edit(&mut job, &roof, solve::Change::Rise { edge, rise: Val { value: Some(Rise::Gable), unit: String::new(), status: Status::Known, source: "made-up plan".into() } }).unwrap();
    }
    job.derive();
    let off = eaves_off(&mut job);
    assert_eq!((off[0].said().as_str(), &off[0].walls), ("roof 1 ft 6 in above the walls' top: 10 ft 6 in at the outside face, top at 9 ft", &vec![walls[0].clone(), walls[2].clone()]));
}

#[test]
fn the_list_to_verify_has_the_row_with_the_dollars_of_the_roof_and_its_walls() {
    let hand = [[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]];
    let (mut job, level, six, walls) = walled(KNOWN);
    let inside = ed::walls(&mut job, &level, &six, &[[12.0, 0.5], [12.0, 15.5]], false, Top::Height("9 ft"), KNOWN).unwrap();
    let roof = roofed(&mut job, "Main roof", &hand, 8.5);
    let plane = {
        let mut q = job.world.query::<(&Node, &Solved)>();
        q.iter(&job.world).find(|(_, s)| s.edge == Some(1)).map(|(n, _)| n.path.clone()).unwrap()
    };
    // The south wall is 24 ft at its outside face (call 511; 23.5 on its center line): x 9 = 216 SF at $2.00, $432.00; the south plane (26 + 8) / 2 x 9 x 1.118034 = 171.0592 SF at $0.50, $85.53.
    for (path, line, by, price) in [(&walls[0], "Gypsum board", "net_area", "$2.00/SF"), (&inside[0], "Gypsum board", "net_area", "$2.00/SF"), (&plane, "Underlayment", "surface_area", "$0.50/SF")] {
        job.add_line(path, line, by, Some(Class::Material), false).unwrap();
        job.set_on_line(path, "unit_cost", Some(line), Some(price), Status::Known, "made-up price").unwrap();
    }
    job.derive();
    let before = vif(&mut job);
    assert!(before.questions.iter().all(|q| q.eave_off.is_none()));
    ed::measure(&mut job, &roof, "eave height", Reading::Length("10' 2\""), None, "laser").unwrap();
    job.derive();
    let list = vif(&mut job);
    let rows: Vec<_> = list.questions.iter().filter(|q| q.eave_off.is_some()).collect();
    assert_eq!(rows.len(), 1);
    let row = rows[0];
    assert_eq!((row.path.as_str(), row.dollars, row.lines, row.values[0].1), (roof.as_str(), Some(517.53), 2, Status::Assumed));
    assert_eq!((row.to_do().as_str(), row.where_said().as_str()), ("Roof 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft.", "Roof"));
    assert_eq!(list.eave_off_on(&roof).map(|o| o.said()), Some("roof 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft".to_string()));
    assert_eq!(list.riding, Some(517.53));
    let sheet = buildos_world::vif::field_list(&mut job);
    let on_sheet = sheet.iter().find(|r| r[4].starts_with("Roof 1 ft 8 in")).unwrap();
    assert_eq!(on_sheet[5], "eave height 10 ft 2 in; at the walls' outside face 10 ft 8 in; walls' top 9 ft");
}
