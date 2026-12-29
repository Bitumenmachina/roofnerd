//! Contract 464M2: `set <file> walls carry lines`, and the allowances against the lines in one line, on the assembled
//! sample house with two allowances. Every figure is made up; the walls' areas and their lines are the estimate's own.

use std::path::{Path, PathBuf};
use std::process::Command;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call464m2-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The program run, as a person runs it: whether it did it, and all it said.
fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {}", said.lines().take(3).collect::<Vec<_>>().join(" / "));
    said
}

/// The south wall, 329.99 SF at $30.00, is $9,899.70, and its 21 lines add to $8,146.72; the partition at 14, 91.325 SF at
/// $8.00, is $730.60, and its 12 lines add to $766.88. Together $10,630.30 and $8,913.60: 1,752.98 - 36.28 = $1,716.70 under.
#[test]
fn two_allowances_on_the_sample_are_carried_at_once_and_totaled() {
    let dir = folder("sample");
    does(&dir, &["sixteen", "j.json", "--assembled"]);
    for (wall, rate) in [("wall-0010", "30"), ("wall-0015", "8")] {
        does(&dir, &["set", "j.json", wall, "allowance", rate, "--status", "Known", "--source", "made-up"]);
    }
    std::fs::copy(dir.join("j.json"), dir.join("one.json")).unwrap();
    let said = does(&dir, &["set", "j.json", "walls", "carry", "lines"]);
    // The south wall's lines since call 511's first ruling: batts 5 SF more at $0.95, 0.125 hr at $58.00, 0.0333 hr at $48.00:
    // 4.75 + 7.25 + 1.60 = $13.60 over $8,146.72.
    // Contract 488F2, the doors 6 ft 8 in: the south wall is 330 SF, $9,900.00, its lines $0.11 more; the partition 91.3333 SF, $730.67, its
    // lines $766.93. Together $10,630.67 and $8,927.36: $1,703.31 under.
    // Call 543, ruling 3: the south wall's allowance is on its outside net area, 335 SF: $10,050.00, $1,889.57 over its lines. Together
    // $10,780.67: $1,853.31 under.
    for line in [
        "south wall: carried by its lines",
        "  south wall is carried by its lines, ~$8,160.43: ~$1,889.57 under its allowance of $10,050.00",
        "partition at 14: carried by its lines",
        "  partition at 14 is carried by its lines, ~$766.93: ~$36.26 over its allowance of $730.67",
    ] {
        assert_eq!(said.lines().filter(|l| *l == line).count(), 1, "{line}: {said}");
    }
    assert!(said.contains("\n2 walls now carried by their lines; 18 left as they were: 18 with no allowance\n"), "{said}");
    for wall in ["wall-0010", "wall-0015"] {
        does(&dir, &["set", "one.json", wall, "carry", "lines"]);
    }
    assert!(std::fs::read(dir.join("j.json")).unwrap() == std::fs::read(dir.join("one.json")).unwrap(), "not the job one wall at a time makes");
    let estimate = does(&dir, &["estimate", "j.json"]);
    assert!(estimate.contains("  ! carried by lines, in all: allowances $10,780.67, in no total; lines ~$8,927.36; ~$1,853.31 under\n"), "{estimate}");
}

#[test]
fn what_is_no_choice_is_refused_in_a_builders_words() {
    let dir = folder("refused");
    does(&dir, &["house", "j.json"]);
    let was = std::fs::read(dir.join("j.json")).unwrap();
    for (args, why) in [
        (vec!["walls", "carry", "both"], "carry takes allowance or lines: what carries the walls in the price"),
        (vec!["walls", "carry", "lines"], "no wall in this job has an allowance"),
        (vec!["doors", "carry", "lines"], "a door takes no allowance"),
        (vec!["walls", "carry", "lines", "--status", "Known"], "is a choice, not a value with a status"),
    ] {
        let (ok, said) = run(&dir, &[&["set", "j.json"], &args[..]].concat());
        assert!(!ok && said.contains(why) && !said.contains("usage:"), "{args:?}: {said}");
    }
    assert!(std::fs::read(dir.join("j.json")).unwrap() == was, "a refusal changed the job");
}
