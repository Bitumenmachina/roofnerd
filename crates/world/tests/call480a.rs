//! Call 480: an allowance never puts a wrong figure in a price unsaid. The jobs here are smaller than
//! `demos/allowsaid.md`'s, which has the command line's figures by hand; every name and price is made up.

use buildos_world::editing as ed;
use buildos_world::editing::{Entered, ItsLines, Top};
use buildos_world::export::{self, values};
use buildos_world::value::Status;
use buildos_world::*;

const MADE_UP: Entered = Entered { status: Status::Known, source: "made-up" };

fn val<T>(value: T, unit: &str) -> Val<T> {
    Val { value: Some(value), unit: unit.into(), status: Status::Known, source: "made-up".into() }
}

/// Wall 1, 20 ft by 9 ft, 180 SF, at $24.00/SF, $4,320.00; and its level.
fn wall() -> (Job, String, String) {
    let mut job = Job::new("Said (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let one = ed::walls(&mut job, &level, &of, &[[0.0, 0.0], [20.0, 0.0]], false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0);
    job.set(&one, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    job.derive();
    (job, level, one)
}

/// 40 ft by 24 ft at 6:12, begun at `from`, turned the other way where `back`.
fn footprint(from: usize, back: bool, eave: f64) -> Footprint {
    let mut points = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]];
    points.rotate_left(from);
    if back {
        points.reverse();
    }
    Footprint { overhang: None, height_above_plate: None, edges: (0..4).map(|_| val(Rise::Pitch(6.0), units::PITCH)).collect(), points: val(points, "ft"), eave_height: val(Len::One(eave), "ft") }
}

