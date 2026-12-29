//! Contract 411D (call 423 point 3): sheet goods worked exact on the line and bought whole once on the job; paper by the
//! roll; ready-mix by the whole yard; a note many lines share said once. The figures are worked by hand in
//! `demos/yard.md` (y22). A made-up job; every name, price and figure is invented.
//!
//! Tape by the roll and compound by the pail are ordered at one figure, the maker's rate of use over the package, the
//! where-from naming both (call 429). Screws stay by the lb: no maker's own page sells a drywall screw's box by its
//! weight (`demos/yard.md`, y22f).

use buildos_world::components::*;
use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::*;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

fn heading_row(sheet: &[Vec<String>]) -> usize {
    sheet.iter().position(|r| r.first().map(String::as_str) == Some("What to quote")).expect("the sheet has its headings")
}

/// A row of the yard's sheet as Quantity|Unit|How sure|Note.
fn yard_row(sheet: &[Vec<String>], name: &str) -> String {
    let h = heading_row(sheet);
    let r = sheet.iter().skip(h + 1).find(|r| r.first().map(String::as_str) == Some(name)).unwrap_or_else(|| panic!("no row {name}"));
    r[1..5].join("|")
}

fn the_line<'a>(est: &'a view::Estimate, path: &str, name: &str) -> &'a view::SheetLine {
    est.lines.iter().find(|l| l.path == path && l.description == name).unwrap_or_else(|| panic!("{path} has no {name:?}"))
}

fn supply(job: &mut Job, material: &str) -> Supply {
    let mut q = job.world.query::<(&Node, &Kind, &Supply)>();
    q.iter(&job.world).find(|(n, k, _)| **k == Kind::Material && n.name == material).map(|(_, _, s)| s.clone()).unwrap_or_else(|| panic!("no material {material}"))
}

#[test]
fn d1_a_walls_gypsum_line_is_a_fraction_and_the_yards_row_is_whole() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    // The living room's ceiling: 614.7188 SF x 1.10 / 32 = 21.1310 sheet (it was 22).
    let ceiling = the_line(&est, "room-0039", "Ceiling board");
    assert_eq!(ceiling.priced.unit, "sheet");
    assert!((ceiling.priced.value.unwrap() - 614.7188 * 1.1 / 32.0).abs() < 1e-3, "{:?}", ceiling.priced.value);
    // The south wall's board, on its inside face (contract 464F): 325 SF (39.5 x 10 less 70) x 1.10 / 32 = 11.1719 sheet.
    let wall = the_line(&est, "wall-0010", "Gypsum board, inside face");
    assert!((wall.priced.value.unwrap() - 325.0 * 1.1 / 32.0).abs() < 1e-3, "{:?}", wall.priced.value);
    assert!(near(wall.amount.value.unwrap(), 325.0 * 1.1 / 32.0 * 14.20), "{:?}", wall.amount.value);
    let sheet = export::values(&export::lens_out(&mut job, Lens::Supplier));
    assert_eq!(yard_row(&sheet, "Gypsum board"), "222|sheet|Assumed|4x8, 1/2 in; includes 10 % waste; 221.8599 sheet worked out");
    // Contract 452B2: 2,622 x 1.05 / 32, wall by wall, 86.0346 sheets of wall sheathing (81.9376, 82 to buy, with no waste), and
    // 1,154.25 x 1.05 / 32 = 37.8738 of subfloor (1,120 and 36.75 before contract 488F2); each Assumed as its waste and its thickness are.
    assert_eq!(yard_row(&sheet, "Wall sheathing"), "87|sheet|Assumed|4x8, 7/16 in; includes 5 % waste; 86.0346 sheet worked out");
    assert_eq!(yard_row(&sheet, "Roof sheathing"), "49|sheet|Assumed|4x8, 7/16 in; includes 10 % waste; 48.4248 sheet worked out");
    assert_eq!(yard_row(&sheet, "Subfloor"), "38|sheet|Assumed|4x8, 23/32 in; includes 5 % waste; 37.8738 sheet worked out");
}

