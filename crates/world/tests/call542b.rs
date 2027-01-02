//! A wall that ends on the side of a moved wall follows it, or the move is refused; a wall that stops short of the wall it pointed
//! at is named (contract 542B, call 542). The house is made up and the figures are worked by hand in `demos/teefollows.md`.

use buildos_world::editing::{self as ed, Entered, Face, OnFace, OnWall, Reading, Top};
use buildos_world::{check, copyback, fieldsheet, file, Job, Kind, Measure, Opening, Status, Wall};

const TAPED: Entered = Entered { status: Status::Known, source: "taped" };
const DRAWN: Entered = Entered { status: Status::Assumed, source: "sketch" };

struct House {
    job: Job,
    level: String,
    int: String,
    /// South, east, the inside corner's two, north and west, in the order they were drawn.
    outer: Vec<String>,
    /// The partition north and south at 14 ft, and the one that ends on it and on the east wall.
    long: String,
    tee: String,
    kitchen: String,
    bed: String,
}

/// An L by its outside faces: 34 ft by 18 ft with 10 ft more to the north on its west 22 ft, walls 6 in and partitions 4 1/2 in.
/// The partition that tees into the east wall is drawn to `to`: 34 is the wall's outside face, 33.75 its center line, 33.5 its inside face.
fn house(to: f64) -> House {
    house_as(to, TAPED)
}

fn house_as(to: f64, how: Entered) -> House {
    let mut job = Job::new("Pine Lot (made up)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", how).unwrap();
    let ext = ed::wall_type(&mut job, "Ext 2x6", "6 in", how).unwrap();
    let int = ed::wall_type(&mut job, "Int 2x4", "4 1/2 in", how).unwrap();
    let ring = [[0.0, 0.0], [34.0, 0.0], [34.0, 18.0], [22.0, 18.0], [22.0, 28.0], [0.0, 28.0]];
    let outside = OnFace { face: Face::Outside, side: None };
    let outer = ed::walls_laid(&mut job, &level, &ext, &ring, true, Some(outside), Top::Height("9 ft"), how).unwrap().into_iter().map(|w| w.path).collect();
    let mut one = |a: [f64; 2], b: [f64; 2]| ed::walls(&mut job, &level, &int, &[a, b], false, Top::Height("9 ft"), how).unwrap().remove(0);
    let (long, tee) = (one([14.0, 0.0], [14.0, 28.0]), one([14.0, 14.0], [to, 14.0]));
    ed::room(&mut job, &level, "Living", [7.0, 8.0], how).unwrap();
    let kitchen = ed::room(&mut job, &level, "Kitchen", [24.0, 7.0], how).unwrap();
    // (Drawn short, the kitchen and bed 1 are one space, and the job refuses a second room in it.)
    let bed = if to >= 33.5 { ed::room(&mut job, &level, "Bed 1", [18.0, 20.0], how).unwrap() } else { String::new() };
    House { job, level, int, outer, long, tee, kitchen, bed }
}

fn line(job: &mut Job, path: &str) -> [[f64; 2]; 2] {
    let e = job.find(path).unwrap();
    job.world.get::<Wall>(e).unwrap().line_ft().unwrap()
}
fn area(job: &mut Job, room: &str) -> (Option<f64>, Status) {
    let e = job.find(room).unwrap();
    let d = &job.world.get::<Measure>(e).unwrap().0["floor_area"];
    (d.value, d.status)
}
fn along(job: &mut Job, path: &str) -> f64 {
    let e = job.find(path).unwrap();
    job.world.get::<Opening>(e).unwrap().offset.feet().unwrap()
}
#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1.0e-6, "{a} for {b}");
}
/// An area, as the model keeps it: to four places.
#[track_caller]
fn sf(a: Option<f64>, b: f64) {
    let a = a.expect("the room has a size");
    assert!((a - b).abs() < 6.0e-5, "{a} for {b}");
}
#[track_caller]
fn rooms(h: &mut House, kitchen: f64, bed: f64) {
    let (k, b) = (area(&mut h.job, &h.kitchen), area(&mut h.job, &h.bed));
    sf(k.0, kitchen);
    sf(b.0, bed);
    assert_eq!((k.1, b.1), (Status::Known, Status::Known));
}
fn door(h: &mut House, wall: &str, at: &str) -> String {
    let t = ed::opening_type(&mut h.job, "2868", Kind::Door, "2 ft 8 in", "6 ft 8 in", TAPED).unwrap();
    ed::opening(&mut h.job, wall, Kind::Door, &t, OnWall::Offset(at), "0 ft", TAPED).unwrap()
}
fn moved(h: &mut House, wall: &str, east: f64, north: f64) -> Result<String, String> {
    ed::move_wall(&mut h.job, wall, east, north, TAPED, false).map(|m| m.said().join("\n"))
}

