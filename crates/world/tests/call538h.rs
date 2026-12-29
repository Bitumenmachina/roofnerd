//! Call 539, contract 538H: a rate on a room stands in for the lines worked out from the room's own size, and no more. The figures are
//! worked by hand in demos/allowancefor.md, on the assembled sample house; every dollar of it is made up.

use buildos_world::components::Carry;
use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::export::{self, values};
use buildos_world::owner::proposal;
use buildos_world::value::Status;
use buildos_world::*;

const KITCHEN: &str = "room-0040";
const LIVING: &str = "room-0039";
const MADE_UP: Entered = Entered { status: Status::Known, source: "made-up" };
/// What the kitchen has with a quantity of its own: 8,200 + 14,800 + 4,600 + 896 = 28,496.00.
const ITS_OWN: [(&str, f64); 4] = [("Kitchen appliances", 8200.0), ("Cabinets", 14800.0), ("Countertops", 4600.0), ("Set the cabinets and tops", 896.0)];

fn house(allowances: &[(&str, &str)]) -> Job {
    // Made once, and every test works on a copy of its file.
    static MADE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let made = MADE.get_or_init(|| file::save(&mut sample::house_assembled()));
    let (mut job, _) = file::load(made).unwrap();
    for (room, rate) in allowances {
        set(&mut job, room, "allowance", rate);
    }
    job
}

#[track_caller]
fn set(job: &mut Job, path: &str, field: &str, value: &str) {
    job.set(path, field, Some(value), Status::Known, "made-up").unwrap();
    job.derive();
}

