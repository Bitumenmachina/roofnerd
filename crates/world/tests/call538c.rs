//! Contract 538C (call 538): a yard's prices are taken as the yard gave them. A held price is in no total; a row of another
//! size, or of none where the job asks by size, is not used and says why; one size however it is written; a yard's total is
//! its prices on the whole quantities its sheet asks. The job is `demos/yardtrue.md`'s: `call533d`'s shed, two walls 40 ft
//! long, 9 ft high with three windows and 12 ft high, 2x6 at 16 in. Every name and price is made up; the figures by hand are
//! beside each.

use buildos_world::building::shape::csv_rows;
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::export::{self, Lens, Out};
use buildos_world::pricelist::price_list;
use buildos_world::tables::{self, Brought};
use buildos_world::value::Status;
use buildos_world::{view, Job, Kind};

const STUD: &str = "Stud, 2x6";
const BOARD: &str = "Gypsum board";
const SHEATHING: &str = "Wall sheathing";
const NINE: &str = "9'-0\" wall";
const TWELVE: &str = "12'-0\" wall";

fn made_up() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made-up" }
}
fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a quote (made up)" }
}

fn bare() -> (Job, String, String) {
    let mut job = Job::new("A shed (not a real job)", "test", "2026-12-28");
    tables::assemblies_in(&mut job, &csv_rows(tables::STARTER_LIBRARY), None).unwrap();
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", made_up()).unwrap();
    let outside = ed::wall_type(&mut job, "Outside, 6 in", "6 in", made_up()).unwrap();
    ed::type_priced_as(&mut job, &outside, Some("Exterior wall, 2x6, lap siding")).unwrap();
    (job, level, outside)
}

/// The two walls, with the windows in the 9 ft one. By hand, in sheets of board: 10.3125 and 40 x 12 x 1.10 / 32 = 16.5.
fn shed() -> (Job, Vec<String>) {
    let (mut job, level, outside) = bare();
    let mut walls = ed::walls(&mut job, &level, &outside, &[[0.0, 0.0], [40.0, 0.0]], false, Top::Height("9 ft"), made_up()).unwrap();
    let small = ed::opening_type(&mut job, "W3040", Kind::Window, "3 ft", "4 ft", made_up()).unwrap();
    let wide = ed::opening_type(&mut job, "W6040", Kind::Window, "6 ft", "4 ft", made_up()).unwrap();
    for (of, at) in [(&small, "4 ft"), (&wide, "14 ft"), (&wide, "26 ft")] {
        ed::opening(&mut job, &walls[0], Kind::Window, of, OnWall::Offset(at), "3 ft", made_up()).unwrap();
    }
    ed::apply_to_kind(&mut job, Kind::Window, "Window", "made-up").unwrap();
    walls.extend(ed::walls(&mut job, &level, &outside, &[[0.0, 20.0], [40.0, 20.0]], false, Top::Height("12 ft"), made_up()).unwrap());
    job.derive();
    (job, walls)
}

/// Two lone walls, 140 ft at 9 ft and 115 ft at 12 ft, no openings: 2,640 SF x 1.05 / 32 = 86.625 sheets, 87 on the sheet.
fn long_shed() -> Job {
    let (mut job, level, outside) = bare();
    ed::walls(&mut job, &level, &outside, &[[0.0, 0.0], [140.0, 0.0]], false, Top::Height("9 ft"), made_up()).unwrap();
    ed::walls(&mut job, &level, &outside, &[[0.0, 20.0], [115.0, 20.0]], false, Top::Height("12 ft"), made_up()).unwrap();
    job.derive();
    job
}

fn sheet(job: &mut Job) -> Vec<Vec<String>> {
    export::values(&export::lens_out(job, Lens::Supplier))
}

