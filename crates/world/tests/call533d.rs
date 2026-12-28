//! Contract 533D (call 533): a yard's price by size is kept by size, a "Per" column is read, a held price is still that
//! yard's quote, a sheet that comes back short says what is missing, one word for one unit, and a reply whose counts add.
//! The job is `demos/yardsizes.md`'s: two walls 40 ft long, 9 ft high with three windows in it and 12 ft high, 2x6 at 16 in:
//! 60 studs at 9'-0" and 35 at 12'-0" by the yard's sheet. Every name and price is made up; each figure by hand is beside it.

use buildos_world::building::shape::csv_rows;
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::export::{self, Lens};
use buildos_world::pricelist::{price_list, PriceCell, PriceRow};
use buildos_world::tables::{self, Brought};
use buildos_world::value::Status;
use buildos_world::{file, sample, view, Job, Kind};

const STUD: &str = "Stud, 2x6";
const BOARD: &str = "Gypsum board";

fn made_up() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up" }
}
fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a quote (made up)" }
}

/// The job with the 9 ft wall alone, or with both: the job and its walls.
fn shed(both: bool) -> (Job, Vec<String>) {
    let mut job = Job::new("A shed (not a real job)", "test", "2026-12-28");
    tables::assemblies_in(&mut job, &csv_rows(tables::STARTER_LIBRARY), None).unwrap();
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", made_up()).unwrap();
    let outside = ed::wall_type(&mut job, "Outside, 6 in", "6 in", made_up()).unwrap();
    ed::type_priced_as(&mut job, &outside, Some("Exterior wall, 2x6, lap siding")).unwrap();
    let mut walls = ed::walls(&mut job, &level, &outside, &[[0.0, 0.0], [40.0, 0.0]], false, Top::Height("9 ft"), made_up()).unwrap();
    let small = ed::opening_type(&mut job, "W3040", Kind::Window, "3 ft", "4 ft", made_up()).unwrap();
    let wide = ed::opening_type(&mut job, "W6040", Kind::Window, "6 ft", "4 ft", made_up()).unwrap();
    for (of, at) in [(&small, "4 ft"), (&wide, "14 ft"), (&wide, "26 ft")] {
        ed::opening(&mut job, &walls[0], Kind::Window, of, OnWall::Offset(at), "3 ft", made_up()).unwrap();
    }
    ed::apply_to_kind(&mut job, Kind::Window, "Window", "made-up").unwrap();
    if both {
        walls.extend(ed::walls(&mut job, &level, &outside, &[[0.0, 20.0], [40.0, 20.0]], false, Top::Height("12 ft"), made_up()).unwrap());
    }
    job.derive();
    (job, walls)
}

fn sheet(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier))
}

/// A cell typed on the rows of a thing at a size (the first part of its Note; empty: any): 5 is the price, 1 the quantity, 2 the unit.
fn typed(sheet: &mut [Vec<String>], name: &str, size: &str, cell: usize, text: &str) {
    let mut n = 0;
    for r in sheet.iter_mut().filter(|r| r.len() > 4 && r[0] == name && (size.is_empty() || r[4].split(';').next() == Some(size))) {
        r.resize(6, String::new());
        r[cell] = text.into();
        n += 1;
    }
    assert!(n > 0, "no row of {name}, {size}");
}

fn bring(job: &mut Job, rows: &[Vec<String>], yard: Option<&str>) -> Brought {
    let b = tables::prices_in(job, rows, None, yard, false, Some(known())).unwrap();
    job.derive();
    b
}

