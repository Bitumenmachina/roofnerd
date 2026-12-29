//! Call 389 (M5b): the yard's sheet goes out and comes back. The job and the figures are those of `demos/yard.md`,
//! worked by hand there: two walls 20 ft long and 9 ft high, one lap siding, one brick veneer. A made-up job; every
//! name, price and figure is invented.

#[allow(dead_code)]
mod common;

use common::{wall, walled};
use buildos_world::editing::Entered;
use buildos_world::export::{self, Lens};
use buildos_world::pricelist::{price_list, set_price};
use buildos_world::tables;
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::*;

const LAP: &str = "Exterior wall, 2x6, lap siding";
const BRICK: &str = "Exterior wall, 2x6, brick veneer";
const ZERO: &str = "its price is $0.00 as entered: nothing is charged for it";

fn rows(text: &str) -> Vec<Vec<String>> {
    buildos_world::building::shape::csv_rows(text)
}

fn made_up() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up" }
}

fn quote() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up quote" }
}

fn two_walls() -> (Job, String, String) {
    let (mut job, storey, t) = walled();
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let one = wall(&mut job, &storey, &t, "wall 1", [0.0, 0.0], [20.0, 0.0], 9.0);
    let two = wall(&mut job, &storey, &t, "wall 2", [0.0, 30.0], [20.0, 30.0], 9.0);
    job.apply(&one, LAP, "made-up").unwrap();
    job.apply(&two, BRICK, "made-up").unwrap();
    job.derive();
    (job, one, two)
}

/// The supplier's sheet as a CSV file has it: rows of words.
fn to_quote(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier))
}

fn heading_row(sheet: &[Vec<String>]) -> usize {
    sheet.iter().position(|r| r.first().map(String::as_str) == Some("What to quote")).expect("the sheet has its headings")
}

/// The sheet with the yard's prices typed in its Price column, by what is quoted.
fn typed_in(mut sheet: Vec<Vec<String>>, prices: &[(&str, &str)]) -> Vec<Vec<String>> {
    let h = heading_row(&sheet);
    let at = sheet[h].iter().position(|c| c == "Unit price").unwrap();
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

fn amount_of(est: &view::Estimate, material: &str) -> f64 {
    est.lines.iter().filter(|l| l.material.as_deref() == Some(material)).map(|l| l.amount.value.unwrap_or_else(|| panic!("{material}: {}", l.amount.note))).sum()
}

fn near(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 0.005)
}

fn row_of<'a>(list: &'a pricelist::PriceList, name: &str) -> &'a pricelist::PriceRow {
    list.rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no row {name}"))
}

fn quoted_by(list: &pricelist::PriceList, name: &str, supplier: &str) -> Option<f64> {
    let at = list.suppliers.iter().position(|s| s == supplier)?;
    row_of(list, name).suppliers.get(at).and_then(|q| q.as_ref()).and_then(|q| q.value)
}

/// The two walls with the estimator's own prices: sheathing $18.40/sheet, lap siding $4.25/SF, gypsum board $14.75/sheet.
fn priced_walls() -> Job {
    let (mut job, _, _) = two_walls();
    set_price(&mut job, "Wall sheathing", None, Some("$18.40/sheet"), made_up()).unwrap();
    set_price(&mut job, "Lap siding", None, Some("$4.25/SF"), made_up()).unwrap();
    set_price(&mut job, "Gypsum board", None, Some("$14.75/sheet"), made_up()).unwrap();
    job.derive();
    job
}

#[test]
fn y0_the_sheet_to_quote_has_a_last_column_for_the_yards_price_and_keeps_every_other() {
    let (mut job, _, _) = two_walls();
    let sheet = to_quote(&mut job);
    let h = heading_row(&sheet);
    assert_eq!(sheet[h], ["What to quote", "Quantity", "Unit", "How sure", "Note", "Unit price"]);
    assert_eq!(sheet[h - 2][0], "Quantities only, by what is bought and the unit it is bought by. Quote every row. A quantity marked Assumed can change before the order. None of our prices are in this list.");
    let body: Vec<&Vec<String>> = sheet.iter().skip(h + 1).take_while(|r| !r.is_empty()).collect();
    // 16 with the finisher's compound, tape and screws and the primer (contract 410C), less the three at 0 LF: a wall with no
    // opening has no header and no sill, and two walls apart have no corner. They are named under the list (call 464 part D).
    assert_eq!(body.len(), 13, "{body:?}");
    assert_eq!(sheet.last().unwrap(), &["Not in this list: none on the job: Header; Sill, 2x6; Corner board"]);
    assert!(body.iter().all(|r| r.len() == 6 && r[5].is_empty()), "{body:?}");
    // The workbook the same: the same sheet, one column more.
    let book = export::lens_out(&mut job, Lens::Supplier);
    assert_eq!(book[0].widths.len(), 6);
}

