//! Call 565 (contract 543V ruling 4): a total of money says its Assumed and its Unknown dollars apart, and the foot of a written list
//! says what the list's head says. The figures are `demos/listwhole.md`'s, worked by hand on the made-up whole house.

use buildos_world::components::Class;
use buildos_world::value::Status;
use buildos_world::{sample, view, vif};

#[test]
fn the_subcontracts_say_81_lines_assumed_and_5_unknown() {
    let mut job = sample::house_priced();
    job.derive();
    let est = view::estimate(&mut job);
    let sub = &est.classes.iter().find(|c| c.class == Class::Subcontract).expect("subcontracts").total;
    assert_eq!((sub.value, sub.status, sub.members), (Some(142_907.22), Status::Assumed, 190));
    assert_eq!((sub.assumed, sub.unknown), (19_868.90, 165.30));
    // The lines themselves: what each total says is the sum of its marks.
    let of = |s: Status| view::money(est.lines.iter().filter(|l| l.class == Some(Class::Subcontract) && l.amount.status == s).filter_map(|l| l.amount.value).sum::<f64>());
    assert_eq!((of(Status::Assumed), of(Status::Unknown)), ("$19,868.90".to_string(), "$165.30".to_string()));
}

#[test]
fn a_total_with_nothing_in_doubt_says_neither() {
    let mut job = sample::house_priced();
    job.derive();
    let est = view::estimate(&mut job);
    let material = &est.classes.iter().find(|c| c.class == Class::Material).expect("material").total;
    assert_eq!((material.status, material.assumed, material.unknown), (Status::Known, 0.0, 0.0));
}

#[test]
fn the_job_cost_holds_both_and_no_dollar_twice() {
    let mut job = sample::house_priced();
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!((est.job_cost.assumed, est.job_cost.unknown), (19_868.90, 165.30));
}

#[test]
fn the_foot_of_a_written_list_is_in_the_words_of_its_head() {
    let mut job = sample::house_priced();
    job.derive();
    let list = vif::vif(&mut job);
    assert_eq!(list.once_said(), "Rows share line items: do not add them up. Each counted once, ~$29,586.20 cost impact on 108 line items.");
}
