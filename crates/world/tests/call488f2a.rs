//! Contract 488F piece 2a (calls 511 and 515), in the model. The figures are worked by hand in demos/outsidewalls.md.

use buildos_world::building::{overhang_of, wall_read};
use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::{file, Class, Footprint, Job, Measure, Status};

const BEFORE: &str = include_str!("data/house-before-488f1.json");
const NORTH: [[f64; 2]; 4] = [[0.0, 0.0], [0.0, 16.0], [24.0, 16.0], [24.0, 0.0]];

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "made-up" }
}

fn ground() -> (Job, String, String) {
    let mut job = Job::new("Open runs (not a real job)", "test", "2026-12-27");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", known()).unwrap();
    (job, level, six)
}

fn lay(job: &mut Job, level: &str, of: &str, points: &[[f64; 2]], closed: bool) -> Vec<String> {
    let made = ed::walls(job, level, of, points, closed, Top::Height("9 ft"), known()).unwrap();
    job.derive();
    made
}

/// Whether it is read at its outside face, its length, face and net, and its center line's length.
fn read(job: &mut Job, path: &str) -> (bool, f64, f64, f64, f64) {
    let e = job.find(path).unwrap();
    let r = wall_read(&job.world, e).unwrap();
    let center = job.world.get::<Measure>(e).unwrap().0["plan_length"].value.unwrap();
    (r.outside, r.length.value.unwrap(), r.face.value.unwrap(), r.net.value.unwrap(), center)
}

fn figure(job: &mut Job, path: &str, name: &str) -> buildos_world::Derived {
    let e = job.find(path).unwrap();
    job.world.get::<Measure>(e).unwrap().0[name].clone()
}

fn formula(job: &mut Job, path: &str, line: &str) -> String {
    let e = job.find(path).unwrap();
    job.world.get::<buildos_world::Cost>(e).unwrap().lines.iter().find(|l| l.description == line).unwrap().quantity.clone()
}

/// Point 1: 16 ft 3 in, 24 ft 6 in and 16 ft 3 in, either way round.
#[test]
fn three_walls_read_alike_drawn_either_way_round() {
    let mut back = NORTH;
    back.reverse();
    for points in [NORTH, back] {
        let (mut job, level, six) = ground();
        let walls = lay(&mut job, &level, &six, &points, false);
        let got: Vec<_> = walls.iter().map(|w| read(&mut job, w)).collect();
        assert_eq!(got, [(true, 16.25, 146.25, 146.25, 16.0), (true, 24.5, 220.5, 220.5, 24.0), (true, 16.25, 146.25, 146.25, 16.0)], "{points:?}");
        assert!(got.iter().all(|w| w.1 >= w.4), "none is shorter than its center line");
        // Assumed, though every wall is Known, and it says how the side was taken.
        let length = figure(&mut job, &walls[0], "outside_length");
        assert_eq!(length.status, Status::Assumed);
        assert!(length.formula.contains("away from the turn"), "{}", length.formula);
    }
}

/// The walls laid one at a time, each its own way, are the same chain.
#[test]
fn each_wall_drawn_its_own_way_makes_the_same_chain() {
    let (mut job, level, six) = ground();
    let mut walls = Vec::new();
    for line in [[NORTH[1], NORTH[0]], [NORTH[1], NORTH[2]], [NORTH[3], NORTH[2]]] {
        walls.extend(lay(&mut job, &level, &six, &line, false));
    }
    assert_eq!(walls.iter().map(|w| read(&mut job, w).1).collect::<Vec<_>>(), [16.25, 24.5, 16.25]);
}

