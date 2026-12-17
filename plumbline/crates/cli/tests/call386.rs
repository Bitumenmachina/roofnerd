//! Call 386: the words and refusals of a line made of a material (call 384, 385), mended after the judge
//! (`research/judgment-madeof-1217.md` M4, M5, M6, M7, M10, M13). Made-up jobs, made-up names and prices.

use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_plumbline");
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

/// The starter, one storey and one lap siding wall 20 ft long and 9 ft high, its sheathing at $18.40/sheet: (folder, wall).
fn walled(tag: &str) -> (PathBuf, String) {
    let dir = std::env::temp_dir().join(format!("plumbline-386-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    ok(&dir, &["new", "j.json", "A made-up wall (not a real job)"]);
    ok(&dir, &["import", "assemblies", "j.json", "starter"]);
    let level = first_path(&ok(&dir, &[&["level", "j.json", "Main", "--elevation", "0 ft", "--height", "9 ft"][..], &A[..]].concat()));
    let t = first_path(&ok(&dir, &[&["type", "j.json", "wall", "Outside, 6 in", "--thickness", "6 in"][..], &A[..]].concat()));
    ok(&dir, &["set", "j.json", "Outside, 6 in", "priced_as", "Exterior wall, 2x6, lap siding"]);
    let wall = first_path(&ok(&dir, &[&["wall", "j.json", &level, &t, "--points", "0,0 20,0", "--height", "9 ft"][..], &A[..]].concat()));
    ok(&dir, &[&["set", "j.json", "Wall sheathing", "price", "$18.40/sheet"][..], &A[..]].concat());
    (dir, wall)
}

#[test]
fn m4_a_price_or_an_ordered_at_typed_on_a_made_of_line_says_no_change_of_unit_that_did_not_happen() {
    let (dir, wall) = walled("m4");
    for typed in [["unit_cost", "$24"], ["order", "48 SF/sheet"]] {
        let said = ok(&dir, &[&["set", "j.json", &wall, typed[0], typed[1], "--line", "Wall sheathing"][..], &A[..]].concat());
        assert!(!said.contains("it was priced in") && !said.contains("now priced in"), "{said}");
        // Tied back for the next.
        ok(&dir, &["set", "j.json", &wall, "made_of", "Wall sheathing", "--line", "Wall sheathing"]);
    }
}

#[test]
fn m5_a_line_that_left_its_material_is_told_how_to_follow_the_price_list_again() {
    let (dir, wall) = walled("m5");
    ok(&dir, &[&["set", "j.json", &wall, "unit_cost", "$21.50", "--line", "Wall sheathing"][..], &A[..]].concat());
    let said = ok(&dir, &[&["set", "j.json", "Wall sheathing", "price", "$23/sheet"][..], &A[..]].concat());
    assert!(said.contains(&format!("made_of \"Wall sheathing\" --line \"Wall sheathing\"")) && said.contains(&wall), "{said}");
    assert!(!said.contains("type it on the line"), "{said}");
}

#[test]
fn m6_m13_made_of_a_material_the_line_cannot_be_figured_in_is_refused_and_the_job_is_as_it_was() {
    let (dir, wall) = walled("m6");
    ok(&dir, &[&["set", "j.json", "Lap siding", "price", "$3.95/SF"][..], &A[..]].concat());
    let before = std::fs::read(dir.join("j.json")).unwrap();
    // Studs by the EA made of a material bought by the SF.
    let (code, said) = run(&dir, &["set", "j.json", &wall, "made_of", "Lap siding", "--line", "Studs, 2x6 at 16 in"]);
    assert!(code != 0 && said.contains("EA") && said.contains("SF") && said.contains("Lap siding"), "{said}");
    assert_eq!(said.trim().lines().count(), 1, "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    // Sheathing taken off in SF, made of a material bought by the sheet with no "ordered at": how one is given is said.
    ok(&dir, &["material", "j.json", "Test sheet", "sheet"]);
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (code, said) = run(&dir, &["set", "j.json", &wall, "made_of", "Test sheet", "--line", "Wall sheathing"]);
    assert!(code != 0 && said.contains("sheet") && said.contains("SF") && said.contains("order") && said.contains("SF/sheet"), "{said}");
    assert_eq!(said.trim().lines().count(), 1, "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}

#[test]
fn m7_made_of_on_a_labor_line_says_it_is_a_labor_line() {
    let (dir, wall) = walled("m7");
    let (code, said) = run(&dir, &["set", "j.json", &wall, "made_of", "Lap siding", "--line", "Hang the siding"]);
    assert!(code != 0 && said.contains("is a Labor line") && said.contains("only a Material line is made of a material"), "{said}");
}

#[test]
fn m10_rows_that_give_a_material_two_prices_say_where_a_price_is_changed_and_rows_not_as_the_job_are_not_the_same() {
    let (dir, _) = walled("m10");
    ok(&dir, &["export", "assemblies", "j.json", "a0.csv"]);
    let table = std::fs::read_to_string(dir.join("a0.csv")).unwrap();
    assert_eq!(table.matches("$18.4/sheet").count(), 4, "{table}");
    // One row changed: four assemblies refused, and the reply says once where a material's price is changed.
    std::fs::write(dir.join("one.csv"), table.replacen("$18.4/sheet", "$25/sheet", 1)).unwrap();
    let said = ok(&dir, &["import", "assemblies", "j.json", "one.csv"]);
    let hint: Vec<&str> = said.lines().filter(|l| l.contains("set <job> \"Wall sheathing\" price") && l.contains("import prices")).collect();
    assert_eq!(hint.len(), 1, "{said}");
    // Every sheathing row changed alike: the 4 rows are named, and not counted as the same.
    std::fs::write(dir.join("all.csv"), table.replace("$18.4/sheet", "$25/sheet")).unwrap();
    let said = ok(&dir, &["import", "assemblies", "j.json", "all.csv"]);
    assert!(said.contains("  the same as the job already has: 198\n") && said.contains("4 rows say a material otherwise"), "{said}");
}

/// A line as `set` and the shell read it: words parted by spaces, a quoted run one word.
fn words(line: &str) -> Vec<String> {
    let (mut out, mut word, mut quoted) = (Vec::new(), String::new(), false);
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}

#[test]
fn n1_the_advice_of_the_refusal_runs_as_written_and_the_line_then_comes_to_its_figure() {
    let (dir, wall) = walled("n1");
    ok(&dir, &["material", "j.json", "Test sheet", "sheet"]);
    ok(&dir, &[&["set", "j.json", "Test sheet", "price", "$10/sheet"][..], &A[..]].concat());
    let (code, said) = run(&dir, &["set", "j.json", &wall, "made_of", "Test sheet", "--line", "Wall sheathing"]);
    assert!(code != 0, "{said}");
    let advice = said.trim().split_once("first: ").map(|(_, a)| a.to_string()).unwrap_or_else(|| panic!("{said}"));
    assert!(advice.contains("\"Test sheet\"") && advice.contains("--status") && advice.contains("--source"), "{advice}");
    let typed = advice.replace("<job>", "j.json").replace("<how many>", "48").replace("<where from>", "made-up");
    let args = words(&typed);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    ok(&dir, &args);
    ok(&dir, &["set", "j.json", &wall, "made_of", "Test sheet", "--line", "Wall sheathing"]);
    // 180 SF at 48 SF/sheet: 3.75, whole: 4 sheets; at $10/sheet, $40.00.
    let est = ok(&dir, &["estimate", "j.json"]);
    let line = est.lines().find(|l| l.trim_start().starts_with("Wall sheathing ")).unwrap_or_else(|| panic!("{est}"));
    assert!(line.contains("4.00 sheet") && line.contains("$40.00"), "{line}");
    // The path still works.
    let path = ok(&dir, &["price", "j.json", "list"]).lines().find(|l| l.starts_with("Test sheet  [")).and_then(|l| l.split('(').nth(1)).and_then(|l| l.split(')').next()).map(str::to_string).unwrap();
    ok(&dir, &[&["set", "j.json", &path, "order", "40 SF/sheet"][..], &A[..]].concat());
}

#[test]
fn n2_an_ordered_at_typed_alone_says_the_price_too_is_the_lines_own() {
    let (dir, wall) = walled("n2");
    let said = ok(&dir, &[&["set", "j.json", &wall, "order", "48 SF/sheet", "--line", "Wall sheathing"][..], &A[..]].concat());
    assert!(said.contains("the line has its own price and \"ordered at\" now; it no longer follows \"Wall sheathing\" in the price list"), "{said}");
    let said = ok(&dir, &[&["set", "j.json", "Wall sheathing", "price", "$30/sheet"][..], &A[..]].concat());
    assert!(said.contains("keeps its own $18.40/sheet"), "{said}");
}

#[test]
fn n3_a_row_as_the_job_but_for_how_sure_and_where_from_is_named_and_not_the_same() {
    let (dir, _) = walled("n3");
    ok(&dir, &["export", "assemblies", "j.json", "a0.csv"]);
    let table = std::fs::read_to_string(dir.join("a0.csv")).unwrap();
    assert!(table.contains("$18.4/sheet,Assumed,made-up"), "{table}");
    std::fs::write(dir.join("sure.csv"), table.replacen("$18.4/sheet,Assumed,made-up", "$18.4/sheet,Known,yard quote", 1)).unwrap();
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let said = ok(&dir, &["import", "assemblies", "j.json", "sure.csv"]);
    assert!(said.contains("  the same as the job already has: 201\n") && said.contains("1 row says a material otherwise") && said.contains("Known (yard quote)"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}

#[test]
fn n4_rows_that_disagree_on_an_ordered_at_alone_say_ordered_at_and_how_it_is_changed() {
    let (dir, _) = walled("n4");
    ok(&dir, &["export", "assemblies", "j.json", "a0.csv"]);
    let table = std::fs::read_to_string(dir.join("a0.csv")).unwrap();
    let mut done = false;
    let edited: Vec<String> = table.lines().map(|l| if !done && l.contains(",Wall sheathing,") && l.contains("32 SF/sheet") { done = true; l.replace("32 SF/sheet", "40 SF/sheet") } else { l.to_string() }).collect();
    assert!(done);
    std::fs::write(dir.join("order.csv"), edited.join("\n") + "\n").unwrap();
    let said = ok(&dir, &["import", "assemblies", "j.json", "order.csv"]);
    assert!(said.contains("a material's \"ordered at\" is changed in the price list") && said.contains("set <job> \"Wall sheathing\" order \"<how many> SF/sheet\" --status Assumed --source \"<where from>\""), "{said}");
    assert!(!said.contains("a material's price is changed"), "{said}");
}
