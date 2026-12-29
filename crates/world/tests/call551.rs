//! Call 551 (contract 543M, ruling 1): a roof's eave height that was measured is not worked again from the overhang measured after
//! it. `demos/tworeadings.md` has the figures by hand; every figure is made up.

mod common;

use buildos_world::editing::{measure, Reading};
use buildos_world::sample::sample;
use buildos_world::value::Status;
use buildos_world::{measured, solve, Footprint, Job, Len, Rise, Val};

/// A hip roof 26 ft by 18 ft at the eave line, 6:12, the eaves at 8 ft and the overhang 1 ft, all Assumed.
fn drawn() -> (Job, String) {
    let mut job = sample();
    let mut roof = common::footprint(vec![[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]], &[Rise::Pitch(6.0); 4], 8.0);
    roof.points.status = Status::Assumed;
    roof.eave_height = Val::assumed(Len::One(8.0), "ft", "made-up plan");
    roof.overhang = Some(Val::assumed(Len::One(1.0), "ft", "made-up plan"));
    let (path, _) = solve::new_roof(&mut job, "house", roof).unwrap();
    (job, path)
}

fn eave(job: &mut Job, path: &str) -> (f64, Status) {
    let e = job.find(path).unwrap();
    let roof = job.world.get::<Footprint>(e).unwrap();
    (roof.eave_height.feet().unwrap(), roof.eave_height.status)
}

fn taped(job: &mut Job, path: &str, what: &str, read: &str) -> Vec<String> {
    measured::on_day(job, "2026-12-20", |job| measure(job, path, what, Reading::Length(read), None, "JM with a tape")).unwrap().also
}

#[test]
fn an_eave_height_that_was_taped_stands_when_the_overhang_is_taped_after_it() {
    let (mut job, path) = drawn();
    taped(&mut job, &path, "eave height", "8 ft 2 in");
    let also = taped(&mut job, &path, "overhang", "1 ft 4 in");
    assert_eq!(also[0], "The eave line moved 4 in out; eave height stays 8 ft 2 in as measured: the roof is 2 in higher at the walls");
    let (ft, status) = eave(&mut job, &path);
    assert!((ft - (8.0 + 2.0 / 12.0)).abs() < 1.0e-9, "{ft}");
    assert_eq!(status, Status::Known);
    // And back in: still as taped, and the roof lower at the walls.
    let also = taped(&mut job, &path, "overhang", "1 ft");
    assert_eq!(also[0], "The eave line moved 4 in in; eave height stays 8 ft 2 in as measured: the roof is 2 in lower at the walls");
    assert_eq!(eave(&mut job, &path), (8.0 + 2.0 / 12.0, Status::Known));
}

#[test]
fn an_eave_height_nobody_taped_is_carried_with_the_overhang() {
    let (mut job, path) = drawn();
    let also = taped(&mut job, &path, "overhang", "1 ft 4 in");
    assert_eq!(also[0], "The eave line moved 4 in out; eave height 7 ft 10 in, was 8 ft");
    let (ft, status) = eave(&mut job, &path);
    assert!((ft - (8.0 - 2.0 / 12.0)).abs() < 1.0e-6, "{ft}");
    assert_eq!(status, Status::Assumed);
}

#[test]
fn an_eave_height_found_as_drawn_stands_too() {
    let (mut job, path) = drawn();
    measure(&mut job, &path, "eave height", Reading::Same, None, "JM with a tape").unwrap();
    let also = taped(&mut job, &path, "overhang", "1 ft 4 in");
    assert_eq!(also[0], "The eave line moved 4 in out; eave height stays 8 ft as measured: the roof is 2 in higher at the walls");
    assert_eq!(eave(&mut job, &path), (8.0, Status::Known));
}
