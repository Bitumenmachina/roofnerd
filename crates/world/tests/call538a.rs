//! A tape reads the face the wall is listed by; an opening's place is taken from the outside corner; a door stops at the face of the
//! wall its wall meets; one refused row of a field's sheet leaves the others taken (contract 538A, call 538). The houses are made up
//! and the figures are worked by hand in `demos/tapeface.md` and beside each check.

use buildos_world::editing::{self as ed, Entered, Face, OnFace, OnWall, Reading, Side, Top};
use buildos_world::{building, fieldsheet, file, Job, Kind, Measure, Opening, Status, Wall};

const TRACED: Entered = Entered { status: Status::Assumed, source: "sketch" };

struct House {
    job: Job,
    level: String,
    ext: String,
    door: String,
    walls: Vec<String>,
}

/// 36 ft by 28 ft by its outside faces, of walls 6 in thick and 9 ft high: closed, or its south and east walls alone.
fn house(closed: bool) -> House {
    let mut job = Job::new("Taped (made up)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", TRACED).unwrap();
    let ext = ed::wall_type(&mut job, "ext", "6 in", TRACED).unwrap();
    let door = ed::opening_type(&mut job, "entry", Kind::Door, "3 ft", "7 ft", TRACED).unwrap();
    let points = [[0.0, 0.0], [36.0, 0.0], [36.0, 28.0], [0.0, 28.0]];
    let by = OnFace { face: Face::Outside, side: (!closed).then_some(Side::Left) };
    let laid = ed::walls_laid(&mut job, &level, &ext, if closed { &points } else { &points[..3] }, closed, Some(by), Top::Height("9 ft"), TRACED).unwrap();
    House { job, level, ext, door, walls: laid.into_iter().map(|w| w.path).collect() }
}

fn tape(job: &mut Job, path: &str, what: &str, reading: &str) -> Result<ed::Measured, String> {
    ed::measure(job, path, what, if reading == "same" { Reading::Same } else { Reading::Length(reading) }, None, "JM, tape")
}
fn line(job: &mut Job, path: &str) -> [[f64; 2]; 2] {
    let e = job.find(path).unwrap();
    job.world.get::<Wall>(e).unwrap().line_ft().unwrap()
}
fn figure(job: &mut Job, path: &str, name: &str) -> f64 {
    let e = job.find(path).unwrap();
    job.world.get::<Measure>(e).unwrap().0[name].value.unwrap()
}
fn along(job: &mut Job, path: &str) -> f64 {
    let e = job.find(path).unwrap();
    job.world.get::<Opening>(e).unwrap().offset.feet().unwrap()
}
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}
fn hang(h: &mut House, wall: usize, at: &str) -> Result<String, String> {
    let (wall, door) = (h.walls[wall].clone(), h.door.clone());
    ed::opening(&mut h.job, &wall, Kind::Door, &door, OnWall::Offset(at), "0 ft", TRACED)
}

#[test]
fn a_wall_taped_at_its_drawn_outside_length_moves_nothing() {
    for closed in [false, true] {
        let mut h = house(closed);
        let before: Vec<_> = h.walls.clone().iter().map(|w| line(&mut h.job, w)).collect();
        for (i, reading) in ["36 ft", "28 ft", "36 ft", "28 ft"].into_iter().enumerate().take(h.walls.len()) {
            let done = tape(&mut h.job, &h.walls[i], "wall line", reading).unwrap();
            assert!(done.said.contains(&format!("{}' 0\" on its outside face, measured", &reading[..2])), "{}", done.said);
            assert!(near(figure(&mut h.job, &h.walls[i], "outside_length"), reading[..2].parse().unwrap()));
        }
        let after: Vec<_> = h.walls.clone().iter().map(|w| line(&mut h.job, w)).collect();
        assert_eq!(before, after, "closed {closed}");
        // The length is measured, however it was read; where the wall stands is not.
        let e = h.job.find(&h.walls[0]).unwrap();
        let w = h.job.world.get::<Wall>(e).unwrap();
        assert_eq!((w.length_status(), w.line.status), (Status::Known, Status::Assumed));
        let text = file::save(&mut h.job);
        assert_eq!(file::save(&mut file::load(&text).unwrap().0), text);
    }
}

