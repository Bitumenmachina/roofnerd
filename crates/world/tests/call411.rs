//! Call 411 points 2 to 4 (contract 411A): the yard's sheet buys a material sold whole as the whole number, rounded up
//! once on the job's total, says in the Note what it was rounded from, and carries a yard's columns. The figures are
//! worked by hand in `demos/yard.md` ("The yard's sheet buys whole, once"): the sample whole house priced from the
//! starter, and the two walls of y0. A made-up job; every name, price and figure is invented.

#[allow(dead_code)]
mod common;

use buildos_world::editing::{self as ed, Entered};
use buildos_world::export::{self, Lens, Out};
use buildos_world::sample;
use buildos_world::tables;
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::*;
use common::{wall, walled};

const HEADINGS: [&str; 6] = ["What to quote", "Quantity", "Unit", "How sure", "Note", "Unit price"];
const SECOND: &str = "Quantities only, by what is bought and the unit it is bought by. Quote every row. A quantity marked Assumed can change before the order. None of our prices are in this list.";

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a yard's prices on our sheet (made up)" }
}

fn rows(text: &str) -> Vec<Vec<String>> {
    buildos_world::building::shape::csv_rows(text)
}

/// The supplier's sheet as a CSV file has it: rows of words.
fn to_quote(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier))
}

fn heading_row(sheet: &[Vec<String>]) -> usize {
    sheet.iter().position(|r| r.first().map(String::as_str) == Some("What to quote")).expect("the sheet has its headings")
}

/// A row's cell under a heading, by the row's first cell; "(no column)" where the sheet has no such heading.
fn cell(sheet: &[Vec<String>], name: &str, column: &str) -> String {
    let h = heading_row(sheet);
    let row = sheet.iter().skip(h + 1).find(|r| r.first().map(String::as_str) == Some(name)).unwrap_or_else(|| panic!("no row {name}"));
    match sheet[h].iter().position(|c| c == column) {
        Some(at) => row.get(at).cloned().unwrap_or_default(),
        None => "(no column)".into(),
    }
}

/// Quantity, Unit and Note of a row.
fn qun(sheet: &[Vec<String>], name: &str) -> (String, String, String) {
    (cell(sheet, name, "Quantity"), cell(sheet, name, "Unit"), cell(sheet, name, "Note"))
}

fn three(q: &str, u: &str, n: &str) -> (String, String, String) {
    (q.into(), u.into(), n.into())
}

/// The sheet with the yard's prices typed in its last column, by what is quoted.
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

fn bring(job: &mut Job, sheet: &[Vec<String>]) -> tables::Brought {
    let (rows, numbers) = as_read(sheet);
    tables::prices_in(job, &rows, Some(&numbers), None, false, Some(known())).unwrap()
}

/// `bring`, taking a far price (contract 410Y4: it is held unless the estimator says to take it).
fn bring_far(job: &mut Job, sheet: &[Vec<String>]) -> tables::Brought {
    let (rows, numbers) = as_read(sheet);
    tables::prices_in_taking(job, &rows, Some(&numbers), &[], None, false, Some(known()), true).unwrap()
}

