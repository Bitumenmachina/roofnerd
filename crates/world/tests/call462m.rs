//! A tape's reading is taken, whatever it reads (call 462 part D). The jobs are made up; the figures are worked in
//! `demos/tape.md` and beside each check.

use buildos_world::editing::{self as ed, Entered, OnWall, Reading, Top};
use buildos_world::file::{self, save};
use buildos_world::{fieldsheet, view, vif, Job, Kind, Level, Measure, Node, Opening, Placed, Status, Wall};

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const TRACED: Entered = Entered { status: Status::Assumed, source: "traced" };

fn got<C: bevy_ecs::component::Component + Clone>(job: &mut Job, path: &str) -> C {
    let e = job.find(path).unwrap_or_else(|| panic!("no {path}"));
    job.world.get::<C>(e).unwrap_or_else(|| panic!("{path} has no such component")).clone()
}
fn tape(job: &mut Job, path: &str, what: &str, reading: &str) -> Result<ed::Measured, String> {
    ed::measure(job, path, what, if reading == "same" { Reading::Same } else { Reading::Length(reading) }, None, "JM, tape")
}
fn figure(job: &mut Job, path: &str, name: &str) -> (f64, Status) {
    let e = job.find(path).unwrap();
    let d = job.world.get::<Measure>(e).unwrap().0[name].clone();
    (d.value.unwrap(), d.status)
}
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// Three levels, all traced: 0, 9 and 17 ft, 9, 8 and 8 ft high.
fn levels() -> (Job, [String; 3]) {
    let mut job = Job::new("Three levels (made up)", "test", "test");
    let a = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let b = ed::storey(&mut job, "upper", "9 ft", "8 ft", TRACED).unwrap();
    let c = ed::storey(&mut job, "attic", "17 ft", "8 ft", TRACED).unwrap();
    (job, [a, b, c])
}

/// Every order of a list.
fn orders<T: Clone>(all: &[T]) -> Vec<Vec<T>> {
    if all.len() < 2 {
        return vec![all.to_vec()];
    }
    (0..all.len())
        .flat_map(|i| {
            let mut rest = all.to_vec();
            let first = rest.remove(i);
            orders(&rest).into_iter().map(move |mut o| {
                o.insert(0, first.clone());
                o
            })
        })
        .collect()
}

#[test]
fn the_same_readings_leave_the_same_levels_in_any_order() {
    // Each set of readings, and what is Known at the end of it whatever the order: 8 ft 10 in is 8.8333 ft.
    let sets: Vec<(Vec<(usize, &str, &str)>, [[bool; 2]; 3])> = vec![
        (vec![(0, "elevation", "same"), (0, "level height", "8' 10\"")], [[true, true], [true, false], [false, false]]),
        (vec![(0, "elevation", "same"), (0, "level height", "same")], [[true, true], [true, false], [false, false]]),
        // Two floors that agree: 9 - 0 = 9, both Known.
        (vec![(0, "elevation", "same"), (1, "elevation", "same")], [[true, true], [true, false], [false, false]]),
        (vec![(0, "elevation", "same"), (1, "elevation", "9 ft 1 in")], [[true, true], [true, false], [false, false]]),
        // Two heights and the lowest floor give every floor over them.
        (vec![(0, "elevation", "same"), (0, "level height", "8' 10\""), (1, "level height", "8 ft 1 in")], [[true, true], [true, true], [true, false]]),
        // The lowest floor, its height and the top floor give the height between.
        (vec![(0, "elevation", "same"), (0, "level height", "same"), (2, "elevation", "same")], [[true, true], [true, true], [true, false]]),
        (vec![(0, "elevation", "same"), (1, "elevation", "same"), (2, "elevation", "17 ft 1 in")], [[true, true], [true, true], [true, false]]),
    ];
    for (readings, known) in sets {
        let mut first: Option<Vec<(f64, f64)>> = None;
        for order in orders(&readings) {
            let (mut job, at) = levels();
            for (i, what, reading) in &order {
                tape(&mut job, &at[*i], what, reading).unwrap_or_else(|why| panic!("{order:?}: {why}"));
            }
            let mut figures = Vec::new();
            for (i, p) in at.iter().enumerate() {
                let l = got::<Level>(&mut job, p);
                assert_eq!([l.elevation.status == Status::Known, l.height.status == Status::Known], known[i], "{order:?}: level {i}");
                figures.push((l.elevation.feet().unwrap(), l.height.feet().unwrap()));
            }
            match &first {
                None => first = Some(figures),
                Some(f) => assert!(f.iter().zip(&figures).all(|(a, b)| near(a.0, b.0) && near(a.1, b.1)), "{order:?}: {f:?} and {figures:?}"),
            }
        }
    }
}

