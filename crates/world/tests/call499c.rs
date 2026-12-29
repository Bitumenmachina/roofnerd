//! Contract 499C: a copy comes back and says what it changed. The figures are worked by hand in demos/copyback.md,
//! part 5; every name and dollar is made up.

use buildos_world::copyback::{compare, copy_for, take, Which};
use buildos_world::editing as ed;
use buildos_world::file::{load, save};
use buildos_world::value::Status;
use buildos_world::*;

const K: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };
const BOARD: &str = "Gypsum board, both sides";
const SIDING: &str = "Lap siding";

struct House {
    job: Job,
    ground: String,
    upper: String,
    /// 10 ft by 8 ft: 80 SF. Board on both sides, 160 SF at 32 SF/sheet = 5 sheets at $16 = $80. Siding with 10 % waste,
    /// 88 SF at $4 = $352. Job cost $432.
    wall: String,
    cold: String,
    pipe: String,
}

fn line(job: &mut Job, path: &str, what: &str, quantity: &str) {
    job.add_line(path, what, quantity, Some(Class::Material), false).unwrap();
}

fn set(job: &mut Job, path: &str, field: &str, on: Option<&str>, value: &str, source: &str) {
    job.set_on_line(path, field, on, Some(value), Status::Known, source).unwrap();
    job.derive();
}

fn house() -> House {
    let mut job = Job::new("Copy said (not a real job)", "test", "2026-12-26T00:00:00Z");
    let ground = ed::storey(&mut job, "ground", "0 ft", "8 ft", K).unwrap();
    let upper = ed::storey(&mut job, "upper", "8 ft", "8 ft", K).unwrap();
    let w6 = ed::wall_type(&mut job, "wall 6 in", "6 in", K).unwrap();
    let wall = ed::walls(&mut job, &ground, &w6, &[[0.0, 0.0], [10.0, 0.0]], false, ed::Top::Height("8 ft"), K).unwrap().remove(0);
    let board = job.add_material("Gypsum board 1/2 in", "sheet").unwrap();
    set(&mut job, &board, "order", None, "32 SF/sheet", "made-up sheet");
    set(&mut job, &board, "price", None, "16", "made-up price");
    let tile = job.add_material("Tile flooring", "SF").unwrap();
    set(&mut job, &tile, "price", None, "9", "made-up price");
    line(&mut job, &wall, BOARD, "face_area * 2");
    job.set_made_of(&wall, Some(BOARD), "Gypsum board 1/2 in").unwrap();
    line(&mut job, &wall, SIDING, "face_area");
    set(&mut job, &wall, "unit_cost", Some(SIDING), "4", "the old quote");
    set(&mut job, &wall, "waste", Some(SIDING), "10", "the old allowance");
    let cold = ed::system(&mut job, "cold water", "Domestic Cold Water").unwrap();
    let pipe = ed::segment_type(&mut job, "pipe 3/4 in", Kind::Pipe, "3/4 in", None, K).unwrap();
    House { job: again(&mut job), ground, upper, wall, cold, pipe }
}

fn again(job: &mut Job) -> Job {
    load(&save(job)).unwrap().0
}

fn sent(job: &mut Job, party: &str) -> Job {
    load(&copy_for(job, party).unwrap()).unwrap().0
}