fn material(job: &mut Job) -> f64 {
    view::estimate(job).classes.iter().find(|c| c.class == Class::Material).and_then(|c| c.total.value).expect("the Material row has a figure")
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

/// y0's two walls: one lap siding, one brick veneer, 20 ft by 9 ft each.
fn two_walls() -> (Job, String, String) {
    let (mut job, storey, t) = walled();
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let one = wall(&mut job, &storey, &t, "wall 1", [0.0, 0.0], [20.0, 0.0], 9.0);
    let two = wall(&mut job, &storey, &t, "wall 2", [0.0, 30.0], [20.0, 30.0], 9.0);
    job.apply(&one, "Exterior wall, 2x6, lap siding", "made-up").unwrap();
    job.apply(&two, "Exterior wall, 2x6, brick veneer", "made-up").unwrap();
    job.derive();
    (job, one, two)
}

#[test]
fn y12_the_yards_columns_and_its_second_row() {
    let mut job = sample::house_assembled();
    let sheet = to_quote(&mut job);
    let h = heading_row(&sheet);
    assert_eq!(sheet[h], HEADINGS);
    assert_eq!(sheet[1], [SECOND]);
    let body: Vec<&Vec<String>> = sheet.iter().skip(h + 1).take_while(|r| !r.is_empty()).collect();
    // 59 with contract 410C: nine materials more, the steel ridge beam off the sample.
    // Since call 464 part D by size: the windows are 6 rows and the interior doors 2, 59 - 2 + 8 = 65.
    // Since contract 469Y the 2x6 studs are 3 rows, the 2x4 2 and the 2x8 rafters 6: 65 + 2 + 1 + 5 = 73.
    assert_eq!(body.len(), 73);
    assert!(body.iter().all(|r| r.len() == 6 && r[5].is_empty()), "{body:?}");
    let book = export::lens_out(&mut job, Lens::Supplier);
    assert_eq!(book[0].widths.len(), 6);
    // The subcontractor's sheet keeps its own columns, Work among them.
    let sub = export::values(&export::lens_out(&mut job, Lens::Subcontractor));
    assert!(sub.iter().any(|r| r == &["Ref", "Where", "Scope", "Quantity", "Unit", "How sure", "Note", "Unit price", "Amount", "Work", "Division", "System", "Level", "Size"]), "{sub:?}");
}

#[test]
fn y13_a_row_sold_whole_is_the_whole_number_to_buy_and_says_what_it_was_rounded_from() {
    let mut job = sample::house_assembled();
    let sheet = to_quote(&mut job);
    assert_eq!(qun(&sheet, "Weather barrier"), three("3", "roll", "900 SF roll; includes 10 % waste; 2.8006 roll worked out"));
    assert_eq!(qun(&sheet, "Underlayment"), three("2", "roll", "1000 SF roll; includes 10 % waste; 1.5496 roll worked out"));
    // Contract 488F2: 1,154.25 x 1.05 / 32 = 37.8738 sheets of subfloor, to the outside face (1,120 and 36.75 before it); its thickness is the starter's.
    assert_eq!(qun(&sheet, "Subfloor"), three("38", "sheet", "4x8, 23/32 in; includes 5 % waste; 37.8738 sheet worked out"));
    assert_eq!(qun(&sheet, "Vapor barrier"), three("1", "roll", "2940 SF roll; 0.3926 roll worked out"));
    assert_eq!(qun(&sheet, "Paint"), three("33", "gal", "32.2707 gal worked out"));
    // A unit of measure is left as worked out; a total whole already is not touched and gets no note.
    assert_eq!(qun(&sheet, "Header"), three("198.33", "LF", "2x10, 8 ft; 52 cuts from 8 ft, the longest 5'-3\""));
    // Ready-mix by the whole yard since contract 411D (call 423 point 3).
    assert_eq!(qun(&sheet, "Concrete"), three("25", "CY", "includes 5 % waste; 24.6816 CY worked out"));
    assert_eq!(qun(&sheet, "Stud, 2x6"), three("10", "EA", "8'-0\" wall; includes 10 % waste"));
    // The four, and contract 410C's compound, primer, thinset and grout, and since contract 411D the gypsum board, the
    // wall and roof sheathing, the paper, the tape and the concrete (the subfloor is whole already): 14 rows rounded.
    let h = heading_row(&sheet);
    let rounded = sheet.iter().skip(h + 1).filter(|r| r.get(4).is_some_and(|n| n.contains("worked out"))).count();
    // 16 with contract 410D: the gravel and the slab's concrete are bought whole on the yard's sheet, not on the line. 17 with
    // the subfloor's 5 % waste (contract 452B2).
    assert_eq!(rounded, 17);
    // The estimate is exact, and the sheet did not move it (contract 411D: $125,536.43 - $332.24; contract 410D: +17.90;
    // contract 452B2, the starter's waste: +1,034.02).
    assert!(near(material(&mut job), 126_499.31));
}

#[test]
fn y13_the_rule_by_the_unit_and_a_ten_thousandth() {
    // Sold whole, whatever the capitals, and the plurals.
    // CY joins them with contract 411D (call 423 point 3: ready-mix is ordered by the whole yard).
    for unit in ["EA", "ea", "piece", "pieces", "sheet", "Sheets", "roll", "ROLLS", "gal", "qt", "box", "boxes", "bag", "bundle", "pail", "tube", "case", "cases", "CY"] {
        assert_eq!(export::bought_whole(2.5039, unit), (3.0, Some(2.5039)), "{unit}");
    }
    // A unit of measure, or one not on the list, is left as worked out.
    for unit in ["LF", "SF", "SY", "BF", "lb", "SQ", "hr", ""] {
        assert_eq!(export::bought_whole(2.5039, unit), (2.5039, None), "{unit}");
    }
    // Within a ten-thousandth of a whole number is that number: the sheet holds four places.
    assert_eq!(export::bought_whole(3.00004, "roll"), (3.0, None));
    assert_eq!(export::bought_whole(2.99996, "roll"), (3.0, None));
    assert_eq!(export::bought_whole(3.0001, "roll"), (4.0, Some(3.0001)));
    assert_eq!(export::bought_whole(389.0, "EA"), (389.0, None));
    assert_eq!(export::bought_whole(0.0, "EA"), (0.0, None));
}

#[test]
fn y14_the_work_columns_words_begin_the_note() {
    let (mut job, _, two) = two_walls();
    ed::mark(&mut job, &[two], WorkStatus::Existing, ed::ItsLines::Keep, Entered { status: Status::Known, source: "made-up" }).unwrap();
    let sheet = to_quote(&mut job);
    assert_eq!(sheet[heading_row(&sheet)], HEADINGS);
    // With its 10 % waste (contract 452B2) 180 x 1.10 / 900 = 0.22 roll a wall, 0.44 (0.2 and 0.4 with none).
    assert_eq!(qun(&sheet, "Weather barrier"), three("1", "roll", "900 SF roll; includes 0.22 roll on work existing to remain; includes 10 % waste; 0.44 roll worked out"));
    assert_eq!(qun(&sheet, "Paint"), three("2", "gal", "includes 0.9 gal on work existing to remain; 1.8 gal worked out"));
    assert_eq!(qun(&sheet, "Stud, 2x6"), three("36", "EA", "9'-0\" wall; includes 18 EA on work existing to remain; includes 10 % waste"));
    assert_eq!(qun(&sheet, "Brick ties and flashing"), three("180", "SF", "all of it on work existing to remain"));
    // 180 SF x 1.10 = 198 SF (contract 452B2).
    assert_eq!(qun(&sheet, "Lap siding"), three("198", "SF", "includes 10 % waste"));
    assert_eq!(cell(&sheet, "Lap siding", "Work"), "(no column)");
}

#[test]
fn y15_the_sheet_filled_in_lands_the_same_prices_as_a_yards_own_list() {
    let mut a = sample::house_assembled();
    let before = material(&mut a);
    let sheet = typed_in(to_quote(&mut a), &[("Stud, 2x6", "7.10"), ("Weather barrier", "180.00"), ("Paint", "48.00")]);
    let b = bring(&mut a, &sheet);
    assert_eq!(b.done.len(), 3, "{:?}", b.done);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert!(!b.notes.iter().any(|n| n.contains("row's total")), "{:?}", b.notes);
    let mut own = sample::house_assembled();
    // The studs a row a size, as the job asks them (call 538).
    let list = rows("Material,Bought by,Price,Size\n\"Stud, 2x6\",EA,7.10,8 ft\n\"Stud, 2x6\",EA,7.10,9 ft\n\"Stud, 2x6\",EA,7.10,10 ft\nWeather barrier,roll,180.00,\nPaint,gal,48.00,\n");
    tables::prices_in(&mut own, &list, None, None, false, Some(known())).unwrap();
    let (ea, eb) = (view::estimate(&mut a), view::estimate(&mut own));
    assert_eq!(ea.lines.len(), eb.lines.len());
    for (x, y) in ea.lines.iter().zip(eb.lines.iter()) {
        assert_eq!((x.path.as_str(), x.description.as_str(), x.amount.value), (y.path.as_str(), y.description.as_str(), y.amount.value));
    }
    assert_eq!(material(&mut a), material(&mut own));
    // The studs alone: 389 x ($7.10 - $6.85) = $97.25.
    let mut studs = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut studs), &[("Stud, 2x6", "7.10")]);
    bring(&mut studs, &sheet);
    assert!(near(material(&mut studs) - before, 97.25), "{}", material(&mut studs) - before);
}

