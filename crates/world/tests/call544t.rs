//! Contract 544T: a copy taken back with many out at once. The figures are worked by hand in demos/takenback.md; every
//! name and dollar is made up.

use buildos_world::copyback::{compare, copied_from, copy_sent, take, Sent, Taken, Which};
use buildos_world::editing as ed;
use buildos_world::file::{load, save};
use buildos_world::value::Status;
use buildos_world::*;

const PLAN: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };
const SUB: ed::Entered = ed::Entered { status: Status::Known, source: "walked, Sam Ortiz, HVAC, 2026-12-28" };
const PM: ed::Entered = ed::Entered { status: Status::Known, source: "site, Dana Pruitt, Project manager, 2026-12-28" };
const DUCT: &str = "Ductwork, installed";

/// The house of demos/takenback.md: 24 ft by 12 ft, a partition at 13 and a wet wall that ends on it, three ducts at $18/LF and
/// a kitchen on an allowance of $9.25/SF. Job cost 198 + 180 + 144 + 1,329.69 = $1,851.69.
struct House {
    job: Job,
    partition: String,
    wet: String,
    ducts: Vec<String>,
    kitchen: String,
}

fn set(job: &mut Job, path: &str, field: &str, on: Option<&str>, value: &str, source: &str) {
    job.set_on_line(path, field, on, Some(value), Status::Known, source).unwrap();
    job.derive();
}

fn again(job: &mut Job) -> Job {
    load(&save(job)).unwrap().0
}

fn house() -> House {
    let mut job = Job::new("Taken back (not a real job)", "test", "2026-12-27T00:00:00Z");
    let ground = ed::storey(&mut job, "ground", "0 ft", "8 ft", PLAN).unwrap();
    let w6 = ed::wall_type(&mut job, "w6", "6 in", PLAN).unwrap();
    let duct = ed::segment_type(&mut job, "duct 6 in round", Kind::Duct, "6 in", None, PLAN).unwrap();
    let air = ed::system(&mut job, "supply air", "Supply Air").unwrap();
    let top = || ed::Top::Height("8 ft");
    ed::walls(&mut job, &ground, &w6, &[[0.0, 0.0], [24.0, 0.0], [24.0, 12.0], [0.0, 12.0]], true, top(), PLAN).unwrap();
    let partition = ed::walls(&mut job, &ground, &w6, &[[13.0, 0.0], [13.0, 12.0]], false, top(), PLAN).unwrap().remove(0);
    let wet = ed::walls(&mut job, &ground, &w6, &[[13.0, 6.0], [24.0, 6.0]], false, top(), PLAN).unwrap().remove(0);
    let mut ducts = Vec::new();
    for (a, b) in [([2.0, 2.0], [13.0, 2.0]), ([2.0, 4.0], [12.0, 4.0]), ([2.0, 9.0], [10.0, 9.0])] {
        let d = ed::runs(&mut job, &ground, Kind::Duct, &duct, &[a, b], "7 ft", Some(&air), PLAN).unwrap().remove(0);
        job.add_line(&d, DUCT, "true_length", Some(Class::Subcontract), false).unwrap();
        set(&mut job, &d, "unit_cost", Some(DUCT), "18", "my price");
        ducts.push(d);
    }
    let kitchen = ed::room(&mut job, &ground, "kitchen", [6.0, 6.0], PLAN).unwrap();
    set(&mut job, &kitchen, "allowance", None, "9.25", "owner contract");
    set(&mut job, "job-0001", "overhead", None, "13.7", "my books");
    set(&mut job, "job-0001", "profit", None, "9.3", "my books");
    House { job: again(&mut job), partition, wet, ducts, kitchen }
}

fn sent(job: &mut Job, party: &str, what: Sent) -> Job {
    load(&copy_sent(job, party, what).unwrap().text).unwrap().0
}

fn cost(job: &mut Job) -> f64 {
    view::estimate(job).job_cost.value.unwrap()
}

