//! Contract 542F: a device moved off its circuit says so, whatever verb moved it; a run taken out says what it leaves open; what has no
//! price is counted; a system goes by the name of its kind. The figures are worked by hand in demos/offcircuit.md; every name is made up.

use buildos_world::building::takeoff;
use buildos_world::copyback::{compare, copy_sent, take, Sent, Which};
use buildos_world::editing::{self as ed, Reading};
use buildos_world::file::{load, save};
use buildos_world::value::Status;
use buildos_world::*;

const K: ed::Entered = ed::Entered { status: Status::Known, source: "made-up" };
const HEIGHT: &str = "height above its level";
const RECEPTACLE: &str = "receptacle, living";
const POWER: &str = "its power connection stayed behind: 1 open end";
const LAVATORY: &str = "its cold, hot and waste connections stayed behind: 3 open ends";

fn path_of(job: &mut Job, name: &str) -> String {
    ed::thing_named(job, name, ed::Wanted::Any).unwrap()
}

/// What a copy did, as `compare` says it and as `take` says it of all of it.
fn came_back(does: impl Fn(&mut Job)) -> (String, String) {
    let mut job = sample::house_priced();
    let mut copy = load(&copy_sent(&mut job, "Sparks Electric", Sent::Unpriced).unwrap().text).unwrap().0;
    does(&mut copy);
    let said = compare(&mut job, &mut copy).unwrap().lines().join("\n");
    let taken = take(&mut job, &mut copy, &Which::All).unwrap().lines().join("\n");
    (said, taken)
}

fn measured(job: &mut Job, name: &str, height: &str) -> String {
    let path = path_of(job, name);
    ed::measure(job, &path, HEIGHT, Reading::Length(height), None, "Sparks").unwrap().also.join("\n")
}

/// The open ends of a system, and the places a run passes over a connection.
fn joined(job: &mut Job, system: &str) -> (Vec<String>, Vec<(String, Option<String>)>) {
    let t = takeoff(job).into_iter().find(|t| t.name == system).unwrap();
    (t.joined.open.iter().map(|o| o.said.clone()).collect(), t.joined.over_connection.iter().map(|o| (o.said.clone(), o.past.clone())).collect())
}

#[test]
fn one_a_receptacle_raised_off_its_cable_says_so_everywhere() {
    let mut job = sample::house();
    assert_eq!(joined(&mut job, "Power"), (vec!["service entrance, piece 2 of 2: its second end".to_string()], vec![]));
    let said = measured(&mut job, RECEPTACLE, "18 in");
    assert_eq!(said.matches(POWER).count(), 1, "{said}");
    assert!(said.contains("receptacle, living no longer meets living circuit, piece 4 of 4: it is where it was and did not move with it"), "{said}");
    // The cable's end is open, and the takeoff does not say the cable is joined where it passes the box.
    let (open, over) = joined(&mut job, "Power");
    assert_eq!(open, ["service entrance, piece 2 of 2: its second end", "living circuit, piece 4 of 4: its second end"]);
    assert_eq!(over, [("living circuit, piece 4 of 4 passes over receptacle, living's Power connection".to_string(), Some("no end of it is there, and its second end is open".to_string()))]);
    // Raised again, it left nothing more.
    assert!(!measured(&mut job, RECEPTACLE, "19 in").contains("stayed behind"));
    let (said, taken) = came_back(|copy| drop(measured(copy, RECEPTACLE, "18 in")));
    assert_eq!(said.matches(POWER).count(), 1, "{said}");
    assert!(taken.contains(&format!("receptacle, living: {POWER}")), "{taken}");
}

#[test]
fn one_a_height_is_measured_and_not_set() {
    let mut job = sample::house();
    let path = path_of(&mut job, RECEPTACLE);
    let before = save(&mut job);
    let why = job.set_on_line(&path, HEIGHT.replace(' ', "_").as_str(), None, Some("18 in"), Status::Known, "made-up").unwrap_err();
    assert!(why.contains("is a measurement: measure <job>"), "{why}");
    assert_eq!(save(&mut job), before);
}