#[test]
fn d2_the_sheet_rows_and_the_recap_against_the_hand_figures() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let dollars = |what: &str| est.lines.iter().filter(|l| !l.off && l.class == Some(Class::Material) && l.material.as_deref() == Some(what)).filter_map(|l| l.amount.value).sum::<f64>();
    for (what, by_hand) in [("Gypsum board", 3150.38), ("Wall sheathing", 1841.14), ("Roof sheathing", 1142.84), ("Subfloor", 1382.39), ("Underlayment paper", 226.88), ("Concrete", 3899.68), ("Joint tape", 45.87), ("Joint compound", 293.27)] {
        assert!(near(dollars(what), by_hand), "{what}: {} (by hand {by_hand})", dollars(what));
    }
    let adds = export::whole_adds(&est);
    for (what, worked, whole, added) in [("Gypsum board", 221.8599, 222.0, 1.99), ("Wall sheathing", 86.0346, 87.0, 20.66), ("Subfloor", 37.8738, 38.0, 4.61), ("Roof sheathing", 48.4248, 49.0, 13.57), ("Gravel base, 4 in", 14.25, 15.0, 28.50), ("Concrete, 4 in slab", 14.9625, 15.0, 6.19), ("Underlayment paper", 3.9117, 4.0, 5.12), ("Concrete", 24.6816, 25.0, 50.31), ("Joint tape", 9.5518, 10.0, 2.15), ("Joint compound", 13.4822, 14.0, 11.26)] {
        let row = adds.rows.iter().find(|r| r.what == what).unwrap_or_else(|| panic!("no row {what}: {:?}", adds.rows));
        assert!((row.worked - worked).abs() < 1e-9 && row.whole == whole, "{what}: {row:?}");
        assert_eq!(row.adds.map(|d| near(d, added)), Some(true), "{what}: {row:?}");
    }
    // The subfloor's 35 sheets were whole and added nothing; its 37.8738 with waste are bought as 38, a row above (contract 452B2).
    assert_eq!(adds.rows.iter().filter(|r| r.what == "Subfloor").count(), 1);
    // Contract 410D: the gravel and the slab's concrete (y23).
    assert_eq!(adds.materials, 17);
    assert!(near(adds.dollars.unwrap(), 484.95), "{:?}", adds.dollars);
    assert_eq!(adds.said().as_deref(), Some("17 materials sold whole; not in the price"));
    let row = |c: Class| est.classes.iter().find(|x| x.class == c).and_then(|x| x.total.value).unwrap();
    // Contract 410D: +17.90 (demos/samplejob.md round 9). Contract 452B2, the starter's waste: +1,034.02.
    // Contract 488F2, the house's mistakes mended: Material +171.93, Labor +44.98, job cost +249.97 (demos/samplejob.md).
    assert!(near(row(Class::Material), 126_499.31), "{}", row(Class::Material));
    assert!(near(est.job_cost.value.unwrap(), 355_347.19));
    assert!(near(est.price.value.unwrap(), 422_152.46));
}

#[test]
fn d3_paper_by_the_roll_and_the_three_by_their_rate() {
    // (Its name kept from the first round; tape and compound are now by their package, screws by their rate.)
    let mut job = sample::house_assembled();
    let paper = supply(&mut job, "Underlayment paper");
    let o = paper.order.as_ref().expect("paper is ordered");
    assert_eq!((o.unit.as_str(), o.factor.value, o.factor.unit.as_str(), o.round_up, o.factor.status), ("roll", Some(500.0), "SF/roll", false, Status::Assumed));
    assert!(o.factor.source.contains("Roberts") && o.factor.source.contains("Aquabar B") && o.factor.source.contains("500 sq. ft. roll"), "{}", o.factor.source);
    assert_eq!(paper.price.unit, "$/roll");
    let est = view::estimate(&mut job);
    let line = the_line(&est, "room-0039", "Underlayment paper");
    assert_eq!(line.priced.unit, "roll");
    // To the four places a quantity is held to: 614.7188 / 500 = 1.2294.
    assert_eq!(line.priced.value, Some(1.2294));
    // Tape by the roll, compound by the pail: one figure, the rate over the package, and both named where it is from.
    for (material, unit, factor, per, package) in [
        ("Joint tape", "roll", 0.00148, "roll/SF", "250 ft roll: USG Sheetrock Brand Paper Joint Tape, submittal sheet J1736"),
        ("Joint compound", "pail", 0.002088889, "pail/SF", "4.5 gal pail: USG Sheetrock Brand Plus 3 Joint Compound (lightweight), interior finishing products catalog J1424"),
    ] {
        let s = supply(&mut job, material);
        let o = s.order.as_ref().unwrap_or_else(|| panic!("{material} is ordered"));
        assert_eq!((o.unit.as_str(), o.factor.value, o.factor.unit.as_str(), o.round_up, o.factor.status), (unit, Some(factor), per, false, Status::Assumed), "{material}");
        assert!(o.factor.source.starts_with("USG, Sheetrock finishing handbook") && o.factor.source.contains(package) && o.factor.source.ends_with("Division 9"), "{material}: {}", o.factor.source);
        assert_eq!(s.price.unit, format!("$/{unit}"), "{material}");
        assert!(export::sold_whole(unit), "{unit}");
    }
    let est = view::estimate(&mut job);
    // The south wall's board is on its inside face, 325 SF (contract 464F): tape x 0.00148 = 0.481 roll, compound
    // x 0.002088889 = 0.6789 pail.
    assert_eq!(the_line(&est, "wall-0010", "Joint tape").priced.value, Some(0.481));
    assert_eq!(the_line(&est, "wall-0010", "Joint compound").priced.value, Some(0.6789));
    // Screws stay by their rate of use, USG's (stopped on the package: no maker's page sells the box by weight).
    let s = supply(&mut job, "Board screws");
    let o = s.order.as_ref().expect("Board screws is ordered");
    assert_eq!((o.unit.as_str(), o.factor.value, o.factor.unit.as_str()), ("lb", Some(0.0027), "lb/SF"));
    assert!(o.factor.source.starts_with("USG"), "{}", o.factor.source);
}