#[test]
fn y1_the_yards_sheet_comes_back_by_import_prices() {
    let (mut job, _, _) = two_walls();
    let back = typed_in(to_quote(&mut job), &[("Wall sheathing", "19.10"), ("Gypsum board", "13.90"), ("Lap siding", "4.05"), ("Paint", "0"), ("Brick ties and flashing", "0.42")]);
    // The sheet says nothing of how sure a price is: whoever brings it in says.
    let refused = tables::prices_in(&mut job, &back, None, Some("North Yard"), false, None).unwrap_err();
    assert!(refused.starts_with("say how sure"), "{refused}");
    let b = tables::prices_in(&mut job, &back, None, Some("North Yard"), false, Some(quote())).unwrap();
    let quotes: Vec<&String> = b.done.iter().filter(|d| d.contains(" from North Yard: ")).collect();
    assert_eq!(quotes.len(), 3, "{:?}", b.done);
    for (name, at) in [("Wall sheathing", "$19.10/sheet"), ("Gypsum board", "$13.90/sheet"), ("Lap siding", "$4.05/SF")] {
        assert!(b.done.iter().any(|d| d.starts_with(&format!("{name} from North Yard: {at}")) && d.contains("takes North Yard's")), "{name}: {:?}", b.done);
    }
    assert!(b.not_used.iter().any(|(_, why)| why.starts_with("Paint: $0.00")), "{:?}", b.not_used);
    // A row of the sheet the price list has nothing for is taken too (call 542 point 1): 180 SF x $0.42 = $75.60.
    assert!(b.done.iter().any(|d| d == "Brick ties and flashing: $0.42/SF, set on its line"), "{:?}", b.done);
    assert_eq!(b.not_used.len(), 1, "{:?}", b.not_used);
    assert!(b.notes.iter().any(|n| n == "8 rows North Yard did not quote: nothing is set for them: Stud, 2x6, 9'-0\" wall; Plate, 2x6, 16 ft; Weather barrier; Batt insulation; Joint compound; Joint tape; Board screws; Primer"), "{:?}", b.notes);
    // The sheet's "How sure" is the quantity's: it is said not read.
    assert!(b.columns_not_used.iter().any(|c| c == "How sure"), "{:?}", b.columns_not_used);
    let list = price_list(&mut job);
    assert_eq!(quoted_by(&list, "Batt insulation", "North Yard"), None);
    assert!(row_of(&list, "Batt insulation").suppliers.iter().all(|q| q.is_none()), "no quote of no price is set");
    assert!(row_of(&list, "Paint").price.value.is_none() && row_of(&list, "Paint").suppliers.iter().all(|q| q.is_none()));
    let sheathing = row_of(&list, "Wall sheathing");
    assert_eq!((sheathing.price.value, sheathing.price.status), (Some(19.10), Status::Assumed));
    let est = view::estimate(&mut job);
    // Sheets worked exact on the line (call 423 point 3): 5.9063 sheet (180 x 1.05 / 32, contract 452B2) x
    // $19.10 = $112.81 a wall, $225.62; siding 198 SF x $4.05 = $801.90; board 6.1875
    // sheet x $13.90 = $86.01 a wall, $172.02; the job cost $801.90 + $225.62 + $172.02 + $75.60 = $1,275.14
    // ($1,115.90 with no waste on the sheathing and the siding).
    assert!(near(Some(amount_of(&est, "Wall sheathing")), 225.62));
    assert!(near(Some(amount_of(&est, "Gypsum board")), 172.02));
    assert!(near(Some(amount_of(&est, "Lap siding")), 801.90));
    assert!(near(est.job_cost.value, 1275.14), "{:?}", est.job_cost.value);
    let paint: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.material.as_deref() == Some("Paint")).collect();
    assert_eq!(paint.len(), 2);
    assert!(paint.iter().all(|l| l.amount.value.is_none()), "no figure, not $0.00");
}

