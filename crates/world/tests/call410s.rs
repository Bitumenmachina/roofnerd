//! Contract 469Y2 (call 495, ruling 7): a yard prices each size, and the job hears it. The job keeps one price a material:
//! prices by size come in as their average by the job's own quantities, and only where every size is quoted. The figures are
//! worked by hand in `demos/yard.md`, y32 on: the sample whole house priced from the starter has 389 studs, 2x6, 10 at an
//! 8 ft wall, 195 at 9 ft and 184 at 10 ft, at $6.85. A made-up job; every name, price and figure is invented.

use buildos_world::editing::Entered;
use buildos_world::export::{self, Lens};
use buildos_world::sample;
use buildos_world::tables::{self, Brought};
use buildos_world::value::{Status, Val};
use buildos_world::{view, Class, Job, Supply};

const STUD: &str = "Stud, 2x6";
const EIGHT: &str = "8'-0\" wall";
const NINE: &str = "9'-0\" wall";
const TEN: &str = "10'-0\" wall";
const YARD: &str = "Tinners Yard (made up)";

/// The sample whole house priced from the starter, made once and read again for each check.
fn house() -> Job {
    static SAVED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let saved = SAVED.get_or_init(|| buildos_world::file::save(&mut sample::house_assembled()));
    buildos_world::file::load(saved).unwrap().0
}

fn how() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up quote" }
}

/// The yard's sheet as it is written: its rows, and none of them changed.
fn sheet(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier)).into_iter().filter(|r| r.iter().any(|c| !c.is_empty())).collect()
}

/// A cell typed on the row of a thing at a size (the first part of its Note; empty: whatever it says): 5 is the price, 1 the quantity.
fn typed(sheet: &mut [Vec<String>], name: &str, size: &str, cell: usize, text: &str) {
    let mut n = 0;
    for r in sheet.iter_mut().filter(|r| r.len() > 4 && r[0] == name && (size.is_empty() || r[4].split(';').next() == Some(size))) {
        r.resize(6, String::new());
        r[cell] = text.into();
        n += 1;
    }
    assert!(n > 0, "no row of {name}, {size}");
}

fn studs(sheet: &mut [Vec<String>], prices: &[(&str, &str)]) {
    for (size, price) in prices {
        typed(sheet, STUD, size, 5, price);
    }
}

fn bring(job: &mut Job, sheet: &[Vec<String>], supplier: Option<&str>) -> Brought {
    tables::prices_in(job, sheet, None, supplier, false, Some(how())).unwrap()
}

fn material(job: &mut Job) -> f64 {
    view::estimate(job).classes.iter().find(|c| c.class == Class::Material).and_then(|c| c.total.value).unwrap()
}

fn supply(job: &mut Job, name: &str) -> Supply {
    let e = job.order.clone().into_iter().find(|e| job.world.get::<buildos_world::components::Node>(*e).is_some_and(|n| n.name == name) && job.world.get::<Supply>(*e).is_some()).unwrap();
    job.world.get::<Supply>(e).unwrap().clone()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

fn refused(b: &Brought) -> Vec<&str> {
    b.not_used.iter().map(|(_, w)| w.as_str()).collect()
}

/// The notes of quantities the yard changed.
fn of_quantity(b: &Brought) -> Vec<&str> {
    b.notes.iter().map(String::as_str).filter(|n| n.contains("the sheet says")).collect()
}

#[test]
fn prices_by_size_are_carried_at_their_average_by_the_jobs_quantities() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let b = bring(&mut job, &s, None);
    // 10 x 6.85 + 195 x 7.60 + 184 x 8.45 = 68.50 + 1,482.00 + 1,554.80 = 3,105.30; over 389 studs $7.98.
    assert_eq!(b.done, ["Stud, 2x6: 3 prices by size; $7.98/EA carried"]);
    assert!(b.not_used.is_empty() && b.held.is_empty() && b.same == 0, "{b:?}");
    let source = "made-up quote: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45; carried by quantity";
    assert_eq!(supply(&mut job, STUD).price, Val { value: Some(7.98), unit: "$/EA".into(), status: Status::Assumed, source: source.into() });
    // 389 x ($7.98 - $6.85) = $439.57.
    assert!(near(material(&mut job) - before, 439.57), "{}", material(&mut job) - before);
    // The same sheet twice: nothing new.
    let again = bring(&mut job, &s, None);
    assert!(again.done.is_empty() && again.same == 1, "{again:?}");
}