fn list(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

/// What a wall's studs come to, and the unit cost and where it is from.
fn studs(job: &mut Job, wall: &str) -> (Option<f64>, Option<f64>, String) {
    let est = view::estimate(job);
    let l = est.lines.iter().find(|l| l.path == wall && l.material.as_deref() == Some(STUD)).unwrap();
    let unit = l.unit_cost.clone().unwrap();
    (l.amount.value, unit.value, unit.source)
}

fn row(job: &mut Job, name: &str) -> PriceRow {
    price_list(job).rows.into_iter().find(|r| r.name == name).unwrap()
}

fn of_yard(job: &mut Job, name: &str, yard: &str) -> Option<PriceCell> {
    let all = price_list(job);
    let at = all.suppliers.iter().position(|s| s == yard)?;
    all.rows.into_iter().find(|r| r.name == name)?.suppliers[at].clone()
}

/// The two walls priced by the yard's sheet: $6.00 at 9'-0" and $11.00 at 12'-0".
fn quoted(yard: Option<&str>) -> (Job, Vec<String>, Brought) {
    let (mut job, walls) = shed(true);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "9'-0\" wall", 5, "6.00");
    typed(&mut s, STUD, "12'-0\" wall", 5, "11.00");
    let b = bring(&mut job, &s, yard);
    (job, walls, b)
}

fn counts_add(b: &Brought) {
    let c = b.counts.as_ref().unwrap();
    assert_eq!(b.rows, c.taken + c.held + b.same + c.no_price + b.not_used.len(), "{:?} {b:?}", b.count_said());
}

// ---- 1. A price by size is kept by size ----

#[test]
fn each_walls_studs_are_priced_at_their_own_length() {
    let (mut job, walls, _) = quoted(None);
    // 60 x 6.00 = 360.00; 35 x 11.00 = 385.00; 745.00 in all.
    let (nine, at, _) = studs(&mut job, &walls[0]);
    assert_eq!((nine, at), (Some(360.0), Some(6.0)));
    let (twelve, at, _) = studs(&mut job, &walls[1]);
    assert_eq!((twelve, at), (Some(385.0), Some(11.0)));
    let r = row(&mut job, STUD);
    assert_eq!(r.price.riding, Some(745.0));
    // 745.00 over 95 studs, worked and not kept.
    assert!((r.price.value.unwrap() - 745.0 / 95.0).abs() < 0.00005, "{:?}", r.price.value);
    assert!(r.price.source.contains("the average of 2 sizes") && r.price.source.contains("9'-0\" wall $6.00") && r.price.source.contains("12'-0\" wall $11.00"), "{}", r.price.source);
    let saved = file::save(&mut job);
    assert!(!saved.contains("7.84") && !saved.contains("the average of"), "an average is in the saved job");
}

#[test]
fn a_wall_taken_out_leaves_the_others_studs_at_their_own_price() {
    let (mut job, walls, _) = quoted(None);
    ed::remove(&mut job, &walls[1]).unwrap();
    job.derive();
    assert_eq!(studs(&mut job, &walls[0]).0, Some(360.0));
    let r = row(&mut job, STUD);
    assert_eq!(r.price.value, Some(6.0));
    assert!(!r.price.source.contains("average"), "{}", r.price.source);
    // The same after the job is saved and opened, and nothing of it reads as out of step.
    let (mut again, report) = file::load(&file::save(&mut job)).unwrap();
    assert!(report.stale.is_empty(), "{:?}", report.stale);
    assert_eq!(studs(&mut again, &walls[0]).0, Some(360.0));
}

#[test]
fn three_lengths_come_to_the_sum_over_sizes_to_the_cent() {
    // The sample house: 10 at 8'-0", 195 at 9'-0" and 184 at 10'-0": 110.00 + 2,193.75 + 2,116.00 = 4,419.75.
    let mut job = sample::house_assembled();
    let mut s = sheet(&mut job);
    for (size, price) in [("8'-0\" wall", "11.00"), ("9'-0\" wall", "11.25"), ("10'-0\" wall", "11.50")] {
        typed(&mut s, STUD, size, 5, price);
    }
    let b = bring(&mut job, &s, None);
    assert!(b.held.is_empty() && b.not_used.is_empty(), "{b:?}");
    assert_eq!(row(&mut job, STUD).price.riding, Some(4419.75));
}

#[test]
fn a_size_with_no_price_is_said_and_takes_no_others() {
    let (mut job, walls) = shed(true);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "9'-0\" wall", 5, "6.00");
    let b = bring(&mut job, &s, None);
    assert!(b.done.iter().chain(&b.notes).any(|n| n.contains("12'-0\" wall") && n.contains("no price")), "{b:?}");
    assert_eq!(studs(&mut job, &walls[0]).0, Some(360.0));
    let est = view::estimate(&mut job);
    let l = est.lines.iter().find(|l| l.path == walls[1] && l.material.as_deref() == Some(STUD)).unwrap();
    assert_eq!(l.amount.value, None);
    assert!(l.amount.note.contains("no price for 12'-0\" wall"), "{}", l.amount.note);
}

