//! Contract 500W, piece A, point 4: what is said of a door just added puts no quotation inside a quotation.
use buildos_world::components::Kind;
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::{tables, Job, Status};

const HOW: Entered = Entered { status: Status::Assumed, source: "made-up sketch" };

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| {
            let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
            for c in line.chars() {
                match (c, quoted) {
                    ('"', _) => quoted = !quoted,
                    (',', false) => out.push(std::mem::take(&mut cell)),
                    (c, _) => cell.push(c),
                }
            }
            out.push(cell);
            out
        })
        .collect()
}

/// A door type of the starter's interior door, named for its size as the tool offers it, 6' 8" with its inch mark, and one typed "7 ft".
#[test]
fn a_door_added_is_said_with_no_quotation_inside_a_quotation() {
    let mut job = Job::new("A made-up cottage (not a real job)", "test", "2026-12-26");
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", HOW).unwrap();
    let t = ed::wall_type_for(&mut job, "6 in", HOW).unwrap();
    let wall = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [20.0, 0.0]], false, Top::Height("9 ft"), HOW).unwrap().remove(0);
    let mut said = |height: &str, at: &str| {
        let t = ed::opening_type_priced(&mut job, Kind::Door, "3 ft", height, Some("Interior door"), HOW).unwrap();
        let door = ed::opening(&mut job, &wall, Kind::Door, &t, OnWall::Offset(at), "0 ft", HOW).unwrap();
        job.derive();
        ed::drawn_said(&mut job, &[door])
    };
    assert_eq!(said("6' 8\"", "5 ft"), ["priced as \"Interior door\", by its type, Interior door, 3 ft by 6' 8\""]);
    // A type whose name has no inch mark in it is quoted as it was.
    assert_eq!(said("7 ft", "14 ft"), ["priced as \"Interior door\", by its type \"Interior door, 3 ft by 7 ft\""]);
}