/// Walls laid on their center lines are read at the outside face too: 24 ft on center is 24 ft 6 in outside.
#[test]
fn a_wall_drawn_on_its_center_line_is_taped_on_its_outside_face() {
    let mut h = house(false);
    let level = ed::storey(&mut h.job, "other", "20 ft", "9 ft", TRACED).unwrap();
    let w = ed::walls(&mut h.job, &level, &h.ext, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, Top::Height("9 ft"), TRACED).unwrap();
    tape(&mut h.job, &w[0], "wall line", "24 ft 6 in").unwrap();
    assert_eq!(line(&mut h.job, &w[0]), [[0.0, 0.0], [24.0, 0.0]]);
    // 24 ft is 6 in short of it, and either wall that meets it could be out.
    let why = tape(&mut h.job, &w[0], "wall line", "24 ft").unwrap_err();
    assert!(why.contains("reads 24' 0\" on its outside face and is drawn 24' 6\"") && why.contains("6 in east, or"), "{why}");
}

#[test]
fn six_inches_more_is_six_inches_on_the_outside_face() {
    let mut h = house(false);
    tape(&mut h.job, &h.walls[0], "wall line", "36 ft 6 in").unwrap();
    assert!(near(figure(&mut h.job, &h.walls[0], "outside_length"), 36.5));
    let mut h = house(true);
    let why = tape(&mut h.job, &h.walls[0], "wall line", "36 ft 6 in").unwrap_err();
    assert!(why.contains("wall 4, 6 in west, or wall 2, 6 in east"), "{why}");
    tape(&mut h.job, &h.walls[3], "wall line", "same").unwrap();
    tape(&mut h.job, &h.walls[0], "wall line", "36 ft 6 in").unwrap();
    for (i, long) in [(0, 36.5), (1, 28.0), (2, 36.5), (3, 28.0)] {
        assert!(near(figure(&mut h.job, &h.walls[i], "outside_length"), long), "wall {}", i + 1);
    }
}

/// A partition from the south wall's center line to the north's, 27 ft 6 in on its list, is taped as its list reads it.
#[test]
fn a_partition_is_taped_as_its_list_reads_it() {
    let mut h = house(true);
    let p = ed::walls(&mut h.job, &h.level, &h.ext, &[[14.0, 0.25], [14.0, 27.75]], false, Top::Height("9 ft"), TRACED).unwrap().remove(0);
    let before = line(&mut h.job, &p);
    let done = tape(&mut h.job, &p, "wall line", "27 ft 6 in").unwrap();
    assert!(!done.said.contains("face"), "{}", done.said);
    assert_eq!(line(&mut h.job, &p), before);
}

/// The door's center 20 ft along a line that starts 3 in from the outside corner is 20 ft 3 in from that corner.
#[test]
fn a_doors_place_is_taken_from_the_outside_corner() {
    let mut h = house(true);
    let door = hang(&mut h, 0, "20 ft").unwrap();
    let done = tape(&mut h.job, &door, "center, along the wall", "20 ft 3 in").unwrap();
    assert!(done.said.contains("center, from the outside corner at its west end, is 20 ft 3 in, measured"), "{}", done.said);
    assert_eq!(along(&mut h.job, &door), 20.0);
    let e = h.job.find(&door).unwrap();
    assert_eq!(h.job.world.get::<Opening>(e).unwrap().offset.status, Status::Known);
    tape(&mut h.job, &door, "center, along the wall", "21 ft 3 in").unwrap();
    assert!(near(along(&mut h.job, &door), 21.0));
    // The north wall is drawn from the east: its first corner is the northeast one.
    let back = hang(&mut h, 2, "10 ft").unwrap();
    let done = tape(&mut h.job, &back, "center, along the wall", "10 ft 3 in").unwrap();
    assert!(done.said.contains("from the outside corner at its east end") && near(along(&mut h.job, &back), 10.0), "{}", done.said);
}

