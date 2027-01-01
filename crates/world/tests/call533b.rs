//! Contract 533B (call 533): a wall is as long as it is, and a room that loses its size says so. The figures are worked by hand in
//! demos/pastcorner.md. Walls are 6 in, drawn on their center lines, 9 ft high. Nothing here is from a real job.

use buildos_world::building::{self, wall_read};
use buildos_world::editing::{self as ed, Entered, OnWall, Top};
use buildos_world::{view, Class, Job, Kind, Measure, Status};

const K: Entered<'static> = Entered { status: Status::Known, source: "made-up" };

fn ground() -> (Job, String, String) {
    let mut job = Job::new("Past its corner (not a real job)", "test", "2026-12-28");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", K).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", K).unwrap();
    (job, level, six)
}

fn lay(job: &mut Job, level: &str, of: &str, points: &[[f64; 2]], closed: bool) -> Vec<String> {
    let made = ed::walls(job, level, of, points, closed, Top::Height("9 ft"), K).unwrap();
    job.derive();
    made
}

/// Whether it is read at its outside face, its length and its face, as every screen reads it.
fn read(job: &mut Job, path: &str) -> (bool, f64, f64) {
    let e = job.find(path).unwrap();
    let r = wall_read(&job.world, e).unwrap();
    let tidy = |x: f64| (x * 1.0e6).round() / 1.0e6;
    (r.outside, tidy(r.length.value.unwrap()), tidy(r.face.value.unwrap()))
}

fn figure(job: &mut Job, path: &str, name: &str) -> f64 {
    let e = job.find(path).unwrap();
    let x = job.world.get::<Measure>(e).unwrap().0[name].value.unwrap();
    (x * 1.0e6).round() / 1.0e6
}

/// A 40 ft by 28 ft house whose south wall runs on to `east`: south, east, north and west.
fn running_on(east: f64) -> (Job, String, Vec<String>) {
    let (mut job, level, six) = ground();
    let lines = [[[0.0, 0.0], [east, 0.0]], [[40.0, 0.0], [40.0, 28.0]], [[40.0, 28.0], [0.0, 28.0]], [[0.0, 28.0], [0.0, 0.0]]];
    let walls = lines.iter().flat_map(|l| lay(&mut job, &level, &six, l, false)).collect();
    (job, level, walls)
}

/// The south wall is its line and 3 in at its one corner, however far it runs on; the wall that ends on its side stops at its near
/// face, 3 in short of its line, and has 3 in at its one corner; the other two have two corners each. And the level's walls are the sum of the four.
#[test]
fn a_wall_past_its_corner_is_its_line_and_its_corners() {
    for (runs_to, south, face, all, all_faces) in [(44.0, 44.25, 398.25, 141.25, 1271.25), (41.0, 41.25, 371.25, 138.25, 1244.25), (60.0, 60.25, 542.25, 157.25, 1415.25)] {
        let (mut job, _, walls) = running_on(runs_to);
        let got: Vec<_> = walls.iter().map(|w| read(&mut job, w)).collect();
        assert_eq!(got, [(true, south, face), (true, 28.0, 252.0), (true, 40.5, 364.5), (true, 28.5, 256.5)], "to {runs_to} ft");
        // What a line on it takes, and the length an edit reads before the figures are worked again.
        assert_eq!((figure(&mut job, &walls[0], "outside_length"), figure(&mut job, &walls[0], "outside_net_area")), (south, face));
        let edits = building::outside_lengths(&mut job);
        assert!((edits[&walls[0]] - south).abs() < 1e-9, "{edits:?}");
        // Indoors it is as it was: 40 ft less 3 in at each end.
        assert_eq!(figure(&mut job, &walls[0], "inside_length"), 39.5);
        let level = building::storey_totals(&mut job).remove(0);
        let [length, gross, net, outside] = [&level.walls, &level.wall_face, &level.wall_net, &level.wall_outside_net].map(|s| (s.value.unwrap() * 100.0).round() / 100.0);
        assert_eq!((length, gross, net, outside), (all, all_faces, all_faces, all_faces), "to {runs_to} ft");
    }
}

