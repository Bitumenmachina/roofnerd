//! Contract 411B (call 411 point 5, call 418 point 2, call 421 point 4): the estimate stays exact and says what buying
//! whole adds, worked from the rule the yard's sheet buys by; and a line whose quantity holds waste says so. The figures
//! are worked by hand in `demos/yard.md` (y21). A made-up job; every name, price and figure is invented.

#[allow(dead_code)]
mod common;

use buildos_world::export::{self, Lens, Out};
use buildos_world::sample;
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::*;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.005
}

fn class(job: &mut Job, c: Class) -> f64 {
    view::estimate(job).classes.iter().find(|t| t.class == c).and_then(|t| t.total.value).expect("the row has a figure")
}

fn heading_row(sheet: &[Vec<String>]) -> usize {
    sheet.iter().position(|r| r.first().map(String::as_str) == Some("What to quote")).expect("the sheet has its headings")
}

fn note(sheet: &[Vec<String>], name: &str) -> String {
    let h = heading_row(sheet);
    let at = sheet[h].iter().position(|c| c == "Note").unwrap();
    sheet.iter().skip(h + 1).find(|r| r.first().map(String::as_str) == Some(name)).unwrap_or_else(|| panic!("no row {name}"))[at].clone()
}

fn material_path(job: &mut Job, name: &str) -> String {
    let mut q = job.world.query::<(&components::Node, &Kind)>();
    q.iter(&job.world).find(|(n, k)| **k == Kind::Material && n.name == name).map(|(n, _)| n.path.clone()).unwrap_or_else(|| panic!("no material {name}"))
}

#[test]
fn y21a_the_sample_says_what_buying_whole_adds_material_by_material() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let adds = export::whole_adds(&est);
    let by_hand = [
        ("Vapor barrier", "roll", 0.381, 1.0, 129.54, 210.46),
        ("Weather barrier", "roll", 2.5039, 3.0, 438.18, 86.82),
        ("Joint compound", "gal", 62.1296, 63.0, 310.65, 4.35),
        ("Primer", "gal", 18.8844, 19.0, 604.34, 3.70),
        ("Paint", "gal", 33.0479, 34.0, 1520.23, 43.80),
        ("Thinset mortar", "bag", 1.8826, 2.0, 45.19, 2.82),
        ("Grout", "bag", 0.9041, 1.0, 19.90, 2.11),
        ("Underlayment", "roll", 1.4088, 2.0, 133.84, 56.17),
    ];
    assert_eq!(adds.rows.len(), 8, "{:?}", adds.rows);
    for (what, unit, worked, whole, dollars, added) in by_hand {
        let row = adds.rows.iter().find(|r| r.what == what).unwrap_or_else(|| panic!("no row {what}: {:?}", adds.rows));
        assert_eq!(row.unit, unit, "{what}");
        assert!((row.worked - worked).abs() < 1e-9 && row.whole == whole, "{what}: {row:?}");
        assert_eq!(row.dollars.map(|d| near(d, dollars)), Some(true), "{what}: {row:?}");
        assert_eq!(row.adds.map(|d| near(d, added)), Some(true), "{what}: {row:?}");
    }
    assert!(near(adds.dollars.unwrap(), 410.23), "{:?}", adds.dollars);
    assert_eq!((adds.materials, adds.not_worked, adds.status), (8, 0, Status::Assumed));
    assert_eq!(adds.said().as_deref(), Some("8 materials sold whole; not in the price"));
    // Nothing is added to the price: the estimate stays exact (call 411 point 1).
    assert!(near(class(&mut job, Class::Material), 125_536.43));
    assert!(near(est.job_cost.value.unwrap(), 358_885.22));
    assert!(near(est.price.value.unwrap(), 426_355.64));
}

#[test]
fn y21a_the_figure_and_the_yards_sheet_are_one_rule() {
    // Every row the yard's sheet rounds is a row of the figure, at the same quantities, and no other.
    let mut job = sample::house_assembled();
    let sheet = export::values(&export::lens_out(&mut job, Lens::Supplier));
    let h = heading_row(&sheet);
    let rounded: Vec<(String, String, String, String)> = sheet
        .iter()
        .skip(h + 1)
        .take_while(|r| !r.is_empty())
        .filter_map(|r| {
            let worked = r[4].split("; ").find_map(|p| p.strip_suffix(&format!(" {} worked out", r[2])))?;
            Some((r[0].clone(), r[2].clone(), worked.to_string(), r[1].clone()))
        })
        .collect();
    let est = view::estimate(&mut job);
    let adds = export::whole_adds(&est);
    let figured: Vec<(String, String, String, String)> = adds.rows.iter().map(|r| (r.what.clone(), r.unit.clone(), format!("{}", r.worked), format!("{}", r.whole))).collect();
    assert_eq!(rounded, figured);
}

