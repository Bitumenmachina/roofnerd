//! Contract 473M, point 7: the line of its walls a slab goes to (outside face or center lines, `set <floor> edge`) is a row of the field's
//! sheet, and what the field wrote comes back. By hand: walls 6 in thick on center lines 32 by 24 ft; to the outside face the slab is
//! 32.5 x 24.5 = 796.25 SF, to the center lines 32 x 24 = 768 SF.

use buildos_world::editing::{self as ed, Entered, FloorBy, Top};
use buildos_world::fieldsheet;
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const TRACED: Entered = Entered { status: Status::Assumed, source: "read off a made-up plan" };

fn made() -> (Job, String) {
    let mut job = Job::new("A slab's edge (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let wt = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    let ft = ed::floor_type(&mut job, "slab 4 in", "4 in", KNOWN).unwrap();
    ed::walls(&mut job, &level, &wt, &[[0.0, 0.0], [32.0, 0.0], [32.0, 24.0], [0.0, 24.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let floor = ed::floor(&mut job, &level, &ft, FloorBy::WallsAs(ed::ByWalls::default()), KNOWN).unwrap().path;
    // Said to go to the outside face, and not looked at yet: a question for the field.
    ed::floor_edge(&mut job, &floor, "outside face", TRACED).unwrap();
    job.derive();
    (job, floor)
}

fn edge(job: &mut Job, floor: &str) -> (String, Status, String) {
    let el = view::elements(job).into_iter().find(|e| e.path == floor).unwrap();
    let r = el.rows.iter().find(|r| r.label == "edge").unwrap();
    (r.text.clone(), r.status, r.basis.clone())
}

fn area(job: &mut Job, floor: &str) -> f64 {
    job.derive();
    let e = job.find(floor).unwrap();
    job.world.get::<Measure>(e).unwrap().0["plan_area"].value.unwrap()
}

fn sheet_with(job: &mut Job, found: &str) -> Vec<Vec<String>> {
    let mut table = fieldsheet::make(job).table();
    let row = table.iter_mut().find(|r| r[9].ends_with(" edge")).expect("the edge is a row of the sheet");
    assert!(row.iter().any(|c| c.contains("outside face or centerline")), "it says the two answers: {row:?}");
    row[6] = found.to_string();
    row[7] = "JM".to_string();
    row[8] = "2026-11-26".to_string();
    table
}

fn bring(job: &mut Job, table: &[Vec<String>]) -> Result<String, Vec<String>> {
    let numbers: Vec<usize> = (1..=table.len()).collect();
    fieldsheet::bring(job, table, &numbers, "sheet.csv", false).map(|b| format!("{b:?}"))
}

#[test]
fn an_edge_found_at_the_center_lines_comes_back_known_and_the_slab_with_it() {
    let (mut job, floor) = made();
    assert_eq!(area(&mut job, &floor), 796.25);
    let table = sheet_with(&mut job, "center lines");
    let said = bring(&mut job, &table).unwrap();
    let (text, status, basis) = edge(&mut job, &floor);
    assert_eq!((text.as_str(), status), ("center lines", Status::Known), "{said}");
    assert!(basis.contains("JM"), "says who read it: {basis}");
    assert_eq!(area(&mut job, &floor), 768.0);
    assert!(said.contains("768 SF and 112 LF now, now Known"), "{said}");
}

#[test]
fn an_edge_that_is_as_the_job_has_it_is_made_known_and_nothing_moves() {
    for same in ["same", "Outside face"] {
        let (mut job, floor) = made();
        let table = sheet_with(&mut job, same);
        bring(&mut job, &table).unwrap();
        let (text, status, _) = edge(&mut job, &floor);
        assert_eq!((text.as_str(), status), ("outside face", Status::Known), "{same}");
        assert_eq!(area(&mut job, &floor), 796.25);
    }
}

#[test]
fn a_word_that_is_neither_is_refused_and_a_blank_row_changes_nothing() {
    let (mut job, floor) = made();
    let before = file::save(&mut job);
    let table = sheet_with(&mut job, "6 in");
    assert!(bring(&mut job, &table).is_err(), "a length is no edge");
    assert_eq!(file::save(&mut job), before);
    let table = sheet_with(&mut job, "");
    let _ = bring(&mut job, &table);
    assert_eq!(edge(&mut job, &floor).1, Status::Assumed);
}

/// The window spells it "Centerlines": a sheet that says it so is read.
#[test]
fn the_windows_spelling_of_center_lines_is_read() {
    for said in ["Centerlines", "centerline"] {
        let (mut job, floor) = made();
        let table = sheet_with(&mut job, said);
        bring(&mut job, &table).unwrap_or_else(|e| panic!("{said}: {e:?}"));
        assert_eq!(edge(&mut job, &floor).0, "center lines", "{said}");
        assert_eq!(area(&mut job, &floor), 768.0, "{said}");
    }
}
