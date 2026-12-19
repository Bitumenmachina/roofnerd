//! Call 410 point 4 (contract 410Y): a price on the yard's sheet says per what, and a row's total typed for it is said.
//! The job and the figures are those of `demos/unitprice.md`, worked by hand there: the sample whole house priced from
//! the starter. A made-up job; every name, price and figure is invented.

use buildos_world::editing::Entered;
use buildos_world::export::{self, Lens};
use buildos_world::sample;
use buildos_world::tables::{self, Brought};
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::Class;
use buildos_world::Job;

const TOTAL: &str = "Stud, 2x6: $2,664.65/EA is 389 times $6.85: it reads like the row's total; a unit price was wanted";
const LESS: &str = "Underlayment: $9.50/roll was $95.00/roll: a tenth of it or less; check the unit";
const MORE: &str = "Paint: $460.00/gal was $46.00/gal: ten times it or more; check the unit";
const LEFT_EMPTY: &str = "have no price: nothing is set for them";

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a yard's prices on our sheet (made up)" }
}

fn quote() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up quote" }
}

/// The supplier's sheet as a CSV file has it: rows of words.
fn to_quote(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier))
}

fn heading_row(sheet: &[Vec<String>]) -> usize {
    sheet.iter().position(|r| r.first().map(String::as_str) == Some("What to quote")).expect("the sheet has its headings")
}

/// The sheet with the yard's prices typed in its last column (the yard's price, whatever it is headed), by what is quoted.
fn typed_in(mut sheet: Vec<Vec<String>>, prices: &[(&str, &str)]) -> Vec<Vec<String>> {
    let h = heading_row(&sheet);
    let at = sheet[h].len() - 1;
    for row in sheet.iter_mut().skip(h + 1) {
        if let Some((_, p)) = prices.iter().find(|(n, _)| row.first().map(String::as_str) == Some(*n)) {
            while row.len() <= at {
                row.push(String::new());
            }
            row[at] = p.to_string();
        }
    }
    sheet
}

/// The rows as the CSV reader gives them: an empty row is not a row, and each row keeps its number in the file.
fn as_read(sheet: &[Vec<String>]) -> (Vec<Vec<String>>, Vec<usize>) {
    let kept: Vec<(usize, Vec<String>)> = sheet.iter().enumerate().filter(|(_, r)| r.iter().any(|c| !c.trim().is_empty())).map(|(i, r)| (i + 1, r.clone())).collect();
    (kept.iter().map(|(_, r)| r.clone()).collect(), kept.iter().map(|(n, _)| *n).collect())
}

fn bring(job: &mut Job, sheet: &[Vec<String>], supplier: Option<&str>, how: Entered) -> Brought {
    let (rows, numbers) = as_read(sheet);
    tables::prices_in(job, &rows, Some(&numbers), supplier, false, Some(how)).unwrap()
}

fn material(job: &mut Job) -> f64 {
    view::estimate(job).classes.iter().find(|c| c.class == Class::Material).and_then(|c| c.total.value).expect("the Material row has a figure")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

/// The notes but those the sheet always gives of the rows left empty (and, for a named yard, of its earlier prices that stand).
fn price_notes(b: &Brought) -> Vec<&str> {
    b.notes.iter().map(String::as_str).filter(|n| !n.contains(LEFT_EMPTY) && !n.contains("did not quote: nothing is set for them") && !n.contains("earlier price; it stands")).collect()
}

#[test]
fn u1_the_yards_sheet_heads_its_last_column_unit_price() {
    let mut job = sample::house_assembled();
    let sheet = to_quote(&mut job);
    assert_eq!(sheet[heading_row(&sheet)], ["What to quote", "Quantity", "Unit", "Lines", "How sure", "Note", "Work", "Unit price"]);
}

#[test]
fn u2_a_rows_total_typed_as_its_price_is_taken_and_said() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    assert!(near(before, 123_336.42), "{before}");
    let sheet = typed_in(to_quote(&mut job), &[("Stud, 2x6", "2664.65")]);
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Stud, 2x6: $6.85/EA becomes $2,664.65/EA"]);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert_eq!(price_notes(&b), [TOTAL]);
    // Taken, as before: 389 x ($2,664.65 - $6.85) = $1,033,884.20.
    let after = material(&mut job);
    assert!(near(after - before, 1_033_884.20) && near(after, 1_157_220.62), "{before} {after}");
    // As Cedar Flats': the price it replaces is the yard's own earlier quote, and the estimator's stands.
    let mut job = sample::house_assembled();
    let b = bring(&mut job, &sheet, Some("Cedar Flats Lumber (made up)"), quote());
    assert_eq!(b.done, ["Stud, 2x6 from Cedar Flats Lumber (made up): $6.85/EA becomes $2,664.65/EA"]);
    assert_eq!(price_notes(&b), [TOTAL]);
    assert!(near(material(&mut job), before));
}

#[test]
fn u3_a_price_ten_times_or_a_tenth_of_the_one_it_replaces_is_said() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(to_quote(&mut job), &[("Underlayment", "9.50"), ("Paint", "460")]);
    let b = bring(&mut job, &sheet, None, known());
    assert!(b.done.contains(&"Paint: $46.00/gal becomes $460.00/gal".to_string()) && b.done.contains(&"Underlayment: $95.00/roll becomes $9.50/roll".to_string()), "{:?}", b.done);
    let notes = price_notes(&b);
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes.contains(&LESS) && notes.contains(&MORE), "{notes:?}");
    // The underlayment alone: $13.38 - $133.84 = -$120.46.
    let mut job = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut job), &[("Underlayment", "9.50")]);
    bring(&mut job, &sheet, None, known());
    assert!(near(material(&mut job) - before, -120.46), "{}", material(&mut job));
}

#[test]
fn u4_a_true_new_unit_price_is_not_said() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(to_quote(&mut job), &[("Wall sheathing", "22.00")]);
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Wall sheathing: $21.40/sheet becomes $22.00/sheet"]);
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
    assert!(near(material(&mut job) - before, 50.40));
}

#[test]
fn u5_a_list_headed_price_and_one_headed_unit_price_land_the_same() {
    let four = [("Stud, 2x6", "2664.65"), ("Underlayment", "9.50"), ("Paint", "460"), ("Wall sheathing", "22.00")];
    let mut a = sample::house_assembled();
    let unit = typed_in(to_quote(&mut a), &four);
    let mut plain = unit.clone();
    let h = heading_row(&plain);
    *plain[h].last_mut().unwrap() = "Price".into();
    let mut b = sample::house_assembled();
    let one = bring(&mut a, &unit, None, known());
    let two = bring(&mut b, &plain, None, known());
    assert_eq!(one, two);
    assert_eq!(buildos_world::file::save(&mut a), buildos_world::file::save(&mut b));
}

#[test]
fn u6_the_rows_above_the_headings_are_counted() {
    let mut job = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut job), &[("Wall sheathing", "22.00")]);
    assert_eq!(bring(&mut job, &sheet, None, known()).above, 3);
}

#[test]
fn u7_the_example_of_a_price_is_in_the_rows_own_unit() {
    let mut job = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut job), &[("Paint", "$0.27 SF")]);
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.not_used.len(), 1, "{:?}", b.not_used);
    assert_eq!(b.not_used[0].1, "Paint: its price, \"$0.27 SF\", is not a figure; write a price as dollars, like $4.25/gal");
}
