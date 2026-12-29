//! A floor laid by its walls is laid wherever they close, and a wall taken out does not shrink it (contract 543A, call 543).
//! Every size here is made up; the figures are worked by hand in `demos/floorlaid.md` or beside their check.

use buildos_world::editing::{self as ed, Entered, FloorBy, Top};
use buildos_world::file::save;
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const LAST: &str = "on its last outline: its walls do not close";

/// A level `name` with 6 in walls whose outside faces are on `points`.
fn storey(job: &mut Job, name: &str, up: &str, points: &[P2]) -> (String, Vec<String>) {
    let level = ed::storey(job, name, up, "9 ft", KNOWN).unwrap();
    let wt = ed::wall_type(job, &format!("outside wall, {name}"), "6 in", KNOWN).unwrap();
    let half = 0.25;
    // Their center lines, half a wall inside each side of a run that goes round counter-clockwise, square at every corner.
    let n = points.len();
    let into = |a: P2, b: P2| { let d = geom::dist(a, b); [-(b[1] - a[1]) / d * half, (b[0] - a[0]) / d * half] };
    let centers: Vec<P2> = (0..n).map(|i| { let (u, v) = (into(points[(i + n - 1) % n], points[i]), into(points[i], points[(i + 1) % n])); [points[i][0] + u[0] + v[0], points[i][1] + u[1] + v[1]] }).collect();
    let walls = ed::walls(job, &level, &wt, &centers, true, Top::Height("9 ft"), KNOWN).unwrap();
    (level, walls)
}

fn partition(job: &mut Job, level: &str, thick: &str, line: [P2; 2]) -> String {
    let wt = ed::wall_type(job, &format!("partition {thick} {level} {} {}", line[0][0], line[0][1]), thick, KNOWN).unwrap();
    ed::walls(job, level, &wt, &line, false, Top::Height("9 ft"), KNOWN).unwrap().remove(0)
}

fn lay(job: &mut Job, level: &str) -> Result<String, String> {
    let ft = ed::floor_type(job, &format!("framed floor {level}"), "12 in", KNOWN).unwrap();
    ed::floor(job, level, &ft, FloorBy::Walls, KNOWN).map(|f| f.path)
}

/// A floor's area and edge to the hundredth.
fn figures(job: &mut Job, floor: &str) -> (f64, f64) {
    job.derive();
    let e = job.find(floor).unwrap();
    let m = &job.world.get::<Measure>(e).unwrap().0;
    let two = |n: &str| (m[n].value.unwrap() * 100.0).round() / 100.0;
    (two("plan_area"), two("perimeter"))
}

fn status(job: &mut Job, floor: &str) -> Status {
    let e = job.find(floor).unwrap();
    job.world.get::<Floor>(e).unwrap().boundary.status
}

fn checked(job: &mut Job) -> Vec<String> {
    building::reach_cautions(job).into_iter().map(|c| c.1).collect()
}

const PLAIN: [P2; 4] = [[0.0, 0.0], [38.0, 0.0], [38.0, 24.0], [0.0, 24.0]];

/// 38 by 24 is 912 SF and 124 LF, with a partition anywhere along the wall, of any thickness: every quarter foot, which holds
/// every whole foot from 2 to 36.
#[test]
fn a_plain_house_has_its_floor_with_a_partition_anywhere() {
    for thick in ["4.5 in", "3.5 in", "6 in"] {
        let mut wrong = Vec::new();
        for quarter in 8..=144 {
            let x = f64::from(quarter) / 4.0;
            let mut job = Job::new("Laid (not a real job)", "test", "test");
            let (level, _) = storey(&mut job, "ground", "0 ft", &PLAIN);
            partition(&mut job, &level, thick, [[x, 0.25], [x, 23.75]]);
            match lay(&mut job, &level).map(|f| figures(&mut job, &f)) {
                Ok((912.0, 124.0)) => {}
                other => wrong.push(format!("{x} ft: {other:?}")),
            }
        }
        assert!(wrong.is_empty(), "{thick}: {wrong:?}");
    }
}

fn ell(wide: f64) -> [P2; 6] {
    [[0.0, 0.0], [wide, 0.0], [wide, 24.0], [24.0, 24.0], [24.0, 36.0], [0.0, 36.0]]
}