#[test]
fn y2_our_own_price_list_under_a_yards_name_gives_the_yard_only_what_it_changed() {
    let mut job = priced_walls();
    // 2 x 5.9063 sheet x $18.40 = 2 x $108.68 = $217.36, 198 SF x $4.25 = $841.50, 2 x 6.1875 sheet x $14.75 = 2 x $91.27 =
    // $182.54 (call 423 point 3; the waste of contract 452B2: $1,154.54 before it).
    assert!(near(view::estimate(&mut job).job_cost.value, 1241.40));
    let mut sent = tables::prices_out(&mut job);
    assert_eq!(sent.len() - 1, 65);
    for row in sent.iter_mut().skip(1) {
        match row[0].as_str() {
            "Wall sheathing" => row[2] = "19.10".into(),
            "Batt insulation" => row[2] = "0.88".into(),
            _ => {}
        }
    }
    let b = tables::prices_in(&mut job, &sent, None, Some("North Yard"), false, Some(quote())).unwrap();
    assert!(b.done.iter().any(|d| d.starts_with("Wall sheathing from North Yard: $19.10/sheet, a new quote")), "{:?}", b.done);
    assert!(b.done.iter().any(|d| d.starts_with("Batt insulation from North Yard: $0.88/SF") && d.contains("takes North Yard's")), "{:?}", b.done);
    assert_eq!(b.done.iter().filter(|d| d.contains(" from North Yard: ")).count(), 2, "{:?}", b.done);
    assert!(b.notes.iter().any(|n| n == "63 rows are the job's own prices, unchanged: not taken as North Yard's"), "{:?}", b.notes);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    let list = price_list(&mut job);
    assert_eq!(row_of(&list, "Wall sheathing").price.value, Some(18.40), "the estimator's stands");
    assert_eq!(quoted_by(&list, "Wall sheathing", "North Yard"), Some(19.10));
    assert_eq!(quoted_by(&list, "Lap siding", "North Yard"), None);
    assert_eq!(quoted_by(&list, "Gypsum board", "North Yard"), None);
    // $1,241.40 + 360 SF x $0.88 = $1,558.20.
    assert!(near(view::estimate(&mut job).job_cost.value, 1558.20));
    assert!(b.notes.iter().any(|n| n == "2 rows typed over on our price list are taken as North Yard's quotes"), "{:?}", b.notes);
    // Without --status and --source: the list is ours come back (52 rows unchanged), so the two typed over do not keep
    // our words: both are taken, Assumed, "North Yard, typed on our price list".
    let mut job = priced_walls();
    let b = tables::prices_in(&mut job, &sent, None, Some("North Yard"), false, None).unwrap();
    assert_eq!(b.done.iter().filter(|d| d.contains(" from North Yard: ")).count(), 2, "{:?}", b.done);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert!(b.notes.iter().any(|n| n == "2 rows typed over on our price list are taken as North Yard's quotes, Assumed, where from \"North Yard, typed on our price list\""), "{:?}", b.notes);
    assert!(b.notes.iter().any(|n| n == "63 rows are the job's own prices, unchanged: not taken as North Yard's"), "{:?}", b.notes);
    let list = price_list(&mut job);
    for name in ["Wall sheathing", "Batt insulation"] {
        let at = list.suppliers.iter().position(|s| s == "North Yard").unwrap();
        let q = row_of(&list, name).suppliers[at].clone().unwrap();
        assert_eq!((q.status, q.source.as_str()), (Status::Assumed, "North Yard, typed on our price list"), "{name}");
    }
    assert!(list.rows.iter().flat_map(|r| r.suppliers.iter().flatten()).all(|q| !q.source.contains("made-up")), "nothing of North Yard's reads made-up");
    assert_eq!(quoted_by(&list, "Wall sheathing", "North Yard"), Some(19.10));
    // $1,241.40 + 360 SF x $0.88 = $1,558.20.
    assert!(near(view::estimate(&mut job).job_cost.value, 1558.20));
}

