//! Contract 490S point 5: a level whose height the model does not give is said in one line a builder can follow. The model is the made-up house of
//! `demos/ifc`, its two levels 9 ft apart floor to floor or whatever they are: the figure is read off the job.

use buildos_ifc::import;
use buildos_world::editing::Entered;
use buildos_world::value::Status;
use buildos_world::*;

#[test]
fn a_height_the_model_does_not_give_is_one_line() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../demos/ifc/made-up-house.ifc")).unwrap();
    let mut job = Job::new("A model in (not a real job)", "test", "test");
    let brought = import(&mut job, &bytes, "made-up-house.ifc", Entered { status: Status::Assumed, source: "a made-up model" }).unwrap();
    job.derive();
    let lowest = building::storey_totals(&mut job).into_iter().min_by(|a, b| a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX))).unwrap();
    let name = job.find(&lowest.path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap();
    let notes: Vec<&String> = brought.notes.iter().filter(|n| n.contains("floor to floor") || n.contains("floor of the level above")).collect();
    assert_eq!(notes.len(), 1, "{:#?}", brought.notes);
    assert!(notes[0].starts_with(&format!("no height given for \"{name}\": taken as ")) && notes[0].ends_with(", floor to floor"), "{}", notes[0]);
    assert!(notes[0].chars().count() <= 78, "{}", notes[0]);
}
