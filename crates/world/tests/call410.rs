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

const TOTAL: &str = "Joist, 2x10: $793.60/EA is 32 times $24.80: it reads like the row's total; a unit price was wanted";
const LESS: &str = "Underlayment: $9.50/roll was $95.00/roll: half of it or less; check the unit";
const MORE: &str = "Paint: $460.00/gal was $46.00/gal: twice it or more; check the unit";
const LEFT_EMPTY: &str = "have no price: nothing is set for them";

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a yard's prices on our sheet (made up)" }
}

fn quote() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up quote" }
}

/// The sheet as a yard had it before contract 469Y: the studs and rafters that now stand a row a size, on one row again
/// with their pieces added up and no size said: for the points that ask of a row's total or count the rows (u2, u8, u11, u15).
/// Every other point reads the sheet as it is written now.
fn one_row_each(sheet: Vec<Vec<String>>) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for mut r in sheet {
        if r.len() > 4 && (r[0].starts_with("Stud, ") || r[0].starts_with("Rafter, ")) {
            if let Some(had) = out.iter_mut().find(|h| h.first() == r.first()) {
                had[1] = (had[1].parse::<f64>().unwrap() + r[1].parse::<f64>().unwrap()).to_string();
                continue;
            }
            r[4] = String::new();
        }
        out.push(r);
    }
    out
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

/// `bring`, taking a far price (contract 410Y4: it is held unless the estimator says to take it). The points of this
/// file that take one bring it in so, and hold their figures and notes as before.
fn bring_far(job: &mut Job, sheet: &[Vec<String>], supplier: Option<&str>, how: Entered) -> Brought {
    let (rows, numbers) = as_read(sheet);
    tables::prices_in_taking(job, &rows, Some(&numbers), &[], supplier, false, Some(how), true).unwrap()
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
    assert_eq!(sheet[heading_row(&sheet)], ["What to quote", "Quantity", "Unit", "How sure", "Note", "Unit price"]);
}

#[test]
fn u2_a_rows_total_typed_as_its_price_is_taken_and_said() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    assert!(near(before, 126_499.31), "{before}");
    let sheet = typed_in(one_row_each(to_quote(&mut job)), &[("Joist, 2x10", "793.60")]);
    let b = bring_far(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Joist, 2x10: $24.80/EA becomes $793.60/EA"]);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert_eq!(price_notes(&b), [TOTAL]);
    // Taken, as before: 32 x ($793.60 - $24.80) = $24,601.60 (the studs, 389 x $2,657.80, until call 538: a row of them with no size
    // is not used now).
    let after = material(&mut job);
    assert!(near(after - before, 24_601.60) && near(after, 151_100.91), "{before} {after}");
    // As Cedar Flats': the price it replaces is the yard's own earlier quote, and the estimator's stands.
    let mut job = sample::house_assembled();
    let b = bring_far(&mut job, &sheet, Some("Cedar Flats Lumber (made up)"), quote());
    assert_eq!(b.done, ["Joist, 2x10 from Cedar Flats Lumber (made up): $24.80/EA becomes $793.60/EA"]);
    assert_eq!(price_notes(&b), [TOTAL]);
    assert!(near(material(&mut job), before));
}

#[test]
fn u3_a_price_ten_times_or_a_tenth_of_the_one_it_replaces_is_said() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(to_quote(&mut job), &[("Underlayment", "9.50"), ("Paint", "460")]);
    let b = bring_far(&mut job, &sheet, None, known());
    assert!(b.done.contains(&"Paint: $46.00/gal becomes $460.00/gal".to_string()) && b.done.contains(&"Underlayment: $95.00/roll becomes $9.50/roll".to_string()), "{:?}", b.done);
    let notes = price_notes(&b);
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes.contains(&LESS) && notes.contains(&MORE), "{notes:?}");
    // The underlayment alone, with its 10 % waste (contract 452B2): 2 x 0.4981 x $9.50 + 2 x 0.2767 x $9.50 = $14.72, and
    // $14.72 - $147.22 = -$132.50 (-$120.46 with none).
    let mut job = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut job), &[("Underlayment", "9.50")]);
    bring_far(&mut job, &sheet, None, known());
    assert!(near(material(&mut job) - before, -132.50), "{}", material(&mut job));
}

#[test]
fn u4_a_true_new_unit_price_is_not_said() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(to_quote(&mut job), &[("Wall sheathing", "22.00")]);
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Wall sheathing: $21.40/sheet becomes $22.00/sheet"]);
    // 13.2891, 9.3516, 11.9602 and 8.4164 sheets (5 % waste, contract 452B2), two walls each, at $22.00 $292.36, $205.74,
    // $263.12 and $185.16: $1,892.76 - $1,841.14 = $51.62 ($49.18 with no waste).
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
    assert!(near(material(&mut job) - before, 51.62));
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
    let one = bring_far(&mut a, &unit, None, known());
    let two = bring_far(&mut b, &plain, None, known());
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

