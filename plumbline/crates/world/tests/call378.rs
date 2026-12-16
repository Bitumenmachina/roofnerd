//! Call 378: what a tool draws is priced as its card says. The type of a size and a make-up: found where the job has one,
//! made and its rule said where it has none; "not priced" finds or makes the type of that size with no rule; an assembly
//! that does not go on the kind is refused in the model's words and nothing is made. A made-up job; every name and figure
//! is invented.

use plumbline_world::editing as ed;
use plumbline_world::tables;
use plumbline_world::value::Status;
use plumbline_world::*;

const LAP: &str = "Exterior wall, 2x6, lap siding";
const BRICK: &str = "Exterior wall, 2x6, brick veneer";
const ROOM: &str = "Room, hardwood floor";

fn assumed() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "made-up" }
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| {
            let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
            for c in line.chars() {
                match (c, quoted) {
                    ('"', _) => quoted = !quoted,
                    (',', false) => out.push(std::mem::take(&mut cell)),
                    (c, _) => cell.push(c),
                }
            }
            out.push(cell);
            out
        })
        .collect()
}

/// An empty made-up job with the starter's assemblies and one storey 9 ft high.
fn empty() -> (Job, String) {
    let mut job = Job::new("A made-up house (not a real job)", "test", "2026-12-16");
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", assumed()).unwrap();
    job.derive();
    (job, level)
}

/// Each type's name and rule, by kind of type, sorted by name.
fn wall_types(job: &mut Job) -> Vec<(String, Option<String>)> {
    let mut q = job.world.query::<(&Node, &WallType)>();
    let mut v: Vec<(String, Option<String>)> = q.iter(&job.world).map(|(n, t)| (n.name.clone(), t.priced_as.clone())).collect();
    v.sort();
    v
}

fn opening_types(job: &mut Job) -> Vec<(String, Option<String>)> {
    let mut q = job.world.query::<(&Node, &OpeningType)>();
    let mut v: Vec<(String, Option<String>)> = q.iter(&job.world).map(|(n, t)| (n.name.clone(), t.priced_as.clone())).collect();
    v.sort();
    v
}

fn floor_types(job: &mut Job) -> Vec<(String, Option<String>)> {
    let mut q = job.world.query::<(&Node, &FloorType)>();
    let mut v: Vec<(String, Option<String>)> = q.iter(&job.world).map(|(n, t)| (n.name.clone(), t.priced_as.clone())).collect();
    v.sort();
    v
}

fn condition(job: &mut Job, path: &str) -> Option<String> {
    let e = job.find(path).unwrap();
    job.world.get::<components::Condition>(e).and_then(|c| c.0.value.clone())
}

fn name_of(job: &mut Job, path: &str) -> String {
    let e = job.find(path).unwrap();
    job.world.get::<Node>(e).unwrap().name.clone()
}

/// A wall 20 ft long on the storey, of this type, at this offset north.
fn wall(job: &mut Job, level: &str, t: &str, y: f64) -> String {
    ed::walls(job, level, t, &[[0.0, y], [20.0, y]], false, ed::Top::Height("9 ft"), assumed()).unwrap().remove(0)
}

/// The estimate's lines on one thing: description and quantity.
fn lines_on(job: &mut Job, path: &str) -> Vec<(String, Option<f64>, String)> {
    view::estimate(job).lines.into_iter().filter(|l| l.element == path || l.path == path || l.path.starts_with(&format!("{path}/"))).map(|l| (l.description, l.quantity.value, l.quantity.unit)).collect()
}

