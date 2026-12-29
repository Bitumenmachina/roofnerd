//! Contract 544T at the command line: which file is the job, who took a thing or a line out, and what was taken. The whole path
//! with its figures is demos/takenback.sh; every name and dollar here is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const PLAN: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];
const PRICE: [&str; 4] = ["--status", "Known", "--source", "my price"];
const DUCT: &str = "Ductwork, installed";

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).env("BUILDOS_ME", dir.join("me.txt")).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[track_caller]
fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {said}");
    said
}

#[track_caller]
fn refused(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(!ok, "accepted {args:?}: {said}");
    assert_eq!(said.trim_end().lines().count(), 1, "{said}");
    said
}

#[track_caller]
fn has(text: &str, all: &[&str]) {
    for w in all {
        assert!(text.contains(w), "not said: {w}\n{text}");
    }
}

fn never(text: &str, all: &[&str]) {
    for w in all {
        assert!(!text.contains(w), "said, and should not be: {w}\n{text}");
    }
}

fn read(dir: &Path, name: &str) -> String {
    std::fs::read_to_string(dir.join(name)).unwrap()
}

/// j.json, two ducts at $4.37/LF: 11 LF is $48.07 and 10 LF is $43.70, $91.77 in all; and hvac.json, a copy of it for Aerotech.
fn house(name: &str) -> (PathBuf, String, String) {
    let dir = std::env::temp_dir().join(format!("call544t-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let with = |args: &[&str], how: &[&str]| does(&dir, &[args, how].concat());
    does(&dir, &["new", "j.json", "Two ducts (not a real job)"]);
    with(&["level", "j.json", "ground", "--elevation", "0 ft", "--height", "8 ft"], &PLAN);
    with(&["type", "j.json", "duct", "duct 6 in round", "--round", "6 in"], &PLAN);
    does(&dir, &["system", "j.json", "supply air", "Supply Air"]);
    let mut ducts = Vec::new();
    for at in ["2,2 13,2", "2,4 12,4"] {
        let said = with(&["run", "j.json", "level-0002", "duct", "type-0003", "--points", at, "--height", "7 ft", "--system", "system-0004"], &PLAN);
        let duct = said.split(|c: char| !c.is_ascii_alphanumeric() && c != '-').find(|w| w.starts_with("duct-")).unwrap().to_string();
        does(&dir, &["line", "j.json", &duct, DUCT, "true_length", "--cost-type", "subcontract", "--division", "15"]);
        with(&["set", "j.json", &duct, "unit_cost", "4.37", "--line", DUCT], &PRICE);
        ducts.push(duct);
    }
    does(&dir, &["copy", "j.json", "hvac.json", "--for", "Aerotech"]);
    let second = ducts.pop().unwrap();
    (dir, ducts.pop().unwrap(), second)
}

#[test]
fn the_job_goes_first() {
    let (dir, _, _) = house("first");
    let (job, copy) = (read(&dir, "j.json"), read(&dir, "hvac.json"));
    has(&refused(&dir, &["take", "hvac.json", "j.json", "--but", "duct 1"]), &["hvac.json is the copy sent to Aerotech on ", "j.json is the job", "buildos take j.json hvac.json --but \"duct 1\""]);
    has(&refused(&dir, &["compare", "hvac.json", "j.json"]), &["the job goes first: buildos compare j.json hvac.json"]);
    // Another party's copy, made the same minute and the same in every figure, is not taken into this one's.
    does(&dir, &["copy", "j.json", "arch.json", "--for", "Marlow Studio"]);
    has(&refused(&dir, &["take", "hvac.json", "arch.json", "--all"]), &["arch.json is no copy of it", "buildos take <job> arch.json --all"]);
    assert_eq!((read(&dir, "j.json"), read(&dir, "hvac.json")), (job, copy.clone()));
    never(&copy, &["4.37"]);
    // The HVAC contractor's own copy of its copy is taken into it.
    does(&dir, &["copy", "hvac.json", "shop.json", "--for", "Tin Shop"]);
    has(&does(&dir, &["take", "hvac.json", "shop.json", "--all"]), &["nothing to take"]);
}

#[test]
fn a_thing_and_a_line_taken_out_say_who_and_when() {
    let (dir, one, two) = house("who");
    does(&dir, &["me", "Sam Ortiz", "HVAC"]);
    does(&dir, &["remove", "hvac.json", &one]);
    does(&dir, &["remove-line", "hvac.json", &two, DUCT]);
    let said = does(&dir, &["compare", "j.json", "hvac.json"]);
    has(&said, &[&format!("removed   duct 1 ({one})"), &format!("line {DUCT}")]);
    assert_eq!(said.matches("by Aerotech: Sam Ortiz, HVAC, 20").count(), 2, "{said}");
    does(&dir, &["me", "Dana Pruitt", "Project manager"]);
    has(&does(&dir, &["take", "j.json", "hvac.json", "--all"]), &["by Aerotech: Sam Ortiz, HVAC, 20", "the job cost was $91.77"]);
    // With no name kept, a removal is written down for nobody and the file has no list.
    let (dir, one, _) = house("nobody");
    does(&dir, &["remove", "hvac.json", &one]);
    never(&read(&dir, "hvac.json"), &["\"removed\""]);
    has(&does(&dir, &["compare", "j.json", "hvac.json"]), &["by Aerotech"]);
}

#[test]
fn what_was_taken_is_listed_the_newest_first() {
    let (dir, one, two) = house("taken");
    assert_eq!(does(&dir, &["taken", "j.json"]).trim_end(), "TAKEN FROM COPIES: nothing yet");
    does(&dir, &["me", "Sam Ortiz", "HVAC"]);
    does(&dir, &["remove", "hvac.json", &one]);
    does(&dir, &["me", "Dana Pruitt", "Project manager"]);
    does(&dir, &["take", "j.json", "hvac.json", "--all"]);
    does(&dir, &["me", "none"]);
    does(&dir, &[&["move", "hvac.json", &two, "--by", "0,1"][..], &PLAN].concat());
    does(&dir, &["take", "j.json", "hvac.json", "--all"]);
    let said = does(&dir, &["taken", "j.json"]);
    has(&said, &[", Dana Pruitt, Project manager, from the copy made for Aerotech on ", &format!("duct 1 ({one}): removed (Sam Ortiz, HVAC, "), "11 LF", "$48.07", "was (2, 4) to (12, 4) ft (made-up plan)"]);
    assert!(said.find("line on the plan").unwrap() < said.find("removed").unwrap(), "{said}");
    let (ok, said) = run(&dir, &["taken"]);
    assert!(!ok && said.contains("buildos taken <"), "{said}");
}