#[track_caller]
fn near(got: f64, by_hand: f64) {
    assert!((got - by_hand).abs() < 0.005, "got {got}, by hand {by_hand}");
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
        assert!(!text.contains(w), "said, and should not be: {w}\n{text}");
    }
}

fn said(t: &Taken) -> String {
    t.lines().join("\n")
}

fn compared(job: &mut Job, copy: &mut Job) -> String {
    compare(job, copy).unwrap().lines().join("\n")
}

fn wall_line(job: &mut Job, path: &str) -> [[f64; 2]; 2] {
    let e = job.find(path).unwrap();
    job.world.get::<Wall>(e).unwrap().line.value.unwrap()
}

fn one_of(which: &[&str]) -> Which {
    Which::Only(which.iter().map(|s| s.to_string()).collect())
}

// ---------------------------------------------------------------- 1. which is the job

#[test]
fn the_job_is_never_taken_into_its_own_copy() {
    let mut h = house();
    near(cost(&mut h.job), 1851.69);
    let mut copy = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    let (job_was, copy_was) = (save(&mut h.job), save(&mut copy));
    for refused in [take(&mut copy, &mut h.job, &Which::All).map(|_| ()), compare(&mut copy, &mut h.job).map(|_| ())] {
        let why = refused.unwrap_err();
        has(&why, &["the copy sent to Aerotech", "the job goes first"]);
        assert_eq!(why.lines().count(), 1, "{why}");
    }
    assert_eq!(save(&mut copy), copy_was);
    assert_eq!(save(&mut h.job), job_was);
    never(&copy_was, &["18.0", "my price"]);
}

#[test]
fn another_partys_copy_is_not_taken_into_this_ones_and_a_copy_of_the_copy_is() {
    let mut h = house();
    let mut hvac = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    let was = save(&mut hvac);
    for what in [Sent::Costs, Sent::Price, Sent::Hours, Sent::Unpriced] {
        let mut other = sent(&mut h.job, "Marlow Studio", what);
        has(&take(&mut hvac, &mut other, &Which::All).unwrap_err(), &["the copy sent to Aerotech"]);
        assert_eq!(save(&mut hvac), was);
    }
    // The HVAC contractor sends its own copy on, and what comes back is taken into it.
    ed::move_by(&mut hvac, &h.ducts[0], 1.0, 0.0, SUB).unwrap();
    let mut on = sent(&mut hvac, "Tin Shop", Sent::Unpriced);
    ed::move_by(&mut on, &h.ducts[1], 0.0, 1.0, SUB).unwrap();
    let done = take(&mut hvac, &mut on, &Which::All).unwrap();
    assert_eq!(done.taken.len(), 1, "{}", said(&done));
    assert_eq!(copied_from(&hvac).unwrap().unwrap().party, "Aerotech");
}

// ---------------------------------------------------------------- 2. put back

#[test]
fn a_thing_put_back_says_it_has_no_price_and_the_number_it_has_now() {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    ed::move_by(&mut copy, &h.ducts[0], 0.0, 1.0, SUB).unwrap();
    ed::remove(&mut h.job, &h.ducts[0]).unwrap();
    near(cost(&mut h.job), 1851.69 - 198.0);
    let done = take(&mut h.job, &mut copy, &Which::TheCopys(h.ducts[0].clone())).unwrap();
    let text = said(&done);
    let now = view::elements(&mut h.job).into_iter().find(|e| e.name == "duct 1").unwrap().path;
    assert_ne!(now, h.ducts[0]);
    has(&text, &[&format!("duct 1 ({now})"), "back with no price"]);
    never(&text, &[&format!("({})", h.ducts[0])]);
    near(cost(&mut h.job), 1851.69 - 198.0);
}