#[test]
fn a_partition_drawn_to_any_face_of_the_wall_it_ends_on_follows_it_and_comes_back() {
    for to in [33.5, 33.75, 34.0] {
        let mut h = house(to);
        rooms(&mut h, 257.09765625, 137.09765625);
        let (tee, east) = (h.tee.clone(), h.outer[1].clone());
        let said = moved(&mut h, &east, 4.0, 0.0).unwrap();
        assert_eq!(line(&mut h.job, &tee), [[14.0, 14.0], [to + 4.0, 14.0]]);
        rooms(&mut h, 310.34765625, 150.34765625);
        if to == 34.0 {
            assert!(said.contains("wall 8 followed: 4 ft longer, 24 ft, was 20 ft"), "{said}");
        }
        let said = moved(&mut h, &east, -4.0, 0.0).unwrap();
        assert_eq!(line(&mut h.job, &tee), [[14.0, 14.0], [to, 14.0]], "{said}");
        rooms(&mut h, 257.09765625, 137.09765625);
        if to == 34.0 {
            assert!(said.contains("wall 8 followed: 4 ft shorter, 20 ft, was 24 ft"), "{said}");
        }
    }
}

#[test]
fn a_partition_that_ends_on_two_walls_follows_the_one_that_moves() {
    // The south wall 2 ft south: the long partition's south end, on its outside face, goes with it; the other stays.
    let mut h = house(34.0);
    let (long, south) = (h.long.clone(), h.outer[0].clone());
    moved(&mut h, &south, 0.0, -2.0).unwrap();
    assert_eq!(line(&mut h.job, &long), [[14.0, -2.0], [14.0, 28.0]]);
    // The kitchen is 2 ft deeper: 19.3125 ft by 15.3125 ft.
    rooms(&mut h, 295.72265625, 137.09765625);
}

#[test]
fn a_door_keeps_its_place_from_the_end_that_did_not_move() {
    // 3 ft from the teed end: its center is 17 ft along the 20 ft partition from the end on the long partition.
    let mut h = house(34.0);
    let (tee, east) = (h.tee.clone(), h.outer[1].clone());
    let d = door(&mut h, &tee, "17 ft");
    moved(&mut h, &east, 4.0, 0.0).unwrap();
    near(along(&mut h.job, &d), 17.0);
    // The same partition drawn the other way: 3 ft from its first end, and 7 ft from it once the wall is 4 ft farther.
    let mut h = house(34.0);
    let level = h.level.clone();
    let back = ed::walls(&mut h.job, &level, &h.int, &[[34.0, 5.0], [14.0, 5.0]], false, Top::Height("9 ft"), TAPED).unwrap().remove(0);
    let d = door(&mut h, &back, "3 ft");
    moved(&mut h, &east, 4.0, 0.0).unwrap();
    assert_eq!(line(&mut h.job, &back), [[38.0, 5.0], [14.0, 5.0]]);
    near(along(&mut h.job, &d), 7.0);
}

