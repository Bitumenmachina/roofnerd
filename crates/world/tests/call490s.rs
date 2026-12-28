//! Contract 490S, points 5 and 9: a warning says what to enter and where, and two figures in one message agree. Every figure is made up.

use buildos_world::components::{Footprint, Rise, Solved};
use buildos_world::value::{Status, Val};
use buildos_world::*;

fn traced<T>(value: T, unit: &str) -> Val<T> {
    Val { value: Some(value), unit: unit.to_string(), status: Status::Known, source: "made-up plan".to_string() }
}

/// Point 5: the figure to enter, and in place of what.
#[test]
fn a_markup_typed_ten_times_too_large_is_answered_with_what_to_enter_and_where() {
    assert_eq!(view::markup_large_said("250").as_deref(), Some("That is more than what it is a percentage of. If 25 % was meant, enter 25 in place of 250."));
    assert_eq!(view::markup_large_said("200 %").as_deref(), Some("That is more than what it is a percentage of. If 20 % was meant, enter 20 in place of 200."));
    assert_eq!(view::markup_large_said("125").as_deref(), Some("That is more than what it is a percentage of. If 12.5 % was meant, enter 12.5 in place of 125."));
    assert_eq!(view::markup_large_said("100").as_deref(), Some("That is a large markup. If 10 % was meant, enter 10 in place of 100."));
}

/// Point 9: a hip of one pitch made a gable covers the same roof. 24 by 16 ft at 6:12, every plane at $0.50/SF: 384 SF on plan is 429.3250 SF on
/// the slope. The planes are 143.1084 SF twice ($71.55) and 71.5542 SF twice ($35.78): $214.66. One end made a gable, its $35.78 goes and the two
/// long planes are 178.8854 SF each ($89.44): 89.44 + 89.44 + 35.78 = $214.66, as it was.
#[test]
fn a_job_cost_that_came_back_to_what_it_was_is_said_so() {
    let mut job = Job::new("A roof (not a real job)", "test", "test");
    let footprint = Footprint {
        points: traced(vec![[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], "ft"),
        eave_height: traced(units::Len::One(9.0), "ft"),
        overhang: None,
        height_above_plate: None,
        edges: (0..4).map(|_| traced(Rise::Pitch(6.0), "in/12")).collect(),
    };
    let (roof, _) = solve::new_roof(&mut job, "main roof", footprint).unwrap();
    let planes: Vec<String> = {
        let mut q = job.world.query::<(&Node, &Solved)>();
        q.iter(&job.world).filter(|(_, s)| s.edge.is_some()).map(|(n, _)| n.path.clone()).collect()
    };
    for plane in planes.iter().filter(|p| p.starts_with("plane")) {
        job.add_line(plane, "Underlayment", "surface_area", Some(Class::Material), false).unwrap();
        job.set_on_line(plane, "unit_cost", Some("Underlayment"), Some("$0.50/SF"), Status::Known, "made-up").unwrap();
    }
    job.derive();
    let before = view::estimate(&mut job);
    assert_eq!(before.job_cost.value, Some(214.66));
    solve::edit(&mut job, &roof, solve::Change::Rise { edge: 2, rise: traced(Rise::Gable, "") }).unwrap();
    job.derive();
    let said = view::roof_changed_said(&before, &[], &mut job);
    assert_eq!(said, ["1 cost line went with it: $35.78 is out of the job cost.", "The planes that stay took it back: the job cost is $214.66, as it was."]);
}

/// Points 9 and 11: how many lines are left out is said once where it did not change.
#[test]
fn what_both_job_costs_leave_out_is_said_once() {
    let said = pricelist::job_cost_said;
    assert_eq!(said((Some(13896.0), 1), (Some(11016.0), 1)), "the job cost was $13,896.00 and is now $11,016.00 (1 line left out of each)");
    // Where the count moved, each has its own, as before.
    assert_eq!(said((Some(100.0), 2), (Some(140.0), 1)), "the job cost was $100.00 (2 lines left out of it) and is now $140.00 (1 line left out of it)");
    assert_eq!(said((Some(100.0), 1), (Some(100.0), 1)), "the job cost is as it was: $100.00 (1 line left out of it)");
    assert_eq!(said((None, 1), (Some(140.0), 1)), "the job cost was no figure and is now $140.00 (1 line left out of it)");
}
