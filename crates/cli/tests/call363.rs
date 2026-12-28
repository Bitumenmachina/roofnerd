//! Call 363 at the command line: `set <job> "<type>" priced_as`, `set <job> <kind> priced_as`, `apply <job> <kind>`, what a
//! drawing verb says of what it drew, and the estimate's line naming the two steps. A made-up cottage.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");

fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), said)
}

fn made(said: &str) -> String {
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(|w| w.rsplit_once('-').is_some_and(|(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase()) && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()))).unwrap_or("").to_string()
}

const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];

fn with(args: &[&str]) -> Vec<String> {
    args.iter().chain(A.iter()).map(|s| s.to_string()).collect()
}

fn ok(args: &[String]) -> String {
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let (rc, said) = run(&refs);
    assert_eq!(rc, 0, "{args:?}: {said}");
    said
}

/// A job with the starter assemblies, a level, a wall type and four walls: its file, the level, the type.
fn cottage(tag: &str) -> (String, String, String) {
    let d = std::env::temp_dir().join(format!("buildos-363-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let j = d.join("c.json").to_string_lossy().to_string();
    ok(&["new".into(), j.clone(), "A made-up cottage (not a real job)".into()]);
    ok(&["import".into(), "assemblies".into(), j.clone(), "starter".into()]);
    let level = made(&ok(&with(&["level", &j, "Main", "--elevation", "0 ft", "--height", "9 ft"])));
    let outside = made(&ok(&with(&["type", &j, "wall", "Outside, 6 in", "--thickness", "6 in"])));
    ok(&with(&["wall", &j, &level, &outside, "--points", "0,0 30,0 30,20 0,20", "--closed", "--height", "9 ft"]));
    (j, level, outside)
}

#[test]
fn set_a_type_and_a_kind_priced_as() {
    let (j, level, outside) = cottage("set");
    let said = ok(&["set".into(), j.clone(), "Outside, 6 in".into(), "priced_as".into(), "Exterior wall, 2x6, lap siding".into()]);
    assert_eq!(said.trim(), "\"Outside, 6 in\" is now priced as \"Exterior wall, 2x6, lap siding\"; 4 walls take it");
    // A wall drawn after says what it is priced as, in one line.
    let said = ok(&with(&["wall", &j, &level, &outside, "--points", "30,0 40,0", "--height", "9 ft"]));
    assert_eq!(said.lines().nth(1).map(str::trim), Some("priced as \"Exterior wall, 2x6, lap siding\", by its type \"Outside, 6 in\""), "{said}");
    // A kind with no type, held on the job; a room drawn after takes it and says so.
    // Parted by a room divider: a space takes one room (call 533).
    ok(&with(&["room-line", &j, &level, "--points", "16,0 16,20"]));
    ok(&with(&["room", &j, &level, "Living", "--at", "8,10"]));
    let said = ok(&["set".into(), j.clone(), "rooms".into(), "priced_as".into(), "Room, hardwood floor".into()]);
    assert_eq!(said.trim(), "Rooms are now priced as \"Room, hardwood floor\"; 1 room takes it");
    let said = ok(&with(&["room", &j, &level, "Bath", "--at", "24,10"]));
    assert!(said.contains("priced as \"Room, hardwood floor\", as every room is"), "{said}");
    // Refused: a kind that has types (the types named), a status given, and the job file as it was after each.
    let before = std::fs::read(&j).unwrap();
    let (rc, said) = run(&["set", &j, "walls", "priced_as", "Exterior wall, 2x6, lap siding"]);
    assert!(rc != 0 && said.contains("walls are priced by their type: set \"Outside, 6 in\" priced_as the assembly"), "{said}");
    let (rc, said) = run(&["set", &j, "rooms", "priced_as", "Kitchen", "--status", "Known", "--source", "made-up"]);
    assert!(rc != 0 && said.contains("leave --status, --source and --line off"), "{said}");
    assert_eq!(std::fs::read(&j).unwrap(), before);
}

#[test]
fn apply_to_a_kind_is_once_and_the_estimates_words_are_as_they_were() {
    let (j, _, _) = cottage("apply");
    let est = ok(&["estimate".into(), j.clone()]);
    assert!(est.contains("! nothing is priced on 4 things that could be (4 walls)"), "{est}");
    // The estimate says what the model says and no more (call 365: point 10 of call 363 is withdrawn).
    assert!(!est.contains("to price them"), "{est}");
    let said = ok(&["apply".into(), j.clone(), "walls".into(), "Exterior wall, 2x6, lap siding".into()]);
    assert_eq!(said.trim(), "4 walls took it (\"Exterior wall, 2x6, lap siding\")");
    let est = ok(&["estimate".into(), j.clone()]);
    assert!(!est.contains("nothing is priced on") && !est.contains("to price them"), "{est}");
    // Once is once, and changes none: the file as it was.
    let before = std::fs::read(&j).unwrap();
    let said = ok(&["apply".into(), j.clone(), "walls".into(), "Take down a partition".into()]);
    assert_eq!(said.trim(), "no wall took it (\"Take down a partition\"); 4 walls have an assembly and were left: none is changed (--change is one thing's)");
    let (rc, said) = run(&["apply", &j, "walls", "Take down a partition", "--change"]);
    assert!(rc != 0 && said.contains("--change is one thing's"), "{said}");
    assert_eq!(std::fs::read(&j).unwrap(), before);
}