// ---------------------------------------------------------------- contract 410Y2: the far-price notes are widened

const TWICE_DOORS: &str = "Interior door, prehung: $2,500.00/EA was $310.00/EA: twice it or more; check the unit";
const TOTAL_TO_THE_DOLLAR: &str = "Joist, 2x10: $793.00/EA is about 32 times $24.80: it reads like the row's total; a unit price was wanted";
const TWICE_STUDS: &str = "Stud, 2x6: $67.82/EA was $6.85/EA: twice it or more; check the unit";
const HALF_STUDS: &str = "Stud, 2x6: $0.69/EA was $6.85/EA: half of it or less; check the unit";
const NO_FIGURE: &str = "Stud, 2x6: its price is a formula with no figure saved: open the workbook, save it, and bring it in again";

/// One price typed on the yard's sheet and brought into a fresh sample: the notes, and what Material moved by.
fn one_typed(name: &str, price: &str) -> (Brought, f64) {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(to_quote(&mut job), &[(name, price)]);
    let b = bring(&mut job, &sheet, None, known());
    (b, material(&mut job) - before)
}

/// `one_typed`, taking a far price (contract 410Y4).
fn one_typed_far(name: &str, price: &str) -> (Brought, f64) {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(to_quote(&mut job), &[(name, price)]);
    let b = bring_far(&mut job, &sheet, None, known());
    (b, material(&mut job) - before)
}

#[test]
fn u8_a_rows_total_rounded_is_said() {
    // 8 doors at $310.00, typed 2500: $20.00 from the row's total, 8.06 times the old price.
    let (b, moved) = one_typed_far("Interior door, prehung", "2500");
    assert_eq!(b.done, ["Interior door, prehung: $310.00/EA becomes $2,500.00/EA"]);
    assert_eq!(price_notes(&b), [TWICE_DOORS]);
    assert!(near(moved, 17_520.00), "{moved}");
    // 32 joists typed 793.00: $0.60 from 32 x $24.80 = $793.60, within a dollar of the row's total.
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = typed_in(one_row_each(to_quote(&mut job)), &[("Joist, 2x10", "793.00")]);
    let b = bring_far(&mut job, &sheet, None, known());
    let moved = material(&mut job) - before;
    assert_eq!(price_notes(&b), [TOTAL_TO_THE_DOLLAR]);
    assert!(near(moved, 24_582.40), "{moved}");
}

#[test]
fn u9_a_price_twice_or_half_the_one_it_replaces_is_said_and_between_is_not() {
    let (b, moved) = one_typed_far("Stud, 2x6", "67.82");
    assert_eq!(price_notes(&b), [TWICE_STUDS]);
    assert!(near(moved, 23_717.33), "{moved}");
    let (b, moved) = one_typed_far("Stud, 2x6", "0.69");
    assert_eq!(price_notes(&b), [HALF_STUDS]);
    assert!(near(moved, -2_396.24), "{moved}");
    // 1.90 times and 0.55 times: taken, and not said.
    let (b, moved) = one_typed("Stud, 2x6", "13.00");
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
    assert!(near(moved, 2_392.35), "{moved}");
    let (b, moved) = one_typed("Stud, 2x6", "3.77");
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
    assert!(near(moved, -1_198.12), "{moved}");
}

#[test]
fn u10_a_sheet_with_both_columns_reads_unit_price() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let mut sheet = typed_in(to_quote(&mut job), &[("Stud, 2x6", "6.50"), ("Wall sheathing", "22.00")]);
    let h = heading_row(&sheet);
    sheet[h].push("Price".into());
    for row in sheet.iter_mut().skip(h + 1) {
        let total = match row.first().map(String::as_str) {
            Some("Stud, 2x6") => "2528.50",
            Some("Wall sheathing") => "1848.00",
            _ => continue,
        };
        row.push(total.into());
    }
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Stud, 2x6: $6.85/EA becomes $6.50/EA", "Wall sheathing: $21.40/sheet becomes $22.00/sheet"]);
    assert!(b.columns_not_used.contains(&"Price".to_string()) && !b.columns_not_used.contains(&"Unit price".to_string()), "{:?}", b.columns_not_used);
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
    // -$136.15 on the studs and +$51.62 on the sheathing (contract 452B2; +$49.18 and -$86.97 with no waste).
    assert!(near(material(&mut job) - before, -84.53), "{}", material(&mut job));
}