#[test]
fn a_wall_type_of_a_size_and_a_make_up_is_made_once_and_found_after() {
    let (mut job, level) = empty();
    let lap = ed::wall_type_priced(&mut job, "6 in", Some(LAP), assumed()).unwrap();
    assert_eq!(name_of(&mut job, &lap), format!("{LAP}, 6 in"));
    assert_eq!(ed::type_rule_said(&mut job, &lap).as_deref(), Some(LAP));
    // Asked again, in other capitals: the same type, nothing new.
    let again = ed::wall_type_priced(&mut job, "6 in", Some("exterior wall, 2x6, LAP SIDING"), assumed()).unwrap();
    assert_eq!(again, lap);
    assert_eq!(wall_types(&mut job).len(), 1);
    // A wall drawn of it is priced as it, by its type: 20 ft by 9 ft is 180 SF of siding.
    let w1 = wall(&mut job, &level, &lap, 0.0);
    job.derive();
    assert_eq!(condition(&mut job, &w1).as_deref(), Some(LAP));
    let said = ed::drawn_said(&mut job, std::slice::from_ref(&w1));
    assert_eq!(said, vec![format!("priced as {LAP:?}, by its type \"{LAP}, 6 in\"")]);
    let siding: Vec<_> = lines_on(&mut job, &w1).into_iter().filter(|l| l.0.to_lowercase().contains("lap siding")).collect();
    assert!(!siding.is_empty(), "{:?}", lines_on(&mut job, &w1));
    assert!(siding.iter().any(|l| l.1.is_some_and(|q| (q - 180.0).abs() < 1e-6) && l.2 == "SF"), "{siding:?}");
}

#[test]
fn two_make_ups_at_one_thickness_are_two_types() {
    let (mut job, level) = empty();
    let lap = ed::wall_type_priced(&mut job, "6 in", Some(LAP), assumed()).unwrap();
    let w1 = wall(&mut job, &level, &lap, 0.0);
    job.derive();
    let before = lines_on(&mut job, &w1);
    let brick = ed::wall_type_priced(&mut job, "6 in", Some(BRICK), assumed()).unwrap();
    assert_ne!(brick, lap);
    assert_eq!(name_of(&mut job, &brick), format!("{BRICK}, 6 in"));
    let w3 = wall(&mut job, &level, &brick, 10.0);
    job.derive();
    assert_eq!(condition(&mut job, &w3).as_deref(), Some(BRICK));
    assert_eq!(wall_types(&mut job), vec![(format!("{BRICK}, 6 in"), Some(BRICK.to_string())), (format!("{LAP}, 6 in"), Some(LAP.to_string()))]);
    // The first wall is as it was, line for line.
    assert_eq!(lines_on(&mut job, &w1), before);
    assert!(lines_on(&mut job, &w3).iter().all(|l| !l.0.to_lowercase().contains("lap siding")));
}

#[test]
fn not_priced_finds_or_makes_the_type_of_that_size_with_no_rule() {
    let (mut job, level) = empty();
    let lap = ed::wall_type_priced(&mut job, "6 in", Some(LAP), assumed()).unwrap();
    let none = ed::wall_type_priced(&mut job, "6 in", None, assumed()).unwrap();
    assert_ne!(none, lap);
    assert_eq!(name_of(&mut job, &none), "6 in wall");
    assert_eq!(ed::type_rule_said(&mut job, &none), None);
    assert_eq!(ed::wall_type_priced(&mut job, "6 in", None, assumed()).unwrap(), none);
    // An empty name is no rule.
    assert_eq!(ed::wall_type_priced(&mut job, "6 in", Some("  "), assumed()).unwrap(), none);
    let w = wall(&mut job, &level, &none, 0.0);
    let priced = wall(&mut job, &level, &lap, 10.0);
    job.derive();
    assert_eq!(condition(&mut job, &w), None);
    // The wall in no line is the one the model names as not priced (call 381): one path, and as many as the groups count.
    assert_eq!(view::not_priced_paths(&mut job), vec![w.clone()]);
    assert_ne!(w, priced);
    assert_eq!(view::not_priced_groups(&mut job).iter().map(|g| g.count).sum::<usize>(), 1);
    // A type of the size found by thickness alone and priced later is not "not priced".
    let (mut job, _) = empty();
    let old = ed::wall_type_for(&mut job, "6 in", assumed()).unwrap();
    ed::type_priced_as(&mut job, &old, Some(LAP)).unwrap();
    let none = ed::wall_type_priced(&mut job, "6 in", None, assumed()).unwrap();
    assert_ne!(none, old);
    assert_eq!(name_of(&mut job, &none), "6 in wall 2");
    // And a priced one asked for finds it, though its name is the size's alone.
    assert_eq!(ed::wall_type_priced(&mut job, "6 in", Some(LAP), assumed()).unwrap(), old);
}