#[test]
fn a_move_that_would_shorten_a_teed_wall_past_its_door_is_refused_whole() {
    // The door's far jamb is 18 ft 4 in along. With the wall 1 ft 6 in west its inside face is 18 ft along the partition, and with it
    // 2 ft west the partition is 18 ft long.
    for west in [-1.5, -2.0] {
        let mut h = house(34.0);
        let (tee, east) = (h.tee.clone(), h.outer[1].clone());
        door(&mut h, &tee, "17 ft");
        let before = file::save(&mut h.job);
        let why = moved(&mut h, &east, west, 0.0).unwrap_err();
        assert!(why.contains("wall 8") && why.contains("door 1") && why.contains("move the opening first") && !why.contains('\n'), "{why}");
        assert_eq!(file::save(&mut h.job), before);
    }
    // 1 ft west leaves the jamb 2 in clear of the face, 18 ft 6 in along.
    let mut h = house(34.0);
    let (tee, east) = (h.tee.clone(), h.outer[1].clone());
    door(&mut h, &tee, "17 ft");
    moved(&mut h, &east, -1.0, 0.0).unwrap();
}

#[test]
fn a_teed_wall_that_would_shorten_to_nothing_is_named_and_nothing_moves() {
    // A 3 ft stub into the kitchen off the east wall, its other end free: the wall 3 ft 6 in west would be past the end of it.
    // (2 ft 8 in west, its end is in the wall and nothing of it is clear of the face.)
    for west in [-8.0 / 3.0, -3.0, -3.5] {
        let mut h = house(34.0);
        let level = h.level.clone();
        ed::walls(&mut h.job, &level, &h.int, &[[31.0, 5.0], [34.0, 5.0]], false, Top::Height("9 ft"), TAPED).unwrap();
        let before = file::save(&mut h.job);
        let east = h.outer[1].clone();
        let why = moved(&mut h, &east, west, 0.0).unwrap_err();
        assert!(why.contains("wall 9 ends on wall 2 and would shrink to nothing") && why.contains("remove wall 9 first"), "{why}");
        assert_eq!(file::save(&mut h.job), before);
    }
}

#[test]
fn a_wall_that_tees_in_at_a_slant_refuses_the_move() {
    for to in [33.5, 33.75, 34.0] {
        let mut h = house(34.0);
        let level = h.level.clone();
        ed::walls(&mut h.job, &level, &h.int, &[[24.0, 4.0], [to, 9.0]], false, Top::Height("9 ft"), TAPED).unwrap();
        let before = file::save(&mut h.job);
        let east = h.outer[1].clone();
        let why = moved(&mut h, &east, 4.0, 0.0).unwrap_err();
        assert!(why.contains("wall 9 ends on wall 2 at a slant") && why.contains("Remove wall 9") && !why.contains('\n'), "{to}: {why}");
        assert_eq!(file::save(&mut h.job), before);
    }
}

#[test]
fn moved_alone_it_says_the_partition_it_leaves() {
    let mut h = house(34.0);
    let east = h.outer[1].clone();
    let said = ed::move_wall(&mut h.job, &east, 4.0, 0.0, TAPED, true).unwrap().said().join("\n");
    assert!(said.contains("the corner of wall 8 and wall 2 is open, 3 ft 6 in apart"), "{said}");
    assert!(said.lines().any(|l| l.starts_with("it left where they were:") && l.contains("wall 8")), "{said}");
}

#[test]
fn what_lies_under_a_teed_wall_goes_as_far_as_it_does() {
    // A strip footing drawn under the partition, to the same outside face, and a room line drawn to it.
    let mut h = house(34.0);
    let (level, east) = (h.level.clone(), h.outer[1].clone());
    let strip = ed::footing_type(&mut h.job, "strip", "16 in", TAPED).unwrap();
    let f = ed::footings(&mut h.job, &level, &strip, &[[14.0, 14.0], [34.0, 14.0]], false, "8 in", TAPED).unwrap().remove(0);
    let l = ed::room_lines(&mut h.job, &level, &[[14.0, 6.0], [34.0, 6.0]], TAPED).unwrap().remove(0);
    moved(&mut h, &east, 4.0, 0.0).unwrap();
    assert_eq!(line(&mut h.job, &f), [[14.0, 14.0], [38.0, 14.0]]);
    let e = h.job.find(&l).unwrap();
    assert_eq!(h.job.world.get::<buildos_world::RoomLine>(e).unwrap().line_ft().unwrap(), [[14.0, 6.0], [38.0, 6.0]]);
}

