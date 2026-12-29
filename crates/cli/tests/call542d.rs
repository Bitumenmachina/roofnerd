//! Call 542, contract 542D: a count says how sure it is. Worked by hand (demos/countsure.md): 4 survey stakes at $100.00 are $400.00;
//! a wall 20 ft long and 9 ft high is 180 SF, and 180 x 1.1 = 198. Every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const GUESS: [&str; 4] = ["--status", "Assumed", "--source", "a guess"];
const KNOWN: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).env("BUILDOS_ME", dir.join("me.txt")).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[track_caller]
fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {}", said.lines().take(4).collect::<Vec<_>>().join(" / "));
    said
}

/// Refused, in one line, with the job as it was.
#[track_caller]
fn refused(dir: &Path, args: &[&str]) -> String {
    let was = std::fs::read(dir.join("j.json")).unwrap();
    let (ok, said) = run(dir, args);
    assert!(!ok, "{args:?} was taken: {said}");
    assert_eq!(said.trim().lines().count(), 1, "{args:?}: {said}");
    assert!(std::fs::read(dir.join("j.json")).unwrap() == was, "{args:?}: a refusal wrote over the job");
    said
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call542d-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A level and one wall, 20 ft by 9 ft, all Known.
fn wall(name: &str) -> PathBuf {
    let dir = folder(name);
    does(&dir, &["new", "j.json", "Fox Run"]);
    does(&dir, &[&["level", "j.json", "L1", "--elevation", "0 ft", "--height", "9 ft"], &KNOWN[..]].concat());
    does(&dir, &[&["type", "j.json", "wall", "E", "--thickness", "6 in"], &KNOWN[..]].concat());
    does(&dir, &[&["wall", "j.json", "L1", "E", "--points", "0,0 20,0", "--height", "9 ft"], &KNOWN[..]].concat());
    dir
}

/// The takeoff's lines that count things: of each level, its openings and what is placed on it.
fn counts(takeoff: &str) -> Vec<String> {
    takeoff.lines().map(str::trim).filter(|l| l.starts_with("doors ") || l.contains(" placed, not priced") || l.contains("cannot be drawn") || (l.contains(": ") && ["piece of equipment:", "pieces of equipment:", "fixture:", "fixtures:", "furnishing:", "furnishings:"].iter().any(|w| l.contains(w)))).map(|l| l.split(": ").next().unwrap().to_string()).collect()
}

#[test]
fn a_bare_count_is_refused_as_a_measure_is_and_kept_as_sure_as_it_was_said_to_be() {
    let d = wall("count");
    let measure = refused(&d, &["line", "j.json", "job", "Survey stakes", "4 EA", "--cost-type", "material"]);
    for typed in ["4", " 4 ", "12.5"] {
        assert_eq!(refused(&d, &["line", "j.json", "job", "Survey stakes", typed, "--cost-type", "material"]), measure, "the words a measure gets");
    }
    assert!(measure.contains("--status: Known or Assumed?"), "{measure}");
    let said = refused(&d, &["line", "j.json", "job", "Survey stakes", "4", "--status", "Assumed"]);
    assert!(said.contains("--source is required"), "{said}");
    let said = refused(&d, &["line", "j.json", "job", "Survey stakes", "4", "--status", "Unknown", "--source", "x"]);
    assert!(said.contains("Known or Assumed"), "{said}");

    does(&d, &[&["line", "j.json", "job", "Survey stakes", "4", "--cost-type", "material"], &GUESS[..]].concat());
    does(&d, &[&["set", "j.json", "job", "unit_cost", "$100", "--line", "Survey stakes"], &KNOWN[..]].concat());
    does(&d, &["export", "estimate", "j.json", "e.csv"]);
    let csv = std::fs::read_to_string(d.join("e.csv")).unwrap();
    let row = csv.lines().find(|l| l.contains("Survey stakes")).unwrap_or_else(|| panic!("{csv}"));
    assert!(row.contains("Survey stakes,Material,4,EA,100,400.00,Assumed,"), "{row}");
    // The sheet has no column for a quantity's source: `show` says it, as it does of "60 SF".
    assert!(does(&d, &["show", "j.json"]).contains("measured: Survey stakes: 4 EA (a guess)"));
    let vif = does(&d, &["vif", "j.json"]);
    assert!(vif.contains("~\"Survey stakes\" (4 EA)") && vif.contains("$400.00"), "{vif}");

    // The same typed with its unit is the same line.
    let e = wall("each");
    does(&e, &[&["line", "j.json", "job", "Survey stakes", "4 EA", "--cost-type", "material"], &GUESS[..]].concat());
    does(&e, &[&["set", "j.json", "job", "unit_cost", "$100", "--line", "Survey stakes"], &KNOWN[..]].concat());
    does(&e, &["export", "estimate", "j.json", "e.csv"]);
    let rows = |d: &Path| std::fs::read_to_string(d.join("e.csv")).unwrap().lines().find(|l| l.contains("Survey stakes")).unwrap().to_string();
    assert_eq!(rows(&d), rows(&e));
    let _ = (std::fs::remove_dir_all(&d), std::fs::remove_dir_all(&e));
}

#[test]
fn a_count_said_to_be_known_is_known_and_none_at_all_is_a_count() {
    let d = wall("known");
    does(&d, &[&["line", "j.json", "job", "Loads", "2.5", "--cost-type", "general"], &KNOWN[..]].concat());
    does(&d, &[&["line", "j.json", "job", "Shoring", "0", "--cost-type", "general"], &KNOWN[..]].concat());
    does(&d, &["export", "estimate", "j.json", "e.csv"]);
    let csv = std::fs::read_to_string(d.join("e.csv")).unwrap();
    assert!(csv.contains("Loads,General conditions,2.5,EA,") && csv.contains("Shoring,General conditions,0,EA,"), "{csv}");
    // No line takes a credit, said as it was, sure or not.
    for more in [&[][..], &KNOWN[..]] {
        let said = refused(&d, &[&["line", "j.json", "job", "Credit", "-5"], more].concat());
        assert!(said.contains("\"-5\" is below zero: a quantity is 0 or more, and no line takes a credit"), "{said}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_formula_of_the_things_figures_takes_no_status_and_is_worked_as_it_was() {
    let d = wall("formula");
    let said = refused(&d, &[&["line", "j.json", "wall 1", "Wrap", "face_area*1.1", "--cost-type", "material"], &GUESS[..]].concat());
    assert!(said.contains("--status and --source go with") && said.contains("\"face_area*1.1\" is a formula"), "{said}");
    does(&d, &["line", "j.json", "wall 1", "Wrap", "face_area*1.1", "--cost-type", "material"]);
    does(&d, &["line", "j.json", "wall 1", "Studs", "plan_length/16", "--cost-type", "material"]);
    does(&d, &["export", "estimate", "j.json", "e.csv"]);
    let csv = std::fs::read_to_string(d.join("e.csv")).unwrap();
    assert!(csv.contains("Wrap,Material,198,SF,"), "{csv}");
    let _ = std::fs::remove_dir_all(&d);
}

/// Each count is as sure as the least sure of what it counts: one door Assumed among Known windows marks the doors and not the windows.
#[test]
fn a_count_of_things_is_as_sure_as_the_least_sure_of_them() {
    let d = wall("doors");
    does(&d, &[&["type", "j.json", "door", "D", "--width", "3 ft", "--height", "80 in"], &KNOWN[..]].concat());
    does(&d, &[&["type", "j.json", "window", "W", "--width", "2 ft", "--height", "3 ft"], &KNOWN[..]].concat());
    does(&d, &[&["door", "j.json", "wall 1", "D", "--offset", "4 ft", "--sill", "0 ft"], &KNOWN[..]].concat());
    does(&d, &[&["window", "j.json", "wall 1", "W", "--offset", "16 ft", "--sill", "3 ft"], &KNOWN[..]].concat());
    assert_eq!(counts(&does(&d, &["takeoff", "j.json"])), ["doors 1, windows 1"]);
    does(&d, &[&["door", "j.json", "wall 1", "D", "--offset", "10 ft", "--sill", "0 ft"], &GUESS[..]].concat());
    assert_eq!(counts(&does(&d, &["takeoff", "j.json"])), ["doors ~2, windows 1"]);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn the_sample_brought_back_assumed_marks_every_count_and_the_sample_drawn_marks_what_it_should() {
    let d = folder("sample");
    does(&d, &["sixteen", "s.json"]);
    does(&d, &["export", "ifc", "s.json", "h.ifc"]);
    does(&d, &["new", "j.json", "Fox Run"]);
    does(&d, &["import", "ifc", "j.json", "h.ifc", "--status", "Assumed", "--source", "designer model"]);
    let said = does(&d, &["takeoff", "j.json"]);
    let got = counts(&said);
    assert!(got.contains(&"doors ~5, windows ~8".to_string()) && got.contains(&"doors ~4, windows ~9".to_string()), "{got:#?}");
    // Every number that counts things has its mark before it; a count of none has nothing to doubt.
    for line in &got {
        for part in line.split(", ").filter(|p| p.chars().any(|c| c.is_ascii_digit())) {
            assert!(part.contains('~') || part.contains('?') || part.ends_with(" 0"), "{part:?} of {line:?} has no mark");
        }
    }
    assert!(got.iter().any(|l| l.contains("of equipment")) && got.iter().any(|l| l.contains("fixtures")), "{got:#?}");
    let _ = std::fs::remove_dir_all(&d);
}