#[test]
fn an_assembly_that_is_not_the_jobs_or_not_for_the_kind_is_refused_and_nothing_is_made() {
    let (mut job, _) = empty();
    let before = file::save(&mut job);
    let why = ed::wall_type_priced(&mut job, "6 in", Some(ROOM), assumed()).unwrap_err();
    assert!(why.contains(ROOM) && why.contains("not a wall"), "{why}");
    assert_eq!(wall_types(&mut job), vec![]);
    let why = ed::wall_type_priced(&mut job, "6 in", Some("A wall nobody made"), assumed()).unwrap_err();
    assert!(why.contains("no assembly"), "{why}");
    assert_eq!(wall_types(&mut job), vec![]);
    let why = ed::opening_type_priced(&mut job, Kind::Door, "3 ft", "6 ft 8 in", Some(LAP), assumed()).unwrap_err();
    assert!(why.contains(LAP), "{why}");
    assert_eq!(opening_types(&mut job), vec![]);
    let why = ed::floor_type_priced(&mut job, "4 in", Some("Interior door"), assumed()).unwrap_err();
    assert!(why.contains("Interior door"), "{why}");
    assert_eq!(floor_types(&mut job), vec![]);
    // A size that is no length is refused before anything.
    assert!(ed::wall_type_priced(&mut job, "six", Some(LAP), assumed()).is_err());
    assert_eq!(file::save(&mut job), before);
}

#[test]
fn a_door_a_window_and_a_floor_the_same_way() {
    let (mut job, _) = empty();
    let door = ed::opening_type_priced(&mut job, Kind::Door, "3 ft", "6' 8\"", Some("Interior door"), assumed()).unwrap();
    assert_eq!(name_of(&mut job, &door), "Interior door, 3 ft by 6' 8\"");
    assert_eq!(ed::type_rule_said(&mut job, &door).as_deref(), Some("Interior door"));
    assert_eq!(ed::opening_type_priced(&mut job, Kind::Door, "3 ft", "6 ft 8 in", Some("Interior door"), assumed()).unwrap(), door);
    // A window of the same size is a window type, not the door's.
    let window = ed::opening_type_priced(&mut job, Kind::Window, "3 ft", "6' 8\"", Some("Window"), assumed()).unwrap();
    assert_ne!(window, door);
    assert_eq!(ed::type_rule_said(&mut job, &window).as_deref(), Some("Window"));
    let plain = ed::opening_type_priced(&mut job, Kind::Door, "3 ft", "6' 8\"", None, assumed()).unwrap();
    assert_eq!(name_of(&mut job, &plain), "door 3 ft by 6' 8\"");
    let floor = ed::floor_type_priced(&mut job, "4 in", Some("Framed floor"), assumed()).unwrap();
    assert_eq!(name_of(&mut job, &floor), "Framed floor, 4 in");
    assert_eq!(ed::type_rule_said(&mut job, &floor).as_deref(), Some("Framed floor"));
    assert_eq!(ed::floor_type_priced(&mut job, "4 in", Some("Framed floor"), assumed()).unwrap(), floor);
    let bare = ed::floor_type_priced(&mut job, "4 in", None, assumed()).unwrap();
    assert_eq!(name_of(&mut job, &bare), "floor 4 in");
}

