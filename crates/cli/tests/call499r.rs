//! A roof and its walls at the command line (contract 499R; call 499): the jobs of the judge that found them
//! (`record/research/judgment-four-1226.md`, Piece 2), made up. The figures are worked by hand in `demos/roofmeets.md`.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up plan"];

fn run(dir: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(0), "{args:?}\n{said}");
    said
}

fn done(dir: &Path, args: &[&str]) -> String {
    run(dir, &[args, &K[..]].concat())
}

/// An empty job with a level and a 6 in wall type, and these walls laid by their outside face, 9 ft high.
fn walled(tag: &str, points: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-call499r-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, &["new", "j.json", "A roof and its walls (not a real job)"]);
    let first = |said: String| said.split(':').next().unwrap().to_string();
    let level = first(done(&dir, &["level", "j.json", "ground", "--elevation", "0 ft", "--height", "9 ft"]));
    let six = first(done(&dir, &["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]));
    if !points.is_empty() {
        done(&dir, &["wall", "j.json", &level, &six, "--points", points, "--closed", "--height", "9 ft", "--face", "outside"]);
    }
    dir
}

fn roof(dir: &Path, points: &str, eave: &str, more: &[&str]) -> String {
    done(dir, &[&["roof", "j.json", "Main roof", "--points", points, "--pitch", "6:12", "--eave-height", eave][..], more].concat())
}

const BOX: &str = "0,0 24,0 24,16 0,16";

#[test]
fn a_deep_overhang_is_one_figure_to_the_roof_the_trim_the_check_and_the_list() {
    for (over, trimmed, off) in [("3 ft 10 in", "3 ft 10 in", "4 ft 11 in"), ("5 ft", "5 ft", "5 ft 6 in")] {
        let dir = walled("deep", BOX);
        let said = roof(&dir, BOX, "12 ft", &["--overhang", over]);
        assert!(said.contains(&format!("overhang {over} from the walls' outside face")), "{said}");
        let trim = run(&dir, &["trim", "j.json"]);
        assert_eq!(trim.matches(&format!("{trimmed} overhang.")).count(), 4, "{trim}");
        assert!(!trim.contains("no wall is found"), "{trim}");
        assert!(!run(&dir, &["check", "j.json"]).contains("reaches"), "{over}");
        let list = run(&dir, &["vif", "j.json"]);
        assert!(list.contains(&format!("roof {off} above the walls' top")), "{list}");
    }
}

#[test]
fn an_l_passes_check() {
    let ell = "0,0 40,0 40,20 20,20 20,34 0,34";
    let dir = walled("ell", ell);
    roof(&dir, ell, "9 ft", &["--overhang", "18 in"]);
    let check = run(&dir, &["check", "j.json"]);
    assert!(!check.contains("reaches") && !check.contains('!'), "{check}");
}

#[test]
fn a_roof_with_no_wall_under_any_side_says_so() {
    let dir = walled("off", BOX);
    let said = roof(&dir, "-1,-1 25,-1 25,17 -1,17", "9 ft", &["--overhang", "18 in"]);
    assert!(said.contains("overhang 18 in from the line given, typed; no wall under any side (south, east, north, west)"), "{said}");
    let dir = walled("none", "");
    let said = roof(&dir, BOX, "9 ft", &["--overhang", "18 in"]);
    assert!(said.contains("no wall under any side (south, east, north, west)"), "{said}");
    let dir = walled("skew", BOX);
    let said = roof(&dir, "0,0 24,0 24,17 0,16", "9 ft", &["--overhang", "18 in"]);
    assert!(said.contains("no wall under 1 side (north), worked from the line given"), "{said}");
}

#[test]
fn the_field_sheet_reads_as_english_and_takes_the_eave() {
    let dir = walled("sheet", BOX);
    roof(&dir, BOX, "10 ft 2 in", &["--overhang", "1 ft"]);
    let said = run(&dir, &["export", "field-sheet", "j.json", "s.csv"]);
    assert!(said.contains("1 row to measure") && !said.contains("not rows") && !said.contains("looked at"), "{said}");
    let sheet = std::fs::read_to_string(dir.join("s.csv")).unwrap();
    assert!(sheet.contains("Eave height, Main roof: ____") && !sheet.contains("Not a row"), "{sheet}");
}
