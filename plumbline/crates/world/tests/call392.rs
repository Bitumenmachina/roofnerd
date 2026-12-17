//! Call 392: a price typed on a line prices its material, where the material has none. The job and the figures are
//! `demos/typed.md`'s, worked by hand there: two made-up walls, each 180.00 SF; wall sheathing 6 sheets a wall, gypsum
//! board 7 sheets a wall. Every name, price and figure is invented.

#[allow(dead_code)]
mod common;

use common::{wall, walled};
use plumbline_world::editing::Entered;
use plumbline_world::file::{load, save};
use plumbline_world::pricelist::{price_list, set_price};
use plumbline_world::tables;
use plumbline_world::value::Status;
use plumbline_world::view;
use plumbline_world::*;

const LAP: &str = "Exterior wall, 2x6, lap siding";
const BRICK: &str = "Exterior wall, 2x6, brick veneer";
const SHEATHING: &str = "Wall sheathing";
const GYPSUM: &str = "Gypsum board, hung and finished";
const A: Status = Status::Assumed;

fn rows(text: &str) -> Vec<Vec<String>> {
    plumbline_world::building::shape::csv_rows(text)
}

/// The starter, one storey, and two walls 20 ft long and 9 ft high with no opening. (job, wall 1, wall 2)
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

/// What a line comes to, and what it is made of.
fn amount(job: &mut Job, path: &str, description: &str) -> Option<f64> {
    let est = view::estimate(job);
    est.lines.iter().find(|l| l.path == path && l.description == description).unwrap_or_else(|| panic!("{path} has no line {description:?}")).amount.value
}

fn made_of(job: &mut Job, path: &str, description: &str) -> Option<String> {
    job.line_made_of(path, Some(description))
}

/// The estimator's price of a material in the price list: (figure, how sure, where from).
fn listed(job: &mut Job, name: &str) -> (Option<f64>, Status, String) {
    let list = price_list(job);
    let row = list.rows.iter().find(|r| r.name == name).unwrap_or_else(|| panic!("no row {name:?}"));
    (row.price.value, row.price.status, row.price.source.clone())
}

fn without_stamp(text: &str) -> String {
    text.lines().filter(|l| !l.contains("\"timestamp\":")).collect::<Vec<_>>().join("\n")
}

#[test]
fn t0_nothing_is_priced_as_it_was() {
    let (mut job, one, two) = two_walls();
    assert_eq!(amount(&mut job, &one, SHEATHING), None);
    assert_eq!(amount(&mut job, &two, SHEATHING), None);
    assert_eq!(listed(&mut job, SHEATHING).0, None);
}

#[test]
fn t1_a_price_typed_on_a_line_prices_its_material_and_every_line_made_of_it() {
    let (mut job, one, two) = two_walls();
    let done = job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), A, "made-up").unwrap();
    let done = done.expect("the material is priced");
    let said = done.said().join("\n");
    assert!(said.contains("the estimator's price for Wall sheathing prices 2 lines on 2 things"), "{said}");
    assert!(!said.contains("no longer follows"), "{said}");
    assert_eq!(amount(&mut job, &one, SHEATHING), Some(110.40));
    assert_eq!(amount(&mut job, &two, SHEATHING), Some(110.40));
    assert_eq!(listed(&mut job, SHEATHING), (Some(18.40), Status::Assumed, "made-up".to_string()));
    assert_eq!(made_of(&mut job, &one, SHEATHING).as_deref(), Some(SHEATHING));
    // The same road and the same words as the price set by the material's name.
    let (mut by_name, _, _) = two_walls();
    let named = set_price(&mut by_name, SHEATHING, None, Some("$18.40"), Entered { status: A, source: "made-up" }).unwrap();
    assert_eq!(named.said(), done.said());
    assert_eq!(without_stamp(&save(&mut by_name)), without_stamp(&save(&mut job)));
}

#[test]
fn t1_set_on_line_takes_the_rule_whoever_calls_it() {
    let (mut job, one, two) = two_walls();
    job.set_on_line(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), A, "made-up").unwrap();
    job.derive();
    assert_eq!(amount(&mut job, &two, SHEATHING), Some(110.40));
    assert_eq!(made_of(&mut job, &one, SHEATHING).as_deref(), Some(SHEATHING));
}