/// One wall, and a run that does not turn, by the direction drawn as before. A stem on its left takes 6 in out of the inside where
/// that is the left, and nothing out of the outside (point 9; 19.5 before it).
#[test]
fn a_run_that_does_not_turn_goes_by_the_direction_drawn() {
    for (points, inside) in [(vec![[0.0, 0.0], [20.0, 0.0]], 20.0), (vec![[20.0, 0.0], [0.0, 0.0]], 19.5)] {
        let (mut job, level, six) = ground();
        let wall = lay(&mut job, &level, &six, &points, false).remove(0);
        lay(&mut job, &level, &six, &[[10.0, 0.0], [10.0, 5.0]], false);
        assert_eq!(read(&mut job, &wall).1, 20.0);
        assert_eq!(figure(&mut job, &wall, "inside_length").value, Some(inside));
        assert!(figure(&mut job, &wall, "outside_length").formula.contains("by the direction it was drawn"));
    }
    let (mut job, level, six) = ground();
    let walls = lay(&mut job, &level, &six, &[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]], false);
    assert!(figure(&mut job, &walls[1], "outside_length").formula.contains("by the direction it was drawn"));
}

/// A partition from a corner of the open run does not break it: each of the three still looks out.
#[test]
fn a_stem_from_a_corner_does_not_break_the_run() {
    let mut back = NORTH;
    back.reverse();
    for points in [NORTH, back] {
        let (mut job, level, six) = ground();
        let walls = lay(&mut job, &level, &six, &points, false);
        lay(&mut job, &level, &six, &[[0.0, 16.0], [6.0, 10.0]], false);
        for w in &walls {
            let said = figure(&mut job, w, "outside_length").formula;
            assert!(said.contains("away from the turn"), "{said}");
            let r = read(&mut job, w);
            assert!(r.1 >= r.4, "{points:?} {w}: {r:?}");
        }
    }
}

/// A run that turns one way and back: each end wall looks away from its own turn, either way it is drawn.
#[test]
fn a_run_that_turns_both_ways_reads_alike_either_way() {
    let points = [[0.0, 0.0], [10.0, 0.0], [10.0, 12.0], [20.0, 12.0]];
    let mut back = points;
    back.reverse();
    let ends = |points: &[[f64; 2]]| {
        let (mut job, level, six) = ground();
        let mut walls = lay(&mut job, &level, &six, points, false);
        if points[0] != [0.0, 0.0] {
            walls.reverse();
        }
        [0, 2].map(|i| read(&mut job, &walls[i]).1)
    };
    assert_eq!((ends(&points), ends(&back)), ([10.25, 10.25], [10.25, 10.25]));
}

/// The face it was typed by still says which side is out, whatever the turn.
#[test]
fn a_typed_face_stands_over_the_turn() {
    let (mut job, level, six) = ground();
    // Counter-clockwise from the southeast; the walls to the left of the points, by their outside face: the outside is the right.
    let mut points = NORTH;
    points.reverse();
    let by = ed::OnFace { face: ed::Face::Outside, side: Some(ed::Side::Left) };
    let laid = ed::walls_laid(&mut job, &level, &six, &points, false, Some(by), Top::Height("9 ft"), known()).unwrap();
    job.derive();
    assert_eq!(laid.iter().map(|w| read(&mut job, &w.path).1).collect::<Vec<_>>(), [16.0, 24.0, 16.0]);
    assert!(figure(&mut job, &laid[0].path, "outside_length").formula.contains("by the face it was typed by"));
}

/// Point 2: what the command line says of a wall laid, the outside first.
#[test]
fn a_wall_laid_says_both_lengths_where_they_differ() {
    let (mut job, level, six) = ground();
    let laid = ed::walls_laid(&mut job, &level, &six, &NORTH, false, None, Top::Height("9 ft"), known()).unwrap();
    assert_eq!(laid.iter().map(|w| w.said()).collect::<Vec<_>>(), ["wall 1: 16 ft 3 in on its outside face, 16 ft on its center line", "wall 2: 24 ft 6 in on its outside face, 24 ft on its center line", "wall 3: 16 ft 3 in on its outside face, 16 ft on its center line"]);
    let (mut job, level, six) = ground();
    let laid = ed::walls_laid(&mut job, &level, &six, &NORTH[..2], false, None, Top::Height("9 ft"), known()).unwrap();
    assert_eq!(laid[0].said(), "wall 1: 16 ft on its center line");
}