/// An L: the front `wide` by 24, the wing 24 by 12. At 37, 38, 39 and 40 ft: 1,176, 1,200, 1,224 and 1,248 SF; round it 2 x (wide + 36).
#[test]
fn an_l_house_has_its_floor_at_any_width() {
    for (wide, area, edge) in [(37.0, 1176.0, 146.0), (38.0, 1200.0, 148.0), (39.0, 1224.0, 150.0), (40.0, 1248.0, 152.0)] {
        for x in [8.0, 12.0, 20.0] {
            let mut job = Job::new("Laid (not a real job)", "test", "test");
            let (level, _) = storey(&mut job, "ground", "0 ft", &ell(wide));
            partition(&mut job, &level, "4.5 in", [[x, 0.25], [x, 35.75]]);
            let floor = lay(&mut job, &level).unwrap_or_else(|why| panic!("{wide} ft, a partition at {x}: {why}"));
            assert_eq!(figures(&mut job, &floor), (area, edge), "{wide} ft, a partition at {x}");
        }
    }
}

/// Where a thicker wall runs on from a thinner one the outline still steps: 38 by 24 and a front 12 in thick from 0 to 12 is
/// 3 in more on 12 ft, 915 SF, and 124.5 LF. The step is a true one and is kept.
#[test]
fn a_step_between_two_thicknesses_is_kept() {
    let mut job = Job::new("Laid (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let (six, twelve) = (ed::wall_type(&mut job, "six", "6 in", KNOWN).unwrap(), ed::wall_type(&mut job, "twelve", "12 in", KNOWN).unwrap());
    ed::walls(&mut job, &level, &twelve, &[[0.25, 0.25], [12.0, 0.25]], false, Top::Height("9 ft"), KNOWN).unwrap();
    ed::walls(&mut job, &level, &six, &[[12.0, 0.25], [37.75, 0.25], [37.75, 23.75], [0.25, 23.75], [0.25, 0.25]], false, Top::Height("9 ft"), KNOWN).unwrap();
    let floor = lay(&mut job, &level).unwrap();
    assert_eq!(figures(&mut job, &floor), (915.0, 124.5));
}

struct House {
    job: Job,
    levels: [String; 2],
    walls: [Vec<String>; 2],
    floors: [String; 2],
}

/// The framer's two-storey L house, 40 ft wide, with three partitions a level and a floor on each.
fn house() -> House {
    let mut job = Job::new("Two storeys (not a real job)", "test", "test");
    let (first, a) = storey(&mut job, "first floor", "0 ft", &ell(40.0));
    let (second, b) = storey(&mut job, "second floor", "10 ft", &ell(40.0));
    let mut floors = Vec::new();
    for level in [&first, &second] {
        for line in [[[20.0, 0.25], [20.0, 35.75]], [[0.25, 20.0], [20.0, 20.0]], [[20.0, 12.0], [39.75, 12.0]]] {
            partition(&mut job, level, "4.5 in", line);
        }
        floors.push(lay(&mut job, level).unwrap());
    }
    let floors = [floors[0].clone(), floors[1].clone()];
    for f in &floors {
        assert_eq!(figures(&mut job, f), (1248.0, 152.0));
    }
    House { job, levels: [first, second], walls: [a, b], floors }
}

/// The east wall in by 1.9, 2 and 2.1 ft: 24 SF a foot off 1,248, on both floors, and each way back as it was.
#[test]
fn a_wall_moved_exactly_two_feet_takes_both_floors_with_it() {
    for (by, area, edge) in [(1.9, 1202.4, 148.2), (2.0, 1200.0, 148.0), (2.1, 1197.6, 147.8)] {
        let mut h = house();
        let east = h.walls[0][1].clone();
        ed::move_wall(&mut h.job, &east, -by, 0.0, KNOWN, false).unwrap();
        for f in &h.floors.clone() {
            assert_eq!(figures(&mut h.job, f), (area, edge), "in {by} ft");
        }
        assert!(!checked(&mut h.job).iter().any(|c| c.contains("floor 1")), "{:?}", checked(&mut h.job));
        ed::move_wall(&mut h.job, &east, by, 0.0, KNOWN, false).unwrap();
        for f in &h.floors.clone() {
            assert_eq!((figures(&mut h.job, f), status(&mut h.job, f)), ((1248.0, 152.0), Status::Assumed), "back {by} ft");
        }
    }
}

/// Every outside wall taken out in its turn: the partitions still close round a part of the house, and the floor is not that part.
/// It stays on its last outline through what is done next, and follows its walls again when the wall is drawn back.
#[test]
fn a_wall_taken_out_does_not_shrink_the_floor() {
    for i in 0..6 {
        let mut h = house();
        let (gone, floor) = (h.walls[0][i].clone(), h.floors[0].clone());
        let (line, wt) = { let e = h.job.find(&gone).unwrap(); let w = h.job.world.get::<Wall>(e).unwrap(); (w.line_ft().unwrap(), w.type_name.value.clone().unwrap()) };
        ed::floors_followed(&mut h.job);
        ed::remove(&mut h.job, &gone).unwrap();
        let said = ed::floors_followed_said(&mut h.job).join("\n");
        assert!(said.contains("it keeps its last outline, 1,248 SF, 152 LF") && !said.contains("follows its walls"), "wall {}: {said}", i + 1);
        assert_eq!(figures(&mut h.job, &floor), (1248.0, 152.0), "wall {}", i + 1);
        // What is done elsewhere on the level does not shrink it either, nor does saving it and opening it again.
        let level = h.levels[0].clone();
        partition(&mut h.job, &level, "4.5 in", [[10.0, 0.25], [10.0, 20.0]]);
        h.job = file::load(&save(&mut h.job)).unwrap().0;
        partition(&mut h.job, &level, "4.5 in", [[5.0, 0.25], [5.0, 20.0]]);
        assert_eq!(figures(&mut h.job, &floor), (1248.0, 152.0), "wall {}, after more is drawn", i + 1);
        assert_eq!(checked(&mut h.job).iter().filter(|c| c.contains("floor 1")).collect::<Vec<_>>(), ["floor 1 on first floor is on its last outline: its walls no longer enclose it"], "wall {}", i + 1);
        ed::walls(&mut h.job, &level, &wt, &line, false, Top::Height("9 ft"), KNOWN).unwrap();
        assert_eq!(figures(&mut h.job, &floor), (1248.0, 152.0), "wall {}, drawn back", i + 1);
        assert!(!checked(&mut h.job).iter().any(|c| c.contains("floor 1")), "wall {}, drawn back: {:?}", i + 1, checked(&mut h.job));
        // And it follows: the east wall, or the one drawn again in its place, out 1 ft is 24 SF more.
        let east = if i == 1 { let mut q = h.job.world.query::<(&Node, &Wall)>(); q.iter(&h.job.world).filter(|(n, w)| n.parent.as_deref() == Some(level.as_str()) && w.line_ft() == Some(line)).map(|(n, _)| n.path.clone()).next().unwrap() } else { h.walls[0][1].clone() };
        ed::move_wall(&mut h.job, &east, 1.0, 0.0, KNOWN, false).unwrap();
        assert_eq!(figures(&mut h.job, &floor), (1272.0, 154.0), "wall {}, follows again", i + 1);
    }
}

/// A wall moved by itself, 40 by 24 with a partition at 20 ft: out, its corners are open and the floor keeps its outline; in, it
/// stands on the walls beside it, they close still, and the floor goes with it, 38 by 24.
#[test]
fn a_wall_moved_alone_shrinks_the_floor_only_where_the_walls_still_close() {
    for (by, want) in [(2.0, (960.0, 128.0)), (-2.0, (912.0, 124.0))] {
        let mut job = Job::new("Alone (not a real job)", "test", "test");
        let (level, walls) = storey(&mut job, "ground", "0 ft", &[[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]]);
        partition(&mut job, &level, "4.5 in", [[20.0, 0.25], [20.0, 23.75]]);
        let floor = lay(&mut job, &level).unwrap();
        ed::move_wall(&mut job, &walls[1], by, 0.0, KNOWN, true).unwrap();
        assert_eq!(figures(&mut job, &floor), want, "{by} ft");
        // And stays so when something else on the level is drawn.
        partition(&mut job, &level, "4.5 in", [[8.0, 0.25], [8.0, 23.75]]);
        assert_eq!(figures(&mut job, &floor), want, "{by} ft, after more is drawn");
    }
}

/// A piece of the front wall taken out between two partitions with a third across behind: nothing runs open along the front, but what
/// closes the house there is its partitions. 40 by 24, the piece 6 ft long: the floor keeps its 960 SF until the piece is drawn back.
#[test]
fn a_piece_of_wall_taken_out_before_a_closet_does_not_shrink_the_floor() {
    let mut job = Job::new("Closet (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let wt = ed::wall_type(&mut job, "outside", "6 in", KNOWN).unwrap();
    let walls = ed::walls(&mut job, &level, &wt, &[[0.25, 0.25], [14.0, 0.25], [20.0, 0.25], [39.75, 0.25], [39.75, 23.75], [0.25, 23.75]], true, Top::Height("9 ft"), KNOWN).unwrap();
    let inside = ed::wall_type(&mut job, "inside", "4.5 in", KNOWN).unwrap();
    ed::walls(&mut job, &level, &inside, &[[14.0, 0.25], [14.0, 6.0], [20.0, 6.0], [20.0, 0.25]], false, Top::Height("9 ft"), KNOWN).unwrap();
    let floor = lay(&mut job, &level).unwrap();
    assert_eq!(figures(&mut job, &floor), (960.0, 128.0));
    ed::remove(&mut job, &walls[1]).unwrap();
    partition(&mut job, &level, "4.5 in", [[30.0, 0.25], [30.0, 23.75]]);
    assert_eq!(figures(&mut job, &floor), (960.0, 128.0));
    assert!(checked(&mut job).iter().any(|c| c.contains("floor 1 on ground is on its last outline")));
    ed::walls(&mut job, &level, &wt, &[[14.0, 0.25], [20.0, 0.25]], false, Top::Height("9 ft"), KNOWN).unwrap();
    assert_eq!(figures(&mut job, &floor), (960.0, 128.0));
    assert!(checked(&mut job).is_empty(), "{:?}", checked(&mut job));
}

/// A sunroom of thinner walls drawn on, 12 by 24: the floor takes it in, for its walls are outside the floor and no partitions of it.
#[test]
fn thinner_walls_drawn_on_outside_are_no_partitions() {
    let mut job = Job::new("Sunroom (not a real job)", "test", "test");
    let (level, _) = storey(&mut job, "ground", "0 ft", &[[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]]);
    let floor = lay(&mut job, &level).unwrap();
    let thin = ed::wall_type(&mut job, "sunroom", "4 in", KNOWN).unwrap();
    ed::walls(&mut job, &level, &thin, &[[39.75, 0.25], [51.75, 0.25], [51.75, 23.75], [39.75, 23.75]], false, Top::Height("9 ft"), KNOWN).unwrap();
    assert!(figures(&mut job, &floor).0 > 1200.0, "{:?}", figures(&mut job, &floor));
}

/// A wing with a wall taken out: the house beside it closes still by walls of its own, all of them outside walls, and keeps its floor,
/// as `demos/slabholds.sh` has it for a link ("the link out: the larger keeps the floor"). A 32 by 24 house (outside) with a 12 ft
/// wing: 44 x 24 = 1,056; then 768; and the wall drawn back, 1,056 again.
#[test]
fn a_wing_opened_leaves_the_house_its_floor() {
    let mut job = Job::new("Wing (not a real job)", "test", "test");
    let (level, _) = storey(&mut job, "ground", "0 ft", &[[0.0, 0.0], [32.0, 0.0], [32.0, 24.0], [0.0, 24.0]]);
    let wt = ed::wall_type(&mut job, "wing", "6 in", KNOWN).unwrap();
    let wing = ed::walls(&mut job, &level, &wt, &[[31.75, 0.25], [43.75, 0.25], [43.75, 23.75], [31.75, 23.75]], false, Top::Height("9 ft"), KNOWN).unwrap();
    let floor = lay(&mut job, &level).unwrap();
    assert_eq!(figures(&mut job, &floor), (1056.0, 136.0));
    ed::remove(&mut job, &wing[0]).unwrap();
    assert_eq!(figures(&mut job, &floor), (768.0, 112.0));
    ed::walls(&mut job, &level, &wt, &[[31.75, 0.25], [43.75, 0.25]], false, Top::Height("9 ft"), KNOWN).unwrap();
    assert_eq!(figures(&mut job, &floor), (1056.0, 136.0));
}

/// Each line bought by the floor's outline says the outline it is on, in the estimate, the project manager's list, the workbook and
/// the yard's sheet; and none says it is to the walls.
#[test]
fn a_floor_on_its_last_outline_says_so_wherever_it_is_priced() {
    let mut h = house();
    let (gone, floor) = (h.walls[0][1].clone(), h.floors[0].clone());
    for (line, formula) in [("Subfloor", "plan_area"), ("Edge band", "perimeter")] {
        h.job.add_line(&floor, line, formula, Some(Class::Material), false).unwrap();
    }
    let notes = |job: &mut Job| -> Vec<String> { view::estimate(job).lines.iter().filter(|l| l.path == floor).map(|l| l.quantity.note.clone()).collect() };
    h.job.derive();
    assert_eq!(notes(&mut h.job), ["to the outside face of the walls"; 2]);
    ed::remove(&mut h.job, &gone).unwrap();
    h.job.derive();
    assert_eq!(notes(&mut h.job), [LAST; 2]);
    let said = |sheets: Vec<export::OutSheet>| export::values(&sheets).iter().filter(|r| r.iter().any(|c| c.contains(LAST))).count();
    assert_eq!(said(export::estimate_out(&mut h.job, true)), 2, "the workbook");
    assert_eq!(said(export::lens_out(&mut h.job, export::Lens::Pm)), 2, "the project manager's list");
    assert_eq!(said(export::lens_out(&mut h.job, export::Lens::Supplier)), 2, "the yard's sheet");
}