/// In a partition the place is still from the center of the wall its first end is on, and the reply says so.
#[test]
fn a_door_in_a_partition_says_what_its_place_is_from() {
    let mut h = house(true);
    let p = ed::walls(&mut h.job, &h.level, &h.ext, &[[14.0, 0.25], [14.0, 27.75]], false, Top::Height("9 ft"), TRACED).unwrap().remove(0);
    h.walls.push(p);
    let door = hang(&mut h, 4, "5 ft").unwrap();
    let done = tape(&mut h.job, &door, "center, along the wall", "6 ft").unwrap();
    assert!(done.said.contains("center, from the center of wall 1 at its south end, is 6 ft, measured"), "{}", done.said);
    assert!(near(along(&mut h.job, &door), 6.0));
}

/// The return wall's near face is at 35.5 - 0.25 = 35.25 along the line: a 3 ft door goes to 33.75; and from 0.25 + 1.5 = 1.75.
#[test]
fn a_door_stops_at_the_face_of_the_wall_its_wall_meets() {
    for (at, goes) in [("34 ft", "33 ft 9 in along the wall at most, 34 ft from the outside corner"), ("1 ft 8 in", "1 ft 9 in along the wall at least, 2 ft from the outside corner")] {
        let mut h = house(true);
        let before = file::save(&mut h.job);
        let why = hang(&mut h, 0, at).unwrap_err();
        assert!(why.contains(goes), "{at}: {why}");
        assert_eq!(file::save(&mut h.job), before);
    }
    let mut h = house(true);
    hang(&mut h, 0, "33 ft 9 in").unwrap();
    let first = hang(&mut h, 0, "1 ft 9 in").unwrap();
    assert!(tape(&mut h.job, &first, "center, along the wall", "1 ft 11 in").unwrap_err().contains("at least"));
    // A free end is met by nothing: the door may run to it. A window is held as a door is.
    let mut h = house(false);
    hang(&mut h, 0, "1 ft 6 in").unwrap();
    let t = ed::opening_type(&mut h.job, "w", Kind::Window, "4 ft", "3 ft", TRACED).unwrap();
    let w = h.walls[0].clone();
    // 35.75 less 0.25 is the face; less 2 ft is 33 ft 6 in.
    let why = ed::opening(&mut h.job, &w, Kind::Window, &t, OnWall::Offset("33 ft 8 in"), "3 ft", TRACED).unwrap_err();
    assert!(why.contains("33 ft 6 in along the wall at most"), "{why}");
}

/// A wall that ends on another's side stops at that wall's near face: a partition from center to center is 27.5, and its door ends at 27.25.
#[test]
fn a_door_in_a_partition_stops_at_the_outside_walls_face() {
    let mut h = house(true);
    let p = ed::walls(&mut h.job, &h.level, &h.ext, &[[14.0, 0.25], [14.0, 27.75]], false, Top::Height("9 ft"), TRACED).unwrap().remove(0);
    h.walls.push(p);
    let why = hang(&mut h, 4, "26 ft").unwrap_err();
    assert!(why.contains("25 ft 9 in along the wall at most") && !why.contains("corner"), "{why}");
    hang(&mut h, 4, "25 ft 9 in").unwrap();
}

/// A job that already has a door in the cross wall opens, says so in its check, and can still be changed about anything else.
#[test]
fn a_job_that_has_such_a_door_still_opens_and_says_so() {
    let mut h = house(true);
    let door = hang(&mut h, 0, "33 ft 9 in").unwrap();
    let e = h.job.find(&door).unwrap();
    let mut o = h.job.world.get::<Opening>(e).unwrap().clone();
    o.offset.value = Some(buildos_world::Len::FtIn([34.0, 0.0]));
    h.job.put(&door, o).unwrap();
    let (mut back, _) = file::load(&file::save(&mut h.job)).unwrap();
    let said = building::drawn_faults(&mut back);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].1.contains("33 ft 9 in along the wall at most"), "{said:?}");
    ed::opening(&mut back, &h.walls[0], Kind::Door, &h.door, OnWall::Offset("20 ft"), "0 ft", TRACED).unwrap();
}

