//! Contract 538E (call 538): corners, rooms and floors say what is so. The figures are worked by hand in demos/cornersstand.md.
//! Nothing here is from a real job.

use buildos_world::building::{self, storey_totals};
use buildos_world::editing::{self as ed, Entered, FloorBy, Top};
use buildos_world::vif::vif;
use buildos_world::{view, Class, Job, Kind, Measure, Status};

const K: Entered<'static> = Entered { status: Status::Known, source: "made-up" };
const A: Entered<'static> = Entered { status: Status::Assumed, source: "made-up" };

fn ground() -> (Job, String, String, String) {
    let mut job = Job::new("Corners stand (not a real job)", "test", "2026-12-28");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", K).unwrap();
    let six = ed::wall_type(&mut job, "Ext", "6 in", K).unwrap();
    let four = ed::wall_type(&mut job, "Int", "4.5 in", K).unwrap();
    (job, level, six, four)
}

fn lay(job: &mut Job, level: &str, of: &str, points: &[[f64; 2]], closed: bool, how: Entered) -> Vec<String> {
    ed::walls(job, level, of, points, closed, Top::Height("9 ft"), how).unwrap()
}

/// A corner-board line on each of these walls, and each wall's outside corners and boards, with how sure they are.
fn boards(job: &mut Job, walls: &[String]) -> Vec<(Option<f64>, Option<f64>, Status)> {
    for w in walls {
        if !job.find(w).and_then(|e| job.world.get::<buildos_world::Cost>(e)).is_some_and(|c| c.lines.iter().any(|l| l.description == "Corner boards")) {
            job.add_line(w, "Corner boards", "corner_board_length", Some(Class::Material), false).unwrap();
        }
    }
    job.derive();
    walls
        .iter()
        .map(|w| {
            let e = job.find(w).unwrap();
            let m = &job.world.get::<Measure>(e).unwrap().0;
            (m["outside_corners"].value, m["corner_board_length"].value, m["corner_board_length"].status)
        })
        .collect()
}

const BOX: [[f64; 2]; 4] = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
const KN: Status = Status::Known;

/// A 24 by 16 box, 9 ft walls: 2 corners, 18 LF a wall. A wall on from the southeast corner in line with the south wall takes that
/// corner off both walls that made it and touches no other; Assumed, it makes no other corner less sure.
#[test]
fn a_corner_the_new_wall_does_not_touch_is_as_it_was() {
    let (mut job, level, six, _) = ground();
    let walls = lay(&mut job, &level, &six, &BOX, true, K);
    assert_eq!(boards(&mut job, &walls), [(Some(2.0), Some(18.0), KN); 4]);
    lay(&mut job, &level, &six, &[[24.0, 0.0], [30.0, 0.0]], false, A);
    let now = boards(&mut job, &walls);
    assert_eq!(now.iter().map(|b| (b.0, b.1)).collect::<Vec<_>>(), [(Some(1.0), Some(9.0)), (Some(1.0), Some(9.0)), (Some(2.0), Some(18.0)), (Some(2.0), Some(18.0))]);
    assert_eq!([now[2].2, now[3].2], [KN, KN], "the corners it does not touch are as sure as they were");
}

/// A partition that ends in a corner from indoors leaves it an outside corner: the house still turns there.
#[test]
fn a_partition_into_a_corner_leaves_it_an_outside_corner() {
    let (mut job, level, six, four) = ground();
    let walls = lay(&mut job, &level, &six, &BOX, true, K);
    lay(&mut job, &level, &four, &[[24.0, 0.0], [12.0, 8.0]], false, K);
    assert_eq!(boards(&mut job, &walls), [(Some(2.0), Some(18.0), KN); 4]);
}

/// A second building sharing the whole east wall, 12 ft on: the south and the north wall run straight on into its walls and have a
/// corner each at the west; its own far corners are two; the wall between the two has none.
#[test]
fn a_wing_that_shares_a_wall_has_its_own_corners() {
    let (mut job, level, six, _) = ground();
    let mut walls = lay(&mut job, &level, &six, &BOX, true, K);
    walls.extend(lay(&mut job, &level, &six, &[[24.0, 0.0], [36.0, 0.0], [36.0, 16.0], [24.0, 16.0]], false, K));
    let counts: Vec<_> = boards(&mut job, &walls).iter().map(|b| b.0.unwrap()).collect();
    assert_eq!(counts, [1.0, 0.0, 1.0, 2.0, 1.0, 2.0, 1.0]);
}