#[test]
fn t2_typed_again_where_the_material_has_a_price_it_is_the_lines_own() {
    let (mut job, one, two) = two_walls();
    job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), A, "made-up").unwrap();
    let again = job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$20"), A, "made-up").unwrap();
    assert!(again.is_none(), "the material had a price: the line's own");
    job.derive();
    assert_eq!(amount(&mut job, &one, SHEATHING), Some(120.00));
    assert_eq!(amount(&mut job, &two, SHEATHING), Some(110.40));
    assert_eq!(listed(&mut job, SHEATHING).0, Some(18.40));
    assert_eq!(made_of(&mut job, &one, SHEATHING), None);
    // t3: tied back.
    job.set_made_of(&one, Some(SHEATHING), SHEATHING).unwrap();
    job.derive();
    assert_eq!(amount(&mut job, &one, SHEATHING), Some(110.40));
}

#[test]
fn t4_a_price_of_nothing_is_never_the_materials() {
    let (mut job, one, two) = two_walls();
    let done = job.set_on_line_priced(&one, "unit_cost", Some(GYPSUM), Some("$0"), A, "made-up").unwrap();
    assert!(done.is_none());
    job.derive();
    assert_eq!(amount(&mut job, &one, GYPSUM), Some(0.0));
    assert_eq!(made_of(&mut job, &one, GYPSUM), None);
    assert_eq!(amount(&mut job, &two, GYPSUM), None);
    assert_eq!(listed(&mut job, "Gypsum board").0, None);
}

#[test]
fn t5_the_unit_is_the_materials() {
    let (mut job, one, two) = two_walls();
    job.set_on_line_priced(&one, "unit_cost", Some(GYPSUM), Some("$0"), A, "made-up").unwrap();
    job.derive();
    // Per another unit than the material is bought by: refused in the price list's words, nothing changed.
    let before = save(&mut job);
    let why = job.set_on_line_priced(&two, "unit_cost", Some(GYPSUM), Some("$0.46/SF"), A, "made-up").unwrap_err();
    let by_name = set_price(&mut two_walls().0, "Gypsum board", None, Some("$0.46/SF"), Entered { status: A, source: "made-up" }).unwrap_err();
    assert_eq!(why, by_name);
    assert_eq!(save(&mut job), before);
    // Per the sheet, as it is bought: the material's price.
    let done = job.set_on_line_priced(&two, "unit_cost", Some(GYPSUM), Some("$14.75/sheet"), A, "made-up").unwrap();
    assert!(done.is_some());
    job.derive();
    assert_eq!(amount(&mut job, &two, GYPSUM), Some(103.25));
    assert_eq!(amount(&mut job, &one, GYPSUM), Some(0.0));
    assert_eq!(listed(&mut job, "Gypsum board").0, Some(14.75));
}

#[test]
fn t6_no_price_marked_unknown_on_a_line_is_as_it_was() {
    let (mut job, one, two) = two_walls();
    job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), A, "made-up").unwrap();
    let done = job.set_on_line_priced(&two, "unit_cost", Some(SHEATHING), None, Status::Unknown, "made-up").unwrap();
    assert!(done.is_none());
    job.derive();
    assert_eq!(amount(&mut job, &two, SHEATHING), None);
    assert_eq!(made_of(&mut job, &two, SHEATHING), None);
    assert_eq!(listed(&mut job, SHEATHING).0, Some(18.40));
    // Unknown on a line whose material has no price: the line's own, as it was; the material is not touched.
    let (mut job, one, _) = two_walls();
    assert!(job.set_on_line_priced(&one, "unit_cost", Some(GYPSUM), None, Status::Unknown, "made-up").unwrap().is_none());
    assert_eq!(made_of(&mut job, &one, GYPSUM), None);
    assert_eq!(listed(&mut job, "Gypsum board").0, None);
}

#[test]
fn rule4_an_ordered_at_typed_on_a_line_is_as_it_was() {
    let (mut job, one, _) = two_walls();
    let done = job.set_on_line_priced(&one, "order", Some(SHEATHING), Some("30 SF/sheet"), A, "made-up").unwrap();
    assert!(done.is_none());
    assert_eq!(made_of(&mut job, &one, SHEATHING), None);
    assert_eq!(listed(&mut job, SHEATHING).0, None);
}

