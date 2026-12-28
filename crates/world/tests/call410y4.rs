//! Contract 410Y4 (call 425): a price that lands far off is held, not taken. The job and the figures are those of
//! `demos/unitprice.md`, "Contract 410Y4", worked by hand there: the sample whole house priced from the starter, and the
//! plain sample for a row priced on its lines. A made-up job; every name, price and figure is invented. Each figure of the
//! job cost is written as the job cost before and a move.

use buildos_world::editing::Entered;
use buildos_world::export::{self, Lens};
use buildos_world::sample;
use buildos_world::tables::{self, Brought};
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::Job;

const HELD_JOISTS: &str = "Joist, 2x10: $872.96/EA is 35 times the job's $24.80/EA; it reads like the row's total (32 x $27.28)";
const HELD_SHEATHING: &str = "Wall sheathing: $2,047.98/sheet is 96 times the job's $21.40/sheet; it reads like the row's total (87 x $23.54)";
const HELD_BARRIER: &str = "Weather barrier: $577.50/roll is 3.3 times the job's $175.00/roll; it reads like the row's total (3 x $192.50)";

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a yard's prices on our sheet (made up)" }
}

/// The sheet as a yard had it before contract 469Y: the studs and rafters that now stand a row a size, on one row again
/// with their pieces added up and no size said: for the points that ask of a row's total or count the rows (v1, v2, v7, v8).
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

fn to_quote(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier))
}

fn heading_row(sheet: &[Vec<String>]) -> usize {
    sheet.iter().position(|r| r.first().map(String::as_str) == Some("What to quote")).expect("the sheet has its headings")
}