fn line(job: &mut Job, path: &str, what: &str, by: &str, price: Option<&str>) {
    job.add_line(path, what, by, Some(Class::Material), false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

fn cost(job: &mut Job) -> Option<f64> {
    job.derive();
    view::estimate(job).job_cost.value
}

#[test]
fn an_allowance_on_what_is_not_new_is_in_no_total_and_is_named() {
    let (mut job, _, one) = wall();
    for status in [WorkStatus::Demolish, WorkStatus::Existing] {
        ed::mark(&mut job, std::slice::from_ref(&one), status, ItsLines::Ask, MADE_UP).unwrap();
        job.derive();
        let est = view::estimate(&mut job);
        assert_eq!((est.job_cost.value, est.allowance_on.len(), est.allowances.value), (None, 0, None));
        assert_eq!(est.allowances_out[0].2, format!("wall 1's allowance of $4,320.00 is in no total: wall 1 is {}, and an allowance is for new work", status.said()));
        assert!(est.allowances_standing.is_empty() && est.carried_by_lines.is_empty());
        let pricing = view::pricing(&mut job);
        assert_eq!((pricing.allowance.value, pricing.allowances_alone()), (None, None));
        // The rows of values say it, and the amount on them comes to nothing.
        let rows = values(&export::estimate_out(&mut job, false));
        assert!(rows.iter().any(|r| r.first().is_some_and(|a| a.contains("is in no total"))) && !rows.iter().any(|r| r.get(6).is_some_and(|a| a == "4320.00")));
    }
    ed::mark(&mut job, std::slice::from_ref(&one), WorkStatus::Temporary, ItsLines::Ask, MADE_UP).unwrap();
    assert_eq!(cost(&mut job), Some(4320.0), "a temporary wall is put up in the work");
}

#[test]
fn a_roof_to_demolish_takes_its_planes_allowances_out_with_it() {
    let mut job = Job::new("Said (not a real job)", "test", "test");
    let (roof, report) = solve::new_roof(&mut job, "Main roof", footprint(0, false, 9.0)).unwrap();
    let plane = report.added.iter().find(|p| p.starts_with("plane")).unwrap().clone();
    job.set(&plane, "allowance", Some("10"), Status::Known, "made-up").unwrap();
    assert_eq!(cost(&mut job), Some(3756.59));
    ed::mark(&mut job, &[roof], WorkStatus::Demolish, ItsLines::Ask, MADE_UP).unwrap();
    assert_eq!(cost(&mut job), None);
    assert_eq!(view::estimate(&mut job).allowances_out.len(), 1);
}

#[test]
fn a_second_roof_on_one_outline_is_refused_and_an_old_job_with_two_still_works() {
    let mut job = Job::new("Said (not a real job)", "test", "test");
    let (one, _) = solve::new_roof(&mut job, "Main roof", footprint(0, false, 9.0)).unwrap();
    let before = file::save(&mut job);
    for (from, back) in [(0, false), (2, false), (0, true), (3, true)] {
        let why = solve::new_roof(&mut job, "Again", footprint(from, back, 9.0)).unwrap_err();
        assert_eq!(why, "Main roof is already on this outline at this eave height: a second roof there would be counted twice");
    }
    assert_eq!(file::save(&mut job), before);
    // Over the same ground at another height: 40 x 24, refused unless it is meant (call 542).
    let why = solve::new_roof(&mut job, "Upper roof", footprint(0, false, 18.0)).unwrap_err();
    assert_eq!(why, "Main roof is already over 960 SF of this ground: a second roof there would be counted twice");
    assert_eq!(file::save(&mut job), before);
    let (two, _) = solve::new_roof_over(&mut job, "Upper roof", footprint(0, false, 18.0)).unwrap();
    let onto = || solve::Change::EaveHeight(val(Len::One(9.0), "ft"));
    assert!(solve::edit(&mut job, &two, onto()).unwrap_err().contains("already on this outline"));
    // As a job saved before it was refused has them: read as it is, and either can still be changed.
    let old = file::save(&mut job).replace("18.0", "9.0");
    let (mut job, _) = file::load(&old).unwrap();
    assert_eq!(solve::roofs(&mut job).len(), 2);
    let gable = || solve::Change::Rise { edge: 2, rise: val(Rise::Gable, "") };
    solve::edit(&mut job, &one, gable()).unwrap();
    solve::edit(&mut job, &two, gable()).unwrap();
}

#[test]
fn a_thing_set_down_takes_an_allowance_each() {
    let mut job = Job::new("Said (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let mut set = |kind: Kind, name: &str| {
        let path = job.add(&level, kind, name).unwrap();
        job.derive();
        path
    };
    let made: Vec<String> = [(Kind::Fixture, "Pendant light"), (Kind::Furnishing, "Base cabinet"), (Kind::Equipment, "Range")].into_iter().map(|(k, n)| set(k, n)).collect();
    for (path, dollars) in made.iter().zip(["450", "800", "1200"]) {
        job.set(path, "allowance", Some(dollars), Status::Assumed, "made-up").unwrap();
    }
    assert_eq!(cost(&mut job), Some(2450.0));
    assert_eq!(view::estimate(&mut job).allowances.status, Status::Assumed);
    assert!(job.set(&made[0], "allowance", Some("450/SF"), Status::Known, "made-up").is_err());
    // A line under it, and the choice of which carries, as on anything else; and the job reads back as it was.
    line(&mut job, &made[0], "Pendant", "1", Some("380"));
    assert_eq!(cost(&mut job), Some(2450.0));
    job.set(&made[0], "carry", Some("lines"), Status::Known, "").unwrap();
    assert_eq!(cost(&mut job), Some(2380.0));
    let saved = file::save(&mut job);
    let (mut again, _) = file::load(&saved).unwrap();
    assert_eq!((cost(&mut again), file::save(&mut again)), (Some(2380.0), saved));
    // A level still takes none.
    assert!(job.set(&level, "allowance", Some("1"), Status::Known, "made-up").unwrap_err().contains("no area or length"));
    // The list of what is to verify is made with them, and the owner's page has each.
    vif::vif(&mut job);
    assert_eq!(owner::proposal(&mut job, "2026-12-25").allowances, [("Base cabinet".to_string(), Some(800.0)), ("Range".to_string(), Some(1200.0))]);
}

#[test]
fn a_part_of_the_lines_is_marked_as_the_estimate_marks_it() {
    let (mut job, _, one) = wall();
    line(&mut job, &one, "Siding", "net_area", Some("6"));
    let at = |job: &mut Job| view::pricing(job).elements[0].in_the_price_at().unwrap();
    assert_eq!(at(&mut job), ("its allowance, $4,320.00".to_string(), Status::Known));
    job.set(&one, "carry", Some("lines"), Status::Known, "").unwrap();
    job.derive();
    assert_eq!(at(&mut job).0, "its lines, $1,080.00");
    line(&mut job, &one, "Paint", "net_area", None);
    assert_eq!(at(&mut job), ("its lines, ~$1,080.00".to_string(), Status::Assumed));
    let est = view::estimate(&mut job);
    assert_eq!(est.job_cost.status, Status::Assumed);
    assert_eq!(est.carried_by_lines, ["wall 1 is carried by its lines, ~$1,080.00 so far, 1 line still to price: ~$3,240.00 under its allowance of $4,320.00"]);
}

#[test]
fn an_allowance_of_a_prior_estimate_is_set_against_its_own_thing() {
    let (mut job, level, _) = wall();
    let of = ed::wall_type(&mut job, "Inside, 5 in", "5 in", MADE_UP).unwrap();
    let two = ed::walls(&mut job, &level, &of, &[[0.0, 10.0], [10.0, 10.0]], false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0);
    job.set(&two, "allowance", Some("10"), Status::Known, "made-up").unwrap();
    job.derive();
    for formulas in [false, true] {
        let rows = values(&export::estimate_out(&mut job, formulas)[..1]);
        tables::prior_in(&mut job, if formulas { "Workbook" } else { "Values" }, &rows, None, MADE_UP).unwrap();
    }
    for set in tables::compare(&mut job) {
        assert_eq!((set.prior_total, set.only_in_job.len()), (5220.0, 0), "4,320.00 + 900.00");
        let sides: Vec<(&str, Option<f64>, Option<f64>)> = set.lines.iter().map(|l| (l.prior.description.as_str(), l.prior_amount, l.job.as_ref().and_then(|j| j.amount))).collect();
        assert_eq!(sides, [("Allowance, wall 1", Some(4320.0), Some(4320.0)), ("Allowance, wall 2", Some(900.0), Some(900.0))]);
    }
    // An allowance the prior estimate has nothing of is the job's alone.
    job.set(&two, "allowance", Some("off"), Status::Known, "").unwrap();
    line(&mut job, &two, "Board", "net_area", Some("2"));
    let set = &tables::compare(&mut job)[0];
    assert!(set.lines[1].job.is_none());
    assert_eq!(set.only_in_job.iter().map(|o| (o.0.as_str(), o.2)).collect::<Vec<_>>(), [("Board", Some(180.0))]);
}

#[test]
fn what_is_newly_twice_is_told_by_its_names_and_not_its_dollars() {
    let had = vec!["counted twice: Oak on floor 1 ($8.00) and Oak on Den ($7.00) are over the same floor".to_string()];
    let moved = had[0].replace("$8.00", "$9.00");
    assert!(view::newly_twice(&had, std::slice::from_ref(&moved)).is_empty());
    let other = moved.replace("Den", "Hall");
    assert_eq!(view::newly_twice(&had, &[moved, other.clone()]), [other]);
}
