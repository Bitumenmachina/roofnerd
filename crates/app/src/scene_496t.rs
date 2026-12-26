//! Contract 496T: a tee as wide as its run is picked before it, where the click is on both. The rig is `demos/teeoffw.md`'s run A:
//! 54 LF of 6 in round duct 8 ft up at 5 ft north, a 6 in branch at 12 ft east, and a tee where they meet, a ball 6 in across.

use bevy::ecs::system::RunSystemOnce;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::value::Status;

use super::*;

const HOW: Entered = Entered { status: Status::Known, source: "made-up plan" };

/// The picture of the job, the tee, and the run's piece west of it. With `deep`, the ducts are 6 in wide and that high.
fn rig(deep: Option<&str>) -> (Snapshot, crate::model::Show, String, String) {
    let mut doc = crate::build_doc("/nonexistent/s496t.json".to_string(), None).expect("a new job");
    let job = &mut doc.job;
    let level = ed::storey(job, "ground", "0 ft", "9 ft", HOW).expect("a level");
    let of = ed::segment_type(job, "the duct", Kind::Duct, "6 in", deep, HOW).expect("a type");
    let run = ed::runs(job, &level, Kind::Duct, &of, &[[0.0, 5.0], [54.0, 5.0]], "8 ft", None, HOW).expect("a run").remove(0);
    ed::runs(job, &level, Kind::Duct, &of, &[[12.0, 5.0], [12.0, 14.0]], "8 ft", None, HOW).expect("a branch");
    ed::fit_all(job, None, HOW).expect("a tee");
    let tee = job.order.iter().find(|e| job.world.get::<Kind>(**e) == Some(&Kind::Fitting)).and_then(|e| job.world.get::<buildos_world::Node>(*e)).expect("a tee").path.clone();
    job.derive();
    let show = doc.show.clone();
    let mut world = World::new();
    world.insert_resource(doc);
    world.init_resource::<Snapshot>();
    world.run_system_once(crate::model::refresh).expect("the job is worked");
    (world.remove_resource::<Snapshot>().expect("the picture"), show, tee, run)
}

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// From straight above: a click within 3 in of the tee's middle is on the tee, and one past that is on the run alone.
#[test]
fn a_click_on_both_is_for_the_tee_and_one_clear_of_it_for_the_run() {
    let (snap, show, tee, run) = rig(None);
    let on = |x: f64, y: f64| fitting_on(&show, &snap, &run, [x, y, 8.25], DOWN);
    assert_eq!(on(12.0, 5.0).as_deref(), Some(tee.as_str()));
    assert_eq!(on(11.8, 5.0).as_deref(), Some(tee.as_str()), "2.4 in off its middle");
    assert_eq!(on(11.7, 5.0), None, "3.6 in off its middle");
    assert_eq!(on(11.8, 5.2), None, "2.4 in each way is 3.4 in off: a ball, not a block");
    assert_eq!(on(6.0, 5.0), None);
}

/// In 3D the line of sight is what counts, not where it meets the duct: aslant, it meets the duct's side short of the tee and the tee
/// inside it. Along (3, 0, -4)/5 through the tee's middle, the duct's top is met 0.1875 ft west of it.
#[test]
fn aslant_the_line_of_sight_is_what_meets_the_tee() {
    let (snap, show, tee, run) = rig(None);
    let z = snap.drawn.iter().find_map(|p| match &p.shape { Shape::Run { a, .. } if p.path == run => Some(a[2]), _ => None }).expect("the run");
    let on = |x: f64| fitting_on(&show, &snap, &run, [x, 5.0, z + 0.25], [3.0, 0.0, -4.0]);
    assert_eq!(on(12.0 - 0.1875).as_deref(), Some(tee.as_str()));
    assert_eq!(on(12.0 + 0.25), None, "past it: straight down it would be on the edge, aslant it is clear");
}

/// A tee of rectangular duct is a block: its corner is on it. One not on show is not picked, nor is one through a thing that is no run.
#[test]
fn a_block_by_its_corners_and_only_what_is_on_show() {
    let (snap, mut show, tee, run) = rig(Some("4 in"));
    assert_eq!(fitting_on(&show, &snap, &run, [11.8, 5.2, 8.25], DOWN).as_deref(), Some(tee.as_str()));
    assert_eq!(fitting_on(&show, &snap, &run, [11.7, 5.0, 8.25], DOWN), None);
    assert_eq!(fitting_on(&show, &snap, &tee, [12.0, 5.0, 8.25], DOWN), None, "the tee itself is no run");
    show.toggle(snap.drawn.iter().find(|p| p.path == tee).expect("the tee").discipline);
    assert_eq!(fitting_on(&show, &snap, &run, [12.0, 5.0, 8.25], DOWN), None);
}
