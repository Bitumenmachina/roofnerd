//! An assembly library brought in by its headings' names and brought back changed (contract 543R, call 543). The wall and
//! its figures are in demos/libraryback.md; every name and price is made up.

use buildos_world::components::{CostLine, Recipe};
use buildos_world::tables::{self, Brought, ASSEMBLY_HEADINGS};
use buildos_world::value::Status;
use buildos_world::{file, sample, Job, Node};

const FROM: &str = "shop.csv";

fn empty() -> Job {
    Job::new("empty (not a real job)", "test", "test")
}

fn bring(job: &mut Job, rows: &[Vec<String>], change: bool) -> Result<Brought, String> {
    tables::assemblies_in_from(job, rows, None, FROM, change)
}

fn table(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

/// The three lines under the program's own headings, every "how sure" said.
fn shop() -> Vec<Vec<String>> {
    let line = |name: &str, kind: &str, quantity: &str, waste: &str, price: &str| {
        ASSEMBLY_HEADINGS
            .iter()
            .map(|h| match *h {
                "Assembly" => "Shop wall",
                "Goes on" => "Wall",
                "Code: how sure" => "Unknown",
                "Code: where from" => "not coded",
                "Line" => name,
                "Cost type" => kind,
                "Quantity" => quantity,
                "Waste %" => waste,
                "Waste: how sure" if !waste.is_empty() => "Assumed",
                "Waste: where from" if !waste.is_empty() => "made up",
                "Unit cost" => price,
                "Unit cost: how sure" => "Known",
                "Unit cost: where from" => "made up",
                "Division" => "9",
                _ => "",
            })
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    vec![
        ASSEMBLY_HEADINGS.iter().map(|h| h.to_string()).collect(),
        line("Drywall", "Material", "net_area", "10", "$0.55/SF"),
        line("Studs", "Material", "plan_length / 1.333", "5", "$4.50/LF"),
        line("Hang and tape", "Subcontract", "plan_length", "", "$12.00/LF"),
    ]
}

fn at(heading: &str) -> usize {
    ASSEMBLY_HEADINGS.iter().position(|h| *h == heading).unwrap()
}

fn lines(job: &mut Job) -> Vec<CostLine> {
    let mut q = job.world.query::<(&Node, &Recipe)>();
    q.iter(&job.world).find(|(n, _)| n.name == "Shop wall").map(|(_, r)| r.cost.lines.clone()).unwrap_or_default()
}

fn row(b: &Brought, n: usize) -> &str {
    b.not_used.iter().find(|(r, _)| *r == n).map(|(_, why)| why.as_str()).unwrap_or("")
}

#[test]
fn the_six_are_enough_in_any_order_and_what_is_not_there_is_said_once() {
    let rows = table(&[
        &["UNIT COST", "Line", "Quantity", "Goes on", "Cost type", "Assembly"],
        &["$0.55/SF", "Drywall", "net_area * 1.10", "Wall", "Material", "Shop wall"],
        &["$?/LF", "Studs", "plan_length", "Wall", "Material", "Shop wall"],
    ]);
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert_eq!((b.done.len(), b.not_used.len()), (1, 0), "{:?}", b.not_used);
    let l = lines(&mut job);
    assert_eq!((l[0].unit_cost.value, l[0].unit_cost.status, l[0].unit_cost.source.as_str()), (Some(0.55), Status::Assumed, FROM));
    // A price nobody has is Unknown, never Assumed at nothing.
    assert_eq!((l[1].unit_cost.value, l[1].unit_cost.status), (None, Status::Unknown));
    assert!(l[0].waste.is_none() && l[0].division.is_none());
    let said: Vec<_> = b.notes.iter().filter(|n| n.starts_with("it has no column")).collect();
    assert_eq!(said.len(), 1, "{:?}", b.notes);
    for h in ["Waste %", "Division", "Unit cost: how sure"] {
        assert!(said[0].contains(&format!("{h:?}")), "{h}: {}", said[0]);
    }
}

#[test]
fn a_builders_own_sheet_is_refused_for_what_it_lacks() {
    let rows = table(&[&["Assembly", "Part", "Quantity", "Unit", "Waste %", "Unit Cost", "Labor"], &["Shop wall", "Drywall", "1", "SF", "10", "0.55", "0.60"]]);
    let mut job = empty();
    let before = file::save(&mut job);
    let why = bring(&mut job, &rows, false).unwrap_err();
    for lacks in ["no \"Goes on\" (", "no \"Line\" (", "no \"Cost type\" (", "\"Part\", \"Unit\", \"Labor\""] {
        assert!(why.contains(lacks), "{lacks}: {why}");
    }
    for has in ["no \"Assembly\"", "no \"Quantity\"", "no \"Unit cost\"", "Division"] {
        assert!(!why.contains(has), "{has}: {why}");
    }
    assert_eq!(file::save(&mut job), before);
    assert!(!tables::assemblies_headings(&rows));
}

#[test]
fn a_library_turned_about_is_the_same_library() {
    let mut job = sample::priced();
    let out = tables::assemblies_out(&mut job);
    let wide = out[0].len();
    // Every column from the last to the first, the figures' among them.
    let turned: Vec<Vec<String>> = out.iter().map(|r| (0..wide).rev().map(|i| r.get(i).cloned().unwrap_or_default()).collect()).collect();
    assert!(tables::assemblies_headings(&turned));
    let mut fresh = empty();
    let b = bring(&mut fresh, &turned, false).unwrap();
    assert!(b.not_used.is_empty() && b.columns_not_used.is_empty() && b.notes.iter().all(|n| !n.contains("no column")), "{b:?}");
    let again = tables::assemblies_out(&mut fresh);
    assert_eq!(again, out);
}

#[test]
fn a_column_there_is_no_place_for_is_named() {
    let mut rows = shop();
    rows[0].insert(9, "Notes".into());
    rows[1].insert(9, "hung long way".into());
    for r in &mut rows[2..] {
        r.insert(9, String::new());
    }
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert_eq!(b.columns_not_used, ["Notes"]);
    assert_eq!((b.done.len(), b.not_used.len()), (1, 0));
    // At the end, where a line's own figures stand, it is not taken for one of them.
    let mut rows = shop();
    rows[0].push("Notes".into());
    rows[1].push("hung long way".into());
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert_eq!((b.columns_not_used, b.not_used), (vec!["Notes".to_string()], vec![]));
}

#[test]
fn ten_percent_three_ways_and_a_tenth_of_one_said() {
    for (cell, is) in [("10", 10.0), ("10%", 10.0), ("10 %", 10.0), ("0.1", 0.1)] {
        let mut rows = shop();
        rows[1][at("Waste %")] = cell.into();
        let mut job = empty();
        let b = bring(&mut job, &rows, false).unwrap();
        assert_eq!(lines(&mut job)[0].waste.as_ref().unwrap().value, Some(is), "{cell}: {:?}", b.not_used);
        assert_eq!(b.notes.iter().any(|n| n.contains("was read as 0.1%")), is == 0.1, "{:?}", b.notes);
    }
}

#[test]
fn no_code_needs_no_word_on_how_sure() {
    let mut rows = shop();
    for r in &mut rows[1..] {
        r[at("Code: how sure")].clear();
        r[at("Code: where from")].clear();
    }
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert_eq!((b.done.len(), b.not_used.len()), (1, 0), "{:?}", b.not_used);
    // A code that is there still says it.
    for r in &mut rows[1..] {
        r[at("Cost code")] = "09 29 00".into();
        r[at("Code scheme")] = "MasterFormat 1995".into();
    }
    let b = bring(&mut empty(), &rows, false).unwrap();
    assert!(row(&b, 2).contains("its cost code does not say how sure it is"), "{:?}", b.not_used);
}

#[test]
fn a_bare_price_takes_the_lines_own_unit_or_says_what_to_write() {
    let mut rows = shop();
    rows[1][at("Unit cost")] = "0.55".into();
    rows[2][at("Unit cost")] = "$4.50".into();
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    let l = lines(&mut job);
    assert_eq!((l[0].unit_cost.unit.as_str(), l[1].unit_cost.unit.as_str()), ("$/SF", "$/LF"));
    assert!(b.notes.iter().any(|n| n.contains("row 2 $0.55/SF; row 3 $4.50/LF")), "{:?}", b.notes);
    // One ordered by the sheet is priced by the sheet.
    let mut rows = shop();
    rows[1][at("Unit cost")] = "14".into();
    for (h, c) in [("Ordered by", "sheet"), ("Ordered at", "32 SF/sheet"), ("Ordered at: how sure", "Known"), ("Ordered at: where from", "made up")] {
        rows[1][at(h)] = c.into();
    }
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert_eq!(lines(&mut job)[0].unit_cost.unit, "$/sheet", "{:?}", b.not_used);
    // Nothing to take the unit from.
    let mut rows = shop();
    rows[1][at("Unit cost")] = "0.55".into();
    rows[1][at("Quantity")] = "wall face".into();
    let b = bring(&mut empty(), &rows, false).unwrap();
    assert!(row(&b, 2).contains("write it \"$0.55/SF\""), "{:?}", b.not_used);
}

#[test]
fn a_fault_is_on_its_own_row_and_said_once() {
    let mut rows = shop();
    rows[3][at("Cost type")] = "Labor".into();
    rows[2][at("Unit cost")] = "$4.50/EA".into();
    let b = bring(&mut empty(), &rows, false).unwrap();
    assert_eq!(b.not_used.len(), 3);
    assert!(row(&b, 3).contains("by the EA and the line is in LF"), "{:?}", b.not_used);
    assert!(row(&b, 4).contains("Labor is by the hour"), "{:?}", b.not_used);
    assert!(row(&b, 2).contains("nothing wrong with this row") && row(&b, 2).contains("row 3 and row 4"), "{:?}", b.not_used);
    assert!(b.not_used.iter().all(|(_, why)| !why.contains("--") && !why.contains("set <")), "{:?}", b.not_used);
    // Two lines of one name: the second is the row at fault.
    let mut rows = shop();
    rows[3][at("Line")] = "drywall".into();
    let b = bring(&mut empty(), &rows, false).unwrap();
    assert!(row(&b, 4).contains("two cost lines") && row(&b, 2).contains("nothing wrong with this row"), "{:?}", b.not_used);
    // A line with no name, in an assembly whose name has a colon in it.
    let mut rows = shop();
    rows[2][at("Line")].clear();
    for r in &mut rows[1..] {
        r[0] = "Wall: shop".into();
    }
    let b = bring(&mut empty(), &rows, false).unwrap();
    assert!(row(&b, 3).contains("has no description") && row(&b, 2).contains("nothing wrong with this row"), "{:?}", b.not_used);
}

#[test]
fn a_changed_library_is_left_and_said_or_taken() {
    let mut job = empty();
    bring(&mut job, &shop(), false).unwrap();
    let before = file::save(&mut job);
    let mut rows = shop();
    rows[1][at("Waste %")] = "20".into();
    let b = bring(&mut job, &rows, false).unwrap();
    assert_eq!((b.done.len(), b.not_used.len()), (0, 3));
    assert!(row(&b, 2).contains("Drywall: Waste % 10 becomes 20") && row(&b, 2).contains("it was left as it is"), "{:?}", b.not_used);
    assert_eq!(b.not_used.iter().filter(|(_, why)| why.contains("Waste %")).count(), 1);
    assert_eq!(file::save(&mut job), before);
    let b = bring(&mut job, &rows, true).unwrap();
    assert_eq!((b.done.len(), b.not_used.len(), b.same), (1, 0, 2), "{b:?}");
    // The words beside the old figure are not the new one's: it is the file's.
    let w = lines(&mut job)[0].waste.clone().unwrap();
    assert_eq!((w.value, w.source.as_str()), (Some(20.0), FROM));
    // The same file again: the same, either way.
    for change in [false, true] {
        let b = bring(&mut job, &rows, change).unwrap();
        assert_eq!((b.done.len(), b.not_used.len(), b.same), (0, 0, 3), "{b:?}");
    }
}

#[test]
fn an_order_with_a_column_missing_is_unknown_and_not_refused() {
    // "Ordered at" is not in the file: how many SF to the sheet is not known, and nothing is guessed.
    let rows = table(&[
        &["Assembly", "Goes on", "Line", "Cost type", "Quantity", "Unit cost", "Ordered by", "Cost code"],
        &["Shop wall", "Wall", "Drywall", "Material", "net_area", "$14/sheet", "sheet", "09 29 00"],
    ]);
    let mut job = empty();
    let b = bring(&mut job, &rows, false).unwrap();
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    let l = &lines(&mut job)[0];
    let o = l.order.as_ref().unwrap();
    assert_eq!((o.unit.as_str(), o.factor.value, o.factor.status, o.factor.unit.as_str()), ("sheet", None, Status::Unknown, "SF/sheet"));
}
