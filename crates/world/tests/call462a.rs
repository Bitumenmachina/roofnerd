//! Call 462 part A: an allowance is carried until the estimator says the lines carry it.
//! Two made-up walls, 9 ft high: wall 1, 20 ft, 180 SF; wall 2, 10 ft, 90 SF. The same
//! walls as `demos/carry.md`, which has the figures by hand.

use buildos_world::editing as ed;
use buildos_world::editing::{Entered, Top};
use buildos_world::export::{self, values, Lens};
use buildos_world::value::Status;
use buildos_world::*;

const MADE_UP: Entered = Entered { status: Status::Known, source: "made-up" };

/// Wall 1 at $24.00/SF, $4,320.00, and wall 2 with Siding at $6.00, $540.00: $4,860.00.
fn walls() -> (Job, String, String) {
    let mut job = Job::new("Carried by choice (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let mut wall = |points: &[[f64; 2]]| ed::walls(&mut job, &level, &of, points, false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0);
    let (one, two) = (wall(&[[0.0, 0.0], [20.0, 0.0]]), wall(&[[0.0, 10.0], [10.0, 10.0]]));
    job.set(&one, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    line(&mut job, &two, "Siding", Some(Class::Material), Some("6"));
    (job, one, two)
}

fn line(job: &mut Job, path: &str, what: &str, class: Option<Class>, price: Option<&str>) {
    job.add_line(path, what, "net_area", class, false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

fn cost(job: &mut Job) -> Option<f64> {
    job.derive();
    view::estimate(job).job_cost.value
}

fn carry(job: &mut Job, path: &str, by: &str) -> Result<(), String> {
    let done = job.set(path, "carry", Some(by), Status::Known, "");
    job.derive();
    done
}

#[test]
fn no_line_added_priced_or_taken_off_changes_what_carries() {
    let (mut job, one, _) = walls();
    assert_eq!(cost(&mut job), Some(4860.0));
    line(&mut job, &one, "Wrap", Some(Class::Material), None);
    assert_eq!(cost(&mut job), Some(4860.0));
    line(&mut job, &one, "Hang", Some(Class::Subcontract), Some("1.50"));
    job.set_on_line(&one, "unit_cost", Some("Wrap"), Some("0.50"), Status::Known, "made-up").unwrap();
    assert_eq!(cost(&mut job), Some(4860.0), "every line priced");
    job.remove_line(&one, "Wrap").unwrap();
    assert_eq!(cost(&mut job), Some(4860.0));
    // 180 x 1.50 = 270.00: 4,320.00 - 270.00 = 4,050.00 under.
    assert_eq!(view::estimate(&mut job).allowances_standing, ["wall 1's allowance of $4,320.00 stands: every line priced, $270.00, $4,050.00 under it; its lines are in no total until they carry it"]);
    carry(&mut job, &one, "lines").unwrap();
    assert_eq!(cost(&mut job), Some(810.0), "270.00 + 540.00");
    assert_eq!(view::estimate(&mut job).carried_by_lines, ["wall 1 is carried by its lines, $270.00: $4,050.00 under its allowance of $4,320.00"]);
    // The rate changed: still carried by its lines, by the choice made.
    job.set(&one, "allowance", Some("25"), Status::Known, "made-up").unwrap();
    assert_eq!(cost(&mut job), Some(810.0));
    carry(&mut job, &one, "allowance").unwrap();
    assert_eq!(cost(&mut job), Some(5040.0), "180 x 25 + 540.00");
}

#[test]
fn lines_that_would_be_in_no_total_cannot_carry() {
    let (mut job, one, two) = walls();
    assert!(carry(&mut job, &two, "lines").unwrap_err().contains("has no allowance"));
    assert!(carry(&mut job, &one, "both").unwrap_err().contains("allowance or lines"));
    assert!(carry(&mut job, &one, "lines").unwrap_err().contains("has no line that is on"));
    line(&mut job, &one, "Stucco", None, Some("11"));
    line(&mut job, &one, "Paint", Some(Class::Material), None);
    line(&mut job, &one, "Trim", None, None);
    let before = file::save(&mut job);
    let why = carry(&mut job, &one, "lines").unwrap_err();
    for said in ["\"Stucco\" has no cost type", "\"Paint\" has no figure", "\"Trim\" has no figure and no cost type"] {
        assert!(why.contains(said), "{why}");
    }
    assert_eq!(file::save(&mut job), before);
    // F1: 4,860.00 with 180 x 11 = 1,980.00 of stucco under it, in no total and said to have no cost type.
    assert_eq!(cost(&mut job), Some(4860.0));
    assert!(view::estimate(&mut job).allowances_standing[0].contains("2 lines still to price, 1 line with no cost type, $1,980.00 priced so far, $2,340.00 under it"));
}

#[test]
fn an_allowance_is_taken_off_and_its_lines_are_the_price() {
    let (mut job, one, two) = walls();
    line(&mut job, &one, "Wrap", Some(Class::Material), Some("0.50"));
    job.set(&one, "allowance", Some("off"), Status::Known, "").unwrap();
    assert_eq!(cost(&mut job), Some(630.0), "90.00 + 540.00");
    assert!(view::estimate(&mut job).allowance_on.is_empty());
    assert!(job.set(&two, "allowance", Some("off"), Status::Known, "").unwrap_err().contains("has no allowance"));
    // F14: put on a thing that has lines, it carries from then.
    job.set(&one, "allowance", Some("24"), Status::Known, "made-up").unwrap();
    assert_eq!(cost(&mut job), Some(4860.0));
}

#[test]
fn a_job_saved_before_the_choice_reads_as_it_was_priced_and_says_so_once() {
    // Written by the program as it stood before call 462: wall 1 of 180 SF at $24.00 with every line priced, 1,440.00, and
    // wall 2 of 90 SF at $20.00, 1,800.00, with one of three priced. It was priced at 3,240.00 and 3,920.40.
    let old = include_str!("data/allowance-before-462.json");
    assert!(!old.contains("\"carry\""));
    let (mut job, report) = file::load(old).unwrap();
    assert_eq!(report.carried_by_lines, ["wall 1"]);
    assert_eq!(report.carried_by_lines_said().as_deref(), Some("wall 1 is carried by its lines, as this job was priced before"));
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!((est.job_cost.value, est.price.value), (Some(3240.0), Some(3920.40)));
    // Saved, it holds the choice, and says nothing the next time.
    let new = file::save(&mut job);
    let (mut again, report) = file::load(&new).unwrap();
    assert!(report.carried_by_lines.is_empty() && report.carried_by_lines_said().is_none());
    assert_eq!(cost(&mut again), Some(3240.0));
    assert_eq!(file::save(&mut again), new);
}

#[test]
fn a_name_that_begins_with_a_letter_of_two_bytes_is_said_whole() {
    let (mut job, one, _) = walls();
    let e = job.find(&one).unwrap();
    job.world.get_mut::<Node>(e).unwrap().name = "Écurie".into();
    line(&mut job, &one, "Tile", Some(Class::Material), Some("9"));
    let before = view::carried_now(&mut job);
    carry(&mut job, &one, "lines").unwrap();
    assert!(view::allowance_dropped_said(&before, &mut job).unwrap().starts_with("Écurie's allowance of $4,320.00"));
    assert_eq!((view::first_capital("écurie"), view::first_capital("wall 1"), view::first_capital("")), ("Écurie".into(), "Wall 1".into(), String::new()));
}

#[test]
fn the_csv_says_what_is_in_the_price_and_comes_back_to_the_same_money() {
    let (mut job, one, two) = walls();
    line(&mut job, &one, "Siding", Some(Class::Subcontract), Some("3"));
    line(&mut job, &two, "Stucco", None, Some("11"));
    // 90 SF at 1 SF an hour is 90 hr, at $2.00 180.00.
    job.add_line_in_hours(&two, "Off", "net_area", Class::Labor, "1 SF/hr", Status::Known, "made-up").unwrap();
    job.set_on_line(&two, "unit_cost", Some("Off"), Some("2"), Status::Known, "made-up").unwrap();
    job.set_off(&two, Some("Off"), true).unwrap();
    assert_eq!(cost(&mut job), Some(4860.0));
    let all = export::values(&export::estimate_out(&mut job, false));
    let said: Vec<(&str, &str, &str)> = all.iter().skip(4).filter(|r| r.len() > 10).map(|r| (r[1].as_str(), r[6].as_str(), r[10].as_str())).collect();
    assert_eq!(said, [("Siding", "", "no"), ("Siding", "540.00", "yes"), ("Stucco", "", "no"), ("Off", "", "no"), ("Allowance", "4320.00", "yes")]);
    let numbers: Vec<usize> = (1..=all.len()).collect();
    let (_, brought) = tables::prior_in(&mut job, "Made up", &all, Some(&numbers), MADE_UP).unwrap();
    // 540.00 under the allowance, 990.00 with no cost type, 180.00 switched off.
    assert!(brought.notes.iter().any(|n| n == "3 lines were not in its price: $1,710.00 of figures left out of what it adds to"), "{:?}", brought.notes);
    let set = &tables::compare(&mut job)[0];
    assert_eq!((set.prior_total, set.prior_left_out), (4860.0, 0));
    // The two Sidings are one line of it, and the one that was in the price is what it came to.
    let siding = set.lines.iter().find(|l| l.prior.description == "Siding").unwrap();
    assert_eq!((siding.of, siding.prior_amount), (2, Some(540.0)));
    // The workbook has no such column and says the same of a line under an allowance by its words.
    let book = export::values(&export::estimate_out(&mut job, true)[..1]);
    let (_, brought) = tables::prior_in(&mut job, "Workbook", &book, None, MADE_UP).unwrap();
    assert!(brought.notes.iter().any(|n| n.starts_with("3 lines were not in its price")), "{:?}", brought.notes);
}

#[test]
fn the_cost_types_and_the_allowances_of_the_pm_add_to_the_job_cost() {
    let (mut job, one, _) = walls();
    line(&mut job, &one, "Paint", Some(Class::Subcontract), None);
    let sheets = export::lens_out(&mut job, Lens::Pm);
    let lines = values(&sheets[..1]);
    let of_his = |rows: &[Vec<String>], c: usize| rows.iter().filter_map(|r| r.get(c)).filter_map(|x| x.parse::<f64>().ok()).sum::<f64>();
    assert_eq!(of_his(&lines[4..], 7), 4860.0);
    let budget = values(&sheets[1..2]);
    let at = budget.iter().position(|r| r.first().is_some_and(|c| c == "Job cost")).unwrap();
    assert_eq!(of_his(&budget[3..at], 1), 4860.0);
    assert_eq!((budget[at][1].as_str(), budget[at][3].as_str()), ("4860.00", "1 line and 1 allowance"));
    assert_eq!((budget[at - 1][0].as_str(), budget[at - 1][1].as_str(), budget[at - 1][3].as_str()), ("Allowances", "4320.00", "1 allowance"));
    assert!(budget.iter().find(|r| r.first().is_some_and(|c| c == "Subcontract")).unwrap()[4].contains("1 line under an allowance, in no total"));
}

#[test]
fn a_thing_removed_says_its_allowance_went_with_it() {
    let (mut job, one, two) = walls();
    let before = view::estimate(&mut job);
    ed::remove(&mut job, &one).unwrap();
    assert_eq!(view::went_with_said(&before, &mut job).as_deref(), Some("its allowance went with it: $4,320.00 is out of the job cost."));
    assert_eq!(view::went_and_moved_said(&before, &mut job), None);
    // One whose lines carry it takes what its lines came to, and not its allowance as well.
    job.set(&two, "allowance", Some("20"), Status::Known, "made-up").unwrap();
    carry(&mut job, &two, "lines").unwrap();
    // A line with no cost type, 990.00, was in no total: its dollars did not leave the job cost.
    line(&mut job, &two, "Stucco", None, Some("11"));
    let before = view::estimate(&mut job);
    ed::remove(&mut job, &two).unwrap();
    let said = view::went_with_said(&before, &mut job).unwrap();
    assert_eq!(view::went_and_moved_said(&before, &mut job), None);
    assert!(said.contains("$540.00") && !said.contains("allowance"), "{said}");
}