#[test]
fn y2_the_order_of_the_rows_does_not_matter_a_row_typed_over_above_the_first_unchanged_one_is_a_quote() {
    let mut job = priced_walls();
    let sent = tables::prices_out(&mut job);
    // The heading, then sheathing typed over, then one row of ours unchanged, and nothing else.
    let mut typed = sent.iter().skip(1).find(|r| r[0] == "Wall sheathing").unwrap().clone();
    typed[2] = "19.10".into();
    let unchanged = sent.iter().skip(1).find(|r| r[0] == "Lap siding").unwrap().clone();
    let list = vec![sent[0].clone(), typed, unchanged];
    let b = tables::prices_in(&mut job, &list, None, Some("North Yard"), false, None).unwrap();
    assert!(b.done.iter().any(|d| d.starts_with("Wall sheathing from North Yard: $19.10/sheet")), "{:?} {:?}", b.done, b.not_used);
    assert!(b.notes.iter().any(|n| n == "1 row typed over on our price list is taken as North Yard's quote, Assumed, where from \"North Yard, typed on our price list\""), "{:?}", b.notes);
    assert!(b.notes.iter().any(|n| n == "1 row is the job's own price, unchanged: not taken as North Yard's"), "{:?}", b.notes);
    // Our list with no row unchanged is not ours come back: a row's own words stand, as for any list.
    let mut job = priced_walls();
    let mut alone = sent.iter().skip(1).find(|r| r[0] == "Wall sheathing").unwrap().clone();
    alone[2] = "19.10".into();
    let b = tables::prices_in(&mut job, &[sent[0].clone(), alone], None, Some("North Yard"), false, None).unwrap();
    let list = price_list(&mut job);
    let at = list.suppliers.iter().position(|s| s == "North Yard").unwrap();
    let q = row_of(&list, "Wall sheathing").suppliers[at].clone().unwrap();
    assert_eq!((q.value, q.status, q.source.as_str()), (Some(19.10), Status::Assumed, "made-up"), "{b:?}");
    // A zero typed over on our list is still not a price.
    let mut job = priced_walls();
    let mut zero = sent.clone();
    for row in zero.iter_mut().skip(1).filter(|r| r[0] == "Paint") {
        row[2] = "0".into();
    }
    let b = tables::prices_in(&mut job, &zero, None, Some("North Yard"), false, None).unwrap();
    assert!(b.not_used.iter().any(|(_, w)| w.starts_with("Paint: $0.00 is not taken from a list as a price")), "{:?}", b.not_used);
}

#[test]
fn y2_a_suppliers_one_row_list_whose_words_read_as_ours_is_taken_with_its_own_words() {
    let mut job = priced_walls();
    let list = rows("Material,Bought by,Price,How sure,Where from\nWall sheathing,sheet,19.10,Assumed,made-up\n");
    let b = tables::prices_in(&mut job, &list, None, Some("West Yard"), false, None).unwrap();
    assert!(b.done.iter().any(|d| d.starts_with("Wall sheathing from West Yard: $19.10/sheet")), "{b:?}");
    let list = price_list(&mut job);
    let at = list.suppliers.iter().position(|s| s == "West Yard").unwrap();
    let q = row_of(&list, "Wall sheathing").suppliers[at].clone().unwrap();
    assert_eq!((q.status, q.source.as_str()), (Status::Assumed, "made-up"));
}

#[test]
fn y1_the_rows_under_not_in_this_list_are_not_rows_to_quote() {
    let (mut job, _, _) = two_walls();
    let mut sheet = typed_in(to_quote(&mut job), &[("Wall sheathing", "19.10")]);
    // As a sheet with lines of no cost type ends.
    sheet.push(vec![]);
    sheet.push(vec!["Not in this list: 1 line with no cost type, so the estimate does not say whose it is".into()]);
    sheet.push(vec!["wall 1: Something made up".into()]);
    let b = tables::prices_in(&mut job, &sheet, None, Some("North Yard"), false, Some(quote())).unwrap();
    assert!(b.notes.iter().any(|n| n == "12 rows North Yard did not quote: nothing is set for them: Stud, 2x6, 9'-0\" wall; Plate, 2x6, 16 ft; Weather barrier; Batt insulation; Lap siding; Gypsum board, 4x8, 1/2 in; Joint compound; Joint tape; Board screws; Primer; and 2 more"), "{:?}", b.notes);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert_eq!(b.rows, 13);
}

