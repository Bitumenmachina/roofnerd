//! `check` says what stands wrong in a house, an opening does not go across the end of a wall that meets its wall, a level's height
//! measured says what did not follow it, two things of one name are told apart, and joists longer than lumber comes are said on their
//! line (contract 543K, call 543). The houses are made up and the figures are worked by hand in `demos/checksays.md` and beside each
//! check.

use buildos_world::building::{drawn_faults, stands_wrong, told_apart};
use buildos_world::editing::{self as ed, Entered, Face, FloorBy, OnFace, OnWall, OpeningTo, Reading, Top};
use buildos_world::export::joists_over_longest;
use buildos_world::value::Status;
use buildos_world::*;

const PLAN: Entered = Entered { status: Status::Known, source: "plan" };
const RING: [[f64; 2]; 4] = [[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]];

/// 40 ft by 24 ft outside, two storeys at 0 ft and 10 ft, walls 9 ft and 8 ft high and 6 in thick, a partition 4.5 in thick across each
/// at 20 ft.
struct House {
    job: Job,
    levels: [String; 2],
    /// South, east, north and west, by level.
    walls: [Vec<String>; 2],
    partitions: Vec<String>,
    door: String,
}

fn house() -> House {
    let mut job = Job::new("Two storeys (made up)", "test", "test");
    let levels = [("First floor", "0 ft", "9 ft"), ("Second floor", "10 ft", "8 ft")].map(|(name, at, tall)| ed::storey(&mut job, name, at, tall, PLAN).unwrap());
    let ext = ed::wall_type(&mut job, "Outside 2x6", "6 in", PLAN).unwrap();
    let part = ed::wall_type(&mut job, "Partition 2x4", "4.5 in", PLAN).unwrap();
    let door = ed::opening_type(&mut job, "3070", Kind::Door, "3 ft", "7 ft", PLAN).unwrap();
    let mut walls = [Vec::new(), Vec::new()];
    let mut partitions = Vec::new();
    for (i, tall) in ["9 ft", "8 ft"].into_iter().enumerate() {
        let by = OnFace { face: Face::Outside, side: None };
        walls[i] = ed::walls_laid(&mut job, &levels[i], &ext, &RING, true, Some(by), Top::Height(tall), PLAN).unwrap().into_iter().map(|w| w.path).collect();
        partitions.extend(ed::walls(&mut job, &levels[i], &part, &[[20.0, 0.25], [20.0, 23.75]], false, Top::Height(tall), PLAN).unwrap());
    }
    House { job, levels, walls, partitions, door }
}

/// The same with its floors, 12 in thick, its footings and its rooms.
fn floored() -> House {
    let mut h = house();
    let kind = ed::floor_type(&mut h.job, "Floor 12", "12 in", PLAN).unwrap();
    let footing = ed::footing_type(&mut h.job, "Footing 16", "16 in", PLAN).unwrap();
    for level in h.levels.clone() {
        ed::floor(&mut h.job, &level, &kind, FloorBy::Walls, PLAN).unwrap();
        ed::room(&mut h.job, &level, "West", [10.0, 8.0], PLAN).unwrap();
        ed::room(&mut h.job, &level, "East", [30.0, 8.0], PLAN).unwrap();
    }
    ed::footings(&mut h.job, &h.levels[0], &footing, &[[0.25, 0.25], [39.75, 0.25], [39.75, 23.75], [0.25, 23.75]], true, "12 in", PLAN).unwrap();
    h
}

fn wrong(job: &mut Job) -> Vec<String> {
    stands_wrong(job).into_iter().map(|w| w.1).collect()
}
fn of_kind(job: &mut Job, kind: Kind) -> Vec<String> {
    let mut q = job.world.query::<(&Node, &Kind)>();
    q.iter(&job.world).filter(|(_, k)| **k == kind).map(|(n, _)| n.path.clone()).collect()
}
fn hang(h: &mut House, at: &str) -> Result<String, String> {
    ed::opening(&mut h.job, &h.walls[0][0], Kind::Door, &h.door, OnWall::Offset(at), "0 ft", PLAN)
}
fn slide(h: &mut House, door: &str, at: &str) -> Result<(), String> {
    ed::move_opening(&mut h.job, door, &OpeningTo::Offset { wall: None, offset: at.into() }, PLAN).map(|_| ())
}

#[test]
fn nothing_is_asked_for_that_is_not_drawn_yet() {
    let mut h = house();
    assert_eq!(wrong(&mut h.job), Vec::<String>::new());
    let level = h.levels[0].clone();
    ed::room(&mut h.job, &level, "West", [10.0, 8.0], PLAN).unwrap();
    assert_eq!(wrong(&mut h.job), Vec::<String>::new());
    // Nor of a house with its floors, footings and rooms and no roof drawn or priced.
    assert_eq!(wrong(&mut floored().job), Vec::<String>::new());
}