#[test]
fn the_wall_above_takes_its_own_partitions() {
    let mut h = house(34.0);
    let up = ed::storey(&mut h.job, "Upper", "10 ft", "9 ft", TAPED).unwrap();
    let ext = { let e = h.job.find(&h.outer[1]).unwrap(); h.job.world.get::<Wall>(e).unwrap().type_name.value.clone().unwrap() };
    let outside = OnFace { face: Face::Outside, side: None };
    let above: Vec<String> = ed::walls_laid(&mut h.job, &up, &ext, &[[0.0, 0.0], [34.0, 0.0], [34.0, 18.0], [0.0, 18.0]], true, Some(outside), Top::Height("9 ft"), TAPED).unwrap().into_iter().map(|w| w.path).collect();
    let part = ed::walls(&mut h.job, &up, &h.int, &[[0.0, 9.0], [34.0, 9.0]], false, Top::Height("9 ft"), TAPED).unwrap().remove(0);
    let east = h.outer[1].clone();
    let said = moved(&mut h, &east, 4.0, 0.0).unwrap();
    assert!(said.contains("wall 5 on Upper followed: 4 ft longer, 38 ft, was 34 ft") && !said.contains("wall 5 on Upper went with it"), "{said}");
    near(line(&mut h.job, &above[1])[0][0], 37.75);
    assert_eq!(line(&mut h.job, &part), [[0.0, 9.0], [38.0, 9.0]]);
}

#[test]
fn a_tape_that_moves_the_wall_takes_the_partition_too() {
    // The west wall found where it is drawn, then the south wall taped 38 ft on its outside face: the east wall is out by 4 ft.
    let mut h = house_as(34.0, DRAWN);
    let (south, west, tee) = (h.outer[0].clone(), h.outer[5].clone(), h.tee.clone());
    ed::measure(&mut h.job, &west, "wall line", Reading::Same, None, "JM, tape").unwrap();
    let done = ed::measure(&mut h.job, &south, "wall line", Reading::Length("38 ft"), None, "JM, tape").unwrap();
    assert!(done.also.iter().any(|a| a.contains("wall 8 followed: 4 ft longer, 24 ft, was 20 ft")), "{:?}", done.also);
    assert_eq!(line(&mut h.job, &tee), [[14.0, 14.0], [38.0, 14.0]]);
    sf(area(&mut h.job, &h.kitchen).0, 310.34765625);
    sf(area(&mut h.job, &h.bed).0, 150.34765625);
}

#[test]
fn a_fields_sheet_that_moves_the_wall_takes_the_partition_too() {
    let mut h = house_as(34.0, DRAWN);
    let (south, west, tee) = (h.outer[0].clone(), h.outer[5].clone(), h.tee.clone());
    let mut table = fieldsheet::make(&mut h.job).table();
    for (path, found) in [(&west, "same"), (&south, "38 ft")] {
        let reference = format!("{} wall line", path.rsplit('-').next().unwrap().trim_start_matches('0'));
        table.iter_mut().find(|r| r[9] == reference).unwrap_or_else(|| panic!("no row {reference}"))[6] = found.to_string();
        table.iter_mut().find(|r| r[9] == reference).unwrap()[7] = "JM".to_string();  // a row that names no one is not taken (call 567)
    }
    let numbers: Vec<usize> = (1..=table.len()).collect();
    // The rows are taken in the order of the sheet: a second pass has the west wall Known where it stands.
    let mut last = fieldsheet::bring(&mut h.job, &table, &numbers, "sheet.csv", true).unwrap();
    if !last.not_taken.is_empty() {
        last = fieldsheet::bring(&mut h.job, &table, &numbers, "sheet.csv", true).unwrap();
    }
    assert!(last.not_taken.is_empty(), "{:?}", last.not_taken);
    assert_eq!(line(&mut h.job, &tee), [[14.0, 14.0], [38.0, 14.0]]);
    sf(area(&mut h.job, &h.bed).0, 150.34765625);
}

