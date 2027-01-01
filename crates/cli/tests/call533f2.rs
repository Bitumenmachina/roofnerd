//! Contract 533F2 (the ruling on 533F, DECISIONS.md call 533): what is in the job and not in a revised BIM file stays in the job unless it
//! is asked for by a word of its own, for the file cannot say whether a designer took it out or the estimator put it in since. Driven
//! through the program. The figures on paper are in `demos/ifcrev.md`. Everything is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");

fn ask(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(BIN).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn run(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = ask(dir, args);
    assert!(ok, "{args:?}\n{said}");
    said
}

fn import(dir: &Path, more: &[&str]) -> String {
    run(dir, &[&["import", "ifc", "j.json", "b.ifc", "--status", "Assumed", "--source", "revision B"], more].concat())
}

/// The house goes out, the designer's file comes back without the bath door, and a door was put in the job in between.
fn house(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-533f2-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, &["sixteen", "j.json"]);
    std::fs::copy(dir.join("j.json"), dir.join("theirs.json")).unwrap();
    run(&dir, &["remove", "theirs.json", "door-0036"]);
    run(&dir, &["export", "ifc", "theirs.json", "b.ifc"]);
    let made = run(&dir, &["door", "j.json", "wall-0010", "type-0018", "--offset", "37 ft", "--sill", "0 ft", "--status", "Known", "--source", "made-up"]);
    assert!(made.contains("door-"), "{made}");
    dir
}

fn doors(dir: &Path) -> usize {
    run(dir, &["show", "j.json"]).lines().filter(|l| l.contains("  door-") && l.trim_end().ends_with("[door]")).count()
}

#[test]
fn a_thing_added_since_the_file_went_out_stays_and_is_named() {
    let dir = house("stays");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let had = doors(&dir);
    let read = import(&dir, &[]);
    let at = read.find("in the job and not in the model, and they stay").unwrap_or_else(|| panic!("no head of its own:\n{read}"));
    let under = &read[at..];
    assert!(under.contains("\n    bath door, first floor") && under.contains("\n    door 1, first floor"), "{read}");
    let said = import(&dir, &["--take"]);
    assert_eq!(doors(&dir), had, "{said}");
    assert!(said.contains("2 things stay") && said.contains("bath door, first floor") && said.contains("door 1, first floor") && said.contains("--take-out"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before, "nothing was taken, and the job is as it was");
}

/// The bath door's three lines come to $945.00; the door put in since has none.
#[test]
fn a_word_of_its_own_takes_them_out_and_says_the_dollars() {
    let dir = house("out");
    let had = doors(&dir);
    let said = import(&dir, &["--take", "--take-out"]);
    assert_eq!(doors(&dir), had - 2, "{said}");
    assert!(said.contains("\n    bath door, first floor: 3 line items, $945.00"), "{said}");
    assert!(said.contains("\n    door 1, first floor: nothing priced on it"), "{said}");
    let (ok, said) = ask(&dir, &["import", "ifc", "j.json", "b.ifc", "--take-out", "--status", "Assumed", "--source", "x"]);
    assert!(!ok && said.contains("--take-out goes with --take"), "{said}");
}