#[test]
fn a_wall_drawn_later_at_a_new_length_waits_for_its_price() {
    let (mut job, walls, _) = quoted(None);
    let e = job.find(&walls[1]).unwrap();
    let level = job.world.get::<buildos_world::components::Node>(e).unwrap().parent.clone().unwrap();
    let outside = ed::wall_type_for(&mut job, "6 in", made_up()).unwrap();
    let new = ed::walls(&mut job, &level, &outside, &[[0.0, 40.0], [40.0, 40.0]], false, Top::Height("10 ft"), made_up()).unwrap();
    job.derive();
    assert_eq!(studs(&mut job, &new[0]).0, None);
    assert_eq!((studs(&mut job, &walls[0]).0, studs(&mut job, &walls[1]).0), (Some(360.0), Some(385.0)));
}

#[test]
fn a_yards_sizes_stand_side_by_side_and_the_jobs_price_does_not_move() {
    let (mut job, walls) = shed(true);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "", 5, "7.00");
    bring(&mut job, &s, None);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "9'-0\" wall", 5, "6.00");
    typed(&mut s, STUD, "12'-0\" wall", 5, "11.00");
    let b = bring(&mut job, &s, Some("Pine"));
    assert!(b.held.is_empty(), "{b:?}");
    let est = view::estimate(&mut job);
    let at = |wall: &str| est.lines.iter().find(|l| l.path == wall && l.material.as_deref() == Some(STUD)).map(|l| (l.amount.value, l.quotes["Pine"].value)).unwrap();
    // 60 x 7.00 = 420.00 and 35 x 7.00 = 245.00 at the job's; Pine's 360.00 and 385.00.
    assert_eq!((at(&walls[0]), at(&walls[1])), ((Some(420.0), Some(360.0)), (Some(245.0), Some(385.0))));
}

#[test]
fn prices_by_size_go_out_with_the_price_list_and_come_back() {
    let (mut job, walls, _) = quoted(Some("Pine"));
    let out = tables::prices_out(&mut job);
    let (mut bare, bare_walls) = shed(true);
    let b = tables::prices_in(&mut bare, &out, None, None, false, None).unwrap();
    assert!(b.not_used.is_empty(), "{b:?}");
    bare.derive();
    assert_eq!((studs(&mut bare, &bare_walls[0]).0, studs(&mut bare, &bare_walls[1]).0), (Some(360.0), Some(385.0)));
    assert_eq!(tables::prices_out(&mut bare), out);
    assert_eq!(studs(&mut job, &walls[0]).0, Some(360.0));
    // A job with one price a material writes the headings it did.
    let (mut one, _) = shed(false);
    assert_eq!(tables::prices_out(&mut one)[0].len(), 10);
}

#[test]
fn one_price_set_by_hand_takes_the_place_of_the_sizes() {
    let (mut job, walls, _) = quoted(None);
    buildos_world::pricelist::set_price(&mut job, STUD, None, Some("7.00"), known()).unwrap();
    job.derive();
    assert_eq!((studs(&mut job, &walls[0]).0, studs(&mut job, &walls[1]).0), (Some(420.0), Some(245.0)));
}

#[test]
fn an_average_a_job_was_saved_with_opens_as_it_was_and_is_said_once() {
    let (mut job, walls) = shed(true);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "", 5, "7.8421");
    bring(&mut job, &s, None);
    let source = "q: 9'-0\\\" wall $6.00, 12'-0\\\" wall $11.00; the average of 2 sizes, carried by quantity";
    let saved = file::save(&mut job);
    let e = saved.matches("a quote (made up)").count();
    assert!(e > 0);
    let old = saved.replace("a quote (made up)", source);
    let (mut job, report) = file::load(&old).unwrap();
    assert!(report.stale.is_empty(), "{:?}", report.stale);
    // 60 x 7.8421 = 470.526.
    assert_eq!(studs(&mut job, &walls[0]).0, Some(470.53));
    let said = report.averages_said().unwrap();
    assert!(said.contains(STUD) && said.contains("average"), "{said}");
    let (_, report) = file::load(&file::save(&mut job)).unwrap();
    assert_eq!(report.averages_said(), None);
}