fn filled(job: &mut Job, rows: &[(&str, &str, &str)]) -> (Vec<Vec<String>>, Vec<usize>) {
    let mut table = fieldsheet::make(job).table();
    for (path, value, found) in rows {
        let reference = format!("{} {value}", path.rsplit('-').next().unwrap().trim_start_matches('0'));
        let row = table.iter_mut().find(|r| r[9] == reference).unwrap_or_else(|| panic!("no row {reference}"));
        row[6] = found.to_string();
        row[7] = "JM".to_string();  // a row that names no one is not taken (call 567)
    }
    let n = table.len();
    (table, (1..=n).collect())
}

#[test]
fn the_fields_sheet_shows_and_takes_the_outside_face() {
    let mut h = house(true);
    let door = hang(&mut h, 0, "20 ft").unwrap();
    let w = h.walls.clone();
    let rows = fieldsheet::make(&mut h.job).rows;
    let of = |path: &str, value: &str| rows.iter().find(|r| r.reference == format!("{} {value}", path.rsplit('-').next().unwrap().trim_start_matches('0'))).unwrap();
    assert_eq!(of(&w[0], "wall line").had, "south wall, 36 ft on its outside face, 27 ft 6 in on center from the north wall");
    assert!(of(&w[0], "wall line").to_do.contains("write its length as taped on its outside face"), "{}", of(&w[0], "wall line").to_do);
    let place = of(&door, "center, along the wall");
    assert_eq!(place.had, "20 ft 3 in");
    assert!(place.to_do.starts_with("Measure its center, from the outside corner at its west end, with its unit."), "{}", place.to_do);

    // Wall 3 is met at both ends, and moving either wall undoes wall 1: that row is named, and the other three are taken.
    let before: Vec<_> = w.iter().map(|w| line(&mut h.job, w)).collect();
    let (table, numbers) = filled(&mut h.job, &[(&w[0], "wall line", "36 ft"), (&w[1], "wall line", "28 ft"), (&w[2], "wall line", "36 ft 6 in"), (&door, "center, along the wall", "20 ft 3 in")]);
    let brought = fieldsheet::bring(&mut h.job, &table, &numbers, "sheet.csv", false).unwrap();
    assert_eq!((brought.done.len(), brought.not_taken.len()), (3, 1), "{:?}", brought.not_taken);
    assert!(brought.not_taken[0].contains("wall 3 reads 36' 6\" on its outside face"), "{:?}", brought.not_taken);
    let after: Vec<_> = w.iter().map(|w| line(&mut h.job, w)).collect();
    assert_eq!((before, along(&mut h.job, &door)), (after, 20.0));
}

/// A sheet sent out before this had the center line's length and the place along the line: what a tape read since is still taken.
#[test]
fn a_sheet_in_the_words_before_is_still_taken() {
    let mut h = house(true);
    let door = hang(&mut h, 0, "20 ft").unwrap();
    let w = h.walls.clone();
    let (mut table, numbers) = filled(&mut h.job, &[(&w[0], "wall line", "same"), (&door, "center, along the wall", "21 ft 3 in")]);
    for row in table.iter_mut().skip(1).filter(|r| !r[6].is_empty()) {
        row[3] = if row[6] == "same" { "south wall, 35 ft 6 in, 27 ft 6 in on center from the north wall".to_string() } else { "20 ft".to_string() };
    }
    let brought = fieldsheet::bring(&mut h.job, &table, &numbers, "old.csv", false).unwrap();
    assert_eq!((brought.done.len(), brought.not_taken.len()), (2, 0), "{:?}", brought.not_taken);
    assert!(near(along(&mut h.job, &door), 21.0));
}