/// Walls half drawn round a house, and a pair of partitions with a passage between their ends, are no open corner.
#[test]
fn walls_still_being_drawn_are_no_open_corner() {
    let mut job = Job::new("Half drawn (made up)", "test", "test");
    let level = ed::storey(&mut job, "First floor", "0 ft", "9 ft", PLAN).unwrap();
    let t = ed::wall_type(&mut job, "Outside", "6 in", PLAN).unwrap();
    ed::walls(&mut job, &level, &t, &RING[..3], false, Top::Height("9 ft"), PLAN).unwrap();
    assert_eq!(wrong(&mut job), Vec::<String>::new());
    let mut h = house();
    let (level, t) = (h.levels[0].clone(), ed::wall_type(&mut h.job, "Hall", "4.5 in", PLAN).unwrap());
    ed::walls(&mut h.job, &level, &t, &[[0.25, 12.0], [14.0, 12.0]], false, Top::Height("9 ft"), PLAN).unwrap();
    ed::walls(&mut h.job, &level, &t, &[[17.0, 14.0], [17.0, 23.75]], false, Top::Height("9 ft"), PLAN).unwrap();
    assert_eq!(wrong(&mut h.job), Vec::<String>::new());
}

#[test]
fn an_outside_wall_with_no_footing_is_said_and_a_partition_is_not() {
    let mut h = floored();
    let footings = of_kind(&mut h.job, Kind::Footing);
    ed::remove(&mut h.job, &footings[1]).unwrap();
    assert_eq!(wrong(&mut h.job), ["wall 2, First floor, has no footing or slab under it"]);
    // With none left, there is none on the level to go by.
    for f in footings.iter().filter(|f| **f != footings[1]) {
        ed::remove(&mut h.job, f).unwrap();
    }
    assert_eq!(wrong(&mut h.job), Vec::<String>::new());
}

#[test]
fn a_level_with_no_floor_is_said_where_the_house_has_one() {
    let mut h = floored();
    let floors = of_kind(&mut h.job, Kind::Floor);
    ed::remove(&mut h.job, &floors[1]).unwrap();
    assert_eq!(wrong(&mut h.job), ["Second floor has walls and rooms and no floor"]);
}

/// The floor over is 12 in thick with its top at 10 ft: its underside is at 9 ft, where the walls stop. At 10 ft they are 1 ft into it,
/// and at 10 ft 6 in out through its top.
#[test]
fn a_wall_up_into_the_floor_over_it_is_said_with_how_far() {
    let mut h = floored();
    let walls = h.walls[0].clone();
    ed::measure(&mut h.job, &walls[0], "height", Reading::Length("10 ft"), None, "tape").unwrap();
    assert_eq!(wrong(&mut h.job), ["wall 1, First floor, stands 1 ft into the floor above"]);
    ed::measure(&mut h.job, &walls[2], "height", Reading::Length("10 ft"), None, "tape").unwrap();
    assert_eq!(wrong(&mut h.job), ["wall 1 and wall 3, First floor, stand 1 ft into the floor above"]);
    let (level, t) = (h.levels[0].clone(), ed::wall_type(&mut h.job, "Chase", "4.5 in", PLAN).unwrap());
    ed::walls(&mut h.job, &level, &t, &[[30.0, 0.25], [30.0, 23.75]], false, Top::Height("10 ft 6 in"), PLAN).unwrap();
    assert!(wrong(&mut h.job).contains(&"wall 6, First floor, runs up through the floor above, 1 ft 6 in past its underside".to_string()), "{:?}", wrong(&mut h.job));
}

/// The east wall 2 ft east of its corners: two corners open, and nothing under it. The partition is indoors with them open or closed.
#[test]
fn a_corner_left_open_is_said_again_the_next_day() {
    let mut h = floored();
    let east = h.walls[0][1].clone();
    ed::move_wall(&mut h.job, &east, 2.0, 0.0, PLAN, true).unwrap();
    let text = file::save(&mut h.job);
    let mut job = file::load(&text).unwrap().0;
    assert_eq!(
        wrong(&mut job),
        ["wall 2, First floor, has no footing or slab under it", "the corner of wall 1 and wall 2, First floor, is open, 2 ft apart", "the corner of wall 2 and wall 3, First floor, is open, 2 ft apart"]
    );
}