#[test]
fn a_thing_put_back_is_priced_by_its_types_rule_and_by_the_price_list() {
    let mut h = house();
    // A wall type priced as an assembly: board from the price list at $16.00 a sheet of 32 SF, siding at $4.00/SF of the builder's own.
    let ground = view::elements(&mut h.job).into_iter().find(|e| e.name == "ground").unwrap().path;
    let board = h.job.add_material("Gypsum board", "sheet").unwrap();
    set(&mut h.job, &board, "order", None, "32 SF/sheet", "made-up sheet");
    set(&mut h.job, &board, "price", None, "16", "my price");
    let sided = ed::wall_type(&mut h.job, "sided", "6 in", PLAN).unwrap();
    let recipe = h.job.add("job-0001", Kind::Condition, "Sided wall").unwrap();
    let line = |what: &str, class: &str, made_of: &str, cost: &str| format!(r#"{{"description":"{what}","quantity":"face_area","class":"{class}",{made_of}{cost}}}"#);
    let board_line = line("Board", "Material", "", r#""made_of":"Gypsum board""#);
    let siding = line("Siding", "Subcontract", "", r#""unit_cost":{"value":4.0,"unit":"$/SF","status":"Known","source":"my price"}"#);
    let text = format!(r#"{{"applies_to":["Wall"],"cost":{{"code":{{"value":null,"unit":"","status":"Unknown","source":"not coded"}},"lines":[{board_line},{siding}]}}}}"#);
    h.job.put(&recipe, serde_json::from_str::<Recipe>(&text).unwrap()).unwrap();
    ed::type_priced_as(&mut h.job, &sided, Some("Sided wall")).unwrap();
    // 8 ft by 8 ft, outside the house: 64 SF is 2 sheets, $32.00, and siding $256.00.
    let wall = ed::walls(&mut h.job, &ground, &sided, &[[30.0, 0.0], [38.0, 0.0]], false, ed::Top::Height("8 ft"), PLAN).unwrap().remove(0);
    h.job.derive();
    near(cost(&mut h.job), 1851.69 + 288.0);
    let mut copy = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    ed::move_by(&mut copy, &wall, 0.0, 1.0, SUB).unwrap();
    ed::remove(&mut h.job, &wall).unwrap();
    near(cost(&mut h.job), 1851.69);
    let done = take(&mut h.job, &mut copy, &Which::TheCopys(wall)).unwrap();
    has(&said(&done), &["back at $288.00", "the job cost was $1,851.69 and is now $2,139.69"]);
    never(&said(&done), &["no price"]);
    near(cost(&mut h.job), 1851.69 + 288.0);
}

// ---------------------------------------------------------------- 3. what moved together

fn moved_both_ways() -> (House, Job) {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Marlow Studio", Sent::Unpriced);
    ed::move_by(&mut copy, &h.partition, 1.0, 0.0, SUB).unwrap();
    ed::move_by(&mut h.job, &h.partition, -1.0, 0.0, PM).unwrap();
    assert_eq!(wall_line(&mut h.job, &h.wet), [[12.0, 6.0], [24.0, 6.0]]);
    (h, copy)
}

#[test]
fn walls_that_moved_together_are_one_choice() {
    let (h, mut copy) = moved_both_ways();
    let was = h.job;
    let mut job = again(&mut { was });
    let text = compared(&mut job, &mut copy);
    has(&text, &["2 both changed", "moved with wall 5", "moved with it"]);
    // Named by the one or by the other, both are taken, and the reply says so.
    for named in [&h.partition, &h.wet] {
        let mut job = again(&mut job);
        let done = take(&mut job, &mut copy, &Which::TheCopys(named.clone())).unwrap();
        let text = said(&done);
        assert_eq!(done.taken.len(), 2, "{text}");
        // One choice, one figure: what `compare` says of either is what taking it comes to. The kitchen is 13.5 ft x 11.5 ft,
        // 155.25 SF at $9.25: 522.00 + 1,436.06.
        near(cost(&mut job), 1958.06);
        for c in &done.list.changes {
            near(c.job_cost.unwrap().0.unwrap(), 1958.06);
        }
        assert_eq!(wall_line(&mut job, &h.partition), [[14.0, 0.0], [14.0, 12.0]]);
        assert_eq!(wall_line(&mut job, &h.wet), [[14.0, 6.0], [24.0, 6.0]]);
        has(&text, &["moved together"]);
        never(&text, &["runs", "stops", "left for you"]);
    }
}

#[test]
fn a_wall_the_builder_moved_too_holds_back_what_moved_with_it() {
    // The builder ran the wet wall's far end only; the architect moved the partition, and the wet wall's near end with it.
    let mut h = house();
    let mut copy = sent(&mut h.job, "Marlow Studio", Sent::Unpriced);
    ed::move_by(&mut copy, &h.partition, 1.0, 0.0, SUB).unwrap();
    ed::move_by(&mut h.job, &h.wet, 0.0, 1.0, PM).unwrap();
    let was = save(&mut h.job);
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert!(done.taken.is_empty(), "{}", said(&done));
    has(&said(&done), &["wall 5", "moved with wall 6", "which both changed"]);
    assert_eq!(save(&mut h.job), was);
}

#[test]
fn a_wall_left_past_the_one_it_ended_on_is_named() {
    // The architect moved the partition alone and the wet wall stayed; in the job that leaves it a foot past the partition.
    let mut h = house();
    let mut copy = sent(&mut h.job, "Marlow Studio", Sent::Unpriced);
    ed::move_alone(&mut copy, &h.partition, 1.0, 0.0, SUB).unwrap();
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert_eq!(wall_line(&mut h.job, &h.wet), [[13.0, 6.0], [24.0, 6.0]]);
    has(&said(&done), &[&format!("wall 6 ({}) runs 1 ft past wall 5 ({}), which it ended on", h.wet, h.partition)]);
    let mut h = house();
    let mut copy = sent(&mut h.job, "Marlow Studio", Sent::Unpriced);
    ed::move_alone(&mut copy, &h.partition, -1.0, 0.0, SUB).unwrap();
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    has(&said(&done), &[&format!("wall 6 ({}) stops 1 ft short of wall 5 ({}), which it ended on", h.wet, h.partition)]);
}

// ---------------------------------------------------------------- 4 and 8. an allowance

#[test]
fn an_allowance_both_changed_is_both_changed_with_who_on_each_side() {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Jo Harlan", Sent::Price);
    set(&mut copy, &h.kitchen, "allowance", None, "12", "my choice, Jo Harlan, homeowner, 2026-12-28");
    set(&mut h.job, &h.kitchen, "allowance", None, "10", "site, Dana Pruitt, Project manager, 2026-12-28");
    let text = compared(&mut h.job, &mut copy);
    has(&text, &["both changed  kitchen", "10.00 $/SF; in the copy 12.00 $/SF", "in the job: site, Dana Pruitt", "my choice, Jo Harlan", "1 both changed"]);
    let was = save(&mut h.job);
    assert!(take(&mut h.job, &mut copy, &Which::All).unwrap().taken.is_empty());
    assert_eq!(save(&mut h.job), was);
}

#[test]
fn an_allowance_the_owner_alone_changed_is_a_change_and_one_nobody_did_is_none() {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Jo Harlan", Sent::Price);
    assert!(compare(&mut h.job, &mut copy).unwrap().changes.is_empty());
    set(&mut h.job, &h.kitchen, "allowance", None, "10", "site");
    assert!(compare(&mut h.job, &mut copy).unwrap().changes.is_empty(), "the builder's own change is not the copy's");
    let mut h = house();
    set(&mut copy, &h.kitchen, "allowance", None, "12", "my choice");
    // 143.75 SF at $12.00 is $1,725.00 in place of $1,329.69.
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert_eq!(done.taken.len(), 1, "{}", said(&done));
    near(cost(&mut h.job), 522.0 + 1725.0);
}

#[test]
fn a_copy_sent_with_the_price_holds_the_allowance_the_owners_page_says() {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Jo Harlan", Sent::Price);
    let row = |job: &mut Job| view::elements(job).into_iter().find(|e| e.name == "kitchen").unwrap().rows.into_iter().find(|r| r.label == "allowance").unwrap();
    let r = row(&mut copy);
    assert_eq!((r.text.as_str(), r.status, r.basis.as_str()), ("9.25 $/SF", Status::Known, "sent by the builder"));
    // Its source in the job is the builder's own, and a copy sent with no price has neither.
    never(&save(&mut copy), &["owner contract", "my price", "my books"]);
    let r = row(&mut sent(&mut h.job, "Aerotech", Sent::Unpriced));
    assert_eq!((r.text.as_str(), r.status), ("unknown", Status::Unknown));
    let est = view::estimate(&mut copy);
    near(est.allowance_on[0].2.value.unwrap(), 1329.69);
    near(est.price.value.unwrap(), 2301.17);
}

// ---------------------------------------------------------------- 5 and 7. a new type

fn sized_both_ways() -> (House, Job) {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    ed::run_size(&mut copy, &h.ducts[2], "8 in round", SUB).unwrap();
    ed::run_size(&mut h.job, &h.ducts[2], "7 in round", PM).unwrap();
    (h, copy)
}

fn types(job: &mut Job) -> Vec<String> {
    view::elements(job).into_iter().filter(|e| e.kind == Kind::Type).map(|e| e.name).collect()
}

#[test]
fn nothing_is_added_that_no_taken_change_needs() {
    let (mut h, mut copy) = sized_both_ways();
    let (was, had) = (save(&mut h.job), types(&mut h.job));
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert!(done.taken.is_empty(), "{}", said(&done));
    has(&said(&done), &["duct 8 in round", "nothing taken uses it"]);
    assert_eq!(types(&mut h.job), had);
    assert_eq!(save(&mut h.job), was);
    // With the size it comes.
    take(&mut h.job, &mut copy, &Which::TheCopys(h.ducts[2].clone())).unwrap();
    assert!(types(&mut h.job).contains(&"duct 8 in round".to_string()));
}

#[test]
fn a_new_type_comes_with_the_change_that_uses_it() {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    ed::run_size(&mut copy, &h.ducts[2], "8 in round", SUB).unwrap();
    let done = take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert!(done.left.is_empty(), "{}", said(&done));
    assert_eq!(done.taken.len(), 2, "{}", said(&done));
    assert!(compare(&mut h.job, &mut copy).unwrap().changes.is_empty());
}

#[test]
fn one_number_names_one_thing_in_one_report() {
    let (mut h, mut copy) = sized_both_ways();
    let new = |job: &mut Job, name: &str| view::elements(job).into_iter().find(|e| e.name == name).unwrap().path;
    let (sevens, eights) = (new(&mut h.job, "duct 7 in round"), new(&mut copy, "duct 8 in round"));
    assert_eq!(sevens, eights, "the case: one number, two things");
    let text = compared(&mut h.job, &mut copy);
    has(&text, &[&format!("duct 7 in round ({sevens})"), "in the copy duct 8 in round (new in the copy)", "added     duct 8 in round (new in the copy), type"]);
    never(&text, &[&format!("duct 8 in round ({eights})")]);
    // Any number said is the job's, and is the thing the job has under it.
    let held: std::collections::HashMap<String, String> = view::elements(&mut h.job).into_iter().map(|e| (e.path, e.name)).collect();
    for (at, _) in text.match_indices("type-") {
        let number = &text[at..at + 9];
        assert!(held.contains_key(number), "{number} is no number of the job's\n{text}");
    }
}

// ---------------------------------------------------------------- 9. what was taken is kept

fn kept(job: &Job) -> Vec<serde_json::Value> {
    job.header.extra.get("taken").and_then(|t| t.as_array()).cloned().unwrap_or_default()
}

#[test]
fn what_was_taken_is_kept_in_the_job_and_goes_with_no_copy() {
    let mut h = house();
    assert!(!save(&mut h.job).contains("\"taken\""));
    let mut copy = sent(&mut h.job, "Aerotech", Sent::Unpriced);
    // Nothing to take: nothing kept, and the job saves as it did.
    let was = save(&mut h.job);
    take(&mut h.job, &mut copy, &Which::All).unwrap();
    assert_eq!(save(&mut h.job), was);
    ed::move_by(&mut copy, &h.ducts[1], 0.0, 1.0, SUB).unwrap();
    ed::copy_by(&mut copy, &h.ducts[0], 0.0, 0.5, SUB).unwrap();
    ed::remove(&mut copy, &h.ducts[2]).unwrap();
    take(&mut h.job, &mut copy, &Which::All).unwrap();
    let mut job = again(&mut h.job);
    let all = kept(&job);
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(all[0]["copy"], "Aerotech");
    let rows = all[0]["rows"].as_array().unwrap();
    let of = |number: &str| rows.iter().find(|r| r["number"] == number).cloned().unwrap();
    let moved = of(&h.ducts[1]);
    assert_eq!((moved["thing"].as_str(), moved["did"].as_str()), (Some("duct 2"), Some("changed")));
    assert_eq!((moved["was"].as_str(), moved["is"].as_str()), (Some("(2, 4) to (12, 4) ft"), Some("(2, 5) to (12, 5) ft")));
    assert_eq!(moved["wasSource"], "made-up plan");
    has(moved["isSource"].as_str().unwrap(), &["Sam Ortiz"]);
    let gone = of(&h.ducts[2]);
    assert_eq!(gone["did"], "removed");
    has(gone["was"].as_str().unwrap(), &["8 ft long", "$144.00"]);
    // What came in is under the number the job gave it.
    let came = rows.iter().find(|r| r["did"] == "added").unwrap()["number"].as_str().unwrap().to_string();
    assert!(job.find(&came).is_some());
    // A second take of the same copy takes nothing and adds no entry; no copy sent since carries the list.
    let mut copy = again(&mut copy);
    let was = save(&mut job);
    assert!(take(&mut job, &mut copy, &Which::All).unwrap().taken.is_empty());
    assert_eq!(save(&mut job), was);
    let mut next = sent(&mut job, "Marlow Studio", Sent::Costs);
    assert!(kept(&next).is_empty());
    never(&save(&mut next), &["\"taken\"", "\"removed\""]);
}

#[test]
fn a_thing_put_back_knows_its_price_from_what_was_taken() {
    // One party's copy took the duct out and was taken; another's had moved it: what it was priced at is in the list.
    let mut h = house();
    let (mut hvac, mut arch) = (sent(&mut h.job, "Aerotech", Sent::Unpriced), sent(&mut h.job, "Marlow Studio", Sent::Unpriced));
    ed::remove(&mut hvac, &h.ducts[0]).unwrap();
    ed::move_by(&mut arch, &h.ducts[0], 0.0, 1.0, SUB).unwrap();
    take(&mut h.job, &mut hvac, &Which::All).unwrap();
    near(cost(&mut h.job), 1851.69 - 198.0);
    let done = take(&mut h.job, &mut arch, &Which::TheCopys(h.ducts[0].clone())).unwrap();
    has(&said(&done), &["back with no price: it was $198.00 when it was removed"]);
}

#[test]
fn one_of_the_two_named_alone_brings_the_other() {
    let mut h = house();
    let mut copy = sent(&mut h.job, "Marlow Studio", Sent::Unpriced);
    ed::move_by(&mut copy, &h.partition, 1.0, 0.0, SUB).unwrap();
    let done = take(&mut h.job, &mut copy, &one_of(&[&h.wet])).unwrap();
    assert_eq!(done.taken.len(), 2, "{}", said(&done));
    assert_eq!(wall_line(&mut h.job, &h.partition), [[14.0, 0.0], [14.0, 12.0]]);
}
