//! Call 392 at the command line: a price typed on a line prices its material, where the material has none. The job, the
//! steps and the figures are `demos/typed.md`'s. Made-up jobs, made-up names and prices.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_plumbline");
const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];
const GYPSUM: &str = "Gypsum board, hung and finished";

fn run(dir: &Path, args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN).current_dir(dir).args(args).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), said)
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let (code, said) = run(dir, args);
    assert_eq!(code, 0, "{args:?}\n{said}");
    said
}

fn first_path(said: &str) -> String {
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(|w| w.rsplit_once('-').is_some_and(|(a, b)| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase()) && b.len() == 4 && b.chars().all(|c| c.is_ascii_digit()))).unwrap_or("").to_string()
}

/// The two walls of `madeof`, nothing priced: (folder, wall 1, wall 2).
fn walls(tag: &str) -> (PathBuf, String, String) {
    let dir = std::env::temp_dir().join(format!("plumbline-392-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["new", "j.json", "Two made-up walls (not a real job)"]);
    ok(&dir, &["import", "assemblies", "j.json", "starter"]);
    let level = first_path(&ok(&dir, &[&["level", "j.json", "Main", "--elevation", "0 ft", "--height", "9 ft"][..], &A[..]].concat()));
    let lap = first_path(&ok(&dir, &[&["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"][..], &A[..]].concat()));
    let brick = first_path(&ok(&dir, &[&["type", "j.json", "wall", "Brick, 6 in", "--thickness", "6 in"][..], &A[..]].concat()));
    ok(&dir, &["set", "j.json", "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]);
    ok(&dir, &["set", "j.json", "Brick, 6 in", "priced_as", "Exterior wall, 2x6, brick veneer"]);
    let one = first_path(&ok(&dir, &[&["wall", "j.json", &level, &lap, "--points", "0,0 20,0", "--height", "9 ft"][..], &A[..]].concat()));
    let two = first_path(&ok(&dir, &[&["wall", "j.json", &level, &brick, "--points", "0,30 20,30", "--height", "9 ft"][..], &A[..]].concat()));
    (dir, one, two)
}

/// The first line of the estimate sheet for one line of one thing.
fn line_of(estimate: &str, path: &str, description: &str) -> String {
    let mut on = false;
    for l in estimate.lines() {
        if !l.starts_with(' ') {
            on = l.contains(&format!("({path})"));
        } else if on && l.starts_with(&format!("  {description} ")) {
            return l.to_string();
        }
    }
    panic!("{path} has no line {description:?}\n{estimate}")
}

fn unit_cost(dir: &Path, wall: &str, line: &str, price: &str) -> (i32, String) {
    run(dir, &[&["set", "j.json", wall, "unit_cost", price, "--line", line][..], &A[..]].concat())
}

#[test]
fn t1_a_price_typed_on_a_line_prices_its_material_and_says_what_the_price_list_says() {
    let (dir, one, two) = walls("t1");
    let (code, said) = unit_cost(&dir, &one, "Wall sheathing", "$18.40");
    assert_eq!(code, 0, "{said}");
    // The words of `set <job> "Wall sheathing" price`, and nothing of the line no longer following.
    let (twin, _, _) = walls("t1-by-name");
    let by_name = ok(&twin, &[&["set", "j.json", "Wall sheathing", "price", "$18.40"][..], &A[..]].concat());
    assert_eq!(said, by_name);
    assert!(said.contains("the estimator's price for Wall sheathing prices 2 lines on 2 things"), "{said}");
    assert!(!said.contains("no longer follows"), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &one, "Wall sheathing").contains("$110.40"), "{est}");
    assert!(line_of(&est, &two, "Wall sheathing").contains("$110.40"), "{est}");
    let list = ok(&dir, &["price", "j.json", "list"]);
    let row: Vec<&str> = list.lines().skip_while(|l| !l.starts_with("Wall sheathing  [Material]")).take(3).collect();
    assert!(row.iter().any(|l| l.contains("$18.40/sheet") && l.contains("made-up")), "{row:?}");
    // Wall 1's line is still made of the material.
    let after: Vec<&str> = est.lines().skip_while(|l| *l != line_of(&est, &one, "Wall sheathing")).take(2).collect();
    assert!(after.get(1).is_some_and(|l| l.contains("made of \"Wall sheathing\"")), "{after:?}");
}

#[test]
fn t2_typed_again_it_is_the_lines_own_and_t3_tied_back() {
    let (dir, one, two) = walls("t2");
    unit_cost(&dir, &one, "Wall sheathing", "$18.40");
    let (code, said) = unit_cost(&dir, &one, "Wall sheathing", "$20");
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("no longer follows \"Wall sheathing\""), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &one, "Wall sheathing").contains("$120.00"), "{est}");
    assert!(line_of(&est, &two, "Wall sheathing").contains("$110.40"), "{est}");
    ok(&dir, &["set", "j.json", &one, "made_of", "Wall sheathing", "--line", "Wall sheathing"]);
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &one, "Wall sheathing").contains("$110.40"), "{est}");
}

#[test]
fn t4_a_price_of_nothing_is_the_lines_own_and_t5_the_unit_is_the_materials() {
    let (dir, one, two) = walls("t4");
    let (code, said) = unit_cost(&dir, &one, GYPSUM, "$0");
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("no longer follows \"Gypsum board\""), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &one, GYPSUM).contains("$0.00"), "{est}");
    assert!(line_of(&est, &two, GYPSUM).contains("no figure"), "{est}");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (code, said) = unit_cost(&dir, &two, GYPSUM, "$0.46/SF");
    assert_ne!(code, 0, "{said}");
    assert!(said.contains("Gypsum board: it is bought by the sheet and priced by the SF"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    let (code, said) = unit_cost(&dir, &two, GYPSUM, "$14.75/sheet");
    assert_eq!(code, 0, "{said}");
    assert!(said.contains("the estimator's price for Gypsum board prices 1 line on 1 thing"), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &two, GYPSUM).contains("$103.25"), "{est}");
    assert!(line_of(&est, &one, GYPSUM).contains("$0.00"), "{est}");
}

#[test]
fn t6_unknown_typed_on_a_line_is_as_it_was() {
    let (dir, one, two) = walls("t6");
    unit_cost(&dir, &one, "Wall sheathing", "$18.40");
    let (code, said) = run(&dir, &["set", "j.json", &two, "unit_cost", "unknown", "--line", "Wall sheathing", "--status", "Unknown", "--source", "made-up"]);
    assert_eq!(code, 0, "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &two, "Wall sheathing").contains("no figure"), "{est}");
    let list = ok(&dir, &["price", "j.json", "list"]);
    let row: Vec<&str> = list.lines().skip_while(|l| !l.starts_with("Wall sheathing  [Material]")).take(3).collect();
    assert!(row.iter().any(|l| l.contains("$18.40/sheet")), "{row:?}");
}
