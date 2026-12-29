//! Contract 499C at the command line: the words `take`, `set` and `copy` answer with. The figures are worked by hand in
//! demos/copyback.md, part 5; every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up"];
const LINE: &str = "Lap siding";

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
fn known(dir: &Path, args: &[&str]) -> String {
    does(dir, &[args, &K[..]].concat())
}

#[track_caller]
fn has(text: &str, all: &[&str]) {
    for w in all {
        assert!(text.contains(w), "not said: {w}\n{text}");
    }
}

/// A job of one wall, 10 ft by 8 ft, sided at $4.00 with 10 % waste: 88 SF, $352.00. Overhead and profit 10 %: $425.92.
fn house(name: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("call499c-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let d = dir.as_path();
    does(d, &["new", "j.json", "Copy said (not a real job)"]);
    known(d, &["level", "j.json", "ground", "--elevation", "0 ft", "--height", "8 ft"]);
    known(d, &["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]);
    let made = known(d, &["wall", "j.json", "level-0002", "type-0003", "--points", "0,0 10,0", "--height", "8 ft"]);
    let at = made.find("wall-0").unwrap();
    let wall = made[at..at + 9].to_string();
    does(d, &["line", "j.json", &wall, LINE, "face_area", "--cost-type", "material", "--division", "7"]);
    known(d, &["set", "j.json", &wall, "unit_cost", "4", "--line", LINE]);
    known(d, &["set", "j.json", &wall, "waste", "10", "--line", LINE]);
    known(d, &["set", "j.json", "job-0001", "overhead", "10"]);
    known(d, &["set", "j.json", "job-0001", "profit", "10"]);
    (dir, wall)
}

#[test]
fn overhead_and_profit_answer_with_the_old_figure_the_new_and_the_price() {
    let (d, _) = house("markup");
    // 352 x 1.1 x 1.1 = 425.92; 352 x 1.1 x 1.2 = 464.64; 352 x 1.2 x 1.2 = 506.88.
    let said = known(&d, &["set", "j.json", "job-0001", "profit", "20"]);
    has(&said, &["profit was 10% and is now 20%", "the price was $425.92 and is now $464.64"]);
    assert!(!said.contains("no measure changed"), "{said}");
    has(&known(&d, &["set", "j.json", "job-0001", "overhead", "20"]), &["overhead was 10% and is now 20%", "the price was $464.64 and is now $506.88"]);
    has(&known(&d, &["set", "j.json", "job-0001", "overhead", "20"]), &["overhead is as it was: 20%", "the price is as it was: $506.88"]);
}

#[test]
fn a_copy_with_no_party_asks_for_the_party() {
    let (d, wall) = house("for");
    for me in [false, true] {
        if me {
            does(&d, &["me", "Ana Ruiz", "plumbing"]);
        }
        let (ok, said) = run(&d, &["copy", "j.json", "x.json"]);
        assert!(!ok && said.contains("--for") && !said.contains("--by") && said.trim().lines().count() == 1, "{said}");
        assert!(!d.join("x.json").exists());
        // A thing copied still asks how far.
        let (ok, said) = run(&d, &["copy", "j.json", &wall]);
        assert!(!ok && said.contains("--by"), "{said}");
    }
}

#[test]
fn the_copys_side_of_one_row_both_changed_is_taken_by_its_word_and_signed() {
    let (d, wall) = house("side");
    does(&d, &["copy", "j.json", "sub.json", "--for", "Reyes Siding", "--with", "costs"]);
    known(&d, &["set", "sub.json", &wall, "waste", "15", "--line", LINE]);
    known(&d, &["set", "sub.json", "job-0001", "profit", "12"]);
    known(&d, &["set", "j.json", &wall, "waste", "20", "--line", LINE]);
    known(&d, &["set", "j.json", "job-0001", "profit", "8"]);
    let was = std::fs::read(d.join("j.json")).unwrap();
    // Left, and told what can be done, with the very words to type.
    let said = does(&d, &["take", "j.json", "sub.json", "--only", LINE]);
    has(&said, &["left for you", "set it by hand", &format!("--use-copy \"{wall}: {LINE}, waste\"")]);
    assert_eq!(std::fs::read(d.join("j.json")).unwrap(), was);
    // One row at a time, a row both changed, and one that is in the list.
    for (args, why) in [
        (vec!["--use-copy"], "one row"),
        (vec!["--use-copy", LINE, "profit"], "one row"),
        (vec!["--use-copy", &wall[..]], ""),
        (vec!["--use-copy", "House wrap"], "is not in the list"),
    ] {
        if why.is_empty() {
            continue;
        }
        let (ok, said) = run(&d, &[&["take", "j.json", "sub.json"][..], &args].concat());
        assert!(!ok && said.contains(why) && said.trim().lines().count() == 1, "{args:?}: {said}");
    }
    assert_eq!(std::fs::read(d.join("j.json")).unwrap(), was);
    // Taken: 80 x 1.15 = 92 SF at $4 = $368; the profit both changed is still the job's.
    let said = does(&d, &["take", "j.json", "sub.json", "--use-copy", LINE]);
    has(&said, &["taken", "the job cost was $384.00 and is now $368.00"]);
    let text = std::fs::read_to_string(d.join("j.json")).unwrap();
    assert!(text.contains("made-up, taken from the copy (Reyes Siding)"));
    let said = does(&d, &["compare", "j.json", "sub.json"]);
    has(&said, &["profit: 8 %; in the copy 12 %", "things: 0 added, 0 removed, 0 changed, 1 both changed", "lines: 0 added, 0 removed, 0 changed, 0 both changed"]);
    does(&d, &["take", "j.json", "sub.json", "--use-copy", "profit"]);
    has(&does(&d, &["compare", "j.json", "sub.json"]), &["things: 0 added, 0 removed, 0 changed, 0 both changed"]);
    // A row only the copy changed is taken with --only, and said so.
    known(&d, &["set", "sub.json", &wall, "unit_cost", "5", "--line", LINE]);
    let (ok, said) = run(&d, &["take", "j.json", "sub.json", "--use-copy", LINE]);
    assert!(!ok && said.contains("--only"), "{said}");
}

#[test]
fn the_copys_side_puts_back_what_the_job_took_off_and_takes_off_what_the_copy_did() {
    let (d, wall) = house("back");
    known(&d, &["type", "j.json", "window", "window 3 x 5", "--width", "3 ft", "--height", "5 ft"]);
    let kind = std::fs::read_to_string(d.join("j.json")).unwrap();
    let at = kind.find("window 3 x 5\": \"").unwrap() + "window 3 x 5\": \"".len();
    let kind = kind[at..at + 9].to_string();
    known(&d, &["window", "j.json", &wall, &kind, "--offset", "5 ft", "--sill", "2 ft"]);
    std::fs::copy(d.join("j.json"), d.join("was.json")).unwrap();
    // The line: off in the job, its waste changed in the copy. 88 SF less the window's 15 SF: the copy's side puts it back.
    does(&d, &["copy", "j.json", "sub.json", "--for", "Reyes Siding"]);
    known(&d, &["set", "sub.json", &wall, "waste", "15", "--line", LINE]);
    does(&d, &["remove-line", "j.json", &wall, LINE]);
    let said = does(&d, &["take", "j.json", "sub.json", "--use-copy", LINE]);
    has(&said, &["taken"]);
    has(&does(&d, &["compare", "j.json", "sub.json"]), &["lines: 0 added, 0 removed, 0 changed, 0 both changed"]);
    // The line: off in the copy, its waste changed in the job.
    std::fs::copy(d.join("was.json"), d.join("j.json")).unwrap();
    std::fs::remove_file(d.join("sub.json")).unwrap();
    does(&d, &["copy", "j.json", "sub.json", "--for", "Reyes Siding"]);
    does(&d, &["remove-line", "sub.json", &wall, LINE]);
    known(&d, &["set", "j.json", &wall, "waste", "15", "--line", LINE]);
    does(&d, &["take", "j.json", "sub.json", "--use-copy", LINE]);
    // It is off the wall, and the job says what was taken off it (contract 544T point 9): the heading names it, no thing holds it.
    let text = std::fs::read_to_string(d.join("j.json")).unwrap();
    let (heading, things) = text.split_once("\"data\"").unwrap();
    assert!(!things.contains(LINE));
    assert!(heading.contains("\"taken\"") && heading.contains(LINE) && heading.contains("\"removed\""));
    // The wall: out of the job, moved in the copy. It comes back with its window, and is not listed again.
    std::fs::copy(d.join("was.json"), d.join("j.json")).unwrap();
    std::fs::remove_file(d.join("sub.json")).unwrap();
    does(&d, &["copy", "j.json", "sub.json", "--for", "Reyes Siding"]);
    known(&d, &["move", "sub.json", &wall, "--by", "0,1"]);
    does(&d, &["remove", "j.json", &wall]);
    let said = does(&d, &["take", "j.json", "sub.json", "--use-copy", &wall]);
    has(&said, &["comes with window 1"]);
    let said = does(&d, &["compare", "j.json", "sub.json"]);
    has(&said, &["things: 0 added, 0 removed, 0 changed, 0 both changed"]);
    does(&d, &["check", "j.json"]);
}
