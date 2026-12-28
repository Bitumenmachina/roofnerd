//! Call 538, contract 538B, the model's side: whose word a price list's row has, and the units a formula is typed in. Every name
//! and dollar is made up; each figure by hand is beside it.

use buildos_world::editing::Entered;
use buildos_world::tables::{self, Brought};
use buildos_world::value::Status;
use buildos_world::{file, sample, units, Class, Job, Supply};

const COPPER: &str = "Copper, 16 oz";

fn given() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "a phone call" }
}

fn list(rows: &[&[&str]]) -> Vec<Vec<String>> {
    rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

/// A list of one row for the copper: its price, how sure, where from.
fn one(price: &str, sure: &str, from: &str) -> Vec<Vec<String>> {
    list(&[&["Material", "Bought by", "Price", "How sure", "Where from"], &[COPPER, "lb", price, sure, from]])
}

fn copper(job: &mut Job) -> (Option<f64>, Status, String) {
    let mut q = job.world.query::<(&buildos_world::Node, &Supply)>();
    let s = q.iter(&job.world).find(|(n, _)| n.name == COPPER).unwrap().1;
    (s.price.value, s.price.status, s.price.source.clone())
}

fn brought(rows: &[Vec<String>], how: Entered) -> (Job, Brought) {
    let mut job = sample::priced();
    let b = tables::prices_in(&mut job, rows, None, None, false, Some(how)).unwrap();
    (job, b)
}

#[test]
fn whose_word_a_row_has() {
    let known = Entered { status: Status::Known, source: "a phone call" };
    for (sure, from, how, want) in [
        // Both its own: kept, whatever is said beside it.
        ("Known", "quote 12", given(), (Status::Known, "quote 12")),
        ("Assumed", "quote 12", known, (Status::Assumed, "quote 12")),
        // Neither: the word given.
        ("", "", given(), (Status::Assumed, "a phone call")),
        // One of the two: the other is the one given, and it is no surer than either.
        ("Known", "", given(), (Status::Assumed, "a phone call")),
        ("Assumed", "", known, (Status::Assumed, "a phone call")),
        ("", "quote 12", given(), (Status::Assumed, "quote 12")),
        // Unknown says nothing of a price that is there, and neither does a yard's "In stock".
        ("Unknown", "no price entered", known, (Status::Known, "a phone call")),
        ("In stock", "Mill 4", given(), (Status::Assumed, "a phone call")),
    ] {
        let (mut job, b) = brought(&one("7.77", sure, from), how);
        assert!(b.not_used.is_empty(), "{sure} {from}: {b:?}");
        assert_eq!(copper(&mut job), (Some(7.77), want.0, want.1.to_string()), "{sure} {from}");
    }
}

#[test]
fn our_own_row_with_a_yards_price_on_it_is_not_known_by_our_word() {
    // Every price typed over, so no row is ours unchanged: the yard's figure is not our quote's.
    let mut job = sample::priced();
    let (at, sure, from) = copper(&mut job);
    let sure = format!("{sure:?}");
    let back = one(&format!("{}", at.unwrap() * 1.1), &sure, &from);
    tables::prices_in(&mut job, &back, None, Some("Pine Yard"), false, Some(given())).unwrap();
    let mut q = job.world.query::<(&buildos_world::Node, &Supply)>();
    let quote = q.iter(&job.world).find(|(n, _)| n.name == COPPER).unwrap().1.quotes["Pine Yard"].clone();
    assert_eq!((quote.status, quote.source.as_str()), (Status::Assumed, "a phone call"));
}

#[test]
fn the_priced_sample_list_comes_back_as_it_went_out_whatever_is_said_beside_it() {
    let mut job = sample::priced();
    let out = tables::prices_out(&mut job);
    for how in [None, Some(given()), Some(Entered { status: Status::Known, source: "x" })] {
        tables::prices_in(&mut job, &out, None, None, false, how).unwrap();
        assert!(tables::prices_out(&mut job) == out, "{:?}", how.map(|h| h.source));
    }
}

/// What a line of its own on the job comes out as when `typed` is its quantity: its unit and how many.
fn line(on: &str, typed: &str) -> Result<(String, f64), String> {
    let mut job = Job::new("A shed (not a real job)", "test", "2026-12-28");
    job.add_line_measured("job-0001", "It", on, Some(Class::General), false, Status::Assumed, "made-up")?;
    job.set_formula("job-0001", Some("It"), typed, &[], Status::Assumed, "made-up")?;
    job.derive();
    // Saved and opened again it is the same.
    let text = file::save(&mut job);
    let (mut job, _) = file::load(&text).map_err(|e| e.to_string())?;
    assert_eq!(file::save(&mut job), text);
    let est = buildos_world::view::estimate(&mut job);
    let l = &est.lines[0];
    Ok((l.quantity.unit.clone(), l.quantity.value.ok_or(l.quantity.note.clone())?))
}

#[test]
fn what_is_typed_comes_out_in_its_unit() {
    for (on, typed, unit, n) in [
        ("1 SF", "500", "SF", 500.0),
        ("1 SF", "12 x 14 + 6 x 8", "SF", 216.0),
        ("1 LF", "1,200", "LF", 1200.0),
        ("1 CY", "3", "CY", 3.0),
        ("1 CY", "(2 + 3) / 2", "CY", 2.5),
        // A square is 100 SF; and 27 CF, a yard, over 4 in is 81 SF.
        ("1 SF", "5 SQ", "SF", 500.0),
        ("1 SF", "2 SQ + 50 SF", "SF", 250.0),
        ("1 SF", "1 CY / 4 in", "SF", 81.0),
        ("1 EA", "14", "EA", 14.0),
        ("1 SF", "4 EA", "EA", 4.0),
        ("1 SF", "4 each", "EA", 4.0),
        ("1 LS", "2", "LS", 2.0),
        ("1 hr", "2 x 8", "hr", 16.0),
        ("1 sheet", "1/2", "sheet", 0.5),
        ("2 M", "3", "M", 3.0),
        ("2 M", "3 M", "M", 3.0),
        ("1 hr", "3 days", "day", 3.0),
        // 5 m is five meters, 16.4042 LF, as a formula always read it.
        ("1 LF", "5 m", "LF", 5.0 / 0.3048),
    ] {
        let (u, x) = line(on, typed).unwrap_or_else(|why| panic!("{typed} on {on}: {why}"));
        assert!(u == unit && (x - n).abs() < 1e-6, "{typed} on {on}: {x} {u}, by hand {n} {unit}");
    }
    for typed in ["2 hr + 1 day", "2 hr * 3 sheets", "8 LF / 2 rolls", "2 rolls + 4 LF", "min(2 hr, 3 LF)"] {
        assert!(line("1 hr", typed).is_err(), "{typed}");
    }
}

#[test]
fn a_unit_the_estimate_prints_is_a_unit_a_line_takes() {
    for unit in units::LINE_UNITS {
        assert_eq!(units::parse_measure_on_line(&format!("2 {unit}")).unwrap(), (2.0, unit));
    }
    // What a figure of the house is measured in is the five it was.
    assert!(units::parse_measure("2 LS").is_err() && units::parse_measure_on_line("5 m").is_err());
}
