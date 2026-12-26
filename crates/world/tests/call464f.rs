//! A wall's finish is measured on its face (call 464, contract 464F): a job saved before its faces were figured reads as it did.
//! The hand figures of the faces are in `demos/wallface.md`.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::{file, Job, Status};

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "made-up" }
}

/// A 40 ft by 28 ft box of 6 in walls on their center lines, 9 ft: each long wall 40.5 LF outside and 39.5 LF inside.
fn box_house() -> (Job, Vec<String>) {
    let mut job = Job::new("Faces (not a real job)", "test", "2026-12-25");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let w6 = ed::wall_type(&mut job, "w6", "6 in", known()).unwrap();
    let walls = ed::walls(&mut job, &level, &w6, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, Top::Height("9 ft"), known()).unwrap();
    job.derive();
    (job, walls)
}

fn figure(job: &mut Job, wall: &str, name: &str) -> Option<f64> {
    let e = job.find(wall).unwrap();
    job.world.get::<buildos_world::Measure>(e).unwrap().0.get(name).and_then(|d| d.value)
}

#[test]
fn a_long_wall_has_its_faces_by_hand() {
    let (mut job, walls) = box_house();
    assert_eq!(figure(&mut job, &walls[0], "outside_length"), Some(40.5));
    assert_eq!(figure(&mut job, &walls[0], "inside_length"), Some(39.5));
    assert_eq!(figure(&mut job, &walls[0], "outside_net_area"), Some(364.5));
    assert_eq!(figure(&mut job, &walls[0], "inside_net_area"), Some(355.5));
    assert_eq!(figure(&mut job, &walls[0], "net_area"), Some(360.0));
}

#[test]
fn a_job_saved_before_the_faces_reads_without_a_complaint() {
    let (mut job, walls) = box_house();
    let mut old: serde_json::Value = serde_json::from_str(&file::save(&mut job)).unwrap();
    let mut taken = 0;
    strip(&mut old, &mut taken);
    assert!(taken >= 4 * 7, "the face figures are taken out of the file, {taken}");
    let (mut back, report) = file::load(&old.to_string()).unwrap();
    assert!(report.stale.is_empty(), "{:?}", report.stale);
    back.derive();
    assert_eq!(figure(&mut back, &walls[0], "outside_length"), Some(40.5));
}

fn strip(v: &mut serde_json::Value, taken: &mut usize) {
    match v {
        serde_json::Value::Object(o) => {
            for name in ["outside_length", "outside_area", "outside_net_area", "inside_length", "inside_area", "inside_net_area", "both_faces_net_area"] {
                *taken += usize::from(o.remove(name).is_some());
            }
            o.values_mut().for_each(|x| strip(x, taken));
        }
        serde_json::Value::Array(a) => a.iter_mut().for_each(|x| strip(x, taken)),
        _ => {}
    }
}