/// Point 3: a door's wall of 24 ft outside, 195 SF net; $804.00 over it is $4.12 (over the center line's 190.50 it read $4.22).
#[test]
fn the_all_in_rate_divides_by_the_net_the_wall_is_read_by() {
    let mut job = file::load(BEFORE).unwrap().0;
    let wall = "wall-0005";
    for line in ["Siding", "Forms"] {
        let _ = job.remove_line(wall, line);
    }
    let have: Vec<String> = { let e = job.find(wall).unwrap(); job.world.get::<buildos_world::Cost>(e).map(|c| c.lines.iter().map(|l| l.description.clone()).collect()).unwrap_or_default() };
    for line in have {
        job.remove_line(wall, &line).unwrap();
    }
    job.add_line(wall, "Whole wall", "1", Some(Class::Subcontract), false).unwrap();
    job.set_on_line(wall, "unit_cost", Some("Whole wall"), Some("804"), Status::Known, "made-up price").unwrap();
    job.derive();
    let priced = buildos_world::view::pricing(&mut job);
    let rate = priced.elements.iter().find(|e| e.path == wall).unwrap().detail_rate.clone().unwrap();
    assert!((rate.value.unwrap() - 804.0 / 195.0).abs() < 1e-4, "{rate:?}");
    assert_eq!(rate.formula, "detail ÷ outside_net_area");
    // A partition's still divides by its one face, 135 SF.
    job.add_line("wall-0009", "Whole wall", "1", Some(Class::Subcontract), false).unwrap();
    job.set_on_line("wall-0009", "unit_cost", Some("Whole wall"), Some("270"), Status::Known, "made-up price").unwrap();
    job.derive();
    let priced = buildos_world::view::pricing(&mut job);
    let rate = priced.elements.iter().find(|e| e.path == "wall-0009").unwrap().detail_rate.clone().unwrap();
    assert_eq!((rate.value, rate.formula.as_str()), (Some(2.0), "detail ÷ net_area"));
}

/// Point 4: a line typed on an outside wall names its outside figures; on a partition, what was typed.
#[test]
fn a_new_line_on_an_outside_wall_names_the_outside_figures() {
    let mut job = file::load(BEFORE).unwrap().0;
    for (path, typed, held, quantity) in [
        ("wall-0005", "net_area", "outside_net_area", 195.0),
        ("wall-0005", "2 * face_area", "2 * outside_area", 432.0),
        ("wall-0005", "plan length * 1.5", "outside_length * 1.5", 36.0),
        ("wall-0009", "net_area", "net_area", 135.0),
    ] {
        job.add_line(path, "New", typed, Some(Class::Material), false).unwrap();
        job.derive();
        assert_eq!(formula(&mut job, path, "New"), held);
        let e = job.find(path).unwrap();
        assert_eq!(job.world.get::<buildos_world::LineQuantities>(e).unwrap().0["New"].quantity.value, Some(quantity));
        job.remove_line(path, "New").unwrap();
    }
}

/// Point 4: a saved job's lines do not move: opened, worked and saved, each line of the kept job names what it named.
#[test]
fn a_saved_jobs_lines_are_not_moved() {
    let (mut job, report) = file::load(BEFORE).unwrap();
    assert!(report.stale.is_empty(), "{:?}", report.stale);
    let lines = |job: &mut Job| { let e = job.find("wall-0005").unwrap(); (job.world.get::<buildos_world::Cost>(e).unwrap().lines.iter().map(|l| l.quantity.clone()).collect::<Vec<_>>(), job.world.get::<buildos_world::LineQuantities>(e).unwrap().0.values().map(|q| q.quantity.value).collect::<Vec<_>>()) };
    let was = lines(&mut job);
    assert!(was.0.iter().any(|q| q.contains("net_area") && !q.contains("outside")), "{was:?}");
    job.derive();
    assert_eq!(lines(&mut job), was);
    assert_eq!(file::save(&mut job).trim_end(), BEFORE.trim_end());
}

