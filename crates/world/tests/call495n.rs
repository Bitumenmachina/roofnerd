//! Contract 495N: one count of the lines the price leaves out (`Estimate::lines_left_out`), and what each view says of it. Every job is
//! made up, and every figure is worked by hand beside it.

use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::value::Status;
use buildos_world::*;

const MADE_UP: Entered = Entered { status: Status::Known, source: "made-up" };

fn begun(walls: usize) -> (Job, Vec<String>) {
    let mut job = Job::new("What is left out (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", MADE_UP).unwrap();
    let of = ed::wall_type(&mut job, "Outside, 6 in", "6 in", MADE_UP).unwrap();
    let all = (0..walls).map(|n| ed::walls(&mut job, &level, &of, &[[0.0, 20.0 * n as f64], [10.0, 20.0 * n as f64]], false, Top::Height("9 ft"), MADE_UP).unwrap().remove(0)).collect();
    (job, all)
}

fn line(job: &mut Job, path: &str, what: &str, by: &str, class: Option<Class>, price: Option<&str>) {
    job.add_line(path, what, by, class, false).unwrap();
    if let Some(p) = price {
        job.set_on_line(path, "unit_cost", Some(what), Some(p), Status::Known, "made-up").unwrap();
    }
    job.derive();
}

/// The count is the job cost's own list less its allowances, on every sample, and each line is one that counts.
#[test]
fn the_count_is_what_the_job_cost_leaves_out() {
    for (at, mut job) in [("house", sample::house()), ("priced", sample::house_priced()), ("assembled", sample::house_assembled()), ("sample", sample::sample())] {
        let est = view::estimate(&mut job);
        let named: Vec<String> = est.lines_left_out().map(|(l, _)| format!("{}: {:?}", l.path, l.description)).collect();
        assert_eq!(named.len(), est.job_cost.left_out.len() - est.allowances.left_out.len(), "{at}");
        assert!(named.iter().all(|n| est.job_cost.left_out.iter().any(|(who, _)| who == n)), "{at}");
        assert_eq!(est.lines_left_out_said().is_some(), !named.is_empty(), "{at}");
    }
}

/// Each line that is not in the price, by why: no price, no cost type, a quantity of 0 (waits for none), off, and under an allowance.
#[test]
fn which_lines_are_left_out_and_in_what_words() {
    let (mut job, w) = begun(2);
    line(&mut job, &w[0], "Siding", "net_area", Some(Class::Material), Some("2"));
    assert_eq!(view::estimate(&mut job).lines_left_out_said(), None);
    line(&mut job, &w[0], "Trim", "0", Some(Class::Material), None);
    assert_eq!(view::estimate(&mut job).lines_left_out_said(), None, "a line of 0 waits for no price");
    // A labor line in hours, at 40 SF an hour: the one kind that can be switched off.
    line(&mut job, &w[0], "Hang", "net_area", None, None);
    job.set_on_line(&w[0], "order", Some("Hang"), Some("40 SF/hr"), Status::Known, "made-up").unwrap();
    job.set_class(&w[0], Some("Hang"), Class::Labor).unwrap();
    job.derive();
    assert_eq!(view::estimate(&mut job).lines_left_out_said().as_deref(), Some("1 line, no price"));
    line(&mut job, &w[0], "Paint", "net_area", None, Some("1"));
    let est = view::estimate(&mut job);
    assert_eq!(est.lines_left_out_said().as_deref(), Some("2 lines, no price or cost type"));
    assert_eq!(est.left_out_said(), "2 lines, no price or cost type");
    job.set_off(&w[0], Some("Hang"), true).unwrap();
    job.derive();
    assert_eq!(view::estimate(&mut job).lines_left_out_said().as_deref(), Some("1 line, no cost type"), "off, a line is in no count");
    // The other wall at an allowance of $5.00/SF over a line with no price: the allowance is in the price and its line waits for nothing.
    line(&mut job, &w[1], "Wrap", "net_area", Some(Class::Material), None);
    job.set(&w[1], "allowance", Some("5"), Status::Known, "made-up").unwrap();
    job.derive();
    assert_eq!(view::estimate(&mut job).lines_left_out_said().as_deref(), Some("1 line, no cost type"));
}

/// What of a thing is priced: 10 ft by 9 ft is 90 SF; Siding at $2.00 is $180.00, Assumed at the surest while a line of it is left out.
#[test]
fn what_of_a_thing_is_priced() {
    let (mut job, w) = begun(1);
    let of = |job: &mut Job| view::pricing(job).elements.into_iter().find(|e| e.path == w[0]).and_then(|e| e.priced_so_far());
    line(&mut job, &w[0], "Wrap", "net_area", Some(Class::Material), None);
    assert_eq!(of(&mut job), Some((None, Status::Unknown, "1 line, no price".to_string())));
    line(&mut job, &w[0], "Siding", "net_area", Some(Class::Material), Some("2"));
    assert_eq!(of(&mut job), Some((Some(180.0), Status::Assumed, "1 line, no price".to_string())));
    job.set_on_line(&w[0], "unit_cost", Some("Wrap"), Some("1"), Status::Known, "made-up").unwrap();
    job.derive();
    assert_eq!(of(&mut job), None, "every line priced: its cost is whole");
}

/// The lines under an allowance, together: what they come to, in no total, and which of them has no price.
#[test]
fn what_the_lines_under_an_allowance_come_to() {
    let (mut job, w) = begun(1);
    line(&mut job, &w[0], "Siding", "net_area", Some(Class::Material), Some("2"));
    line(&mut job, &w[0], "Wrap", "net_area", Some(Class::Material), None);
    job.set(&w[0], "allowance", Some("5"), Status::Known, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let under = est.under_allowance(|_| true);
    assert_eq!((under.value, under.members, under.left_out.len()), (Some(180.0), 1, 1));
    assert_eq!(est.under_allowance_said(|_| true).as_deref(), Some("2 lines under an allowance, in no total"));
    assert_eq!(est.job_cost.value, Some(450.0), "90 SF at $5.00: the allowance alone");
}

/// Beside the price a phrase each; over the list, which names them, the count of the allowances alone (call 499O's words, as they were).
#[test]
fn an_allowance_with_no_figure_is_told_from_a_line() {
    let (mut job, w) = begun(1);
    line(&mut job, &w[0], "Wrap", "net_area", Some(Class::Material), None);
    let level = view::elements(&mut job).into_iter().find(|e| e.kind == Kind::Storey).unwrap().path;
    // No walls close round it: it has no floor area for $5.00/SF.
    let yard = ed::room(&mut job, &level, "Yard", [50.0, 50.0], MADE_UP).unwrap();
    job.set(&yard, "allowance", Some("5"), Status::Known, "made-up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!(est.left_out_each_said(), ["1 line, no price", "1 allowance, no price"]);
    assert_eq!(est.left_out_said(), "1 line, no price; 1 allowance");
}