fn line(job: &mut Job, path: &str, what: &str, of: &str, price: Option<&str>) {
    job.add_line(path, what, of, Some(Class::Material), false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

fn page(job: &mut Job) -> String {
    proposal(job, "2026-12-28").text().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn figure(job: &mut Job, path: &str, name: &str) -> Option<f64> {
    let e = job.find(path).unwrap();
    job.world.get::<Priced>(e)?.0.get(name)?.value
}

/// A room 20 ft x 10 ft outside to outside, 19.5 x 9.5 = 185.25 SF, 58 LF round.
fn den() -> (Job, String) {
    let mut job = Job::new("One room (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [0.0, 10.0]], true, Top::Height("9 ft"), MADE_UP).unwrap();
    let den = ed::room(&mut job, &level, "Den", [5.0, 5.0], MADE_UP).unwrap();
    job.derive();
    set(&mut job, &den, "allowance", "10");
    (job, den)
}

#[test]
fn cabinets_tops_and_appliances_stay_in_the_price() {
    let bare = view::estimate(&mut house(&[]));
    assert_eq!((bare.job_cost.value, bare.price.value), (Some(355347.19), Some(422152.46)));
    let est = view::estimate(&mut house(&[(KITCHEN, "8")]));
    // 156.816 SF at $8.00 is 1,254.53, in place of 2,482.77 of floor, base and ceiling: 1,228.24 of cost less.
    assert_eq!(est.allowances.value, Some(1254.53));
    assert_eq!(est.job_cost.value, Some(354118.95));
    // 354,118.95 + 35,411.90 + 31,162.47 = 420,693.32 (it read 386,840.07).
    assert_eq!(est.price.value, Some(420693.32));
    let its: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.path == KITCHEN).collect();
    let in_it: Vec<(&str, f64)> = its.iter().filter(|l| l.in_the_price()).map(|l| (l.description.as_str(), l.amount.value.unwrap())).collect();
    assert_eq!(in_it, ITS_OWN);
    assert_eq!(its.iter().filter(|l| l.under_allowance).count(), 13);
    assert_eq!(est.under_allowance(|l| l.path == KITCHEN).value, Some(2482.77));
}

#[test]
fn the_over_and_the_carry_are_of_the_rooms_own_size_alone() {
    let mut job = house(&[(KITCHEN, "8")]);
    assert_eq!(figure(&mut job, KITCHEN, "difference"), Some(1228.24));
    // What all its lines come to is what it was.
    assert_eq!(figure(&mut job, KITCHEN, "detail"), Some(30978.77));
    let said = view::pricing(&mut job).elements.into_iter().find(|e| e.path == KITCHEN).unwrap();
    assert_eq!(said.carry, Some(Carry::Allowance));
    let said = said.carry_said().unwrap();
    assert!(said.contains("$1,228.24 over it") && said.contains("4 lines of their own quantity") && said.contains("$28,496.00"), "{said}");
    set(&mut job, KITCHEN, "carry", "lines");
    assert_eq!(view::estimate(&mut job).price.value, Some(422152.46));
    let est = view::estimate(&mut job);
    assert!(est.carried_by_lines[0].contains("$2,482.77: ~$1,228.24 over its allowance of $1,254.53"), "{:?}", est.carried_by_lines);
    assert!(est.carried_by_lines[0].contains("4 lines of their own quantity"), "{:?}", est.carried_by_lines);
}

#[test]
fn the_page_buys_the_cabinets_and_never_sets_them_against_the_allowance() {
    let page = page(&mut house(&[(KITCHEN, "8")]));
    let (buying, rest) = page.split_once("What you are buying").unwrap().1.split_once("The work, by part").unwrap();
    for what in ["Kitchen appliances", "Cabinets", "Countertops"] {
        assert!(buying.contains(what), "{what} is bought: {buying}");
    }
    let chosen = rest.split_once("Chosen:").unwrap().1.split_once("Allowance $1,254.53; chosen").unwrap().0;
    assert_eq!(chosen.trim(), "Hardwood flooring, Underlayment paper, Base and trim, Gypsum board, Joint compound, Joint tape, Board screws, Primer, Paint");
    // 1,228.24 + 122.82 + 108.08.
    assert!(rest.contains("With overhead and profit, $1,459.14 more than the price, if what is chosen stays"), "{rest}");
    assert!(!page.contains("$35,312.39"), "{page}");
}

#[test]
fn over_and_under_read_the_way_the_money_goes() {
    // 614.7188 SF at $30.00 is 18,441.56; its lines come to 9,323.54: 9,118.02 + 911.80 + 802.39 under.
    let mut job = house(&[(LIVING, "30")]);
    let said = page(&mut job);
    assert!(said.contains("Price $432,984.67") && said.contains("With overhead and profit, $10,832.21 less than the price, if what is chosen stays"), "{said}");
    assert!(!said.contains("not in this price yet") && !said.contains("an allowance: see below"), "{said}");
    set(&mut job, LIVING, "carry", "lines");
    let said = page(&mut job);
    assert!(said.contains("Price $422,152.46") && said.contains("What is chosen is in the price: with overhead and profit, $10,832.21 less than its allowance"), "{said}");
    // At $8.00 it is 4,405.79 + 440.58 + 387.71 over, and the head says so beside the price.
    let said = page(&mut house(&[(LIVING, "8")]));
    let head = said.split("What you are buying").next().unwrap();
    assert!(head.contains("Price $416,918.38 $5,234.08 more than the price for what is over an allowance: see below"), "{head}");
    // Two are added up: 5,234.08 + 1,459.14.
    let said = page(&mut house(&[(LIVING, "8"), (KITCHEN, "8")]));
    assert!(said.split("What you are buying").next().unwrap().contains("$6,693.22 more than the price for what is over 2 allowances: see below"), "{said}");
}

#[test]
fn why_the_other_parts_moved_is_said_once() {
    let said = page(&mut house(&[(KITCHEN, "8"), (LIVING, "8")]));
    assert_eq!(said.matches("Overhead and profit are in the price, not in the allowances: they are shared over the other parts").count(), 1, "{said}");
    assert!(!page(&mut house(&[])).contains("shared over"));
}

/// A room with only lines of its own size is priced as it was before this contract: these figures were read off the program at 99b9c3fb.
#[test]
fn a_room_with_only_its_own_size_lines_is_as_it_was() {
    let mut job = house(&[(LIVING, "8")]);
    let est = view::estimate(&mut job);
    assert_eq!((est.job_cost.value, est.price.value, est.allowances.value), (Some(350941.40), Some(416918.38), Some(4917.75)));
    assert_eq!((figure(&mut job, LIVING, "detail"), figure(&mut job, LIVING, "difference")), (Some(9323.54), Some(4405.79)));
    assert_eq!(est.allowances_standing, ["living room's allowance of $4,917.75 stands: every line priced, ~$9,323.54, ~$4,405.79 over it; its lines are in no total until they carry it"]);
}

#[test]
fn a_line_without_a_price_keeps_the_allowance_only_where_it_is_for_it() {
    // A cabinet with no price is not under the allowance: it is left out of the price by name, and the floor's lines can carry.
    let (mut job, den) = den();
    line(&mut job, &den, "Tile flooring", "floor_area", Some("9"));
    line(&mut job, &den, "Cabinets", "3", None);
    let est = view::estimate(&mut job);
    assert_eq!(est.job_cost.value, Some(1852.5));
    assert!(est.job_cost.left_out.iter().any(|l| l.0.contains("Cabinets")), "{:?}", est.job_cost.left_out);
    set(&mut job, &den, "carry", "lines");
    assert_eq!(view::estimate(&mut job).job_cost.value, Some(1667.25)); // 185.25 x 9.00
}

#[test]
fn nothing_of_its_own_size_cannot_carry_the_room() {
    // 3 at $100.00 beside 1,852.50. Told to carry the room, the cabinets would take the allowance out and put nothing in.
    let (mut job, den) = den();
    line(&mut job, &den, "Cabinets", "3", Some("100"));
    assert_eq!(view::estimate(&mut job).job_cost.value, Some(2152.5));
    let why = job.set(&den, "carry", Some("lines"), Status::Known, "").unwrap_err();
    assert!(why.contains("no line worked from its own size that is on") && why.contains("It stays at its allowance"), "{why}");
    assert_eq!(view::pricing(&mut job).allowances_alone(), None);
    let est = view::estimate(&mut job);
    assert_eq!(est.allowances_over_said(), "1 thing carried at an allowance");
    assert_eq!(est.allowances_standing, ["Den's allowance of $1,852.50 stands, with no line under it; 1 line of its own quantity, $300.00, is in the price as well"]);
}

#[test]
fn the_line_from_the_rooms_size_is_told_by_what_its_quantity_names() {
    // By its floor, its base, its walls and a formula on any of them: under it. A count, a typed length and the receptacles: not.
    let (mut job, den) = den();
    let under = [("A", "floor_area"), ("B", "base_run"), ("C", "wall_area"), ("D", "perimeter * 2"), ("E", "0.5 * floor_area")];
    let own = [("F", "3"), ("G", "2 + 1"), ("H", "receptacles")];
    for (what, of) in under.iter().chain(&own) {
        line(&mut job, &den, what, of, Some("1"));
    }
    let est = view::estimate(&mut job);
    let is = |w: bool| est.lines.iter().filter(|l| l.under_allowance == w).map(|l| l.description.as_str()).collect::<Vec<_>>();
    assert_eq!((is(true), is(false)), (vec!["A", "B", "C", "D", "E"], vec!["F", "G", "H"]));
}

#[test]
fn a_floor_typed_by_the_foot_beside_the_rooms_allowance_is_said() {
    let (mut job, den) = den();
    line(&mut job, &den, "Hardwood flooring", "180", Some("9"));
    let twice = view::pricing(&mut job).twice_allowances;
    assert_eq!(twice, ["may be counted twice: Den's allowance ($1,852.50) and Hardwood flooring ($1,620.00), at a quantity of its own on the same room: both are in the price; if they are the same work, take one of the two off"]);
}

#[test]
fn a_wall_with_a_typed_line_is_as_it_was() {
    // A rate on a wall stands in for all that is on it, as before: the ruling is a room's.
    let (mut job, _) = den();
    let wall = view::elements(&mut job).into_iter().find(|e| e.kind == Kind::Wall).unwrap().path;
    set(&mut job, &wall, "allowance", "5");
    line(&mut job, &wall, "Mirror", "1", Some("200"));
    assert!(view::estimate(&mut job).lines.iter().all(|l| l.under_allowance));
}

#[test]
fn the_workbook_and_the_estimate_say_one_price() {
    let cells: Vec<String> = values(&export::estimate_out(&mut house(&[(KITCHEN, "8")]), true)).into_iter().flatten().collect();
    assert!(cells.iter().any(|c| c == "420693.32"), "the workbook's Price");
    assert!(cells.iter().any(|c| c.contains("4 lines of their own quantity")), "and what is in it beside the allowance");
}