#[test]
fn y16_a_roll_rows_total_typed_as_its_price_is_said_from_the_whole_rolls() {
    let mut job = sample::house_assembled();
    let sheet = typed_in(to_quote(&mut job), &[("Weather barrier", "525.00")]);
    // Three times the job's price: held (contract 410Y4), and said from the whole rolls.
    let held = bring(&mut sample::house_assembled(), &sheet);
    assert_eq!(held.held, ["Weather barrier: $525.00/roll is 3 times the job's $175.00/roll; it reads like the row's total (3 x $175.00)"]);
    // Taken, as the estimator says (--take-far), it is said as before.
    let b = bring_far(&mut job, &sheet);
    assert_eq!(b.done, ["Weather barrier: $175.00/roll becomes $525.00/roll"]);
    let said: Vec<&String> = b.notes.iter().filter(|n| n.contains("row's total")).collect();
    assert_eq!(said, ["Weather barrier: $525.00/roll is 3 times $175.00: it reads like the row's total; a unit price was wanted"]);
}

// Call 418 points 3 to 6 (contract 411C): the Note says how much of a row is on work not new; a row some of whose lines
// have no quantity quotes the rest and names what it left out; a counter's units; a whole quantity is a whole number.
// The figures are worked by hand in `demos/yard.md` (y17 to y20).