/// Point 5: an overhang typed on the drawn roof, 1 ft to 1 ft 6 in at 6:12: its eave line goes out 6 in on each side, its edge drops
/// 3 in, and its plane stays where it is at the walls.
#[test]
fn an_overhang_typed_on_a_drawn_roof_moves_its_eave_line() {
    let mut job = file::load(BEFORE).unwrap().0;
    let foot = |job: &mut Job| { let e = job.find("roof-0014").unwrap(); job.world.get::<Footprint>(e).unwrap().clone() };
    let was = foot(&mut job);
    let off = buildos_world::building::eaves_off(&mut job)[0].said();
    ed::measure(&mut job, "roof-0014", "overhang", ed::Reading::Length("1 ft 6 in"), None, "made-up tape").unwrap();
    job.derive();
    let now = foot(&mut job);
    let span = |f: &Footprint, k: usize| { let p = f.points.value.clone().unwrap(); p.iter().map(|q| q[k]).fold(f64::MIN, f64::max) - p.iter().map(|q| q[k]).fold(f64::MAX, f64::min) };
    assert!((span(&now, 0) - span(&was, 0) - 1.0).abs() < 1e-6 && (span(&now, 1) - span(&was, 1) - 1.0).abs() < 1e-6, "{:?}", now.points.value);
    assert_eq!((was.eave_height.feet(), now.eave_height.feet()), (Some(9.0), Some(8.75)));
    assert_eq!(overhang_of(&now).and_then(|v| v.feet()), Some(1.5));
    assert_eq!(buildos_world::building::eaves_off(&mut job)[0].said(), off, "it stands as it did at the walls");
}

/// Point 9: a wall that another butts from outside reads no shorter for it, and a partition against its inside takes 6 in there only.
#[test]
fn a_wall_butted_from_outside_reads_no_shorter() {
    let ring = [[0.0, 0.0], [24.0, 0.0], [24.0, 15.5], [0.0, 15.5]];
    let (mut job, level, six) = ground();
    let east = lay(&mut job, &level, &six, &ring, true).remove(1);
    assert_eq!(read(&mut job, &east), (true, 16.0, 144.0, 144.0, 15.5));
    let inside = |job: &mut Job| figure(job, &east, "inside_length").value.unwrap();
    assert_eq!(inside(&mut job), 15.0);
    // A 6 ft stub against its outside face: 16 LF, 144 SF still, and its inside is as it was.
    lay(&mut job, &level, &six, &[[24.0, 8.0], [30.0, 8.0]], false);
    assert_eq!(read(&mut job, &east), (true, 16.0, 144.0, 144.0, 15.5));
    assert_eq!(inside(&mut job), 15.0);
    // A partition against its inside face: 6 in out of the inside, none out of the outside.
    lay(&mut job, &level, &six, &[[24.0, 5.0], [0.0, 5.0]], false);
    assert_eq!(read(&mut job, &east), (true, 16.0, 144.0, 144.0, 15.5));
    assert_eq!(inside(&mut job), 14.5);
}

/// Point 9, where a garage stands against part of the wall: that part is indoors, and what is out of doors is one run up to the garage's wall.
#[test]
fn the_part_a_garage_stands_against_is_not_out_of_doors() {
    let (mut job, level, six) = ground();
    let east = lay(&mut job, &level, &six, &[[0.0, 0.0], [24.0, 0.0], [24.0, 30.0], [0.0, 30.0]], true).remove(1);
    lay(&mut job, &level, &six, &[[24.0, 20.0], [36.0, 20.0], [36.0, 5.0], [24.0, 5.0]], false);
    // 30.5 ft of face; the garage's walls, 5 ft and 20 ft up, 6 in thick: 5 ft below the first (-3 in to 4 ft 9 in) and 10 ft above.
    assert_eq!(figure(&mut job, &east, "outside_length").value, Some(15.0));
    lay(&mut job, &level, &six, &[[24.0, 25.0], [28.0, 25.0]], false);
    assert_eq!(figure(&mut job, &east, "outside_length").value, Some(15.0));
}