/// The sheet with its last column headed `last` (unless empty), a column headed `added` after it where given, and the
/// named rows' cells typed: `(name, under the last, under the added)`.
fn sheet_with(job: &mut Job, last: &str, added: Option<&str>, cells: &[(&str, &str, &str)]) -> Vec<Vec<String>> {
    let mut sheet = to_quote(job);
    let h = heading_row(&sheet);
    let at = sheet[h].len() - 1;
    if !last.is_empty() {
        sheet[h][at] = last.into();
    }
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

fn as_read(sheet: &[Vec<String>]) -> (Vec<Vec<String>>, Vec<usize>) {
    let kept: Vec<(usize, Vec<String>)> = sheet.iter().enumerate().filter(|(_, r)| r.iter().any(|c| !c.trim().is_empty())).map(|(i, r)| (i + 1, r.clone())).collect();
    (kept.iter().map(|(_, r)| r.clone()).collect(), kept.iter().map(|(n, _)| *n).collect())
}

fn bring(job: &mut Job, sheet: &[Vec<String>], take_far: bool) -> Result<Brought, String> {
    let (rows, numbers) = as_read(sheet);
    tables::prices_in_taking(job, &rows, Some(&numbers), &[], None, false, Some(known()), take_far)
}

fn cost(job: &mut Job) -> (Option<f64>, usize) {
    let e = view::estimate(job);
    (e.job_cost.value, e.job_cost.left_out.len())
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

/// A price and a tenth, to the cent, the half up, as a yard's sheet writes it ($6.85 and a tenth is $7.535, written 7.54),
/// times a quantity of up to four places, to the cent, the half up: worked in whole cents, as the demonstration's sheet is.
fn total_at_a_tenth_over(p: f64, q: f64) -> String {
    let p = (p * 100.0).round() as i128;
    let each = (p * 11 + 5) / 10;
    let q = (q * 10_000.0).round() as i128;
    let total = (q * each + 5_000) / 10_000;
    format!("{}.{:02}", total / 100, total % 100)
}

/// The judge's sheet of row totals (u21): each row at its quantity times the job's price and a tenth, to the cent, under
/// "Price".
fn totals(job: &mut Job) -> Vec<Vec<String>> {
    let own: Vec<(String, f64)> = tables::prices_out(job).into_iter().skip(1).filter(|r| r.len() > 3 && r[3].is_empty() && !r[2].is_empty()).map(|r| (r[0].clone(), r[2].parse::<f64>().unwrap())).collect();
    let mut sheet = one_row_each(to_quote(job));
    let h = heading_row(&sheet);
    let at = sheet[h].len() - 1;
    sheet[h][at] = "Price".into();
    for row in sheet.iter_mut().skip(h + 1) {
        let Some((_, p)) = own.iter().find(|(n, _)| row.first() == Some(n)) else { continue };
        let q: f64 = row[1].parse().unwrap();
        while row.len() <= at {
            row.push(String::new());
        }
        row[at] = total_at_a_tenth_over(*p, q);
    }
    sheet
}

#[test]
fn v1_a_far_price_is_held_said_and_counted() {
    let mut job = sample::house_assembled();
    let (before, _) = cost(&mut job);
    let sheet = totals(&mut job);
    let h = heading_row(&sheet);
    let ones = sheet.iter().skip(h + 1).filter(|r| r.len() > 1 && r[1] == "1").count();
    // Since call 464 part D a window or a door is a row for each size: the 17 windows are 4, 4, 4, 2, 2 and 1, the 8 doors 4 and 4.
    assert_eq!(ones, 8, "the rows of quantity 1");
    let b = bring(&mut job, &sheet, false).unwrap();
    // The eight of quantity 1 are a tenth over: set. The 54 of 2 or more that say their size, or are asked by none, are 2.2 times or more: held.
    assert_eq!(b.done.len(), 8, "{:?}", b.done);
    assert_eq!(b.held.len(), 54, "{:?}", b.held);
    // The studs and the rafters, on one row each with no size, where the job asks them by size: not used (call 538).
    assert_eq!(b.not_used.iter().map(|(_, w)| w.split(':').next().unwrap()).collect::<Vec<_>>(), ["Stud, 2x6", "Stud, 2x4", "Rafter, 2x8"]);
    assert!(b.not_used.iter().all(|(_, w)| w.contains("its row says no size; the job asks ")), "{:?}", b.not_used);
    assert!(b.held.iter().all(|h| h.contains("; it reads like the row's total (")), "{:?}", b.held);
    for want in [HELD_JOISTS, HELD_SHEATHING, HELD_BARRIER] {
        assert!(b.held.iter().any(|h| h == want), "{want}: {:?}", b.held);
    }
    // No note of a far price: a held one is not taken.
    assert!(!b.notes.iter().any(|n| n.contains("check the unit")), "{:?}", b.notes);
    // The seven materials at a tenth more, +$3,220.33, and the one window of its size, $1,080.00 to $1,188.00: +$3,328.33 (40 cents less
    // before contract 488F2: the vapor barrier is 0.3926 roll for 0.381, at $34.00 a roll more).
    let (after, _) = cost(&mut job);
    assert!(near(after.unwrap() - before.unwrap(), 3_328.33), "{before:?} {after:?}");
    // A price far under, in the lead's words: half of, 1/N of where one over it is whole, else a percent (u29).
    let mut low = sample::house_assembled();
    let sheet = sheet_with(&mut low, "", None, &[("Stud, 2x6", "2.74", ""), ("Wall sheathing", "2.68", ""), ("Underlayment", "9.50", ""), ("Paint", "23.00", "")]);
    let l = bring(&mut low, &sheet, false).unwrap();
    assert!(l.done.is_empty(), "{:?}", l.done);
    for want in ["Stud, 2x6: $2.74/EA is 40% of the job's $6.85/EA", "Wall sheathing: $2.68/sheet is 1/8 of the job's $21.40/sheet", "Underlayment: $9.50/roll is 1/10 of the job's $95.00/roll", "Paint: $23.00/gal is half of the job's $46.00/gal"] {
        assert!(l.held.iter().any(|h| h == want), "{want}: {:?}", l.held);
    }
    assert_eq!(l.held.len(), 4, "{:?}", l.held);
    // A held price is not set: the studs are $6.85 still.
    let list = tables::prices_out(&mut job);
    assert!(list.iter().any(|r| r[0] == "Stud, 2x6" && r[3].is_empty() && r[2] == "6.85"), "the studs' price");
}

#[test]
fn v2_with_no_price_of_the_jobs_it_is_compared_with_the_yards_middle() {
    let mut job = sample::house_assembled();
    let (before, _) = cost(&mut job);
    for m in ["Joist, 2x10", "Wall sheathing"] {
        buildos_world::pricelist::set_price(&mut job, m, None, None, Entered { status: Status::Unknown, source: "made up: to be quoted" }).unwrap();
    }
    // 32 x $24.80 + the sheathing's 8 lines, 86.0346 sheets at $21.40, $1,841.14 (contract 452B2) = $2,634.74 left out, on 9 lines.
    let (mid, left) = cost(&mut job);
    assert!(near(before.unwrap() - mid.unwrap(), 2_634.74) && left == 9, "{mid:?} {left}");
    let sheet = one_row_each(sheet_with(&mut job, "", None, &[("Joist, 2x10", "872.96", ""), ("Wall sheathing", "22.00", "")]));
    let b = bring(&mut job, &sheet, false).unwrap();
    assert_eq!(b.held, ["Joist, 2x10: $872.96/EA is 34 times the yards' $25.60/EA; it reads like the row's total (32 x $27.28)"]);
    assert_eq!(b.done, ["Wall sheathing: $22.00/sheet"]);
    // The sheathing had the yards' quotes to be checked against: it is not said to have had nothing.
    assert!(!b.notes.iter().any(|n| n.contains("had none before")), "{:?}", b.notes);
    let (after, left) = cost(&mut job);
    // The same 8 lines at $22.00: $1,892.76 (contract 452B2; $1,802.62 with no waste).
    assert!(near(after.unwrap() - mid.unwrap(), 1_892.76) && left == 1, "{after:?} {left}");
}

#[test]
fn v3_a_row_priced_on_its_lines_is_compared_with_what_its_lines_hold() {
    // The plain sample: Door hardware, 9 lines at $185.00; Paint, two coats, 8 lines at $1.10/SF.
    let mut job = sample::house_priced();
    let (before, _) = cost(&mut job);
    assert!(near(before.unwrap(), 394_705.37), "{before:?}");
    let sheet = sheet_with(&mut job, "", None, &[("Door hardware", "1665", "")]);
    let b = bring(&mut job, &sheet, false).unwrap();
    assert_eq!(b.held, ["Door hardware: $1,665.00/EA is 9 times the job's $185.00/EA; it reads like the row's total (9 x $185.00)"]);
    assert!(b.done.is_empty(), "{:?}", b.done);
    assert_eq!(cost(&mut job).0, before);
    // A fair price is set on its lines: 9 x $10.00.
    let sheet = sheet_with(&mut job, "", None, &[("Door hardware", "195", "")]);
    let b = bring(&mut job, &sheet, false).unwrap();
    assert_eq!(b.done, ["Door hardware: no material of that name; set on its 9 lines"]);
    assert!(near(cost(&mut job).0.unwrap() - before.unwrap(), 90.00));
    // One wall's paint line priced by hand: the lines hold two prices, and the row is not set.
    let mut job = sample::house_priced();
    let wall = view::estimate(&mut job).lines.iter().find(|l| l.description == "Paint, two coats").map(|l| l.path.clone()).unwrap();
    job.set_on_line(&wall, "unit_cost", Some("Paint, two coats"), Some("2.75"), Status::Known, "made up: premium paint").unwrap();
    job.derive();
    let was = cost(&mut job);
    let sheet = sheet_with(&mut job, "", None, &[("Paint, two coats", "1.15", "")]);
    let b = bring(&mut job, &sheet, false).unwrap();
    assert_eq!(b.not_used.iter().map(|(_, w)| w.as_str()).collect::<Vec<_>>(), ["Paint, two coats: its 8 lines hold 2 prices ($1.10/SF, $2.75/SF): not set; price each line"]);
    assert!(b.done.is_empty(), "{:?}", b.done);
    assert_eq!(cost(&mut job), was);
}

#[test]
fn v4_a_heading_that_prices_by_more_than_one_is_not_a_price_for_one() {
    for heading in ["Price/M", "Price per M", "Price/C", "Price per 100", "Price per thousand", "per 1000", "$/MBF", "Unit price (per M)"] {
        let mut job = sample::house_assembled();
        let sheet = sheet_with(&mut job, heading, None, &[("Stud, 2x6", "7000", "")]);
        let why = bring(&mut job, &sheet, false).unwrap_err();
        assert_eq!(why, format!("the column {heading:?}: priced by more than one; a price for one is wanted"), "{heading}");
    }
    // Beside "Unit price" it is named and not read.
    let mut job = sample::house_assembled();
    let (before, _) = cost(&mut job);
    let sheet = sheet_with(&mut job, "", Some("Price/M"), &[("Stud, 2x6", "7.00", "7000")]);
    let b = bring(&mut job, &sheet, false).unwrap();
    assert_eq!(b.done, ["Stud, 2x6: $6.85/EA becomes $7.00/EA"]);
    assert_eq!(b.columns_by_more, ["Price/M"]);
    assert!(!b.columns_not_used.contains(&"Price/M".to_string()), "{:?}", b.columns_not_used);
    assert!(near(cost(&mut job).0.unwrap() - before.unwrap(), 58.35));
    // A heading that names a unit is read, and a row in another unit is refused naming both.
    let mut job = sample::house_assembled();
    let sheet = sheet_with(&mut job, "Price/LF", None, &[("Stud, 2x6", "7.00", ""), ("Header", "4.00", "")]);
    let b = bring(&mut job, &sheet, false).unwrap();
    assert_eq!(b.done, ["Header: $3.95/LF becomes $4.00/LF"]);
    assert_eq!(b.not_used.iter().map(|(_, w)| w.as_str()).collect::<Vec<_>>(), ["Stud, 2x6: it is bought by the EA and priced by the LF"; 3]);
}

#[test]
fn v5_a_cost_beside_a_price_is_two_columns_that_could_each_be_the_price() {
    for (cost_word, price_word) in [("Unit cost", "Price"), ("Cost", "Price")] {
        let mut job = sample::house_assembled();
        let sheet = sheet_with(&mut job, cost_word, Some(price_word), &[("Interior door, prehung", "312", "2496")]);
        assert_eq!(bring(&mut job, &sheet, false).unwrap_err(), format!("two columns could be the price: {cost_word:?} and {price_word:?}: keep one"));
    }
    // Each alone is read, and "Unit price" beside "Unit cost" reads "Unit price".
    for alone in ["Unit cost", "Cost", "Price"] {
        let mut job = sample::house_assembled();
        let (before, _) = cost(&mut job);
        let sheet = sheet_with(&mut job, alone, None, &[("Interior door, prehung", "312", "")]);
        assert_eq!(bring(&mut job, &sheet, false).unwrap().done, ["Interior door, prehung: $310.00/EA becomes $312.00/EA"], "{alone}");
        assert!(near(cost(&mut job).0.unwrap() - before.unwrap(), 16.00), "{alone}");
    }
    let mut job = sample::house_assembled();
    let sheet = sheet_with(&mut job, "Unit price", Some("Unit cost"), &[("Interior door, prehung", "312", "250")]);
    assert_eq!(bring(&mut job, &sheet, false).unwrap().done, ["Interior door, prehung: $310.00/EA becomes $312.00/EA"]);
}

#[test]
fn v6_what_moved_most_is_said_where_the_job_cost_is_as_it_was() {
    use buildos_world::pricelist::{job_cost_then, most_of_it_said};
    let mut job = sample::house_assembled();
    let before = job_cost_then(&mut job);
    let sheet = sheet_with(&mut job, "", None, &[("Interior door, prehung", "312", ""), ("Stud, 2x6", "6.50", ""), ("Wall sheathing", "22.00", ""), ("Underlayment", "100.00", "")]);
    bring(&mut job, &sheet, false).unwrap();
    let after = job_cost_then(&mut job);
    assert_eq!(most_of_it_said(&before, &after).as_deref(), Some("moved most: Stud, 2x6 -$136.15; Wall sheathing +$51.62; Interior door, prehung +$16.00"));
    // -$16.00 against +$16.00: the job cost is as it was, and both are named, by name where equal.
    let mut job = sample::house_assembled();
    let before = job_cost_then(&mut job);
    let sheet = sheet_with(&mut job, "", None, &[("Entry door, prehung", "2134", ""), ("Interior door, prehung", "312", "")]);
    bring(&mut job, &sheet, false).unwrap();
    let after = job_cost_then(&mut job);
    assert_eq!(before.cost, after.cost);
    assert_eq!(most_of_it_said(&before, &after).as_deref(), Some("moved most: Entry door, prehung -$16.00; Interior door, prehung +$16.00"));
    // Nothing moved: no line.
    assert_eq!(most_of_it_said(&after, &after), None);
}

#[test]
fn v7_take_far_takes_them_with_the_note_a_far_price_had() {
    let mut job = sample::house_assembled();
    let (before, _) = cost(&mut job);
    let sheet = totals(&mut job);
    let b = bring(&mut job, &sheet, true).unwrap();
    // The 54 others, the windows by their 6 sizes, and the doors once: their two sizes have one price.
    assert_eq!(b.done.len(), 61);
    assert!(b.held.is_empty(), "{:?}", b.held);
    // One note a far price, in the words it had before: all 53 "twice it or more", 47, the windows' 5 and the doors' 1. (Before contract 411D one was the joint
    // tape's row's total to the cent; the tape is bought by the roll now, and no row is within a dollar of its total.)
    assert_eq!(b.notes.iter().filter(|n| n.ends_with("twice it or more; check the unit")).count(), 53, "{:?}", b.notes);
    assert!(!b.notes.iter().any(|n| n.contains("it reads like the row's total")), "{:?}", b.notes);
    assert!(b.notes.contains(&"Joist, 2x10: $872.96/EA was $24.80/EA: twice it or more; check the unit".to_string()), "{:?}", b.notes);
    // What the program as it was (b4ffbd40) made of the same sheet: $358,552.98 to $64,324,737.63.
    // Contract 410D: the gravel, the slab's concrete and the roof sheathing priced at their rows' totals move it by
    // -94.55, -1,231.43 and +10,067.22 (the lines at 13.8272, 14.5185 and 48.4248 where they were at 14, 15 and 44.0226; the
    // sheathing's row 49 sheets where it was 45): 63,974,925.83.
    // Call 464 part D: a row's total is its size's. Windows 57 x 1,188 where it was 17 x 17 x 1,188, -275,616.00; doors 32 x 341
    // where it was 64 x 341, -10,912.00: 63,688,397.83.
    // Call 464 (walls measured on their faces): a row's total grows with its quantity and the line's quantity multiplies it again.
    // Lap siding 1,863.49 to 1,895.49 SF, about +576,000; gypsum board 228 to 222 sheets, about -39,000; sheathing, paint and
    // screws about +400: 64,225,408.58 before the starter's waste.
    // Contract 452B2, the starter's waste on five materials, each line's order and its row's total: siding +3,613,256.97 (2,085.039
    // SF at $9,987.34), wall sheathing +17,946.94 (86.0346 sheets at $2,047.98), subfloor +5,346.33 (36.75 at $1,485.55), weather
    // barrier +102.47 (2.8006 rolls at $577.50), underlayment +16.04 (1.5496 at $209.00): 67,862,077.33.
    // Contract 469Y2, the yard's quantities to two places: hardwood's row total at 2,053.69 SF is $17,620.66, 4 cents more on each of
    // 2,053.6852 SF, +82.15; tile's 2 cents on 176.0173, +3.52; the screws' 3 cents on 17.4251 lb, +0.52; a cent less in the lines'
    // rounding: 67,862,163.51.
    // Contract 488F2a (call 511, ruling 1), the outside walls' batts on their outside faces: 2,253.49 to 2,291.49 SF at row totals of
    // $2,366.16 and $2,406.06, +181,308.42: 68,043,471.93.
    // Contract 488F2, each quantity times its row's new total: wire reinforcing 1,154.25 SF at $357.82 for 1,120 at $347.20, +24,140.15; subfloor
    // +3,149.09; joists +1,693.84; the slab's concrete +1,135.53; gravel, 15 CY at $627.00, +827.00; rim joist +520.30; siding +214.09; base +100.43;
    // batts +69.88; board +38.69; paint 2.42, primer 0.56, vapor barrier 0.40, compound 0.21, screws 0.11, tape 0.01; header -48.66; exterior
    // casing -14.54. In all +31,829.51: 68,075,301.44.
    // Call 538: the three rows with no size are not taken: 389 x (2,933.06 - 6.85) + 136 x (621.52 - 4.15) + 68 x (1,376.32 - 18.40) =
    // 1,138,295.69 + 83,962.32 + 92,338.56 = 1,314,596.57 less: 66,760,704.87.
    assert!(near(cost(&mut job).0.unwrap() - before.unwrap(), 66_760_704.87), "{:?}", cost(&mut job));
}

#[test]
fn v8_the_same_sheet_twice_changes_nothing_and_holds_what_the_first_held() {
    let mut job = sample::house_assembled();
    let sheet = totals(&mut job);
    let first = bring(&mut job, &sheet, false).unwrap();
    let (after, _) = cost(&mut job);
    let second = bring(&mut job, &sheet, false).unwrap();
    assert!(second.done.is_empty(), "{:?}", second.done);
    assert_eq!(second.same, 8);
    assert_eq!(second.held, first.held);
    assert_eq!(cost(&mut job).0, after);
}

/// Call 437 (the judge's findings 1, 2 and 8). A yard's own cost beside its price to the builder: the price word that
/// says per one is read whichever comes first, and the cost is named not used. Eight interior doors, $2.00 more a
/// door each time, is +$16.00 each time; read from the cost column at $250.00 the first would be -$480.00. One job
/// through, a sheet after a sheet: each price is the last one and $2.00.
#[test]
fn v9_a_price_that_says_per_one_is_read_before_a_cost() {
    let mut job = sample::house_assembled();
    let mut at = 310;
    let mut next = |job: &mut Job, sheet_of: &dyn Fn(&mut Job, &str) -> Vec<Vec<String>>, what: &str| -> Brought {
        let (before, _) = cost(job);
        let sheet = sheet_of(job, &(at + 2).to_string());
        let b = bring(job, &sheet, false).unwrap();
        assert_eq!(b.done, [format!("Interior door, prehung: ${at}.00/EA becomes ${}.00/EA", at + 2)], "{what}");
        assert!(near(cost(job).0.unwrap() - before.unwrap(), 16.00), "{what}");
        at += 2;
        b
    };
    for per_one in ["Your price", "Price each", "Each", "Net price", "Price/EA", "$/unit"] {
        let b = next(&mut job, &|job, price| sheet_with(job, "Unit cost", Some(per_one), &[("Interior door, prehung", "250", price)]), per_one);
        assert!(b.columns_not_used.contains(&"Unit cost".to_string()), "{per_one}: {:?}", b.columns_not_used);
        let b = next(&mut job, &|job, price| sheet_with(job, per_one, Some("Unit cost"), &[("Interior door, prehung", price, "250")]), per_one);
        assert!(b.columns_not_used.contains(&"Unit cost".to_string()), "{per_one}: {:?}", b.columns_not_used);
    }
    // Three of them: the price that says per one, with the cost and the bare price both passed over.
    next(
        &mut job,
        &|job, price| {
            let mut sheet = sheet_with(job, "Unit cost", Some("Price"), &[("Interior door, prehung", "250", "2496")]);
            let h = heading_row(&sheet);
            for (i, row) in sheet.iter_mut().enumerate() {
                if i == h {
                    row.push("Your price".to_string());
                } else if row.first().map(String::as_str) == Some("Interior door, prehung") {
                    row.push(price.to_string());
                } else if i > h {
                    row.push(String::new());
                }
            }
            sheet
        },
        "three columns",
    );
    // "Cost each" is a cost: alone it is read; beside "Price" it is two columns that could be the price.
    next(&mut job, &|job, price| sheet_with(job, "Cost each", None, &[("Interior door, prehung", price, "")]), "Cost each alone");
    let sheet = sheet_with(&mut job, "Cost each", Some("Price"), &[("Interior door, prehung", "312", "2496")]);
    assert_eq!(bring(&mut job, &sheet, false).unwrap_err(), "two columns could be the price: \"Cost each\" and \"Price\": keep one");
    // "Your cost" is a cost too (call 438): beside "Price" it is two columns that could be the price.
    let sheet = sheet_with(&mut job, "Your cost", Some("Price"), &[("Interior door, prehung", "312", "2496")]);
    assert_eq!(bring(&mut job, &sheet, false).unwrap_err(), "two columns could be the price: \"Your cost\" and \"Price\": keep one");
    // A cost beside a price by the hundred (call 438): the price is the one that cannot be read; the cost is not taken.
    let sheet = sheet_with(&mut job, "Unit cost", Some("Price (C)"), &[("Stud, 2x6", "5.00", "800.00")]);
    assert_eq!(bring(&mut job, &sheet, false).unwrap_err(), "the column \"Price (C)\": priced by more than one; a price for one is wanted");
    // What stands alone in brackets prices by more than one too.
    for heading in ["Price (M)", "Price (C)", "Price (100)", "Unit price [M]"] {
        let sheet = sheet_with(&mut job, heading, None, &[("Stud, 2x6", "7000", "")]);
        assert_eq!(bring(&mut job, &sheet, false).unwrap_err(), format!("the column {heading:?}: priced by more than one; a price for one is wanted"), "{heading}");
    }
    // And what is in brackets that is not that is read as it was: a price for one. 389 studs, a dime more each time.
    for (heading, was, is) in [("Unit price ($)", "6.85", "6.95"), ("Price (each)", "6.95", "7.05"), ("Price (USD)", "7.05", "7.15"), ("Price (2026)", "7.15", "7.25")] {
        let sheet = sheet_with(&mut job, heading, None, &[("Stud, 2x6", is, "")]);
        assert_eq!(bring(&mut job, &sheet, false).unwrap().done, [format!("Stud, 2x6: ${was}/EA becomes ${is}/EA")], "{heading}");
    }
}
