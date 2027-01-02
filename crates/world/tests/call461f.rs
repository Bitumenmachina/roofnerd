//! Call 461 point 4 (contract 461F): the field's sheet takes what the field writes. The job is made up: one wall with four
//! typed lines and a traced heat pump, as in `demos/fieldnotes.md`, whose figures are worked by hand there.

use buildos_world::editing::{self as ed, Entered, Reading, Top};
use buildos_world::fieldsheet::{self, Brought};
use buildos_world::value::Status;
use buildos_world::vif::vif;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const TRACED: Entered = Entered { status: Status::Assumed, source: "scaled off a made-up plan" };

/// Two levels traced, a wall with a line in SF and a line in EA typed on it, and a duct traced.
fn made() -> (Job, String, String, String, String) {
    let mut job = Job::new("Field notes (not a real job)", "test", "test");
    let ground = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let upper = ed::storey(&mut job, "upper", "9 ft", "8 ft", TRACED).unwrap();
    let wt = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    let wall = ed::walls(&mut job, &ground, &wt, &[[0.0, 0.0], [24.0, 0.0]], false, Top::Level(&upper), KNOWN).unwrap()[0].clone();
    for (line, measure, price) in [("Patch siding", "60 SF", "$3.00/SF"), ("Shutters", "4 EA", "$50.00/EA")] {
        job.add_line_measured(&wall, line, measure, Some(Class::Material), false, Status::Assumed, "walked it").unwrap();
        job.set_on_line(&wall, "unit_cost", Some(line), Some(price), Status::Known, "made-up list").unwrap();
    }
    let dt = ed::segment_type(&mut job, "12 x 8", Kind::Duct, "12 in", Some("8 in"), KNOWN).unwrap();
    let duct = ed::runs(&mut job, &ground, Kind::Duct, &dt, &[[2.0, 8.0], [22.0, 8.0]], "8 ft", None, TRACED).unwrap().remove(0);
    job.derive();
    (job, ground, upper, wall, duct)
}

fn bring(job: &mut Job, table: &[Vec<String>]) -> Result<Brought, Vec<String>> {
    fieldsheet::bring(job, table, &(1..=table.len()).collect::<Vec<_>>(), "s.csv", false)
}

/// A value's reference as the sheet has it since call 464 part D: the thing's number, and never its place in the file.
fn by_number(reference: &str) -> String {
    let (thing, rest) = reference.split_once(' ').unwrap();
    let number: u32 = thing.rsplit('-').next().unwrap().parse().unwrap();
    format!("{number} {rest}")
}

fn fill(table: &mut [Vec<String>], reference: &str, found: &str) {
    let reference = by_number(reference);
    let row = table.iter_mut().find(|r| r[9] == reference).unwrap_or_else(|| panic!("no row {reference}"));
    row[6] = found.to_string();
    row[7] = "JM".to_string();
    row[8] = "2026-12-25".to_string();
}

fn value(job: &mut Job, path: &str, label: &str) -> (String, Status, String) {
    let el = view::elements(job).into_iter().find(|e| e.path == path).unwrap();
    let r = el.rows.into_iter().find(|r| r.label == label && !r.derived).unwrap();
    (r.text, r.status, r.basis)
}

/// One row filled with `found`: "taken", "noted" or "refused".
fn one(reference: impl Fn(&(Job, String, String, String, String)) -> String, found: &str) -> &'static str {
    let mut m = made();
    let mut table = fieldsheet::make(&mut m.0).table();
    let reference = reference(&m);
    fill(&mut table, &reference, found);
    match bring(&mut m.0, &table) {
        Ok(b) if b.done.len() == 1 => "taken",
        Ok(b) if b.noted.len() == 1 => "noted",
        Ok(b) => panic!("{b:?}"),
        Err(_) => "refused",
    }
}