#[test]
fn d4_cy_is_asked_for_whole_and_lf_sf_and_lb_are_not() {
    assert!(export::sold_whole("CY"));
    assert_eq!(export::bought_whole(24.6816, "CY"), (25.0, Some(24.6816)));
    for unit in ["LF", "SF", "lb"] {
        assert!(!export::sold_whole(unit), "{unit}");
        assert_eq!(export::bought_whole(2.5, unit), (2.5, None), "{unit}");
    }
    let mut job = sample::house_assembled();
    let sheet = export::values(&export::lens_out(&mut job, Lens::Supplier));
    assert_eq!(yard_row(&sheet, "Concrete"), "25|CY|Assumed|includes 5 % waste; 24.6816 CY worked out");
    assert_eq!(yard_row(&sheet, "Gravel base, 4 in"), "15|CY|Known|14.25 CY worked out");
    assert_eq!(yard_row(&sheet, "Header"), "198.33|LF|Assumed|2x10, 8 ft; 52 cuts from 8 ft, the longest 5'-3\"");
    assert_eq!(yard_row(&sheet, "Joint tape"), "10|roll|Assumed|250 ft roll; 9.5518 roll worked out");
    assert_eq!(yard_row(&sheet, "Joint compound"), "14|pail|Assumed|4.5 gal pail; 13.4822 pail worked out");
    assert_eq!(yard_row(&sheet, "Board screws"), "17.43|lb|Assumed|");
    // The pad's concrete takes the waste the other concrete rows have.
    let rows = buildos_world::building::shape::csv_rows(tables::STARTER_LIBRARY);
    let head = &rows[0];
    let at = |h: &str| head.iter().position(|x| x == h).unwrap();
    let pad = rows.iter().find(|r| r[at("Line")] == "Pad concrete").expect("a row Pad concrete");
    let footing = rows.iter().find(|r| r[at("Line")] == "Footing concrete").expect("a row Footing concrete");
    for h in ["Waste %", "Waste: how sure", "Waste: where from"] {
        assert_eq!(pad[at(h)], footing[at(h)], "{h}");
    }
    assert_eq!(pad[at("Waste %")], "5");
}

/// They were written once with their places until contract 469Y2: they are the builder's working notes, and stay with the builder
/// (call 482 point 6). `said_once` is held below.
#[test]
fn d5_a_note_on_many_lines_is_written_once_with_its_places() {
    let mut job = sample::house_assembled();
    let sheet = export::values(&export::lens_out(&mut job, Lens::Supplier));
    let note = |name: &str| yard_row(&sheet, name).splitn(4, '|').nth(3).unwrap().to_string();
    assert_eq!(note("Rafter, 2x8"), "8 ft");
    assert_eq!(note("Anchor bolt, 1/2 in, with nut and washer"), "");
    assert_eq!(note("Joist, 2x10"), "over 20 ft: ask the yard; longest 28'-6\"");
}

#[test]
fn d5_two_different_notes_are_both_written() {
    let p = |place: &str, note: &str| (place.to_string(), note.to_string());
    // Three places, one note: once, with its three places.
    assert_eq!(export::said_once(&[p("wall 1", "7.3333 rounded up to 8: a count is whole"), p("wall 2", "5.3333 rounded up to 6: a count is whole"), p("wall 5", "7.3333 rounded up to 8: a count is whole")]), "wall 1, wall 2, wall 5: a count is whole");
    // Two different notes: both said, each with its place; a count on one place keeps its figures.
    assert_eq!(export::said_once(&[p("wall 1", "3 rounded up to 4: a count is whole"), p("wall 2", "a stud under 6 in left out")]), "wall 1: 3 rounded up to 4: a count is whole; wall 2: a stud under 6 in left out");
    // One place with two lines of the same note: said once.
    assert_eq!(export::said_once(&[p("floor", "joists usually span the short way"), p("floor", "joists usually span the short way")]), "floor: joists usually span the short way");
    // A part shared and a part not: the shared once with every place, the other with its own.
    assert_eq!(export::said_once(&[p("plane 1", "1 piece under 6 in left out; not in this count"), p("plane 2", "not in this count")]), "plane 1: 1 piece under 6 in left out; plane 1, plane 2: not in this count");
}

#[test]
fn d6_the_yards_note_column_wraps_in_the_workbook() {
    let mut job = sample::house_assembled();
    let sheets = export::lens_out(&mut job, Lens::Supplier);
    let s = &sheets[0];
    let note = export::values(std::slice::from_ref(s))[s.head].iter().position(|c| c == "Note").unwrap();
    assert_eq!(s.wrap, vec![note]);
}
