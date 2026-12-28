//! Call 538 (contract 538G): an awarded bid is in the price. The figures are worked by hand in `demos/awardcarried.md`; the
//! house is the made-up one, and every name and price is made up.

use buildos_world::components::{Allowance, Bid, BidStatus, Carry};
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::view::{self, Estimate};
use buildos_world::{bids, file, sample, Class, Division, Job, Kind, Val};

/// The sample priced in all sixteen divisions, built once for this file.
fn house() -> Job {
    static SAVED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    file::load(SAVED.get_or_init(|| file::save(&mut sample::house_priced()))).unwrap().0
}

fn cents(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

fn cost(est: &Estimate) -> f64 {
    est.job_cost.value.unwrap()
}

fn price(est: &Estimate) -> f64 {
    est.price.value.unwrap()
}

/// The plumbing request filled in: one Total, or every row at twice our figure but the water heater.
fn bid(job: &mut Job, from: &str, lump: bool) -> String {
    let est = view::estimate(job);
    let mut rows = export::values(&export::lens_out_for(job, Lens::Subcontractor, None, Some("Plumbing")).unwrap());
    if lump {
        rows.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = "18500".into();
    } else {
        let head = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap();
        for r in rows[head + 1..].iter_mut().take_while(|r| !r.is_empty()).filter(|r| r[1] != "water heater") {
            let ours = est.lines.iter().find(|l| l.element == r[1] && l.description == r[2]).unwrap().amount.value.unwrap();
            r[8] = format!("{:.2}", 2.0 * ours);
        }
    }
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    bids::bring(job, &rows, &numbers, &[], from, "made up/back.csv").unwrap().path
}

fn award(job: &mut Job, path: &str, carried: bool) -> Result<String, String> {
    bids::decide_carried(job, path, BidStatus::Awarded, Status::Known, "signed", carried).map(|s| s.join("\n"))
}

fn reopened(job: &mut Job) -> Job {
    file::load(&file::save(job)).unwrap().0
}

#[test]
fn a_lump_sum_stands_in_the_price_for_the_lines_it_covers() {
    let mut job = house();
    let was = view::estimate(&mut job);
    let path = bid(&mut job, "Test Pipe Co", true);
    award(&mut job, &path, true).unwrap();
    let is = view::estimate(&mut job);
    assert_eq!((cost(&was), price(&was)), (394_705.37, 468_909.98));
    assert_eq!((cost(&is), is.overhead.value, is.profit.value, price(&is)), (403_751.43, Some(40_375.14), Some(35_530.13), 479_656.70));
    let mechanical = |e: &Estimate| e.divisions.iter().find(|d| d.division == Division::Mechanical).unwrap().total.value.unwrap();
    assert_eq!((mechanical(&was), mechanical(&is)), (27_031.74, 36_077.80));
    // One Subcontract amount, as sure as the award; our own lines still there, each with its figure, in no total.
    let its: Vec<_> = is.lines.iter().filter(|l| l.kind == Kind::Bid).collect();
    assert_eq!(its.len(), 1);
    assert_eq!((its[0].class, its[0].division, its[0].amount.value, its[0].amount.status), (Some(Class::Subcontract), Some(Division::Mechanical), Some(18_500.0), Status::Known));
    let covered: Vec<_> = is.lines.iter().filter(|l| l.under_bid).collect();
    assert_eq!((covered.len(), cents(covered.iter().filter_map(|l| l.amount.value).sum())), (96, 9_453.94));
    assert!(covered.iter().all(|l| !l.counts() && l.under_allowance_said().is_some()));
    assert_eq!(is.lines.len(), was.lines.len() + 1);
    // The price is Assumed while any part of it is.
    assert_eq!(is.price.status, Status::Assumed);
    assert_eq!(is.awards.len(), 1);
    assert_eq!(is.awards[0].said(), "Test Pipe Co, system Plumbing: awarded, in the price: $18,500.00; our estimate ~$9,453.94");
    // Awarded on a word, the amount is Assumed.
    bids::decide_carried(&mut job, &path, BidStatus::Awarded, Status::Assumed, "by phone", true).unwrap();
    assert_eq!(view::estimate(&mut job).lines.iter().find(|l| l.kind == Kind::Bid).unwrap().amount.status, Status::Assumed);
    // Every bid is still set against the whole of our own work.
    assert!(bids::listed(&mut job, None).contains("~$9,453.94"));
}

#[test]
fn awarded_beside_moves_no_figure_and_is_said() {
    let mut job = house();
    let was = view::estimate(&mut job);
    let path = bid(&mut job, "Test Pipe Co", true);
    let said = award(&mut job, &path, false).unwrap();
    let want = "awarded, not in the price: $18,500.00 against our ~$9,453.94";
    assert!(said.contains(want), "{said}");
    let is = view::estimate(&mut job);
    assert_eq!((cost(&is), price(&is), is.lines.len()), (cost(&was), price(&was), was.lines.len()));
    assert!(is.awards[0].said().contains(want), "{}", is.awards[0].said());
    assert!(!file::save(&mut job).contains("\"carried\""));
    let pm = export::values(&export::lens_out_for(&mut job, Lens::Pm, None, None).unwrap());
    assert!(pm.iter().flatten().any(|c| c.contains(want)));
    // The same bid carried after all, and beside again.
    award(&mut job, &path, true).unwrap();
    assert_eq!(price(&view::estimate(&mut job)), 479_656.70);
    award(&mut job, &path, false).unwrap();
    assert_eq!(price(&view::estimate(&mut job)), price(&was));
}

#[test]
fn a_row_the_bid_left_out_keeps_our_figure_and_is_named() {
    let mut job = house();
    let path = bid(&mut job, "Row Pipe Co", false);
    let said = award(&mut job, &path, true).unwrap();
    let is = view::estimate(&mut job);
    // 2 x (9,453.94 - 2,100.00) in, 7,353.94 of ours out.
    assert_eq!(cost(&is), 402_059.31);
    let heater = is.lines.iter().find(|l| l.element == "water heater" && l.description == "Set and connected").unwrap();
    assert!(heater.counts() && heater.amount.value == Some(2_100.0));
    for text in [said, is.awards[0].said()] {
        assert!(text.contains("ours in the price, not in the bid: water heater: Set and connected"), "{text}");
    }
}

#[test]
fn declined_or_sent_again_our_figures_are_back() {
    let mut job = house();
    let path = bid(&mut job, "Test Pipe Co", true);
    let was = format!("{:?}", view::estimate(&mut job));
    award(&mut job, &path, true).unwrap();
    let said = bids::decide(&mut job, &path, BidStatus::Declined, Status::Known, "by phone").unwrap().join("\n");
    assert!(said.contains("the price was ~$479,656.70 and is ~$468,909.98"), "{said}");
    assert_eq!(format!("{:?}", view::estimate(&mut job)), was);
    award(&mut job, &path, true).unwrap();
    assert_eq!(bid(&mut job, "Test Pipe Co", true), path);
    assert_eq!(format!("{:?}", view::estimate(&mut job)), was);
}

#[test]
fn a_piece_of_work_has_one_award() {
    let mut job = house();
    let first = bid(&mut job, "Test Pipe Co", true);
    let second = bid(&mut job, "Second Pipe Co", true);
    award(&mut job, &first, true).unwrap();
    let before = file::save(&mut job);
    for carried in [true, false] {
        let why = award(&mut job, &second, carried).unwrap_err();
        assert!(why.contains(&format!("Test Pipe Co ({first})")) && why.contains("decline it first"), "{why}");
    }
    assert_eq!(file::save(&mut job), before);
    bids::decide(&mut job, &first, BidStatus::Declined, Status::Known, "by phone").unwrap();
    award(&mut job, &second, true).unwrap();
    assert_eq!(price(&view::estimate(&mut job)), 479_656.70);
}

#[test]
fn a_saved_award_opens_at_the_price_it_had() {
    let mut job = house();
    let path = bid(&mut job, "Test Pipe Co", true);
    award(&mut job, &path, true).unwrap();
    let mut back = reopened(&mut job);
    assert_eq!(price(&view::estimate(&mut back)), 479_656.70);
    assert_eq!(file::save(&mut back), file::save(&mut job));
    // One saved before this has no `carried`: the price it had, and the award said.
    let e = job.find(&path).unwrap();
    let mut old = job.world.get::<Bid>(e).unwrap().clone();
    old.carried = false;
    job.put(&path, old.clone()).unwrap();
    let mut back = reopened(&mut job);
    let est = view::estimate(&mut back);
    assert_eq!(price(&est), 468_909.98);
    assert!(est.awards[0].said().contains("awarded, not in the price"));
    // Only an awarded bid with a figure is carried.
    for change in [|b: &mut Bid| { b.status = BidStatus::Declined }, |b: &mut Bid| { b.total = None; b.whole = false; b.lump = false }] {
        let mut bad = Bid { carried: true, ..old.clone() };
        change(&mut bad);
        job.put(&path, bad).unwrap();
        assert!(file::load(&file::save(&mut job)).map(|_| ()).unwrap_err().contains("in the price"));
    }
}

/// An allowance that stands on a thing whose lines the bid covers is not in the price beside it.
#[test]
fn an_allowance_on_a_thing_the_bid_covers_is_not_counted_with_it() {
    let mut job = house();
    let on = view::estimate(&mut job).lines.iter().find(|l| l.element == "water heater").unwrap().path.clone();
    job.put(&on, Allowance { rate: Val::assumed(3_000.0, "$/EA", "made up"), carry: Carry::Allowance }).unwrap();
    job.derive();
    let was = view::estimate(&mut job);
    assert_eq!(cost(&was), cents(394_705.37 - 2_100.0 + 3_000.0));
    let path = bid(&mut job, "Test Pipe Co", true);
    award(&mut job, &path, true).unwrap();
    let is = view::estimate(&mut job);
    assert_eq!(cost(&is), 403_751.43);
    assert!(is.allowance_on.is_empty() && is.allowances_out.iter().any(|o| o.0 == on && o.2.contains("an awarded bid carries")), "{:?}", is.allowances_out);
}

/// The workbook adds to the program's price: its Recap's figures are the estimate's, the bid's row among the lines.
#[test]
fn the_workbook_and_the_lists_have_the_bid_once() {
    let mut job = house();
    let path = bid(&mut job, "Test Pipe Co", true);
    award(&mut job, &path, true).unwrap();
    let rows = export::values(&export::estimate_out(&mut job, false));
    let head = rows.iter().position(|r| r.first().is_some_and(|c| c == "Element")).unwrap();
    let sum: f64 = rows[head + 1..].iter().filter_map(|r| r.get(6)?.parse::<f64>().ok()).sum();
    assert_eq!(cents(sum), 403_751.43);
    // What goes out to a yard or for another bid holds no row of the bid.
    for lens in [Lens::Supplier, Lens::Subcontractor] {
        let out = export::values(&export::lens_out_for(&mut job, lens, None, None).unwrap());
        assert!(!out.iter().flatten().any(|c| c.contains("Awarded bid") || c.contains("Test Pipe Co")));
    }
}