/// The partition is 4.5 in thick at 20 ft from the outside corner, and wall 1's line starts 3 in in from that corner: along the line it
/// covers 19.75 ft less and plus 2 1/4 in, 19 ft 6 3/4 in to 19 ft 11 1/4 in. A door 3 ft wide is clear of it with its center at
/// 18 ft 3/4 in or less, or 21 ft 5 1/4 in or more.
#[test]
fn a_door_does_not_go_across_the_end_of_a_partition() {
    let mut h = house();
    let said = "wall 5, First floor, ends in it; its center can go to 18 ft 3/4 in or 21 ft 5 1/4 in along the wall (18 ft 3 3/4 in or 21 ft 8 1/4 in from the outside corner)";
    let before = file::save(&mut h.job);
    assert_eq!(hang(&mut h, "19 ft 9 in").unwrap_err(), format!("the new door: {said}"));
    assert_eq!(file::save(&mut h.job), before, "a refusal leaves the job as it was");
    let door = hang(&mut h, "10 ft").unwrap();
    let why = slide(&mut h, &door, "20 ft").unwrap_err();
    assert!(why.ends_with(said), "{why}");
    for (at, taken) in [("18 ft 1 in", false), ("18 ft 3/4 in", true), ("21 ft 5 in", false), ("21 ft 5 1/4 in", true)] {
        assert_eq!(slide(&mut h, &door, at).is_ok(), taken, "{at}");
    }
    // With a door from 21 ft 3 in to 24 ft 3 in, the first place on that side is past it, 24 ft 3 in and 1 ft 6 in.
    slide(&mut h, &door, "22 ft 9 in").unwrap();
    let why = hang(&mut h, "19 ft 9 in").unwrap_err();
    assert!(why.contains("its center can go to 18 ft 3/4 in or 25 ft 9 in along the wall"), "{why}");
}

/// A window over a wall 4 ft high that ends on its wall is clear of it.
#[test]
fn an_opening_over_a_low_wall_is_clear_of_it() {
    // Its sill at 4 ft: over the low wall. At 3 ft it is 1 ft down across its end.
    for (sill, taken) in [("4 ft", true), ("3 ft", false)] {
        let mut h = house();
        ed::measure(&mut h.job, &h.partitions[0].clone(), "height", Reading::Length("4 ft"), None, "tape").unwrap();
        let window = ed::opening_type(&mut h.job, "3040", Kind::Window, "3 ft", "4 ft", PLAN).unwrap();
        let wall = h.walls[0][0].clone();
        assert_eq!(ed::opening(&mut h.job, &wall, Kind::Window, &window, OnWall::Offset("20 ft"), sill, PLAN).is_ok(), taken, "{sill}");
    }
}

/// A job saved with one opens, is said to have it, and takes any other edit.
#[test]
fn a_job_that_has_one_is_said_to_and_still_works() {
    let mut h = house();
    let door = hang(&mut h, "10 ft").unwrap();
    let e = h.job.find(&door).unwrap();
    h.job.world.get_mut::<Opening>(e).unwrap().offset.value = Some(units::parse_length("19.75 ft").unwrap().0);
    h.job.derive();
    let text = file::save(&mut h.job);
    let mut job = file::load(&text).unwrap().0;
    let faults = drawn_faults(&mut job);
    assert_eq!(faults.len(), 1);
    assert!(faults[0].1.starts_with(&format!("{door}: wall 5, First floor, ends in it; its center can go to 18 ft 3/4 in or 21 ft 5 1/4 in")), "{}", faults[0].1);
    ed::room(&mut job, &h.levels[0], "West", [10.0, 8.0], PLAN).unwrap();
}

#[test]
fn a_level_measured_says_the_walls_it_left() {
    let mut h = house();
    let level = h.levels[0].clone();
    let done = ed::measure(&mut h.job, &level, "level height", Reading::Length("10 ft"), None, "tape").unwrap();
    assert!(done.also.contains(&"5 walls on First floor stand at 9 ft by their own height and were not changed".to_string()), "{:?}", done.also);
    // Measured at what the walls stand at, none stands at another.
    let mut job = Job::new("One level (made up)", "test", "test");
    let level = ed::storey(&mut job, "Ground", "0 ft", "8 ft", PLAN).unwrap();
    let t = ed::wall_type(&mut job, "Outside", "6 in", PLAN).unwrap();
    ed::walls(&mut job, &level, &t, &RING, true, Top::Height("9 ft"), PLAN).unwrap();
    let done = ed::measure(&mut job, &level, "level height", Reading::Length("9 ft"), None, "tape").unwrap();
    assert_eq!(done.also, Vec::<String>::new());
}

#[test]
fn a_shared_name_has_its_level_and_another_has_not() {
    let mut h = house();
    let apart = told_apart(&mut h.job);
    assert_eq!((apart[&h.walls[0][0]].as_str(), apart[&h.walls[1][0]].as_str()), ("wall 1, First floor", "wall 1, Second floor"));
    let door = hang(&mut h, "10 ft").unwrap();
    assert_eq!(told_apart(&mut h.job)[&door], "door 1");
    let done = ed::measure(&mut h.job, &h.walls[1][0].clone(), "height", Reading::Length("8 ft"), None, "tape").unwrap();
    assert!(done.said.starts_with("wall 1, Second floor: height is 8 ft"), "{}", done.said);
}

/// The sample house priced from the starter's assemblies: its second floor is 28 ft 6 in deep between its rims' lines, and each joist
/// is that long. The same words and the same length are on the yard's sheet.
#[test]
fn joists_longer_than_lumber_comes_are_said_with_the_longest() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let long = joists_over_longest(&mut job, &est);
    assert_eq!(long.iter().map(|l| (l.line.as_str(), l.said.as_str())).collect::<Vec<_>>(), [("Floor joists, 2x10 at 16 in", "over 20 ft: ask the yard; longest 28'-6\"")]);
}