#[test]
fn a_wall_made_shorter_is_not_taken_off_the_partition_that_ends_on_it() {
    // A wall of its own, free at its east end, with a partition drawn to its far face 1 ft from that end.
    let mut job = Job::new("One wall (made up)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", DRAWN).unwrap();
    let ext = ed::wall_type(&mut job, "Ext 2x6", "6 in", DRAWN).unwrap();
    let mut one = |a: [f64; 2], b: [f64; 2]| ed::walls(&mut job, &level, &ext, &[a, b], false, Top::Height("9 ft"), DRAWN).unwrap().remove(0);
    let (long, _) = (one([0.0, 0.0], [20.0, 0.0]), one([19.0, 10.0], [19.0, -0.25]));
    let before = file::save(&mut job);
    let why = ed::measure(&mut job, &long, "wall line", Reading::Length("18 ft"), None, "JM, tape").unwrap_err();
    assert!(why.contains("wall 2 meets it 19' 0\" along"), "{why}");
    assert_eq!(file::save(&mut job), before);
}

#[test]
fn a_walls_thickness_changed_keeps_the_partition_on_the_face_it_was_drawn_to() {
    // The walls were typed by their outside faces: 6 in made 4 in, the inside face goes 2 in out and the outside face stays.
    for (to, then) in [(33.5, 33.5 + 1.0 / 6.0), (33.75, 33.75 + 1.0 / 12.0), (34.0, 34.0)] {
        let mut h = house(to);
        let tee = h.tee.clone();
        let ext = { let e = h.job.find(&h.outer[1]).unwrap(); h.job.world.get::<Wall>(e).unwrap().type_name.value.clone().unwrap() };
        ed::measure(&mut h.job, &ext, "wall thickness", Reading::Length("4 in"), None, "JM, tape").unwrap();
        near(line(&mut h.job, &tee)[1][0], then);
        assert!(area(&mut h.job, &h.bed).0.is_some(), "{to}");
        // And back: every line where it was.
        ed::measure(&mut h.job, &ext, "wall thickness", Reading::Length("6 in"), None, "JM, tape").unwrap();
        near(line(&mut h.job, &tee)[1][0], to);
        rooms(&mut h, 257.09765625, 137.09765625);
    }
    // One drawn on its center line, 6 in made 3 in: both faces come in 1 1/2 in, and what ended on one is on it still.
    let mut h = house(34.0);
    let level = h.level.clone();
    let thick = ed::wall_type(&mut h.job, "Int 2x6", "6 in", TAPED).unwrap();
    let host = ed::walls(&mut h.job, &level, &thick, &[[24.0, 0.0], [24.0, 14.0]], false, Top::Height("9 ft"), TAPED).unwrap().remove(0);
    let stub = ed::walls(&mut h.job, &level, &h.int, &[[20.0, 5.0], [23.75, 5.0]], false, Top::Height("9 ft"), TAPED).unwrap().remove(0);
    ed::measure(&mut h.job, &thick, "wall thickness", Reading::Length("3 in"), None, "JM, tape").unwrap();
    near(line(&mut h.job, &host)[0][0], 24.0);
    near(line(&mut h.job, &stub)[1][0], 23.875);
}

