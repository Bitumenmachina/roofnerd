//! Call 538, contract 538B: a typed quantity keeps its unit, and a price list its own word. Worked by hand: a closed house 36 ft
//! by 28 ft to the outside face, 9 ft high, is 1,152 SF of siding; with the assembly's 10 % and $2.85/SF, $3,611.52. 500 typed on
//! wall 1's line ($1,015.74 of it, and $2,595.78 on the other three) is 500 SF: 550 with the 10 %, $1,567.50, and $4,163.28 in all. Every name and dollar is made up.

use std::path::{Path, PathBuf};
use std::process::Command;

const A: [&str; 4] = ["--status", "Assumed", "--source", "sketch"];
const SIDING: &str = "Lap siding";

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
fn assumed(dir: &Path, args: &[&str]) -> String {
    does(dir, &[args, &A[..]].concat())
}

#[track_caller]
fn refused(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(!ok, "{args:?} was taken: {said}");
    said
}

/// The judge's m3 house, priced at $3,611.52.
fn house(name: &str) -> PathBuf {
    let dir: PathBuf = std::env::temp_dir().join(format!("call538b-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    does(&dir, &["new", "j.json", "Fox Run"]);
    assumed(&dir, &["level", "j.json", "L1", "--elevation", "0 ft", "--height", "9 ft"]);
    assumed(&dir, &["type", "j.json", "wall", "E", "--thickness", "6 in"]);
    assumed(&dir, &["wall", "j.json", "L1", "E", "--points", "0,0 36,0 36,28 0,28", "--closed", "--face", "outside", "--height", "9 ft"]);
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    does(&dir, &["set", "j.json", "E", "priced_as", "Exterior wall, 2x6, lap siding"]);
    does(&dir, &["set", "j.json", SIDING, "price", "$2.85", "--status", "Known", "--source", "yard quote 114"]);
    assumed(&dir, &["set", "j.json", "job-0001", "overhead", "0"]);
    assumed(&dir, &["set", "j.json", "job-0001", "profit", "0"]);
    dir
}

fn quantity(dir: &Path, typed: &str, line: &str) -> String {
    assumed(dir, &["set", "j.json", "wall 1", "quantity", typed, "--line", line])
}

#[test]
fn a_plain_number_is_in_the_lines_own_unit_and_the_price_is_said() {
    for typed in ["500", "5", "250 + 250", "500 SF", "5 SQ"] {
        // ("5" alone is 5 SF: 5.5 with the 10 %, $15.68.)
        let d = house("plain");
        let said = quantity(&d, typed, SIDING);
        let (sf, price) = if typed == "5" { ("5.50 SF", "$2,611.46") } else { ("550.00 SF", "$4,163.28") };
        assert!(said.contains(&format!("the price was $3,611.52 and is {price}")), "{typed}: {said}");
        assert!(!said.contains("now comes out in"), "{typed}: {said}");
        let est = does(&d, &["estimate", "j.json"]);
        assert!(est.contains(sf), "{typed}: {est}");
    }
}

#[test]
fn a_thousand_typed_with_its_comma_and_a_half() {
    let d = house("comma");
    assert!(quantity(&d, "1,000", SIDING).contains("is $5,730.78"));
    // 1/2 SF, 0.55 with the 10 %, at $2.85: $1.57.
    assert!(quantity(&d, "1/2", SIDING).contains("the price was $5,730.78 and is $2,597.35"));
}

#[test]
fn a_unit_that_is_typed_is_taken_and_what_it_cost_is_said() {
    let d = house("typed");
    let said = quantity(&d, "40 LF", SIDING);
    assert!(said.contains("the line now comes out in LF; it came out in SF") && said.contains("the price was $3,611.52 and is $2,595.78"), "{said}");
}

#[test]
fn a_count_stays_a_count_and_a_labor_line_its_measure() {
    let d = house("labor");
    // A labor line in SF, by the hour, takes so many SF. A plain number was taken as SF too (call 538); since call 543, ruling 4, it is
    // asked which, and the job stands.
    does(&d, &["line", "j.json", "wall 1", "Siding, hung", "net_area"]);
    assumed(&d, &["set", "j.json", "wall 1", "order", "50 SF/hr", "--line", "Siding, hung"]);
    let was = std::fs::read(d.join("j.json")).unwrap();
    let (taken, said) = run(&d, &["set", "j.json", "wall 1", "quantity", "5000", "--line", "Siding, hung", "--status", "Assumed", "--source", "sketch"]);
    assert!(!taken && said.contains("5000 SF of work, or 5000 hr"), "{said}");
    assert!(std::fs::read(d.join("j.json")).unwrap() == was, "a refusal wrote over the job");
    let said = quantity(&d, "5000 SF", "Siding, hung");
    assert!(!said.contains("now comes out in"), "{said}");
    does(&d, &["line", "j.json", "wall 1", "Anchors", "12", "--status", "Known", "--source", "made-up count"]);
    let said = quantity(&d, "14", "Anchors");
    assert!(said.contains("quantity = 14\n") && !said.contains("now comes out in"), "{said}");
    // A line typed as 1 LS, then 2, is 2 LS; and one by the thousand is by the thousand still.
    for (unit, line) in [("LS", "Permit"), ("M", "Clips"), ("CY", "Fill"), ("mo", "Fence")] {
        assumed(&d, &["line", "j.json", "job", line, &format!("1 {unit}"), "--cost-type", "general"]);
        assumed(&d, &["set", "j.json", "job", "unit_cost", "10", "--line", line]);
        let said = assumed(&d, &["set", "j.json", "job", "quantity", "3", "--line", line]);
        assert!(!said.contains("now comes out in"), "{unit}: {said}");
        let est = does(&d, &["estimate", "j.json"]);
        assert!(est.lines().any(|l| l.contains("3.00") && l.contains(&format!("$10.00/{unit}")) && l.contains("30.00")), "{unit}: {est}");
    }
}

#[test]
fn a_price_lists_row_keeps_its_own_word() {
    let d = house("list");
    assumed(&d, &["set", "j.json", "Batt insulation", "price", "$1.10"]);
    does(&d, &["export", "prices", "j.json", "k.csv"]);
    let first = std::fs::read(d.join("k.csv")).unwrap();
    let text = String::from_utf8_lossy(&first).to_string();
    assert!(text.contains("Lap siding,SF,2.85,,Known,yard quote 114") && text.contains("Batt insulation,SF,1.1,,Assumed,sketch"), "{text}");
    for how in [&["--status", "Assumed", "--source", "roundtrip"][..], &["--status", "Known", "--source", "roundtrip"], &[]] {
        does(&d, &[&["import", "prices", "j.json", "k.csv"], how].concat());
        does(&d, &["export", "prices", "j.json", "k2.csv"]);
        assert_eq!(text, String::from_utf8_lossy(&std::fs::read(d.join("k2.csv")).unwrap()), "{how:?}");
    }
    // A row with no word of its own takes the one given; one with its own does not.
    std::fs::write(d.join("two.csv"), "Material,Bought by,Price,How sure,Where from\nLap siding,SF,2.90,Known,yard quote 115\nBatt insulation,SF,1.20,,\n").unwrap();
    let said = assumed(&d, &["import", "prices", "j.json", "two.csv"]);
    assert!(said.contains("1 row keeps its own how sure and where from"), "{said}");
    does(&d, &["export", "prices", "j.json", "k3.csv"]);
    let text = std::fs::read_to_string(d.join("k3.csv")).unwrap();
    assert!(text.contains("Lap siding,SF,2.9,,Known,yard quote 115") && text.contains("Batt insulation,SF,1.2,,Assumed,sketch"), "{text}");
    // A price typed over ours, with our old words left beside it, is not the old quote's: it takes the word given.
    std::fs::write(d.join("over.csv"), "Material,Bought by,Price,How sure,Where from\nLap siding,SF,3.05,Known,yard quote 115\n").unwrap();
    assumed(&d, &["import", "prices", "j.json", "over.csv"]);
    does(&d, &["export", "prices", "j.json", "k4.csv"]);
    let text = std::fs::read_to_string(d.join("k4.csv")).unwrap();
    assert!(text.contains("Lap siding,SF,3.05,,Assumed,sketch"), "{text}");
}

#[test]
fn a_supplier_quote_the_job_does_not_use_round_trips_too() {
    let d = house("quote");
    assumed(&d, &["set", "j.json", SIDING, "quote", "$2.70", "--supplier", "North Yard"]);
    assumed(&d, &["set", "j.json", "Batt insulation", "quote", "$1.00", "--supplier", "North Yard"]);
    // The job has no price of its own for the batts, on purpose, and a yard's quote stands beside it.
    assumed(&d, &["set", "j.json", "Batt insulation", "price", "unknown"]);
    does(&d, &["export", "prices", "j.json", "k.csv"]);
    let text = std::fs::read_to_string(d.join("k.csv")).unwrap();
    assert!(text.contains("Batt insulation,SF,,,Unknown,sketch") && text.contains("Batt insulation,SF,1,North Yard,Assumed,sketch"), "{text}");
    for how in [&A[..], &[]] {
        does(&d, &[&["import", "prices", "j.json", "k.csv"], how].concat());
        does(&d, &["export", "prices", "j.json", "k2.csv"]);
        assert_eq!(text, std::fs::read_to_string(d.join("k2.csv")).unwrap(), "{how:?}");
    }
    // A yard new to it, written on the same list, prices the job as his own list does (call 108).
    std::fs::write(d.join("more.csv"), format!("{text}Batt insulation,SF,1.05,South Yard,Assumed,a phone call\n")).unwrap();
    assert!(does(&d, &["import", "prices", "j.json", "more.csv"]).contains("the job had no price for it and takes South Yard's"));
}

#[test]
fn the_job_is_taken_by_what_the_program_calls_it() {
    let d = house("job");
    for (i, name) in ["the job", "job", "The Job", "Fox Run", "fox run", "job-0001"].iter().enumerate() {
        let said = does(&d, &["line", "j.json", name, &format!("Dumpster {i}"), "1", "--status", "Known", "--source", "made-up count", "--cost-type", "general"]);
        assert!(said.contains("added to job-0001"), "{name}: {said}");
    }
    assert!(assumed(&d, &["set", "j.json", "the job", "overhead", "10"]).contains("job-0001"));
    does(&d, &["remove-line", "j.json", "the job", "Dumpster 0"]);
    does(&d, &["show", "j.json"]);
    // A thing of the job's that is called "job" is that thing.
    assumed(&d, &["type", "j.json", "wall", "Job", "--thickness", "4 in"]);
    assert!(!run(&d, &["line", "j.json", "job", "Tape", "1", "--status", "Known", "--source", "made-up count", "--cost-type", "general"]).1.contains("added to job-0001"));
}

#[test]
fn a_line_is_typed_in_any_unit_the_estimate_prints() {
    let d = house("units");
    assumed(&d, &["line", "j.json", "the job", "Permit", "1 LS", "--cost-type", "general"]);
    assumed(&d, &["set", "j.json", "the job", "unit_cost", "$450/LS", "--line", "Permit"]);
    let est = does(&d, &["estimate", "j.json"]);
    assert!(est.lines().any(|l| l.trim_start().starts_with("General conditions") && l.contains("$450.00")), "{est}");
    for (typed, unit) in [("8 hr", "hr"), ("2 sheets", "sheet"), ("3 days", "day"), ("2 weeks", "wk"), ("1 month", "mo"), ("4 rolls", "roll"), ("6 boxes", "box"), ("5 bags", "bag"), ("2 pails", "pail"), ("12 gal", "gal"), ("40 lbs", "lb"), ("3 bundles", "bundle"), ("2.5 M", "M"), ("1 lump sum", "LS")] {
        let name = format!("Sundry {typed}");
        assumed(&d, &["line", "j.json", "the job", &name, typed, "--cost-type", "general"]);
        let said = assumed(&d, &["set", "j.json", "the job", "unit_cost", &format!("$2/{unit}"), "--line", &name]);
        assert!(said.contains("unit cost"), "{typed}: {said}");
    }
    // And the same typed as the quantity of a line there already.
    assert!(assumed(&d, &["set", "j.json", "the job", "quantity", "3 M", "--line", "Sundry 2.5 M"]).lines().all(|l| !l.contains("now comes out in")));
    for typed in ["3 furlongs", "5 m", "60 boards"] {
        let said = refused(&d, &[&["line", "j.json", "the job", "Sundry", typed, "--cost-type", "general"], &A[..]].concat());
        assert!(said.contains("is not a measure") && said.contains("LF, SF, SQ, CY, EA, LS, hr, day, wk, mo, sheet, roll, box, bag, pail, gal, lb, bundle, M"), "{typed}: {said}");
    }
    // One count is not another, and is no length.
    for typed in ["2 hr + 1 day", "2 hr * 3 sheets", "2 rolls + 4 LF"] {
        refused(&d, &[&["set", "j.json", "the job", "quantity", typed, "--line", "Permit"], &A[..]].concat());
    }
    // The job as saved opens again, and the assembly list, the workbook and the CSV take it.
    does(&d, &["export", "estimate", "j.json", "e.csv"]);
    assert!(std::fs::read_to_string(d.join("e.csv")).unwrap().contains("LS"));
}

#[test]
fn what_is_not_labor_is_not_said_to_be_switched_off_and_nothing_of_what_is_said() {
    let d = house("off");
    assumed(&d, &["line", "j.json", "the job", "Permit runner", "1 LS", "--cost-type", "general"]);
    let said = refused(&d, &["labor", "j.json", "job-0001", "off", "--line", "Permit runner"]);
    assert!(said.contains("Permit runner is General conditions: only a Labor line is switched off"), "{said}");
    does(&d, &["line", "j.json", "the job", "Shoring", "0", "--status", "Known", "--source", "made-up count", "--cost-type", "general"]);
    let est = does(&d, &["estimate", "j.json"]);
    assert!(est.contains(" with a quantity of 0"), "{est}");
}
