//! Contract 501F at the command line: a request saved again by a Macintosh, and by one system and another. The figures are in
//! `demos/bids.md` (b25). Every name and price is made up.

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

fn folder(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-501f-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn read(dir: &Path, name: &str) -> Vec<Vec<String>> {
    buildos_sheets::read(&std::fs::read(dir.join(name)).unwrap(), None).unwrap().rows
}

/// The rows as a Macintosh's older spreadsheet saves them: lines that end in a carriage return alone, "ñ" and the dash in its own
/// letters, and "?" for what it has no letter for.
fn on_a_macintosh(rows: &[Vec<String>]) -> Vec<u8> {
    let cell = |c: &String| format!("\"{}\"", c.replace('"', "\"\""));
    let text = rows.iter().map(|r| r.iter().map(cell).collect::<Vec<_>>().join(",") + "\r").collect::<String>();
    text.chars().map(|c| match c { 'ñ' => 0x96, '\u{2013}' => 0xd0, c if c.is_ascii() => c as u8, _ => b'?' }).collect()
}

/// One wall, 24 ft by 9 ft: 216 SF at $2.00 is $432.00.
#[test]
fn a_request_saved_on_a_macintosh_finds_its_row() {
    let dir = folder("mac");
    let a = ["--status", "Assumed", "--source", "made-up"];
    let with = |args: &[&str]| ok(&dir, &[args, &a[..]].concat());
    ok(&dir, &["new", "j.json", "Peña cottage – 2½ story (made up)"]);
    with(&["level", "j.json", "Main", "--elevation", "0 ft", "--height", "9 ft"]);
    with(&["type", "j.json", "wall", "Six", "--thickness", "6 in"]);
    with(&["wall", "j.json", "level-0002", "type-0003", "--points", "0,0 24,0", "--height", "9 ft"]);
    ok(&dir, &["line", "j.json", "wall-0004", "Backer board ½ in × 3 ft", "net_area", "--division", "9"]);
    ok(&dir, &["export", "subcontractor", "j.json", "r.csv", "--division", "9"]);
    let mut rows = read(&dir, "r.csv");
    let at = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap() + 1;
    assert_eq!(rows[at][0], "No. 4: Backer board 1/2 in x 3 ft");
    rows[at][7] = "2".into();
    std::fs::write(dir.join("back.csv"), on_a_macintosh(&rows)).unwrap();
    let said = ok(&dir, &["import", "bid", "j.json", "back.csv", "--from", "Birch"]);
    assert!(said.contains("$432.00") && said.contains("Not priced: 0") && said.contains("1 row's name was changed in transit, and is read as ours: wall 1: Backer board ½ in × 3 ft"), "{said}");
    assert!(!said.contains("no longer has this line") && !said.contains("the job no longer asks for"), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every row at $10.00 on three requests: the kitchen sink's row is priced on one of them.
#[test]
fn a_fixture_is_priced_on_one_request_of_three() {
    let dir = folder("systems");
    ok(&dir, &["sixteen", "j.json"]);
    let mut priced = 0;
    for (system, name) in [("Cold water", "c.csv"), ("Hot water", "h.csv"), ("Sanitary", "s.csv")] {
        ok(&dir, &["export", "subcontractor", "j.json", name, "--system", system]);
        let rows = read(&dir, name);
        priced += rows.iter().filter(|r| r.len() > 8 && r[1] == "kitchen sink").count();
        assert_eq!(rows.iter().any(|r| r.first().is_some_and(|c| c == "Priced on the request for Cold water, not here:")), system != "Cold water");
    }
    assert_eq!(priced, 1);
    let _ = std::fs::remove_dir_all(&dir);
}
