//! Call 456 (contract 452A2): what is in the job cost is in it once wherever it is added up. A line under a standing
//! allowance is on the sheet and in no total, so no other sum takes it beside the allowance. A made-up job; every name,
//! price and figure is invented, and each figure is worked by hand here.
//!
//! Wall 1 is 20 ft by 9 ft, 180 SF. It is priced whole: its allowance is out.
//!     Lap siding   180 SF at $6.00 (the price list's)   1,080.00
//!     House wrap   180 SF at $0.50                         90.00     1,170.00
//! Wall 2 is 10 ft by 9 ft, 90 SF. Its allowance stands: 90 SF at $20.00, 1,800.00.
//!     Lap siding    90 SF at $6.00                        540.00     in no total
//!     House wrap    90 SF, no price
//! The job cost: 1,170.00 + 1,800.00 = $2,970.00.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::export::{self, estimate_out, values, Lens};
use buildos_world::pricelist::{job_cost_then, most_of_it_said, price_list, set_price};
use buildos_world::value::Status;
use buildos_world::vif::vif;
use buildos_world::*;

const TRACED: Entered = Entered { status: Status::Assumed, source: "scaled off a made-up plan" };

fn priced(job: &mut Job, path: &str, line: &str, price: &str) {
    job.set_on_line(path, "unit_cost", Some(line), Some(price), Status::Assumed, "made-up").unwrap();
    job.derive();
}

fn by_its_lines(job: &mut Job, path: &str) {
    job.set(path, "carry", Some("lines"), Status::Known, "").unwrap();
    job.derive();
}

fn cost(job: &mut Job) -> Option<f64> {
    view::estimate(job).job_cost.value
}

/// The two walls above: (job, wall 1, wall 2).
fn two_walls() -> (Job, String, String) {
    let mut job = Job::new("One wall at its allowance (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", TRACED).unwrap();
    let list = [["Material", "Unit", "Price", "How sure", "Where from"], ["Lap siding", "SF", "6.00", "Assumed", "a made-up list"]].map(|r| r.map(String::from).to_vec());
    tables::prices_in(&mut job, &list, None, None, true, None).unwrap();
    let mut wall = |points: &[[f64; 2]], rate: &str| {
        let w = ed::walls(&mut job, &level, &of, points, false, Top::Height("9 ft"), TRACED).unwrap().remove(0);
        job.set(&w, "allowance", Some(rate), Status::Assumed, "made-up").unwrap();
        for line in ["Lap siding", "House wrap"] {
            job.add_line(&w, line, "net_area", Some(Class::Material), false).unwrap();
        }
        job.set_made_of(&w, Some("Lap siding"), "Lap siding").unwrap();
        w
    };
    let one = wall(&[[0.0, 0.0], [20.0, 0.0]], "24");
    let two = wall(&[[0.0, 10.0], [10.0, 10.0]], "20");
    priced(&mut job, &one, "House wrap", "$0.50/SF");
    // Its lines are the price by the estimator's choice, and not by the last one being priced (call 462).
    assert_eq!(cost(&mut job), Some(6120.0), "4,320.00 + 1,800.00");
    by_its_lines(&mut job, &one);
    assert_eq!(cost(&mut job), Some(2970.0), "1,170.00 + 1,800.00");
    (job, one, two)
}

#[test]
fn what_rides_on_a_thing_at_its_allowance_is_the_allowance_alone() {
    let (mut job, one, two) = two_walls();
    let list = vif(&mut job);
    let on = |path: &str| list.questions.iter().find(|q| q.path == path).map(|q| (q.dollars, q.lines, q.unpriced));
    assert_eq!(on(&one), Some((Some(1170.0), 2, 0)));
    assert_eq!(on(&two), Some((Some(1800.0), 1, 0)), "the allowance, and not the 540.00 under it (it read 2,340.00)");
    assert_eq!(list.riding, cost(&mut job), "everything here is Assumed: what rides is the job cost");
}