fn said(job: &mut Job, copy: &mut Job) -> String {
    compare(job, copy).unwrap().lines().join("\n")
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

/// The job's cost is the copy's once all is taken, and nothing is left to take.
#[track_caller]
fn all_taken_is_the_copy(job: &mut Job, copy: &mut Job) -> String {
    let done = take(job, copy, &Which::All).unwrap();
    assert!(done.left.is_empty(), "{:?}", done.lines());
    // The copy as it is read back from its file: what was made of it here is worked out again.
    let copy = &mut again(copy);
    let (a, b) = (view::estimate(job).job_cost.value, view::estimate(copy).job_cost.value);
    assert_eq!(a.map(|x| (x * 100.0).round()), b.map(|x| (x * 100.0).round()));
    assert!(compare(job, copy).unwrap().changes.is_empty(), "{}", said(job, copy));
    done.lines().join("\n")
}

#[test]
fn a_line_taken_off_is_said_as_taken_off_with_its_dollars() {
    let mut h = house();
    let mut c = sent(&mut h.job, "Pat Owner");
    c.remove_line(&h.wall, SIDING).unwrap();
    let text = said(&mut h.job, &mut c);
    has(&text, &[&format!("removed   wall 1 ({}), line Lap siding taken off: 88 SF, $352.00", h.wall), "job cost $432.00 now, $80.00 with this taken", "things: 0 added, 0 removed, 0 changed, 0 both changed", "lines: 0 added, 1 removed, 0 changed, 0 both changed"]);
    never(&text, &["waste", "unit cost"]);
    has(&all_taken_is_the_copy(&mut h.job, &mut c), &["line Lap siding taken off"]);
}

#[test]
fn a_line_added_is_said_as_added_with_its_quantity_and_whether_it_is_priced() {
    let mut h = house();
    let mut c = sent(&mut h.job, "Pat Owner");
    c.add_line_measured(&h.wall, "Niche", "1 EA", Some(Class::Material), false, Status::Known, "owner's sketch").unwrap();
    line(&mut c, &h.wall, "House wrap", "face_area");
    set(&mut c, &h.wall, "unit_cost", Some("House wrap"), "0.5", "made-up price");
    let text = said(&mut h.job, &mut c);
    // 80 SF at $0.50 = $40.
    has(&text, &["line Niche: 1 EA, not priced", "line House wrap: 80 SF, $40.00", "lines: 2 added, 0 removed, 0 changed", "by Pat Owner: owner's sketch"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn a_material_swapped_names_the_old_and_the_new_before_anything_else() {
    let mut h = house();
    let mut c = sent(&mut h.job, "Pat Owner");
    c.set_made_of(&h.wall, Some(BOARD), "Tile flooring").unwrap();
    let text = said(&mut h.job, &mut c);
    // 160 SF at $9 = $1,440, and the siding's $352: $1,792.
    has(&text, &[&format!("changed   wall 1 ({}), line {BOARD}, made of: Gypsum board 1/2 in; in the copy Tile flooring", h.wall), "job cost $432.00 now, $1,792.00 with this taken", "lines: 0 added, 0 removed, 1 changed"]);
    // Nobody wrote a source for it: the party is said, and no source of the old line's.
    has(&text, &["by Pat Owner"]);
    never(&text, &["made-up sheet", "made-up price", "in the copy nothing"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn every_value_of_a_line_that_differs_is_said_under_the_one_line() {
    let mut h = house();
    let mut c = sent(&mut h.job, "Pat Owner");
    set(&mut c, &h.wall, "unit_cost", Some(SIDING), "5", "the new quote");
    set(&mut c, &h.wall, "waste", Some(SIDING), "15", "the crew");
    c.set_made_of(&h.wall, Some(BOARD), "Tile flooring").unwrap();
    let list = compare(&mut h.job, &mut c).unwrap();
    let text = list.lines().join("\n");
    assert_eq!(list.changes.len(), 2, "{text}");
    // 80 x 1.15 = 92 SF at $5 = $460, and the board's $80: $540.
    has(&text, &["line Lap siding", "waste: 10 %; in the copy 15 %", "unit cost: $4.00/SF; in the copy $5.00/SF", "the new quote", "the crew", "$540.00 with this taken", "lines: 0 added, 0 removed, 2 changed"]);
    never(&text, &["the old quote", "the old allowance"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn where_both_changed_a_line_each_side_is_said_whichever_came_first() {
    let (mut h, mut p);
    // The job took the line off; the copy changed its waste.
    h = house();
    p = sent(&mut h.job, "Sub");
    set(&mut p, &h.wall, "waste", Some(SIDING), "15", "sider");
    h.job.remove_line(&h.wall, SIDING).unwrap();
    let text = said(&mut h.job, &mut p);
    has(&text, &["both changed  wall 1", "line Lap siding: taken off in the job; in the copy its waste is 15 %", "sider", "lines: 0 added, 0 removed, 0 changed, 1 both changed"]);
    // The copy took it off; the job changed its waste, and its price.
    h = house();
    p = sent(&mut h.job, "Sub");
    p.remove_line(&h.wall, SIDING).unwrap();
    set(&mut h.job, &h.wall, "waste", Some(SIDING), "15", "sider");
    set(&mut h.job, &h.wall, "unit_cost", Some(SIDING), "5", "the new quote");
    let was = save(&mut h.job);
    let done = take(&mut h.job, &mut p, &Which::All).unwrap();
    let text = done.list.lines().join("\n");
    has(&text, &["line Lap siding: in the job its waste is 15 %, its unit cost is $5.00/SF; in the copy taken off", "by Sub"]);
    assert_eq!((done.taken.len(), save(&mut h.job) == was), (0, true), "nothing is settled silently");
}

#[test]
fn an_added_pipe_window_and_fixture_say_what_they_are_and_that_they_are_not_priced() {
    let mut h = house();
    ed::room(&mut h.job, &h.ground, "bath", [5.0, 5.0], K).ok();
    let mut c = sent(&mut h.job, "Reyes Plumbing");
    ed::runs(&mut c, &h.ground, Kind::Pipe, &h.pipe, &[[2.0, 2.0], [12.0, 2.0]], "1 ft", Some(&h.cold), K).unwrap();
    let w = ed::opening_type(&mut c, "window 3 x 5", Kind::Window, "3 ft", "5 ft", K).unwrap();
    ed::opening(&mut c, &h.wall, Kind::Window, &w, ed::OnWall::Offset("5 ft"), "2 ft", K).unwrap();
    ed::place(&mut c, &h.upper, Kind::Fixture, "Lavatory", [5.0, 5.0], "0 ft", Some([1.5, 1.5, 0.5]), None, K).unwrap();
    let text = said(&mut h.job, &mut c);
    // What the job does not hold is new in the copy, and has no number of the job's (contract 544T point 7).
    has(&text, &[
        "pipe 1 (new in the copy), pipe: 3/4 in cold water, 10 ft long, ground, not priced",
        "window 1 (new in the copy), window: window 3 x 5, 3 ft wide by 5 ft high, in wall 1, ground, not priced",
        "Lavatory (new in the copy), fixture: ",
        "upper, not priced",
        "by Reyes Plumbing: made-up plan",
    ]);
    never(&text, &["goes only with the copy's other changes"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn a_change_that_needs_another_names_it() {
    let mut h = house();
    let w = ed::opening_type(&mut h.job, "window 4 x 4", Kind::Window, "4 ft", "4 ft", K).unwrap();
    let old = ed::opening(&mut h.job, &h.wall, Kind::Window, &w, ed::OnWall::Offset("5 ft"), "3 ft", K).unwrap();
    let mut c = sent(&mut h.job, "Ott Architects");
    ed::remove(&mut c, &old).unwrap();
    // Where the window was, a door: the job has no room for it until the window is out.
    let n = ed::opening_type(&mut c, "door 3068", Kind::Door, "3 ft", "6 ft 8 in", K).unwrap();
    ed::opening(&mut c, &h.wall, Kind::Door, &n, ed::OnWall::Offset("5 ft"), "0 ft", K).unwrap();
    let text = said(&mut h.job, &mut c);
    has(&text, &[&format!("goes only with window 1 ({old}) removed")]);
    never(&text, &["goes only with the copy's other changes"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn the_clashes_that_go_and_come_are_said_each_by_its_two_things() {
    let mut h = house();
    for y in [4.0, 14.0] {
        ed::runs(&mut h.job, &h.ground, Kind::Pipe, &h.pipe, &[[0.0, y], [10.0, y]], "1 ft", Some(&h.cold), K).unwrap();
    }
    let tank = ed::place(&mut h.job, &h.ground, Kind::Equipment, "Storage tank", [5.0, 4.0], "0 ft", Some([2.0, 2.0, 2.0]), None, K).unwrap();
    let count = |job: &mut Job| building::clash::clashes(job, None).unwrap().in_the_same_space().len();
    assert_eq!(count(&mut h.job), 1);
    let mut c = sent(&mut h.job, "Reyes Plumbing");
    assert!(said(&mut h.job, &mut c).contains("clashes with all taken: none gone, none new"));
    ed::move_by(&mut c, &tank, 0.0, 10.0, K).unwrap();
    let text = said(&mut h.job, &mut c);
    has(&text, &["clashes with all taken: 1 gone, 1 new", "gone  3/4 in cold water and Storage tank", "new   3/4 in cold water and Storage tank"]);
    assert_eq!(count(&mut c), 1);
    has(&all_taken_is_the_copy(&mut h.job, &mut c), &["clashes: 1 gone, 1 new"]);
}

#[test]
fn a_mounting_height_changed_is_one_row_said_and_taken_by_its_name() {
    let mut h = house();
    let mut c = sent(&mut h.job, "Volt Electric");
    let rows: Vec<Vec<String>> = [["Drawn as", "Hangs", "How sure", "Where from"], ["switch", "top 3 ft up", "Known", "our own"], ["panelboard", "top 5 ft up", "Known", "our own"]].map(|r| r.map(String::from).to_vec()).to_vec();
    tables::mounting_heights_in(&mut c, &rows, None).unwrap();
    let list = compare(&mut h.job, &mut c).unwrap();
    let text = list.lines().join("\n");
    assert_eq!(list.changes.len(), 2, "{text}");
    has(&text, &["mounting height, switch: top 4 ft up, Assumed; in the copy top 3 ft up, Known", "mounting height, panelboard: top 6 ft up, Assumed; in the copy top 5 ft up, Known", "by Volt Electric: our own"]);
    never(&text, &["job-0001 (job-0001)", "as the copy has it"]);
    let done = take(&mut h.job, &mut c, &Which::Only(vec!["switch".into()])).unwrap();
    assert_eq!((done.taken.len(), done.left.len()), (1, 1), "{:?}", done.lines());
    let held = |job: &mut Job| tables::mounting_heights_out(job).into_iter().filter(|r| r[0] == "switch" || r[0] == "panelboard").map(|r| r[1].clone()).collect::<Vec<_>>();
    let mut now = held(&mut h.job);
    now.sort();
    assert_eq!(now, ["top 3 ft up", "top 6 ft up"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
    // And a row the job had of its own, put back to the program's: said, taken, and nothing of it left in the job.
    let mut c = sent(&mut h.job, "Volt Electric");
    let back: Vec<Vec<String>> = tables::mounting_heights_out(&mut house().job);
    tables::mounting_heights_in(&mut c, &back, None).unwrap();
    has(&said(&mut h.job, &mut c), &["mounting height, switch: top 3 ft up, Known; in the copy top 4 ft up, Assumed"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
    assert!(!save(&mut h.job).contains("pl::mounting"));
}

#[test]
fn overhead_and_profit_say_the_price_and_not_the_job_cost_twice() {
    let mut h = house();
    let root = h.job.world.get::<Node>(h.job.root()).unwrap().path.clone();
    for (f, v) in [("overhead", "10"), ("profit", "10")] {
        set(&mut h.job, &root, f, None, v, "made-up");
    }
    let mut c = sent(&mut h.job, "Partner");
    set(&mut c, &root, "overhead", None, "20", "made-up too");
    let text = said(&mut h.job, &mut c);
    // 432 x 1.1 x 1.1 = 522.72; 432 x 1.2 x 1.1 = 570.24.
    has(&text, &["overhead: 10 %; in the copy 20 %", "price $522.72 now, $570.24 with this taken"]);
    never(&text, &["job cost $432.00 now, $432.00 with this taken", "job-0001 (job-0001)"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn two_things_of_one_name_on_two_levels_are_named_with_their_level() {
    let mut h = house();
    let kinds = [&h.ground, &h.upper].map(|l| ed::place(&mut h.job, l, Kind::Fixture, "Lavatory", [5.0, 5.0], "0 ft", Some([1.5, 1.5, 0.5]), None, K).unwrap());
    let mut c = sent(&mut h.job, "Reyes Plumbing");
    for p in &kinds {
        ed::move_by(&mut c, p, 1.0, 0.0, K).unwrap();
    }
    let mut names = view::elements(&mut h.job).into_iter().filter(|e| kinds.contains(&e.path)).map(|e| e.name);
    assert_eq!(names.next().unwrap(), names.next().unwrap(), "one name, two levels");
    let text = said(&mut h.job, &mut c);
    has(&text, &[&format!("ground ({})", kinds[0]), &format!("upper ({})", kinds[1])]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}

#[test]
fn what_carries_a_thing_reads_as_a_sentence() {
    let mut h = house();
    set(&mut h.job, &h.wall, "allowance", None, "10", "made-up");
    let mut c = sent(&mut h.job, "Partner");
    set(&mut c, &h.wall, "carry", None, "lines", "");
    let text = said(&mut h.job, &mut c);
    // The allowance is 80 SF at $10 = $800; the lines are $432.
    has(&text, &["in the price at: its allowance; in the copy its lines", "job cost $800.00 now, $432.00 with this taken"]);
    all_taken_is_the_copy(&mut h.job, &mut c);
}