#[test]
fn a_copy_for_one_yard_has_no_other_partys_prices_by_size() {
    let (mut job, _, _) = quoted(None);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "9'-0\" wall", 5, "6.3719");
    typed(&mut s, STUD, "12'-0\" wall", 5, "11.4391");
    bring(&mut job, &s, Some("Pine"));
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "9'-0\" wall", 5, "6.1937");
    typed(&mut s, STUD, "12'-0\" wall", 5, "11.7193");
    typed(&mut s, BOARD, "", 5, "14.00");
    bring(&mut job, &s, Some("Elk"));
    let copy = buildos_world::copyback::copy_sent(&mut job, "Pine", buildos_world::copyback::Sent::Unpriced).unwrap().text;
    for theirs in ["6.1937", "11.7193", "$6.00", "$11.00", "Elk", "price_by_size"] {
        assert!(!copy.contains(theirs), "{theirs} is in Pine's copy");
    }
}

// ---- 2. A "Per" column is read ----

#[test]
fn a_price_per_msf_and_per_m_is_divided_to_what_is_bought() {
    let (mut job, _) = shed(false);
    let b = bring(&mut job, &list(&[&["Material", "UOM", "Price", "Per"], &[BOARD, "sheet", "440", "MSF"], &[STUD, "EA", "6900", "M"]]), Some("Elk"));
    // 440 x 32 / 1,000 = 14.08 a 4x8 sheet; 6,900 / 1,000 = 6.90 a stud.
    assert!(b.not_used.is_empty() && b.columns_not_used.is_empty(), "{b:?}");
    assert_eq!((row(&mut job, BOARD).price.value, row(&mut job, STUD).price.value), (Some(14.08), Some(6.9)));
    let said = b.done.join("\n");
    assert!(said.contains("$6,900.00 per M is $6.90/EA") && said.contains("$440.00 per MSF is $14.08/sheet"), "{said}");
}

#[test]
fn a_per_that_cannot_be_read_refuses_its_row_and_no_other() {
    let (mut job, _) = shed(false);
    let rows: [&[&str]; 9] = [
        &["Material", "UOM", "Price", "Per"],
        &[STUD, "EA", "690", "C"],
        &["Plate, 2x6", "piece", "800", "MBF"],
        &["Batt insulation", "SF", "95", "CSF"],
        &["Board screws", "lb", "310", "CWT"],
        &["Primer", "gal", "28", ""],
        &["Paint", "gal", "4600", "pallet"],
        &["Weather barrier", "roll", "60", "MBF"],
        &["Joint tape", "roll", "4.50", "roll"],
    ];
    let b = bring(&mut job, &list(&rows), None);
    // 690 / 100; a 16 ft 2x6 is 16 BF, 16 x 0.80; 95 / 100; 310 / 100; as written; and the same unit.
    for (name, by_hand) in [(STUD, 6.9), ("Plate, 2x6", 12.8), ("Batt insulation", 0.95), ("Board screws", 3.1), ("Primer", 28.0), ("Joint tape", 4.5)] {
        assert_eq!(row(&mut job, name).price.value, Some(by_hand), "{name} {b:?}");
    }
    assert_eq!(b.not_used.iter().map(|n| n.0).collect::<Vec<_>>(), [7, 8], "{:?}", b.not_used);
    assert!(b.not_used[0].1.contains("\"pallet\"") && b.not_used[1].1.contains("MBF"), "{:?}", b.not_used);
    assert_eq!(row(&mut job, "Paint").price.value, None);
    counts_add(&b);
}

// ---- 3. A held price is still that yard's quote ----