#[test]
fn one_moved_turned_and_through_the_fields_sheet() {
    let mut job = sample::house();
    let path = path_of(&mut job, RECEPTACLE);
    let moved = ed::move_wall(&mut job, &path, 1.0, 0.0, K, false).unwrap();
    assert_eq!(moved.said(), [POWER]);
    // A lavatory's connections are off its middle: turned end for end, all three leave their pipes.
    let mut job = sample::house();
    let path = path_of(&mut job, "lavatory 1");
    assert_eq!(ed::turn_said(&mut job, &path, 180.0, K).unwrap(), (180.0, Some(LAVATORY.to_string())));
    let mut job = sample::house();
    let table: Vec<Vec<String>> = [["Reference", "As found", "Measured by", "On"], ["271 height above its level", "18 in", "Sam", "2026-12-20"]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
    let brought = fieldsheet::bring(&mut job, &table, &[1, 2], "yard.csv", true).unwrap();
    assert_eq!(format!("{brought:?}").matches(POWER).count(), 1, "{brought:?}");
}

#[test]
fn one_a_register_and_a_lavatory_say_it_the_same_way() {
    let mut job = sample::house();
    let path = path_of(&mut job, "register, living west");
    let supply = "its supply connection stayed behind: 1 open end";
    assert_eq!(ed::move_wall(&mut job, &path, 1.0, 0.0, K, false).unwrap().said(), [supply]);
    assert!(measured(&mut sample::house(), "register, living west", "8 ft").contains(supply));
    assert!(measured(&mut sample::house(), "lavatory 1", "36 in").contains(LAVATORY));
    let (said, taken) = came_back(|copy| drop(measured(copy, "lavatory 1", "36 in")));
    assert!(said.contains(LAVATORY) && taken.contains(&format!("lavatory 1: {LAVATORY}")), "{said}\n{taken}");
    // An elbow moved off its two pipes.
    let mut job = sample::house();
    let path = path_of(&mut job, "cold main to the baths, elbow 1");
    assert_eq!(ed::move_wall(&mut job, &path, 1.0, 1.0, K, false).unwrap().said(), ["its 2 connections stayed behind: 2 open ends"]);
}

#[test]
fn one_a_run_that_goes_through_with_both_ends_joined_is_joined_still() {
    // A cable on from the box's cable down to a second receptacle: the raised one has the circuit through it.
    let mut job = sample::house();
    measured(&mut job, RECEPTACLE, "18 in");
    let (second, cable) = (path_of(&mut job, RECEPTACLE), path_of(&mut job, "living circuit, piece 4 of 4"));
    let _ = second;
    let e = job.find(&cable).unwrap();
    let run = job.world.get::<Segment>(e).unwrap().clone();
    let (level, ty) = (job.world.get::<Node>(e).unwrap().parent.clone().unwrap(), run.type_name.value.clone().unwrap());
    let end = run.line_ft().unwrap()[1];
    let foot = run.offsets_ft().unwrap().1;
    let on = path_of(&mut job, "Power");
    let more = ed::runs(&mut job, &level, Kind::Cable, &ty, &[end, [end[0] + 3.0, end[1]]], &format!("{foot} ft"), Some(&on), K).unwrap();
    assert_eq!(more.len(), 1);
    let (_, over) = joined(&mut job, "Power");
    assert_eq!(over, [("living circuit, piece 4 of 4 passes over receptacle, living's Power connection".to_string(), None)]);
}

#[test]
fn two_a_run_taken_out_says_what_it_leaves_open() {
    let cold = "water closet 1: its cold connection is open: 1 open end";
    let out = |job: &mut Job, name: &str| {
        let path = path_of(job, name);
        let mut before = view::estimate(job);
        ed::take_out(job, &path, &mut before).unwrap().said
    };
    assert_eq!(out(&mut sample::house(), "cold to water closet 1"), [cold]);
    let (said, taken) = came_back(|copy| drop(out(copy, "cold to water closet 1")));
    assert_eq!(said.matches(cold).count(), 1, "{said}");
    assert_eq!(taken.matches(cold).count(), 1, "{taken}");
    // The last piece of a circuit: the end of the piece before it, and the box it fed.
    assert_eq!(out(&mut sample::house(), "living circuit, piece 4 of 4"), ["living circuit, piece 3 of 4: its second end is open: 1 open end", "receptacle, living: its power connection is open: 1 open end"]);
    // The pipe and the fixture on it both taken out: nothing is left open.
    let (said, taken) = came_back(|copy| {
        out(copy, "cold to water closet 1");
        out(copy, "water closet 1");
    });
    assert!(!said.contains("its cold connection") && !taken.contains("its cold connection"), "{said}\n{taken}");
}

fn copied(job: &mut Job) -> String {
    let path = path_of(job, "receptacle, kitchen");
    ed::copy_by(job, &path, -6.0, 0.0, K).unwrap().made.remove(0)
}

#[test]
fn three_and_four_a_copied_receptacle_with_no_price_is_counted() {
    let rule = |job: &mut Job| export::receptacles_said(job).unwrap();
    assert_eq!(rule(&mut sample::house_priced()), "Receptacles: 2 drawn and priced; the rooms' rule counts 50");
    // Copied in the job itself it carries its price.
    let mut job = sample::house_priced();
    copied(&mut job);
    assert_eq!(rule(&mut job), "Receptacles: 3 drawn and priced; the rooms' rule counts 50");
    let mut job = sample::house_priced();
    let mut copy = load(&copy_sent(&mut job, "Sparks Electric", Sent::Unpriced).unwrap().text).unwrap().0;
    // Sent without the price, the copy's own words do not say the builder has none.
    assert_eq!(rule(&mut copy), "Receptacles: 2 drawn and priced; the rooms' rule counts 50");
    copied(&mut copy);
    let said = compare(&mut job, &mut copy).unwrap();
    assert_eq!(said.added_no_price, 1);
    assert!(said.lines().contains(&"  added work with no price: 1 thing".to_string()));
    assert!(take(&mut job, &mut copy, &Which::All).unwrap().lines().iter().any(|l| l.ends_with("; 1 thing added has no price yet")));
    assert_eq!(rule(&mut job), "Receptacles: 3 drawn, 2 priced; the rooms' rule counts 50");
}

#[test]
fn four_three_things_added_three_ways_are_three() {
    let (said, taken) = came_back(|copy| {
        let (level, power, ty) = (path_of(copy, "first floor"), path_of(copy, "Power"), path_of(copy, "Cable 0.4 in round, assumed"));
        ed::runs(copy, &level, Kind::Cable, &ty, &[[2.0, 3.0], [21.0, 3.0]], "8 ft", Some(&power), K).unwrap();
        ed::place(copy, &level, Kind::Fixture, "Switch", [20.0, 0.3], "48 in", None, Some(&power), K).unwrap();
        copied(copy);
    });
    assert!(said.contains("added work with no price: 3 things"), "{said}");
    assert!(taken.contains("; 3 things added have no price yet"), "{taken}");
}

#[test]
fn five_a_system_goes_by_the_name_of_its_kind() {
    const SYSTEM: ed::Wanted = ed::Wanted::Of(&[Kind::System]);
    let mut job = sample::house_priced();
    let cold = path_of(&mut job, "Cold water");
    for typed in ["Domestic Cold Water", "domestic cold water", "Cold water"] {
        assert_eq!(ed::thing_named(&mut job, typed, SYSTEM).unwrap(), cold, "{typed}");
    }
    let level = path_of(&mut job, "first floor");
    let hung = |job: &mut Job, typed: &str| {
        let on = ed::thing_named(job, typed, SYSTEM)?;
        ed::place(job, &level, Kind::Fixture, "hose bibb", [0.0, 10.0], "2 ft", None, Some(&on), K)
    };
    hung(&mut job, "Domestic Cold Water").unwrap();
    // Of a kind the job has none of, and of one it has two of: refused, with the systems it has.
    let have = r#"it has "Supply air", "Return air", "Refrigerant", "Cold water", "Hot water", "Sanitary", "Vent", "Power", "Lighting""#;
    let why = hung(&mut job, "Exhaust Air").unwrap_err();
    assert!(why.contains(&format!("\"Exhaust Air\", which is not a system in this job: {have}")), "{why}");
    ed::system(&mut job, "Cold, upstairs", "Domestic Cold Water").unwrap();
    let why = hung(&mut job, "Domestic Cold Water").unwrap_err();
    assert!(why.contains(&format!("\"Domestic Cold Water\", which is not a system in this job: {have}, \"Cold, upstairs\"")), "{why}");
    // One whose own name it is comes first.
    let named = ed::system(&mut job, "Domestic Cold Water", "Domestic Cold Water").unwrap();
    assert_eq!(ed::thing_named(&mut job, "Domestic Cold Water", SYSTEM).unwrap(), named);
}