fn list(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

fn bring(job: &mut Job, rows: &[Vec<String>], yard: Option<&str>) -> Brought {
    let b = tables::prices_in(job, rows, None, yard, false, Some(known())).unwrap();
    job.derive();
    counts_add(&b);
    b
}

fn counts_add(b: &Brought) {
    let c = b.counts.as_ref().unwrap();
    assert_eq!(b.rows, c.taken + c.held + b.same + c.no_price + b.not_used.len(), "{:?} {b:?}", b.count_said());
}

/// Cell 5 of the sheet's rows of a thing at a size: its price.
fn typed(sheet: &mut [Vec<String>], name: &str, size: &str, text: &str) {
    let mut n = 0;
    for r in sheet.iter_mut().filter(|r| r.len() > 4 && r[0] == name && (size.is_empty() || r[4].split(';').next() == Some(size))) {
        r.resize(6, String::new());
        r[5] = text.into();
        n += 1;
    }
    assert!(n > 0, "no row of {name}, {size}");
}

fn yard_total(job: &mut Job, yard: &str) -> view::MoneyTotal {
    view::estimate(job).at_supplier.into_iter().find(|s| s.0 == yard).unwrap().1
}

fn price(job: &mut Job, name: &str) -> Option<f64> {
    price_list(job).rows.into_iter().find(|r| r.name == name).unwrap().price.value
}

/// What each wall's studs come to.
fn studs(job: &mut Job, walls: &[String]) -> Vec<Option<f64>> {
    let est = view::estimate(job);
    walls.iter().map(|w| est.lines.iter().find(|l| l.path == *w && l.material.as_deref() == Some(STUD)).unwrap().amount.value).collect()
}

// ---- 1. A held price is in no total ----

/// The job's own: board 14, paint 40. Oak: board 15, and paint 300, held.
fn oak() -> Job {
    let (mut job, _) = shed();
    bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "14"], &["Paint", "gal", "40"]]), None);
    let b = bring(&mut job, &list(&[&["Material", "UOM", "Price"], &[BOARD, "sheet", "15"], &["Paint", "gal", "300"]]), Some("Oak"));
    assert_eq!(b.held.len(), 1, "{b:?}");
    job
}

#[test]
fn a_held_quote_is_in_no_total_of_its_yard() {
    let mut job = oak();
    // 27 sheets at 15.00 = 405.00, and nothing of the paint.
    let total = yard_total(&mut job, "Oak");
    assert_eq!((total.value, total.members), (Some(405.0), 2));
    let paint: Vec<_> = total.left_out.iter().filter(|(who, _)| who.contains("Paint")).collect();
    assert_eq!(paint.len(), 2);
    assert!(paint.iter().all(|(_, why)| why.starts_with("held: ")), "{paint:?}");
    // Nor in what the price list says the yard's paint comes to.
    let all = price_list(&mut job);
    let its = all.rows.iter().find(|r| r.name == "Paint").unwrap().suppliers[0].clone().unwrap();
    assert_eq!((its.value, its.riding), (Some(300.0), None));
    assert!(its.held.is_some());
}

#[test]
fn the_workbooks_cell_says_held_and_its_sum_leaves_it_out() {
    let mut job = oak();
    let sheets = export::estimate_out(&mut job, true);
    let tab = sheets.iter().find(|s| s.name == "Suppliers").unwrap();
    let paint: Vec<String> = tab.rows.iter().filter(|r| r[..].first().is_some_and(|c| c.said().ends_with(": Paint, two coats") || c.said().contains("Paint"))).filter_map(|r| r.get(2)).map(Out::said).collect();
    assert_eq!(paint, ["held", "held"]);
    let total = tab.rows.iter().find(|r| r.first().is_some_and(|c| c.said().starts_with("Total of what each has quoted"))).unwrap();
    match &total[2] {
        Out::Formula { text, value } => assert!(text.contains("SUM(") && *value == Some(405.0), "{text} {value:?}"),
        other => panic!("{other:?}"),
    }
}

// ---- 2. A row that states another size ----

#[test]
fn a_sheet_or_a_roll_of_another_size_is_not_taken_and_both_sizes_are_said() {
    let (mut job, _) = shed();
    let before = view::estimate(&mut job).job_cost.value;
    let rows = list(&[&["Item", "Size", "UOM", "Price"], &[BOARD, "4x12", "sheet", "19.50"], &["Joint tape", "500 ft roll", "roll", "8.00"], &[SHEATHING, "4x9 7/16", "sheet", "26.00"], &["Weather barrier", "9x150", "roll", "199"], &["Joint compound", "5 gal", "pail", "18"]]);
    let b = bring(&mut job, &rows, Some("Cedar"));
    assert!(b.done.is_empty(), "{b:?}");
    let why: Vec<&str> = b.not_used.iter().map(|n| n.1.as_str()).collect();
    for (at, theirs, ours) in [(0, "4x12", "4x8, 1/2 in"), (1, "500 ft roll", "250 ft roll"), (2, "4x9 7/16", "4x8, 7/16 in"), (3, "9x150", "900 SF roll"), (4, "5 gal", "4.5 gal pail")] {
        assert!(why[at].contains(theirs) && why[at].contains(ours), "{}", why[at]);
    }
    assert!(!b.columns_not_used.iter().any(|c| c == "Size"), "{:?}", b.columns_not_used);
    assert_eq!(view::estimate(&mut job).job_cost.value, before);
}