#[test]
fn y21a_the_workbooks_recap_says_it_under_no_total() {
    let mut job = sample::house_assembled();
    let book = export::estimate_out(&mut job, true);
    let recap = book.iter().find(|s| s.name == "Recap").unwrap();
    let at = recap.rows.iter().position(|r| r.first().map(Out::said).as_deref() == Some("Bought whole")).expect("a row Bought whole");
    let price = recap.rows.iter().position(|r| r.first().map(Out::said).as_deref() == Some("Price")).unwrap();
    assert!(at > price + 1 && recap.rows[at - 1].is_empty(), "after the price, a blank row between");
    let row = &recap.rows[at];
    assert!(matches!(row[1], Out::Dollars(x) if near(x, 410.23)), "{:?}", row[1]);
    assert_eq!(row[4].said(), "8 materials sold whole; not in the price; as written: Assumed");
    // No formula of the workbook takes it up.
    let r = at + 1;
    for sheet in &book {
        for cells in &sheet.rows {
            for c in cells {
                if let Out::Formula { text, .. } | Out::FormulaText { text, .. } | Out::FormulaCount { text, .. } = c {
                    assert!(!text.contains(&format!("Recap!B{r}")) && !(sheet.name == "Recap" && text.contains(&format!("B{r}"))), "{text}");
                }
            }
        }
    }
}

#[test]
fn y21b_the_plain_house_has_nothing_to_add() {
    let mut job = sample::house_priced();
    let est = view::estimate(&mut job);
    let adds = export::whole_adds(&est);
    assert_eq!((adds.rows.len(), adds.materials, adds.not_worked, adds.said()), (0, 0, 0, None));
    assert!(est.lines.iter().all(|l| l.waste.is_none()));
    let book = export::estimate_out(&mut job, true);
    assert!(!book.iter().flat_map(|s| &s.rows).any(|r| r.first().map(Out::said).as_deref() == Some("Bought whole")));
}

#[test]
fn y21c_a_material_with_no_price_is_counted_and_not_guessed() {
    let mut job = sample::house_assembled();
    let paint = material_path(&mut job, "Paint");
    job.set(&paint, "price", None, Status::Unknown, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let adds = export::whole_adds(&est);
    // Paint's $43.80 is not in it; the other seven are: 410.23 - 43.80 = 366.43.
    assert!(near(adds.dollars.unwrap(), 366.43), "{:?}", adds.dollars);
    assert_eq!((adds.materials, adds.not_worked), (7, 1));
    assert_eq!(adds.said().as_deref(), Some("7 materials sold whole; not in the price; 1 more has a line with no price"));
    assert_eq!(adds.rows.iter().find(|r| r.what == "Paint").map(|r| (r.dollars, r.adds)), Some((None, None)));
}

#[test]
fn y21d_a_line_with_waste_says_so_where_it_is_read() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let floor = est.lines.iter().find(|l| l.path == "room-0039" && l.description == "Hardwood flooring").unwrap();
    assert_eq!((floor.waste, floor.waste_said().as_deref()), (Some(5.0), Some("includes 5 % waste")));
    let paper = est.lines.iter().find(|l| l.path == "room-0039" && l.description == "Underlayment paper").unwrap();
    assert_eq!(paper.waste_said(), None);
    // The estimate's CSV and workbook, and the PM's sheet.
    for sheets in [export::estimate_out(&mut job, false), export::estimate_out(&mut job, true), export::lens_out(&mut job, Lens::Pm)] {
        let rows = export::values(&sheets[..1]);
        let head = rows.iter().position(|r| r.iter().any(|c| c == "Note")).unwrap();
        let at = rows[head].iter().position(|c| c == "Note").unwrap();
        let line = rows.iter().find(|r| r.first().map(String::as_str) == Some("living room") && r.get(1).map(String::as_str) == Some("Hardwood flooring")).unwrap();
        assert!(line[at].starts_with("made of \"Hardwood flooring\"; includes 5 % waste"), "{}", line[at]);
    }
    // The yard's sheet, where every counted line of a row holds the same waste.
    let sheet = export::values(&export::lens_out(&mut job, Lens::Supplier));
    assert_eq!(note(&sheet, "Hardwood flooring"), "includes 5 % waste");
    assert_eq!(note(&sheet, "Tile flooring"), "includes 10 % waste");
    assert_eq!(note(&sheet, "Gypsum board"), "includes 10 % waste");
    assert_eq!(note(&sheet, "Concrete"), "includes 5 % waste");
    assert_eq!(note(&sheet, "Paint"), "33.0479 gal worked out");
    // No quantity and no dollar moves.
    assert!(near(class(&mut job, Class::Material), 125_536.43));
}

#[test]
fn y21f_a_line_with_no_quantity_is_said_and_the_figure_is_not_known() {
    // Call 424 point 1 (the judge's B1). Two rooms' lines lose their quantity (the walls beside them marked not new,
    // lines kept: call 419's N2). Their ceilings are board, compound, primer and paint, each sold whole: four
    // materials one of whose lines has no quantity. What those lines will add is not in the figure, and it says so.
    use buildos_world::editing as ed;
    let mut job = sample::house_assembled();
    let k = || ed::Entered { status: Status::Known, source: "made-up" };
    ed::mark(&mut job, &["wall-0010".to_string()], WorkStatus::Existing, ed::ItsLines::Keep, k()).unwrap();
    ed::mark(&mut job, &["wall-0011".to_string()], WorkStatus::Demolish, ed::ItsLines::Keep, k()).unwrap();
    let est = view::estimate(&mut job);
    let adds = export::whole_adds(&est);
    assert_eq!(adds.no_quantity, 4, "{adds:?}");
    assert!(adds.status >= Status::Assumed);
    let said = adds.said().unwrap();
    assert!(said.ends_with("; 4 have a line with no quantity, not in this"), "{said}");
    // Nothing left out, nothing said of it.
    let mut whole = sample::house_assembled();
    let est = view::estimate(&mut whole);
    assert_eq!(export::whole_adds(&est).no_quantity, 0);
}