#[test]
fn y3_two_rows_of_one_list_at_two_prices_neither_is_taken_and_both_are_named() {
    let (mut job, _, _) = two_walls();
    let list = rows("Material,Bought by,Price\nBatt insulation,SF,0.85\nBatt insulation,SF,0.95\nPaint,gal,0.31\nPaint,gal,0.31\n");
    let b = tables::prices_in(&mut job, &list, None, Some("East Yard"), false, Some(made_up())).unwrap();
    let two = "Batt insulation: rows 2 and 3 of this list give it two prices, $0.85/SF and $0.95/SF; neither was used";
    assert_eq!(b.not_used, [(2, two.to_string()), (3, two.to_string())]);
    assert_eq!(b.done.iter().filter(|d| d.starts_with("Paint from East Yard: $0.31/gal")).count(), 1, "{:?}", b.done);
    assert_eq!(b.same, 1);
    let list = price_list(&mut job);
    assert_eq!(quoted_by(&list, "Batt insulation", "East Yard"), None);
    assert_eq!(quoted_by(&list, "Paint", "East Yard"), Some(0.31));
}

#[test]
fn y4_a_zero_typed_on_purpose_stands_and_a_lists_zero_brought_in_for_it_does_not() {
    let (mut job, _, _) = two_walls();
    let set = set_price(&mut job, "Paint", None, Some("$0/gal"), Entered { status: Status::Assumed, source: "owner furnishes" }).unwrap();
    assert!(set.at_nothing);
    let list = price_list(&mut job);
    assert_eq!((row_of(&list, "Paint").price.value, row_of(&list, "Paint").price.source.as_str()), (Some(0.0), "owner furnishes"));
    // The program's own table says how sure and where from on the row: its zero comes back into an empty job.
    let out = tables::prices_out(&mut job);
    let (mut other, _, _) = two_walls();
    tables::prices_in(&mut other, &out, None, None, false, None).unwrap();
    assert_eq!(tables::prices_out(&mut other), out);
    // A yard's zero, where whoever brings the list in speaks for it, is not a price.
    let (mut job, _, _) = two_walls();
    let yard = rows("Material,Bought by,Price\nPaint,gal,0\nLap siding,SF,4.05\n");
    let b = tables::prices_in(&mut job, &yard, None, Some("East Yard"), false, Some(made_up())).unwrap();
    assert_eq!(b.not_used, [(2, "Paint: $0.00 is not taken from a list as a price; a price of nothing is set by its name, on purpose".to_string())]);
    assert_eq!(b.done.len(), 1, "{:?}", b.done);
    // And the same with no supplier named.
    let b = tables::prices_in(&mut job, &yard, None, None, false, Some(made_up())).unwrap();
    assert_eq!(b.not_used.len(), 1, "{:?}", b.not_used);
    assert!(price_list(&mut job).rows.iter().find(|r| r.name == "Paint").unwrap().price.value.is_none());
}

#[test]
fn y5_lines_at_nothing_are_counted_once_and_the_estimate_written_out_marks_each() {
    let (mut job, _, _) = two_walls();
    assert_eq!(view::estimate(&mut job).at_nothing, 0);
    set_price(&mut job, "Paint", None, Some("$0/gal"), Entered { status: Status::Assumed, source: "owner furnishes" }).unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!(est.at_nothing, 2);
    for formulas in [false, true] {
        let sheet = export::values(&export::estimate_out(&mut job, formulas));
        let head = sheet.iter().position(|r| r.first().map(String::as_str) == Some("Element")).unwrap();
        let note = sheet[head].iter().position(|c| c == "Note").unwrap();
        let paint: Vec<&Vec<String>> = sheet.iter().skip(head + 1).take(est.lines.len()).filter(|r| r.get(1).is_some_and(|d| d.starts_with("Paint,"))).collect();
        // "Paint," and not "Paint": the paint's lines, and not the painter's labor (contract 410B: "Paint the inside face").
        assert_eq!(paint.len(), 2, "{sheet:?}");
        assert!(paint.iter().all(|r| r[note].contains(ZERO)), "{paint:?}");
        let others = sheet.iter().skip(head + 1).take(est.lines.len()).filter(|r| r[note].contains(ZERO)).count();
        assert_eq!(others, 2);
    }
}

