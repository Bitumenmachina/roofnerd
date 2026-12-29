//! Contract 542S (call 542): the yard's own sheet, filled in, prices every row it asked; a size is read under a yard's heads and
//! is never passed over; the sheet says how much is in a roll, a pail, a bag and a piece; a price with nothing to check it
//! against is named. The job is `call538c`'s shed: two walls 40 ft long, 9 ft and 12 ft high, one window 3'-0" x 4'-0" and two
//! 6'-0" x 4'-0". Every name and price is made up; the figures by hand are beside each.

use buildos_world::building::shape::csv_rows;
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::export::{self, Lens};
use buildos_world::pricelist::price_list;
use buildos_world::tables::{self, Brought};
use buildos_world::value::Status;
use buildos_world::{file, view, Job, Kind};

const BOARD: &str = "Gypsum board";
const WINDOW: &str = "Window unit";
const SMALL: &str = "3'-0\" x 4'-0\", W3040";
const WIDE: &str = "6'-0\" x 4'-0\", W6040";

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

fn sheet(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows = export::values(&export::lens_out(job, Lens::Supplier));
    rows.iter_mut().filter(|r| r.is_empty()).for_each(|r| r.push(String::new()));
    rows
}

fn list(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

fn bring(job: &mut Job, rows: &[Vec<String>], yard: Option<&str>) -> Brought {
    let b = tables::prices_in(job, rows, None, yard, false, Some(known())).unwrap();
    job.derive();
    let c = b.counts.as_ref().unwrap();
    assert_eq!(b.rows, c.taken + c.held + b.same + c.no_price + b.not_used.len(), "{:?} {b:?}", b.count_said());
    b
}

/// The rows of the sheet that ask a price: under its headings, with a unit.
fn asked(rows: &[Vec<String>]) -> usize {
    let at = rows.iter().position(|r| r[0] == "What to quote").unwrap();
    rows[at + 1..].iter().take_while(|r| r.len() > 2 && !r[2].is_empty()).count()
}

/// A price on each row of a thing, at a size where one is said; `*` is every row.
fn typed(sheet: &mut [Vec<String>], name: &str, size: &str, text: &str) {
    let at = sheet.iter().position(|r| r[0] == "What to quote").unwrap();
    let mut n = 0;
    for r in sheet[at + 1..].iter_mut().filter(|r| r.len() > 4 && !r[2].is_empty() && (name == "*" || r[0] == name) && (size.is_empty() || r[4].split(';').next() == Some(size))) {
        r.resize(6, String::new());
        r[5] = text.into();
        n += 1;
    }
    assert!(n > 0, "no row of {name}, {size}");
}

fn yard_total(job: &mut Job, yard: &str) -> Option<f64> {
    view::estimate(job).at_supplier.into_iter().find(|s| s.0 == yard).and_then(|s| s.1.value)
}

/// What each window's own line is priced at.
fn windows(job: &mut Job) -> Vec<Option<f64>> {
    view::estimate(job).lines.iter().filter(|l| l.description == WINDOW).map(|l| l.unit_cost.as_ref().and_then(|v| v.value)).collect()
}

fn note(rows: &[Vec<String>], name: &str) -> String {
    rows.iter().find(|r| r[0] == name).unwrap_or_else(|| panic!("no row of {name}"))[4].clone()
}

fn why(b: &Brought) -> &str {
    assert_eq!(b.not_used.len(), 1, "{b:?}");
    &b.not_used[0].1
}

// ---- 1. Every row the sheet asked is taken ----

#[test]
fn every_row_of_the_sheet_filled_in_is_set() {
    let (mut job, _) = shed();
    let mut s = sheet(&mut job);
    let n = asked(&s);
    typed(&mut s, "*", "", "10");
    let b = bring(&mut job, &s, Some("Yard"));
    assert_eq!((b.counts.as_ref().unwrap().taken, b.not_used.len()), (n, 0), "{b:?}");
    // Its total is each quantity the sheet writes, at $10.00.
    let at = s.iter().position(|r| r[0] == "What to quote").unwrap();
    let by_hand: f64 = s[at + 1..=at + n].iter().map(|r| r[1].replace(',', "").parse::<f64>().unwrap() * 10.0).sum();
    assert!((yard_total(&mut job, "Yard").unwrap() - by_hand).abs() < 0.005, "{:?} {by_hand}", yard_total(&mut job, "Yard"));
    // The same sheet again changes nothing.
    let again = bring(&mut job, &s, Some("Yard"));
    assert_eq!((again.counts.as_ref().unwrap().taken, again.same), (0, n), "{again:?}");
}

#[test]
fn two_sizes_at_one_price_and_at_two() {
    // By hand: 1 x 500 + 2 x 500 = 1,500; 1 x 200 + 2 x 800 = 1,800.
    for (small, wide, all) in [(500.0, 500.0, 1500.0), (200.0, 800.0, 1800.0)] {
        let (mut job, _) = shed();
        let mut s = sheet(&mut job);
        typed(&mut s, WINDOW, SMALL, &small.to_string());
        typed(&mut s, WINDOW, WIDE, &wide.to_string());
        let b = bring(&mut job, &s, Some("Yard"));
        assert_eq!((b.counts.as_ref().unwrap().taken, b.not_used.len()), (2, 0), "{b:?}");
        assert!(b.done.contains(&format!("Window unit, {WIDE}: ${wide:.2}/EA, set on its 2 lines")), "{:?}", b.done);
        assert_eq!(windows(&mut job), [Some(small), Some(wide), Some(wide)]);
        assert_eq!(yard_total(&mut job, "Yard"), Some(all));
    }
}

#[test]
fn a_line_with_our_price_keeps_it_and_each_yards_quote_is_beside_it() {
    let (mut job, _) = shed();
    let mut ours = sheet(&mut job);
    typed(&mut ours, WINDOW, "", "450");
    bring(&mut job, &ours, None);
    let cost = view::estimate(&mut job).job_cost.value;
    let mut s = sheet(&mut job);
    typed(&mut s, WINDOW, "", "10");
    let b = bring(&mut job, &s, Some("Cedar"));
    assert!(b.not_used.is_empty() && b.held.is_empty(), "{b:?}");
    assert!(b.notes.iter().any(|n| n.contains("half of it or less; check the unit") && n.contains("(ours $450.00/EA)")), "{:?}", b.notes);
    typed(&mut s, WINDOW, WIDE, "600");
    typed(&mut s, WINDOW, SMALL, "400");
    bring(&mut job, &s, Some("Oak"));
    assert_eq!(windows(&mut job), [Some(450.0); 3]);
    assert_eq!(view::estimate(&mut job).job_cost.value, cost);
    // By hand: 3 x 10; 400 + 2 x 600.
    assert_eq!((yard_total(&mut job, "Cedar"), yard_total(&mut job, "Oak")), (Some(30.0), Some(1600.0)));
    // On the price list it has no price of ours, and what each yard would bill.
    let list = price_list(&mut job);
    let row = list.rows.iter().find(|r| r.name == WINDOW).unwrap();
    assert_eq!(row.price.value, None);
    assert_eq!(row.suppliers.iter().map(|c| c.as_ref().unwrap().riding).collect::<Vec<_>>(), [Some(30.0), Some(1600.0)]);
    // Our own list prices the lines still, and leaves both quotes.
    typed(&mut ours, WINDOW, "", "460");
    let b = bring(&mut job, &ours, None);
    assert!(b.not_used.is_empty(), "{b:?}");
    assert_eq!(windows(&mut job), [Some(460.0); 3]);
    assert_eq!(yard_total(&mut job, "Oak"), Some(1600.0));
    // The saved job reads back the same.
    let text = file::save(&mut job);
    assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
}

#[test]
fn a_yards_price_far_from_its_own_earlier_one_is_held() {
    let (mut job, _) = shed();
    let mut s = sheet(&mut job);
    typed(&mut s, WINDOW, "", "500");
    bring(&mut job, &s, Some("Yard"));
    typed(&mut s, WINDOW, "", "1500");
    let b = bring(&mut job, &s, Some("Yard"));
    assert_eq!((b.counts.as_ref().unwrap().held, b.held.len()), (2, 2), "{b:?}");
    assert!(b.held[0].contains("3 times Yard's $500.00/EA"), "{:?}", b.held);
    assert_eq!(yard_total(&mut job, "Yard"), Some(1500.0));
}

#[test]
fn what_is_not_the_sheets_row_is_refused_with_what_to_do() {
    let (mut job, _) = shed();
    let blank = sheet(&mut job);
    let refused = |job: &mut Job, change: &dyn Fn(&mut Vec<String>)| {
        let mut s = blank.clone();
        let row = s.iter_mut().find(|r| r[0] == WINDOW && r[4].starts_with(SMALL)).unwrap();
        row.resize(6, String::new());
        row[5] = "500".into();
        change(row);
        let b = bring(job, &s, Some("Yard"));
        assert_eq!(b.counts.as_ref().unwrap().taken, 0, "{b:?}");
        why(&b).to_string()
    };
    assert_eq!(refused(&mut job, &|r| r[0] = "Vinyl windows".into()), "the job has no material called \"Vinyl windows\": use the job's name for it, or --add it");
    assert_eq!(refused(&mut job, &|r| r[4] = "2'-0\" x 3'-0\"".into()), "Window unit, 2'-0\" x 3'-0\": the job has none of that size");
    assert_eq!(refused(&mut job, &|r| r[4] = String::new()), "Window unit: its row does not say which size it is");
    assert_eq!(refused(&mut job, &|r| r[2] = "roll".into()), "Window unit: priced by the roll; the job buys it by the EA");
    // One size at two prices.
    let mut s = blank.clone();
    typed(&mut s, WINDOW, SMALL, "500");
    let mut other = s.iter().find(|r| r[0] == WINDOW && r[4].starts_with(SMALL)).unwrap().clone();
    // The size without its type is that size still.
    other[4] = "3-0 x 4-0".into();
    other[5] = "520".into();
    let at = s.iter().position(|r| r[0] == WINDOW).unwrap();
    s.insert(at, other);
    let b = bring(&mut job, &s, Some("Yard"));
    assert_eq!(b.not_used.len(), 2, "{b:?}");
    assert!(b.not_used[0].1.ends_with("this list gives it two prices; neither was used"), "{b:?}");
    assert_eq!(yard_total(&mut job, "Yard"), None);
}

// ---- 2. A size under a yard's heads ----

#[test]
fn a_size_is_read_under_each_of_a_yards_heads() {
    for head in ["Size", "Dimensions", "Dimension", "Dim", "Spec", "Pack size", "Sheet size", "DIM."] {
        for (size, taken) in [("4x12", false), ("4x8", true), ("4 x 8 x 1/2", true), ("48 x 120", false)] {
            let (mut job, _) = shed();
            let b = bring(&mut job, &list(&[&["Item", head, "UOM", "Price"], &[BOARD, size, "sheet", "19.50"]]), Some("Cedar"));
            assert_eq!(b.counts.as_ref().unwrap().taken, usize::from(taken), "{head} {size}: {b:?}");
            if !taken {
                assert_eq!(why(&b), format!("Gypsum board, {size}: the job has none of that size; it asks 4x8, 1/2 in"), "{head}");
            }
            assert!(b.columns_not_used.is_empty(), "{head}: {b:?}");
        }
    }
    // A grade under Spec is no size.
    let (mut job, _) = shed();
    let b = bring(&mut job, &list(&[&["Item", "Spec", "UOM", "Price"], &[BOARD, "Type X", "sheet", "19.50"]]), Some("Cedar"));
    assert_eq!((b.counts.as_ref().unwrap().taken, b.columns_not_used.clone()), (1, vec!["Spec".to_string()]), "{b:?}");
}

#[test]
fn a_size_in_a_column_not_read_stops_the_row() {
    let its = |name: &str, unit: &str, cell: &str| {
        let (mut job, _) = shed();
        bring(&mut job, &list(&[&["Item", "UOM", "Price", "Remarks"], &[name, unit, "19.50", cell]]), Some("Cedar"))
    };
    for (name, unit, size) in [(BOARD, "sheet", "4x12"), ("Weather barrier", "roll", "9x150"), ("Joint tape", "roll", "500 ft"), ("Joint compound", "pail", "5 gal")] {
        assert_eq!(why(&its(name, unit, size)), format!("{name}: its size, {size}, is under \"Remarks\", which is not read: head that column Size"));
    }
    for words in ["two weeks out", "2", "12/28", "call for 5 sheets or more", "lifts of 50"] {
        assert_eq!(its(BOARD, "sheet", words).counts.unwrap().taken, 1, "{words}");
    }
    // Beside a size that is read, one that agrees is no matter, and one that does not is.
    for (remarks, taken) in [("4 x 8", 1), ("4x12", 0)] {
        let (mut job, _) = shed();
        let b = bring(&mut job, &list(&[&["Item", "Size", "UOM", "Price", "Remarks"], &[BOARD, "4x8", "sheet", "19.50", remarks]]), Some("Cedar"));
        assert_eq!(b.counts.as_ref().unwrap().taken, taken, "{remarks}: {b:?}");
    }
}

// ---- 3. How much is in one ----

#[test]
fn the_sheet_says_how_much_is_in_a_roll_a_pail_and_a_piece() {
    let (mut job, _) = shed();
    let s = sheet(&mut job);
    // The price list's: 900 SF/roll; the 250 ft roll; the 4.5 gal pail.
    for (name, size) in [("Weather barrier", "900 SF roll"), ("Joint tape", "250 ft roll"), ("Joint compound", "4.5 gal pail")] {
        assert_eq!(note(&s, name).split("; ").next(), Some(size), "{name}");
    }
    // Come back as it was sent, it is that size's; at another it is not.
    let mut back = s.clone();
    typed(&mut back, "Joint compound", "", "18");
    assert_eq!(bring(&mut job, &back, Some("Cedar")).counts.unwrap().taken, 1);
    let row = back.iter_mut().find(|r| r[0] == "Joint compound").unwrap();
    row[4] = row[4].replace("4.5 gal", "5 gal");
    assert_eq!(why(&bring(&mut job, &back, Some("Oak"))), "Joint compound, 5 gal pail: the job has none of that size; it asks a 4.5 gal pail");
}

// ---- 5. What there was nothing to check against ----

#[test]
fn a_first_price_is_named() {
    let (mut job, _) = shed();
    let b = bring(&mut job, &list(&[&["Item", "UOM", "Price"], &[BOARD, "sheet", "14"]]), None);
    assert!(b.notes.contains(&"1 price had none before it: nothing to check it against: Gypsum board".to_string()), "{:?}", b.notes);
    let b = bring(&mut job, &list(&[&["Item", "UOM", "Price"], &[BOARD, "sheet", "15"], &["Joint tape", "roll", "5"], &["Joint compound", "pail", "18"]]), None);
    assert!(b.notes.contains(&"2 prices had none before them: nothing to check them against: Joint tape; Joint compound".to_string()), "{:?}", b.notes);
}
