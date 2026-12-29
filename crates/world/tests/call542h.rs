//! Call 542, contract 542H: the owner's page after a change. The figures are worked by hand in demos/ownerchange.md, on the assembled
//! sample house; every name and dollar of it is made up.

use buildos_world::copyback::{self, Sent, Which};
use buildos_world::editing::{self as ed, Entered};
use buildos_world::owner::{names_apart, proposal, Proposal};
use buildos_world::value::Status;
use buildos_world::*;

const KITCHEN: &str = "room-0040";
const LIVING: &str = "room-0039";
const MADE_UP: Entered = Entered { status: Status::Assumed, source: "made-up" };
const FRONT: &str = "1 thing is at the price of what it replaced: front window, first floor, east wall: priced as the 4 ft x 5 ft it was; it is 5 ft x 5 ft now";
const WEST: &str = "1 thing is at the price of what it replaced: west window, first floor, living room: priced as the 5 ft x 5 ft it was; it is 3 ft x 4 ft now";
const COVERS: &str = "The price covers everything drawn";
const GONE: &str = "Kitchen: cabinets, countertops and kitchen appliances are no longer in the price: $34,013.34 less";

fn house() -> Job {
    // Made once, and every test works on a copy of its file.
    static MADE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    again(MADE.get_or_init(|| file::save(&mut sample::house_assembled())))
}

fn again(text: &str) -> Job {
    file::load(text).unwrap().0
}

#[track_caller]
fn retype(job: &mut Job, window: &str, to: &str) {
    ed::retype_opening(job, window, to, MADE_UP).unwrap();
    job.derive();
}

#[track_caller]
fn set(job: &mut Job, path: &str, field: &str, value: &str) {
    job.set(path, field, Some(value), Status::Known, "made-up").unwrap();
    job.derive();
}

fn on(job: &mut Job) -> Proposal {
    proposal(job, "2026-12-28")
}

