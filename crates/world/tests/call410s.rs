//! Contract 469Y2 (call 495, ruling 7): a yard prices each size, and the job hears it. Since call 533 each size keeps
//! its own price, and no average is stored; a size not quoted keeps what it had. (Some names here are from when the job kept one
//! price a material, the average by its own quantities.) The figures are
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

/// A party's prices of the studs at their three sizes, the job's own where no party is named.
fn three(supply: &Supply, whose: Option<&str>) -> [Option<f64>; 3] {
    [EIGHT, NINE, TEN].map(|size| supply.sizes(whose).and_then(|s| s.get(size)).and_then(|v| v.value))
}

/// The notes of quantities the yard changed.
fn of_quantity(b: &Brought) -> Vec<&str> {
    b.notes.iter().map(String::as_str).filter(|n| n.contains(": asked ")).collect()
}

#[test]
fn prices_by_size_are_carried_at_their_average_by_the_jobs_quantities() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let b = bring(&mut job, &s, None);
    // 10 x 6.85 + 195 x 7.60 + 184 x 8.45 = 68.50 + 1,482.00 + 1,554.80 = 3,105.30.
    assert_eq!(b.done, ["Stud, 2x6: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45"]);
    assert!(b.not_used.is_empty() && b.held.is_empty() && b.same == 0, "{b:?}");
    let held = supply(&mut job, STUD);
    assert_eq!(three(&held, None), [Some(6.85), Some(7.60), Some(8.45)]);
    assert_eq!(held.sizes(None).unwrap()[NINE], Val { value: Some(7.60), unit: "$/EA".into(), status: Status::Assumed, source: "made-up quote".into() });
    // What is under them is the first size's, and prices no line: no average is stored.
    assert_eq!(held.price.value, Some(6.85));
    // The yard's rows to the cent, less 389 x 6.85 = $2,664.65: $440.65.
    assert!(near(material(&mut job) - before, 440.65), "{}", material(&mut job) - before);
    // The same sheet twice: nothing new.
    let again = bring(&mut job, &s, None);
    assert!(again.done.is_empty() && again.same == 3, "{again:?}");
}

#[test]
fn a_named_yards_average_is_its_quote_and_its_source_names_the_yard() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let b = bring(&mut job, &s, Some(YARD));
    assert_eq!(b.done, [format!("Stud, 2x6 from {YARD}: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45")]);
    let held = supply(&mut job, STUD);
    assert_eq!(three(&held, Some(YARD)), [Some(6.85), Some(7.60), Some(8.45)]);
    assert_eq!(held.sizes(Some(YARD)).unwrap()[NINE].source, "made-up quote");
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
    assert_eq!(b.done, [format!("Stud, 2x6 from {YARD}: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45; the job had no price for it and takes {YARD}'s")]);
    let held = supply(&mut job, STUD);
    assert_eq!(three(&held, None), [Some(6.85), Some(7.60), Some(8.45)]);
    assert_eq!(held.sizes(None).unwrap()[TEN].source, format!("{YARD}'s price list: made-up quote"));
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
    // 493,069.85; over 389 studs $1,267.5317, which is 185 times $6.85.
    studs(&mut s, &[(EIGHT, "68.50"), (NINE, "1335.75"), (TEN, "1260.40")]);
    let b = bring(&mut job, &s, None);
    assert!(b.done.is_empty(), "{b:?}");
    assert_eq!(b.held, ["Stud, 2x6: $1,267.5317/EA is 185 times the job's $6.85/EA; its prices by size, together"]);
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
        // The size left blank keeps the job's own $6.85, and says so: it takes no other size's (call 533).
        assert_eq!(b.done, [format!("Stud, 2x6: 2 prices by size: 8'-0\" wall ${eight}, 10'-0\" wall ${ten}; 9'-0\" wall $6.85 as before"), "Wall sheathing: $21.40/sheet becomes $22.00/sheet".to_string()]);
        assert!(refused(&b).is_empty(), "{b:?}");
        assert_eq!(three(&supply(&mut job, STUD), None), [eight.parse().ok(), Some(6.85), ten.parse().ok()]);
    }
    // Two of them, and the row of one taken off the sheet altogether.
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85")]);
    s.retain(|r| !(r[0] == STUD && r[4].starts_with(TEN)));
    let b = bring(&mut job, &s, Some(YARD));
    assert_eq!(b.done, [format!("Stud, 2x6 from {YARD}: 1 price by size: 8'-0\" wall $6.85; no price for 9'-0\" wall and 10'-0\" wall")]);
    assert_eq!(three(&supply(&mut job, STUD), Some(YARD)), [Some(6.85), None, None]);
}

