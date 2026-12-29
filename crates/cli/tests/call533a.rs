//! Contract 533A: a typed line and a chosen assembly say what they do to the price. Each job is drawn from empty by the verbs; every
//! name and price is made up; `demos/typedline.md` has the figures by hand.

use std::path::{Path, PathBuf};
use std::process::Command;

const K: [&str; 4] = ["--status", "Known", "--source", "made-up"];

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_buildos")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn does(dir: &Path, args: &[&str]) -> String {
    let (ok, said) = run(dir, args);
    assert!(ok, "{args:?}: {said}");
    said
}

fn known(dir: &Path, args: &[&str]) -> String {
    does(dir, &args.iter().chain(&K).copied().collect::<Vec<_>>())
}

/// The tag a command says it made.
fn made(dir: &Path, args: &[&str]) -> String {
    let said = known(dir, args);
    let word = |w: &&str| w.rsplit_once('-').is_some_and(|(a, n)| !a.is_empty() && a.chars().all(|c| c.is_ascii_lowercase()) && n.len() == 4 && n.bytes().all(|b| b.is_ascii_digit()));
    said.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).find(word).unwrap_or_else(|| panic!("no tag in {said}")).to_string()
}

fn price(dir: &Path, thing: &str, line: &str, at: &str) -> String {
    known(dir, &["set", "j.json", thing, "unit_cost", at, "--line", line])
}

fn estimate(dir: &Path) -> String {
    does(dir, &["estimate", "j.json"])
}

/// What stands under a row of the recap, up to the next row of it.
fn under(estimate: &str, row: &str) -> String {
    let recap = &estimate[estimate.find("THE RECAP").expect("a recap")..];
    let mut lines = recap.lines().skip_while(|l| !l.starts_with(&format!("  {row}")));
    let first = lines.next().unwrap_or_else(|| panic!("no {row} in {recap}")).to_string();
    lines.take_while(|l| l.starts_with("                ")).fold(first, |all, l| all + "\n" + l)
}