#[test]
fn a_height_worked_from_two_floors_follows_them_when_one_is_shot_again() {
    let (mut job, at) = levels();
    tape(&mut job, &at[0], "elevation", "same").unwrap();
    tape(&mut job, &at[1], "elevation", "same").unwrap();
    // Nobody measured the height: it is 9 - 0. The upper floor shot again at 8 ft 11 in takes it along.
    tape(&mut job, &at[1], "elevation", "8 ft 11 in").unwrap();
    let l = got::<Level>(&mut job, &at[0]);
    assert!(near(l.height.feet().unwrap(), 8.0 + 11.0 / 12.0) && l.height.status == Status::Known, "{:?}", l.height);
    // A height that was measured is its own, and a floor that says otherwise is refused.
    tape(&mut job, &at[0], "level height", "same").unwrap();
    assert!(tape(&mut job, &at[1], "elevation", "9 ft 2 in").unwrap_err().contains("One of the three is wrong"));
}

fn house_a() -> (Job, String, String, String) {
    let mut job = Job::new("House A (made up)", "test", "test");
    let g = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let t = ed::wall_type(&mut job, "ext", "6 in", KNOWN).unwrap();
    let d = ed::opening_type(&mut job, "entry", Kind::Door, "3 ft", "7 ft", KNOWN).unwrap();
    let walls = ed::walls(&mut job, &g, &t, &[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0]], false, Top::Height("9 ft"), TRACED).unwrap();
    // The walls' own height is measured, so that their length is the only question of their area.
    for w in &walls {
        tape(&mut job, w, "height", "same").unwrap();
    }
    let door = ed::opening(&mut job, &walls[0], Kind::Door, &d, OnWall::Offset("5 ft"), "0 ft", TRACED).unwrap();
    (job, walls[0].clone(), walls[1].clone(), door)
}

#[test]
fn a_walls_length_moves_the_end_nothing_meets() {
    let (mut job, w1, w2, door) = house_a();
    // Its outside face is 20 ft 3 in, 3 in more than its line at the corner (contract 538A): read 2 in shorter.
    let done = tape(&mut job, &w1, "wall line", "20' 1\"").unwrap();
    assert!(done.said.contains("20' 1\" on its outside face, measured"), "{}", done.said);
    let l = got::<Wall>(&mut job, &w1).line_ft().unwrap();
    assert!(near(l[0][0], 2.0 / 12.0) && near(l[1][0], 20.0), "{l:?}");
    // The door is where it was in the house: 5 ft less 2 in from the end that moved, and as sure as it was.
    let o = got::<Opening>(&mut job, &door);
    assert!(near(o.offset.feet().unwrap(), 5.0 - 2.0 / 12.0) && o.offset.status == Status::Assumed, "{:?}", o.offset);
    // How long it is is Known, 19.8333 LF and 178.5 SF; where it stands nobody measured. Its neighbour is as it was.
    assert_eq!(figure(&mut job, &w1, "plan_length").1, Status::Known);
    let face = figure(&mut job, &w1, "face_area");
    assert!(near(face.0, 178.5) && face.1 == Status::Known, "{face:?}");
    assert_eq!(got::<Wall>(&mut job, &w1).line.status, Status::Assumed);
    assert_eq!(got::<Wall>(&mut job, &w2).line.status, Status::Assumed);
    assert_eq!(figure(&mut job, &w2, "plan_length").1, Status::Assumed);
    // Saved and opened, the same; and once it is seen to stand where it is drawn, all of it is Known.
    let text = save(&mut job);
    let (mut back, _) = file::load(&text).unwrap();
    assert_eq!(save(&mut back), text);
    assert_eq!(figure(&mut back, &w1, "plan_length").1, Status::Known);
    tape(&mut back, &w1, "wall line", "same").unwrap();
    assert_eq!(got::<Wall>(&mut back, &w1).line.status, Status::Known);
    // The wall stretched afterwards is not as long as the tape read, and is a question again.
    let mut m = job;
    ed::move_wall(&mut m, &w2, 1.0, 0.0, TRACED, false).unwrap();
    let l = figure(&mut m, &w1, "plan_length");
    assert!((l.0 - 20.8333).abs() < 1.0e-3 && l.1 == Status::Assumed, "{l:?}");
}

