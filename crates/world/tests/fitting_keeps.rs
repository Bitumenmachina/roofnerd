//! Call 472 point 7: a fitting set on a run changes nothing known of its line. The command line's own check is
//! `demos/fittingkeeps.md`; here is what it does not reach, a run that falls, and a `split` by hand, which is
//! still no surer than whoever cut.

use buildos_world::building::Segment;
use buildos_world::editing as ed;
use buildos_world::units::Len;
use buildos_world::value::{Status, Val};
use buildos_world::*;

fn known() -> ed::Entered<'static> {
    ed::Entered { status: Status::Known, source: "made-up plan" }
}

fn eye() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "made-up eye" }
}

fn segment(job: &mut Job, path: &str) -> Segment {
    let e = job.find(path).unwrap();
    job.world.get::<Segment>(e).unwrap().clone()
}

/// A 20 ft duct from 8 ft up to 9 ft up, and a branch drawn to its middle at 8 ft 6 in: the job, the level, the duct.
fn falling() -> (Job, String, String) {
    let mut job = Job::new("A falling duct (not a real job)", "test", "2026-12-25");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let dt = ed::segment_type(&mut job, "6 in round", Kind::Duct, "6 in", None, known()).unwrap();
    let run = ed::runs(&mut job, &level, Kind::Duct, &dt, &[[0.0, 0.0], [20.0, 0.0]], "8 ft", None, known()).unwrap().remove(0);
    let e = job.find(&run).unwrap();
    let mut s = segment(&mut job, &run);
    s.end_offset = Some(Val { value: Some(Len::One(9.0)), unit: "ft".into(), status: Status::Known, source: "made-up plan".into() });
    job.world.entity_mut(e).insert(s);
    ed::runs(&mut job, &level, Kind::Duct, &dt, &[[10.0, 0.0], [10.0, 5.0]], "8 ft 6 in", None, known()).unwrap();
    (job, level, run)
}

#[test]
fn a_tee_on_a_run_that_falls_leaves_its_line_and_its_heights_as_sure_as_they_were() {
    let (mut job, level, run) = falling();
    let was = segment(&mut job, &run);
    let made = ed::fitting(&mut job, &level, [10.0, 0.0], None, None, eye()).unwrap();
    let (first, second) = (segment(&mut job, &run), segment(&mut job, &made.cut[0].1));
    for piece in [&first, &second] {
        assert_eq!((piece.line.status, piece.line.source.as_str()), (was.line.status, was.line.source.as_str()));
        assert_eq!(piece.type_name, was.type_name);
    }
    assert_eq!(first.offset, was.offset);
    assert_eq!(second.end_offset, was.end_offset);
    // Half way along, so half way up: 8 ft 6 in, worked from two Known heights.
    let at_cut = first.end_offset.clone().unwrap();
    assert_eq!((at_cut.feet(), at_cut.status), (Some(8.5), Status::Known), "{at_cut:?}");
    assert_eq!(second.offset, at_cut);
    // The tee is the thing that is Assumed.
    let e = job.find(&made.path).unwrap();
    let tee = job.world.get::<buildos_world::building::Placed>(e).unwrap();
    assert_eq!((tee.at.status, tee.offset.status, tee.what.status), (Status::Assumed, Status::Assumed, Status::Assumed));
}

#[test]
fn a_cut_by_hand_is_still_no_surer_than_whoever_cut() {
    let (mut job, _, run) = falling();
    let second = ed::split(&mut job, &run, [6.0, 0.0], eye()).unwrap();
    for path in [&run, &second] {
        let line = segment(&mut job, path).line;
        assert_eq!((line.status, line.source.as_str()), (Status::Assumed, "made-up plan; cut (made-up eye)"));
    }
}
