//! One roof over a house, and a slab's reach from the outside face (contract 542A, call 542). The figures are worked by hand in
//! `demos/roofonce.md`. A made-up house.

use buildos_world::building;
use buildos_world::editing::{self as ed, Entered, FloorBy, ItsLines, Top};
use buildos_world::value::{Status, Val};
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
/// The house to its outside faces: 34 x 18 and 22 x 10, 832 SF.
const L: [[f64; 2]; 6] = [[0.0, 0.0], [34.0, 0.0], [34.0, 18.0], [22.0, 18.0], [22.0, 28.0], [0.0, 28.0]];

fn val<T>(x: T, unit: &str) -> Val<T> {
    Val { value: Some(x), unit: unit.into(), status: Status::Known, source: "made-up plan".to_string() }
}

/// A roof as the `roof` verb makes it: its corners at the walls and an overhang, or its eave line and none said.
fn footprint(job: &mut Job, corners: &[[f64; 2]], eave: f64, overhang: Option<f64>) -> Footprint {
    let points = match overhang {
        Some(out) => building::eave_line(job, corners, out).unwrap().points,
        None => corners.to_vec(),
    };
    Footprint {
        overhang: overhang.map(|x| val(units::Len::One(x), units::FT)),
        height_above_plate: None,
        edges: points.iter().map(|_| val(Rise::Pitch(6.0), units::PITCH)).collect(),
        points: val(points, units::FT),
        eave_height: val(units::Len::One(eave), units::FT),
    }
}