// ---------------------------------------------------------------- after the judge (call 390)

fn quote_of(list: &pricelist::PriceList, name: &str, supplier: &str) -> Option<pricelist::PriceCell> {
    let at = list.suppliers.iter().position(|s| s == supplier)?;
    row_of(list, name).suppliers.get(at).cloned().flatten()
}

#[test]
fn y7_our_own_list_with_every_row_typed_over_is_ours_come_back() {
    let (mut job, _, _) = two_walls();
    set_price(&mut job, "Wall sheathing", None, Some("$18.40/sheet"), made_up()).unwrap();
    let mut sent = tables::prices_out(&mut job);
    for row in sent.iter_mut().skip(1) {
        row[2] = if row[0] == "Wall sheathing" { "19.10".into() } else { "1.00".into() };
    }
    let rows_typed = sent.len() - 1;
    let b = tables::prices_in(&mut job, &sent, None, Some("North Yard"), false, None).unwrap();
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert_eq!(b.done.iter().filter(|d| d.contains(" from North Yard: ")).count(), rows_typed, "{:?}", b.done);
    let list = price_list(&mut job);
    for r in &list.rows {
        let q = quote_of(&list, &r.name, "North Yard").unwrap_or_else(|| panic!("{} has no quote", r.name));
        assert_eq!((q.status, q.source.as_str()), (Status::Assumed, "North Yard, typed on our price list"), "{}", r.name);
    }
    assert_eq!(row_of(&list, "Wall sheathing").price.value, Some(18.40));
}

#[test]
fn y8_a_second_sheet_says_how_many_of_the_yards_prices_changed_and_that_its_earlier_price_stands() {
    let (mut job, _, _) = two_walls();
    let first = typed_in(to_quote(&mut job), &[("Wall sheathing", "19.10"), ("Gypsum board", "13.90"), ("Lap siding", "4.05")]);
    tables::prices_in(&mut job, &first, None, Some("North Yard"), false, Some(quote())).unwrap();
    let second = typed_in(to_quote(&mut job), &[("Wall sheathing", "19.50"), ("Lap siding", "4.15")]);
    let b = tables::prices_in(&mut job, &second, None, Some("North Yard"), false, Some(quote())).unwrap();
    assert!(b.notes.iter().any(|n| n == "1 of them has North Yard's earlier price; it stands"), "{:?}", b.notes);
    assert!(b.notes.iter().any(|n| n == "2 of North Yard's 3 prices changed"), "{:?}", b.notes);
    assert!(b.done.iter().any(|d| d.starts_with("Wall sheathing from North Yard: $19.10/sheet becomes $19.50/sheet")), "{:?}", b.done);
    assert_eq!(quoted_by(&price_list(&mut job), "Gypsum board", "North Yard"), Some(13.90));
    // One changed alone is said on its line, and not counted.
    let third = typed_in(to_quote(&mut job), &[("Wall sheathing", "19.60"), ("Lap siding", "4.15")]);
    let b = tables::prices_in(&mut job, &third, None, Some("North Yard"), false, Some(quote())).unwrap();
    assert!(!b.notes.iter().any(|n| n.contains("prices changed")), "{:?}", b.notes);
}

