//! Call 499 (contract 499B) at the command line: a row named with its level, and a bid awarded or declined. The figures are in
//! `demos/bids.md`. Every name and price is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let (good, said) = run(dir, args);
    assert!(good, "{args:?}\n{said}");
    said
}

/// The sample house, its Division 7 request priced at `price` a row.
fn sample(tag: &str, price: &str) -> (PathBuf, Vec<Vec<String>>) {
    let dir = std::env::temp_dir().join(format!("buildos-499b-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["sixteen", "j.json", "--assembled"]);
    ok(&dir, &["export", "subcontractor", "j.json", "d7.csv", "--division", "7"]);
    let read = buildos_sheets::read(&std::fs::read(dir.join("d7.csv")).unwrap(), None).unwrap();
    let mut rows = read.rows;
    let at = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap() + 1;
    for r in rows[at..].iter_mut().filter(|r| r.len() > 8 && r[0].starts_with("No. ")) {
        r[7] = price.into();
    }
    (dir, rows)
}

fn write(dir: &Path, name: &str, rows: &[Vec<String>]) {
    let cell = |c: &String| format!("\"{}\"", c.replace('"', "\"\""));
    std::fs::write(dir.join(name), rows.iter().map(|r| r.iter().map(cell).collect::<Vec<_>>().join(",") + "\n").collect::<String>()).unwrap();
}

fn bid_of(list: &str) -> String {
    let at = list.find("(bid-").unwrap() + 1;
    list[at..].split(')').next().unwrap().to_string()
}

/// The south wall is on two floors, and each has a "Lap siding": 250.239 SF and 321.2 SF.
#[test]
fn a_row_is_named_with_its_level_where_two_would_have_one_name() {
    let (dir, rows) = sample("level", "1.00");
    let siding = |r: &Vec<String>, level: &str| r.len() > 12 && r[1] == "south wall" && r[2] == "Lap siding" && r[12] == level;
    assert_eq!(rows.iter().filter(|r| siding(r, "first floor") || siding(r, "second floor")).count(), 2);
    let less: Vec<Vec<String>> = rows.iter().filter(|r| !siding(r, "second floor")).cloned().collect();
    write(&dir, "one.csv", &less);
    let said = ok(&dir, &["import", "bid", "j.json", "one.csv", "--from", "Birch"]);
    assert!(said.contains("Not priced: 1 (south wall, second floor: Lap siding)"), "{said}");
    assert!(said.contains("1 line of the job is not on their sheet: south wall, second floor: Lap siding"), "{said}");
    let less: Vec<Vec<String>> = less.into_iter().filter(|r| !siding(r, "first floor")).collect();
    write(&dir, "two.csv", &less);
    let said = ok(&dir, &["import", "bid", "j.json", "two.csv", "--from", "Birch"]);
    assert!(said.contains("Not priced: 2 (south wall, first floor: Lap siding; south wall, second floor: Lap siding)"), "{said}");
    // Next to nothing, and the rows of the bid shown: no two one name where the level parts them, and no level where the name is enough.
    write(&dir, "all.csv", &rows);
    ok(&dir, &["import", "bid", "j.json", "all.csv", "--from", "Birch"]);
    let list = ok(&dir, &["bids", "j.json"]);
    let show = ok(&dir, &["show", "j.json", &bid_of(&list)]);
    // `next to nothing: <row>, $1.00 against ...`, and `  <row>: 250.239 SF, at $1.00 = ...`.
    let low: Vec<&str> = list.lines().filter_map(|l| l.trim().strip_prefix("next to nothing: ")).map(|l| l.split(", $").next().unwrap()).collect();
    let shown: Vec<&str> = show.lines().filter(|l| l.contains(", at $")).map(|l| l.trim().rsplit_once(": ").unwrap().0).collect();
    // Two west windows stand on the first floor under one name, and the level cannot part those: a name comes twice only where
    // its level is said, and there are as many names as there are things of one name, line and level on the sheet.
    let names: std::collections::BTreeSet<&str> = shown.iter().copied().collect();
    let on_sheet = || rows.iter().filter(|r| r.len() > 8 && r[0].starts_with("No. "));
    let parted: std::collections::BTreeSet<(&str, &str, &str)> = on_sheet().map(|r| (&r[1][..], &r[2][..], r.get(12).map_or("", |c| &c[..]))).collect();
    assert_eq!((shown.len(), names.len()), (on_sheet().count(), parted.len()), "{shown:#?}");
    for of in [low, shown] {
        assert!(of.len() > 10 && of.iter().all(|n| n.contains(" floor: ") || of.iter().filter(|m| *m == n).count() == 1), "{of:#?}");
    }
    assert!(show.contains("south wall, second floor: Lap siding") && !show.contains("plane 1, "), "{show}");
    // A cell he changed is named the same way.
    let mut changed = rows.clone();
    changed.iter_mut().find(|r| siding(r, "second floor")).unwrap()[9] = "patching".into();
    write(&dir, "changed.csv", &changed);
    let said = ok(&dir, &["import", "bid", "j.json", "changed.csv", "--from", "Birch"]);
    assert!(said.contains("south wall, second floor, Lap siding, Work: their sheet patching"), "{said}");
}

#[test]
fn a_bid_is_awarded_or_declined_with_how_sure_and_where_from() {
    let (dir, rows) = sample("award", "9.00");
    write(&dir, "a.csv", &rows);
    ok(&dir, &["import", "bid", "j.json", "a.csv", "--from", "Birch"]);
    let first = bid_of(&ok(&dir, &["bids", "j.json"]));
    ok(&dir, &["import", "bid", "j.json", "a.csv", "--from", "Clover"]);
    let list = ok(&dir, &["bids", "j.json"]);
    let second = bid_of(&list[list.find("Clover").unwrap()..]);
    let estimate = ok(&dir, &["estimate", "j.json"]);
    let before = std::fs::read(dir.join("j.json")).unwrap();
    // Refused in the trade's words, the job as it was.
    for (args, want) in [
        (vec!["award", "j.json", first.as_str()], "--status: Known or Assumed?"),
        (vec!["award", "j.json", first.as_str(), "--status", "Known"], "--source is required"),
        (vec!["award", "j.json", first.as_str(), "--status", "Unknown", "--source", "x"], "\"Unknown\": Known or Assumed?"),
        (vec!["award", "j.json", "wall-0010", "--status", "Known", "--source", "x"], "is not a bid"),
        (vec!["award", "j.json", "bid-9999", "--status", "Known", "--source", "x"], "no bid bid-9999"),
        (vec!["set", "j.json", first.as_str(), "status", "Accepted", "--status", "Known", "--source", "x"], "a bid is awarded or declined: "),
        (vec!["set", "j.json", first.as_str(), "total", "5", "--status", "Known", "--source", "x"], "a bid is awarded or declined: "),
    ] {
        let (good, said) = run(&dir, &args);
        assert!(!good && said.contains(want) && !said.contains("field"), "{args:?}\n{said}");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before, "{args:?}");
    }
    let said = ok(&dir, &["award", "j.json", &first, "--status", "Known", "--source", "signed letter, made up", "--beside"]);
    assert!(said.contains(&format!("{first}: Birch, on Division 7, Thermal and Moisture Protection: Awarded (signed letter, made up)")), "{said}");
    let said = ok(&dir, &["decline", "j.json", &second, "--status", "Assumed", "--source", "by phone"]);
    assert!(said.contains(": ~Declined (by phone)"), "{said}");
    let list = ok(&dir, &["bids", "j.json"]);
    assert!(list.contains("; Awarded (signed letter, made up)") && list.contains("; ~Declined (by phone)") && !list.contains("Submitted"), "{list}");
    assert!(ok(&dir, &["show", "j.json", &first]).contains("Awarded (signed letter, made up)"));
    // Awarded beside the price (call 538), it moves no figure, and the job saves back to itself.
    let is = ok(&dir, &["estimate", "j.json"]);
    let (award, rest): (Vec<&str>, Vec<&str>) = is.lines().partition(|l| l.contains("awarded, not in the price: "));
    assert_eq!((award.len(), rest), (1, estimate.lines().collect::<Vec<_>>()));
    assert!(ok(&dir, &["check", "j.json"]).contains("j.json: 3 things found"));
    // A second award on one scope is said, and so is a bid that takes the place of one decided.
    let said = ok(&dir, &["award", "j.json", &second, "--status", "Known", "--source", "letter", "--beside"]);
    assert!(said.contains("it was ~Declined (by phone)") && said.contains(&format!("also awarded on Division 7, Thermal and Moisture Protection: Birch ({first})")), "{said}");
    let said = ok(&dir, &["import", "bid", "j.json", "a.csv", "--from", "Birch"]);
    assert!(said.contains("the bid it takes the place of was Awarded (signed letter, made up): this one is Submitted"), "{said}");
}