#[test]
fn a_named_yards_average_is_its_quote_and_its_source_names_the_yard() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let b = bring(&mut job, &s, Some(YARD));
    assert_eq!(b.done, [format!("Stud, 2x6 from {YARD}: 3 prices by size; $7.98/EA carried")]);
    let held = supply(&mut job, STUD);
    assert_eq!(held.quotes[YARD].value, Some(7.98));
    assert_eq!(held.quotes[YARD].source, format!("{YARD}: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45; carried by quantity; made-up quote"));
    // The estimator's price stands.
    assert_eq!(held.price.value, Some(6.85));
    assert!(near(material(&mut job), before));
}

#[test]
fn a_material_with_no_price_takes_the_yards_average_and_names_the_yard_once() {
    let mut job = house();
    buildos_world::pricelist::set_price(&mut job, STUD, None, None, Entered { status: Status::Unknown, source: "made up: to be quoted" }).unwrap();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let b = bring(&mut job, &s, Some(YARD));
    assert_eq!(b.done, [format!("Stud, 2x6 from {YARD}: 3 prices by size; $7.98/EA carried; the job had no price for it and takes {YARD}'s")]);
    assert_eq!(supply(&mut job, STUD).price.source, format!("{YARD}'s price list: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45; carried by quantity; made-up quote"));
}

#[test]
fn one_price_on_every_size_is_taken_and_said_once() {
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "7.10"), (NINE, "7.10"), (TEN, "$7.10/EA")]);
    let b = bring(&mut job, &s, None);
    assert_eq!(b.done, ["Stud, 2x6: $6.85/EA becomes $7.10/EA"]);
    assert!(b.same == 0 && b.not_used.is_empty(), "{b:?}");
    assert_eq!(supply(&mut job, STUD).price.source, "made-up quote");
    // A far one is held, and said once.
    studs(&mut s, &[(EIGHT, "68.50"), (NINE, "68.50"), (TEN, "68.50")]);
    let b = bring(&mut job, &s, None);
    assert_eq!(b.held.len(), 1, "{:?}", b.held);
}

#[test]
fn a_far_average_is_held_and_says_it_is_one() {
    let mut job = house();
    let mut s = sheet(&mut job);
    // Each row's total typed for its price: 10 x 68.50 + 195 x 1,335.75 + 184 x 1,260.40 = 685.00 + 260,471.25 + 231,913.60 =
    // 493,069.85; over 389 studs $1,267.53, which is 185 times $6.85.
    studs(&mut s, &[(EIGHT, "68.50"), (NINE, "1335.75"), (TEN, "1260.40")]);
    let b = bring(&mut job, &s, None);
    assert!(b.done.is_empty(), "{b:?}");
    assert_eq!(b.held, ["Stud, 2x6: $1,267.53/EA is 185 times the job's $6.85/EA; 3 prices by size, carried by quantity"]);
    assert_eq!(supply(&mut job, STUD).price.value, Some(6.85));
}

#[test]
fn a_size_left_blank_leaves_the_material_unpriced_and_is_named() {
    // Whether the two quoted are at one price or two.
    for (eight, ten) in [("6.85", "8.45"), ("7.10", "7.10")] {
        let mut job = house();
        let mut s = sheet(&mut job);
        studs(&mut s, &[(EIGHT, eight), (TEN, ten)]);
        typed(&mut s, "Wall sheathing", "", 5, "22.00");
        let b = bring(&mut job, &s, None);
        assert_eq!(b.done, ["Wall sheathing: $21.40/sheet becomes $22.00/sheet"]);
        assert_eq!(refused(&b), ["Stud, 2x6: 9'-0\" wall not quoted; not priced from this sheet"]);
        assert_eq!(supply(&mut job, STUD).price.value, Some(6.85));
    }
    // Two of them, and the row of one taken off the sheet altogether.
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85")]);
    s.retain(|r| !(r[0] == STUD && r[4].starts_with(TEN)));
    assert_eq!(refused(&bring(&mut job, &s, None)), ["Stud, 2x6: 9'-0\" wall and 10'-0\" wall not quoted; not priced from this sheet"]);
}

#[test]
fn a_price_that_cannot_be_read_is_not_averaged_round() {
    for (bad, why) in [("call us", "is not a figure"), ("0", "$0.00 is not taken from a list as a price"), ("8.45/LF", "it is bought by the EA and priced by the LF")] {
        let mut job = house();
        let mut s = sheet(&mut job);
        studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, bad)]);
        let b = bring(&mut job, &s, None);
        let r = refused(&b);
        assert!(b.done.is_empty() && r.len() == 2, "{bad}: {b:?}");
        assert!(r.contains(&"Stud, 2x6: 10'-0\" wall not read; not priced from this sheet") && r.iter().any(|x| x.contains(why)), "{bad}: {r:?}");
        assert_eq!(supply(&mut job, STUD).price.value, Some(6.85), "{bad}");
    }
    // The same slip on every size is said once.
    let mut job = house();
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "", 5, "7.00/LF");
    assert_eq!(refused(&bring(&mut job, &s, None)), ["Stud, 2x6: it is bought by the EA and priced by the LF"]);
    // One size at two prices: which is right is not the program's to guess.
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let mut twice = s.iter().find(|r| r[0] == STUD && r[4].starts_with(NINE)).unwrap().clone();
    twice[5] = "7.75".into();
    s.insert(12, twice);
    let b = bring(&mut job, &s, None);
    assert!(b.done.is_empty(), "{b:?}");
    assert_eq!(refused(&b), ["Stud, 2x6, 9'-0\" wall: this list gives that size two prices; neither was used", "Stud, 2x6: 9'-0\" wall not read; not priced from this sheet"]);
}