#[test]
fn a_length_that_agrees_leaves_no_less_known_than_one_that_differs() {
    for (reading, both) in [("20' 3\"", 180.0), ("20' 1\"", 178.5)] {
        for same_first in [true, false] {
            let (mut job, w1, _, _) = house_a();
            let mut in_order = vec![("wall line", "same"), ("wall line", reading)];
            if !same_first {
                in_order.reverse();
            }
            for (what, r) in in_order {
                tape(&mut job, &w1, what, r).unwrap();
            }
            assert_eq!(figure(&mut job, &w1, "face_area"), (both, Status::Known), "{reading}, same first {same_first}");
            assert_eq!(got::<Wall>(&mut job, &w1).line.status, Status::Known);
        }
        let (mut job, w1, _, _) = house_a();
        tape(&mut job, &w1, "wall line", reading).unwrap();
        assert_eq!(figure(&mut job, &w1, "face_area").1, Status::Known, "{reading}");
    }
}

#[test]
fn a_wall_met_at_both_ends_is_never_guessed_at() {
    let made = || {
        let mut job = Job::new("A box (made up)", "test", "test");
        let g = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
        let t = ed::wall_type(&mut job, "ext", "6 in", KNOWN).unwrap();
        let w = ed::walls(&mut job, &g, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, Top::Height("9 ft"), TRACED).unwrap();
        (job, w)
    };
    let (mut job, w) = made();
    let before = save(&mut job);
    // Its outside face is 24 ft 6 in, 3 in more than its line at each corner (contract 538A): read 2 in shorter.
    let why = tape(&mut job, &w[0], "wall line", "24' 4\"").unwrap_err();
    assert!(why.contains("wall 4, 2 in east, or wall 2, 2 in west"), "{why}");
    assert_eq!(save(&mut job), before);
    // Wall 4 seen to stand where it is drawn: only wall 2 can be out, and it goes. Nobody saw where it stands.
    tape(&mut job, &w[3], "wall line", "same").unwrap();
    tape(&mut job, &w[0], "wall line", "24' 4\"").unwrap();
    let l = got::<Wall>(&mut job, &w[1]).line_ft().unwrap();
    assert!(near(l[0][0], 23.0 + 10.0 / 12.0) && near(l[1][0], 23.0 + 10.0 / 12.0), "{l:?}");
    assert_eq!(got::<Wall>(&mut job, &w[1]).line.status, Status::Assumed);
    // The wall across from it, taped at 24 ft 6 in: wall 4 is Known, and moving wall 2 back would undo what was measured of wall 1.
    let before = save(&mut job);
    let why = tape(&mut job, &w[2], "wall line", "24' 6\"").unwrap_err();
    assert!(why.contains("does not pick") && why.contains("would undo what was measured of wall 1"), "{why}");
    assert_eq!(save(&mut job), before);
    // It agrees at 24 ft 4 in.
    tape(&mut job, &w[2], "wall line", "24' 4\"").unwrap();
}

#[test]
fn a_length_that_would_pass_a_wall_or_lose_a_door_is_refused() {
    let (mut job, w1, _, _) = house_a();
    let g = got::<Node>(&mut job, &w1).parent.unwrap();
    let t = got::<Wall>(&mut job, &w1).type_name.value.unwrap();
    ed::walls(&mut job, &g, &t, &[[10.0, 0.0], [10.0, 8.0]], false, Top::Height("9 ft"), TRACED).unwrap();
    let before = save(&mut job);
    // Nine feet from the east end stops short of the partition 10 ft from it.
    let why = tape(&mut job, &w1, "wall line", "9 ft").unwrap_err();
    assert!(why.contains("wall 3 meets it 10' 0\" along"), "{why}");
    // Fourteen leaves the partition and not the whole door (3.5 to 6.5 ft from the west end).
    assert!(tape(&mut job, &w1, "wall line", "14 ft").is_err());
    assert_eq!(save(&mut job), before);
}

