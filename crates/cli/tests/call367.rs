//! Call 367 at the command line: what a rule does to marked work, what is said back, and the plain words. A made-up cottage.

use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");

fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), said)
}

fn made(said: &str) -> String {
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(|w| w.rsplit_once('-').is_some_and(|(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase()) && !b.is_empty() && b.chars().all(|c| c.is_ascii_digit()))).unwrap_or_default().to_string()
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

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

/// A job with the starter assemblies, a level, a wall type and four walls: its file, the walls.
fn cottage(tag: &str) -> (String, Vec<String>) {
    let d = std::env::temp_dir().join(format!("buildos-367-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let j = d.join("c.json").to_string_lossy().to_string();
    ok(&s(&["new", &j, "A made-up cottage (not a real job)"]));
    ok(&s(&["import", "assemblies", &j, "starter"]));
    let level = made(&ok(&with(&["level", &j, "Main", "--elevation", "0 ft", "--height", "9 ft"])));
    let outside = made(&ok(&with(&["type", &j, "wall", "Outside, 6 in", "--thickness", "6 in"])));
    let said = ok(&with(&["wall", &j, &level, &outside, "--points", "0,0 30,0 30,20 0,20", "--closed", "--height", "9 ft"]));
    let walls = said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|w| w.starts_with("wall-")).map(str::to_string).collect();
    (j, walls)
}

#[test]
fn a_rule_leaves_a_wall_that_stands_and_says_so() {
    let (j, walls) = cottage("mark");
    ok(&with(&["mark", &j, &walls[1], "existing"]).iter().map(|x| x.replace("Assumed", "Known")).collect::<Vec<_>>());
    let said = ok(&s(&["set", &j, "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]));
    assert!(said.contains("3 walls take it") && said.contains("is left as it was: existing to remain"), "{said}");
    let bare = ok(&s(&["show", &j, &walls[1]]));
    assert!(!bare.contains(" assembly ") && !bare.contains(" condition "));
}

#[test]
fn the_answers_are_in_plain_words_and_leave_the_job_alone() {
    let (j, walls) = cottage("words");
    let before = std::fs::read(&j).unwrap();
    for word in ["planes", "runs", "pads", walls[0].as_str()] {
        let (rc, said) = run(&["set", &j, word, "priced_as", "Gutter"]);
        assert!(rc != 0 && said.contains("no type of this job and no kind priced by kind: ") && said.contains("rooms") && !said.contains("status"), "{said}");
    }
    let (rc, said) = run(&["set", &j, "Outside, 6 in", "priced_as"]);
    assert!(rc != 0 && said.trim().lines().count() == 1 && said.contains("name the assembly") && !said.contains("usage"), "{said}");
    let (rc, said) = run(&["set", &j, "footings", "priced_as", "Gutter"]);
    assert!(rc != 0 && said.contains("footings are priced by their type, and this job has no footing type yet"), "{said}");
    assert_eq!(std::fs::read(&j).unwrap(), before);
}

#[test]
fn the_rule_is_read_back_and_a_job_with_no_rule_shows_as_it_did() {
    let (j, _) = cottage("show");
    let plain_job = ok(&s(&["show", &j]));
    let plain_type = ok(&s(&["show", &j, "Outside, 6 in"]));
    assert!(!plain_job.contains("are priced as") && !plain_type.contains("priced as"));
    ok(&s(&["set", &j, "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]));
    ok(&s(&["set", &j, "rooms", "priced_as", "Room, hardwood floor"]));
    assert!(ok(&s(&["show", &j, "Outside, 6 in"])).contains("priced as \"Exterior wall, 2x6, lap siding\""));
    assert!(ok(&s(&["show", &j])).contains("rooms are priced as \"Room, hardwood floor\""));
}

#[test]
fn an_assembly_a_rule_names_is_not_removed_and_apply_sources_itself() {
    let (j, _) = cottage("remove");
    ok(&s(&["set", &j, "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]));
    let shown = ok(&s(&["show", &j]));
    let lap = shown.lines().find(|l| l.contains("Exterior wall, 2x6, lap siding") && l.trim_start().starts_with("condition-")).and_then(|l| l.split_whitespace().next()).unwrap().to_string();
    let (rc, said) = run(&["remove", &j, &lap]);
    assert!(rc != 0 && said.contains(&format!("{lap} is what \"Outside, 6 in\" is priced as: price it as something else first")), "{said}");
    ok(&with(&["roof", &j, "Main roof", "--points", "0,0 30,0 30,20 0,20", "--pitch", "6:12", "--eave-height", "9 ft"]));
    ok(&s(&["apply", &j, "eaves", "Gutter"]));
    let text = std::fs::read_to_string(&j).unwrap();
    assert!(text.contains("applied to every eave: Gutter") && !text.contains("said once"));
}