#[test]
fn a_price_that_cannot_be_read_is_not_averaged_round() {
    for (bad, why) in [("call us", "is not a figure"), ("0", "$0.00 is not taken from a list as a price"), ("8.45/LF", "it is bought by the EA and priced by the LF")] {
        let mut job = house();
        let mut s = sheet(&mut job);
        studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, bad)]);
        let b = bring(&mut job, &s, None);
        let r = refused(&b);
        assert_eq!(b.done, ["Stud, 2x6: 2 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60; 10'-0\" wall $6.85 as before"], "{bad}: {b:?}");
        assert!(r.len() == 1 && r[0].contains(why), "{bad}: {r:?}");
        assert_eq!(three(&supply(&mut job, STUD), None), [Some(6.85), Some(7.60), Some(6.85)], "{bad}");
    }
    // The same slip on every size is said once.
    let mut job = house();
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "", 5, "7.00/LF");
    // Each of its rows is not used, and each says why (call 533: the counts are of rows).
    assert_eq!(refused(&bring(&mut job, &s, None)), ["Stud, 2x6: it is bought by the EA and priced by the LF"; 3]);
    // One size at two prices: which is right is not the program's to guess.
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    let mut twice = s.iter().find(|r| r[0] == STUD && r[4].starts_with(NINE)).unwrap().clone();
    twice[5] = "7.75".into();
    s.insert(12, twice);
    let b = bring(&mut job, &s, None);
    assert_eq!(b.done, ["Stud, 2x6: 2 prices by size: 8'-0\" wall $6.85, 10'-0\" wall $8.45; 9'-0\" wall $6.85 as before"], "{b:?}");
    assert_eq!(refused(&b), ["Stud, 2x6, 9'-0\" wall: this list gives that size two prices; neither was used"; 2]);
}

#[test]
fn prices_by_another_unit_of_the_same_measure_are_carried_in_the_jobs() {
    let mut job = house();
    let mut s = sheet(&mut job);
    // By the thousand: $6,850/M is $6.85 each.
    studs(&mut s, &[(EIGHT, "6850/M"), (NINE, "7.60"), (TEN, "8.45")]);
    assert_eq!(bring(&mut job, &s, None).done, ["Stud, 2x6: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45; $6,850.00/M taken as $6.85/EA"]);
    // The heading says each: the average is not read by another heading's unit.
    let mut job = house();
    let h = s.iter().position(|r| r[0] == "What to quote").unwrap();
    s[h][5] = "Price/EA".into();
    assert_eq!(bring(&mut job, &s, None).done, ["Stud, 2x6: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45; $6,850.00/M taken as $6.85/EA"]);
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
    assert_eq!(refused(&b), ["Stud, 2x6, 12'-0\" wall: the job has none of that size; it asks 8'-0\" wall, 9'-0\" wall and 10'-0\" wall"]);
    assert_eq!(b.done, ["Stud, 2x6: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45"]);
    // Of a material of one size, too.
    let mut job = house();
    let mut s = sheet(&mut job);
    let at = s.iter().position(|r| r[0] == "Plate, 2x6").unwrap();
    s[at][4] = "12 ft; includes 10 % waste".into();
    s[at][5] = "9.00".into();
    let b = bring(&mut job, &s, None);
    assert_eq!(refused(&b), ["Plate, 2x6, 12 ft: the job has none of that size; it asks 16 ft"]);
    assert!(b.done.is_empty(), "{b:?}");
}