#[test]
fn u11_a_price_that_is_a_formula_with_no_figure_saved_is_named() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    // The workbook's studs' price cell holds a formula and no figure: the reader gives it empty, and says where it is.
    let sheet = typed_in(one_row_each(to_quote(&mut job)), &[("Wall sheathing", "22")]);
    let (rows, numbers) = as_read(&sheet);
    let h = heading_row(&sheet);
    let price_at = sheet[h].len() - 1;
    let stud = numbers[rows.iter().position(|r| r.first().map(String::as_str) == Some("Stud, 2x6")).unwrap()];
    assert_eq!(stud, 9);
    let b = tables::prices_in_book(&mut job, &rows, Some(&numbers), &[(stud, price_at)], None, false, Some(known())).unwrap();
    assert_eq!(b.done, ["Wall sheathing: $21.40/sheet becomes $22.00/sheet"]);
    assert_eq!(b.not_used, [(9, NO_FIGURE.to_string())]);
    // The sheet has 65 rows since call 464 part D (windows and doors by size): 65 less the studs and the sheathing.
    assert!(b.notes.iter().any(|n| n.starts_with("63 rows have no price: nothing is set for them: ")), "{:?}", b.notes);
    assert!(near(material(&mut job) - before, 51.62));
    // Where none is said to be a formula with no figure, the same rows go as they always have.
    let mut job = sample::house_assembled();
    let b = tables::prices_in_book(&mut job, &rows, Some(&numbers), &[], None, false, Some(known())).unwrap();
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert!(b.notes.iter().any(|n| n.starts_with("64 rows have no price: nothing is set for them: ")), "{:?}", b.notes);
}

// ---------------------------------------------------------------- contract 410Y3: headings by rule, and what a price had

/// The yard's sheet with its last column headed `last`, a column headed `added` after it where given, and the doors' cells
/// typed: `(name, under the last, under the added)`.
fn with_columns(job: &mut Job, last: &str, added: Option<&str>, cells: &[(&str, &str, &str)]) -> Vec<Vec<String>> {
    let mut sheet = to_quote(job);
    let h = heading_row(&sheet);
    let at = sheet[h].len() - 1;
    sheet[h][at] = last.into();
    if let Some(a) = added {
        sheet[h].push(a.into());
    }
    for row in sheet.iter_mut().skip(h + 1) {
        if let Some((_, l, a)) = cells.iter().find(|(n, _, _)| row.first().map(String::as_str) == Some(*n)) {
            while row.len() <= at + 1 {
                row.push(String::new());
            }
            row[at] = l.to_string();
            row[at + 1] = a.to_string();
        }
    }
    sheet
}

#[test]
fn u13_a_unit_price_in_brackets_is_read_before_a_bare_price() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let sheet = with_columns(&mut job, "Unit price ($)", Some("Price"), &[("Interior door, prehung", "312", "2496")]);
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Interior door, prehung: $310.00/EA becomes $312.00/EA"]);
    assert!(b.columns_not_used.contains(&"Price".to_string()) && !b.columns_not_used.iter().any(|c| c.starts_with("Unit price")), "{:?}", b.columns_not_used);
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
    assert!(near(material(&mut job) - before, 16.00));
    // "Each" beside "Price" goes the same way (the judge's x2).
    for per_one in ["Each", "Net price", "Your price", "Price each"] {
        let mut job = sample::house_assembled();
        let sheet = with_columns(&mut job, per_one, Some("Price"), &[("Interior door, prehung", "312", "2496")]);
        assert_eq!(bring(&mut job, &sheet, None, known()).done, ["Interior door, prehung: $310.00/EA becomes $312.00/EA"], "{per_one}");
    }
    // "Unit cost" beside "Price" was read the same way (the judge's x4); contract 410Y4 point 5: a yard's cost beside its
    // price, with no heading that says per one by a price word, is two columns that could each be the price, and refused.
    let mut job = sample::house_assembled();
    let sheet = with_columns(&mut job, "Unit cost", Some("Price"), &[("Interior door, prehung", "312", "2496")]);
    let (rows, numbers) = as_read(&sheet);
    assert_eq!(tables::prices_in(&mut job, &rows, Some(&numbers), None, false, Some(known())).unwrap_err(), "two columns could be the price: \"Unit cost\" and \"Price\": keep one");
}

#[test]
fn u14_a_heading_that_says_per_one_is_read_alone() {
    for heading in ["Unit price ($)", "Price/EA", "Price per unit", "$/EA", "UNIT PRICE ($ )", "Price ($)", "Unit Price"] {
        let mut job = sample::house_assembled();
        let before = material(&mut job);
        let sheet = with_columns(&mut job, heading, None, &[("Interior door, prehung", "312", "")]);
        let (rows, numbers) = as_read(&sheet);
        let b = tables::prices_in(&mut job, &rows, Some(&numbers), None, false, Some(known())).unwrap_or_else(|why| panic!("{heading}: {why}"));
        assert_eq!(b.done, ["Interior door, prehung: $310.00/EA becomes $312.00/EA"], "{heading}");
        assert!(near(material(&mut job) - before, 16.00), "{heading}");
    }
}

