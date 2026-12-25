//! Call 462 part E: a run across the joists, a thing in a door's way, "set against" no question. The figures are worked by
//! hand in `demos/joists.md`, which is the command line's own check; here is what it does not reach.

use buildos_world::building::clash::{clashes, Bored, Clashes};
use buildos_world::editing as ed;
use buildos_world::value::Status;
use buildos_world::*;

fn known() -> ed::Entered<'static> {
    ed::Entered { status: Status::Known, source: "made-up plan" }
}

/// A 20 ft wall 6 in thick, a 3 ft by 7 ft door at 5 ft, a vanity 3 ft by 1.75 ft by 2.8 ft at a place: the wall, the door, the vanity.
fn door_and_vanity(at: [f64; 2], how: ed::Entered) -> (Job, String, String, String) {
    let mut job = Job::new("A door (not a real job)", "test", "2026-12-25");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let wt = ed::wall_type(&mut job, "w6", "6 in", known()).unwrap();
    let dt = ed::opening_type(&mut job, "door", Kind::Door, "3 ft", "7 ft", known()).unwrap();
    let wall = ed::walls(&mut job, &level, &wt, &[[0.0, 0.0], [20.0, 0.0]], false, ed::Top::Height("9 ft"), known()).unwrap().remove(0);
    let door = ed::opening(&mut job, &wall, Kind::Door, &dt, ed::OnWall::Offset("5 ft"), "0 ft", known()).unwrap();
    let vanity = ed::place(&mut job, &level, Kind::Furnishing, "Vanity", at, "0 ft", Some([3.0, 1.75, 2.8]), None, how).unwrap();
    (job, wall, door, vanity)
}

fn ways(job: &mut Job) -> Clashes {
    clashes(job, None).unwrap()
}

/// Square in front of the door: in its way, and in no one's space. Known throughout, a finding; the vanity Assumed, a question.
#[test]
fn a_vanity_before_a_door_is_in_its_way_and_as_sure_as_the_two() {
    let (mut job, _, door, vanity) = door_and_vanity([5.0, 1.2], known());
    let found = ways(&mut job);
    let way = found.in_a_door_way();
    assert_eq!(way.len(), 1);
    assert_eq!((way[0].a.as_str(), way[0].b.as_str(), way[0].status), (vanity.as_str(), door.as_str(), Status::Known));
    let how = way[0].door_way.as_ref().unwrap();
    // 1.2 - 0.875 - 0.25 = 0.075 ft off the face; 3 ft of 3 ft.
    assert!((how.off.unwrap() - 0.075).abs() < 1.0e-9 && (how.across - 3.0).abs() < 1.0e-9 && (how.width - 3.0).abs() < 1.0e-9, "{how:?}");
    assert!(found.in_the_same_space().is_empty() && found.set_against().is_empty());
    let (mut job, ..) = door_and_vanity([5.0, 1.2], ed::Entered { status: Status::Assumed, source: "traced" });
    assert_eq!(ways(&mut job).in_a_door_way()[0].status, Status::Assumed);
}

/// Turned a quarter turn at (7.2, 2): 1.75 ft along the wall, 6.325 to 8.075, so 0.175 ft of the opening. Not turned at (8.1, 2) it is
/// 6.6 to 9.6, beside it.
#[test]
fn a_turned_vanity_is_measured_as_it_stands() {
    let (mut job, _, _, vanity) = door_and_vanity([7.2, 2.0], known());
    ed::turn(&mut job, &vanity, 90.0, known()).unwrap();
    let found = ways(&mut job);
    let way = found.in_a_door_way();
    assert!((way[0].door_way.as_ref().unwrap().across - 0.175).abs() < 1.0e-9, "{way:?}");
    let (mut job, ..) = door_and_vanity([8.1, 2.0], known());
    assert!(ways(&mut job).in_a_door_way().is_empty());
}