fn one(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn page(job: &mut Job) -> String {
    one(&on(job).text())
}

fn sent(job: &mut Job, how: Sent) -> Job {
    again(&copyback::copy_sent(job, "Lee Owner", how).unwrap().text)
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

fn head(page: &str) -> &str {
    page.split("What you are buying").next().unwrap()
}

// ---------------------------------------------------------------- 1. at the price of what it replaced

#[test]
fn one_a_window_of_another_size_the_job_has_is_said_to_be_at_the_price_of_what_it_was() {
    // 37.78 of wall out and 4.80 of casing in is 32.98 of cost, 39.18 of price; the unit stays 1,080.00.
    for (window, to, price, said) in [("window-0024", "Window 5 ft × 5 ft", "$422,113.28", FRONT), ("window-0021", "Window 3 ft × 4 ft", "$422,257.35", WEST)] {
        let mut job = house();
        retype(&mut job, window, to);
        let page = page(&mut job);
        has(&page, &[price]);
        has(head(&page), &[said]);
        never(&page, &[COVERS]);
        // It is in the file, and read again it is said again.
        let text = file::save(&mut job);
        assert_eq!(on(&mut again(&text)).at_old_price.len(), 1);
    }
}

#[test]
fn one_it_stops_when_the_units_line_is_priced_again_or_the_window_is_put_back() {
    let mut job = house();
    retype(&mut job, "window-0024", "Window 5 ft × 5 ft");
    job.set_on_line("window-0024", "unit_cost", Some("Window unit"), Some("1200"), Status::Assumed, "made-up").unwrap();
    job.derive();
    never(&page(&mut job), &["what it replaced"]);

    let mut job = house();
    retype(&mut job, "window-0024", "Window 5 ft × 5 ft");
    // Through a third size it is still at the price of the first.
    retype(&mut job, "window-0024", "Window 3 ft × 4 ft");
    has(&page(&mut job), &["priced as the 4 ft x 5 ft it was; it is 3 ft x 4 ft now"]);
    retype(&mut job, "window-0024", "Window 4 ft × 5 ft");
    has(&page(&mut job), &["$422,152.46", COVERS]);
    never(&page(&mut job), &["what it replaced"]);
    assert_eq!(file::save(&mut job).matches("in place of").count(), 0);
}

/// The window unit's material priced by size, or by one price for every size again.
fn priced_by_size(job: &mut Job, sizes: &[(&str, f64)]) {
    let mut q = job.world.query::<(bevy_ecs::entity::Entity, &Node, &Supply)>();
    let e = q.iter(&job.world).find(|(_, n, _)| n.name == "Window unit").unwrap().0;
    let mut supply = job.world.get::<Supply>(e).unwrap().clone();
    supply.price_by_size = sizes.iter().map(|(s, x)| (s.to_string(), value::Val::assumed(*x, "$/EA", "made-up"))).collect();
    job.world.entity_mut(e).insert(supply);
    job.derive();
}

#[test]
fn one_nothing_is_said_where_the_unit_is_priced_by_its_size_and_its_price_followed() {
    let mut job = house();
    retype(&mut job, "window-0024", "Window 5 ft × 5 ft");
    let size = |job: &Job, path: &str| job.world.get_resource::<pricelist::SizeParts>().and_then(|p| p.0.get(&(path.to_string(), "Window unit".to_string()))).map(|p| p[0].0.clone());
    // The sizes as the program writes them, of every window on the job.
    priced_by_size(&mut job, &[("none", 1.0)]);
    let windows: Vec<String> = job.order.clone().into_iter().filter_map(|e| job.world.get::<Node>(e).map(|n| n.path.clone())).filter(|p| p.starts_with("window-")).collect();
    let mut sizes: Vec<String> = windows.iter().filter_map(|w| size(&job, w)).collect();
    sizes.sort();
    sizes.dedup();
    assert!(sizes.len() > 1, "{sizes:?}");
    // Every size quoted, and two of them alike: each is the price of its size.
    let all: Vec<(&str, f64)> = sizes.iter().map(|s| (s.as_str(), 1080.0)).collect();
    priced_by_size(&mut job, &all);
    never(&page(&mut job), &["what it replaced"]);
}

#[test]
fn one_a_copy_that_changed_it_says_so_in_compare_and_in_take() {
    let mut job = house();
    let mut copy = sent(&mut job, Sent::Unpriced);
    retype(&mut copy, "window-0021", "Window 3 ft × 4 ft");
    has(&copyback::compare(&mut job, &mut copy).unwrap().lines().join("\n"), &["$422,257.35 with all taken", WEST]);
    has(&copyback::take(&mut job, &mut copy, &Which::All).unwrap().lines().join("\n"), &[WEST]);
    has(&page(&mut job), &["$422,257.35", WEST]);
    has(&page(&mut sent(&mut job, Sent::Price)), &["$422,257.35", WEST]);
}

// ---------------------------------------------------------------- 2. work that left a room

#[test]
fn two_work_a_copy_took_out_of_a_room_is_named_with_its_dollars_in_compare_and_in_take() {
    let mut job = house();
    let mut copy = sent(&mut job, Sent::Unpriced);
    copy.change_assembly_said(KITCHEN, "Bath, tile floor", Status::Known, "made-up").unwrap();
    copy.derive();
    // Off: 29,798.52. On: 1,167.76. 28,630.76 of cost, 2,863.08 and 2,519.51 on it: 34,013.35 worked alone, 34,013.34 between the two prices.
    has(&copyback::compare(&mut job, &mut copy).unwrap().lines().join("\n"), &["$388,139.12 with all taken", GONE]);
    has(&copyback::take(&mut job, &mut copy, &Which::All).unwrap().lines().join("\n"), &[GONE]);
}

#[test]
fn two_a_floor_changed_for_another_floor_is_no_work_that_left() {
    let mut job = house();
    let mut copy = sent(&mut job, Sent::Unpriced);
    // The utility's own tile given the room's hardwood: a floor for a floor.
    copy.change_assembly_said(LIVING, "Bath, tile floor", Status::Known, "made-up").unwrap();
    copy.derive();
    never(&copyback::compare(&mut job, &mut copy).unwrap().lines().join("\n"), &["no longer in the price"]);
}

// ---------------------------------------------------------------- 3. an allowance whose rate was not sent

#[test]
fn three_a_copy_without_the_price_does_not_say_an_allowance_has_no_rate() {
    let mut job = house();
    set(&mut job, KITCHEN, "allowance", "8");
    let said = page(&mut sent(&mut job, Sent::Unpriced));
    has(&said, &["Kitchen: for its floor, base and ceiling, an allowance; its rate was not sent with this copy", "Chosen: Hardwood flooring"]);
    never(&said, &["no rate yet"]);
    // One that has none is still said to have none.
    let mut job = house();
    job.set(KITCHEN, "allowance", None, Status::Unknown, "not set").unwrap();
    job.derive();
    has(&page(&mut job), &["no rate yet on 156.82 SF"]);
}

// ---------------------------------------------------------------- 4. three figures at cost, and the price's change

#[test]
fn four_the_allowance_what_is_chosen_and_the_difference_are_at_cost_and_the_price_is_the_fourth() {
    let mut job = house();
    set(&mut job, KITCHEN, "allowance", "8");
    let said = page(&mut job);
    has(&said, &["Allowance $1,254.53; chosen $2,482.77; $1,228.24 over", "With overhead and profit, $1,459.14 more than the price, if what is chosen stays"]);
    has(head(&said), &["$1,459.14 more than the price for what is over an allowance: see below"]);
    never(&said, &["$1,459.14 over"]);
    set(&mut job, KITCHEN, "carry", "lines");
    has(&page(&mut job), &["Allowance $1,254.53; chosen $2,482.77; $1,228.24 over", "What is chosen is in the price: with overhead and profit, $1,459.14 more than its allowance"]);
    // 614.7188 SF at $30.00 against 9,323.54: 9,118.02 under, 10,832.21 of price.
    let mut job = house();
    set(&mut job, LIVING, "allowance", "30");
    let said = page(&mut job);
    has(&said, &["Allowance $18,441.56; chosen $9,323.54; $9,118.02 under", "With overhead and profit, $10,832.21 less than the price, if what is chosen stays"]);
    never(&said, &["$10,832.21 under"]);
}

#[test]
fn four_a_copy_sent_with_the_price_and_no_costs_says_the_cost_was_not_sent() {
    let mut job = house();
    set(&mut job, KITCHEN, "allowance", "8");
    let said = page(&mut sent(&mut job, Sent::Price));
    has(&said, &["Allowance $1,254.53; the cost of what is chosen was not sent with this copy", "With overhead and profit, $1,459.14 more than the price, if what is chosen stays"]);
    never(&said, &["$2,482.77", "$1,228.24"]);
}

// ---------------------------------------------------------------- 5. the choice shown is the one priced; 6. what changed

/// The judge's changed copy (J5): sent with the price, then a window, a door, a wall and the kitchen changed.
fn changed_copy() -> Job {
    let mut job = house();
    set(&mut job, KITCHEN, "allowance", "8");
    let mut copy = sent(&mut job, Sent::Price);
    retype(&mut copy, "window-0021", "Window 3 ft × 4 ft");
    copy.change_assembly_said(KITCHEN, "Bath, tile floor", Status::Known, "made-up").unwrap();
    copy.derive();
    copy
}

#[test]
fn five_a_room_priced_as_another_thing_since_is_not_said_to_have_the_choice_it_had() {
    let said = page(&mut changed_copy());
    let (buying, rest) = said.split_once("What you are buying").unwrap().1.split_once("The work, by part").unwrap();
    assert!(buying.split("Tile flooring").nth(1).unwrap().contains("kitchen 157 SF"), "{buying}");
    has(rest, &["Changed since: now Tile flooring, Thinset mortar, Grout; not in this price", "As priced: Hardwood flooring, Underlayment paper"]);
    never(rest, &["Chosen:", "if what is chosen stays"]);
    // Sent and not changed, it is chosen.
    let mut job = house();
    set(&mut job, KITCHEN, "allowance", "8");
    has(&page(&mut sent(&mut job, Sent::Price)), &["Chosen: Hardwood flooring"]);
}

#[test]
fn six_what_changed_since_is_named_and_the_rest_counted() {
    let mut copy = changed_copy();
    let said = page(&mut copy);
    has(head(&said), &["2 things changed since: not in this price: "]);
    has(head(&said), &["kitchen", "west window, first floor, living room"]);
    // More than five: five by name, and how many more.
    for w in ["window-0022", "window-0024", "window-0032", "window-0055", "window-0056"] {
        retype(&mut copy, w, "Window 3 ft × 4 ft");
    }
    let page = on(&mut copy);
    let line = page.sent.iter().find(|s| s.contains("changed since")).unwrap().clone();
    assert!(page.changed > 5 && line.starts_with(&format!("{} things changed since: not in this price: ", page.changed)) && line.ends_with(&format!(", and {} more", page.changed - 5)), "{line}");
    // One taken out is said as what it was.
    let mut job = house();
    let mut copy = sent(&mut job, Sent::Price);
    ed::remove(&mut copy, "window-0026").unwrap();
    copy.derive();
    has(&on(&mut copy).sent.join("; "), &["1 window taken out"]);
}

// ---------------------------------------------------------------- 7. named so that it can be found

#[test]
fn seven_things_of_one_name_are_each_named_apart() {
    let mut job = house();
    let names = names_apart(&mut job);
    let of = |p: &str| names[p].as_str();
    assert_eq!(["window-0021", "window-0030", "window-0055", "window-0060"].map(of), ["west window, first floor, living room", "west window, first floor, kitchen", "west window, second floor, south bedrooms", "west window, second floor, bedroom 3"]);
    // Two of a name in one room are told apart by the wall, and a name no other has stands alone.
    assert_eq!([of("window-0024"), of("window-0032")], ["front window, first floor, east wall", "front window, first floor, west wall"]);
    assert_eq!([of(KITCHEN), of("room-0041"), of("room-0069")], ["kitchen", "bath, first floor", "bath, second floor"]);
    let mut all: Vec<&String> = names.values().collect();
    all.sort();
    let n = all.len();
    all.dedup();
    assert_eq!(all.len(), n, "two things go by one name");
}

#[test]
fn seven_the_page_and_compare_name_the_one_that_is_meant() {
    let mut job = house();
    let mut copy = sent(&mut job, Sent::Unpriced);
    for w in ["window-0021", "window-0030", "window-0055", "window-0060"] {
        retype(&mut copy, w, "Window 4 ft × 4 ft");
    }
    let said = copyback::compare(&mut job, &mut copy).unwrap().lines().join("\n");
    has(&said, &["west window, first floor, living room (window-0021)", "west window, first floor, kitchen (window-0030)", "west window, second floor, south bedrooms (window-0055)", "west window, second floor, bedroom 3 (window-0060)"]);
}