#[test]
fn a_copy_taken_moves_the_partition_or_is_left_saying_why() {
    let mut h = house(34.0);
    let (east, tee) = (h.outer[1].clone(), h.tee.clone());
    let sent = copyback::copy_for(&mut h.job, "Oak Framing").unwrap();
    let mut copy = file::load(&sent).unwrap().0;
    ed::move_wall(&mut copy, &east, 4.0, 0.0, TAPED, false).unwrap();
    // The wall alone is taken: the partition follows it here as it did there.
    copyback::take(&mut h.job, &mut copy, &copyback::Which::Only(vec!["wall 2".into()])).unwrap();
    assert_eq!(line(&mut h.job, &tee), [[14.0, 14.0], [38.0, 14.0]]);
    rooms(&mut h, 310.34765625, 150.34765625);

    // In a copy where the slanted wall was taken out first, the wall moves; taken alone, it would come off the slanted wall here.
    let mut h = house(34.0);
    let level = h.level.clone();
    let slant = ed::walls(&mut h.job, &level, &h.int, &[[24.0, 4.0], [34.0, 9.0]], false, Top::Height("9 ft"), TAPED).unwrap().remove(0);
    let sent = copyback::copy_for(&mut h.job, "Oak Framing").unwrap();
    let mut copy = file::load(&sent).unwrap().0;
    ed::remove(&mut copy, &slant).unwrap();
    ed::move_wall(&mut copy, &east, 4.0, 0.0, TAPED, false).unwrap();
    let was = line(&mut h.job, &east);
    let done = copyback::take(&mut h.job, &mut copy, &copyback::Which::Only(vec!["wall 2".into()]));
    match done {
        Ok(t) => assert!(t.left.iter().any(|(_, why)| why.contains("wall 9 ends on wall 2 at a slant")), "{:?}", t.left),
        Err(why) => assert!(why.contains("wall 9 ends on wall 2 at a slant"), "{why}"),
    }
    assert_eq!(line(&mut h.job, &east), was);
    // All of it taken: the slanted wall goes, and the wall moves.
    copyback::take(&mut h.job, &mut copy, &copyback::Which::All).unwrap();
    near(line(&mut h.job, &east)[0][0], 37.75);
    assert!(h.job.find(&slant).is_none());
}

fn short(job: &mut Job) -> Vec<String> {
    check::stops_short(job).into_iter().map(|s| s.1).collect()
}

#[test]
fn a_wall_drawn_short_of_the_wall_it_points_at_is_named_with_the_gap() {
    // The partition drawn to 30 ft, the wall's inside face at 33 ft 6 in.
    let mut h = house(30.0);
    assert_eq!(short(&mut h.job), ["wall 8 stops 3 ft 6 in short of wall 2"]);
    // As good as any the job could be drawn with: none in one whose walls all meet.
    for to in [33.5, 33.75, 34.0] {
        assert!(short(&mut house(to).job).is_empty());
    }
    // A wing wall 4 ft or more from any side has none; one 3 ft 11 in off does.
    let level = h.level.clone();
    let wing = |x: f64| -> Vec<String> {
        let mut h = house(34.0);
        ed::walls(&mut h.job, &level, &h.int, &[[14.0, 6.0], [x, 6.0]], false, Top::Height("9 ft"), TAPED).unwrap();
        short(&mut h.job)
    };
    assert!(wing(29.0).is_empty() && wing(24.0).is_empty());
    assert_eq!(wing(33.5 - 47.0 / 12.0), ["wall 9 stops 3 ft 11 in short of wall 2"]);
    // Three walls being drawn close nothing: a wall that ends free among them is not named.
    let mut job = Job::new("Being drawn (made up)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", DRAWN).unwrap();
    let ext = ed::wall_type(&mut job, "Ext 2x6", "6 in", DRAWN).unwrap();
    ed::walls(&mut job, &level, &ext, &[[0.0, 0.0], [20.0, 0.0], [20.0, 12.0]], false, Top::Height("9 ft"), DRAWN).unwrap();
    ed::walls(&mut job, &level, &ext, &[[0.0, 6.0], [18.0, 6.0]], false, Top::Height("9 ft"), DRAWN).unwrap();
    assert!(short(&mut job).is_empty());
}

#[test]
fn the_samples_save_as_before_and_no_wall_of_theirs_is_named() {
    for mut job in [buildos_world::sample::sample(), buildos_world::sample::house(), buildos_world::sample::house_priced()] {
        assert!(short(&mut job).is_empty(), "{:?}", short(&mut job));
        let saved = file::save(&mut job);
        assert_eq!(file::save(&mut file::load(&saved).unwrap().0), saved);
    }
}