#[test]
fn prices_by_another_unit_of_the_same_measure_are_carried_in_the_jobs() {
    let mut job = house();
    let mut s = sheet(&mut job);
    // By the thousand: $6,850/M is $6.85 each.
    studs(&mut s, &[(EIGHT, "6850/M"), (NINE, "7.60"), (TEN, "8.45")]);
    assert_eq!(bring(&mut job, &s, None).done, ["Stud, 2x6: 3 prices by size; $7.98/EA carried"]);
    // The heading says each: the average is not read by another heading's unit.
    let mut job = house();
    let h = s.iter().position(|r| r[0] == "What to quote").unwrap();
    s[h][5] = "Price/EA".into();
    assert_eq!(bring(&mut job, &s, None).done, ["Stud, 2x6: 3 prices by size; $7.98/EA carried"]);
}

#[test]
fn a_size_the_job_no_longer_has_says_so_by_its_size() {
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let mut gone = s.iter().find(|r| r[0] == STUD).unwrap().clone();
    gone[4] = "12'-0\" wall; includes 10 % waste".into();
    gone[5] = "11.00".into();
    s.insert(9, gone);
    let b = bring(&mut job, &s, None);
    assert_eq!(refused(&b), ["Stud, 2x6, 12'-0\" wall: the job has none of that size"]);
    assert_eq!(b.done, ["Stud, 2x6: 3 prices by size; $7.98/EA carried"]);
    // Of a material of one size, too.
    let mut job = house();
    let mut s = sheet(&mut job);
    let at = s.iter().position(|r| r[0] == "Plate, 2x6").unwrap();
    s[at][4] = "12 ft; includes 10 % waste".into();
    s[at][5] = "9.00".into();
    let b = bring(&mut job, &s, None);
    assert_eq!(refused(&b), ["Plate, 2x6, 12 ft: the job has none of that size"]);
    assert!(b.done.is_empty(), "{b:?}");
}

#[test]
fn a_quantity_the_yard_changed_is_said_by_its_size() {
    let note = "Stud, 2x6, 8'-0\" wall: the sheet says 12 EA; the job has 10 EA: the quantity is the job's; the price is taken";
    for (nine, ten) in [("6.95", "6.95"), ("7.60", "8.45")] {
        let mut job = house();
        let mut s = sheet(&mut job);
        studs(&mut s, &[(EIGHT, "6.95"), (NINE, nine), (TEN, ten)]);
        typed(&mut s, STUD, EIGHT, 1, "12");
        let b = bring(&mut job, &s, None);
        assert_eq!(b.done.len(), 1, "{b:?}");
        assert_eq!(of_quantity(&b), [note]);
        // As it was written, nothing is said.
        typed(&mut s, STUD, EIGHT, 1, "10");
        assert!(of_quantity(&bring(&mut house(), &s, None)).is_empty());
    }
    // The average is by the job's 10, not the sheet's 12000: (12,000 x 6.85 + ...) would be $6.90.
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    typed(&mut s, STUD, EIGHT, 1, "12000");
    assert_eq!(bring(&mut job, &s, None).done, ["Stud, 2x6: 3 prices by size; $7.98/EA carried"]);
    // A window at one price on every size.
    let mut job = house();
    let mut s = sheet(&mut job);
    typed(&mut s, "Window unit", "", 5, "1000.00");
    typed(&mut s, "Window unit", "3'-0\" x 4'-0\"", 1, "5");
    let b = bring(&mut job, &s, None);
    assert_eq!(of_quantity(&b), ["Window unit, 3'-0\" x 4'-0\": the sheet says 5 EA; the job has 4 EA: the quantity is the job's; the price is taken"]);
}

