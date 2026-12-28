//! Contract 499Y at the command line: what `copy` sends, what it says of it, and what comes back. The figures are worked by
//! hand in demos/copycarries.md; every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "the builder's book"];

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

/// One wall, 10 ft by 8 ft, sided at $4.17 with nothing for waste: 80 SF, $333.60. Overhead 11 %, profit 13 %.
fn house(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("call499y-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let d = dir.as_path();
    let known = |args: &[&str]| does(d, &[args, &K[..]].concat());
    does(d, &["new", "j.json", "Copy carries (not a real job)"]);
    known(&["level", "j.json", "ground", "--elevation", "0 ft", "--height", "8 ft"]);
    known(&["type", "j.json", "wall", "wall 6 in", "--thickness", "6 in"]);
    known(&["wall", "j.json", "level-0002", "type-0003", "--points", "0,0 10,0", "--height", "8 ft"]);
    does(d, &["line", "j.json", "wall-0004", "Lap siding", "face_area", "--cost-type", "material", "--division", "7"]);
    known(&["set", "j.json", "wall-0004", "unit_cost", "4.17"]);
    known(&["set", "j.json", "job-0001", "overhead", "11"]);
    known(&["set", "j.json", "job-0001", "profit", "13"]);
    dir
}

fn text(d: &Path, name: &str) -> String {
    std::fs::read_to_string(d.join(name)).unwrap()
}

#[test]
fn copy_sends_no_price_unless_it_is_told_to_and_says_so() {
    let d = house("said");
    let said = does(&d, &["copy", "j.json", "yard.json", "--for", "Cedar Yard"]);
    assert!(said.contains("wrote yard.json: a copy for Cedar Yard") && said.contains("1 thing and 1 line") && said.contains("no hours, no costs, no markup, no other party's prices"), "{said}");
    assert!((3..=4).contains(&said.trim().lines().count()), "{said}");
    assert!(!text(&d, "yard.json").contains("4.17") && !text(&d, "yard.json").contains("the builder's book, by"));
    let est = does(&d, &["estimate", "yard.json"]);
    assert!(est.contains("The price was not sent with this copy") && !est.contains("kept by the builder"));
    // The words stand on either side of the party, and each says what it sent.
    let said = does(&d, &["copy", "j.json", "costs.json", "--for", "Pat Owner", "--with", "costs"]);
    assert!(said.contains("overhead, profit and the price, $418.44") && said.contains("no other party's prices") && !said.contains("no costs") && !said.contains("no markup"), "{said}");
    assert!(text(&d, "costs.json").contains("4.17"));
    let said = does(&d, &["copy", "j.json", "price.json", "--with", "price", "--for", "Pat Owner"]);
    assert!(said.contains("the price, $418.44, and each part's price") && said.contains("no hours, no costs, no markup, no other party's prices"), "{said}");
    assert!(!text(&d, "price.json").contains("4.17"));
    // 333.60 and 11 % of it, 36.70, are 370.30; 13 % of that is 48.14: 418.44.
    assert!(does(&d, &["estimate", "price.json"]).contains("$418.44"));
}

#[test]
fn what_is_not_offered_is_refused_in_one_line_and_nothing_is_written() {
    let d = house("refused");
    for args in [&["--for", "Cedar Yard", "--with", "quotes"][..], &["--for", "Cedar Yard", "--with"], &["--for", "Cedar Yard", "--with", "costs", "--with", "price"], &["--with", "costs", "--for"], &["--for", "Cedar Yard", "--costs"]] {
        let (ok, said) = run(&d, &[&["copy", "j.json", "x.json"][..], args].concat());
        assert!(!ok && said.trim().lines().count() == 1 && said.contains("--with"), "{args:?}: {said}");
        assert!(!d.join("x.json").exists());
    }
}

#[test]
fn an_untouched_copy_leaves_the_jobs_bytes() {
    let d = house("bytes");
    let was = text(&d, "j.json");
    does(&d, &["copy", "j.json", "yard.json", "--for", "Cedar Yard"]);
    let said = does(&d, &["compare", "j.json", "yard.json"]);
    assert!(said.contains("things: 0 added, 0 removed, 0 changed, 0 both changed") && said.contains("lines: 0 added, 0 removed, 0 changed, 0 both changed") && !said.contains("price removed"), "{said}");
    assert!(does(&d, &["take", "j.json", "yard.json", "--all"]).contains("nothing to take"));
    assert_eq!(text(&d, "j.json"), was);
}

#[test]
fn a_price_typed_on_the_copy_is_listed_by_the_party_and_waits_for_the_builders_word() {
    let d = house("priced");
    does(&d, &["copy", "j.json", "yard.json", "--for", "Cedar Yard"]);
    does(&d, &["set", "yard.json", "wall-0004", "unit_cost", "3.95", "--status", "Known", "--source", "our list"]);
    let said = does(&d, &["compare", "j.json", "yard.json"]);
    assert!(said.contains("priced    wall 1 (wall-0004), line Lap siding, unit cost: $4.17/SF; in the copy $3.95/SF") && said.contains("by Cedar Yard: our list") && said.contains("1 priced"), "{said}");
    let was = text(&d, "j.json");
    let said = does(&d, &["take", "j.json", "yard.json", "--all"]);
    assert!(said.contains("the job's own price stands") && said.contains("--use-copy \"wall-0004: Lap siding, unit cost\""), "{said}");
    assert_eq!(text(&d, "j.json"), was);
    // 80 x 3.95 = 316.00.
    assert!(does(&d, &["take", "j.json", "yard.json", "--use-copy", "wall-0004: Lap siding, unit cost"]).contains("the job cost was $333.60 and is now $316.00"));
}
