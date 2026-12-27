//! Call 462, part B (contract 462R): a roof at an allowance by its surface, what is counted twice said for allowances as
//! for lines, and what a line by the roof's area buys. A made-up job; every price is invented, each figure worked by hand.
//!
//! The roof: 40 ft by 24 ft at 6:12, a hip roof. 960 x 1.118034 = 1,073.3126 SF; 4 planes, 4 eaves (128 LF), 4 hips
//! (72 LF), 1 ridge (16 LF).

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up" };

fn hip_roof() -> (Job, String) {
    let mut job = Job::new("A made-up hip roof (not a real job)", "test", "test");
    let known = |unit: &str| (unit.to_string(), Status::Known, "made-up".to_string());
    let (unit, status, source) = known("ft");
    let points = value::Val { value: Some(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]]), unit, status, source };
    let (unit, status, source) = known("ft");
    let eave_height = value::Val { value: Some(units::Len::One(9.0)), unit, status, source };
    let edges = (0..4).map(|_| known("in/12")).map(|(unit, status, source)| value::Val { value: Some(Rise::Pitch(6.0)), unit, status, source }).collect();
    let footprint = Footprint { overhang: None, height_above_plate: None, points, eave_height, edges };
    let (roof, _) = solve::new_roof(&mut job, "Main roof", footprint).unwrap();
    job.derive();
    (job, roof)
}

fn of(job: &Job, kind: Kind) -> Vec<String> {
    let mut paths: Vec<String> = job.order.iter().filter(|&&e| job.world.get::<Kind>(e) == Some(&kind)).map(|&e| job.world.get::<Node>(e).unwrap().path.clone()).collect();
    paths.sort();
    paths
}

fn line(job: &mut Job, on: &str, name: &str, quantity: &str, class: Class, division: Option<Division>) {
    job.add_line(on, name, quantity, Some(class), false).unwrap();
    if let Some(d) = division {
        let e = job.find(on).unwrap();
        job.world.get_mut::<Cost>(e).unwrap().lines.iter_mut().find(|l| l.description == name).unwrap().division = Some(d);
    }
    job.set_on_line(on, "unit_cost", Some(name), Some("2"), Status::Known, "made-up").unwrap();
    job.derive();
}

fn allow(job: &mut Job, on: &str, rate: &str) {
    job.set(on, "allowance", Some(rate), Status::Known, "made-up").unwrap();
    job.derive();
}

fn said(job: &mut Job) -> Vec<String> {
    view::pricing(job).counted_twice_said()
}

#[test]
fn a_roof_takes_an_allowance_by_its_surface_and_stands_for_all_of_it() {
    let (mut job, roof) = hip_roof();
    let bare = view::pricing(&mut job).not_priced;
    assert_eq!(bare.iter().map(|b| b.1).sum::<usize>(), 13, "the roof is not a fourteenth: {bare:?}");
    allow(&mut job, &roof, "10");
    assert_eq!(view::estimate(&mut job).job_cost.value, Some(10733.13));
    assert!(view::pricing(&mut job).not_priced.is_empty());
    assert!(view::not_priced_paths(&mut job).is_empty() && view::not_priced_groups(&mut job).is_empty());
    assert!(said(&mut job).is_empty());
    assert!(job.set(&roof, "allowance", Some("$10/LF"), Status::Known, "made-up").is_err());
    // It is the job's when it is read back.
    let mut again = file::load(&file::save(&mut job)).unwrap().0;
    again.derive();
    assert_eq!(view::estimate(&mut again).job_cost.value, Some(10733.13));
}

#[test]
fn a_line_buys_what_it_is_worked_from_and_nothing_else_of_the_roof() {
    let (mut job, roof) = hip_roof();
    let left = |job: &mut Job| view::pricing(job).not_priced;
    line(&mut job, &roof, "Metal edge", "eave_length", Class::Material, None);
    assert_eq!(left(&mut job), vec![(Kind::RoofPlane, 4), (Kind::Hip, 4), (Kind::Ridge, 1)]);
    line(&mut job, &roof, "Underlayment", "squares", Class::Material, None);
    assert_eq!(left(&mut job), vec![(Kind::Hip, 4), (Kind::Ridge, 1)]);
    // Switched off, it buys nothing.
    let e = job.find(&roof).unwrap();
    job.world.get_mut::<Cost>(e).unwrap().lines[0].off = true;
    job.derive();
    assert_eq!(left(&mut job).iter().find(|x| x.0 == Kind::Eave), Some(&(Kind::Eave, 4)));
}

