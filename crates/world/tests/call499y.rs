//! Contract 499Y: what a copy carries. A copy made for a party has everything drawn and counted, and none of the builder's
//! costs, overhead, profit or price, and no other party's prices or bids, unless the builder says so. The figures are
//! worked by hand in demos/copycarries.md; every name and dollar is made up.

use buildos_world::copyback::{compare, copied_from, copy_for, copy_sent, take, Sent, Which};
use buildos_world::editing as ed;
use buildos_world::file::{load, save};
use buildos_world::pricelist::set_price;
use buildos_world::value::Status;
use buildos_world::*;

const K: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };
const BOARD: &str = "Gypsum board";
const SIDING: &str = "Lap siding";
const HANG: &str = "Hang board";
const WRAP: &str = "House wrap";
const ME: &str = "Cedar Yard";

struct House {
    job: Job,
    /// 10 ft by 8 ft, 80 SF. Board made of "Board 1/2 in" at $1.37: $109.60. Siding with 10 % waste, 88 SF at $4.17: $366.96.
    /// Hanging it, 80 SF at 40 SF/hr, 2 hr at the crew's $61.50: $123.00. House wrap, not priced.
    wall: String,
    /// 5 ft by 8 ft, 40 SF under an allowance of $27.50/SF: $1,100.00.
    other: String,
    board: String,
}

/// Job cost 109.60 + 366.96 + 123.00 + 1,100.00 = $1,699.56.
const COST: f64 = 1699.56;

fn set(job: &mut Job, path: &str, field: &str, on: Option<&str>, value: &str, source: &str) {
    job.set_on_line(path, field, on, Some(value), Status::Known, source).unwrap();
    job.derive();
}

fn quote(job: &mut Job, whose: &str, price: &str) {
    set_price(job, "Board 1/2 in", Some(whose), Some(price), ed::Entered { status: Status::Known, source: &format!("{whose}, by phone") }).unwrap();
}

