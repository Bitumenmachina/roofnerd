//! Which of the two percentages has never been entered is asked of the model (call 290,
//! point 1): the window says "not entered" and the price "needs overhead and profit" (or
//! the one missing) from this, and not by reading a sentence. No number moves.

use plumbline_world::sample::house_priced;
use plumbline_world::*;

/// The made-up whole house, priced, with its overhead and profit taken out: as a job is
/// before either has been typed.
fn unmarked() -> Job {
    let mut job = house_priced();
    let root = job.root();
    job.world.entity_mut(root).remove::<Markup>();
    job
}

fn root(job: &mut Job) -> String {
    let mut q = job.world.query::<(&Node, &Kind)>();
    q.iter(&job.world).find(|(_, k)| **k == Kind::Job).map(|(n, _)| n.path.clone()).unwrap()
}

#[test]
fn which_percentage_has_never_been_entered() {
    let mut job = unmarked();
    let root = root(&mut job);
    // Neither entered: the job has no markup at all.
    let est = view::estimate(&mut job);
    assert!(est.markup.is_none());
    assert_eq!(view::percent_not_entered(est.markup.as_ref()), (true, true));
    assert!(est.job_cost.value.is_some(), "the house has a job cost");
    let before = (est.overhead.value, est.profit.value, est.price.value);

    // Overhead entered, profit not: the profit the model holds is the blank it was given.
    job.set(&root, "overhead", Some("10"), Status::Known, "made-up").unwrap();
    let est = view::estimate(&mut job);
    assert_eq!(view::percent_not_entered(est.markup.as_ref()), (false, true));
    assert!(est.price.value.is_none(), "no price while profit is not entered");

    // Profit entered as not known is entered: it is not "never entered".
    job.set(&root, "profit", None, Status::Unknown, "the owner has not said").unwrap();
    let est = view::estimate(&mut job);
    assert_eq!(view::percent_not_entered(est.markup.as_ref()), (false, false));

    // Both entered, 0 for none: neither is missing, and the price comes to a figure.
    job.set(&root, "profit", Some("0"), Status::Known, "made-up").unwrap();
    let est = view::estimate(&mut job);
    assert_eq!(view::percent_not_entered(est.markup.as_ref()), (false, false));
    assert!(est.price.value.is_some());

    // Profit entered, overhead not, on a job of its own.
    let mut other = unmarked();
    let r2 = self::root(&mut other);
    other.set(&r2, "profit", Some("8"), Status::Known, "made-up").unwrap();
    assert_eq!(view::percent_not_entered(view::estimate(&mut other).markup.as_ref()), (true, false));

    // It changes no number: the house with nothing entered prices as before.
    let est = view::estimate(&mut unmarked());
    assert_eq!((est.overhead.value, est.profit.value, est.price.value), before);
}