#[test]
fn a_things_size_is_known_when_its_three_sides_are_read() {
    let made = || {
        let mut job = Job::new("A vanity (made up)", "test", "test");
        let g = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
        let v = ed::place(&mut job, &g, Kind::Furnishing, "Vanity", [5.0, 5.0], "0 ft", Some([3.0, 1.75, 2.75]), None, TRACED).unwrap();
        (job, v)
    };
    for order in orders(&[("width", "2' 6\""), ("depth", "1' 9\""), ("height", "2' 9\"")]) {
        let (mut job, v) = made();
        for (i, (what, r)) in order.iter().enumerate() {
            tape(&mut job, &v, what, r).unwrap();
            let p = got::<Placed>(&mut job, &v);
            assert_eq!(p.size.status, if i == 2 { Status::Known } else { Status::Assumed }, "{order:?}, {i}");
        }
        assert_eq!(got::<Placed>(&mut job, &v).size_ft(), Some([2.5, 1.75, 2.75]));
    }
    let (mut job, v) = made();
    tape(&mut job, &v, "size", "2 ft 6 in x 1 ft 9 in x 2 ft 9 in").unwrap();
    assert_eq!(got::<Placed>(&mut job, &v).size.status, Status::Known);
    let why = tape(&mut job, &v, "size", "2 ft 6 in").unwrap_err();
    assert!(why.contains("write all three"), "{why}");
}

#[test]
fn a_clash_that_comes_known_is_said_and_a_wild_row_is_refused_by_the_sheet() {
    let mut job = Job::new("Two runs (made up)", "test", "test");
    let g = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let t = ed::segment_type(&mut job, "2 in", Kind::Pipe, "2 in", None, KNOWN).unwrap();
    let r = ed::runs(&mut job, &g, Kind::Pipe, &t, &[[0.0, 0.0], [10.0, 0.0]], "7 ft", None, TRACED).unwrap().remove(0);
    let table = |job: &mut Job, reference: &str, found: &str| -> (Vec<Vec<String>>, Vec<usize>) {
        let mut rows = fieldsheet::make(job).table();
        // By the thing's number since call 464 part D.
        let (thing, value) = reference.split_once(' ').unwrap();
        let reference = format!("{} {value}", thing.rsplit('-').next().unwrap().parse::<u32>().unwrap());
        let mut hit = 0;
        for row in rows.iter_mut().filter(|row| row[9] == reference) {
            row[6] = found.to_string();
            row[7] = "JM".to_string();  // a row that names no one is not taken (call 567)
            hit += 1;
        }
        assert_eq!(hit, 1, "no row {reference}");
        let n = rows.len();
        (rows, (1..=n).collect())
    };
    let (rows, numbers) = table(&mut job, &format!("{r} height above its level"), "2 ft");
    let before = save(&mut job);
    let why = fieldsheet::bring(&mut job, &rows, &numbers, "sheet.csv", false).unwrap_err().join("\n");
    assert!(why.contains("under half the 7 ft the job has"), "{why}");
    assert_eq!(save(&mut job), before);
    fieldsheet::bring(&mut job, &rows, &numbers, "sheet.csv", true).unwrap();
    // Exactly twice what was drawn is taken without being asked about.
    let (rows, numbers) = table(&mut job, &format!("{g} level height"), "18 ft");
    fieldsheet::bring(&mut job, &rows, &numbers, "sheet.csv", false).unwrap();
}

#[test]
fn the_sheet_says_what_to_write_and_how_many_a_type_stands_for() {
    let mut job = buildos_world::sample::house_priced();
    let sheet = fieldsheet::make(&mut job);
    let wall = sheet.rows.iter().find(|r| r.reference.ends_with("wall line"));
    assert!(wall.is_none_or(|r| r.to_do.contains("If not, write its length as taped")), "{wall:?}");
    let unknown = sheet.rows.iter().find(|r| r.how_sure == Status::Unknown && r.reference.ends_with(" type")).expect("a run nobody knew the type of");
    assert!(unknown.to_do.contains("Write the name of the type it is") && !unknown.to_do.contains("Write same"), "{}", unknown.to_do);
    // Since call 464 part D a reference has the thing's number: which are types is asked of the job.
    let names = buildos_world::names_out::Names::of(&mut job);
    let types: Vec<_> = sheet.rows.iter().filter(|r| names.path(r.reference.split(' ').next().unwrap()).starts_with("type-")).collect();
    assert!(!types.is_empty(), "the sample's types are on the sheet");
    for r in types {
        assert!(r.to_do.contains("It stands for "), "{}: {}", r.reference, r.to_do);
    }
    // A sheet read again asks nothing it did not: the list is the one it was made from.
    assert_eq!(sheet.questions, vif::vif(&mut job).questions.len());
    let _ = view::estimate(&mut job);
}