#[test]
fn a_quantity_the_yard_changed_is_said_by_its_size() {
    let note = "Stud, 2x6, 8'-0\" wall: asked 10, quoted on 12 EA: the quantity is the job's; the price is taken";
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
    // The money is by the job's 10, not the sheet's 12000.
    let mut job = house();
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    typed(&mut s, STUD, EIGHT, 1, "12000");
    assert_eq!(bring(&mut job, &s, None).done, ["Stud, 2x6: 3 prices by size: 8'-0\" wall $6.85, 9'-0\" wall $7.60, 10'-0\" wall $8.45"]);
    // A window at one price on every size.
    let mut job = house();
    let mut s = sheet(&mut job);
    typed(&mut s, "Window unit", "", 5, "1000.00");
    typed(&mut s, "Window unit", "3'-0\" x 4'-0\"", 1, "5");
    let b = bring(&mut job, &s, None);
    assert_eq!(of_quantity(&b), ["Window unit, 3'-0\" x 4'-0\": asked 4, quoted on 5 EA: the quantity is the job's; the price is taken"]);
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
    assert!(b.done == ["Plate, 2x6: $13.60/piece becomes $12.00/piece"], "{b:?}");
    // The studs' one row says no size, and the job asks three: not used (call 538; it was taken on all 389 before).
    assert_eq!(refused(&b), ["Stud, 2x6: its row says no size; the job asks 8'-0\" wall, 9'-0\" wall and 10'-0\" wall"]);
    assert!(of_quantity(&b).is_empty(), "{:?}", b.notes);
    // 66 plates x ($12.00 - $13.60) = -$105.60.
    assert_eq!(supply(&mut job, STUD).price.value, Some(6.85));
    assert!(near(material(&mut job) - before, -105.60), "{}", material(&mut job) - before);
    // A quantity changed on the one row is set against the whole.
    let mut job = house();
    typed(&mut s, "Joist, 2x10", "", 1, "40");
    typed(&mut s, "Joist, 2x10", "", 5, "25.00");
    let b = bring(&mut job, &s, None);
    assert_eq!(of_quantity(&b), ["Joist, 2x10: asked 32, quoted on 40 EA: the quantity is the job's; the price is taken"]);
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
    assert!(of_quantity(&b)[0].contains("asked 4, quoted on 5 EA"), "{:?}", b.notes);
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
    assert!(of_quantity(&b)[0].contains("asked 4, quoted on 5 EA"), "{:?}", b.notes);
    // A size the job has not, in the old words, still says so.
    typed(&mut s, "Window unit", "3' 0\" × 4' 0\"", 4, "9' 0\" × 4' 0\"");
    let b = bring(&mut house(), &s, None);
    assert_eq!(refused(&b), ["Window unit, 9' 0\" × 4' 0\": the job has none of that size"]);
}

// ---- What two judges found on the yard's sheet (judgment-four-1226 piece 4, judgment-parties-1226 7, 9 and 13) ----

/// The rows of a thing, its Note beside how sure it reads.
fn rows_of<'a>(s: &'a [Vec<String>], name: &str) -> Vec<(&'a str, &'a str)> {
    s.iter().filter(|r| r.len() > 4 && r[0] == name).map(|r| (r[3].as_str(), r[4].as_str())).collect()
}

/// 4.1: ten 8 ft studs priced were 389 studs priced, "nothing is set for them" and an earlier price the yard never gave.
#[test]
fn a_price_on_one_size_is_not_put_on_the_others() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = sheet(&mut job);
    studs(&mut s, &[(EIGHT, "9")]);
    let b = bring(&mut job, &s, Some("North Yard"));
    assert_eq!(b.done, ["Stud, 2x6 from North Yard: 1 price by size: 8'-0\" wall $9.00; no price for 9'-0\" wall and 10'-0\" wall"]);
    assert!(refused(&b).is_empty(), "{b:?}");
    assert!(!b.notes.iter().any(|n| n.contains("earlier price")), "{:?}", b.notes);
    assert_eq!(material(&mut job), before);
    // What it did price is kept at its size, and it stays in the saved job.
    let mut job = buildos_world::file::load(&buildos_world::file::save(&mut job)).unwrap().0;
    assert_eq!(three(&supply(&mut job, STUD), Some("North Yard")), [Some(9.0), None, None]);
    // The rest quoted, each is that yard's price; and a part of a sheet after that leaves the sizes it does not price as they were.
    studs(&mut s, &[(EIGHT, "6.85"), (NINE, "7.60"), (TEN, "8.45")]);
    assert_eq!(bring(&mut job, &s, Some("North Yard")).done.len(), 1);
    studs(&mut s, &[(EIGHT, "9"), (NINE, ""), (TEN, "")]);
    let b = bring(&mut job, &s, Some("North Yard"));
    assert!(refused(&b).is_empty(), "{b:?}");
    assert_eq!(three(&supply(&mut job, STUD), Some("North Yard")), [Some(9.0), Some(7.60), Some(8.45)]);
}

