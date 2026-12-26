//! Call 392 at the command line: a price typed on a line prices its material, where the material has none. The job, the
//! steps and the figures are `demos/typed.md`'s. Made-up jobs, made-up names and prices.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");
const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];
const GYPSUM: &str = "Gypsum board, inside face";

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
    let dir = std::env::temp_dir().join(format!("buildos-392-{tag}-{}", std::process::id()));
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
    // Moved by call 393 (T3): the road's words, then the other line it priced.
    assert_eq!(said, format!("{by_name}also priced: \"Wall sheathing\" on wall 2\n"));
    assert!(said.contains("the estimator's price for Wall sheathing prices 2 lines on 2 things"), "{said}");
    assert!(!said.contains("no longer follows"), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    // 180 / 32 x 1.05 = 5.9063 sheets (contract 452B2; 5.625 before it): x $18.40 = $108.68, x $20 = $118.13, x $19 = $112.22.
    assert!(line_of(&est, &one, "Wall sheathing").contains("$108.68"), "{est}");
    assert!(line_of(&est, &two, "Wall sheathing").contains("$108.68"), "{est}");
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
    assert!(line_of(&est, &one, "Wall sheathing").contains("$118.13"), "{est}");
    assert!(line_of(&est, &two, "Wall sheathing").contains("$108.68"), "{est}");
    ok(&dir, &["set", "j.json", &one, "made_of", "Wall sheathing", "--line", "Wall sheathing"]);
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &one, "Wall sheathing").contains("$108.68"), "{est}");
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
    assert!(line_of(&est, &two, GYPSUM).contains("$91.27"), "{est}");
    assert!(line_of(&est, &one, GYPSUM).contains("$0.00"), "{est}");
}

#[test]
fn t6_unknown_typed_on_a_line_is_as_it_was() {
    let (dir, one, two) = walls("t6");
    unit_cost(&dir, &one, "Wall sheathing", "$18.40");
    let (code, said) = run(&dir, &["set", "j.json", &two, "unit_cost", "unknown", "--line", "Wall sheathing", "--status", "Unknown", "--source", "made-up"]);
    assert_eq!(code, 0, "{said}");
    // Call 393 (T1): the line has no price, and is not said to have one of its own.
    assert!(said.contains("the line no longer follows \"Wall sheathing\" in the price list; it has no price of its own"), "{said}");
    assert!(!said.contains("has its own price"), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &two, "Wall sheathing").contains("no figure"), "{est}");
    let list = ok(&dir, &["price", "j.json", "list"]);
    let row: Vec<&str> = list.lines().skip_while(|l| !l.starts_with("Wall sheathing  [Material]")).take(3).collect();
    assert!(row.iter().any(|l| l.contains("$18.40/sheet")), "{row:?}");
}

/// Call 393 (T7): unknown typed on a line whose material has no price: nothing changes, and it is said as the price by
/// name says it on that job.
#[test]
fn t9_unknown_where_there_is_nothing_to_clear_changes_nothing() {
    let (dir, one, _) = walls("t9");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let said = ok(&dir, &["set", "j.json", &one, "unit_cost", "unknown", "--line", "Wall sheathing", "--status", "Unknown", "--source", "waiting on a quote"]);
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    let by_name = ok(&dir, &["set", "j.json", "Wall sheathing", "price", "unknown", "--status", "Unknown", "--source", "waiting on a quote"]);
    assert_eq!(said, by_name);
    let est = ok(&dir, &["estimate", "j.json"]);
    let after: Vec<&str> = est.lines().skip_while(|l| *l != line_of(&est, &one, "Wall sheathing")).take(2).collect();
    assert!(after.get(1).is_some_and(|l| l.contains("made of \"Wall sheathing\"")), "{after:?}");
}

/// Call 393 (T8): the material's own figure typed on a line that follows it changes nothing, and says so.
#[test]
fn t10_the_materials_own_figure_changes_nothing() {
    let (dir, one, two) = walls("t10");
    unit_cost(&dir, &one, "Wall sheathing", "$18.40");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    for typed in ["$18.40", "$18.40/sheet"] {
        let (code, said) = unit_cost(&dir, &two, "Wall sheathing", typed);
        assert_eq!(code, 0, "{said}");
        assert_eq!(said, "nothing changed: the line follows \"Wall sheathing\" at $18.40/sheet\n");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before, "{typed}");
    }
    ok(&dir, &[&["set", "j.json", "Wall sheathing", "price", "$19.00/sheet"][..], &A[..]].concat());
    let est = ok(&dir, &["estimate", "j.json"]);
    assert!(line_of(&est, &one, "Wall sheathing").contains("$112.22"), "{est}");
    assert!(line_of(&est, &two, "Wall sheathing").contains("$112.22"), "{est}");
}

/// Call 393 (T5): a price typed with no where-from names the material, not its number; the job as it was.
#[test]
fn t12_no_number_in_a_refusal() {
    let (dir, one, _) = walls("t12");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (code, said) = run(&dir, &["set", "j.json", &one, "unit_cost", "$18.40", "--line", "Wall sheathing", "--status", "Assumed", "--source", ""]);
    assert_ne!(code, 0, "{said}");
    assert!(said.contains("Wall sheathing") && !said.contains("material-"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}
