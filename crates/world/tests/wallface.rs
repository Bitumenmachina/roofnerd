//! Walls laid by the face their points are on (contract 452C3, call 460 point 6). The figures are worked by hand in
//! `demos/wallface.md`. A made-up house.

use buildos_world::editing as ed;
use buildos_world::file::save;
use buildos_world::value::Status;
use buildos_world::*;

const KNOWN: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };
const GUESS: ed::Entered = ed::Entered { status: Status::Assumed, source: "a guess" };
const PLAN: [[f64; 2]; 4] = [[0.0, 0.0], [40.0, 0.0], [40.0, 28.0], [0.0, 28.0]];

fn job() -> (Job, String, String) {
    let mut job = Job::new("Walls by a face (not a real job)", "test", "2026-12-25");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", KNOWN).unwrap();
    let six = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    (job, level, six)
}

fn lay(job: &mut Job, level: &str, wall: &str, points: &[[f64; 2]], closed: bool, by: Option<(ed::Face, Option<ed::Side>)>) -> Result<Vec<ed::LaidWall>, String> {
    ed::walls_laid(job, level, wall, points, closed, by.map(|(face, side)| ed::OnFace { face, side }), ed::Top::Height("9 ft"), KNOWN)
}

fn wall_of(job: &mut Job, path: &str) -> Wall {
    let e = job.find(path).unwrap();
    job.world.get::<Wall>(e).unwrap().clone()
}

fn near(got: [[f64; 2]; 2], hand: [[f64; 2]; 2]) {
    assert!(got.iter().flatten().zip(hand.iter().flatten()).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?}, by hand {hand:?}");
}

#[test]
fn a_closed_run_by_its_outside_or_its_inside_whichever_way_it_was_typed() {
    let clockwise: Vec<[f64; 2]> = PLAN.iter().rev().copied().collect();
    for (points, face, first) in [
        (PLAN.to_vec(), ed::Face::Outside, [[0.25, 0.25], [39.75, 0.25]]),
        (PLAN.to_vec(), ed::Face::Inside, [[-0.25, -0.25], [40.25, -0.25]]),
        (clockwise.clone(), ed::Face::Outside, [[0.25, 27.75], [39.75, 27.75]]),
        (clockwise, ed::Face::Inside, [[-0.25, 28.25], [40.25, 28.25]]),
    ] {
        let (mut job, level, six) = job();
        let laid = lay(&mut job, &level, &six, &points, true, Some((face, None))).unwrap();
        assert_eq!(laid.len(), 4);
        let wall = wall_of(&mut job, &laid[0].path);
        near(wall.line.value.unwrap(), first);
        // The last wall ends where the first starts.
        assert_eq!(wall_of(&mut job, &laid[3].path).line.value.unwrap()[1], wall.line.value.unwrap()[0]);
        assert_eq!(laid[0].on_face.map(|(f, _)| f), Some(face));
        assert!((laid[0].on_face.unwrap().1 - 40.0).abs() < 1e-9, "{:?}", laid[0]);
        // Only the line rests on the face: the wall's height is as it was said.
        assert_eq!(wall.line.source, format!("made-up plan; points on its {} face", face.said()));
        assert_eq!((wall.line.status, wall.height.unwrap().source.as_str()), (Status::Known, "made-up plan"));
    }
}

#[test]
fn a_face_is_the_same_laying_as_the_line_carried_out() {
    // A run with a corner at 45 degrees: each corner is where the two walls' center lines meet.
    let points = [[0.0, 0.0], [12.0, 0.0], [20.0, 8.0], [20.0, 20.0], [0.0, 20.0]];
    let (mut job, level, six) = job();
    let laid = lay(&mut job, &level, &six, &points, true, Some((ed::Face::Outside, None))).unwrap();
    let centers = ed::carry::carried_out(&points, 0.25, true, true);
    for (i, w) in laid.iter().enumerate() {
        near(wall_of(&mut job, &w.path).line.value.unwrap(), [centers[i], centers[(i + 1) % 5]]);
    }
}