/// Call 521, ruling 2: concrete, forms and bars go by the wall's center line; the siding beside them by its outside face. The south
/// wall is 24 ft at its outside face and 23.5 on its center line, 9 ft tall, its door 21 SF.
#[test]
fn division_3_goes_by_the_center_line() {
    let three = buildos_world::Division::Concrete;
    let mut job = file::load(BEFORE).unwrap().0;
    let add = |job: &mut Job, what: &str, by: &str| job.add_line("wall-0005", what, by, Some(Class::Material), false).unwrap();
    let quantity = |job: &mut Job, what: &str| {
        job.derive();
        let e = job.find("wall-0005").unwrap();
        (formula(job, "wall-0005", what), job.world.get::<buildos_world::LineQuantities>(e).unwrap().0[what].quantity.value)
    };
    // Typed, then put in Division 3, as the command line and the window do: back as it was typed.
    add(&mut job, "Wall forms", "2 * face_area");
    assert_eq!(quantity(&mut job, "Wall forms"), ("2 * outside_area".into(), Some(432.0)));
    job.set_division("wall-0005", Some("Wall forms"), three).unwrap();
    assert_eq!(quantity(&mut job, "Wall forms"), ("2 * face_area".into(), Some(423.0)));
    // Retyped there it is as typed; a line of another division still goes to the outside.
    job.set_on_line("wall-0005", "quantity", Some("Wall forms"), Some("net_area"), Status::Known, "made-up").unwrap();
    assert_eq!(quantity(&mut job, "Wall forms"), ("net_area".into(), Some(190.5)));
    add(&mut job, "Wrap", "net_area");
    job.set_division("wall-0005", Some("Wrap"), buildos_world::Division::ThermalAndMoistureProtection).unwrap();
    assert_eq!(quantity(&mut job, "Wrap"), ("outside_net_area".into(), Some(195.0)));
    // One a person typed by its outside figures is theirs, in Division 3 or out of it.
    add(&mut job, "Ledge", "outside_net_area");
    job.set_division("wall-0005", Some("Ledge"), three).unwrap();
    assert_eq!(quantity(&mut job, "Ledge"), ("outside_net_area".into(), Some(195.0)));
    // A line of a saved job is not moved by the division it is put in.
    add(&mut job, "Kept", "net_area");
    let mut again = file::load(&file::save(&mut job)).unwrap().0;
    again.set_division("wall-0005", Some("Kept"), three).unwrap();
    assert_eq!(quantity(&mut again, "Kept"), ("outside_net_area".into(), Some(195.0)));
}

/// The same of an assembly: on an outside wall its concrete, forms and bars name the center line, the rest the outside face.
#[test]
fn an_assemblys_concrete_goes_by_the_center_line() {
    let (mut job, level, six) = ground();
    let library = buildos_world::building::shape::csv_rows(include_str!("../../../library/sixteen-divisions.csv"));
    buildos_world::tables::assemblies_in(&mut job, &library, None).unwrap();
    let south = lay(&mut job, &level, &six, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true).remove(0);
    job.apply(&south, "Foundation wall, poured concrete", "the starter library").unwrap();
    let e = job.find(&south).unwrap();
    let lines = job.world.get::<buildos_world::Cost>(e).unwrap().lines.clone();
    let of = |three: bool| lines.iter().filter(|l| (l.division == Some(buildos_world::Division::Concrete)) == three).map(|l| l.quantity.clone()).collect::<Vec<_>>();
    assert!(of(true).len() >= 4 && of(true).iter().all(|q| !q.contains("outside")), "{:?}", of(true));
    assert!(of(false).iter().any(|q| q.contains("outside_length")), "{:?}", of(false));
}
