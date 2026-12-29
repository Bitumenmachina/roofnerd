//! Call 537: two mends of call 533 met. A priced line with no cost type is in no price and the builder's page says so (contract
//! 533A); a copy sent with the price carries the builder's price as a figure (contract 533E). The copy's page says the same line.
//! Worked by hand: a wall 20 ft by 9 ft, its siding at $10.00/SF, is 180 SF and $1,800.00; with 10 % and 10 %, $2,178.00. A
//! permit typed at $1,500.00 with no cost type is in neither. Every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up"];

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

#[track_caller]
fn known(dir: &Path, args: &[&str]) -> String {
    does(dir, &[args, &K[..]].concat())
}

fn made(dir: &Path, args: &[&str]) -> String {
    let said = known(dir, args);
    let word = |w: &&str| w.rsplit_once('-').is_some_and(|(a, n)| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase()) && n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()));
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(word).unwrap_or_else(|| panic!("no tag in {said}")).to_string()
}

fn cabin() -> PathBuf {
    let dir: PathBuf = std::env::temp_dir().join(format!("call537-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    does(&dir, &["new", "j.json", "A made-up cabin"]);
    let level = made(&dir, &["level", "j.json", "Main", "--elevation", "0 ft", "--height", "9 ft"]);
    let outside = made(&dir, &["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"]);
    known(&dir, &["set", "j.json", "job-0001", "overhead", "10"]);
    known(&dir, &["set", "j.json", "job-0001", "profit", "10"]);
    let wall = made(&dir, &["wall", "j.json", &level, &outside, "--points", "0,0 20,0", "--height", "9 ft"]);
    does(&dir, &["line", "j.json", &wall, "Siding", "net_area", "--cost-type", "subcontract", "--division", "7"]);
    known(&dir, &["set", "j.json", &wall, "unit_cost", "10", "--line", "Siding"]);
    does(&dir, &["line", "j.json", "job-0001", "Permit", "1", "--status", "Known", "--source", "made-up count", "--division", "1"]);
    known(&dir, &["set", "j.json", "job-0001", "unit_cost", "1500", "--line", "Permit"]);
    dir
}

const LEFT_OUT: &str = "It leaves out 1 item of work that is priced and not yet in this price: Running the job";

#[test]
fn a_copy_sent_with_the_price_says_the_priced_line_that_is_in_no_price() {
    let d = cabin();
    let builders = does(&d, &["proposal", "j.json"]);
    assert!(builders.contains("$2,178.00") && builders.contains(LEFT_OUT), "{builders}");
    for with in ["price", "costs"] {
        let copy = format!("{with}.json");
        does(&d, &["copy", "j.json", &copy, "--for", "Pat Owner", "--with", with]);
        let copys = does(&d, &["proposal", &copy]);
        assert!(copys.contains("$2,178.00"), "--with {with}: {copys}");
        assert!(copys.contains(LEFT_OUT), "--with {with}: {copys}");
        assert!(!copys.contains("with no price yet"), "--with {with}: the line has a price, and is not said to have none: {copys}");
    }
    // A job with no such line sends none, and its copy's file names none.
    does(&d, &["cost-type", "j.json", "job-0001", "general", "--line", "Permit"]);
    does(&d, &["copy", "j.json", "all.json", "--for", "Pat Owner", "--with", "price"]);
    assert!(!std::fs::read_to_string(d.join("all.json")).unwrap().contains("\"untyped\""));
    assert!(!does(&d, &["proposal", "all.json"]).contains("not yet in this price"));
}
