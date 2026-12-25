//! Contract 462V: what rides on a value, and the day a value was measured
//! (`demos/riding.md`, DECISIONS.md call 462 part C).

mod common;

use buildos_world::file::{load, save};
use buildos_world::sample::{house_assembled, house_priced};
use buildos_world::{measured, vif};
use common::*;

/// The list is read from the job and leaves it as it was, whatever was tried to make it.
#[test]
fn the_list_leaves_the_job_byte_for_byte() {
    // One with nothing Known, where the most is tried; and one as it is priced.
    let text = save(&mut house_priced()).replace("\"status\": \"Known\"", "\"status\": \"Assumed\"");
    for mut job in [load(&text).unwrap().0, house_assembled()] {
        let before = save(&mut job);
        let list = vif::vif(&mut job);
        assert!(!list.questions.is_empty());
        assert_eq!(save(&mut job), before);
    }
}

/// A question's dollars are never less than any one of its values', and a value that has
/// dollars is on a question that has.
#[test]
fn a_question_has_what_its_values_have() {
    let list = vif::vif(&mut house_priced());
    for q in &list.questions {
        assert_eq!(q.on_values.len(), q.values.len(), "{}", q.path);
        for on in q.on_values.iter().flatten() {
            assert!(q.dollars.is_some_and(|d| d >= on - 0.005), "{}: {on} of {:?}", q.path, q.dollars);
        }
    }
}

/// The day is kept through a save and is said; a job
/// with none writes none and says none.
#[test]
fn the_day_of_a_measurement_is_kept_and_an_older_job_has_none() {
    let mut job = house_priced();
    assert!(!save(&mut job).contains(measured::K_MEASURED_ON));
    let mut elements = buildos_world::view::elements(&mut job);
    let level = elements.iter_mut().find(|e| e.path.starts_with("level-")).unwrap().path.clone();
    let row = |job: &mut buildos_world::Job| buildos_world::view::elements(job).into_iter().find(|e| e.path == level).unwrap().rows.into_iter().find(|r| r.label == "level height").unwrap();
    let take = |job: &mut buildos_world::Job, who: &str, on: &str| measured::on_day(job, on, |job| buildos_world::editing::measure(job, &level, "level height", buildos_world::editing::Reading::Same, None, who));
    assert!(take(&mut job, "JM with the laser", "last week").is_err());
    assert!(!save(&mut job).contains(measured::K_MEASURED_ON), "a day refused leaves the job as it was");
    take(&mut job, "JM with the laser", "2026-12-20").unwrap();

    let text = save(&mut job);
    let mut back = load(&text).unwrap().0;
    assert_eq!(save(&mut back), text);
    let r = row(&mut back);
    assert_eq!(measured::day_of(&mut back, &r).as_deref(), Some("2026-12-20"));
    assert!(measured::said(&mut back, &r).unwrap().ends_with("measured 2026-12-20"));

    // The same job as a program without the day would have written it.
    let old = edit(&text, |v| {
        for e in v["data"].as_array_mut().unwrap() {
            e["attributes"].as_object_mut().map(|a| a.remove(measured::K_MEASURED_ON));
        }
    });
    let mut old = load(&old).unwrap().0;
    let r = row(&mut old);
    assert_eq!(measured::day_of(&mut old, &r), None);
    assert!(!measured::said(&mut old, &r).unwrap().contains("2026"));

    // A day that is no day in the file is refused, not read past.
    assert!(load(&text.replace("2026-12-20", "2026-13-40")).is_err());
}
