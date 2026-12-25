//! Call 462 part F (contract 462W): a workbook comes to what was written in it once it is worked again. The job is the
//! made-up priced job (`sample::priced`); the yard added here and its price are made up. demos/recalc.sh has LibreOffice
//! work the same formulas again.

use buildos_world::editing::Entered;
use buildos_world::export::{estimate_out, Out, OutSheet};
use buildos_world::value::Status;
use buildos_world::*;

fn how() -> Entered<'static> {
    Entered { status: Status::Known, source: "made up" }
}

fn row<'a>(sheets: &'a [OutSheet], sheet: &str, first: &str) -> &'a [Out] {
    let s = sheets.iter().find(|s| s.name == sheet).unwrap();
    s.rows.iter().find(|r| r.first().is_some_and(|c| c.said() == first)).unwrap_or_else(|| panic!("no row {first} on {sheet}"))
}

#[test]
fn a_yard_that_has_quoted_none_of_the_lines_reads_no_quote_and_never_0() {
    let mut job = sample::priced();
    job.add_material("Lath", "SF").unwrap();
    pricelist::set_price(&mut job, "Lath", Some("Zinc Yard"), Some("$0.25/SF"), how()).unwrap();
    job.derive();
    let sheets = estimate_out(&mut job, true);
    let at = row(&sheets, "Suppliers", "Line").to_vec();
    let col = at.iter().position(|c| c.said() == "Zinc Yard").unwrap();
    let total = row(&sheets, "Suppliers", "Total of what each has quoted");
    match &total[col] {
        Out::FormulaText { text, shown } => {
            assert_eq!(shown, "no quote");
            assert!(text.starts_with("=IF(COUNT(") && text.contains("=0,\"no quote\",SUM("), "{text}");
        }
        other => panic!("{other:?}"),
    }
    // A column with figures comes to their sum as it did, and says which word it would take with none.
    match &total[1] {
        Out::Formula { text, value: Some(_) } => assert!(text.contains("=0,\"no figure\",SUM("), "{text}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_line_switched_off_says_in_no_total_beside_its_cost_type() {
    let mut job = sample::priced();
    let labor: Vec<(String, String)> = view::estimate(&mut job).lines.iter().filter(|l| l.class == Some(Class::Labor)).map(|l| (l.path.clone(), l.description.clone())).collect();
    assert_eq!(labor.len(), 3);
    for (path, line) in &labor {
        job.set_off(path, Some(line), true).unwrap();
    }
    job.derive();
    let sheets = estimate_out(&mut job, true);
    // No cell of the sheet's cost types is plain "Labor", so the recap's Labor row counts none and reads "none".
    let types: Vec<String> = sheets[0].rows[sheets[0].head + 1..].iter().map(|r| r[2].said()).collect();
    assert_eq!(types.iter().filter(|t| *t == "Labor (in no total)").count(), 3, "{types:?}");
    assert!(!types.iter().any(|t| t == "Labor"), "{types:?}");
    match &row(&sheets, "Recap", "Labor")[1] {
        Out::FormulaText { shown, .. } => assert_eq!(shown, "none"),
        other => panic!("{other:?}"),
    }
    // As rows of values (the CSV) the cost type stays as it is, to be brought back.
    let values = estimate_out(&mut job, false);
    assert_eq!(values[0].rows.iter().filter(|r| r.get(2).is_some_and(|c| c.said() == "Labor")).count(), 3);
}