#[test]
fn a_reading_is_read_or_refused_and_words_are_kept_as_a_note() {
    let height = |m: &(Job, String, String, String, String)| format!("{} level height", m.1);
    for (found, want) in [
        ("8'10\"1/2", "taken"), ("8 ft 11 in", "taken"), ("same", "taken"), ("as drawn", "taken"),
        ("9", "refused"), ("about nine feet", "refused"), ("9 ft or so", "refused"), ("9'?", "refused"), ("12 - 6", "refused"), ("-", "refused"),
        // A figure is a reading: two sizes where one length is asked are refused, not kept as words (call 567; they were "noted").
        ("24 x 30", "refused"), ("24x30", "refused"), ("24 in x 30 in", "refused"), ("Different unit, 4 ton", "noted"), ("not as drawn", "noted"),
        ("not as drawn: 24 x 30", "noted"),
        ("not as drawn, 10 ft or so", "noted"), ("ask the plumber", "noted"),
    ] {
        assert_eq!(one(height, found), want, "{found}");
    }
    // A value that is not one length: a length is refused for it, words are kept.
    let line = |m: &(Job, String, String, String, String)| format!("{} line on the plan", m.4);
    for (found, want) in [("same", "taken"), ("10 ft", "refused"), ("runs the other side of the beam", "noted"), ("24 x 30", "refused")] {
        assert_eq!(one(line, found), want, "{found}");
    }
}

#[test]
fn only_a_row_that_counts_reads_without_its_unit() {
    let shutters = |m: &(Job, String, String, String, String)| format!("{} \"Shutters\" measured", m.3);
    let siding = |m: &(Job, String, String, String, String)| format!("{} \"Patch siding\" measured", m.3);
    for (found, want) in [("6", "taken"), ("6 EA", "taken"), ("2.5", "refused"), ("6 SQFT or so", "refused"), ("not as drawn, 6 SQFT or so", "noted")] {
        assert_eq!(one(shutters, found), want, "{found}");
    }
    assert_eq!(one(siding, "72"), "refused");
    let mut m = made();
    let mut table = fieldsheet::make(&mut m.0).table();
    fill(&mut table, &shutters(&m), "6");
    bring(&mut m.0, &table).unwrap();
    let e = m.0.find(&m.3).unwrap();
    let v = m.0.world.get::<Cost>(e).unwrap().lines[1].inputs["measured"].clone();
    assert_eq!((v.value, v.unit.as_str(), v.status), (Some(units::Len::One(6.0)), "EA", Status::Known));
}

#[test]
fn a_note_changes_the_source_of_its_own_value_and_nothing_else_of_the_job() {
    let mut m = made();
    let before = file::save(&mut m.0);
    let was = value(&mut m.0, &m.4, "line on the plan");
    let mut table = fieldsheet::make(&mut m.0).table();
    // What would end the note, or a floor's following, is not left in it.
    fill(&mut table, &format!("{} line on the plan", m.4), "over a foot [see photo]; not as drawn");
    let brought = bring(&mut m.0, &table).unwrap();
    assert_eq!((brought.done.len(), brought.noted.len(), brought.not_taken.len()), (0, 1, 0));
    let now = value(&mut m.0, &m.4, "line on the plan");
    assert_eq!((&now.0, now.1), (&was.0, Status::Assumed));
    assert!(now.2.starts_with(&format!("{} [the field says \"over a foot (see photo), not as drawn\" (JM, 2026-12-25, field sheet", was.2)), "{}", now.2);
    let after = file::save(&mut m.0);
    let moved: Vec<(&str, &str)> = before.lines().zip(after.lines()).filter(|(a, b)| a != b).collect();
    assert_eq!((before.lines().count(), moved.len()), (after.lines().count(), 1), "{moved:?}");
    // The same sheet again writes nothing twice.
    bring(&mut m.0, &table).unwrap();
    assert_eq!(file::save(&mut m.0), after);
    // The list asks still, with the words beside it, until it is measured.
    let list = |job: &mut Job| vif(job).questions.iter().map(|q| q.to_do()).collect::<Vec<_>>().join("\n");
    assert!(list(&mut m.0).contains("On its line on the plan, the field says \"over a foot"), "{}", list(&mut m.0));
    ed::measure(&mut m.0, &m.4, "line on the plan", Reading::Same, None, "KT on site").unwrap();
    assert!(!list(&mut m.0).contains("the field says"));
}