#[test]
fn a_sheet_or_a_roll_of_the_jobs_size_is_taken_however_it_is_written() {
    for (name, unit, size) in [
        (BOARD, "sheet", "4x8"),
        (BOARD, "sheet", "4' x 8'"),
        (BOARD, "sheet", "48x96"),
        (BOARD, "sheet", "1/2 in 4x8"),
        (BOARD, "sheet", "1/2x4x8"),
        (BOARD, "sheet", "4x8x1/2"),
        (BOARD, "sheet", "4 ft x 8 ft x 1/2\""),
        ("Joint tape", "roll", "250'"),
        ("Joint tape", "roll", "2 in x 250 ft"),
        ("Weather barrier", "roll", "9x100"),
        ("Weather barrier", "roll", "900 SF"),
        ("Weather barrier", "roll", "9' x 100' roll"),
        ("Joint compound", "pail", "4.5 gal"),
    ] {
        let (mut job, _) = shed();
        let b = bring(&mut job, &list(&[&["Item", "Size", "UOM", "Price"], &[name, size, unit, "12"]]), Some("Cedar"));
        assert!(b.not_used.is_empty(), "{name} {size}: {b:?}");
        assert_eq!(price(&mut job, name), Some(12.0), "{name} {size}");
    }
}

#[test]
fn another_thickness_is_another_sheet_and_a_length_column_is_read() {
    let (mut job, _) = shed();
    let b = bring(&mut job, &list(&[&["Item", "Size", "UOM", "Price"], &[SHEATHING, "4x8, 1/2 in", "sheet", "26"]]), Some("Cedar"));
    assert!(b.not_used.len() == 1 && b.not_used[0].1.contains("4x8, 7/16 in"), "{b:?}");
    let b = bring(&mut job, &list(&[&["Item", "Length", "UOM", "Price"], &["Joint tape", "500 ft", "roll", "8"], &[STUD, "9", "EA", "6"], &[STUD, "12", "EA", "11"]]), Some("Cedar"));
    assert!(b.not_used.len() == 1 && b.not_used[0].1.contains("250 ft roll"), "{b:?}");
    assert!(b.columns_not_used.is_empty(), "{:?}", b.columns_not_used);
}

#[test]
fn a_size_the_job_has_none_to_set_against_is_said() {
    let (mut job, _) = shed();
    let b = bring(&mut job, &list(&[&["Item", "Size", "UOM", "Price"], &["Paint", "5 gal", "gal", "40"]]), Some("Cedar"));
    assert_eq!(price(&mut job, "Paint"), Some(40.0));
    assert!(b.notes.iter().any(|n| n.contains("Paint, 5 gal") && n.contains("size")), "{:?}", b.notes);
}

// ---- 3. Where the job asks by size, a row with none is not used ----

#[test]
fn one_stud_row_with_no_size_prices_no_stud() {
    let (mut job, walls) = shed();
    let mut s = sheet(&mut job);
    // As the judge had it: the 12 ft row taken off, the Note column emptied, one row at 6.
    typed(&mut s, STUD, NINE, "6");
    let gone = s.iter().position(|r| r.len() > 4 && r[0] == STUD && r[4].starts_with("12'")).unwrap();
    s.remove(gone);
    for r in s.iter_mut().filter(|r| r.len() > 4 && r[0] == STUD) {
        r[4].clear();
    }
    let b = bring(&mut job, &s, Some("Pine"));
    assert_eq!(studs(&mut job, &walls), [None, None]);
    let why = &b.not_used.iter().find(|n| n.1.starts_with(STUD)).unwrap_or_else(|| panic!("{b:?}")).1;
    assert!(why.contains(NINE) && why.contains(TWELVE), "{why}");
    // On a list of the yard's own, one row or three.
    for rows in [&[&["Item", "UOM", "Price"][..], &[STUD, "EA", "6"]][..], &[&["Item", "UOM", "Price"][..], &[STUD, "EA", "6"], &[STUD, "EA", "7"], &[STUD, "EA", "6"]]] {
        let b = bring(&mut job, &list(rows), Some("Pine"));
        assert_eq!(b.not_used.len(), rows.len() - 1, "{b:?}");
        assert!(b.not_used.iter().all(|n| n.1.contains(NINE) && n.1.contains(TWELVE)), "{:?}", b.not_used);
        assert_eq!(studs(&mut job, &walls), [None, None]);
    }
}