fn bid(job: &mut Job, from: &str, total: f64) -> String {
    let root = "job-0001".to_string();
    let path = job.add(&root, Kind::Bid, &format!("{from}, Division 9")).unwrap();
    let text = format!(r#"{{"from":"{from}","scope":{{"division":9}},"status":"Submitted","total":{{"value":{total},"unit":"$","status":"Known","source":"{from}, their bid"}},"sheet":"bid.csv"}}"#);
    job.put(&path, serde_json::from_str::<Bid>(&text).unwrap()).unwrap();
    path
}

fn house_at(board: &str, siding: &str, crew: &str, allowance: &str, overhead: &str, profit: &str) -> House {
    let mut job = Job::new("Copy carries (not a real job)", "test", "2026-12-26T00:00:00Z");
    let ground = ed::storey(&mut job, "ground", "0 ft", "8 ft", K).unwrap();
    let w6 = ed::wall_type(&mut job, "wall 6 in", "6 in", K).unwrap();
    let wall = ed::walls(&mut job, &ground, &w6, &[[0.0, 0.0], [10.0, 0.0]], false, ed::Top::Height("8 ft"), K).unwrap().remove(0);
    let other = ed::walls(&mut job, &ground, &w6, &[[0.0, 20.0], [5.0, 20.0]], false, ed::Top::Height("8 ft"), K).unwrap().remove(0);
    let stock = job.add_material("Board 1/2 in", "SF").unwrap();
    set(&mut job, &stock, "price", None, board, "the builder's book");
    for (what, class) in [(BOARD, Some(Class::Material)), (SIDING, Some(Class::Material)), (HANG, None), (WRAP, Some(Class::Material))] {
        job.add_line(&wall, what, "face_area", class, false).unwrap();
        job.set_division(&wall, Some(what), Division::Finishes).unwrap();
    }
    job.set_made_of(&wall, Some(BOARD), "Board 1/2 in").unwrap();
    set(&mut job, &wall, "unit_cost", Some(SIDING), siding, "the builder's book");
    set(&mut job, &wall, "waste", Some(SIDING), "10", "the crew");
    set(&mut job, &wall, "order", Some(HANG), "40 SF/hr", "the crew");
    job.set_class(&wall, Some(HANG), Class::Labor).unwrap();
    job.set_crew_rate("9", Some(crew), Status::Known, "the builder's payroll").unwrap();
    set(&mut job, &other, "allowance", None, allowance, "the builder's book");
    let root = "job-0001".to_string();
    set(&mut job, &root, "overhead", None, overhead, "the builder's book");
    set(&mut job, &root, "profit", None, profit, "the builder's book");
    House { job: again(&mut job), wall, other, board: stock }
}

fn house() -> House {
    let mut h = house_at("1.37", "4.17", "61.5", "27.5", "11", "13");
    quote(&mut h.job, "Ridgeback Supply", "1.29");
    quote(&mut h.job, ME, "1.43");
    bid(&mut h.job, "Bay Interiors", 913.25);
    h.job = again(&mut h.job);
    near(cost(&mut h.job), COST);
    h
}

fn again(job: &mut Job) -> Job {
    load(&save(job)).unwrap().0
}

fn sent(job: &mut Job, what: Sent) -> (String, Job) {
    let c = copy_sent(job, ME, what).unwrap();
    let copy = load(&c.text).unwrap().0;
    (c.text, copy)
}

fn cost(job: &mut Job) -> Option<f64> {
    view::estimate(job).job_cost.value
}

#[track_caller]
fn near(a: Option<f64>, b: f64) {
    assert!(a.is_some_and(|a| (a - b).abs() < 0.005), "{a:?}, wanted {b}");
}

#[track_caller]
fn has(text: &str, all: &[&str]) {
    for w in all {
        assert!(text.contains(w), "not said: {w}\n{text}");
    }
}

#[track_caller]
fn never(text: &str, all: &[&str]) {
    for w in all {
        assert!(!text.contains(w), "there, and should not be: {w}");
    }
}

fn attr(text: &str, path: &str, key: &str) -> serde_json::Value {
    let doc: serde_json::Value = serde_json::from_str(text).unwrap();
    doc["data"].as_array().unwrap().iter().find(|d| d["path"] == path).map(|d| d["attributes"][key].clone()).unwrap_or_default()
}

const OTHERS: [&str; 4] = ["Ridgeback", "Bay Interiors", "1.29", "913.25"];
const COSTS: [&str; 5] = ["1.37", "4.17", "61.5", "27.5", "the builder's payroll"];

#[test]
fn an_unpriced_copy_has_the_takeoff_and_the_partys_own_prices_and_no_other_dollar() {
    let mut h = house();
    let was = save(&mut h.job);
    let (text, mut copy) = sent(&mut h.job, Sent::Unpriced);
    assert_eq!(save(&mut h.job), was, "making a copy changes nothing");
    never(&text, &OTHERS);
    never(&text, &COSTS);
    never(&text, &["the builder's book"]);
    has(&text, &["1.43", "Cedar Yard, by phone", "face_area", SIDING, HANG, WRAP, "Board 1/2 in"]);
    // How fast the builder's crew hangs it is the builder's (contract 533E point 2).
    never(&text, &["SF/hr\",\"value\":40", "\"40"]);
    let hang = attr(&text, &h.wall, "pl::cost")["lines"].as_array().unwrap().iter().find(|l| l["description"] == HANG).unwrap().clone();
    assert_eq!(hang["order"]["factor"]["value"], serde_json::Value::Null, "{hang}");
    let root = "job-0001".to_string();
    let marks = attr(&text, &root, "pl::markup");
    for k in ["overhead", "profit"] {
        assert_eq!((&marks[k]["value"], &marks[k]["status"], &marks[k]["source"]), (&serde_json::Value::Null, &"Unknown".into(), &"kept by the builder".into()), "{k}");
    }
    // A takeoff: every line there with its quantity, none with a figure; and it opens and saves as any job does.
    let est = view::estimate(&mut copy);
    assert_eq!((est.lines.len(), est.job_cost.value, est.price.value), (4, None, None));
    let siding = est.lines.iter().find(|l| l.description == SIDING).unwrap();
    near(siding.priced.value, 88.0);
    has(&siding.amount.note, &["kept by the builder"]);
    // What had no price in the job is not said to be kept.
    assert!(est.lines.iter().find(|l| l.description == WRAP).unwrap().amount.note.contains("no price entered"));
    // Hours are there and what an hour costs is not, and the line says who has it.
    has(&est.lines.iter().find(|l| l.description == HANG).unwrap().amount.note, &["kept by the builder"]);
    assert_eq!(save(&mut again(&mut copy)), text);
}

#[test]
fn costs_and_price_go_only_when_said_and_another_partys_never() {
    let mut h = house();
    let (text, mut copy) = sent(&mut h.job, Sent::Costs);
    never(&text, &OTHERS);
    has(&text, &COSTS);
    near(cost(&mut copy), COST);
    let root = "job-0001".to_string();
    // 1,699.56 x 1.11 x 1.13 = 2,131.76: the costs go with the overhead, the profit and the price (contract 533E point 1).
    assert_eq!(attr(&text, &root, "pl::markup")["overhead"]["value"], 11.0);
    near(view::estimate(&mut copy).price.value, 2131.76);
    let (text, mut copy) = sent(&mut h.job, Sent::Price);
    never(&text, &OTHERS);
    // The allowance the price sent names is in the copy as the builder sent it (contract 544T point 8); no other cost is.
    never(&text, &["1.37", "4.17", "61.5", "the builder's payroll", "the builder's book"]);
    let rate = attr(&text, &h.other, "pl::allowance")["rate"].clone();
    assert_eq!((&rate["value"], &rate["source"]), (&serde_json::json!(27.5), &"sent by the builder".into()));
    // The same price, as it was sent, and nothing it is made of.
    assert_eq!(attr(&text, &root, "pl::markup")["overhead"]["value"], serde_json::Value::Null);
    near(view::estimate(&mut copy).price.value, 2131.76);
}

#[test]
fn a_price_the_builder_took_from_another_yard_is_that_yards_and_stays_whatever_is_sent() {
    let mut h = house();
    // Call 108: the job had no price and takes Ridgeback's, so the builder's cost is Ridgeback's price.
    let was = h.job.add_material("Trim board", "LF").unwrap();
    set_price(&mut h.job, "Trim board", Some("Ridgeback Supply"), Some("3.19"), K).unwrap();
    for what in [Sent::Unpriced, Sent::Costs, Sent::Price] {
        let (text, _) = sent(&mut h.job, what);
        never(&text, &["3.19", "Ridgeback"]);
        assert_eq!(attr(&text, &was, "pl::supply")["price"]["source"], "kept by the builder");
    }
}

#[test]
fn the_partys_own_bid_goes_and_an_earlier_estimate_does_not() {
    let mut h = house();
    let mine = bid(&mut h.job, "cedar yard", 455.75);
    let rows: Vec<Vec<String>> = [["Description", "Amount"], ["Old framing", "8117.33"]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
    tables::prior_in(&mut h.job, "the 2024 estimate", &rows, None, K).unwrap();
    for what in [Sent::Unpriced, Sent::Price] {
        let (text, mut copy) = sent(&mut h.job, what);
        never(&text, &["8117.33", "Old framing", "the 2024 estimate", "913.25"]);
        has(&text, &["455.75"]);
        assert!(copy.find(&mine).is_some());
        assert!(compare(&mut h.job, &mut copy).unwrap().changes.is_empty());
    }
}

#[test]
fn the_marks_say_nothing_of_a_price_kept() {
    // Two jobs alike but for their dollars and another yard's: what a copy says of how the job was is the same for both.
    let marks = |h: &mut House| copied_from(&sent(&mut h.job, Sent::Unpriced).1).unwrap().unwrap().as_it_was;
    let (mut a, mut b) = (house_at("1.37", "4.17", "61.5", "27.5", "11", "13"), house_at("2.5", "6", "48", "30", "8", "9"));
    quote(&mut a.job, "Ridgeback Supply", "1.29");
    bid(&mut a.job, "Bay Interiors", 913.25);
    assert_eq!(marks(&mut a), marks(&mut b));
}

#[test]
fn what_is_said_of_what_went() {
    let mut h = house();
    let said = |h: &mut House, what| copy_sent(&mut h.job, ME, what).unwrap().said.join("\n");
    // Two walls, four lines.
    let text = said(&mut h, Sent::Unpriced);
    has(&text, &["2 things and 4 lines", "1 price of Cedar Yard's", "no hours, no costs, no markup, no other party's prices", "--with costs"]);
    assert!(text.lines().count() <= 3, "{text}");
    let text = said(&mut h, Sent::Costs);
    has(&text, &["unit costs and labor rates, hours, overhead, profit and the price, $2,131.76", "no other party's prices"]);
    never(&text, &["no costs", "no markup"]);
    let text = said(&mut h, Sent::Price);
    has(&text, &["the price, $2,131.76, and each part's price", "no hours, no costs, no markup, no other party's prices"]);
    never(&text, &["Ridgeback", "Bay"]);
}

#[test]
fn an_untouched_copy_changes_nothing_whatever_it_carried() {
    let mut h = house();
    let was = save(&mut h.job);
    for what in [Sent::Unpriced, Sent::Costs, Sent::Price] {
        let (_, mut copy) = sent(&mut h.job, what);
        let list = compare(&mut h.job, &mut copy).unwrap();
        assert!(list.changes.is_empty(), "{:?}", list.lines());
        near(list.job_cost_all.0, COST);
        assert!(take(&mut h.job, &mut copy, &Which::All).unwrap().taken.is_empty());
        assert_eq!(save(&mut h.job), was);
    }
}

#[test]
fn what_the_party_changed_comes_back_and_every_kept_figure_stands() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    set(&mut copy, &h.wall, "waste", Some(SIDING), "15", "the yard");
    set(&mut copy, &h.wall, "order", Some(HANG), "50 SF/hr", "the yard");
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    // How fast the builder's own crew goes was never sent, and is not written over without his word (contract 533E point 2).
    assert_eq!(done.left.len(), 1, "{:?}", done.lines());
    has(&done.lines().join("\n"), &["Hang board, production rate: 40 SF/hr; in the copy 50 SF/hr: left for you: the job's own figure stands"]);
    let hang = attr(&save(&mut h.job), &h.wall, "pl::cost")["lines"].as_array().unwrap().iter().find(|l| l["description"] == HANG).unwrap().clone();
    assert_eq!(hang["order"]["factor"]["value"], 40.0);
    let text = save(&mut h.job);
    has(&text, &["1.37", "4.17", "61.5", "27.5", "1.29", "1.43", "913.25", "Ridgeback Supply, by phone"]);
    never(&text, &["kept by the builder", "another party"]);
    let siding = attr(&text, &h.wall, "pl::cost")["lines"].as_array().unwrap().iter().find(|l| l["description"] == SIDING).unwrap().clone();
    assert_eq!((&siding["unit_cost"]["value"], &siding["unit_cost"]["source"], &siding["waste"]["value"]), (&4.17.into(), &"the builder's book".into(), &15.0.into()));
}

#[test]
fn a_whole_line_come_back_keeps_the_builders_price_on_it() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    // Another formula with a value it did not have: the line is taken whole.
    copy.set_formula(&h.wall, Some(SIDING), "face_area * sides", &[("sides".into(), "2".into())], Status::Known, "the yard").unwrap();
    let list = compare(&mut h.job, &mut copy).unwrap().lines().join("\n");
    never(&list, &["unit cost", "kept by the builder"]);
    has(&list, &["lines: 0 added, 0 removed, 1 changed, 0 both changed"]);
    assert!(take(&mut h.job, &mut copy, &Which::All).unwrap().left.is_empty());
    // 80 x 2 x 1.1 = 176 SF at $4.17 = $733.92, where it was $366.96.
    near(cost(&mut h.job), COST - 366.96 + 733.92);
    let text = save(&mut h.job);
    never(&text, &["kept by the builder", "the builder's book, taken from"]);
}