#[test]
fn an_allowance_on_an_edge_is_counted_twice_only_where_the_roof_buys_that_edge() {
    let (mut job, roof) = hip_roof();
    let ridge = of(&job, Kind::Ridge).remove(0);
    allow(&mut job, &ridge, "5");
    line(&mut job, &roof, "Shingles", "surface_area", Class::Material, None);
    assert!(said(&mut job).is_empty(), "the area's line is the planes: {:?}", said(&mut job));
    line(&mut job, &roof, "Hip and ridge cap", "hip_length + ridge_length", Class::Material, None);
    // 16 LF at $5.00.
    let now = said(&mut job);
    assert_eq!(now.len(), 1, "{now:?}");
    assert!(now[0].contains("lines for the whole roof (Hip and ridge cap)") && now[0].contains("at an allowance of its own ($80.00)"), "{now:?}");
}

#[test]
fn different_work_on_a_plane_is_not_said_to_be_the_roofs() {
    let (mut job, roof) = hip_roof();
    let plane = of(&job, Kind::RoofPlane).remove(0);
    line(&mut job, &roof, "Shingles", "surface_area", Class::Material, Some(Division::ThermalAndMoistureProtection));
    // Another division, another cost type, another measure.
    line(&mut job, &plane, "Roof sheathing", "surface_area", Class::Material, Some(Division::WoodAndPlastics));
    line(&mut job, &plane, "Skylight curb", "1", Class::Material, Some(Division::ThermalAndMoistureProtection));
    assert!(said(&mut job).is_empty(), "{:?}", said(&mut job));
    // The same measure in other words is asked, and not declared.
    line(&mut job, &plane, "Underlayment", "surface_area", Class::Material, Some(Division::ThermalAndMoistureProtection));
    let now = said(&mut job);
    assert!(now.len() == 1 && !now[0].contains("counted twice") && now[0].contains("priced from the same area: Underlayment on plane 1, and Shingles on Main roof"), "{now:?}");
    // A roofer's price takes in his shingles.
    line(&mut job, &plane, "Shingles, laid", "squares", Class::Subcontract, Some(Division::ThermalAndMoistureProtection));
    let now = said(&mut job);
    assert!(now.len() == 1 && now[0].starts_with("counted twice: Main roof is priced whole, and plane 1") && now[0].contains("(Shingles, laid)"), "{now:?}");
}

#[test]
fn a_rooms_allowance_is_said_over_the_floor_under_it_and_no_other() {
    let mut job = Job::new("A made-up box (not a real job)", "test", "test");
    let main = ed::storey(&mut job, "Main", "0 ft", "9 ft", KNOWN).unwrap();
    let of = ed::wall_type(&mut job, "Out 6", "6 in", KNOWN).unwrap();
    ed::walls(&mut job, &main, &of, &[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let room = ed::room(&mut job, &main, "Kitchen", [6.0, 8.0], KNOWN).unwrap();
    let slab = ed::floor_type(&mut job, "Slab 4", "4 in", KNOWN).unwrap();
    let porch = ed::floor(&mut job, &main, &slab, ed::FloorBy::Points(&[[40.0, 0.0], [50.0, 0.0], [50.0, 10.0], [40.0, 10.0]]), KNOWN).unwrap().path;
    allow(&mut job, &room, "150");
    allow(&mut job, &porch, "20");
    assert!(said(&mut job).is_empty(), "the porch is not under the kitchen: {:?}", said(&mut job));
    let floor = ed::floor(&mut job, &main, &slab, ed::FloorBy::Points(&[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]]), KNOWN).unwrap().path;
    allow(&mut job, &floor, "150");
    // 600 x 150 and 29.5 x 19.5 x 150.
    let now = said(&mut job);
    assert!(now.len() == 1 && now[0].contains("($90,000.00) and Kitchen's ($86,287.50) are over the same floor"), "{now:?}");
}