/// The L house, 6 in walls 9 ft high, and Main roof on it, 1 ft past its walls.
fn house() -> (Job, String) {
    let mut job = Job::new("One roof (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    let on: Vec<[f64; 2]> = vec![[0.25, 0.25], [33.75, 0.25], [33.75, 17.75], [21.75, 17.75], [21.75, 27.75], [0.25, 27.75]];
    ed::walls(&mut job, &level, &six, &on, true, Top::Height("9 ft"), KNOWN).unwrap();
    job.derive();
    let main = footprint(&mut job, &L, 9.0, Some(1.0));
    let roof = solve::new_roof(&mut job, "Main roof", main).unwrap().0;
    job.derive();
    (job, roof)
}

fn cautions(job: &mut Job) -> Vec<String> {
    building::reach_cautions(job).into_iter().map(|c| c.1).filter(|s| s.contains("under both")).collect()
}

#[test]
fn a_roof_over_a_roof_is_refused_with_the_ground_under_both() {
    let (mut job, _) = house();
    let before = file::save(&mut job);
    let turned: Vec<[f64; 2]> = L.iter().rev().copied().collect();
    for (corners, eave, overhang) in [(&L[..], 9.0, None), (&L[..], 9.0 + 1.0 / 12.0, Some(1.0)), (&L[..], 9.0, Some(2.0)), (&turned[..], 9.0, None)] {
        let again = footprint(&mut job, corners, eave, overhang);
        let why = solve::new_roof(&mut job, "R2", again).unwrap_err();
        assert_eq!(why, "Main roof is already over 832 SF of this ground: a second roof there would be counted twice", "{eave} {overhang:?}");
    }
    assert_eq!(file::save(&mut job), before);
    // An outline that crosses itself is refused for that.
    let bow = footprint(&mut job, &[[0.0, 0.0], [30.0, 20.0], [30.0, 0.0], [0.0, 20.0]], 8.0, None);
    assert!(solve::new_roof(&mut job, "Bow tie", bow).unwrap_err().contains("cross or touch"));
    // A dormer's roof inside it, 6 by 8, is over 48 SF of it; one of half the L's leg and as much beyond, over the half.
    let small = footprint(&mut job, &[[10.0, 4.0], [16.0, 4.0], [16.0, 12.0], [10.0, 12.0]], 11.0, None);
    assert!(solve::new_roof(&mut job, "Dormer", small).unwrap_err().contains("over 48 SF"));
    let half = footprint(&mut job, &[[22.0, 9.0], [34.0, 9.0], [34.0, 28.0], [22.0, 28.0]], 9.0, None);
    assert!(solve::new_roof(&mut job, "Half", half).unwrap_err().contains("over 108 SF"), "12 x 9");
}

#[test]
fn a_roof_drawn_over_another_on_purpose_is_taken_and_said() {
    let (mut job, main) = house();
    let again = footprint(&mut job, &L, 9.0, None);
    let (two, report) = solve::new_roof_over(&mut job, "R2", again).unwrap();
    assert!(report.notes.iter().any(|n| n == "R2 is over Main roof: 832 SF is roofed twice"), "{:?}", report.notes);
    assert_eq!(cautions(&mut job), ["R2 is over Main roof: 832 SF is under both, and both are counted"]);
    // The reply's note is not kept in the job; the job read back says the same.
    let text = file::save(&mut job);
    assert!(!text.contains("roofed twice"));
    assert_eq!(cautions(&mut file::load(&text).unwrap().0).len(), 1);
    for roof in [&main, &two] {
        job.set(roof, "allowance", Some("10"), Status::Known, "made-up").unwrap();
    }
    assert_eq!(cautions(&mut job), ["R2 is over Main roof: 832 SF is under both, and both are priced"]);
    // One comes down: the other is the only roof.
    ed::mark(&mut job, &[main], components::WorkStatus::Demolish, ItsLines::Ask, KNOWN).unwrap();
    assert_eq!(cautions(&mut job), Vec::<String>::new());
    let third = footprint(&mut job, &L, 9.0, Some(1.0 / 2.0));
    assert!(solve::new_roof(&mut job, "R3", third).unwrap_err().starts_with("R2 is already over 832 SF"));
}

#[test]
fn roofs_over_other_ground_and_roofs_that_meet_are_taken_with_no_word() {
    let other: [(&str, &[[f64; 2]], Option<f64>); 5] = [
        ("wing", &[[40.0, 0.0], [50.0, 0.0], [50.0, 10.0], [40.0, 10.0]], None),
        ("garage on the east wall", &[[34.0, 0.0], [54.0, 0.0], [54.0, 18.0], [34.0, 18.0]], Some(1.0)),
        ("garage by its eave line", &[[34.0, 0.0], [54.0, 0.0], [54.0, 18.0], [34.0, 18.0]], None),
        ("porch under the eave", &[[0.0, -8.0], [34.0, -8.0], [34.0, 0.0], [0.0, 0.0]], None),
        ("in the L's corner", &[[22.0, 18.0], [34.0, 18.0], [34.0, 28.0], [22.0, 28.0]], Some(1.0)),
    ];
    for (name, corners, overhang) in other {
        let (mut job, _) = house();
        let there = footprint(&mut job, corners, 9.0, overhang);
        let (_, report) = solve::new_roof(&mut job, name, there).unwrap_or_else(|why| panic!("{name}: {why}"));
        assert!(!report.notes.iter().any(|n| n.contains("twice")), "{name}: {:?}", report.notes);
        assert_eq!(cautions(&mut job), Vec::<String>::new(), "{name}");
    }
}

/// The slab's edge at y = -6.25 is 6 ft past the south wall's outside face, at -0.25, and 6 ft 3 in from its line. On walls drawn to
/// their outside face the line is the face.
#[test]
fn a_slabs_reach_is_from_the_outside_face() {
    let mut job = Job::new("A slab (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    ed::walls(&mut job, &level, &six, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let slab = ed::floor_type(&mut job, "slab 4 in", "4 in", KNOWN).unwrap();
    let ring = [[-0.25, -0.25], [10.0, -0.25], [10.0, -6.25], [20.0, -6.25], [20.0, -0.25], [40.25, -0.25], [40.25, 28.25], [-0.25, 28.25]];
    let floor = ed::floor(&mut job, &level, &slab, FloorBy::Points(&ring), KNOWN).unwrap().path;
    job.derive();
    let said: Vec<String> = building::reach_cautions(&mut job).into_iter().map(|c| c.1).filter(|s| s.contains("past its walls")).collect();
    assert_eq!(said, ["floor 1 reaches 6 ft past its walls from 10,-6.25 to 20,-6.25"]);
    let e = job.find(&floor).unwrap();
    assert_eq!(job.world.get::<Measure>(e).unwrap().0["plan_area"].value, Some(1214.25));
}