#[test]
fn the_card_left_alone_reads_what_the_type_of_the_size_is_priced_as() {
    let (mut job, _) = empty();
    // No type of the size: it reads nothing, and nothing is made by reading it.
    assert_eq!(ed::wall_type_priced_now(&mut job, "6 in", assumed()).unwrap(), None);
    assert_eq!(wall_types(&mut job), vec![]);
    let lap = ed::wall_type_priced(&mut job, "6 in", Some(LAP), assumed()).unwrap();
    ed::wall_type_priced(&mut job, "6 in", Some(BRICK), assumed()).unwrap();
    ed::wall_type_priced(&mut job, "6 in", None, assumed()).unwrap();
    // It is the type `wall_type_for` finds, and what that one is priced as.
    assert_eq!(ed::wall_type_for(&mut job, "6 in", assumed()).unwrap(), lap);
    assert_eq!(ed::wall_type_priced_now(&mut job, "6 in", assumed()).unwrap().as_deref(), Some(LAP));
    assert_eq!(ed::wall_type_priced_now(&mut job, "4 in", assumed()).unwrap(), None);
    assert!(ed::wall_type_priced_now(&mut job, "six", assumed()).is_err());
    let door = ed::opening_type_priced(&mut job, Kind::Door, "3 ft", "6' 8\"", Some("Interior door"), assumed()).unwrap();
    assert_eq!(ed::opening_type_for(&mut job, Kind::Door, "3 ft", "6' 8\"", assumed()).unwrap(), door);
    assert_eq!(ed::opening_type_priced_now(&mut job, Kind::Door, "3 ft", "6' 8\"", assumed()).unwrap().as_deref(), Some("Interior door"));
    assert_eq!(ed::opening_type_priced_now(&mut job, Kind::Window, "3 ft", "6' 8\"", assumed()).unwrap(), None);
    ed::floor_type_priced(&mut job, "4 in", Some("Framed floor"), assumed()).unwrap();
    assert_eq!(ed::floor_type_priced_now(&mut job, "4 in", assumed()).unwrap().as_deref(), Some("Framed floor"));
    let n = wall_types(&mut job).len() + opening_types(&mut job).len() + floor_types(&mut job).len();
    ed::wall_type_priced_now(&mut job, "8 in", assumed()).unwrap();
    ed::opening_type_priced_now(&mut job, Kind::Window, "4 ft", "3 ft", assumed()).unwrap();
    ed::floor_type_priced_now(&mut job, "12 in", assumed()).unwrap();
    assert_eq!(wall_types(&mut job).len() + opening_types(&mut job).len() + floor_types(&mut job).len(), n);
}

/// Call 380, found beside this piece: a wall drawn at the width of a footing's type was given the footing's type (the
/// first of that size by path) and then refused, a type made for footings not being drawn as a wall. A wall's type found
/// by its size is never a footing's: the wall gets a wall type of its own, and the card reads that one.
#[test]
fn a_wall_at_a_footings_width_gets_a_wall_type_of_its_own() {
    let (mut job, level) = empty();
    let footing = ed::footing_type(&mut job, "16 in footing", "16 in", assumed()).unwrap();
    let t = ed::wall_type_for(&mut job, "16 in", assumed()).unwrap();
    assert_ne!(t, footing);
    assert_eq!(name_of(&mut job, &t), "16 in wall");
    wall(&mut job, &level, &t, 0.0);
    assert_eq!(ed::wall_type_priced_now(&mut job, "16 in", assumed()).unwrap(), None);
    // Priced as the card says, the same: the footing's type is not the one found.
    let lap = ed::wall_type_priced(&mut job, "16 in", Some(LAP), assumed()).unwrap();
    assert_ne!(lap, footing);
    wall(&mut job, &level, &lap, 10.0);
    // And the card left alone reads the first wall type of the size, not the footing's.
    ed::type_priced_as(&mut job, &footing, None).unwrap();
    assert_eq!(ed::wall_type_priced_now(&mut job, "16 in", assumed()).unwrap(), None);
}