/// A closet standing free indoors points out of the closet, not out of the house, whatever else meets the house's corners.
#[test]
fn a_closet_free_indoors_has_no_outside_corner_beside_a_wing_wall() {
    let (mut job, level, six, four) = ground();
    lay(&mut job, &level, &six, &BOX, true, K);
    lay(&mut job, &level, &six, &[[24.0, 0.0], [30.0, 0.0]], false, K);
    let closet = lay(&mut job, &level, &four, &[[8.0, 6.0], [12.0, 6.0], [12.0, 10.0], [8.0, 10.0]], true, K);
    assert_eq!(boards(&mut job, &closet), [(Some(0.0), Some(0.0), KN); 4]);
}

/// Three sides of a box: which way its corners point is not known. The line says which figure that is and how to give it, the wall is on
/// the list to verify with only that line riding on it, and both go when the line is given its length.
#[test]
fn a_corner_that_cannot_be_worked_is_said_and_is_on_the_list() {
    let (mut job, level, six, _) = ground();
    let walls = lay(&mut job, &level, &six, &BOX, false, K);
    boards(&mut job, &walls[1..2]);
    job.add_line(&walls[1], "Siding", "face_area", Some(Class::Material), false).unwrap();
    for line in ["Corner boards", "Siding"] {
        job.set_on_line(&walls[1], "unit_cost", Some(line), Some("$5.00"), Status::Known, "made-up").unwrap();
    }
    job.derive();
    let note = |job: &mut Job| view::estimate(job).lines.iter().find(|l| l.description == "Corner boards").unwrap().amount.note.clone();
    let said = note(&mut job);
    assert!(said.contains("outside corners not known") && said.contains("wall 3 ends free") && said.contains("type the LF as the line's quantity"), "{said}");
    assert!(!said.contains("wall-"), "{said}");
    let list = vif(&mut job);
    let row = list.questions.iter().find(|q| q.path == walls[1]).expect("the wall is on the list");
    assert_eq!(row.values, [("outside corners".to_string(), Status::Unknown, false)]);
    assert_eq!((row.dollars, row.unpriced, row.no_quantity), (None, 1, 1), "the siding does not ride on it");
    job.set_on_line(&walls[1], "quantity", Some("Corner boards"), Some("18 LF"), Status::Known, "counted").unwrap();
    job.derive();
    assert_eq!(note(&mut job), "");
    assert!(!vif(&mut job).questions.iter().any(|q| q.path == walls[1]));
}

fn parted() -> (Job, String) {
    let (mut job, level, six, four) = ground();
    lay(&mut job, &level, &six, &[[0.25, 0.25], [19.75, 0.25], [19.75, 11.75], [0.25, 11.75]], true, K);
    lay(&mut job, &level, &four, &[[8.0, 0.25], [8.0, 11.75]], false, K);
    lay(&mut job, &level, &four, &[[8.0, 6.0], [19.75, 6.0]], false, K);
    for (name, at) in [("west room", [3.0, 6.0]), ("SE", [14.0, 3.0]), ("NE", [14.0, 9.0])] {
        ed::room(&mut job, &level, name, at, K).unwrap();
    }
    (job, level)
}

fn in_no_room(job: &mut Job) -> Vec<String> {
    building::reach_cautions(job).into_iter().map(|c| c.1).filter(|s| s.contains("in no room")).collect()
}

fn rooms_add(job: &mut Job) -> f64 {
    storey_totals(job)[0].rooms.value.unwrap()
}

/// A line through a room's own point, level or on the slant: the room has one side, the other is said, and a room at the place given
/// takes it, so that the rooms add to the clear area again.
#[test]
fn a_line_through_a_rooms_own_point_leaves_no_part_unsaid() {
    for line in [[[0.5, 6.0], [7.8125, 6.0]], [[0.5, 3.5], [7.8125, 10.8125]], [[3.0, 0.5], [3.0, 11.5]], [[0.5, 9.7], [7.8125, 2.0 - 0.3]]] {
        let (mut job, level) = parted();
        assert!((rooms_add(&mut job) - 200.64).abs() < 0.01);
        assert_eq!(in_no_room(&mut job), Vec::<String>::new());
        ed::room_lines(&mut job, &level, &line, K).unwrap();
        let said = in_no_room(&mut job);
        assert_eq!(said.len(), 1, "{line:?}: {said:?}");
        let at: Vec<f64> = said[0].split(" at ").nth(1).unwrap().split_whitespace().next().unwrap().split(',').map(|x| x.parse().unwrap()).collect();
        ed::room(&mut job, &level, "nook", [at[0], at[1]], K).unwrap();
        assert_eq!(in_no_room(&mut job), Vec::<String>::new(), "{line:?}");
        assert!((rooms_add(&mut job) - 200.64).abs() < 0.02, "{line:?}: {}", rooms_add(&mut job));
    }
}

/// A level with no room drawn says nothing of its closed spaces.
#[test]
fn a_level_with_no_room_is_not_asked_for_them() {
    let (mut job, level, six, _) = ground();
    lay(&mut job, &level, &six, &BOX, true, K);
    assert_eq!(in_no_room(&mut job), Vec::<String>::new());
}