/// The lead's ruling on 469Y2: a size at more than three times another's is carried as typed, and asked about in one line.
#[test]
fn a_size_at_over_three_times_anothers_is_carried_and_asked_about() {
    let mut job = house();
    let mut s = sheet(&mut job);
    // The ten 8 ft studs' total typed for their price: 10 x 68.50 = $685.00 and not $68.50.
    studs(&mut s, &[(EIGHT, "68.50"), (NINE, "7.60"), (TEN, "8.45")]);
    let b = bring(&mut job, &s, None);
    assert!(b.held.is_empty() && b.not_used.is_empty(), "{b:?}");
    assert_eq!(b.done, ["Stud, 2x6: 3 prices by size: 8'-0\" wall $68.50, 9'-0\" wall $7.60, 10'-0\" wall $8.45"]);
    let row = s.iter().position(|r| r.len() > 4 && r[0] == STUD).unwrap() + 1;
    let asked: Vec<&String> = b.notes.iter().filter(|n| n.contains("total typed")).collect();
    assert_eq!(asked, [&format!("row {row}: Stud, 2x6, 8'-0\" wall at $68.50/EA is over 3 times 9'-0\" wall at $7.60/EA: was a row's total typed?")]);
    // Three times is not over it.
    studs(&mut s, &[(EIGHT, "22.80")]);
    assert!(!bring(&mut house(), &s, None).notes.iter().any(|n| n.contains("total typed")));
}

/// 4.6: a counter's quantity, to two places at most, with the estimate's own as it was; a sheet sent with four places is not
/// a sheet the yard changed.
#[test]
fn a_quantity_is_written_as_a_counter_writes_it() {
    let mut job = house();
    let mut s = sheet(&mut job);
    let head = s.iter().position(|r| r[0] == "What to quote").unwrap();
    let of = |s: &[Vec<String>], name: &str| s.iter().find(|r| r[0] == name).unwrap()[1].clone();
    assert_eq!(["Hardwood flooring", "Drywall screws", "Bar, #4", "Lap siding"].map(|n| of(&s, n)), ["2053.69", "17.43", "510.35", "2085.05"]);
    for r in s[head + 1..].iter().filter(|r| r.len() > 4 && r[1].parse::<f64>().is_ok()) {
        assert!(r[1].split_once('.').is_none_or(|(_, places)| places.len() <= 2 && !buildos_world::export::sold_whole(&r[2])), "{r:?}");
    }
    // The lines have their own figures still, and each row is within half a hundredth of its lines.
    let est = view::estimate(&mut job);
    let floor: f64 = est.lines.iter().filter(|l| l.material.as_deref() == Some("Hardwood flooring")).filter_map(|l| l.priced.value).sum();
    assert!((floor - 2053.6852).abs() < 1e-3 && (floor - 2053.69).abs() <= 0.005, "{floor}");
    typed(&mut s, "Hardwood flooring", "", 5, "7.95");
    typed(&mut s, "Hardwood flooring", "", 1, "2053.6852");
    assert!(of_quantity(&bring(&mut job, &s, None)).is_empty());
    typed(&mut s, "Hardwood flooring", "", 5, "7.96");
    typed(&mut s, "Hardwood flooring", "", 1, "2053.7");
    assert_eq!(of_quantity(&bring(&mut job, &s, None)), ["Hardwood flooring: asked 2053.69, quoted on 2053.7 SF: the quantity is the job's; the price is taken"]);
}

/// 4.3: 26 openings, two plies each, are 52 cuts of 3 ft to 5'-3" out of 8 ft sticks; 52 pieces at 8 ft would be 416 LF.
#[test]
fn a_header_says_its_cuts_and_not_so_many_sticks() {
    let mut job = house();
    let s = sheet(&mut job);
    assert_eq!(rows_of(&s, "Header"), [("Assumed", "2x10, 8 ft; 52 cuts from 8 ft, the longest 5'-3\"")]);
    // One ridge board of 12 ft is one 12 ft stick; a hip of 22'-6" is asked of the yard.
    assert_eq!(rows_of(&s, "Ridge board, 2x10"), [("Known", "12 ft; 1 piece")]);
    assert_eq!(rows_of(&s, "Hip rafter, 2x10"), [("Known", "over 20 ft: ask the yard; 4 pieces; longest 22'-6\"")]);
}