/// The sheet as it went out before contract 469Y: one row a material with no size in its Note, and a window or a door by the
/// words its size was in then, `3' 0" × 4' 0"`.
fn as_before(sheet: Vec<Vec<String>>) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    for mut r in sheet {
        if r.len() > 4 && (r[0].starts_with("Stud, ") || r[0].starts_with("Rafter, ")) {
            if let Some(had) = out.iter_mut().find(|h| h[0] == r[0]) {
                had[1] = (had[1].parse::<f64>().unwrap() + r[1].parse::<f64>().unwrap()).to_string();
                continue;
            }
            r[4] = "includes 10 % waste".into();
        } else if r.len() > 4 && r[4].contains("\" x ") {
            let size = r[4].split([',', ';']).next().unwrap().replace("'-", "' ").replace(" x ", " × ");
            r[4] = size;
        } else if r.len() > 4 && r[0] == "Plate, 2x6" {
            r[4] = "includes 10 % waste".into();
        }
        out.push(r);
    }
    out
}

#[test]
fn a_sheet_written_before_the_sizes_comes_back_as_it_did() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = as_before(sheet(&mut job));
    typed(&mut s, STUD, "", 5, "7.10");
    typed(&mut s, "Plate, 2x6", "", 5, "12.00");
    let b = bring(&mut job, &s, None);
    assert!(b.done.contains(&"Stud, 2x6: $6.85/EA becomes $7.10/EA".to_string()) && b.done.len() == 2 && b.not_used.is_empty(), "{b:?}");
    assert!(of_quantity(&b).is_empty(), "{:?}", b.notes);
    // 389 studs x $0.25 = $97.25, and 66 plates x ($12.00 - $13.60) = -$105.60.
    assert_eq!(supply(&mut job, STUD).price.value, Some(7.10));
    assert!(near(material(&mut job) - before, -8.35), "{}", material(&mut job) - before);
    // A quantity changed on the one row is set against the whole.
    let mut job = house();
    typed(&mut s, STUD, "", 1, "400");
    let b = bring(&mut job, &s, None);
    assert_eq!(of_quantity(&b), ["Stud, 2x6: the sheet says 400 EA; the job has 389 EA: the quantity is the job's; the price is taken"]);
}

/// A door's size now says its hand ("2'-8" x 6'-8", hand not said"); the old words had none.
#[test]
fn the_old_words_of_a_doors_size_find_its_rows() {
    const DOOR: &str = "Interior door, prehung";
    let mut job = house();
    let mut s = as_before(sheet(&mut job));
    let old: Vec<String> = s.iter().filter(|r| r[0] == DOOR).map(|r| r[4].clone()).collect();
    assert_eq!(old, ["2' 8\" × 6' 8\"", "2' 6\" × 6' 8\""]);
    typed(&mut s, DOOR, &old[0], 5, "310");
    typed(&mut s, DOOR, &old[1], 5, "240");
    typed(&mut s, DOOR, &old[1], 1, "5");
    let b = bring(&mut job, &s, None);
    assert!(b.not_used.is_empty() && b.held.is_empty(), "{b:?}");
    assert_eq!(b.done.len(), 2, "{:?}", b.done);
    assert!(b.done.iter().all(|d| d.contains("set on its 4 lines")), "{:?}", b.done);
    assert_eq!(of_quantity(&b).len(), 1, "{:?}", b.notes);
    assert!(of_quantity(&b)[0].contains("the sheet says 5 EA; the job has 4 EA"), "{:?}", b.notes);
}

#[test]
fn the_old_words_of_a_windows_size_find_its_rows() {
    let mut job = house();
    let mut s = as_before(sheet(&mut job));
    let old: Vec<String> = s.iter().filter(|r| r[0] == "Window unit").map(|r| r[4].clone()).collect();
    assert_eq!(old.len(), 6, "{old:?}");
    assert!(old.contains(&"3' 0\" × 4' 0\"".to_string()), "{old:?}");
    for (i, size) in old.iter().enumerate() {
        typed(&mut s, "Window unit", size, 5, &format!("{}", 1000 + i));
    }
    typed(&mut s, "Window unit", "3' 0\" × 4' 0\"", 1, "5");
    let b = bring(&mut job, &s, None);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    assert_eq!(b.done.len(), 6, "{:?}", b.done);
    assert!(b.done.iter().any(|d| d.contains("3' 0\" × 4' 0\"") && d.contains("set on its 4 lines")), "{:?}", b.done);
    assert_eq!(of_quantity(&b).len(), 1, "{:?}", b.notes);
    assert!(of_quantity(&b)[0].contains("the sheet says 5 EA; the job has 4 EA"), "{:?}", b.notes);
    // A size the job has not, in the old words, still says so.
    typed(&mut s, "Window unit", "3' 0\" × 4' 0\"", 4, "9' 0\" × 4' 0\"");
    let b = bring(&mut house(), &s, None);
    assert_eq!(refused(&b), ["Window unit, 9' 0\" × 4' 0\": the job has none of that size"]);
}