/// An empty job with a level 9 ft high, a wall type 6 in thick, overhead 10 and profit 10.
fn begin(name: &str) -> (PathBuf, String, String) {
    let dir = std::env::temp_dir().join(format!("call533a-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    does(&dir, &["new", "j.json", "A made-up cabin"]);
    let level = made(&dir, &["level", "j.json", "Main", "--elevation", "0 ft", "--height", "9 ft"]);
    let outside = made(&dir, &["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"]);
    known(&dir, &["set", "j.json", "job-0001", "overhead", "10"]);
    known(&dir, &["set", "j.json", "job-0001", "profit", "10"]);
    (dir, level, outside)
}

/// A wall 20 ft by 9 ft, its siding at $10.00/SF: 180 SF, $1,800.00.
fn sided(name: &str) -> (PathBuf, String) {
    let (dir, level, outside) = begin(name);
    let wall = made(&dir, &["wall", "j.json", &level, &outside, "--points", "0,0 20,0", "--height", "9 ft"]);
    does(&dir, &["line", "j.json", &wall, "Siding", "net_area", "--cost-type", "subcontract", "--division", "7"]);
    price(&dir, &wall, "Siding", "10");
    (dir, wall)
}

/// Four walls 27 ft square to their outside faces.
fn box27(dir: &Path, level: &str, outside: &str) {
    known(dir, &["wall", "j.json", level, outside, "--points", "0,0 27,0 27,27 0,27", "--closed", "--face", "outside", "--height", "9 ft"]);
}

#[test]
fn a_priced_line_with_no_cost_type_is_said_where_it_is_typed_and_at_the_head() {
    let (dir, _) = sided("type");
    assert!(under(&estimate(&dir), "PRICE").contains("$2,178.00"), "1,800.00 x 1.21");
    let how = "in no price until it has a cost type: buildos cost-type j.json job-0001 \"<cost type>\" --line \"Permit\"";
    let said = does(&dir, &["line", "j.json", "job-0001", "Permit", "1", "--status", "Known", "--source", "made-up count", "--division", "1"]);
    assert!(said.contains(how), "{said}");
    let said = price(&dir, "job-0001", "Permit", "1500");
    assert!(said.contains(how), "{said}");
    let est = estimate(&dir);
    for row in ["Job cost", "PRICE"] {
        assert!(under(&est, row).contains("! leaves out 1 priced line with no cost type, $1,500.00"), "{}", under(&est, row));
    }
    assert!(under(&est, "PRICE").contains("$2,178.00"));
    let said = does(&dir, &["proposal", "j.json"]);
    assert!(said.contains("It leaves out 1 item of work that is priced and not yet in this price: Running the job"), "{said}");
    assert!(!said.contains("1 item of work with no price yet"), "{said}");
    assert!(said.contains("the price leaves out 1 priced line with no cost type, $1,500.00"), "to the builder: {said}");
    // Given one: 3,300.00 x 1.21.
    does(&dir, &["cost-type", "j.json", "job-0001", "general", "--line", "Permit"]);
    let est = estimate(&dir);
    assert!(under(&est, "PRICE").contains("$3,993.00") && !est.contains("no cost type"), "{est}");
    let said = price(&dir, "job-0001", "Permit", "1500");
    assert!(!said.contains("cost type"), "{said}");
    // A line typed with one says nothing of it.
    let said = does(&dir, &["line", "j.json", "job-0001", "Dumpster", "1", "--status", "Known", "--source", "made-up count", "--cost-type", "general"]);
    assert!(!said.contains("in no price"), "{said}");
}

#[test]
fn a_job_of_that_line_alone_says_it_beside_a_price_that_is_not_there() {
    let (dir, _, _) = begin("alone");
    does(&dir, &["line", "j.json", "job-0001", "Permit", "1", "--status", "Known", "--source", "made-up count"]);
    known(&dir, &["set", "j.json", "job-0001", "unit_cost", "1500", "--line", "Permit"]);
    let est = estimate(&dir);
    for row in ["Job cost", "PRICE"] {
        assert!(under(&est, row).contains("! leaves out 1 priced line with no cost type, $1,500.00"), "{est}");
    }
}

#[test]
fn a_type_priced_as_an_assembly_of_another_thickness_is_said() {
    let (dir, level, outside) = begin("slab");
    box27(&dir, &level, &outside);
    let slab = made(&dir, &["type", "j.json", "floor", "S8", "--thickness", "8 in"]);
    known(&dir, &["floor", "j.json", &level, &slab, "--walls"]);
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    let is = "\"S8\" is 8 in thick and \"Slab on grade, 4 in\" is for 4 in";
    let to = "\"Slab on grade, by its thickness\" goes by the thickness";
    let said = does(&dir, &["set", "j.json", "S8", "priced_as", "Slab on grade, 4 in"]);
    assert_eq!(said.matches(is).count(), 1, "{said}");
    assert!(said.contains(to), "{said}");
    let est = estimate(&dir);
    assert_eq!(est.matches(&format!("! {is}")).count(), 6, "each of the assembly's six lines: {est}");
    // 729 SF at 4 in: 9 CY, with 5 % waste 9.45: the quantity is the estimator's.
    assert!(est.contains("9.45 CY"), "{est}");
    let said = does(&dir, &["check", "j.json"]);
    assert!(said.contains(&format!("! {is}")), "{said}");
    // By its thickness: 729 x 8/12 / 27 = 18 CY, 18.9 with waste.
    let said = does(&dir, &["set", "j.json", "S8", "priced_as", "Slab on grade, by its thickness"]);
    assert!(!said.contains("thick and"), "{said}");
    let est = estimate(&dir);
    assert!(est.contains("18.90 CY") && !est.contains("thick and"), "{est}");
    assert!(!does(&dir, &["check", "j.json"]).contains("thick and"));
}

#[test]
fn a_thickness_measured_away_from_its_assembly_is_said() {
    let (dir, level, outside) = begin("measured");
    box27(&dir, &level, &outside);
    let slab = made(&dir, &["type", "j.json", "floor", "Garage", "--thickness", "4 in"]);
    known(&dir, &["floor", "j.json", &level, &slab, "--walls"]);
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    let said = does(&dir, &["set", "j.json", &slab, "priced_as", "Slab on grade, 4 in"]);
    assert!(!said.contains("thick and") && !does(&dir, &["check", "j.json"]).contains("thick and"), "4 in is 4 in: {said}");
    let said = does(&dir, &["measure", "j.json", &slab, "floor thickness", "8 in", "--source", "tape"]);
    assert!(said.contains("is 8 in thick and \"Slab on grade, 4 in\" is for 4 in"), "{said}");
    let said = does(&dir, &["measure", "j.json", &slab, "floor thickness", "4 in", "--source", "tape"]);
    assert!(!said.contains("thick and"), "back to 4 in: {said}");
}

#[test]
fn a_wall_is_held_to_the_studs_its_assembly_names() {
    let (dir, level, _) = begin("studs");
    does(&dir, &["import", "assemblies", "j.json", "starter"]);
    let thin = made(&dir, &["type", "j.json", "wall", "Partition", "--thickness", "4 1/2 in"]);
    let thick = made(&dir, &["type", "j.json", "wall", "Plumbing wall", "--thickness", "6 1/2 in"]);
    known(&dir, &["wall", "j.json", &level, &thick, "--points", "0,0 10,0", "--height", "9 ft"]);
    // 3 1/2 in of stud and 1/2 in of board each side is 4 1/2 in.
    let said = does(&dir, &["set", "j.json", &thin, "priced_as", "Interior partition, 2x4"]);
    assert!(!said.contains("thick and"), "{said}");
    let said = does(&dir, &["set", "j.json", &thick, "priced_as", "Interior partition, 2x4"]);
    assert!(said.contains("\"Plumbing wall\" is 6 1/2 in thick and \"Interior partition, 2x4\" is for 2x4 studs"), "{said}");
    let said = does(&dir, &["set", "j.json", &thick, "priced_as", "Interior partition, 2x6"]);
    assert!(!said.contains("thick and"), "{said}");
}

#[test]
fn an_allowance_of_nothing_is_marked() {
    let (dir, wall) = sided("allowance");
    let said = known(&dir, &["set", "j.json", &wall, "allowance", "0"]);
    assert!(said.contains("! that allowance is $0.00: it is taken, as a thing can be free; nothing is charged for it, and the estimate marks it"), "{said}");
    let est = estimate(&dir);
    assert!(under(&est, "Allowances").contains("! wall 1's allowance is $0.00 as entered: nothing is charged for it"), "{est}");
    let said = known(&dir, &["set", "j.json", &wall, "allowance", "9"]);
    assert!(!said.contains("$0.00:"), "{said}");
    assert!(!estimate(&dir).contains("as entered: nothing is charged"));
}

#[test]
fn a_slab_under_a_rooms_allowance_is_not_the_same_work_and_a_finish_is() {
    let (dir, level, outside) = begin("twice");
    box27(&dir, &level, &outside);
    let slab = made(&dir, &["type", "j.json", "floor", "Slab", "--thickness", "4 in"]);
    let floor = made(&dir, &["floor", "j.json", &level, &slab, "--walls"]);
    let den = made(&dir, &["room", "j.json", &level, "Den", "--at", "10,10"]);
    for (line, division, at) in [("Excavation and gravel base", "2", "2"), ("Concrete slab on grade", "3", "8")] {
        does(&dir, &["line", "j.json", &floor, line, "plan_area", "--cost-type", "subcontract", "--division", division]);
        price(&dir, &floor, line, at);
    }
    // 26 x 26 = 676 SF at $8.00: $5,408.00.
    let said = known(&dir, &["set", "j.json", &den, "allowance", "8"]);
    assert!(!said.contains("counted twice") && !estimate(&dir).contains("counted twice"), "a slab is not a finish: {said}");
    // 729 SF at $9.00: $6,561.00.
    does(&dir, &["line", "j.json", &floor, "Hardwood flooring", "plan_area", "--cost-type", "material", "--division", "9"]);
    let said = price(&dir, &floor, "Hardwood flooring", "9") + &estimate(&dir);
    assert!(said.contains("may be counted twice: Hardwood flooring on floor 1 ($6,561.00) and Den's allowance ($5,408.00)"), "{said}");
    assert!(!said.contains("take one of the two off"), "{said}");
}

#[test]
fn a_door_with_no_price_says_what_it_cut_out() {
    let (dir, wall) = sided("door");
    let door = made(&dir, &["type", "j.json", "door", "Door 3 x 7", "--width", "3 ft", "--height", "7 ft"]);
    // 3 x 7 = 21 SF at $10.00.
    let said = known(&dir, &["door", "j.json", &wall, &door, "--offset", "5 ft", "--sill", "0 ft"]);
    assert!(said.contains("! $210.00 of wall is cut out of the job cost, and door 1 has no price"), "{said}");
    let est = estimate(&dir);
    assert!(under(&est, "PRICE").contains("! leaves out 1 door drawn, no price"), "{est}");
    // 159 SF: $1,590.00 x 1.21.
    assert!(under(&est, "PRICE").contains("$1,923.90"), "{est}");
}

#[test]
fn a_window_made_larger_at_its_old_price_says_what_it_cut_out() {
    let (dir, wall) = sided("window");
    let small = made(&dir, &["type", "j.json", "window", "Window 3 x 4", "--width", "3 ft", "--height", "4 ft"]);
    made(&dir, &["type", "j.json", "window", "Window 4 x 5", "--width", "4 ft", "--height", "5 ft"]);
    let window = made(&dir, &["window", "j.json", &wall, &small, "--offset", "10 ft", "--sill", "3 ft"]);
    does(&dir, &["line", "j.json", &window, "Window unit", "1", "--status", "Known", "--source", "made-up count", "--cost-type", "material", "--division", "8"]);
    price(&dir, &window, "Window unit", "500");
    // 20 SF less 12 SF, at $10.00.
    let said = known(&dir, &["set", "j.json", &window, "type", "Window 4 x 5"]);
    assert!(said.contains("! $80.00 of wall is cut out of the job cost, and window 1 is at its old price"), "{said}");
    // Made smaller, the wall comes back: nothing to say.
    let said = known(&dir, &["set", "j.json", &window, "type", "Window 3 x 4"]);
    assert!(!said.contains("cut out"), "{said}");
    // The type measured larger, 4 x 4: 4 SF.
    let said = does(&dir, &["measure", "j.json", &small, "width", "4 ft", "--source", "tape"]);
    assert!(said.contains("! $40.00 of wall is cut out of the job cost, and window 1 is at its old price"), "{said}");
}

#[test]
fn a_line_there_already_is_one_line_and_a_quantity_is_not_below_nothing() {
    let (dir, wall) = sided("small");
    does(&dir, &["line", "j.json", "job-0001", "Porta john", "9", "--status", "Known", "--source", "made-up count", "--cost-type", "general"]);
    let was = std::fs::read(dir.join("j.json")).unwrap();
    for typed in ["Porta john", "porta  John"] {
        let (ok, said) = run(&dir, &["line", "j.json", "job-0001", typed, "9", "--status", "Known", "--source", "made-up count"]);
        assert!(!ok && !said.contains("two cost lines") && said.contains("job-0001 has a line \"Porta john\" already"), "{said}");
    }
    let (ok, said) = run(&dir, &["line", "j.json", "job-0001", "Credit, old range", "-5"]);
    assert!(!ok && said.contains("\"-5\" is below zero: a quantity is 0 or more, and no line takes a credit"), "{said}");
    let (ok, said) = run(&dir, &["set", "j.json", "job-0001", "quantity", "-2", "--line", "Porta john", "--status", "Known", "--source", "x"]);
    assert!(!ok && said.contains("\"-2\" is below zero"), "{said}");
    assert!(std::fs::read(dir.join("j.json")).unwrap() == was, "a refusal wrote over the job");
    // One worked out below zero says that, priced or not.
    does(&dir, &["line", "j.json", &wall, "Trim", "net_area - net_area * 2", "--cost-type", "material"]);
    assert!(estimate(&dir).contains("? the line has no quantity to price: the formula comes out below zero"), "{}", estimate(&dir));
}
