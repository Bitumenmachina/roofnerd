//! Call 389 (M5b): the yard's sheet out and back, at the command line, as `demos/yard.md` has it. Made-up jobs, made-up
//! names and prices.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_buildos");
const A: [&str; 4] = ["--status", "Assumed", "--source", "made-up"];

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

/// The starter, one storey, a lap siding wall and a brick veneer wall, each 20 ft long and 9 ft high.
fn two_walls(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("buildos-389-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["new", "j.json", "Two made-up walls (not a real job)"]);
    ok(&dir, &["import", "assemblies", "j.json", "starter"]);
    let level = first_path(&ok(&dir, &[&["level", "j.json", "Main", "--elevation", "0 ft", "--height", "9 ft"][..], &A[..]].concat()));
    let lap = first_path(&ok(&dir, &[&["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"][..], &A[..]].concat()));
    let brick = first_path(&ok(&dir, &[&["type", "j.json", "wall", "Brick, 6 in", "--thickness", "6 in"][..], &A[..]].concat()));
    ok(&dir, &["set", "j.json", "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]);
    ok(&dir, &["set", "j.json", "Brick, 6 in", "priced_as", "Exterior wall, 2x6, brick veneer"]);
    ok(&dir, &[&["wall", "j.json", &level, &lap, "--points", "0,0 20,0", "--height", "9 ft"][..], &A[..]].concat());
    ok(&dir, &[&["wall", "j.json", &level, &brick, "--points", "0,30 20,30", "--height", "9 ft"][..], &A[..]].concat());
    dir
}

/// The sheet to quote, with the yard's prices typed in its last column, by what is quoted.
fn typed_back(dir: &Path, from: &str, to: &str, prices: &[(&str, &str)]) {
    let text = std::fs::read_to_string(dir.join(from)).unwrap();
    let mut out = String::new();
    for line in text.lines() {
        let typed = prices.iter().find(|(n, _)| line.starts_with(&format!("{n},")) || line.starts_with(&format!("\"{n}\",")));
        match typed {
            Some((_, p)) => {
                let cut = line.strip_suffix(',').unwrap_or_else(|| panic!("the row ends in an empty Price: {line}"));
                out.push_str(&format!("{cut},{p}\n"));
            }
            None => out.push_str(&format!("{line}\n")),
        }
    }
    std::fs::write(dir.join(to), out).unwrap();
}

#[test]
fn y0_y1_the_sheet_to_quote_goes_out_with_a_price_column_and_comes_back() {
    let dir = two_walls("y1");
    ok(&dir, &["export", "supplier", "j.json", "quote.csv"]);
    let sheet = std::fs::read_to_string(dir.join("quote.csv")).unwrap();
    assert!(sheet.lines().any(|l| l == "What to quote,Quantity,Unit,How sure,Note,Unit price"), "{sheet}");
    typed_back(&dir, "quote.csv", "back.csv", &[("Wall sheathing", "19.10"), ("Gypsum board", "13.90"), ("Lap siding", "4.05"), ("Paint", "0"), ("Brick ties and flashing", "0.42")]);
    let kind = ok(&dir, &["kind", "back.csv"]);
    assert!(kind.trim_end().ends_with("back.csv: a price list"), "{kind}");
    let said = ok(&dir, &["import", "prices", "j.json", "back.csv", "--supplier", "North Yard", "--status", "Assumed", "--source", "made-up quote"]);
    assert!(said.contains("  set: 4\n"), "{said}");
    assert!(said.contains("NOTE: 8 rows North Yard did not quote: nothing is set for them"), "{said}");
    assert!(said.contains("Paint: $0.00 is not taken from a list as a price"), "{said}");
    assert!(said.contains("not read: the column \"How sure\""), "{said}");
    let est = ok(&dir, &["estimate", "j.json"]);
    // Sheets worked exact on the line since contract 411D: 2 x 5.9063 sheet x $19.10 = $225.62, 2 x 6.1875 x $13.90 =
    // $172.02, lap siding $801.90, and 180 SF of brick ties at $0.42 = $75.60 (call 542): $1,275.14 (contract 452B2, 5 % on the sheathing and 10 % on the siding; $1,115.90 before it).
    assert!(est.contains("$1,275.14"), "{est}");
    assert!(!est.contains("priced at $0.00"), "{est}");
}

#[test]
fn y5_the_recap_counts_the_lines_at_nothing_once() {
    let dir = two_walls("y5");
    ok(&dir, &["set", "j.json", "Paint", "price", "$0/gal", "--status", "Assumed", "--source", "owner furnishes"]);
    let est = ok(&dir, &["estimate", "j.json"]);
    assert_eq!(est.matches("2 lines are priced at $0.00").count(), 1, "{est}");
    ok(&dir, &["export", "estimate", "j.json", "out.csv"]);
    let out = std::fs::read_to_string(dir.join("out.csv")).unwrap();
    assert_eq!(out.lines().filter(|l| l.contains("Paint") && l.contains("its price is $0.00 as entered: nothing is charged for it")).count(), 2, "{out}");
}