#[test]
fn a_price_typed_on_a_material_is_the_yards_quote_and_the_builders_stands() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    set_price(&mut copy, "Board 1/2 in", None, Some("1.55"), ed::Entered { status: Status::Known, source: "our list" }).unwrap();
    let list = compare(&mut h.job, &mut copy).unwrap();
    let text = list.lines().join("\n");
    assert_eq!(list.changes.len(), 1, "{text}");
    has(&text, &["priced    Board 1/2 in", "Cedar Yard's price: $1.43/SF; in the copy $1.55/SF", "by Cedar Yard: our list", "0 changed, 0 both changed, 1 priced"]);
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert_eq!((done.taken.len(), done.left.len()), (1, 0), "{:?}", done.lines());
    let supply = attr(&save(&mut h.job), &h.board, "pl::supply");
    assert_eq!((&supply["price"]["value"], &supply["price"]["source"], &supply["quotes"][ME]["value"], &supply["quotes"]["Ridgeback Supply"]["value"]), (&1.37.into(), &"the builder's book".into(), &1.55.into(), &1.29.into()));
    assert_eq!(supply["quotes"][ME]["source"], "our list, taken from the copy (Cedar Yard)");
    near(cost(&mut h.job), COST);
    assert!(compare(&mut h.job, &mut copy).unwrap().changes.is_empty(), "taken once");
    // Priced again in the same copy, under its own name this time: the copy's quote takes the place of its earlier one.
    set_price(&mut copy, "Board 1/2 in", Some(ME), Some("1.51"), K).unwrap();
    assert!(take(&mut h.job, &mut copy, &Which::All).unwrap().left.is_empty());
    assert_eq!(attr(&save(&mut h.job), &h.board, "pl::supply")["quotes"][ME]["value"], 1.51);
}

