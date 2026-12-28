//! Contract 533G: a thing is taken by the name the program prints. Each refusal the judges of 2026-12-28 met, by their commands;
//! a name of two things listed; a name of nothing. A made-up house.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");

fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN).args(args).output().unwrap();
    (out.status.code().unwrap_or(-1), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn ok(args: &[&str]) -> String {
    let (rc, said) = run(args);
    assert_eq!(rc, 0, "{args:?}: {said}");
    said
}

fn refused(args: &[&str]) -> String {
    let (rc, said) = run(args);
    assert_ne!(rc, 0, "{args:?} was taken: {said}");
    said
}

const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];

fn drawn(args: &[&str]) -> String {
    ok(&args.iter().chain(A.iter()).copied().collect::<Vec<_>>())
}

/// Two levels, a named wall type, floor type and door type, four walls, a floor, a room "bath" on each level and one lavatory.
fn house(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("buildos-533g-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let j = d.join("h.json").to_string_lossy().to_string();
    ok(&["new", &j, "A made-up house (not a real job)"]);
    drawn(&["level", &j, "First floor", "--elevation", "0 ft", "--height", "9 ft"]);
    drawn(&["level", &j, "Upper", "--elevation", "10 ft", "--height", "8 ft"]);
    drawn(&["type", &j, "wall", "Stud 6", "--thickness", "6 in"]);
    drawn(&["type", &j, "floor", "F", "--thickness", "4 in"]);
    drawn(&["type", &j, "door", "3068", "--width", "3 ft", "--height", "6 ft 8 in"]);
    drawn(&["wall", &j, "first floor", "stud 6", "--points", "0,0 32,0 32,24 0,24", "--closed", "--height", "9 ft"]);
    drawn(&["wall", &j, "Upper", "Stud 6", "--points", "0,0 32,0 32,24 0,24", "--closed", "--height", "8 ft"]);
    drawn(&["room", &j, "First floor", "bath", "--at", "8,8"]);
    drawn(&["room", &j, "upper", "bath", "--at", "8,8"]);
    drawn(&["place", &j, "First floor", "fixture", "lavatory", "--at", "4,4", "--offset", "0 ft", "--size", "2,2,3"]);
    j
}

/// The number of the first thing `find` prints with this name.
fn number_of(j: &str, name: &str) -> String {
    let found = ok(&["find", j, name]);
    let line = found.lines().find(|l| l.trim_start().starts_with(&format!("{name} ["))).unwrap_or_else(|| panic!("{found}"));
    line.split_once('[').unwrap().1.split_once(']').unwrap().0.to_string()
}

/// Finding 5: a floor type by its name, and a level by its name.
#[test]
fn a_floor_type_and_a_level_are_taken_by_name() {
    let j = house("floor");
    let said = drawn(&["floor", &j, "First floor", "F", "--walls"]);
    assert!(said.contains("a floor on level-"), "{said}");
    let shown = ok(&["show", &j, "First floor"]);
    assert!(shown.contains("[level]"), "{shown}");
    let shown = ok(&["show", &j, "\"f\""]);
    assert!(shown.contains("F  [type]"), "{shown}");
}

/// Finding 12: the names the program prints are taken by move, size, set, copy, remove and show.
#[test]
fn a_thing_is_taken_by_the_name_the_program_prints() {
    let j = house("print");
    let lav = number_of(&j, "lavatory");
    assert!(lav.starts_with("fixture-"), "{lav}");
    let moved = drawn(&["move", &j, "Lavatory", "--by", "2,0"]);
    assert!(moved.contains(&format!("{lav} moved")), "{moved}");
    let tried = drawn(&["try", &j, "move", "lavatory", "--by", "1,0"]);
    assert!(tried.contains("tried move"), "{tried}");
    let copied = ok(&["copy", &j, "lavatory", "--by", "3 ft east", "--source", "me"]);
    assert!(copied.contains("lavatory 2 is a copy of lavatory"), "{copied}");
    assert!(ok(&["show", &j, "LAVATORY 2"]).contains("[fixture]"));
    let gone = ok(&["remove", &j, "lavatory 2"]);
    assert!(gone.contains("removed fixture-"), "{gone}");
    ok(&["line", &j, "lavatory", "Set the lavatory", "1 EA", "--status", "Assumed", "--source", "made-up"]);
    let priced = ok(&["set", &j, "lavatory", "unit cost", "145", "--line", "Set the lavatory", "--status", "Assumed", "--source", "made-up"]);
    assert!(priced.contains(&lav), "{priced}");
    ok(&["remove-line", &j, "lavatory", "Set the lavatory"]);
}

/// Contract point 2: a name of two things is refused by listing them, each with its number and where it is.
#[test]
fn a_name_of_two_things_is_listed() {
    let j = house("two");
    let said = refused(&["show", &j, "bath"]);
    assert!(said.contains("2 things are called \"bath\""), "{said}");
    let rows: Vec<&str> = said.lines().filter(|l| l.trim_start().starts_with("bath: room-")).collect();
    assert_eq!(rows.len(), 2, "{said}");
    assert!(rows[0].ends_with(", First floor"), "{said}");
    assert!(rows[1].ends_with(", Upper"), "{said}");
}

/// Ten at most, and the count: a room "closet" on each of eleven levels.
#[test]
fn ten_at_most_and_the_count() {
    let j = house("ten");
    for i in 0..11 {
        let level = format!("Level {i}");
        drawn(&["level", &j, &level, "--elevation", &format!("{} ft", 20 + 10 * i), "--height", "8 ft"]);
        drawn(&["wall", &j, &level, "Stud 6", "--points", "0,0 8,0 8,8 0,8", "--closed", "--height", "8 ft"]);
        drawn(&["room", &j, &level, "closet", "--at", "4,4"]);
    }
    let said = refused(&["show", &j, "closet"]);
    assert!(said.contains("11 things are called \"closet\""), "{said}");
    assert_eq!(said.lines().filter(|l| l.trim_start().starts_with("closet: room-")).count(), 10, "{said}");
    assert!(said.contains("and 1 more"), "{said}");
}

/// Point 2: a name of nothing says what is closest.
#[test]
fn a_name_of_nothing_says_what_is_closest() {
    let j = house("none");
    let said = refused(&["show", &j, "First flor"]);
    assert!(said.contains("Nothing in this job is called \"First flor\""), "{said}");
    assert!(said.contains("First floor (level-"), "{said}");
    let said = refused(&["show", &j, "zeppelin hangar"]);
    assert!(said.contains("Not in this job"), "{said}");
}

/// Judge 7 and point 4: `place` says whether what it placed has a price, or why not, and a refusal of an item is true.
#[test]
fn place_says_what_it_priced() {
    let j = house("place");
    drawn(&["place", &j, "First floor", "fixture", "Duplex receptacle", "--at", "20,0.4", "--offset", "18 in"]);
    let one = number_of(&j, "Duplex receptacle");
    ok(&["line", &j, &one, "Receptacle", "1 EA", "--status", "Assumed", "--source", "made-up"]);
    let said = refused(&["place", &j, "First floor", "duplex receptacle", "--at", "22,0.4", "--status", "Assumed", "--source", "made-up"]);
    assert!(said.contains("No item is called \"duplex receptacle\""), "{said}");
    assert!(said.contains(&format!(" {one} --by")), "{said}");
    let bare = drawn(&["place", &j, "First floor", "fixture", "Duplex receptacle", "--at", "24,0.4", "--offset", "18 in"]);
    assert!(bare.contains("no line item, so no price"), "{bare}");
    assert!(bare.contains(&format!("{one} has one")), "{bare}");
}