/// 4.5: what is to verify, or has no hand said, is not Known; what has nothing to verify stays as it was.
#[test]
fn a_row_with_something_to_verify_does_not_read_known() {
    let mut job = house();
    let s = sheet(&mut job);
    let asks = |note: &str| note.contains("to verify on site") || note.contains("hand not said");
    let of: Vec<&Vec<String>> = s.iter().filter(|r| r.len() > 4 && asks(&r[4])).collect();
    assert_eq!(of.len(), 5, "{of:?}");
    assert!(of.iter().all(|r| r[3] == "Assumed"), "{of:?}");
    assert!(rows_of(&s, "Window unit").iter().all(|r| r.0 == "Known"));
}

/// Parties 13: the builder's working notes stay with the builder; the size, the waste and what was rounded go.
#[test]
fn the_builders_working_notes_are_not_on_the_yards_sheet() {
    let mut job = house();
    let on: Vec<String> = view::estimate(&mut job).lines.iter().map(|l| l.quantity.note.clone()).filter(|n| !n.is_empty()).collect();
    assert!(on.iter().any(|n| n.contains("say which way")) && on.iter().any(|n| n.contains("set against the walls")), "the estimate has them still");
    let s = sheet(&mut job);
    for r in s.iter().filter(|r| r.len() > 4) {
        assert!(!["say which way", "less 6.3 ft", "a count is whole", "not in this count", "left out"].iter().any(|w| r[4].contains(w)), "{r:?}");
    }
    assert_eq!(rows_of(&s, "Base and trim"), [("Known", "")]);
    assert_eq!(rows_of(&s, "Joist, 2x10"), [("Assumed", "over 20 ft: ask the yard; longest 28'-6\"")]);
    assert_eq!(rows_of(&s, "Concrete, 4 in slab"), [("Assumed", "includes 5 % waste; 14.9625 CY worked out")]);
}

/// Parties 7: six sizes of window, each at the yard's price for it, beside the builder's $1,080.00.
#[test]
fn a_yards_window_prices_are_kept_as_its_quote_where_the_lines_have_a_price() {
    let mut job = house();
    let before = material(&mut job);
    let mut s = sheet(&mut job);
    for (size, x) in [("5'-0\" x 5'-0\"", "1200"), ("4'-0\" x 5'-0\"", "1000"), ("3'-0\" x 4'-0\"", "800"), ("4'-0\" x 4'-0\"", "900"), ("4'-0\" x 3'-6\"", "850"), ("5'-0\" x 4'-6\"", "1150")] {
        typed(&mut s, "Window unit", size, 5, x);
    }
    let b = bring(&mut job, &s, Some(YARD));
    assert!(b.not_used.is_empty() && b.held.is_empty(), "{b:?}");
    assert_eq!(b.done, ["Window unit from Tinners Yard (made up): 6 prices by size: 3'-0\" x 4'-0\" $800.00, 4'-0\" x 3'-6\" $850.00, 4'-0\" x 4'-0\" $900.00, 4'-0\" x 5'-0\" $1,000.00, 5'-0\" x 4'-6\" $1,150.00, 5'-0\" x 5'-0\" $1,200.00"]);
    let held = supply(&mut job, "Window unit");
    let its = &held.sizes(Some(YARD)).unwrap()["4'-0\" x 5'-0\""];
    assert_eq!((held.price.value, its.value, its.status), (Some(1080.0), Some(1000.0), Status::Assumed));
    assert_eq!(material(&mut job), before);
    // The same sheet in its old words is the same quote.
    let b = bring(&mut job, &as_before(s.clone()), Some(YARD));
    assert!(b.done.is_empty() && b.not_used.is_empty() && b.same == 6, "{b:?}");
    // One size alone is not a price for the rest: it is said, and kept at its size.
    let mut one = sheet(&mut house());
    typed(&mut one, "Window unit", "4'-0\" x 5'-0\"", 5, "1000");
    let mut job = house();
    let b = bring(&mut job, &one, Some(YARD));
    assert_eq!(b.done, ["Window unit from Tinners Yard (made up): 1 price by size: 4'-0\" x 5'-0\" $1,000.00; no price for 5'-0\" x 5'-0\", 3'-0\" x 4'-0\", 4'-0\" x 4'-0\", 4'-0\" x 3'-6\" and 5'-0\" x 4'-6\""]);
    assert_eq!(supply(&mut job, "Window unit").sizes(Some(YARD)).unwrap().len(), 1);
}