#[test]
fn the_estimators_own_price_and_his_own_list_still_price_every_size() {
    let (mut job, walls) = shed();
    buildos_world::pricelist::set_price(&mut job, STUD, None, Some("7.00"), known()).unwrap();
    job.derive();
    assert_eq!(studs(&mut job, &walls), [Some(420.0), Some(245.0)]);
    let out = tables::prices_out(&mut job);
    let (mut again, walls) = shed();
    let b = tables::prices_in(&mut again, &out, None, None, false, None).unwrap();
    assert!(b.not_used.is_empty(), "{b:?}");
    again.derive();
    assert_eq!(studs(&mut again, &walls), [Some(420.0), Some(245.0)]);
}

// ---- 4. One size, however it is written ----

#[test]
fn one_size_written_five_ways_is_one_size() {
    for (nine, twelve) in [("9'", "12'"), ("9 ft", "12 ft"), ("9'-0\"", "12'-0\""), ("108 in", "144 in"), (NINE, TWELVE), ("9 ft wall", "12 ft wall"), ("108\"", "144\""), ("2x6x9", "2x6x12"), ("2x6 9'", "2x6 12'")] {
        let (mut job, walls) = shed();
        let b = bring(&mut job, &list(&[&["SKU", "Item Description", "Size", "U/M", "Price Each"], &["1", STUD, nine, "EA", "6.20"], &["2", STUD, twelve, "EA", "10.90"]]), Some("Birch"));
        assert!(b.not_used.is_empty(), "{nine}: {:?}", b.not_used);
        // 60 x 6.20 = 372.00; 35 x 10.90 = 381.50.
        assert_eq!(studs(&mut job, &walls), [Some(372.0), Some(381.5)], "{nine}");
        // On the sheet's own Note too.
        let (mut job, walls) = shed();
        let mut s = sheet(&mut job);
        typed(&mut s, STUD, NINE, "6.20");
        typed(&mut s, STUD, TWELVE, "10.90");
        for r in s.iter_mut().filter(|r| r.len() > 4 && r[0] == STUD) {
            r[4] = r[4].replace(NINE, nine).replace(TWELVE, twelve);
        }
        let b = bring(&mut job, &s, Some("Birch"));
        assert!(b.not_used.is_empty(), "{nine}: {:?}", b.not_used);
        assert_eq!(studs(&mut job, &walls), [Some(372.0), Some(381.5)], "{nine}");
    }
}

#[test]
fn a_size_the_job_has_none_of_is_said_to_be() {
    let (mut job, walls) = shed();
    let b = bring(&mut job, &list(&[&["Item", "Size", "UOM", "Price"], &[STUD, "10 ft", "EA", "8"], &[STUD, "2x4x9", "EA", "4"], &[STUD, "104-5/8 in", "EA", "6"]]), Some("Birch"));
    assert_eq!(b.not_used.len(), 3, "{b:?}");
    assert!(b.not_used.iter().all(|n| n.1.contains("the job has none of that size") && n.1.contains(NINE)), "{:?}", b.not_used);
    assert_eq!(studs(&mut job, &walls), [None, None]);
}

// ---- 5. A yard's total is what it would bill ----

#[test]
fn a_yards_total_is_on_the_whole_quantities_its_sheet_asks_and_the_jobs_price_is_not() {
    let mut job = long_shed();
    let mut s = sheet(&mut job);
    let asked: Vec<&str> = s.iter().filter(|r| r.len() > 4 && r[0] == SHEATHING).map(|r| r[1].as_str()).collect();
    assert_eq!(asked, ["87"]);
    typed(&mut s, SHEATHING, "", "20");
    bring(&mut job, &s, Some("Pine"));
    // 87 x 20.00 = 1,740.00; the job's 41.34375 x 20.00 = 826.88 and 45.28125 x 20.00 = 905.63, 1,732.51; 7.49 to whole.
    let est = view::estimate(&mut job);
    assert_eq!(est.at_supplier[0].1.value, Some(1740.0));
    assert_eq!((est.job_cost.value, est.at_generic.value), (Some(1732.51), Some(1732.51)));
    assert_eq!(export::whole_adds(&est).dollars, Some(7.5));
    // The workbook's lines, the row that takes them to whole, and the SUM over both.
    let sheets = export::estimate_out(&mut job, true);
    let tab = sheets.iter().find(|s| s.name == "Suppliers").unwrap();
    let row = |head: &str| tab.rows.iter().find(|r| r.first().is_some_and(|c| c.said().starts_with(head))).unwrap_or_else(|| panic!("no {head}")).clone();
    assert!(matches!(row("To the sheet's whole quantities")[2], Out::Dollars(x) if (x - 7.49).abs() < 1e-9));
    assert!(matches!(&row("Total of what each has quoted")[2], Out::Formula { value: Some(x), .. } if *x == 1740.0));
}