#[test]
fn y9_a_counter_mans_each_and_pcs_are_ea() {
    let (mut job, _, _) = two_walls();
    let ea = price_list(&mut job).rows.iter().find(|r| r.unit == "EA").map(|r| r.name.clone()).expect("a material bought by the EA");
    for (i, unit) in ["each", "pcs", "Pc.", "EACH"].iter().enumerate() {
        let price = format!("{}.25", 3 + i);
        let list = rows(&format!("Material,Bought by,Price\n\"{ea}\",{unit},{price}\n"));
        let b = tables::prices_in(&mut job, &list, None, Some("East Yard"), false, Some(made_up())).unwrap();
        assert!(b.not_used.is_empty(), "{unit}: {:?}", b.not_used);
        assert_eq!(quoted_by(&price_list(&mut job), &ea, "East Yard"), Some(price.parse().unwrap()), "{unit}");
    }
}

#[test]
fn y10_a_sheet_to_quote_with_no_price_column_is_refused_and_the_job_is_as_it_was() {
    let (mut job, _, _) = two_walls();
    let sheet: Vec<Vec<String>> = to_quote(&mut job).into_iter().map(|mut r| {
        if r.len() == 6 {
            r.pop();
        }
        r
    }).collect();
    let before = buildos_world::file::save(&mut job);
    let why = tables::prices_in(&mut job, &sheet, None, Some("North Yard"), false, Some(quote())).unwrap_err();
    assert_eq!(why, "this sheet to quote has no Unit price column: write the sheet again (export supplier) and send that one");
    assert_eq!(buildos_world::file::save(&mut job), before);
}

#[test]
fn y11_a_line_whose_quantity_is_0_is_marked_in_the_estimate_written_out() {
    let (mut job, one, _) = two_walls();
    set_price(&mut job, "Corner board", None, Some("$2.10/LF"), made_up()).unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let corner = est.lines.iter().find(|l| l.path == one && l.material.as_deref() == Some("Corner board")).expect("wall 1 has its corner boards line");
    assert_eq!((corner.priced.value, corner.amount.value), (Some(0.0), Some(0.0)), "{}", corner.amount.note);
    assert_eq!(est.at_nothing, 0, "the recap's count is of lines at $0.00 a price");
    for formulas in [false, true] {
        let sheet = export::values(&export::estimate_out(&mut job, formulas));
        let head = sheet.iter().position(|r| r.first().map(String::as_str) == Some("Element")).unwrap();
        let note = sheet[head].iter().position(|c| c == "Note").unwrap();
        let row = sheet.iter().skip(head + 1).find(|r| r.get(1).map(String::as_str) == Some(corner.description.as_str())).unwrap();
        assert!(row[note].contains("the line's quantity is 0, so it comes to nothing"), "{row:?}");
    }
}

#[test]
fn y5_a_price_whose_where_from_alone_changed_says_that() {
    let (mut job, _, _) = two_walls();
    let a = rows("Material,Bought by,Price\nLap siding,SF,4.25\n");
    tables::prices_in(&mut job, &a, None, None, false, Some(made_up())).unwrap();
    let b = tables::prices_in(&mut job, &a, None, None, false, Some(Entered { status: Status::Assumed, source: "a second made-up list" })).unwrap();
    assert_eq!(b.done, ["Lap siding: $4.25/SF still, where from now a second made-up list"]);
    let c = tables::prices_in(&mut job, &a, None, None, false, Some(Entered { status: Status::Known, source: "a third made-up list" })).unwrap();
    assert_eq!(c.done, ["Lap siding: $4.25/SF still, now Known (a third made-up list)"]);
}

#[test]
fn y9_the_supplier_is_named_as_the_job_holds_the_name() {
    let (mut job, _, _) = two_walls();
    let first = typed_in(to_quote(&mut job), &[("Wall sheathing", "19.10")]);
    tables::prices_in(&mut job, &first, None, Some("North Yard"), false, Some(quote())).unwrap();
    let b = tables::prices_in(&mut job, &first, None, Some("north  yard"), false, Some(quote())).unwrap();
    assert!(b.notes.iter().any(|n| n == "12 rows North Yard did not quote: nothing is set for them: Stud, 2x6, 9'-0\" wall; Plate, 2x6, 16 ft; Weather barrier; Batt insulation; Lap siding; Gypsum board, 4x8, 1/2 in; Joint compound; Joint tape; Board screws; Primer; and 2 more"), "{:?}", b.notes);
    assert!(b.notes.iter().all(|n| !n.contains("north  yard")), "{:?}", b.notes);
}