#[test]
fn t7_saved_and_opened_the_job_is_as_it_was() {
    let (mut job, one, _) = two_walls();
    job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), A, "made-up").unwrap();
    let first = save(&mut job);
    let (mut opened, _) = load(&first).unwrap();
    assert_eq!(without_stamp(&save(&mut opened)), without_stamp(&first));
    // A line its own at a typed price, its material with no price (as the program before this call made it): read as it is.
    let (mut job, one, two) = two_walls();
    job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), A, "made-up").unwrap();
    job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$20"), A, "made-up").unwrap();
    set_price(&mut job, SHEATHING, None, None, Entered { status: A, source: "made-up" }).unwrap();
    job.derive();
    let text = save(&mut job);
    let (mut opened, _) = load(&text).unwrap();
    opened.derive();
    assert_eq!(made_of(&mut opened, &one, SHEATHING), None);
    assert_eq!(amount(&mut opened, &one, SHEATHING), Some(120.00));
    assert_eq!(amount(&mut opened, &two, SHEATHING), None);
    assert_eq!(listed(&mut opened, SHEATHING).0, None);
    assert_eq!(without_stamp(&save(&mut opened)), without_stamp(&text));
}

/// Call 392 (ruled at the first hand-back): an item priced across the things set down from it, where their lines named
/// for it are made of one unpriced material, prices the material once; the other lines follow it and are not cut from it.
#[test]
fn an_item_priced_across_its_things_prices_their_one_material_once_and_every_line_follows() {
    // Two B18 base boxes set in a run along one wall of a made-up kitchen: each carries a Material line named "B18".
    let how = || Entered { status: A, source: "made-up" };
    let mut job = Job::new("Two made-up boxes (not a real job)", "test", "2026-12-17");
    let level = plumbline_world::editing::storey(&mut job, "ground", "0 ft", "9 ft", how()).unwrap();
    let w6 = plumbline_world::editing::wall_type(&mut job, "w6", "6 in", how()).unwrap();
    let walls = plumbline_world::editing::walls(&mut job, &level, &w6, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, plumbline_world::editing::Top::Height("9 ft"), how()).unwrap();
    let kitchen = plumbline_world::editing::room(&mut job, &level, "Kitchen", [12.0, 8.0], how()).unwrap();
    tables::items_in(&mut job, &rows(tables::STARTER_ITEMS), None).unwrap();
    let codes = plumbline_world::editing::box_list("B18 B18").unwrap();
    let run = plumbline_world::editing::cabinets(&mut job, &level, &walls[0], &kitchen, "1 ft", &codes, false, how()).unwrap();
    let things: Vec<String> = run.boxes.iter().map(|b| b.0.clone()).collect();
    assert_eq!(things.len(), 2);
    job.add_material("Made-up cabinet box", "EA").unwrap();
    for t in &things {
        job.set_made_of(t, Some("B18"), "Made-up cabinet box").unwrap();
    }
    job.derive();
    let done = plumbline_world::editing::price_item(&mut job, "B18", "$180", A, "made-up quote").unwrap();
    assert_eq!(done.priced.len(), 2);
    job.derive();
    for t in &things {
        assert_eq!(made_of(&mut job, t, "B18").as_deref(), Some("Made-up cabinet box"), "{t}");
        assert_eq!(amount(&mut job, t, "B18"), Some(180.0), "{t}");
    }
    assert_eq!(listed(&mut job, "Made-up cabinet box"), (Some(180.0), A, "made-up quote".to_string()));
}

/// Call 392 (ruled at the first hand-back): a unit cost typed as Unknown on a made-of line whose material has no price
/// answers as the material's price by name answers, in the same words, and leaves the same job.
#[test]
fn a_unit_cost_typed_as_unknown_answers_as_the_price_by_name_does() {
    let (mut job, one, _) = two_walls();
    let (mut by_name, _, _) = two_walls();
    let typed = job.set_on_line_priced(&one, "unit_cost", Some(SHEATHING), Some("$18.40"), Status::Unknown, "made-up").map(|d| d.map(|d| d.said()));
    let named = set_price(&mut by_name, SHEATHING, None, Some("$18.40"), Entered { status: Status::Unknown, source: "made-up" }).map(|d| Some(d.said()));
    assert_eq!(typed, named);
    assert_eq!(without_stamp(&save(&mut job)), without_stamp(&save(&mut by_name)));
}