#[test]
fn u15_a_figure_under_the_column_not_read_is_said_once() {
    let mut job = sample::house_assembled();
    let sheet = one_row_each(with_columns(&mut job, "Unit price", Some("Price"), &[("Interior door, prehung", "", "2496"), ("Stud, 2x6", "", "7.00")]));
    let b = bring(&mut job, &sheet, None, known());
    assert!(b.done.is_empty(), "{:?}", b.done);
    let said: Vec<&String> = b.notes.iter().filter(|n| n.contains("a unit price was wanted")).collect();
    assert_eq!(said, ["3 rows have a figure under \"Price\" and none under \"Unit price\": not read; a unit price was wanted"]);
    // 65 rows since call 464 part D, the interior doors on two of them: 65 - 3.
    assert!(b.notes.iter().any(|n| n.starts_with("62 rows have no price: nothing is set for them: ")), "{:?}", b.notes);
}

#[test]
fn u17_a_price_with_none_before_it_is_said() {
    let mut job = sample::house_assembled();
    buildos_world::pricelist::set_price(&mut job, "Interior door, prehung", None, None, Entered { status: Status::Unknown, source: "made up: to be quoted" }).unwrap();
    let sheet = typed_in(to_quote(&mut job), &[("Interior door, prehung", "312")]);
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Interior door, prehung: $312.00/EA"]);
    assert_eq!(price_notes(&b), ["1 price had none before it: nothing to check it against: Interior door, prehung"]);
    // A price that had one is not counted.
    let (b, _) = one_typed("Interior door, prehung", "312");
    assert!(price_notes(&b).is_empty(), "{:?}", b.notes);
}

// On a material of one row; the studs, on a row of one size, are below (contract 469Y2).
#[test]
fn u18_a_quantity_the_yard_changed_is_said_and_the_price_taken() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let mut sheet = typed_in(to_quote(&mut job), &[("Wall sheathing", "22.00")]);
    let h = heading_row(&sheet);
    let q = sheet[h].iter().position(|c| c == "Quantity").unwrap();
    for row in sheet.iter_mut().skip(h + 1).filter(|r| r.first().map(String::as_str) == Some("Wall sheathing")) {
        row[q] = "100".into();
    }
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Wall sheathing: $21.40/sheet becomes $22.00/sheet"]);
    assert_eq!(price_notes(&b), ["Wall sheathing: asked 87, quoted on 100 sheet: the quantity is the job's; the price is taken"]);
    // 86.0346 sheets x $0.60 = $51.62, not 100 x $0.60; the yard's sheet written again says 87.
    assert!(near(material(&mut job) - before, 51.62), "{}", material(&mut job));
    let again = to_quote(&mut job);
    assert!(again.iter().any(|r| r.len() > 2 && r[0] == "Wall sheathing" && r[1] == "87" && r[2] == "sheet"), "{again:?}");
}

#[test]
fn u18_a_quantity_the_yard_changed_on_a_size_is_said_and_the_price_taken() {
    let mut job = sample::house_assembled();
    let before = material(&mut job);
    let mut sheet = typed_in(to_quote(&mut job), &[("Stud, 2x6", "7.00")]);
    let h = heading_row(&sheet);
    let q = sheet[h].iter().position(|c| c == "Quantity").unwrap();
    let row = sheet.iter_mut().skip(h + 1).find(|r| r[0] == "Stud, 2x6").unwrap();
    assert_eq!(row[q], "10");
    row[q] = "12".into();
    let b = bring(&mut job, &sheet, None, known());
    assert_eq!(b.done, ["Stud, 2x6: $6.85/EA becomes $7.00/EA"]);
    assert_eq!(price_notes(&b), ["Stud, 2x6, 8'-0\" wall: asked 10, quoted on 12 EA: the quantity is the job's; the price is taken"]);
    // 389 x $0.15 = $58.35, and no part of the 2 more; the yard's sheet written again says 10.
    assert!(near(material(&mut job) - before, 58.35), "{}", material(&mut job));
    assert!(to_quote(&mut job).iter().any(|r| r.len() > 4 && r[0] == "Stud, 2x6" && r[1] == "10" && r[4].starts_with("8'-0\" wall")));
}

#[test]
fn u20_the_earlier_prices_that_stand_say_of_what() {
    let mut job = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut job), &[("Interior door, prehung", "312"), ("Stud, 2x6", "6.50"), ("Wall sheathing", "22.00"), ("Underlayment", "100.00")]);
    let b = bring(&mut job, &sheet, Some("Cedar Flats Lumber (made up)"), quote());
    assert!(b.notes.contains(&"11 materials among them have Cedar Flats Lumber (made up)'s earlier price; it stands".to_string()), "{:?}", b.notes);
}
