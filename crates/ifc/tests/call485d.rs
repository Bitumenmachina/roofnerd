//! Call 485 (contract 485D point 6): a door's hinge and swing go out in the BIM file as buildingSMART has it, and come back; a door that
//! works another way is reported by name. The sentences and the four cases on paper are in `demos/doorhand.md`. Everything is made up.

use buildos_ifc::{import, write::export};
use buildos_world::building::{Hinge, Operation, Swing};
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::value::Status;
use buildos_world::*;

const WHEN: &str = "2026-01-31T09:30:00";
const KNOWN: Entered = Entered { status: Status::Known, source: "made-up survey" };
const FOUR: [(&str, &str); 4] = [("first", "left"), ("first", "right"), ("second", "left"), ("second", "right")];

/// Four walls round 30 ft by 20 ft, clockwise, and in the 30 ft wall one door for each of the four, then one with nothing said.
fn five_doors() -> Job {
    let mut job = Job::new("Doors (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", KNOWN).unwrap();
    let wt = ed::wall_type(&mut job, "Wall, 6 in", "6 in", KNOWN).unwrap();
    let door = ed::opening_type(&mut job, "Door, 3-0 x 7-0", Kind::Door, "3 ft", "7 ft", KNOWN).unwrap();
    let walls = ed::walls(&mut job, &level, &wt, &[[0.0, 0.0], [0.0, 20.0], [30.0, 20.0], [30.0, 0.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    for (i, at) in ["3 ft", "8 ft", "13 ft", "18 ft", "23 ft"].into_iter().enumerate() {
        let path = ed::opening(&mut job, &walls[1], Kind::Door, &door, OnWall::Offset(at), "0 ft", KNOWN).unwrap();
        if let Some((hinge, swing)) = FOUR.get(i) {
            job.set(&path, "hinge", Some(hinge), Status::Known, "made-up survey").unwrap();
            job.set(&path, "swing", Some(swing), Status::Known, "made-up survey").unwrap();
        }
    }
    job.derive();
    job
}

type Facts = Option<(Option<Hinge>, Option<Swing>, Status, f64)>;

fn read(text: &str) -> (Vec<(f64, Facts)>, Vec<String>) {
    let mut back = Job::new("read back (not a real job)", "test", "test");
    let brought = import(&mut back, text.as_bytes(), "doors.ifc", KNOWN).unwrap();
    let mut q = back.world.query::<(&Kind, &Opening)>();
    let mut doors: Vec<(f64, Facts)> = q
        .iter(&back.world)
        .filter(|(k, _)| **k == Kind::Door)
        .map(|(_, o)| (o.offset.feet().unwrap(), o.hinge.as_ref().map(|h| (h.value, o.swing.as_ref().unwrap().value, h.status, 0.0))))
        .collect();
    doors.sort_by(|a, b| a.0.total_cmp(&b.0));
    (doors, brought.notes)
}

fn is(got: &Facts, hinge: Hinge, swing: Swing) {
    assert_eq!(*got, Some((Some(hinge), Some(swing), Status::Assumed, 0.0)));
}

fn operations(text: &str) -> Vec<&str> {
    let mut v: Vec<(usize, &str)> = ["SINGLE_SWING_LEFT", "SINGLE_SWING_RIGHT"].iter().flat_map(|w| text.match_indices(w)).collect();
    v.sort();
    v.into_iter().map(|x| x.1).collect()
}

#[test]
fn the_two_facts_go_out_and_come_back_and_the_doors_stand_where_they_did() {
    let written = export(&mut five_doors(), "doors.ifc", WHEN).unwrap();
    // On paper: first/left and second/right are LEFT, the other two RIGHT.
    assert_eq!(operations(&written.text), ["SINGLE_SWING_LEFT", "SINGLE_SWING_RIGHT", "SINGLE_SWING_RIGHT", "SINGLE_SWING_LEFT"]);
    let (doors, notes) = read(&written.text);
    assert_eq!(doors.len(), 5);
    for ((at, _), want) in doors.iter().zip([3.0, 8.0, 13.0, 18.0, 23.0]) {
        assert!((at - want).abs() < 1.0e-6, "{at}, by hand {want}");
    }
    for (i, (h, s)) in [(Hinge::First, Swing::Left), (Hinge::First, Swing::Right), (Hinge::Second, Swing::Left), (Hinge::Second, Swing::Right)].into_iter().enumerate() {
        is(&doors[i].1, h, s);
    }
    assert_eq!(doors[4].1, None, "nothing said goes out as nothing said");
    assert!(!notes.iter().any(|n| n.contains("hand")), "{notes:?}");
}

/// The door types of a model read in, as how each door along the wall opens, and the notes.
fn read_opens(text: &str) -> (Vec<Option<Operation>>, Vec<String>) {
    let mut back = Job::new("read back (not a real job)", "test", "test");
    let brought = import(&mut back, text.as_bytes(), "doors.ifc", KNOWN).unwrap();
    let mut q = back.world.query::<(&Kind, &Opening)>();
    let mut doors: Vec<(f64, String)> = q.iter(&back.world).filter(|(k, _)| **k == Kind::Door).map(|(_, o)| (o.offset.feet().unwrap(), o.type_name.value.clone().unwrap())).collect();
    doors.sort_by(|a, b| a.0.total_cmp(&b.0));
    let opens = doors.into_iter().map(|(_, t)| {
        let at = back.find(&t).unwrap();
        back.world.get::<OpeningType>(at).unwrap().opens().map(|o| o.0)
    });
    (opens.collect(), brought.notes)
}

/// Another program's door: how it opens is taken where this program holds it, on a type of its own though all five are one size, and
/// what is lost of it is said by the door's name. One this program does not hold is reported, and nothing is guessed.
#[test]
fn a_door_that_opens_another_way_is_taken_or_reported_by_name() {
    let text = export(&mut five_doors(), "doors.ifc", WHEN).unwrap().text;
    for (word, opens, said) in [
        ("DOUBLE_DOOR_SINGLE_SWING", Some(Operation::Pair), None),
        ("DOUBLE_DOOR_DOUBLE_SWING", Some(Operation::Pair), Some("which way each leaf of a pair of doors swings")),
        ("SLIDING_TO_LEFT", Some(Operation::Sliding), Some("which side a sliding door slides to")),
        ("DOUBLE_DOOR_SLIDING", Some(Operation::Bypass), Some("read as a bypass door")),
        ("FOLDING_TO_RIGHT", Some(Operation::Bifold), Some("which side a bifold door folds to")),
        ("ROLLINGUP", Some(Operation::Overhead), None),
        ("REVOLVING", None, Some("a revolving door")),
        ("DOUBLE_SWING_LEFT", None, Some("a door that swings both ways")),
        ("SWING_FIXED_LEFT", None, Some("a door beside a fixed panel")),
        ("LIFTING_VERTICAL_LEFT", None, Some("a door that lifts")),
        ("USERDEFINED", None, Some("a door that opens a way of its own")),
    ] {
        let text = text.replacen("SINGLE_SWING_LEFT", word, 1);
        let (doors, _) = read(&text);
        assert_eq!(doors[0].1, None, "{word}: no hand");
        is(&doors[1].1, Hinge::First, Swing::Right);
        let (how, notes) = read_opens(&text);
        assert_eq!(how, [opens, None, None, None, None], "{word}");
        match said {
            Some(said) => assert!(notes.iter().any(|n| n.contains(said) && n.ends_with("door 1")), "{word}: {notes:?}"),
            None => assert!(!notes.iter().any(|n| n.contains("door 1")), "{word}: {notes:?}"),
        }
    }
}

/// Each of ours goes out and comes back.
#[test]
fn each_way_a_door_opens_goes_out_and_comes_back() {
    for opens in Operation::ALL.into_iter().filter(|o| *o != Operation::Swing) {
        let mut job = Job::new("One door (not a real job)", "test", "test");
        let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", KNOWN).unwrap();
        let wt = ed::wall_type(&mut job, "Wall, 6 in", "6 in", KNOWN).unwrap();
        let wall = ed::walls(&mut job, &level, &wt, &[[0.0, 0.0], [20.0, 0.0]], false, Top::Height("9 ft"), KNOWN).unwrap().remove(0);
        let t = ed::opening_type(&mut job, "Door", Kind::Door, "6 ft", "7 ft", KNOWN).unwrap();
        job.set(&t, "operation", Some(opens.said()), Status::Known, "made-up").unwrap();
        ed::opening(&mut job, &wall, Kind::Door, &t, OnWall::Offset("10 ft"), "0 ft", KNOWN).unwrap();
        job.derive();
        assert_eq!(read_opens(&export(&mut job, "doors.ifc", WHEN).unwrap().text).0, [Some(opens)]);
    }
}

/// How a door works is its type's to say where it has one ("the OperationType shall only be used, if no type object IfcDoorType is
/// assigned"): IfcDoorType's eleventh value, and in an IFC2x3 file IfcDoorStyle's ninth.
#[test]
fn the_type_of_the_door_says_how_it_works_before_the_door_does() {
    let text = export(&mut five_doors(), "doors.ifc", WHEN).unwrap().text;
    let door = text.lines().find(|l| l.contains("IFCDOOR(")).unwrap().split('=').next().unwrap().trim().to_string();
    let end = text.rfind("ENDSEC;").unwrap();
    for typed in [
        "#900001=IFCDOORTYPE('0000000000000000000001',$,'made up',$,$,$,$,$,$,.DOOR.,.SINGLE_SWING_RIGHT.,$,$);",
        "#900001=IFCDOORSTYLE('0000000000000000000001',$,'made up',$,$,$,$,$,.SINGLE_SWING_RIGHT.,.WOOD.,.F.,.F.);",
    ] {
        let with = format!("{}{typed}\n#900002=IFCRELDEFINESBYTYPE('0000000000000000000002',$,$,$,({door}),#900001);\n{}", &text[..end], &text[end..]);
        let (doors, _) = read(&with);
        // It opens to the left as it is placed; the type puts its hinges on the right of that way, which is the second end.
        is(&doors[0].1, Hinge::Second, Swing::Left);
    }
    // A type that says nothing leaves the door's own word.
    let quiet = "#900001=IFCDOORTYPE('0000000000000000000001',$,'made up',$,$,$,$,$,$,.DOOR.,.NOTDEFINED.,$,$);";
    let with = format!("{}{quiet}\n#900002=IFCRELDEFINESBYTYPE('0000000000000000000002',$,$,$,({door}),#900001);\n{}", &text[..end], &text[end..]);
    is(&read(&with).0[0].1, Hinge::First, Swing::Left);
}

/// One fact of two: the file has no place for it alone, so it is said to be left out, and the door is written with no operation.
#[test]
fn one_fact_alone_is_said_to_be_left_out() {
    let mut job = five_doors();
    let bare = {
        let mut q = job.world.query::<(&Node, &Kind, &Opening)>();
        q.iter(&job.world).find(|(_, k, o)| **k == Kind::Door && o.hinge.is_none()).map(|(n, ..)| n.path.clone()).unwrap()
    };
    job.set(&bare, "hinge", Some("first"), Status::Known, "made-up survey").unwrap();
    let written = export(&mut job, "doors.ifc", WHEN).unwrap();
    assert_eq!(operations(&written.text).len(), 4);
    assert!(written.not_written_said().iter().any(|s| s.contains("hinge or swing")), "{:?}", written.not_written_said());
}