/// What comes down is in no one's way: the vanity, or the door.
#[test]
fn what_comes_down_is_in_no_doors_way() {
    for which in [0, 1, 2] {
        let (mut job, wall, door, vanity) = door_and_vanity([5.0, 1.2], known());
        let gone = [wall, door, vanity][which].clone();
        ed::mark(&mut job, &[gone], WorkStatus::Demolish, ed::ItsLines::Ask, known()).unwrap();
        assert!(ways(&mut job).in_a_door_way().is_empty(), "{which}");
    }
}

/// Moved there in a try, it does not fit, and is said to be in the door's way.
#[test]
fn a_try_into_a_doorway_does_not_fit() {
    let (mut job, _, _, vanity) = door_and_vanity([12.0, 1.2], known());
    let tried = ed::try_change(&mut job, &ed::Change::Move { path: vanity, east: -7.0, north: 0.0, alone: false }, known());
    assert!(!tried.fits() && tried.same_space.is_empty());
    let said = tried.said().join("\n");
    assert!(said.contains("in the way of 1 door") && said.contains("in front of it, 0.9 in off the wall") && !said.contains("it fits"), "{said}");
}

/// Set against the wall and Assumed: on the clash list as set against, and no question.
#[test]
fn set_against_is_no_question() {
    let (mut job, wall, _, vanity) = door_and_vanity([12.0, 1.1], ed::Entered { status: Status::Assumed, source: "traced" });
    assert_eq!(ways(&mut job).set_against().len(), 1);
    let list = vif::vif(&mut job);
    assert!(list.questions.iter().all(|q| q.clash.is_none()), "{:?}", list.questions);
    assert!(list.questions.iter().any(|q| q.path == vanity) && !list.questions.iter().any(|q| q.path == wall));
}

/// A drain falling from 8 ft 6 in to 7 ft over 20 ft across the joists comes out of the floor's bottom (8 ft 2 in): its middle is there at
/// 20 x 4 / 18 = 4.44 ft of the 20, and the pipe, 3 in round, leaves the joists (bottom 8 ft 2 3/4 in, 8.2292) where its middle is at
/// 8.1042: 20 x 0.3958 / 1.5 = 5.28 ft, 2 + 5.28 = 7.28 ft east, 87.3 in. Joists at 32.75, 48.75, 64.75, 80.75: 4, and a hole in the floor.
#[test]
fn a_drain_that_falls_out_of_the_floor_is_a_hole_in_it_and_in_each_joist_it_met() {
    let mut job = Job::new("A drain (not a real job)", "test", "2026-12-25");
    let ground = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let upper = ed::storey(&mut job, "upper", "9 ft", "8 ft", known()).unwrap();
    let ft = ed::floor_type(&mut job, "framed 10 in", "10 in", known()).unwrap();
    let pt = ed::segment_type(&mut job, "3 in", Kind::Pipe, "3 in", None, known()).unwrap();
    let floor = ed::floor(&mut job, &upper, &ft, ed::FloorBy::Points(&[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]]), known()).unwrap().path;
    job.add_line(&floor, "Floor joists, 2x10 at 16 in", "joists", Some(Class::Material), false).unwrap();
    job.set_on_line(&floor, "joists_span", None, Some("the short way"), Status::Known, "made-up framing sheet").unwrap();
    let run = ed::runs(&mut job, &ground, Kind::Pipe, &pt, &[[2.0, 12.0], [22.0, 12.0]], "8 ft 6 in", None, known()).unwrap().remove(0);
    let e = job.find(&run).unwrap();
    let mut s = job.world.get::<Segment>(e).unwrap().clone();
    s.end_offset = Some(Val { value: Some(units::Len::One(7.0)), ..s.offset.clone() });
    s.offset = Val { value: Some(units::Len::One(8.5)), unit: "ft".into(), ..s.offset.clone() };
    if let Some(end) = s.end_offset.as_mut() {
        end.unit = "ft".into();
    }
    job.world.entity_mut(e).insert(s);
    let found = ways(&mut job);
    assert_eq!((found.holes.len(), found.laid_in().len(), found.holes_to_cut()), (1, 0, 5), "{found:#?}");
    let joists = found.holes[0].joists.as_ref().unwrap();
    assert!(found.holes[0].comes_out && joists.count() == 4 && matches!(joists.bored, Bored::Notch(_)), "{joists:?}");
}