#[test]
fn a_held_price_is_kept_as_the_yards_quote_and_the_jobs_does_not_move() {
    let (mut job, walls) = shed(false);
    bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "14"]]), None);
    let before = view::estimate(&mut job).job_cost.value;
    let far = list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "40"]]);
    let b = bring(&mut job, &far, Some("Pine"));
    assert_eq!((b.held.len(), b.done.len()), (1, 0), "{b:?}");
    let pine = of_yard(&mut job, BOARD, "Pine").expect("Pine has quoted it");
    assert_eq!(pine.value, Some(40.0));
    assert_eq!(pine.held.as_deref(), Some("held: 2.9 times the job's $14.00/sheet"));
    let est = view::estimate(&mut job);
    let l = est.lines.iter().find(|l| l.path == walls[0] && l.material.as_deref() == Some(BOARD)).unwrap();
    assert!(l.quotes["Pine"].value.is_some() && l.quotes["Pine"].note.contains("held"), "{:?}", l.quotes);
    assert_eq!((est.job_cost.value, row(&mut job, BOARD).price.value), (before, Some(14.0)));
    // Brought again it is held still, and kept through a save.
    let b = bring(&mut job, &far, Some("Pine"));
    assert_eq!((b.held.len(), b.done.len()), (1, 0), "{b:?}");
    let (mut job, _) = file::load(&file::save(&mut job)).unwrap();
    assert!(of_yard(&mut job, BOARD, "Pine").unwrap().held.is_some());
    // Taken by the estimator, it is a quote like another.
    let b = tables::prices_in_taking(&mut job, &far, None, &[], Some("Pine"), false, Some(known()), true).unwrap();
    assert!(b.held.is_empty(), "{b:?}");
    assert_eq!(of_yard(&mut job, BOARD, "Pine").unwrap().held, None);
}

#[test]
fn a_yards_copy_does_not_say_what_its_price_was_held_against() {
    let (mut job, _) = shed(false);
    bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "14.3719"]]), None);
    bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "40"]]), Some("Pine"));
    let copy = buildos_world::copyback::copy_sent(&mut job, "Pine", buildos_world::copyback::Sent::Unpriced).unwrap().text;
    assert!(copy.contains("40") && !copy.contains("14.3719") && !copy.contains("the job's price"), "Pine's copy says what the builder holds");
}

// ---- 4. A sheet that comes back short ----

#[test]
fn rows_sent_and_not_back_are_named() {
    let (mut job, _) = shed(true);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "", 5, "7.00");
    let rows_of = |s: &[Vec<String>], name: &str| s.iter().position(|r| r.first().is_some_and(|c| c == name)).unwrap();
    // The paint's row and the 12 ft studs' are cut out.
    s.remove(rows_of(&s, "Paint"));
    let at = s.iter().position(|r| r.len() > 4 && r[0] == STUD && r[4].starts_with("12'")).unwrap();
    s.remove(at);
    let b = bring(&mut job, &s, Some("Pine"));
    let note = b.notes.iter().find(|n| n.contains("not on it")).unwrap_or_else(|| panic!("{:?}", b.notes));
    assert_eq!(note, "2 rows of the sheet to quote are not on it: Stud, 2x6, 12'-0\" wall; Paint");
    // More than ten: the first ten and how many.
    let (mut job, _) = shed(true);
    let mut s = sheet(&mut job);
    let sent = s.iter().filter(|r| r.len() > 4 && !r[1].is_empty() && r[0] != "What to quote").count();
    let first = rows_of(&s, STUD);
    typed(&mut s, STUD, "", 5, "7.00");
    s.truncate(first + 2);
    let b = bring(&mut job, &s, Some("Pine"));
    let note = b.notes.iter().find(|n| n.contains("not on it")).unwrap();
    assert!(note.starts_with(&format!("{} rows of the sheet to quote are not on it: Plate, 2x6", sent - 2)) && note.ends_with(&format!("; and {} more", sent - 12)), "{note}");
    // The whole sheet back, and a yard's own list, say nothing of it.
    let (mut job, _) = shed(true);
    let s = sheet(&mut job);
    assert!(bring(&mut job, &s, Some("Pine")).notes.iter().all(|n| !n.contains("not on it")));
    assert!(bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "14"]]), Some("Pine")).notes.iter().all(|n| !n.contains("not on it")));
}