#[test]
fn a_note_on_a_floor_that_follows_the_one_below_is_kept_when_that_one_is_measured() {
    let mut m = made();
    let mut table = fieldsheet::make(&mut m.0).table();
    fill(&mut table, &format!("{} level height", m.1), "8'10\"1/2");
    fill(&mut table, &format!("{} elevation", m.1), "same");
    fill(&mut table, &format!("{} elevation", m.2), "not as drawn");
    let brought = bring(&mut m.0, &table).unwrap();
    assert_eq!((brought.done.len(), brought.noted.len()), (2, 1));
    // 8 ft 10 1/2 in is 8.875 ft: a Known floor and a Known height make the floor above Known. The words are kept and the reply says so.
    assert!(brought.noted[0].said.contains("it is 8.875 ft, Known by what else this sheet measured"), "{}", brought.noted[0].said);
    let upper = value(&mut m.0, &m.2, "elevation");
    assert_eq!((upper.0.as_str(), upper.1), ("8.875 ft", Status::Known));
    assert!(upper.2.contains("the field says \"not as drawn\""), "{}", upper.2);
    // It goes on following the floor below.
    ed::measure(&mut m.0, &m.1, "level height", Reading::Length("8 ft"), None, "KT").unwrap();
    assert_eq!(value(&mut m.0, &m.2, "elevation").0, "8 ft");
}

#[test]
fn a_note_goes_on_a_typed_line_and_never_over_a_measurement() {
    let mut m = made();
    let reference = format!("{} \"Patch siding\" measured", m.3);
    let mut table = fieldsheet::make(&mut m.0).table();
    fill(&mut table, &reference, "different siding altogether");
    let brought = bring(&mut m.0, &table).unwrap();
    assert!(brought.noted[0].said.contains("it stays 60 SF, Assumed"), "{}", brought.noted[0].said);
    assert!(vif(&mut m.0).questions.iter().any(|q| q.to_do().contains("On \"Patch siding\" (60 SF), the field says \"different siding altogether\"")));
    // Measured since: words do not make it less than Known, with --anyway or without.
    ed::measure_on_line(&mut m.0, &m.3, "Patch siding", "measured", Reading::Length("72 SF"), "KT").unwrap();
    let after = file::save(&mut m.0);
    for anyway in [false, true] {
        let why = fieldsheet::bring(&mut m.0, &table, &(1..=table.len()).collect::<Vec<_>>(), "s.csv", anyway).unwrap_err();
        assert!(why.last().unwrap().contains("nothing was brought in"), "{why:?}");
        assert_eq!(file::save(&mut m.0), after);
    }
}

#[test]
fn two_rows_for_one_value_are_both_left_and_the_rest_are_taken() {
    let mut m = made();
    let mut table = fieldsheet::make(&mut m.0).table();
    let height = format!("{} level height", m.1);
    fill(&mut table, &height, "8 ft 10 in");
    let mut twice = table.iter().find(|r| r[9] == by_number(&height)).unwrap().clone();
    twice[6] = "8 ft 11 in".to_string();
    table.push(twice);
    fill(&mut table, &format!("{} type", m.4), "same");
    let brought = bring(&mut m.0, &table).unwrap();
    assert_eq!((brought.done.len(), brought.not_taken.len()), (1, 2), "{:?}", brought.not_taken);
    assert_eq!(value(&mut m.0, &m.1, "level height").1, Status::Assumed);
}

#[test]
fn every_row_of_the_made_up_whole_house_can_take_a_note() {
    let mut job = sample::house_priced();
    let price = view::estimate(&mut job).price;
    let sheet = fieldsheet::make(&mut job);
    let mut table = sheet.table();
    for r in table.iter_mut().skip(1).filter(|r| !r[9].is_empty()) {
        r[6] = "not as drawn".to_string();
        r[7] = "JM".to_string();  // a row that names no one is not taken (call 567)
    }
    let brought = bring(&mut job, &table).unwrap();
    assert_eq!((brought.noted.len(), brought.not_taken.len()), (sheet.rows.len(), 0), "{:?}", brought.not_taken);
    let after = view::estimate(&mut job).price;
    assert_eq!((after.value, after.status), (price.value, price.status));
    let again = fieldsheet::make(&mut job);
    assert_eq!(again.rows.iter().map(|r| (&r.reference, &r.had, r.how_sure)).collect::<Vec<_>>(), sheet.rows.iter().map(|r| (&r.reference, &r.had, r.how_sure)).collect::<Vec<_>>());
    assert!(again.rows.iter().all(|r| r.to_do.contains("the field says \"not as drawn\"")));
}