#[test]
fn y17_work_not_new_is_said_with_its_quantity() {
    let (mut job, one, two) = two_walls();
    let k = || Entered { status: Status::Known, source: "made-up" };
    ed::mark(&mut job, std::slice::from_ref(&two), WorkStatus::Existing, ed::ItsLines::Keep, k()).unwrap();
    let sheet = to_quote(&mut job);
    assert_eq!(qun(&sheet, "Stud, 2x6"), three("36", "EA", "9'-0\" wall; includes 18 EA on work existing to remain; includes 10 % waste"));
    assert_eq!(qun(&sheet, "Plate, 2x6"), three("10", "EA", "16 ft; includes 5 EA on work existing to remain; includes 10 % waste"));
    // Sheets worked exact on the line since contract 411D: 180 x 1.05 / 32 = 5.9063 sheet a wall, 11.8126, 12 to buy (5.625 and
    // 11.25 before the 5 % waste of contract 452B2); the board
    // 180 x 1.10 / 32 = 6.1875 a wall, 12.375, 13 to buy.
    assert_eq!(qun(&sheet, "Wall sheathing"), three("12", "sheet", "4x8, 7/16 in; includes 5.9063 sheet on work existing to remain; includes 5 % waste; 11.8126 sheet worked out"));
    // With its 10 % waste (contract 452B2) 180 x 1.10 / 900 = 0.22 roll a wall, 0.44 (0.2 and 0.4 with none).
    assert_eq!(qun(&sheet, "Weather barrier"), three("1", "roll", "900 SF roll; includes 0.22 roll on work existing to remain; includes 10 % waste; 0.44 roll worked out"));
    assert_eq!(qun(&sheet, "Batt insulation"), three("360", "SF", "includes 180 SF on work existing to remain"));
    assert_eq!(qun(&sheet, "Gypsum board"), three("13", "sheet", "4x8, 1/2 in; includes 6.1875 sheet on work existing to remain; includes 10 % waste; 12.375 sheet worked out"));
    assert_eq!(qun(&sheet, "Paint"), three("2", "gal", "includes 0.9 gal on work existing to remain; 1.8 gal worked out"));
    assert_eq!(qun(&sheet, "Brick ties and flashing"), three("180", "SF", "all of it on work existing to remain"));
    // 180 SF x 1.10 = 198 SF (contract 452B2).
    assert_eq!(qun(&sheet, "Lap siding"), three("198", "SF", "includes 10 % waste"));
    // A second mark: the other wall to demolish. No quantity moves.
    ed::mark(&mut job, &[one], WorkStatus::Demolish, ed::ItsLines::Keep, k()).unwrap();
    let sheet = to_quote(&mut job);
    assert_eq!(qun(&sheet, "Stud, 2x6"), three("36", "EA", "9'-0\" wall; includes 18 EA on work existing to remain, 18 EA on work to demolish; includes 10 % waste"));
    assert_eq!(qun(&sheet, "Weather barrier"), three("1", "roll", "900 SF roll; includes 0.22 roll on work existing to remain, 0.22 roll on work to demolish; includes 10 % waste; 0.44 roll worked out"));
    // A part of nothing is not written (call 419 point 3): neither wall has an opening, so its header is 0 LF.
    // And a row of nothing is not asked for: it is named under the list (call 464 part D).
    assert!(!sheet.iter().any(|r| r.first().is_some_and(|c| c == "Header")), "{sheet:?}");
    assert!(sheet.iter().any(|r| r.first().is_some_and(|c| c == "Not in this list: none on the job: Header; Sill, 2x6; Corner board")), "{sheet:?}");
    assert_eq!(qun(&sheet, "Lap siding"), three("198", "SF", "all of it on work to demolish; includes 10 % waste"));
    assert_eq!(qun(&sheet, "Brick ties and flashing"), three("180", "SF", "all of it on work existing to remain"));
}