#[test]
fn where_the_job_changed_the_yards_quote_since_neither_is_picked() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    quote(&mut copy, ME, "1.55");
    quote(&mut h.job, ME, "1.49");
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert_eq!((done.taken.len(), done.left.len()), (0, 1), "{:?}", done.lines());
    has(&done.lines().join("\n"), &["both changed", "--use-copy"]);
}

#[test]
fn a_material_with_no_price_in_the_job_takes_the_yards() {
    let mut h = house();
    h.job.add_material("Wrap roll", "SF").unwrap();
    h.job.set_made_of(&h.wall, Some(WRAP), "Wrap roll").unwrap();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    set_price(&mut copy, "Wrap roll", None, Some("0.25"), ed::Entered { status: Status::Known, source: "our list" }).unwrap();
    has(&compare(&mut h.job, &mut copy).unwrap().lines().join("\n"), &["priced    Wrap roll", "Cedar Yard's price: none; in the copy $0.25/SF"]);
    let text = take(&mut h.job, &mut copy, &Which::All).unwrap().lines().join("\n");
    has(&text, &["the job had no price for it and takes Cedar Yard's"]);
    // 80 SF at $0.25 = $20.
    near(cost(&mut h.job), COST + 20.0);
}

#[test]
fn a_price_typed_on_a_line_never_goes_over_the_builders_without_his_word() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    set(&mut copy, &h.wall, "unit_cost", Some(SIDING), "5.25", "our list");
    set(&mut copy, &h.wall, "waste", Some(SIDING), "15", "the yard");
    set(&mut copy, &h.wall, "unit_cost", Some(WRAP), "0.25", "our list");
    set(&mut copy, &h.wall, "unit_cost", Some(HANG), "70", "our list");
    let list = compare(&mut h.job, &mut copy).unwrap();
    let text = list.lines().join("\n");
    has(&text, &[
        "line Lap siding, unit cost: $4.17/SF; in the copy $5.25/SF",
        "line Lap siding, waste: 10 %; in the copy 15 %",
        "line House wrap, unit cost: not priced; in the copy $0.25/SF",
        "line Hang board, unit cost: the crew's $61.50/hr; in the copy $70.00/hr",
        "the job's own price stands",
        "by Cedar Yard: our list",
        "3 priced",
    ]);
    // Taken: the waste, 80 x 1.15 = 92 SF at $4.17 = $383.64; and the wrap the job had no price for, $20.00.
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    let after = COST - 366.96 + 383.64 + 20.0;
    near(cost(&mut h.job), after);
    near(list.job_cost_all.0, after);
    assert_eq!((done.taken.len(), done.left.len()), (2, 2), "{:?}", done.lines());
    let row = format!("{}: {SIDING}, unit cost", h.wall);
    has(&done.lines().join("\n"), &["the job's own price stands", &format!("--use-copy \"{row}\"")]);
    // Named, it is still left; by the builder's word it is taken: 92 SF at $5.25 = $483.00.
    assert!(take(&mut h.job, &mut copy, &Which::Only(vec![row.clone()])).unwrap().taken.is_empty());
    take(&mut h.job, &mut copy, &Which::TheCopys(row)).unwrap();
    near(cost(&mut h.job), after - 383.64 + 483.0);
    assert_eq!(compare(&mut h.job, &mut copy).unwrap().changes.len(), 1, "only the hours are left to settle");
}

