//! Call 541, the lead's, where two mends meet: an awarded bid carried in the price (call 538, contract 538G) on a room whose
//! allowance stands in for the lines of its own size alone (call 539, contract 538H). The house is the made-up assembled one
//! and every dollar is made up. By hand: the kitchen at $8.00/SF is priced $420,693.32 (demos/allowancefor.md) and by its
//! lines $422,152.46; overhead is 10 % and profit 8 %, each rounded to the cent, so a dollar of cost is $1.188 of price.

use buildos_world::components::BidStatus;
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::view::{self, Estimate, SheetLine};
use buildos_world::{bids, file, sample, Job};

const KITCHEN: &str = "room-0040";

fn kitchen_at_8() -> Job {
    static MADE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let made = MADE.get_or_init(|| file::save(&mut sample::house_assembled()));
    let (mut job, _) = file::load(made).unwrap();
    job.set(KITCHEN, "allowance", Some("8"), Status::Known, "made-up").unwrap();
    job.derive();
    job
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

/// The request for one division with one row of the kitchen filled in, brought back as a bid and awarded in the price.
fn awarded_on(job: &mut Job, line: &SheetLine, amount: f64) {
    let division = line.division.expect("the line has a division").number().to_string();
    let mut rows = export::values(&export::lens_out_for(job, Lens::Subcontractor, Some(&division), None).unwrap());
    let head = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap();
    let row = rows[head + 1..].iter_mut().find(|r| r.len() > 8 && r[1] == line.element && r[2] == line.description).expect("the line is a row of its division's request");
    row[8] = format!("{amount:.2}");
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    let path = bids::bring(job, &rows, &numbers, &[], "Test Trade Co", "made up/back.csv").unwrap().path;
    bids::decide_carried(job, &path, BidStatus::Awarded, Status::Known, "signed", true).unwrap();
}

fn kitchen(est: &Estimate) -> Vec<&SheetLine> {
    est.lines.iter().filter(|l| l.path == KITCHEN && !l.off).collect()
}

fn stands(job: &mut Job) -> bool {
    view::pricing(job).elements.iter().find(|e| e.path == KITCHEN).unwrap().allowance_stands()
}

#[test]
fn a_bid_on_the_cabinets_leaves_the_floors_allowance_standing() {
    let mut job = kitchen_at_8();
    let was = view::estimate(&mut job);
    assert_eq!(price(&was), 420_693.32);
    let cabinets = kitchen(&was).into_iter().find(|l| l.description == "Cabinets").unwrap().clone();
    assert_eq!((cabinets.amount.value, cabinets.for_allowance, cabinets.counts()), (Some(14_800.0), false, true));
    awarded_on(&mut job, &cabinets, 20_000.0);
    let is = view::estimate(&mut job);
    // The rate still stands in for the floor, the base and the ceiling: not one of those lines counts, and none is under the bid.
    assert!(stands(&mut job), "a bid on a line of its own quantity took the room's allowance out");
    let of_its_size: Vec<&SheetLine> = kitchen(&is).into_iter().filter(|l| l.for_allowance).collect();
    assert!(!of_its_size.is_empty() && of_its_size.iter().all(|l| l.under_allowance && !l.under_bid && !l.counts()));
    // The cabinets are the bid's now: our $14,800.00 is in no total and their $20,000.00 is.
    let ours = kitchen(&is).into_iter().find(|l| l.description == "Cabinets").unwrap();
    assert!(ours.under_bid && !ours.counts());
    // The job cost moves by 20,000.00 - 14,800.00 = 5,200.00, and the price by that with 10 % and 8 % on it: 6,177.60.
    assert_eq!(cents(cost(&is) - cost(&was)), 5_200.0);
    assert!((price(&is) - price(&was) - 6_177.60).abs() < 0.011, "{} to {}", price(&was), price(&is));
    // The countertops and the appliances are in the price as they were.
    for what in ["Countertops", "Kitchen appliances"] {
        assert!(kitchen(&is).into_iter().find(|l| l.description == what).unwrap().counts(), "{what}");
    }
}

#[test]
fn a_bid_on_a_line_the_allowance_stands_in_for_takes_the_allowance_out_and_says_so() {
    let mut job = kitchen_at_8();
    let was = view::estimate(&mut job);
    // The dearest priced line of the kitchen's own size: its floor.
    let floor = kitchen(&was).into_iter().filter(|l| l.for_allowance && l.class.is_some() && l.amount.value.is_some()).max_by(|a, b| a.amount.value.partial_cmp(&b.amount.value).unwrap()).unwrap().clone();
    let ours = floor.amount.value.unwrap();
    let others: f64 = kitchen(&was).into_iter().filter(|l| l.for_allowance && l.class.is_some() && l.description != floor.description).filter_map(|l| l.amount.value).sum();
    awarded_on(&mut job, &floor, cents(2.0 * ours));
    let is = view::estimate(&mut job);
    assert!(!stands(&mut job), "the allowance stands beside a bid on a line it stands in for");
    // Its other lines of its own size count now at their own figures, the floor is the bid's, the cabinets are as they were.
    let its = kitchen(&is);
    assert!(its.iter().filter(|l| l.for_allowance && l.description != floor.description && l.class.is_some() && l.amount.value.is_some()).all(|l| l.counts() && !l.under_allowance));
    assert!(its.iter().find(|l| l.description == floor.description).is_some_and(|l| l.under_bid && !l.counts()));
    assert!(its.iter().find(|l| l.description == "Cabinets").is_some_and(|l| l.counts()));
    // The job cost: the allowance (8.00 x 156.8164 = 1,254.53) out, the other lines of its size and the bid in.
    assert_eq!(cents(cost(&is) - cost(&was)), cents(-1_254.53 + others + 2.0 * ours));
    // And it is said on the room's row.
    let said: Vec<&str> = is.allowances_out.iter().filter(|a| a.0 == KITCHEN).map(|a| a.2.as_str()).collect();
    assert!(said.len() == 1 && said[0].contains("kitchen's allowance of $1,254.53 is in no total: an awarded bid carries 1 of its 13 lines, and the other 12 are in the price at their own figures; 4 lines of their own quantity, ~$28,496.00, are in the price as well"), "{said:?}");
}
