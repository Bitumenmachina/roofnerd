//! Call 571: a unit cost typed on a line in the window, far from the one it replaces, is held. The house and its prices are made up;
//! `demos/pricew.md` has the figures.
use buildos_world::{file, sample, view};

/// The sample's south wall and its siding line, at $9.50/SF.
fn siding() -> (buildos_world::Job, String, &'static str) {
    let mut job = sample::house_priced();
    job.derive();
    let what = "Cedar lap siding, installed";
    let wall = view::estimate(&mut job).lines.iter().find(|l| l.description == what).map(|l| l.path.clone()).expect("a wall in cedar");
    (job, wall, what)
}

#[test]
fn a_price_a_thousand_times_the_lines_own_is_held_and_nothing_is_set() {
    let (mut job, wall, what) = siding();
    let before = file::save(&mut job);
    let held = crate::tools::far_typed(&mut job, &wall, Some(what), "9,500").expect("held");
    assert_eq!(held, "$9,500.00/SF is 1,000 times the job's $9.50/SF");
    // With what to do after it, it is one line of the message card (78 letters).
    assert!(format!("Held: {held}. Enter again to take it.").chars().count() <= crate::panels::SAID_HOLDS);
    assert_eq!(file::save(&mut job), before, "trying it set nothing");
}

#[test]
fn a_price_near_the_lines_own_and_a_first_price_are_not_held() {
    let (mut job, wall, what) = siding();
    assert_eq!(crate::tools::far_typed(&mut job, &wall, Some(what), "10.25"), None);
    // Half or less is far too: 4.75 is half of 9.50.
    assert!(crate::tools::far_typed(&mut job, &wall, Some(what), "4.75").is_some());
    // A line with no price has none to be set against.
    job.set_on_line(&wall, "unit_cost", Some(what), None, buildos_world::value::Status::Unknown, "no price entered").unwrap();
    job.derive();
    assert_eq!(crate::tools::far_typed(&mut job, &wall, Some(what), "9,500"), None);
}

/// The money columns of the line items: 96 on an ordinary sheet, and wide enough for a six-figure amount with its mark.
#[test]
fn a_six_figure_amount_keeps_its_mark() {
    let (mut job, wall, what) = siding();
    let est = view::estimate(&mut job);
    let before = crate::sheet::money_column_for_test(&est);
    job.set_on_line(&wall, "unit_cost", Some(what), Some("2,400"), buildos_world::value::Status::Assumed, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let line = est.lines.iter().find(|l| l.path == wall && l.description == what).unwrap();
    let said = view::money(line.amount.value.unwrap());
    assert!(said.len() >= "$100,000.00".len(), "{said}");
    let after = crate::sheet::money_column_for_test(&est);
    // Eight figures and three marks of punctuation at 12.5: 84 and a quarter, and 25 for the mark and the cell.
    assert!(after >= 109.0 && after > before, "{before} then {after}");
}

