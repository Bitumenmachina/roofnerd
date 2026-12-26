//! Contract 496T: what a tee's leaving did is told from one place, by lines and by an allowance; and a run given another size.
//! The figures are by hand in demos/teeoff.md. Everything is made up.

use buildos_world::value::Status;
use buildos_world::{editing as ed, file, view, Class, Job, Kind, Node, Placed};

const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

/// 54 LF of duct at $10.00/LF, $540.00, by a line or by an allowance, cut at 12 ft by a tee: the run and the tee.
fn cut(allowance: bool, wide: &str, deep: Option<&str>) -> (Job, String, String) {
    let mut job = Job::new("A tee taken off (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", HOW).unwrap();
    let of = ed::segment_type(&mut job, "the duct", Kind::Duct, wide, deep, HOW).unwrap();
    let run = ed::runs(&mut job, &level, Kind::Duct, &of, &[[0.0, 5.0], [54.0, 5.0]], "8 ft", None, HOW).unwrap().remove(0);
    if allowance {
        job.set(&run, "allowance", Some("10"), Status::Known, "made-up").unwrap();
    } else {
        job.add_line(&run, "Duct", "true_length", Some(Class::Material), false).unwrap();
        job.set_on_line(&run, "unit_cost", Some("Duct"), Some("10"), Status::Known, "made-up").unwrap();
    }
    ed::runs(&mut job, &level, Kind::Duct, &of, &[[12.0, 5.0], [12.0, 14.0]], "8 ft", None, HOW).unwrap();
    ed::fit_all(&mut job, None, HOW).unwrap();
    let tee = {
        let mut q = job.world.query::<(&Node, &Kind)>();
        q.iter(&job.world).find(|(_, k)| **k == Kind::Fitting).map(|(n, _)| n.path.clone()).unwrap()
    };
    job.derive();
    (job, run, tee)
}

fn cost(job: &mut Job) -> Option<f64> {
    view::estimate(job).job_cost.value
}

#[test]
fn a_tee_that_goes_takes_no_money_by_a_line_or_by_an_allowance() {
    for allowance in [false, true] {
        let (mut job, run, tee) = cut(allowance, "6 in", None);
        assert_eq!(cost(&mut job), Some(540.0));
        let mut before = view::estimate(&mut job);
        let out = ed::take_out(&mut job, &tee, &mut before).unwrap();
        assert_eq!((out.went.as_slice(), out.gone.len(), out.left), ([tee.clone()].as_slice(), 2, false));
        assert!(out.gone[1] != run && out.said[0].contains("are one run again"), "{:?}", out.said);
        assert_eq!(view::went_with_said(&before, &mut job), None, "allowance: {allowance}");
        assert_eq!(view::went_and_moved_said(&before, &mut job), None, "allowance: {allowance}");
        assert_eq!(cost(&mut job), Some(540.0));
    }
}

/// The run itself deleted takes its $120.00 with it, either way.
#[test]
fn a_piece_that_goes_takes_its_own_money() {
    for allowance in [false, true] {
        let (mut job, run, _) = cut(allowance, "6 in", None);
        let mut before = view::estimate(&mut job);
        ed::take_out(&mut job, &run, &mut before).unwrap();
        let said = view::went_with_said(&before, &mut job).unwrap();
        assert!(said.contains("$120.00 is out of the job cost"), "{said}");
        assert_eq!(cost(&mut job), Some(420.0));
    }
}

/// 16 x 8 in made 16 x 10 in: as wide as the tee was made for and higher. Made 16 x 8 in again, it fits.
#[test]
fn a_tee_does_not_fit_a_duct_of_another_height() {
    let (mut job, run, _) = cut(false, "16 in", Some("8 in"));
    let done = ed::run_size(&mut job, &run, "16 x 10 in", HOW).unwrap();
    assert!(done.misfit && done.said[0].contains("size is 16 in × 10 in, Known (it was 16 in × 8 in, Known: made-up plan)"), "{:?}", done.said);
    assert!(done.said[1].ends_with("tee is on it, and keeps the size it was made: check it"), "{:?}", done.said);
    assert!(!ed::run_size(&mut job, &run, "16\" X 8\"", HOW).unwrap().misfit);
}

/// The other piece keeps its size, and so does the tee; a duct with no tee on it says nothing of one.
#[test]
fn only_the_run_asked_for_changes() {
    let (mut job, run, tee) = cut(false, "6 in", None);
    let size = |job: &Job, p: &str| ed::run_size_now(job, p).map(|s| (s.0, s.1));
    let others: Vec<String> = {
        let mut q = job.world.query::<(&Node, &Kind)>();
        q.iter(&job.world).filter(|(n, k)| **k == Kind::Duct && n.path != run).map(|(n, _)| n.path.clone()).collect()
    };
    let e = job.find(&tee).unwrap();
    let made = job.world.get::<Placed>(e).cloned();
    assert!(ed::run_size(&mut job, &run, "0.5 ft", ed::Entered { status: Status::Assumed, source: "a guess" }).is_ok_and(|d| !d.misfit), "6 in, said in feet, fits");
    let done = ed::run_size(&mut job, &run, "10 in", ed::Entered { status: Status::Assumed, source: "a guess" }).unwrap();
    assert!(done.misfit);
    assert_eq!(size(&job, &run), Some(("10 in round".to_string(), Status::Assumed)));
    assert_eq!(others.len(), 2);
    for other in &others {
        assert_eq!(size(&job, other), Some(("6 in round".to_string(), Status::Known)));
    }
    let e = job.find(&tee).unwrap();
    assert_eq!(job.world.get::<Placed>(e).cloned(), made);
    assert_eq!(size(&job, &tee), None, "a tee is no run");
}

/// What is no size changes nothing.
#[test]
fn what_is_no_size_is_refused_and_the_job_is_as_it_was() {
    let (mut job, run, _) = cut(false, "6 in", None);
    let was = file::save(&mut job);
    for (typed, why) in [("8", "has no unit"), ("16 x 8", "has no unit"), ("0 in", "more than nothing"), ("16 x 0 in", "more than nothing"), ("-8 in", "more than nothing"), ("16 x 8 x 4 in", "width by its height"), ("16 x 8 in round", "its diameter"), ("", ""), ("x", ""), ("big", "")] {
        let refused = ed::run_size(&mut job, &run, typed, HOW).err().unwrap_or_else(|| panic!("{typed:?} was taken"));
        assert!(refused.contains(why), "{typed:?}: {refused}");
        assert!(file::save(&mut job) == was, "{typed:?} changed the job");
    }
}
