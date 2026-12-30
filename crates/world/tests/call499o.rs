//! Contract 499O (call 499; the parties' judgment findings 5, 14 and 15, the four's Piece 1): the homeowner's page says
//! what is bought and what is still to check in words that are so, and the recap counts an allowance with no figure as
//! left out. The figures are worked by hand in `demos/page.md` and `demos/carry.md`. Every name and price is made up.

use buildos_world::components::Carry;
use buildos_world::editing as ed;
use buildos_world::editing::{Entered, Top};
use buildos_world::export::{self, values, Lens};
use buildos_world::owner::proposal;
use buildos_world::value::Status;
use buildos_world::*;

const MADE_UP: Entered = Entered { status: Status::Known, source: "made-up" };
const GUESS: Entered = Entered { status: Status::Assumed, source: "made-up" };
const DAY: &str = "2026-12-26";

fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn line(job: &mut Job, path: &str, what: &str, of: &str, class: Option<Class>, price: Option<&str>) {
    job.add_line(path, what, of, class, false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

fn allowance(job: &mut Job, path: &str, rate: &str) {
    job.set(path, "allowance", Some(rate), Status::Known, "made-up").unwrap();
    job.derive();
}

fn marked_up(job: &mut Job) {
    let root = job.world.get::<Node>(job.root()).unwrap().path.clone();
    for what in ["overhead", "profit"] {
        job.set(&root, what, Some("10"), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

/// Two loops of 6 in walls, 20 ft by 10 ft on their lines, a room in each: 19.5 x 9.5 = 185.25 SF. The first wall of
/// each loop, and the two rooms.
fn two_rooms(how: Entered) -> (Job, [String; 2], [String; 2]) {
    let mut job = Job::new("Two rooms (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let mut ring = |x: f64| ed::walls(&mut job, &level, &of, &[[x, 0.0], [x + 20.0, 0.0], [x + 20.0, 10.0], [x, 10.0]], true, Top::Height("9 ft"), how).unwrap().remove(0);
    let walls = [ring(0.0), ring(30.0)];
    let rooms = [("Den", 5.0), ("Study", 35.0)].map(|(name, x)| ed::room(&mut job, &level, name, [x, 5.0], MADE_UP).unwrap());
    job.derive();
    (job, walls, rooms)
}

/// Den and Study at $10.00/SF, 185.25 x 10 = $1,852.50 each; then a wall round Den is to come down, and Den has no area.
fn one_with_no_area() -> Job {
    let (mut job, walls, rooms) = two_rooms(MADE_UP);
    for room in &rooms {
        allowance(&mut job, room, "10");
    }
    assert_eq!(view::estimate(&mut job).job_cost.value, Some(3705.0));
    ed::mark(&mut job, &[walls[0].clone()], WorkStatus::Demolish, ed::ItsLines::Keep, MADE_UP).unwrap();
    job.derive();
    marked_up(&mut job);
    job
}

const WHY: &str = "no walls close round it, so it has no floor area";

// ---- 1. What is still to check is not called unpriced

#[test]
fn what_is_still_to_check_with_no_dollars_is_said_as_that() {
    let mut job = sample::house_priced();
    marked_up(&mut job);
    let p = proposal(&mut job, DAY);
    let (with, rest) = (p.to_check, p.to_check_no_dollars);
    assert!(with > 0 && rest > 1, "{with} and {rest}");
    let text = p.text();
    assert!(text.contains(&format!("of this price rests on {with} things\n  {rest} more to check; no cost is tied to them\n")), "{text}");
    assert!(!text.contains("not priced yet"), "{text}");
    let web = page::page(&mut job, page::Party::Owner, None, Err("none"), DAY).unwrap().html;
    assert!(web.contains(&format!("{rest} more to check; no cost is tied to them")) && !web.contains("not priced yet"));
}

#[test]
fn one_thing_and_nothing_with_dollars_are_said_so() {
    let mut p = proposal(&mut sample::house_priced(), DAY);
    p.to_check_no_dollars = 1;
    assert!(p.text().contains("  1 more to check; no cost is tied to it\n"), "{}", p.text());
    p.to_check = 0;
    p.riding = None;
    p.to_check_no_dollars = 4;
    assert!(p.text().contains("  4 to check; no cost is tied to them\n"), "{}", p.text());
}

// ---- 2 and 3. What is bought, and whose price

/// One house of 20 ft by 10 ft with siding on two of its walls and brick on one, two windows of one kind and one with
/// nothing on it, an entry, a door inside, and two rooms.
fn house() -> Job {
    let mut job = Job::new("A small house (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", MADE_UP).unwrap();
    let out = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let walls = ed::walls(&mut job, &level, &out, &[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]], true, Top::Height("9 ft"), MADE_UP).unwrap();
    let partition = ed::walls(&mut job, &level, &out, &[[12.0, 0.0], [12.0, 10.0]], false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0);
    let window = ed::opening_type(&mut job, "3 by 4", Kind::Window, "3 ft", "4 ft", MADE_UP).unwrap();
    let door = ed::opening_type(&mut job, "3 by 7", Kind::Door, "3 ft", "7 ft", MADE_UP).unwrap();
    let mut put = |wall: &str, kind: Kind, of: &str, at: &str, sill: &str| ed::opening(&mut job, wall, kind, of, ed::OnWall::Offset(at), sill, MADE_UP).unwrap();
    let windows = [(&walls[0], "4 ft"), (&walls[0], "16 ft"), (&walls[2], "5 ft")].map(|(w, at)| put(w, Kind::Window, &window, at, "3 ft"));
    let entry = put(&walls[0], Kind::Door, &door, "9 ft", "0 ft");
    let inside = put(&partition, Kind::Door, &door, "5 ft", "0 ft");
    // 11.5 x 9.5 = 109.25 SF, and 7.5 x 9.5 = 71.25 SF.
    let kitchen = ed::room(&mut job, &level, "Kitchen", [5.0, 5.0], MADE_UP).unwrap();
    ed::room(&mut job, &level, "Pantry", [16.0, 5.0], MADE_UP).unwrap();
    job.derive();
    let material = Some(Class::Material);
    for wall in [&walls[0], &walls[1]] {
        line(&mut job, wall, "Lap siding, white", "net_area", material, Some("4"));
    }
    line(&mut job, &walls[2], "Brick veneer, red", "net_area", material, Some("20"));
    for w in &windows[..2] {
        line(&mut job, w, "Window unit, casement, white", "1", material, Some("400"));
    }
    line(&mut job, &entry, "Entry door, six panel, mahogany", "1", material, Some("900"));
    line(&mut job, &inside, "Interior door, flush", "1", material, Some("200"));
    line(&mut job, &kitchen, "Oak flooring, 3/4 in", "floor_area", material, Some("9"));
    job.add_line_in_hours(&kitchen, "Lay the oak flooring", "floor_area", Class::Labor, "40 SF/hr", Status::Known, "made-up").unwrap();
    line(&mut job, &kitchen, "Flooring underlayment", "floor_area", material, Some("1"));
    marked_up(&mut job);
    job
}

#[test]
fn what_they_are_buying_is_named_under_the_price() {
    let mut job = house();
    let text = one_space(&proposal(&mut job, DAY).text());
    let from = text.find("What you are buying").unwrap_or_else(|| panic!("not said: {text}"));
    assert!(text.find("Price").unwrap() < from && from < text.find("The work, by part").unwrap(), "{text}");
    let said = &text[from..text.find("The work, by part").unwrap()];
    // No roof is drawn: nothing is said of one. The door inside is not an exterior door. The fourth wall has nothing on it.
    assert_eq!(
        said,
        "What you are buying Outside walls lap siding, white; brick veneer, red; part not chosen yet 3 windows 2 casement, white; 1 not chosen yet 1 exterior door panel, mahogany 1 interior door flush Oak flooring, 3/4 in Kitchen 109 SF Floor not chosen yet Pantry 71 SF "
    );
    // The same words on the web page, each row marked as the page marks its rows.
    let web = page::page(&mut job, page::Party::Owner, None, Err("none"), DAY).unwrap().html;
    assert_eq!(web.matches("data-row=\"buying\"").count(), 6, "{web}");
}

/// "Window unit" says there is a window and not which: nothing is chosen. A line that says more, and no way it opens, is
/// said in its own words.
#[test]
fn a_line_that_says_only_that_it_is_a_window_chooses_nothing() {
    let mut job = sample::house();
    let windows: Vec<String> = view::elements(&mut job).into_iter().filter(|e| e.kind == Kind::Window).map(|e| e.path).collect();
    for w in &windows {
        line(&mut job, w, "Window unit", "1", Some(Class::Material), Some("400"));
    }
    // Setting it is work done, and no choice of a window either.
    job.add_line_in_hours(&windows[1], "Set the wood window, plumb", "1", Class::Labor, "2 EA/hr", Status::Known, "made-up").unwrap();
    job.derive();
    let said = |job: &mut Job| one_space(&proposal(job, DAY).text());
    assert!(said(&mut job).contains("17 windows not chosen yet"), "{}", said(&mut job));
    job.remove_line(&windows[0], "Window unit").unwrap();
    line(&mut job, &windows[0], "Window unit, clad wood", "1", Some(Class::Material), Some("400"));
    assert!(said(&mut job).contains("17 windows 1 Window unit, clad wood; 16 not chosen yet"), "{}", said(&mut job));
}

#[test]
fn what_is_bought_is_no_surer_than_the_thing_it_is_on() {
    let (mut job, _, rooms) = two_rooms(GUESS);
    line(&mut job, &rooms[0], "Tile flooring", "floor_area", Some(Class::Material), Some("6"));
    line(&mut job, &rooms[1], "Carpet, wool", "floor_area", Some(Class::Material), Some("5"));
    let text = one_space(&proposal(&mut job, DAY).text());
    assert!(text.contains("Tile flooring Den 185 SF Assumed Carpet, wool Study 185 SF Assumed Assumed: not yet measured"), "{text}");
}

#[test]
fn a_roof_is_named_by_its_roofing_and_an_allowance_is_no_choice_made() {
    let mut job = sample::house();
    let text = one_space(&proposal(&mut job, DAY).text());
    assert!(text.contains("Roofing not chosen yet"), "{text}");
    let planes: Vec<String> = view::elements(&mut job).into_iter().filter(|e| e.kind == Kind::RoofPlane).map(|e| e.path).collect();
    for p in &planes {
        line(&mut job, p, "Standing seam roofing, charcoal", "surface_area", Some(Class::Material), Some("9"));
    }
    let text = one_space(&proposal(&mut job, DAY).text());
    assert!(text.contains("Roofing standing seam, charcoal") && !text.contains("Roofing not chosen"), "{text}");
    // A room at an allowance has no floor chosen, and its floor is not "not chosen yet" either: it is by the allowance.
    let (mut job, _, rooms) = two_rooms(MADE_UP);
    allowance(&mut job, &rooms[0], "10");
    let text = one_space(&proposal(&mut job, DAY).text());
    assert!(text.contains("Floor by allowance Den 185 SF") && text.contains("Floor not chosen yet Study 185 SF"), "{text}");
}

#[test]
fn a_floor_priced_on_the_floor_is_the_rooms_over_it() {
    let (mut job, walls, _) = two_rooms(MADE_UP);
    let wall = job.find(&walls[0]).unwrap();
    let level = job.world.get::<Node>(wall).unwrap().parent.clone().unwrap();
    let of = ed::floor_type(&mut job, "Slab", "4 in", MADE_UP).unwrap();
    let floor = ed::floor(&mut job, &level, &of, ed::FloorBy::Points(&[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]]), MADE_UP).unwrap().path;
    line(&mut job, &floor, "Polished concrete", "plan_area", Some(Class::Subcontract), Some("3"));
    let text = one_space(&proposal(&mut job, DAY).text());
    assert!(text.contains("Polished concrete Den 185 SF") && text.contains("Floor not chosen yet Study 185 SF"), "{text}");
}

#[test]
fn a_job_with_no_builders_name_prints_no_place_for_one() {
    let mut job = house();
    let text = proposal(&mut job, DAY).text();
    let head: Vec<&str> = text.lines().take_while(|l| !l.starts_with("What you are buying")).filter(|l| !l.is_empty()).collect();
    assert!(head[1] == "  December 26, 2026" && head[2].starts_with("Price  "), "the title, the day and the price, and nothing between them: {head:?}");
    let web = page::page(&mut job, page::Party::Owner, None, Err("none"), DAY).unwrap().html;
    for place in ["Price from", "Prepared by", "good until", "Price good"] {
        assert!(!text.contains(place) && !web.contains(place), "{place}");
    }
}

// ---- 4. An allowance with no figure is left out, and said so

#[test]
fn an_allowance_with_no_figure_is_not_counted_as_carried() {
    let mut job = one_with_no_area();
    let est = view::estimate(&mut job);
    assert_eq!(est.job_cost.value, Some(1852.5));
    assert_eq!(est.allowances_over_said(), "1 thing priced by an allowance and no cost line");
    assert_eq!(est.job_cost_over_said(), "0 lines and 1 allowance");
    assert_eq!(est.job_cost.left_out, [("Den's allowance".to_string(), WHY.to_string())]);
    assert!(est.price.note.starts_with("1 allowance not in the price, named below"), "{}", est.price.note);
    let pricing = view::pricing(&mut job);
    assert_eq!(pricing.allowances_alone(), Some((1, Some(1852.5))));
    assert!(pricing.allowances_alone_said().unwrap().starts_with("1 thing is priced by an allowance and no cost line ($1,852.50): it is carried"));
}

#[test]
fn the_sheets_count_the_allowances_their_dollars_are_of() {
    let mut job = one_with_no_area();
    for (what, sheets) in [("the workbook", export::estimate_out(&mut job, true)), ("the CSV", export::estimate_out(&mut job, false)), ("the PM's", export::lens_out(&mut job, Lens::Pm))] {
        let cells: Vec<String> = values(&sheets).into_iter().flatten().collect();
        let all = cells.join("\n");
        assert!(!all.contains("floor_area") && !all.contains("room-0") && !all.contains("2 things") && !all.contains("2 allowances"), "{what}: {all}");
        assert!(all.contains(WHY), "{what}: {all}");
        if what != "the CSV" {
            assert!(!all.contains("1 line\n") && all.contains("1 allowance"), "{what}: {all}");
        }
    }
}

#[test]
fn lines_and_allowances_left_out_are_counted_apart() {
    let mut job = one_with_no_area();
    let wall = view::elements(&mut job).into_iter().rfind(|e| e.kind == Kind::Wall).unwrap().path;
    line(&mut job, &wall, "Paint", "net_area", Some(Class::Material), None);
    let est = view::estimate(&mut job);
    assert!(est.price.note.starts_with("1 line and 1 allowance not in the price, named below"), "{}", est.price.note);
}

#[test]
fn the_homeowner_is_told_which_allowance_has_no_price() {
    let mut job = one_with_no_area();
    let text = proposal(&mut job, DAY).text();
    assert!(text.contains("It leaves out 1 allowance with no price yet: Den\n"), "{text}");
    assert!(!text.contains("1 item of work"), "{text}");
    assert!(one_space(&text).contains("Allowance: Den no price yet") && one_space(&text).contains("Allowance: Study $1,852.50"), "{text}");
}

// ---- 5. The words of carrying

/// Four walls: 1 and 2 with an allowance and Siding priced, 3 with an allowance and no line, 4 with no allowance.
fn walls() -> (Job, Vec<String>) {
    let mut job = Job::new("The words (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let all: Vec<String> = (0..4).map(|k| ed::walls(&mut job, &level, &of, &[[0.0, 10.0 * k as f64], [10.0, 10.0 * k as f64]], false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0)).collect();
    for path in &all[..3] {
        allowance(&mut job, path, "20");
    }
    for path in &all[..2] {
        line(&mut job, path, "Siding", "net_area", Some(Class::Material), Some("6"));
    }
    (job, all)
}

#[test]
fn a_wall_with_no_line_that_is_on_is_named_as_the_one_wall_verb_names_it() {
    let (mut job, all) = walls();
    for path in &all[..2] {
        job.set(path, "carry", Some("lines"), Status::Known, "").unwrap();
    }
    job.derive();
    let done = view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap();
    assert_eq!(done.said(), "no wall changed; 4 left as they were: 2 already so, wall 3 has no line that is on, 1 with no allowance");
}

#[test]
fn a_refusal_of_several_says_its_sentence_once() {
    let (mut job, all) = walls();
    line(&mut job, &all[0], "Trim", "net_area", Some(Class::Material), None);
    line(&mut job, &all[1], "Stucco", "net_area", None, Some("11"));
    line(&mut job, &all[1], "Paint", "net_area", None, None);
    let why = view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap_err();
    assert_eq!(why, "no wall changed: the lines of 2 walls cannot carry them yet, as these would be in no total. They stay at their allowances:\n  wall 1: \"Trim\" has no price\n  wall 2: \"Stucco\" has no cost type; \"Paint\" has no price and no cost type");
    // One wall alone: the one-wall verb's own sentence.
    job.remove_line(&all[1], "Stucco").unwrap();
    job.remove_line(&all[1], "Paint").unwrap();
    job.derive();
    let why = view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap_err();
    assert_eq!(why, "no wall changed. wall 1's lines cannot carry it yet, as a line would be in no total: \"Trim\" has no price. It stays at its allowance");
}

#[test]
fn a_line_with_a_price_and_no_quantity_is_not_said_to_have_no_price() {
    let (mut job, _, rooms) = two_rooms(MADE_UP);
    allowance(&mut job, &rooms[0], "10");
    line(&mut job, &rooms[0], "Tile", "floor_area", Some(Class::Material), Some("9"));
    let wall = view::elements(&mut job).into_iter().find(|e| e.kind == Kind::Wall).unwrap().path;
    ed::mark(&mut job, &[wall], WorkStatus::Demolish, ed::ItsLines::Keep, MADE_UP).unwrap();
    job.derive();
    let why = view::lines_can_carry(&mut job, &rooms[0]).unwrap_err();
    assert!(why.contains("\"Tile\" has no figure"), "{why}");
}

#[test]
fn what_is_in_neither_sum_is_named_and_said_not_counted() {
    let (mut job, all) = walls();
    view::carry_kind(&mut job, Kind::Wall, Carry::Lines).unwrap();
    line(&mut job, &all[1], "Trim", "net_area", Some(Class::Material), None);
    let in_all = |job: &mut Job| view::estimate(job).carried_in_all.unwrap();
    // Wall 1: 90 SF at $20.00 is 1,800.00, and at $6.00 is 540.00.
    assert_eq!(in_all(&mut job), "carried by lines, in all: allowance $1,800.00, in no total; lines $540.00; $1,260.00 under; 1 not counted: wall 2 has a line with no price");
    line(&mut job, &all[0], "Trim", "net_area", Some(Class::Material), None);
    assert_eq!(in_all(&mut job), "carried by lines, in all: 2 not counted: wall 1 and wall 2 have a line with no price");
}

// ---- 6. The PM's page

#[test]
fn the_pms_lines_are_by_division_in_order_and_what_is_empty_is_said_apart() {
    let mut job = house();
    let walls: Vec<String> = view::elements(&mut job).into_iter().filter(|e| e.kind == Kind::Wall).map(|e| e.path).collect();
    for (what, division) in [("Block", 4), ("Forms", 3), ("Wiring", 16), ("Permit", 1), ("Framing", 6)] {
        line(&mut job, &walls[0], what, "1", Some(Class::Material), Some("5"));
        job.set_division(&walls[0], Some(what), Division::ALL[division - 1]).unwrap();
    }
    job.derive();
    let web = page::page(&mut job, page::Party::Pm, None, Err("none"), DAY).unwrap().html;
    let list = &web[web.find("<h2>Every line</h2>").unwrap()..];
    let titles: Vec<&str> = list.split("<summary><b>").skip(1).map(|s| s.split("</b>").next().unwrap()).collect();
    assert_eq!(titles, ["1 General Requirements", "3 Concrete", "4 Masonry", "6 Wood and Plastics", "16 Electrical", "No division"]);
    assert!(web.contains("Nothing in these cost types: ") && web.contains("Nothing in these divisions: "), "{web}");
    let of = |start: &str| web.split(start).nth(1).unwrap().split('<').next().unwrap().to_string();
    assert!(!of("Nothing in these cost types: ").contains("Metals") && !of("Nothing in these divisions: ").contains("Fabrication") && of("Nothing in these divisions: ").contains("5 Metals"));
}