#[test]
fn the_dollars_riding_on_a_price_are_dollars_of_the_job_cost() {
    let (mut job, _, two) = two_walls();
    set_price(&mut job, "Lap siding", Some("Second Supply"), Some("$5.00/SF"), TRACED).unwrap();
    job.derive();
    let row = |job: &mut Job| {
        let r = price_list(job).rows.into_iter().find(|r| r.name == "Lap siding").unwrap();
        let theirs = r.suppliers[0].clone().unwrap();
        (r.lines, r.things, r.lines_off, r.waiting, r.price.riding, r.price.lines_at_it, theirs.riding)
    };
    // Two lines are made of it, and one is in the job cost: 180 SF at 6.00, and at 5.00 (they read 1,620.00 and 1,350.00).
    assert_eq!(row(&mut job), (2, 2, 0, 0, Some(1080.0), 1, Some(900.0)));
    // Side by side, over the lines made of a material (the wrap is priced on its line), the estimate has the same two figures.
    let est = view::estimate(&mut job);
    assert_eq!((est.at_generic.value, est.at_supplier[0].1.value), (Some(1080.0), Some(900.0)));
    // Wall 2 priced whole, and carried by its lines: 270 SF.
    priced(&mut job, &two, "House wrap", "$0.50/SF");
    by_its_lines(&mut job, &two);
    assert_eq!(row(&mut job), (2, 2, 0, 0, Some(1620.0), 2, Some(1350.0)));
}

#[test]
fn what_moved_the_job_cost_most_adds_up_to_what_it_moved() {
    let (mut job, _, two) = two_walls();
    let before = job_cost_then(&mut job);
    set_price(&mut job, "Lap siding", None, Some("$7.00/SF"), TRACED).unwrap();
    job.derive();
    let after = job_cost_then(&mut job);
    // 180 SF at a dollar more; wall 2's 90 SF is at its allowance (it read +$270.00).
    assert_eq!(cost(&mut job), Some(3150.0));
    assert_eq!(most_of_it_said(&before, &after).as_deref(), Some("moved most: Lap siding +$180.00"));
    // Wall 2 priced whole, and carried by its lines: 90 x 7.00 + 90 x 0.50 = 675.00 in the place of 1,800.00. 3,150.00 - 1,125.00 = 2,025.00.
    priced(&mut job, &two, "House wrap", "$0.50/SF");
    by_its_lines(&mut job, &two);
    let whole = job_cost_then(&mut job);
    assert_eq!(cost(&mut job), Some(2025.0));
    assert_eq!(most_of_it_said(&after, &whole).as_deref(), Some("moved most: wall 2's allowance -$1,800.00; Lap siding +$630.00; House wrap +$45.00"));
}