#[test]
fn with_no_face_said_the_walls_are_what_they_were() {
    let (mut a, level, six) = job();
    let (mut b, _, _) = job();
    ed::walls(&mut a, &level, &six, &PLAN, true, ed::Top::Height("9 ft"), KNOWN).unwrap();
    let laid = lay(&mut b, &level, &six, &PLAN, true, None).unwrap();
    assert_eq!(save(&mut a), save(&mut b));
    assert_eq!(laid[0].said(), "wall 1: 40 ft 6 in on its outside face, 40 ft on its center line");
    assert_eq!(wall_of(&mut b, &laid[0].path).line.source, "made-up plan");
}

#[test]
fn an_open_run_needs_its_side_and_is_refused_without() {
    let (mut job, level, six) = job();
    let before = save(&mut job);
    let line = [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0]];
    let why = lay(&mut job, &level, &six, &line, false, Some((ed::Face::Inside, None))).unwrap_err();
    assert!(why.contains("--side left or --side right") && !why.contains('\n'), "{why}");
    assert_eq!(save(&mut job), before);
    let laid = lay(&mut job, &level, &six, &line, false, Some((ed::Face::Inside, Some(ed::Side::Right)))).unwrap();
    near(wall_of(&mut job, &laid[1].path).line.value.unwrap(), [[20.25, -0.25], [20.25, 10.0]]);
    assert_eq!(laid[1].said(), "wall 2: 10 ft 6 in on its outside face, 10 ft on its inside face, 10 ft 3 in on its center line");
}

#[test]
fn a_line_laid_from_a_face_is_no_surer_than_the_walls_thickness() {
    let (mut job, level, _) = job();
    let guessed = ed::wall_type(&mut job, "wall 8 in", "8 in", GUESS).unwrap();
    let laid = lay(&mut job, &level, &guessed, &PLAN, true, Some((ed::Face::Outside, None))).unwrap();
    let line = wall_of(&mut job, &laid[0].path).line;
    assert_eq!((line.status, line.source.as_str()), (Status::Assumed, "made-up plan; points on its outside face, its thickness Assumed"));
}

#[test]
fn a_run_with_no_outside_or_too_tight_for_its_walls_is_refused_whole() {
    let (mut job, level, six) = job();
    let before = save(&mut job);
    let bump = [[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.2, 10.0], [10.2, 11.0], [10.0, 11.0], [10.0, 10.0], [0.0, 10.0]];
    for (points, words) in [
        (vec![[0.0, 0.0], [20.0, 20.0], [20.0, 0.0], [0.0, 20.0]], "crosses itself"),
        (vec![[0.0, 0.0], [20.0, 0.0]], "at least 3 corners"),
        (vec![[0.0, 0.0], [20.0, 0.0], [10.0, 0.0]], "encloses nothing"),
        (vec![[0.0, 0.0], [20.0, 0.0], [20.0, 0.0], [0.0, 10.0]], "typed twice"),
        // About 5.7 degrees between the first two walls.
        (vec![[0.0, 0.0], [20.0, 0.0], [0.0, 2.0]], "too sharp"),
        (bump.to_vec(), "too short for a wall 6 in thick"),
    ] {
        let why = lay(&mut job, &level, &six, &points, true, Some((ed::Face::Outside, None))).unwrap_err();
        assert!(why.contains(words), "{points:?}: {why}");
        assert_eq!(save(&mut job), before);
    }
}

#[test]
fn a_name_the_job_has_is_refused_with_what_has_it() {
    let (mut job, _, six) = job();
    let why = ed::floor_type(&mut job, "wall 6 in", "4 in", KNOWN).unwrap_err();
    assert!(why.contains("there is already something called \"wall 6 in\" in the job") && why.ends_with(&format!("\"wall 6 in\" is the job's wall type ({six}): rename one of them")), "{why}");
}