#[test]
fn a_markup_or_an_allowance_typed_over_a_kept_one_is_left() {
    let mut h = house();
    let was = save(&mut h.job);
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    let root = "job-0001".to_string();
    set(&mut copy, &root, "overhead", None, "20", "a guess");
    set(&mut copy, &h.other, "allowance", None, "35", "a guess");
    let text = take(&mut h.job, &mut copy, &Which::All).unwrap().lines().join("\n");
    has(&text, &["11 %; in the copy 20 %", "the job's own figure stands", "the job's own price stands"]);
    assert_eq!(save(&mut h.job), was);
}

#[test]
fn a_thing_added_in_an_unpriced_copy_comes_in_not_priced_and_is_not_said_to_be_kept() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    ed::copy_by(&mut copy, &h.wall, 0.0, 5.0, K).unwrap();
    let list = compare(&mut h.job, &mut copy).unwrap();
    let text = list.lines().join("\n");
    // Its board is the job's material and is priced by it, 80 SF at $1.37; its siding has no price of its own.
    has(&text, &["Gypsum board: 80 SF, $109.60", "Lap siding: 88 SF, not priced", "1 added"]);
    take(&mut h.job, &mut copy, &Which::All).unwrap();
    let text = save(&mut h.job);
    never(&text, &["kept by the builder"]);
    // Its board $109.60. Its hours were $123.00 while the builder's rate went with the copy; it has none now, and is not priced.
    near(cost(&mut h.job), COST + 109.60);
    let doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    let rates: Vec<serde_json::Value> = doc["data"].as_array().unwrap().iter().filter_map(|d| d["attributes"]["pl::cost"]["lines"].as_array()).flatten().filter(|l| l["description"] == HANG).map(|l| l["order"]["factor"]["value"].clone()).collect();
    assert_eq!(rates, [40.0.into(), serde_json::Value::Null]);
}