#[test]
fn a_bid_on_a_system_is_set_against_what_the_job_cost_has_of_it() {
    // Two runs of duct on one system. 20 LF at $10.00 is $200.00. 10 LF at an allowance of $30.00/LF, $300.00, with a line
    // at $10.00, $100.00, and one with no price: the allowance stands, and is in no system's lines as it is in no division's.
    let mut job = Job::new("Two runs (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let of = ed::segment_type(&mut job, "12 x 8", Kind::Duct, "12 in", Some("8 in"), TRACED).unwrap();
    let air = ed::system(&mut job, "Supply air", "Supply Air").unwrap();
    let mut run = |y: f64, to: f64, lines: &[&str]| {
        let r = ed::runs(&mut job, &level, Kind::Duct, &of, &[[0.0, y], [to, y]], "8 ft", Some(&air), TRACED).unwrap().remove(0);
        for l in lines {
            job.add_line(&r, l, "true_length", Some(Class::Subcontract), false).unwrap();
        }
        priced(&mut job, &r, "Duct", "$10.00/LF");
        r
    };
    run(0.0, 20.0, &["Duct"]);
    let short = run(5.0, 10.0, &["Duct", "Duct wrap"]);
    job.set(&short, "allowance", Some("30"), Status::Assumed, "made-up").unwrap();
    job.derive();
    assert_eq!(cost(&mut job), Some(500.0), "200.00 + 300.00");
    let mut sheet = values(&export::lens_out_for(&mut job, Lens::Subcontractor, None, Some("Supply air")).unwrap());
    sheet.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = "250".into();
    let numbers: Vec<usize> = (1..=sheet.len()).collect();
    // All three lines are asked for: a line at an allowance is work to bid.
    let brought = bids::bring(&mut job, &sheet, &numbers, &[], "Made-up Air", "made up/back.csv").unwrap();
    assert!(!brought.said.iter().any(|s| s.contains("not on their sheet")), "{:?}", brought.said);
    let said = bids::listed(&mut job, None);
    let own = said.lines().find(|l| l.trim_start().starts_with("Estimate")).unwrap();
    // Every line that has a figure, in the price or not (call 462 A9, which takes back the bid's part of call 458): the duct
    // at 200.00 and the one under the allowance at 100.00.
    assert!(own.contains("$300.00") && own.contains("3 lines, 1 not in that figure"), "{said}");
    // The same three lines by cost type: the same figure, and the same line said to be out of it.
    let mut all = values(&export::lens_out_for(&mut job, Lens::Subcontractor, None, None).unwrap());
    all.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = "250".into();
    let numbers: Vec<usize> = (1..=all.len()).collect();
    bids::bring(&mut job, &all, &numbers, &[], "Made-up Air", "made up/all.csv").unwrap();
    let said = bids::listed(&mut job, None);
    let own: Vec<&str> = said.lines().filter(|l| l.trim_start().starts_with("Estimate")).collect();
    assert!(own.len() == 2 && own.iter().all(|l| l.contains("$300.00") && l.contains("3 lines, 1 not in that figure")), "{said}");
}

#[test]
fn the_estimate_as_a_csv_has_a_row_for_every_allowance_in_the_job_cost() {
    // One wall, 180 SF at an allowance of $24.00 and no cost line: $4,320.00. The rows had nothing of it.
    let mut job = Job::new("An allowance alone (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", TRACED).unwrap();
    let wall = ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [20.0, 0.0]], false, Top::Height("9 ft"), TRACED).unwrap().remove(0);
    let rows = |job: &mut Job| -> Vec<Vec<String>> { values(&estimate_out(job, false)).into_iter().filter(|r| r.get(1).is_some_and(|c| c == "Allowance")).collect() };
    assert!(rows(&mut job).is_empty());
    job.set(&wall, "allowance", Some("24"), Status::Assumed, "made-up").unwrap();
    job.derive();
    let had = rows(&mut job);
    assert_eq!(had.len(), 1, "{had:?}");
    assert_eq!((had[0][0].as_str(), had[0][6].as_str(), had[0][8].as_str()), ("wall 1", "4320.00", "carried in the job cost as an allowance"));
    // In the workbook too, since call 480 point 7 (a prior estimate made from it brings its allowances back): one row, its
    // quantity at its rate, which the recap adds up and does not add again.
    let book = estimate_out(&mut job, true);
    let on_sheet: Vec<Vec<String>> = values(&book[..1]).into_iter().filter(|r| r.get(1).is_some_and(|c| c == "Allowance")).collect();
    assert_eq!(on_sheet.len(), 1, "{on_sheet:?}");
    assert_eq!([3, 4, 5, 6].map(|i| on_sheet[0][i].as_str()), ["180", "SF", "24", "4320.00"]);
    let recap = values(&book[1..2]);
    for row in ["Allowances", "Job cost"] {
        assert_eq!(recap.iter().find(|r| r.first().is_some_and(|c| c == row)).map(|r| r[1].as_str()), Some("4320.00"), "{row}");
    }
}