#[test]
fn y18_a_row_quotes_the_lines_that_have_a_quantity_and_names_the_rest() {
    let mut job = sample::house_assembled();
    let k = || Entered { status: Status::Known, source: "made-up" };
    ed::mark(&mut job, &["wall-0010".to_string()], WorkStatus::Existing, ed::ItsLines::Keep, k()).unwrap();
    ed::mark(&mut job, &["wall-0011".to_string()], WorkStatus::Demolish, ed::ItsLines::Keep, k()).unwrap();
    let sheet = to_quote(&mut job);
    let left = "2 of its lines have no quantity and are not in this: living room, office";
    // Contract 411D: the board exact on the line. The house's 221.8599 sheets, less the living room's 21.131 and the
    // office's 6.1855 (179.9414 x 1.10 / 32), and the east wall's two windows marked to demolish with it, so that its
    // board is its face, 271.25 x 1.10 / 32 = 9.3242 where it was 8.2242 (+1.1): 195.6434, 196 to buy (contract 464F:
    // the inside faces). The south wall 325 x 1.10 / 32 = 11.1719.
    assert_eq!(qun(&sheet, "Gypsum board"), three("196", "sheet", &format!("4x8, 1/2 in; {left}; includes 11.1719 sheet on work existing to remain, 9.3242 sheet on work to demolish; includes 10 % waste; 195.6434 sheet worked out")));
    assert_eq!(qun(&sheet, "Paint"), three("29", "gal", &format!("{left}; includes 1.625 gal on work existing to remain, 1.3563 gal on work to demolish; 28.4574 gal worked out")));
    assert_eq!(qun(&sheet, "Hardwood flooring"), three("1219.29", "SF", &format!("{left}; includes 5 % waste")));
    assert_eq!(qun(&sheet, "Base and trim"), three("342.69", "LF", left));
    // How sure is the counted lines', and never Known where a line is left out (call 419 point 1): the board's and the
    // paint's lines are Assumed (the board's row was Unknown from contract 469Y to 488F2, its thickness not said; the starter says 1/2 in); the floor's and the base's are Known, and their rows read Assumed. The hardwood is the
    // five rooms' 1161.2305 SF and the 5 % of waste contract 410C set: 1219.292.
    for (name, sure) in [("Gypsum board", "Assumed"), ("Paint", "Assumed"), ("Hardwood flooring", "Assumed"), ("Base and trim", "Assumed")] {
        assert_eq!(cell(&sheet, name, "How sure"), sure, "{name}");
    }
    assert!(!sheet.iter().flatten().any(|c| c.contains("()")), "empty brackets");
}

#[test]
fn y19_a_counters_units_are_sold_whole_and_a_square_is_not() {
    for unit in ["gallon", "gallons", "GALLON", "pc", "pcs", "PCS", "pc.", "each", "bx", "ctn", "carton", "cartons", "bdl", "bdls", "rl", "rls", "sht", "shts"] {
        assert!(export::sold_whole(unit), "{unit}");
        assert_eq!(export::bought_whole(3.4, unit), (4.0, Some(3.4)), "{unit}");
    }
    for unit in ["SQ", "sq", "squares", "LF", "SF", "lb", "lbs"] {
        assert!(!export::sold_whole(unit), "{unit}");
        assert_eq!(export::bought_whole(8.5, unit), (8.5, None), "{unit}");
    }
}

#[test]
fn y20_a_whole_quantity_is_written_as_a_whole_number_and_a_fraction_as_it_was() {
    let mut job = sample::house_assembled();
    let book = export::lens_out(&mut job, Lens::Supplier);
    let quantity = |name: &str| book[0].rows.iter().find(|r| r.first().map(Out::said).as_deref() == Some(name)).map(|r| r[1].clone()).unwrap();
    let paint = quantity("Paint");
    assert_eq!(paint.said(), "33");
    assert!(!matches!(paint, Out::Number(_)), "{paint:?}");
    // Ready-mix is bought by the whole yard since contract 411D; the header's LF stays a fraction, as it was.
    assert_eq!(quantity("Concrete"), Out::Whole(25.0));
    assert_eq!(quantity("Header"), Out::Number(198.33));
}