// ---- 5. One word for one unit ----

#[test]
fn a_counted_things_unit_is_read_however_a_yard_writes_it() {
    for unit in ["EA", "ea", "/EA", "PC", "pcs", "piece", "pieces", "each", "per piece"] {
        let (mut job, _) = shed(false);
        let b = bring(&mut job, &list(&[&["Material", "UOM", "Price"], &["Plate, 2x6", unit, "9.60"], &[STUD, unit, "6.00"]]), None);
        assert!(b.not_used.is_empty(), "{unit}: {:?}", b.not_used);
        assert_eq!((row(&mut job, "Plate, 2x6").price.value, row(&mut job, STUD).price.value), (Some(9.6), Some(6.0)), "{unit}");
    }
    let (mut job, _) = shed(false);
    let b = bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "14.00 ea"], &["Concrete", "yard", "165"], &["Plate, 2x6", "EA", "9.60"]]), None);
    assert!(b.not_used.is_empty(), "{b:?}");
    assert_eq!((row(&mut job, BOARD).price.value, row(&mut job, "Concrete").price.value), (Some(14.0), Some(165.0)));
    // Each said.
    let said = b.done.join("\n");
    for want in ["ea read as sheet", "yard read as CY", "EA read as piece"] {
        assert!(said.contains(want), "{want}: {said}");
    }
}

#[test]
fn the_sheet_says_one_word_for_a_counted_thing() {
    let (mut job, _) = shed(true);
    let units: Vec<String> = sheet(&mut job).into_iter().filter(|r| r.len() > 4 && r[0] != "What to quote").map(|r| r[2].clone()).collect();
    assert!(units.contains(&"EA".to_string()) && !units.contains(&"piece".to_string()), "{units:?}");
}

// ---- 6. The counts add ----

#[test]
fn the_rows_read_are_the_rows_set_held_the_same_with_no_price_and_not_used() {
    let (mut job, _) = shed(true);
    bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "14"], &["Paint", "gal", "46"]]), None);
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, "9'-0\" wall", 5, "6.00");
    typed(&mut s, STUD, "12'-0\" wall", 5, "11.00");
    typed(&mut s, BOARD, "", 5, "40");
    typed(&mut s, "Primer", "", 5, "call");
    let last = s.iter().rposition(|r| r.len() > 4).unwrap();
    s.insert(last + 1, ["Ridge vent (made up)", "3", "EA", "", "", "18"].iter().map(|c| c.to_string()).collect());
    let b = bring(&mut job, &s, Some("Pine"));
    counts_add(&b);
    // 21 rows sent and one written in: 2 set, 1 held, 2 not used, and the other 17 with no price.
    assert_eq!(b.count_said().unwrap(), "22 rows read, 2 set: 1 held, 17 with no price, 2 not used");
    let empty = b.notes.iter().find(|n| n.contains("did not quote")).unwrap();
    assert!(empty.starts_with("17 rows Pine did not quote: nothing is set for them: Plate, 2x6, 16 ft; ") && empty.ends_with("; and 7 more"), "{empty}");
    // Again: the studs are the same, and are named.
    let b = bring(&mut job, &s, Some("Pine"));
    counts_add(&b);
    assert_eq!(b.count_said().unwrap(), "22 rows read, 0 set: 2 already in the job, 1 held, 17 with no price, 2 not used");
    assert_eq!(b.same_named, ["Stud, 2x6, 9'-0\" wall", "Stud, 2x6, 12'-0\" wall"]);
}

#[test]
fn a_quantity_the_yard_changed_is_said_as_changed() {
    let (mut job, _) = shed(true);
    let mut s = sheet(&mut job);
    typed(&mut s, BOARD, "", 5, "14");
    typed(&mut s, BOARD, "", 1, "30");
    let b = bring(&mut job, &s, Some("Pine"));
    assert!(b.notes.iter().any(|n| n == "Gypsum board: asked 27, quoted on 30 sheet: the quantity is the job's; the price is taken"), "{:?}", b.notes);
    assert!(!b.columns_not_used.iter().any(|c| c == "Quantity"), "{:?}", b.columns_not_used);
}
