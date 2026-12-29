//! Contract 542C (call 542): corners where a wall runs on past one. The figures are worked by hand in demos/cornerpast.md.
//! Nothing here is from a real job.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::{view, Class, Job, Measure, Status};

const K: Entered<'static> = Entered { status: Status::Known, source: "made-up" };
const A: Entered<'static> = Entered { status: Status::Assumed, source: "made-up" };
const KN: Status = Status::Known;

fn ground() -> (Job, String, String) {
    let mut job = Job::new("Past a corner (not a real job)", "test", "2026-12-28");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", K).unwrap();
    let six = ed::wall_type(&mut job, "Ext", "6 in", K).unwrap();
    (job, level, six)
}

fn lay(job: &mut Job, level: &str, of: &str, points: &[[f64; 2]], closed: bool, how: Entered) -> Vec<String> {
    ed::walls(job, level, of, points, closed, Top::Height("9 ft"), how).unwrap()
}

/// Each of these lines as a wall by itself.
fn each(job: &mut Job, level: &str, of: &str, lines: &[[[f64; 2]; 2]], how: Entered) -> Vec<String> {
    lines.iter().flat_map(|l| lay(job, level, of, l, false, how)).collect()
}

/// A corner-board line at $5.00 on each wall: its outside corners, its boards and how sure they are.
fn boards(job: &mut Job, walls: &[String]) -> Vec<(Option<f64>, Option<f64>, Status)> {
    for w in walls {
        job.add_line(w, "Corner boards", "corner_board_length", Some(Class::Material), false).unwrap();
        job.set_on_line(w, "unit_cost", Some("Corner boards"), Some("$5.00"), KN, "made-up").unwrap();
    }
    job.derive();
    walls.iter().map(|w| of_wall(job, w)).collect()
}

fn of_wall(job: &mut Job, wall: &str) -> (Option<f64>, Option<f64>, Status) {
    let e = job.find(wall).unwrap();
    let m = &job.world.get::<Measure>(e).unwrap().0;
    (m["outside_corners"].value, m["corner_board_length"].value, m["corner_board_length"].status)
}

fn counts(job: &mut Job, walls: &[String]) -> Vec<Option<f64>> {
    boards(job, walls).iter().map(|b| b.0).collect()
}

fn note(job: &mut Job, wall: &str) -> String {
    view::estimate(job).lines.iter().find(|l| l.path == wall && l.description == "Corner boards").unwrap().amount.note.clone()
}

const SOUTH: [[f64; 2]; 2] = [[0.0, 0.0], [44.0, 0.0]];
const EAST: [[f64; 2]; 2] = [[40.0, 0.0], [40.0, 28.0]];
const NORTH: [[f64; 2]; 2] = [[40.0, 28.0], [0.0, 28.0]];
const WEST: [[f64; 2]; 2] = [[0.0, 28.0], [0.0, 0.0]];
/// South, east, north, west where the south wall runs on past the east.
const PAST: [(Option<f64>, Option<f64>, Status); 4] = [(Some(1.0), Some(9.0), KN), (Some(1.0), Some(9.0), KN), (Some(2.0), Some(18.0), KN), (Some(2.0), Some(18.0), KN)];

/// The four walls, the south one 4 ft past its corner: 1, 1, 2 and 2 corners, 54 LF, $270.00; the same as with the 4 ft a wall of its
/// own. Drawn plain: 2 each, 72 LF, $360.00.
#[test]
fn a_wall_run_on_past_its_corner_leaves_the_others_their_corners() {
    let (mut job, level, six) = ground();
    let walls = each(&mut job, &level, &six, &[SOUTH, EAST, NORTH, WEST], K);
    assert_eq!(boards(&mut job, &walls), PAST);
    let sum: f64 = view::estimate(&mut job).lines.iter().map(|l| l.amount.value.unwrap()).sum();
    assert_eq!(sum, 270.0);
    // Each is drawn: six boards, all of what is priced.
    let laid = buildos_world::trim::lay(&mut job);
    assert_eq!((laid.pieces.len(), laid.left_out), (6, Vec::<String>::new()));

    let (mut job, level, six) = ground();
    let walls = each(&mut job, &level, &six, &[[[0.0, 0.0], [40.0, 0.0]], EAST, NORTH, WEST, [[40.0, 0.0], [44.0, 0.0]]], K);
    assert_eq!(boards(&mut job, &walls[..4]), PAST, "the stub, as contract 538E has it");

    let (mut job, level, six) = ground();
    let walls = lay(&mut job, &level, &six, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, K);
    assert_eq!(boards(&mut job, &walls), [(Some(2.0), Some(18.0), KN); 4]);
}

