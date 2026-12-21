//! Call 400: a new job opened in the window starts with the starter's assemblies in it, every room and every roof priced by
//! its kind, and each card's first pick, all from one function of the model (`starter::start`). A second call changes
//! nothing. A made-up job; every name is invented.

use buildos_world::editing as ed;
use buildos_world::starter;
use buildos_world::value::Status;
use buildos_world::*;

fn assumed() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "made-up" }
}

fn names_of(job: &mut Job, kind: Kind) -> Vec<String> {
    let mut q = job.world.query::<(&Node, &Kind)>();
    let mut v: Vec<String> = q.iter(&job.world).filter(|(_, k)| **k == kind).map(|(n, _)| n.name.clone()).collect();
    v.sort();
    v
}

/// The starter as it stands: 47 assemblies (45 when the contract was written; contract 410D added two).
const ASSEMBLIES: usize = 47;

#[test]
fn a_new_job_starts_with_the_starters_assemblies_two_rules_and_four_picks() {
    let mut job = Job::new("A made-up start (not a real job)", "test", "2026-12-20");
    assert!(names_of(&mut job, Kind::Condition).is_empty());
    let s = starter::start(&mut job).expect("the start");
    assert_eq!(s.brought, ASSEMBLIES);
    assert_eq!(s.assemblies, ASSEMBLIES);
    assert_eq!(names_of(&mut job, Kind::Condition).len(), ASSEMBLIES);
    assert_eq!(s.rules, vec![(Kind::Room, "Room, hardwood floor".to_string()), (Kind::Roof, "Asphalt shingle roof, whole roof".to_string())]);
    let said = ed::kind_rules_said(&mut job);
    assert!(said.contains(&"rooms are priced as \"Room, hardwood floor\"".to_string()), "{said:?}");
    assert!(said.contains(&"roofs are priced as \"Asphalt shingle roof, whole roof\"".to_string()), "{said:?}");
    assert_eq!(
        s.picks,
        vec![("Wall", "Exterior wall, 2x6, lap siding".to_string()), ("Door", "Entry door".to_string()), ("Window", "Window".to_string()), ("Floor", "Slab on grade, 4 in".to_string())]
    );
}

#[test]
fn a_second_start_brings_nothing_in_twice_and_changes_nothing() {
    let mut job = Job::new("A made-up start (not a real job)", "test", "2026-12-20");
    let first = starter::start(&mut job).expect("the start");
    let before = file::save(&mut job);
    let again = starter::start(&mut job).expect("the start again");
    assert_eq!(again.brought, 0);
    assert_eq!(again.assemblies, ASSEMBLIES);
    assert_eq!(again.picks, first.picks);
    assert_eq!(file::save(&mut job), before);
    // And a job read back from its file starts the same: nothing in it twice.
    let (mut back, _) = file::load(&before).expect("the saved job");
    assert_eq!(starter::start(&mut back).expect("the start on the job read back").brought, 0);
    assert_eq!(file::save(&mut back), before);
}

#[test]
fn a_job_with_none_of_it_written_is_written_as_before() {
    // A job that never passed through the start says no rule for a kind and has no assembly.
    let mut job = Job::new("A made-up start (not a real job)", "test", "2026-12-20");
    assert!(ed::kind_rules_said(&mut job).is_empty());
    assert!(!file::save(&mut job).contains("Room, hardwood floor"));
}

/// Point 3: a type a card makes on a new job never takes an assembly's name. Assemblies and types are both the job's own,
/// under its root: a card's type is named for its pick and its size, and a name already taken is never given again.
#[test]
fn a_cards_type_on_a_new_job_never_shares_a_name_with_an_assembly() {
    let mut job = Job::new("A made-up start (not a real job)", "test", "2026-12-20");
    starter::start(&mut job).expect("the start");
    let assemblies = names_of(&mut job, Kind::Condition);
    ed::wall_type_priced(&mut job, "6 in", Some("Exterior wall, 2x6, lap siding"), assumed()).unwrap();
    ed::wall_type_priced(&mut job, "4 in", Some("Interior partition, 2x4"), assumed()).unwrap();
    ed::wall_type_priced(&mut job, "6 in", None, assumed()).unwrap();
    ed::opening_type_priced(&mut job, Kind::Door, "3 ft", "6' 8\"", Some("Entry door"), assumed()).unwrap();
    ed::opening_type_priced(&mut job, Kind::Window, "4 ft", "3 ft", Some("Window"), assumed()).unwrap();
    ed::floor_type_priced(&mut job, "4 in", Some("Slab on grade, 4 in"), assumed()).unwrap();
    ed::floor_type_priced(&mut job, "4 in", None, assumed()).unwrap();
    let types = names_of(&mut job, Kind::Type);
    assert_eq!(types.len(), 7, "{types:?}");
    for t in &types {
        assert!(!assemblies.contains(t), "the type {t:?} has an assembly's name");
    }
    assert!(types.contains(&"Slab on grade, 4 in thick".to_string()), "{types:?}"); // call 444: the size said once
    // A type named outright for an assembly is refused, and the job is as it was.
    let before = file::save(&mut job);
    assert!(ed::floor_type(&mut job, "Slab on grade, 4 in", "4 in", assumed()).is_err());
    assert_eq!(file::save(&mut job), before);
}