#[test]
fn a_yards_studs_are_billed_by_the_size() {
    let (mut job, _) = shed();
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, NINE, "6");
    typed(&mut s, STUD, TWELVE, "11");
    typed(&mut s, BOARD, "", "15");
    bring(&mut job, &s, Some("Pine"));
    // 60 x 6 + 35 x 11 + 27 x 15 = 360 + 385 + 405.
    assert_eq!(yard_total(&mut job, "Pine").value, Some(1150.0));
}

#[test]
fn a_size_left_blank_leaves_its_line_out_and_the_rest_is_billed() {
    let (mut job, _) = shed();
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, NINE, "6");
    bring(&mut job, &s, Some("Pine"));
    let total = yard_total(&mut job, "Pine");
    assert_eq!((total.value, total.members), (Some(360.0), 1));
}

// ---- 6. The words ----

#[test]
fn a_column_that_was_read_is_not_said_to_be_unread() {
    let (mut job, _) = shed();
    let mut s = sheet(&mut job);
    typed(&mut s, STUD, NINE, "6");
    typed(&mut s, STUD, TWELVE, "11");
    let b = bring(&mut job, &s, Some("Pine"));
    assert!(!b.columns_not_used.iter().any(|c| c == "Note"), "{:?}", b.columns_not_used);
    // A yard's own Note that holds no size is still said.
    let b = bring(&mut job, &list(&[&["Item", "UOM", "Price", "Note"], &[BOARD, "sheet", "15", "two weeks out"]]), Some("Pine"));
    assert_eq!(b.columns_not_used, ["Note"]);
}

/// The sample house asks 17 windows at six sizes (4, 4, 4, 2, 2 and 1) at $1,080.00, and 8 doors at two (4 and 4) at $310.00.
#[test]
fn windows_and_doors_on_a_yards_own_list_go_by_their_size() {
    const WINDOW: &str = "Window unit";
    let cost = |job: &mut Job| view::estimate(job).job_cost.value.unwrap();
    let mut job = buildos_world::sample::house_assembled();
    let before = cost(&mut job);
    let head: &[&str] = &["Material", "Bought by", "Price", "Size"];
    // No size, and a size the job has none of: neither is used, and the job's sizes are said.
    let b = bring(&mut job, &list(&[head, &[WINDOW, "EA", "900", ""], &["Interior door, prehung", "EA", "330", ""]]), None);
    assert!(b.done.is_empty() && b.not_used.len() == 2, "{b:?}");
    assert!(b.not_used[1].1.contains("its row says no size; the job asks 2'-8\" x 6'-8\" and 2'-6\" x 6'-8\""), "{b:?}");
    let b = bring(&mut job, &list(&[head, &[WINDOW, "EA", "900", "6-0 x 5-0"]]), None);
    assert!(b.done.is_empty() && b.not_used[0].1.contains("6-0 x 5-0: the job has none of that size; it asks 5'-0\" x 5'-0\", "), "{b:?}");
    assert_eq!(cost(&mut job), before);
    // One size priced is that size's alone: 4 x ($900.00 - $1,080.00) = -$720.00.
    let one = list(&[head, &[WINDOW, "EA", "900", "5-0 x 5-0"]]);
    let mut other = buildos_world::sample::house_assembled();
    bring(&mut other, &one, None);
    assert!((cost(&mut other) - before + 720.0).abs() < 0.005, "{}", cost(&mut other) - before);
    // Every size, each written another way, as a yard's: 4 x 900 + 4 x 800 + 4 x 500 + 2 x 600 + 2 x 550 + 850 = 11,950, and
    // 4 x 330 + 4 x 320 = 2,600: $14,550.00.
    let all = list(&[head, &[WINDOW, "EA", "900", "5-0 x 5-0"], &[WINDOW, "EA", "800", "48 x 60"], &[WINDOW, "EA", "500", "3040"], &[WINDOW, "EA", "600", "4' x 4'"], &[WINDOW, "EA", "550", "4'-0\" x 3'-6\""], &[WINDOW, "EA", "850", "5-0x4-6"], &["Interior door, prehung", "EA", "330", "2868"], &["Interior door, prehung", "EA", "320", "2668"]]);
    let b = bring(&mut job, &all, Some("Oak"));
    assert!(b.not_used.is_empty(), "{b:?}");
    let est = view::estimate(&mut job);
    assert_eq!(est.at_supplier.iter().find(|s| s.0 == "Oak").unwrap().1.value, Some(14_550.00));
    assert_eq!(est.job_cost.value, Some(before));
}