/// Every way round the walls can be drawn, and any one of the four the long one, the figures are the same.
#[test]
fn whichever_way_the_walls_are_drawn_the_corners_are_the_same() {
    for turned in 0..16u32 {
        let (mut job, level, six) = ground();
        let mut lines = [SOUTH, EAST, NORTH, WEST];
        for (k, l) in lines.iter_mut().enumerate() {
            if turned >> k & 1 == 1 {
                l.reverse();
            }
        }
        let walls = each(&mut job, &level, &six, &lines, K);
        assert_eq!(boards(&mut job, &walls), PAST, "{turned:04b}");
    }
    // Two of them long: the south past the east, the west past the north.
    let (mut job, level, six) = ground();
    let walls = each(&mut job, &level, &six, &[SOUTH, EAST, NORTH, [[0.0, 31.0], [0.0, 0.0]]], K);
    assert_eq!(counts(&mut job, &walls), [Some(1.0), Some(1.0), Some(1.0), Some(1.0)]);
}

/// Both walls of the corner run on past it and cross: neither has a corner there, and the rest stand.
#[test]
fn two_walls_that_cross_at_a_corner_lose_that_corner_alone() {
    let (mut job, level, six) = ground();
    let walls = each(&mut job, &level, &six, &[SOUTH, [[40.0, -4.0], [40.0, 28.0]], NORTH, WEST], K);
    assert_eq!(boards(&mut job, &walls), PAST);
}

/// Three walls built against the side of a house: two corners of their own at the far side, and the house's four as they were. An
/// Assumed one makes no corner of the long-walled house less sure.
#[test]
fn a_wing_built_against_a_side_has_its_own_corners() {
    let wing = [[0.0, 8.0], [-10.0, 8.0], [-10.0, 20.0], [0.0, 20.0]];
    let (mut job, level, six) = ground();
    let house = lay(&mut job, &level, &six, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, K);
    let added = lay(&mut job, &level, &six, &wing, false, K);
    assert_eq!(counts(&mut job, &added), [Some(1.0), Some(2.0), Some(1.0)]);
    assert_eq!(boards(&mut job, &house), [(Some(2.0), Some(18.0), KN); 4]);

    let (mut job, level, six) = ground();
    let house = each(&mut job, &level, &six, &[SOUTH, EAST, NORTH, WEST], K);
    lay(&mut job, &level, &six, &wing, false, A);
    assert_eq!(boards(&mut job, &house), PAST, "the wing's walls are Assumed; the house's corners do not rest on them");
}

/// Indoors of the long-walled house, a closet standing free and one built into a corner have no outside corner.
#[test]
fn a_closet_in_the_long_walled_house_has_no_outside_corner() {
    let (mut job, level, six) = ground();
    each(&mut job, &level, &six, &[SOUTH, EAST, NORTH, WEST], K);
    let four = ed::wall_type(&mut job, "Int", "4.5 in", K).unwrap();
    let free = lay(&mut job, &level, &four, &[[8.0, 6.0], [12.0, 6.0], [12.0, 10.0], [8.0, 10.0]], true, K);
    let built_in = lay(&mut job, &level, &four, &[[30.0, 0.0], [30.0, 6.0], [40.0, 6.0]], false, K);
    assert_eq!(counts(&mut job, &free), [Some(0.0); 4]);
    assert_eq!(counts(&mut job, &built_in), [Some(0.0); 2]);
}

/// The west wall not drawn and the north wall stopping in the open: what is said to end free is the north wall, never the east, which is
/// told whose side it ends on; the figure is given by typing it.
#[test]
fn ends_free_is_said_only_of_a_wall_that_does() {
    let (mut job, level, six) = ground();
    let walls = each(&mut job, &level, &six, &[SOUTH, EAST, [[40.0, 28.0], [10.0, 28.0]]], K);
    assert_eq!(counts(&mut job, &walls), [Some(0.0), None, None]);
    let (east, north) = (note(&mut job, &walls[1]), note(&mut job, &walls[2]));
    assert_eq!(east, "outside corners not known (wall 2 ends on wall 1's side, 4 ft from its east end; wall 3 ends free): type the LF as the line's quantity");
    assert_eq!(north, "outside corners not known (wall 3 ends free): type the LF as the line's quantity");
}

/// What moved is said by wall, and why: the two at the corner and no other.
#[test]
fn what_moved_is_said_of_the_two_walls_at_the_corner() {
    let (mut job, level, six) = ground();
    let walls = lay(&mut job, &level, &six, &[[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]], true, K);
    boards(&mut job, &walls);
    let before = buildos_world::trim::corner_counts(&job);
    assert_eq!(buildos_world::trim::corners_moved(&before, &mut job), Vec::<String>::new());
    let (mut job, level, six) = ground();
    let walls = each(&mut job, &level, &six, &[SOUTH, EAST, NORTH, WEST], K);
    boards(&mut job, &walls);
    assert_eq!(
        buildos_world::trim::corners_moved(&before, &mut job),
        ["wall 1: 1 outside corner, was 2: it runs on 4 ft past wall 2", "wall 2: 1 outside corner, was 2: it ends on wall 1's side, 4 ft from its east end"]
    );
}