#[test]
fn a_material_removed_in_the_copy_is_removed_and_not_said_to_be_changed_in_the_job() {
    let mut h = house();
    let loose = h.job.add_material("Old stock", "SF").unwrap();
    set_price(&mut h.job, "Old stock", None, Some("9.99"), K).unwrap();
    set_price(&mut h.job, "Old stock", Some("Ridgeback Supply"), Some("8.88"), K).unwrap();
    for what in [Sent::Unpriced, Sent::Costs] {
        let (_, mut copy) = sent(&mut h.job, what);
        ed::remove(&mut copy, &loose).unwrap();
        let text = compare(&mut h.job, &mut copy).unwrap().lines().join("\n");
        has(&text, &["removed   Old stock", "0 added, 1 removed, 0 changed, 0 both changed"]);
    }
}

#[test]
fn another_yards_price_typed_in_the_copy_does_not_go_over_the_one_the_job_holds() {
    let mut h = house();
    let (_, mut copy) = sent(&mut h.job, Sent::Unpriced);
    quote(&mut copy, "Ridgeback Supply", "0.99");
    take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert_eq!(attr(&save(&mut h.job), &h.board, "pl::supply")["quotes"]["Ridgeback Supply"]["value"], 1.29);
}

#[test]
fn a_source_that_names_another_party_goes_without_the_name_and_comes_back_with_it() {
    let mut h = house();
    set(&mut h.job, &h.wall, "waste", Some(SIDING), "12", "Ridgeback Supply says so");
    let (text, mut copy) = sent(&mut h.job, Sent::Price);
    never(&text, &["Ridgeback"]);
    copy.set_formula(&h.wall, Some(SIDING), "face_area * sides", &[("sides".into(), "2".into())], Status::Known, "the yard").unwrap();
    take(&mut h.job, &mut copy, &Which::All).unwrap();
    has(&save(&mut h.job), &["\"Ridgeback Supply says so\""]);
}

#[test]
fn an_old_copy_with_everything_in_it_is_compared_and_taken_as_it_was() {
    let mut h = house();
    let mut copy = load(&copy_for(&mut h.job, ME).unwrap()).unwrap().0;
    near(cost(&mut copy), COST);
    set(&mut copy, &h.wall, "unit_cost", Some(SIDING), "5", "our list");
    set_price(&mut copy, "Board 1/2 in", None, Some("1.55"), K).unwrap();
    let list = compare(&mut h.job, &mut copy).unwrap();
    assert_eq!((list.changes.len(), list.count(copyback::Word::Changed)), (2, 2), "{:?}", list.lines());
    assert!(take(&mut h.job, &mut copy, &Which::All).unwrap().left.is_empty());
    // 88 x 5 = 440.00 and 80 x 1.55 = 124.00.
    near(cost(&mut h.job), COST - 366.96 + 440.0 - 109.60 + 124.0);
}

#[test]
fn a_copy_for_nobody_is_refused() {
    let mut h = house();
    assert!(copy_sent(&mut h.job, "  ", Sent::Unpriced).is_err());
}