/// A wall is missing only where one is: not at a partition drawn to the outside face, nor past one wing wall; where two walls run on
/// and nothing closes them, it is.
#[test]
fn a_wall_is_missing_only_where_one_is() {
    let notes = |walls: &dyn Fn(&mut Job, &str, &str, &str)| {
        let (mut job, level, six, four) = ground();
        walls(&mut job, &level, &six, &four);
        let slab = ed::floor_type(&mut job, "S", "4 in", K).unwrap();
        ed::floor(&mut job, &level, &slab, FloorBy::Walls, K).unwrap().notes.join("; ")
    };
    let house = [[0.25, 0.25], [35.75, 0.25], [35.75, 27.75], [0.25, 27.75]];
    let to_the_face = notes(&|job, level, six, four| {
        lay(job, level, six, &house, true, K);
        lay(job, level, four, &[[14.0, 14.0], [36.0, 14.0]], false, K);
    });
    assert!(!to_the_face.contains("past the floor") && !to_the_face.contains("missing"), "{to_the_face}");
    assert!(to_the_face.contains("set <file> \"floor 1\" edge outside"), "{to_the_face}");
    let wing = notes(&|job, level, six, _| {
        lay(job, level, six, &house, true, K);
        lay(job, level, six, &[[35.75, 0.25], [41.75, 0.25]], false, K);
    });
    assert!(wing.contains("wall 5 runs on 6 ft past the floor") && !wing.contains("missing"), "{wing}");
    let open = notes(&|job, level, six, four| {
        lay(job, level, six, &[[36.0, 28.0], [0.0, 28.0], [0.0, 0.0], [36.0, 0.0]], false, K);
        lay(job, level, four, &[[14.0, 0.0], [14.0, 28.0]], false, K);
    });
    assert!(open.contains("wall 1 and wall 3 run on 22 ft past the floor") && open.contains("a wall is missing there"), "{open}");
}

/// An L of six outside walls and two partitions, its east wall taken out: the outside face is the outside walls' alone, the partitions
/// are apart, and the removal says the house is open there. With no wall out, nothing moves.
#[test]
fn a_partition_is_never_outside_face() {
    let (mut job, level, six, four) = ground();
    let round = [[0.0, 0.0], [36.0, 0.0], [36.0, 20.0], [24.0, 20.0], [24.0, 28.0], [0.0, 28.0]];
    let by = ed::OnFace { face: ed::Face::Outside, side: None };
    let out: Vec<String> = ed::walls_laid(&mut job, &level, &six, &round, true, Some(by), Top::Height("9 ft"), K).unwrap().into_iter().map(|w| w.path).collect();
    lay(&mut job, &level, &four, &[[14.0, 0.0], [14.0, 28.0]], false, K);
    lay(&mut job, &level, &four, &[[14.0, 14.0], [36.0, 14.0]], false, K);
    job.derive();
    let cents = |x: Option<f64>| (x.unwrap() * 100.0).round() / 100.0;
    let before = storey_totals(&mut job).remove(0);
    assert_eq!(cents(before.wall_outside_net.value), 1152.0);
    let mut priced = view::estimate(&mut job);
    let open = ed::take_out(&mut job, &out[1], &mut priced).unwrap().open.expect("it is said");
    assert!(open.contains("The house is open where wall 2 was, 20 ft"), "{open}");
    let now = storey_totals(&mut job).remove(0);
    // 107.5 LF and 48.8125 LF at 9 ft, no door or window here.
    assert_eq!(cents(now.wall_outside_net.value), 967.5);
    let by: Vec<_> = now.walls_by_type.iter().map(|t| (t.name.as_str(), cents(t.net.value), t.face_said())).collect();
    assert_eq!(by, [("Ext", 967.5, "outside face"), ("Int", 439.31, "one face")]);
    assert_eq!(now.walls_read, [5, 2]);
}

/// A garage wing wall, and a wall that parts nothing, are taken out without a word of the house being open.
#[test]
fn a_wall_that_closed_nothing_opens_nothing() {
    let (mut job, level, six, four) = ground();
    lay(&mut job, &level, &six, &BOX, true, K);
    let wing = lay(&mut job, &level, &six, &[[24.0, 0.0], [30.0, 0.0]], false, K);
    let part = lay(&mut job, &level, &four, &[[12.0, 0.0], [12.0, 16.0]], false, K);
    for w in [&wing[0], &part[0]] {
        let mut priced = view::estimate(&mut job);
        assert_eq!(ed::take_out(&mut job, w, &mut priced).unwrap().open, None);
    }
    assert_eq!(job.kind(&wing[0]), None::<Kind>);
}