/// Drawn from its far end, and a wall past both its corners: 4 + 40 + 4 ft with a corner at neither end.
#[test]
fn which_way_it_was_drawn_and_both_ends() {
    let (mut job, level, six) = ground();
    let south = lay(&mut job, &level, &six, &[[44.0, 0.0], [0.0, 0.0]], false).remove(0);
    lay(&mut job, &level, &six, &[[0.0, 0.0], [0.0, 28.0], [40.0, 28.0], [40.0, 0.0]], false);
    assert_eq!(read(&mut job, &south), (true, 44.25, 398.25));

    let (mut job, level, six) = ground();
    let south = lay(&mut job, &level, &six, &[[-4.0, 0.0], [44.0, 0.0]], false).remove(0);
    let rest = lay(&mut job, &level, &six, &[[40.0, 0.0], [40.0, 28.0], [0.0, 28.0], [0.0, 0.0]], false);
    assert_eq!(read(&mut job, &south), (true, 48.0, 432.0));
    assert_eq!(rest.iter().map(|w| read(&mut job, w).1).collect::<Vec<_>>(), [28.0, 40.5, 28.0]);
}

/// A wing wall ending on the side of a house wall, no two of a thickness: the house is 8 in, the wing 6 in, its return 4 in. The
/// wing is its line less 4 in at the house and 2 in more at its corner; the return is its line and 3 in at that corner.
#[test]
fn a_wing_wall_stops_at_the_face_of_the_wall_it_ends_on() {
    let (mut job, level, six) = ground();
    let eight = ed::wall_type(&mut job, "wall 8 in", "8 in", K).unwrap();
    let four = ed::wall_type(&mut job, "wall 4 in", "4 in", K).unwrap();
    let house = lay(&mut job, &level, &eight, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true);
    let wing = lay(&mut job, &level, &six, &[[40.0, 14.0], [52.0, 14.0]], false).remove(0);
    // Its far end free, it is 12 ft less 4 in.
    assert_eq!(read(&mut job, &wing), (true, 11.6667, 105.0));
    let back = lay(&mut job, &level, &four, &[[52.0, 14.0], [52.0, 20.0]], false).remove(0);
    assert_eq!(read(&mut job, &wing), (true, 11.8333, 106.5));
    assert_eq!(read(&mut job, &back), (true, 6.25, 56.25));
    // It takes nothing out of the house wall it ends on.
    assert_eq!(read(&mut job, &house[1]), (true, 28.6667, 258.0));
}

/// Both walls run on past the corner they make: each is its line and its one other corner, and neither's indoors counts what is out.
#[test]
fn two_walls_that_cross() {
    let (mut job, level, six) = ground();
    let walls: Vec<String> = [[[0.0, 0.0], [44.0, 0.0]], [[40.0, -40.0], [40.0, 28.0]], [[40.0, 28.0], [0.0, 28.0]], [[0.0, 28.0], [0.0, 0.0]]].iter().flat_map(|l| lay(&mut job, &level, &six, l, false)).collect();
    assert_eq!(walls.iter().map(|w| read(&mut job, w)).collect::<Vec<_>>(), [(true, 44.25, 398.25), (true, 68.25, 614.25), (true, 40.5, 364.5), (true, 28.5, 256.5)]);
    assert_eq!((figure(&mut job, &walls[0], "inside_length"), figure(&mut job, &walls[1], "inside_length")), (39.5, 27.5));
}

/// An opening in the part that runs on comes off the wall's one outside face once, and off no face indoors.
#[test]
fn an_opening_in_the_wing_comes_off_once() {
    let (mut job, _, walls) = running_on(60.0);
    let gate = ed::opening_type(&mut job, "gate 3 ft", Kind::Door, "3 ft", "7 ft", K).unwrap();
    ed::opening(&mut job, &walls[0], Kind::Door, &gate, OnWall::Offset("50 ft"), "0 ft", K).unwrap();
    job.derive();
    assert_eq!(figure(&mut job, &walls[0], "outside_net_area"), 542.25 - 21.0);
    assert_eq!(figure(&mut job, &walls[0], "inside_net_area"), 39.5 * 9.0);
}

