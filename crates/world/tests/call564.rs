//! Call 564 (contract 543V ruling 2): a door's hand carries what is ordered by it, the unit and its hardware, and nothing else. The
//! figures are `demos/listwhole.md`'s, worked by hand on the two made-up whole houses.

use buildos_world::{sample, vif, Job};

/// A door's row: its dollars and the lines they are, as (the thing it is on, the line).
fn hand_row(job: &mut Job, door: &str) -> (Option<f64>, Vec<(String, String)>) {
    job.derive();
    let list = vif::vif(job);
    let row = list.questions.iter().find(|q| q.path == door && q.clash.is_none()).unwrap_or_else(|| panic!("{door} has no row"));
    assert!(row.values.iter().any(|v| v.0 == "hand"), "{door}'s row asks its hand: {:?}", row.values);
    (row.dollars, row.on_lines.iter().map(|l| (l.path.clone(), l.line.clone())).collect())
}

fn lines(door: &str, names: &[&str]) -> Vec<(String, String)> {
    names.iter().map(|n| (door.to_string(), n.to_string())).collect()
}

#[test]
fn the_whole_house_front_door_carries_its_unit_and_hardware() {
    let (dollars, on) = hand_row(&mut sample::house_priced(), "door-0019");
    assert_eq!(on, lines("door-0019", &["Entry door, mahogany, six panel, prehung", "Door hardware"]));
    assert_eq!(dollars, Some(2585.0));
}

#[test]
fn the_whole_house_inside_door_carries_its_unit_and_hardware() {
    let (dollars, on) = hand_row(&mut sample::house_priced(), "door-0034");
    assert_eq!(on, lines("door-0034", &["Interior door, six panel, prehung", "Door hardware"]));
    assert_eq!(dollars, Some(825.0));
}

/// It carried nine lines, four of them its wall's studs and siding, and the labor to hang it.
#[test]
fn the_assembled_house_front_door_carries_no_stud_no_casing_and_no_labor() {
    let (dollars, on) = hand_row(&mut sample::house_assembled(), "door-0019");
    assert_eq!(on, lines("door-0019", &["Entry door, prehung", "Door hardware"]));
    assert_eq!(dollars, Some(2295.0));
}

#[test]
fn the_assembled_house_inside_doors_each_carry_455() {
    for door in ["door-0034", "door-0038"] {
        let (dollars, on) = hand_row(&mut sample::house_assembled(), door);
        assert_eq!(on, lines(door, &["Interior door, prehung", "Door hardware"]), "{door}");
        assert_eq!(dollars, Some(455.0), "{door}");
    }
}

/// A door priced by one line with no division is not dropped from the list: its hand carries the line.
#[test]
fn a_door_with_no_line_in_doors_and_windows_carries_every_line_on_it() {
    let mut job = sample::house_priced();
    for line in ["Entry door, mahogany, six panel, prehung", "Door hardware"] {
        job.remove_line("door-0019", line).unwrap();
    }
    let (dollars, on) = hand_row(&mut job, "door-0019");
    assert_eq!(on, lines("door-0019", &["Casing and trim"]));
    assert_eq!(dollars, Some(120.0));
}
