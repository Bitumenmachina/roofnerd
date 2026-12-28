//! A floor laid by its walls is its walls' outline for as long as it is by its walls (contract
//! 452C2, call 460). Every figure here is made up, and worked by hand in `demos/slabfollows.md`
//! or beside its check.

use buildos_world::editing::{self as ed, Entered, FloorBy, Reading, Top};
use buildos_world::file::save;
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const TRACED: Entered = Entered { status: Status::Assumed, source: "traced off a made-up plan" };

struct House {
    job: Job,
    level: String,
    wall_type: String,
    walls: Vec<String>,
    floor: String,
}

/// 6 in walls on center lines 32 ft by 24 ft and a floor of `called` laid by them.
fn house(called: &str, thick: &str, how: Entered) -> House {
    let mut job = Job::new("Follows (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let wall_type = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    let ft = ed::floor_type(&mut job, called, thick, KNOWN).unwrap();
    let walls = ed::walls(&mut job, &level, &wall_type, &[[0.0, 0.0], [32.0, 0.0], [32.0, 24.0], [0.0, 24.0]], true, Top::Height("9 ft"), how).unwrap();
    let floor = ed::floor(&mut job, &level, &ft, FloorBy::Walls, KNOWN).unwrap().path;
    House { job, level, wall_type, walls, floor }
}

/// A floor's area and edge to the hundredth, and how sure they are.
fn figures(job: &mut Job, floor: &str) -> (f64, f64, Status) {
    let e = job.find(floor).unwrap();
    let m = &job.world.get::<Measure>(e).unwrap().0;
    let two = |n: &str| (m[n].value.unwrap() * 100.0).round() / 100.0;
    (two("plan_area"), two("perimeter"), m["plan_area"].status)
}

fn boundary(job: &mut Job, floor: &str) -> Val<Vec<P2>> {
    let e = job.find(floor).unwrap();
    job.world.get::<Floor>(e).unwrap().boundary.clone()
}

#[test]
fn it_is_worked_again_when_its_walls_are_measured() {
    let mut h = house("slab 4 in", "4 in", KNOWN);
    let said = ed::measure(&mut h.job, &h.wall_type, "wall thickness", Reading::Length("10 in"), None, "tape").unwrap().also.join("\n");
    assert_eq!(figures(&mut h.job, &h.floor), (815.36, 115.33, Status::Known));
    assert!(said.contains("floor 1") && said.contains("796.25 SF") && said.contains("815.36 SF") && said.contains("115.33 LF"), "{said}");
    // Saved and read back, the same.
    let text = save(&mut h.job);
    assert_eq!(save(&mut file::load(&text).unwrap().0), text);
}

#[test]
fn a_wall_taken_out_leaves_it_assumed_and_one_drawn_again_closes_it() {
    let mut h = house("slab 4 in", "4 in", KNOWN);
    ed::remove(&mut h.job, &h.walls[1]).unwrap();
    assert_eq!(figures(&mut h.job, &h.floor), (796.25, 114.0, Status::Assumed));
    assert!(boundary(&mut h.job, &h.floor).source.contains("its walls no longer enclose it"));
    let said: Vec<String> = building::reach_cautions(&mut h.job).into_iter().map(|c| c.1).collect();
    assert_eq!(said.iter().filter(|s| s.contains("floor 1") && s.contains("no longer enclose it")).count(), 1, "{said:?}");
    let thick = ed::wall_type(&mut h.job, "wall 12 in", "12 in", KNOWN).unwrap();
    ed::walls(&mut h.job, &h.level, &thick, &[[32.0, 0.0], [32.0, 24.0]], false, Top::Height("9 ft"), KNOWN).unwrap();
    // 802.375 SF, 114.5 LF.
    let e = h.job.find(&h.floor).unwrap();
    assert_eq!(h.job.world.get::<Measure>(e).unwrap().0["plan_area"].value, Some(802.375));
    assert_eq!(figures(&mut h.job, &h.floor).2, Status::Known);
    assert!(!boundary(&mut h.job, &h.floor).source.contains("no longer"));
}

/// Its status is the worst of its walls', and nobody else's: traced walls make it Assumed, each
/// found as drawn, its line and its type, makes it Known. A traced partition is not one of its walls.
#[test]
fn it_is_as_sure_as_the_least_sure_of_its_walls() {
    let mut h = house("slab 4 in", "4 in", TRACED);
    assert_eq!(figures(&mut h.job, &h.floor).2, Status::Assumed);
    ed::walls(&mut h.job, &h.level, &h.wall_type, &[[12.0, 0.0], [12.0, 24.0]], false, Top::Height("9 ft"), TRACED).unwrap();
    for (i, w) in h.walls.clone().iter().enumerate() {
        ed::measure(&mut h.job, w, "wall line", Reading::Same, None, "tape").unwrap();
        assert_eq!(figures(&mut h.job, &h.floor).2, Status::Assumed);
        ed::measure(&mut h.job, w, "type", Reading::Same, None, "tape").unwrap();
        assert_eq!(figures(&mut h.job, &h.floor).2, if i == 3 { Status::Known } else { Status::Assumed }, "wall {}", i + 1);
    }
}

/// The field list asks for the walls. A line of 796.25 SF at $2.00 rides on each of them.
#[test]
fn the_field_list_asks_for_the_walls_and_not_the_boundary() {
    let mut h = house("slab 4 in", "4 in", TRACED);
    h.job.add_line(&h.floor, "Finish", "plan_area", Some(Class::Material), false).unwrap();
    h.job.set_on_line(&h.floor, "unit_cost", Some("Finish"), Some("$2.00/SF"), Status::Known, "made up").unwrap();
    h.job.derive();
    let list = vif::vif(&mut h.job);
    assert!(!list.questions.iter().any(|q| q.path == h.floor), "{:?}", list.questions);
    for w in &h.walls {
        assert_eq!(list.questions.iter().find(|q| &q.path == w).unwrap().dollars, Some(1592.5));
    }
    assert_eq!(list.riding, Some(1592.5));
}

/// Its boundary found as drawn on site: it is by its corners from then on.
#[test]
fn a_boundary_measured_no_longer_follows() {
    let mut h = house("slab 4 in", "4 in", TRACED);
    let said = ed::measure(&mut h.job, &h.floor, "boundary", Reading::Same, None, "tape").unwrap().also.join("\n");
    assert!(said.contains("no longer follows its walls"), "{said}");
    ed::measure(&mut h.job, &h.wall_type, "wall thickness", Reading::Length("10 in"), None, "tape").unwrap();
    assert_eq!(figures(&mut h.job, &h.floor), (796.25, 114.0, Status::Known));
}

/// Whatever its type is called, the line is the outside face (call 488, ruling 1). Until contract 488F2 the words of the name decided it, and
/// the framed ones were 768 SF, to the center lines; that is now what a person says, and each is 768 SF then.
#[test]
fn its_type_s_words_decide_the_line() {
    for (called, thick, want) in [("Concrete, 8 in", "8 in", 796.25), ("Mat foundation, 12 in", "12 in", 796.25), ("Slab, no framing", "8 in", 796.25), ("Garage floor", "4 in", 796.25), ("SLAB-ON-GRADE", "4 in", 796.25), ("Wood floor", "4 in", 796.25), ("Laminate over plywood", "1 in", 796.25), ("Subfloor, 3/4 in", "3/4 in", 796.25)] {
        let mut h = house(called, thick, KNOWN);
        assert_eq!(figures(&mut h.job, &h.floor).0, want, "{called}");
        ed::floor_edge(&mut h.job, &h.floor, "center lines", KNOWN).unwrap();
        h.job.derive();
        assert_eq!(figures(&mut h.job, &h.floor).0, 768.0, "{called}, its edge said to the center lines");
    }
}

/// An edit that is not of its walls leaves it as it lies, and one that moves its walls is taken
/// back whole with it.
#[test]
fn nothing_else_moves_it_and_a_move_undone_takes_it_back() {
    let mut h = house("slab 4 in", "4 in", KNOWN);
    let was = boundary(&mut h.job, &h.floor);
    ed::room(&mut h.job, &h.level, "Room", [6.0, 6.0], KNOWN).unwrap();
    ed::walls(&mut h.job, &h.level, &h.wall_type, &[[12.0, 0.0], [12.0, 24.0]], false, Top::Height("9 ft"), KNOWN).unwrap();
    assert_eq!(boundary(&mut h.job, &h.floor), was);
    let before = save(&mut h.job);
    let mut steps = ed::History::default();
    let moved = ed::move_wall(&mut h.job, &h.walls[1].clone(), 4.0, 0.0, KNOWN, false).unwrap();
    assert!(steps.record("move", before.clone(), &mut h.job));
    // 36.5 by 24.5.
    assert_eq!(figures(&mut h.job, &h.floor).0, 894.25);
    let said = moved.said().join("\n");
    assert!(said.contains("796.25 SF") && said.contains("894.25 SF"), "{said}");
    steps.undo(&mut h.job).unwrap();
    assert_eq!(save(&mut h.job), before);
}

/// Two houses with a floor each, 32 by 24 and 20 by 24, 18 ft apart. One wall between them joins nothing: each keeps its own
/// outline. A second makes one house of the two, and neither floor grows over the other: each stays as it lies, Assumed, and says so.
#[test]
fn two_floors_whose_walls_are_joined_do_not_grow_over_one_another() {
    let mut h = house("slab 4 in", "4 in", KNOWN);
    ed::walls(&mut h.job, &h.level, &h.wall_type, &[[50.0, 0.0], [70.0, 0.0], [70.0, 24.0], [50.0, 24.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let ft = ed::floor_type(&mut h.job, "Garage floor, 6 in", "6 in", KNOWN).unwrap();
    let garage = ed::floor(&mut h.job, &h.level, &ft, FloorBy::WallsAs(ed::ByWalls { at: Some([60.0, 10.0]), ..Default::default() }), KNOWN).unwrap().path;
    assert_eq!(figures(&mut h.job, &garage), (502.25, 90.0, Status::Known));
    ed::walls(&mut h.job, &h.level, &h.wall_type, &[[32.0, 0.0], [50.0, 0.0]], false, Top::Height("9 ft"), KNOWN).unwrap();
    assert_eq!((figures(&mut h.job, &h.floor), figures(&mut h.job, &garage)), ((796.25, 114.0, Status::Known), (502.25, 90.0, Status::Known)));
    let last = ed::walls(&mut h.job, &h.level, &h.wall_type, &[[32.0, 24.0], [50.0, 24.0]], false, Top::Height("9 ft"), KNOWN).unwrap();
    assert_eq!((figures(&mut h.job, &h.floor), figures(&mut h.job, &garage)), ((796.25, 114.0, Status::Assumed), (502.25, 90.0, Status::Assumed)));
    assert!(boundary(&mut h.job, &h.floor).source.ends_with("; its walls now take in floor 2"));
    ed::remove(&mut h.job, &last[0]).unwrap();
    assert_eq!((figures(&mut h.job, &h.floor), figures(&mut h.job, &garage)), ((796.25, 114.0, Status::Known), (502.25, 90.0, Status::Known)));
}

/// A space 9.5 ft square left open in a slab 40.5 square: 1,550 SF, saved and read back whole. The slab stays by its walls
/// when it is measured to their center lines, 1,600 less 100, and closes over where a wall of the space is taken out.
#[test]
fn a_space_left_open_stays_open_while_its_walls_close_round_it() {
    let mut job = Job::new("Open (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let wt = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    let ft = ed::floor_type(&mut job, "slab 4 in", "4 in", KNOWN).unwrap();
    ed::walls(&mut job, &level, &wt, &[[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let court = ed::walls(&mut job, &level, &wt, &[[15.0, 15.0], [25.0, 15.0], [25.0, 25.0], [15.0, 25.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let floor = ed::floor(&mut job, &level, &ft, FloorBy::WallsAs(ed::ByWalls { open: &[[20.0, 20.0]], ..Default::default() }), KNOWN).unwrap().path;
    assert_eq!(figures(&mut job, &floor), (1550.0, 200.0, Status::Known));
    let text = save(&mut job);
    assert_eq!(save(&mut file::load(&text).unwrap().0), text);
    ed::floor_edge(&mut job, &floor, "center", KNOWN).unwrap();
    assert_eq!(figures(&mut job, &floor), (1500.0, 200.0, Status::Known));
    ed::remove(&mut job, &court[1]).unwrap();
    assert_eq!(figures(&mut job, &floor), (1600.0, 160.0, Status::Known));
}

/// A side of the house left open, 19.5 by 23.5 inside its walls: 796.25 less 458.25 is 338 SF. Its outside wall moved 4 ft
/// out, the opening goes with it: 36.5 by 24.5 less 23.5 by 23.5.
#[test]
fn a_space_along_the_outside_wall_stays_open_when_that_wall_moves() {
    let mut h = house("slab 4 in", "4 in", KNOWN);
    ed::remove(&mut h.job, &h.floor).unwrap();
    ed::walls(&mut h.job, &h.level, &h.wall_type, &[[12.0, 0.0], [12.0, 24.0]], false, Top::Height("9 ft"), KNOWN).unwrap();
    let ft = { let mut q = h.job.world.query::<(&Node, &FloorType)>(); q.iter(&h.job.world).next().unwrap().0.path.clone() };
    let floor = ed::floor(&mut h.job, &h.level, &ft, FloorBy::WallsAs(ed::ByWalls { open: &[[20.0, 12.0]], ..Default::default() }), KNOWN).unwrap().path;
    assert_eq!(figures(&mut h.job, &floor).0, 338.0);
    ed::move_wall(&mut h.job, &h.walls[1].clone(), 4.0, 0.0, KNOWN, false).unwrap();
    assert_eq!(figures(&mut h.job, &floor).0, 342.0);
}