/// A closed rectangle reads as call 511 has it; a partition across it takes nothing out of doors; an L's six walls by hand.
#[test]
fn closed_rings_read_as_they_did() {
    let (mut job, level, six) = ground();
    let ring = lay(&mut job, &level, &six, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true);
    let lengths = |job: &mut Job, walls: &[String]| walls.iter().map(|w| read(job, w).1).collect::<Vec<_>>();
    assert_eq!(lengths(&mut job, &ring), [40.5, 28.5, 40.5, 28.5]);
    let part = lay(&mut job, &level, &six, &[[20.0, 0.0], [20.0, 28.0]], false);
    assert_eq!(lengths(&mut job, &ring), [40.5, 28.5, 40.5, 28.5]);
    assert_eq!(read(&mut job, &part[0]), (false, 28.0, 252.0));

    let (mut job, level, six) = ground();
    let ell = lay(&mut job, &level, &six, &[[0.0, 0.0], [40.0, 0.0], [40.0, 12.0], [20.0, 12.0], [20.0, 28.0], [0.0, 28.0]], true);
    // At the inside corner of the L the two faces stop 3 in short of the lines: 138 LF round, as the 40 by 28 box is.
    assert_eq!(lengths(&mut job, &ell), [40.5, 12.5, 20.0, 16.0, 20.5, 28.5]);
}

/// A second room in a space that has one is refused by the first one's name, and nothing is left behind of it.
#[test]
fn a_second_room_in_a_space_is_refused() {
    let (mut job, level, _) = running_on(40.0);
    ed::room(&mut job, &level, "Bed 1", [10.0, 10.0], K).unwrap();
    let why = ed::room(&mut job, &level, "Bed 2", [11.0, 11.0], K).unwrap_err();
    assert!(why.starts_with("Bed 1 is already in this space"), "{why}");
    let mut q = job.world.query::<&Kind>();
    assert_eq!(q.iter(&job.world).filter(|k| **k == Kind::Room).count(), 1);
    // Out of doors no walls close round it: it is taken, with no area, as it was.
    ed::room(&mut job, &level, "Yard", [80.0, 10.0], K).unwrap();
}

/// A partition taken out: 40 ft by 28 ft parted at 20 ft, two rooms 19.5 by 27.5 = 536.25 SF each at $2.00 is $1,072.50.
#[test]
fn a_partition_taken_out_says_what_its_rooms_lose() {
    let (mut job, level, _) = running_on(40.0);
    let six = "type-0003";
    let part = lay(&mut job, &level, six, &[[20.0, 0.0], [20.0, 28.0]], false).remove(0);
    let one = ed::room(&mut job, &level, "Bed 1", [10.0, 10.0], K).unwrap();
    let two = ed::room(&mut job, &level, "Bed 2", [30.0, 10.0], K).unwrap();
    for room in [&one, &two] {
        job.add_line(room, "Carpet", "floor_area", Some(Class::Material), false).unwrap();
        job.set_on_line(room, "unit_cost", Some("Carpet"), Some("2"), Status::Known, "made-up price").unwrap();
    }
    job.derive();
    let mut before = view::estimate(&mut job);
    let out = ed::take_out(&mut job, &part, &mut before).unwrap();
    assert_eq!(out.said, ["Bed 2 has no size now: it is one space with Bed 1. Its 1 line item, $1,072.50, is out of the job cost."]);
    let sizes = building::clear_sizes(&mut job);
    assert_eq!(sizes[&two], Err("another room has its space"));
    assert_eq!(sizes[&one].unwrap().said(), "39 ft 6 in × 27 ft 6 in");

    // The west wall taken out: nothing closes round the one that was left, and that is what is said.
    let mut q = job.world.query::<(&buildos_world::Node, &Kind)>();
    let west = q.iter(&job.world).filter(|(_, k)| **k == Kind::Wall).map(|(n, _)| n.path.clone()).max().unwrap();
    let mut before = view::estimate(&mut job);
    let out = ed::take_out(&mut job, &west, &mut before).unwrap();
    assert_eq!(out.said, ["Bed 1 has no size now: no walls close round it. Its 1 line item, $2,172.50, is out of the job cost."]);
    assert_eq!(building::clear_sizes(&mut job)[&one], Err("no walls close round it"));
}
