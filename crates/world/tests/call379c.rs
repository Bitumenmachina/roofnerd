//! Contract 379C: a copy of the job sent to another party and brought back. The figures are worked by hand in
//! demos/copyback.md; everything here is made up.

use buildos_world::components::Division;
use buildos_world::copyback::{compare, copied_from, copy_for, division_of_words, signer, take, Which, Who, Word, COPIED_FROM};
use buildos_world::editing as ed;
use buildos_world::file::{load, save};
use buildos_world::value::Status;
use buildos_world::*;
use serde_json::Value;

const K: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

struct House {
    job: Job,
    level: String,
    w6: String,
    /// The partition: 8 ft long, 8 ft high; face 64 SF at $4 = $256.
    wall: String,
    /// The cold water run: 10 ft at $9.50 = $95.
    run: String,
}

fn priced(job: &mut Job, path: &str, line: &str, quantity: &str, price: &str) {
    job.add_line(path, line, quantity, Some(Class::Material), false).unwrap();
    job.set_on_line(path, "unit_cost", Some(line), Some(price), Status::Known, "made-up price").unwrap();
}

fn house() -> House {
    let mut job = Job::new("Copy back (not a real job)", "test", "2026-12-25T00:00:00Z");
    let level = ed::storey(&mut job, "ground", "0 ft", "8 ft", K).unwrap();
    let w6 = ed::wall_type(&mut job, "wall 6 in", "6 in", K).unwrap();
    let wall = ed::walls(&mut job, &level, &w6, &[[0.0, 6.0], [8.0, 6.0]], false, ed::Top::Height("8 ft"), K).unwrap().remove(0);
    let round = ed::segment_type(&mut job, "pipe 3/4 in", Kind::Pipe, "3/4 in", None, K).unwrap();
    let run = ed::runs(&mut job, &level, Kind::Pipe, &round, &[[2.0, 2.0], [12.0, 2.0]], "1 ft", None, K).unwrap().remove(0);
    priced(&mut job, &wall, "Partition framing", "face_area", "4");
    priced(&mut job, &run, "Copper pipe, installed", "true_length", "9.50");
    House { job: again(&mut job), level, w6, wall, run }
}

fn again(job: &mut Job) -> Job {
    load(&save(job)).unwrap().0
}

fn sent(job: &mut Job) -> Job {
    load(&copy_for(job, "Reyes Plumbing").unwrap()).unwrap().0
}

fn near(a: Option<f64>, b: f64) -> bool {
    a.is_some_and(|a| (a - b).abs() < 0.005)
}

#[test]
fn a_copy_changes_nothing_in_the_job_and_differs_from_it_by_the_one_heading_value() {
    let mut h = house();
    let was = save(&mut h.job);
    assert!(!was.contains(COPIED_FROM), "a job says nothing of copies");
    let text = copy_for(&mut h.job, "  Reyes   Plumbing ").unwrap();
    assert_eq!(save(&mut h.job), was);
    let (job, mut copy): (Value, Value) = (serde_json::from_str(&was).unwrap(), serde_json::from_str(&text).unwrap());
    assert_eq!(copy["header"][COPIED_FROM]["for"], "Reyes Plumbing");
    copy["header"].as_object_mut().unwrap().remove(COPIED_FROM);
    assert_eq!(copy, job);
    // Opened, worked on and saved, a copy still says what it was made from.
    let mut c = load(&text).unwrap().0;
    let mut c = again(&mut c);
    let from = copied_from(&c).unwrap().unwrap();
    assert_eq!((from.party.as_str(), from.title.as_str()), ("Reyes Plumbing", "Copy back (not a real job)"));
    assert_eq!(copied_from(&h.job).unwrap(), None);
    assert_eq!(compare(&mut h.job, &mut c).unwrap().changes.len(), 0);
    assert!(copy_for(&mut h.job, " ").is_err());
}

#[test]
fn a_change_in_the_copy_is_listed_with_its_money_and_one_in_the_job_is_not() {
    let mut h = house();
    // In the copy the pipe's price is raised to $11.40. In the job the wall moves, which the copy knows nothing of.
    let who = Who::new("Ana Ruiz", "plumbing").unwrap();
    let source = who.signed("laser", "2026-12-25");
    let mut c = sent(&mut h.job);
    c.set_on_line(&h.run, "unit_cost", Some("Copper pipe, installed"), Some("11.40"), Status::Known, &source).unwrap();
    ed::move_by(&mut h.job, &h.wall, 0.0, 1.0, K).unwrap();
    let was = save(&mut h.job);
    let list = compare(&mut h.job, &mut c).unwrap();
    assert_eq!(save(&mut h.job), was, "comparing changes nothing");
    assert_eq!(list.changes.len(), 1, "{:?}", list.lines());
    let x = &list.changes[0];
    assert_eq!((x.word, x.path.as_str()), (Word::Changed, h.run.as_str()));
    assert!(x.copy_source.contains("Ana Ruiz, plumbing, 2026-12-25"));
    // 256 + 95 = 351; 256 + 10 x 11.40 = 370.
    assert!(near(list.job_cost.0, 351.0) && near(x.job_cost.unwrap().0, 370.0) && near(list.job_cost_all.0, 370.0));
    let done = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert!(near(done.job_cost.0, 370.0) && done.left.is_empty());
    let text = save(&mut h.job);
    assert!(text.contains("laser, Ana Ruiz, plumbing, 2026-12-25, taken from the copy (Reyes Plumbing)"));
    assert!(text.replace([' ', '\n'], "").contains("[[0.0,7.0],[8.0,7.0]]"), "the job's own move stands");
    load(&text).unwrap();
    // Again: nothing to take, and nothing said twice.
    let more = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert!(more.taken.is_empty() && more.left.is_empty());
    assert_eq!(save(&mut h.job), text);
}

#[test]
fn what_both_changed_is_left_with_both_values() {
    let mut h = house();
    let mut c = sent(&mut h.job);
    ed::move_by(&mut c, &h.wall, 0.0, 1.0, K).unwrap();
    ed::move_by(&mut h.job, &h.wall, 0.0, 2.0, K).unwrap();
    let was = save(&mut h.job);
    let done = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert_eq!((done.list.count(Word::BothChanged), done.taken.len(), done.left.len()), (1, 0, 1));
    let x = &done.list.changes[0];
    assert!(x.job_has.contains("(0, 8)") && x.copy_has.contains("(0, 7)"), "{x:?}");
    assert_eq!(save(&mut h.job), was);
    // The same change made in both is no difference.
    let mut h = house();
    let mut c = sent(&mut h.job);
    ed::move_by(&mut c, &h.wall, 0.0, 1.0, K).unwrap();
    ed::move_by(&mut h.job, &h.wall, 0.0, 1.0, K).unwrap();
    assert!(compare(&mut h.job, &mut c).unwrap().changes.is_empty());
}

#[test]
fn a_thing_taken_off_in_one_and_changed_in_the_other_is_never_settled_here() {
    let mut h = house();
    let mut c = sent(&mut h.job);
    ed::remove(&mut c, &h.run).unwrap();
    ed::move_by(&mut h.job, &h.run, 0.0, 1.0, K).unwrap();
    let was = save(&mut h.job);
    let done = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert_eq!((done.list.count(Word::BothChanged), done.taken.len()), (1, 0), "{:?}", done.lines());
    assert_eq!(save(&mut h.job), was);
    // Taken off in the copy alone, it goes: 351 - 95 = 256.
    let mut h = house();
    let mut c = sent(&mut h.job);
    ed::remove(&mut c, &h.run).unwrap();
    let done = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert!(near(done.job_cost.0, 256.0) && h.job.find(&h.run).is_none());
}

#[test]
fn a_different_thing_under_the_same_name_takes_the_next_free_one() {
    let mut h = house();
    let mut c = sent(&mut h.job);
    let mine = ed::wall_type(&mut h.job, "wall 10 in", "10 in", K).unwrap();
    ed::wall_type(&mut c, "wall 10 in", "9.5 in", K).unwrap();
    // A type nothing taken uses comes only where it is named (contract 544T point 5).
    assert!(take(&mut h.job, &mut c, &Which::All).unwrap().taken.is_empty());
    let done = take(&mut h.job, &mut c, &Which::Only(vec!["wall 10 in".into()])).unwrap();
    assert_eq!(done.taken.len(), 1);
    assert!(done.lines().join("\n").contains("wall 10 in 2"), "{:?}", done.lines());
    let e = h.job.find(&mine).unwrap();
    assert_eq!(h.job.world.get::<Node>(e).unwrap().name, "wall 10 in", "the job's own keeps its name");
    assert!(take(&mut h.job, &mut c, &Which::All).unwrap().taken.is_empty(), "it does not come in a second time");
}

#[test]
fn what_followed_what_was_taken_is_said_to_have_come_with_it() {
    let mut h = house();
    ed::storey(&mut h.job, "upper", "8 ft", "8 ft", ed::Entered { status: Status::Assumed, source: "read off the plan" }).unwrap();
    let mut c = sent(&mut h.job);
    ed::measure(&mut c, &h.level, "level height", ed::Reading::Length("8' 2\""), None, "laser").unwrap();
    let list = compare(&mut h.job, &mut c).unwrap();
    assert_eq!(list.changes.len(), 2, "{:?}", list.lines());
    let done = take(&mut h.job, &mut c, &Which::Only(vec!["ground".into()])).unwrap();
    let said = done.lines().join("\n");
    assert!(said.contains("upper") && said.contains("came with it") && done.left.is_empty(), "{said}");
    assert!(compare(&mut h.job, &mut c).unwrap().changes.is_empty());
}

#[test]
fn only_and_but_name_what_is_taken_and_a_name_not_listed_is_refused() {
    let mut h = house();
    let mut c = sent(&mut h.job);
    ed::move_by(&mut c, &h.wall, 0.0, 1.0, K).unwrap();
    ed::move_by(&mut c, &h.run, 0.0, 1.0, K).unwrap();
    let was = save(&mut h.job);
    for which in [Which::Only(vec!["wall 77".into()]), Which::But(vec!["wall 77".into()]), Which::Only(vec![]), Which::But(vec![])] {
        assert!(take(&mut h.job, &mut c, &which).is_err());
        assert_eq!(save(&mut h.job), was);
    }
    let mut j = again(&mut h.job);
    let done = take(&mut j, &mut c, &Which::Only(vec![h.run.clone()])).unwrap();
    assert_eq!((done.taken.len(), done.left.len()), (1, 1));
    assert_eq!(done.list.changes[done.taken[0]].path, h.run);
    let done = take(&mut h.job, &mut c, &Which::But(vec![h.run.clone()])).unwrap();
    assert_eq!(done.list.changes[done.taken[0]].path, h.wall);
}

#[test]
fn a_plain_copy_is_compared_by_name_and_says_so_and_a_thing_it_lacks_is_kept() {
    let mut h = house();
    let mut plain = again(&mut h.job);
    let added = ed::walls(&mut h.job, &h.level, &h.w6, &[[0.0, 9.0], [4.0, 9.0]], false, ed::Top::Height("8 ft"), K).unwrap().remove(0);
    ed::move_by(&mut plain, &h.run, 0.0, 1.0, K).unwrap();
    let done = take(&mut h.job, &mut plain, &Which::All).unwrap();
    assert!(done.list.from.is_none() && done.list.lines().join("\n").contains("compared by name and kind"));
    assert_eq!((done.taken.len(), done.left.len()), (1, 1));
    assert!(h.job.find(&added).is_some());
}

#[test]
fn what_is_not_a_copy_of_this_job_is_one_line() {
    let mut h = house();
    let mut other = Job::new("Another job (not a real one)", "test", "2026-12-24T00:00:00Z");
    let mut others = sent(&mut other);
    for c in [&mut other, &mut others] {
        let why = compare(&mut h.job, c).unwrap_err();
        assert!(why.contains("is not a copy of this job") && !why.contains('\n'), "{why}");
        assert!(take(&mut h.job, c, &Which::All).is_err());
    }
    // A heading a later version might write: said in one line, and the file still opens and saves as it was.
    let mut v: Value = serde_json::from_str(&copy_for(&mut h.job, "Reyes Plumbing").unwrap()).unwrap();
    v["header"][COPIED_FROM] = serde_json::json!({ "job": 7 });
    let mut odd = load(&v.to_string()).unwrap().0;
    let why = compare(&mut h.job, &mut odd).unwrap_err();
    assert!(!why.contains('\n') && !why.is_empty(), "{why}");
    assert_eq!(serde_json::from_str::<Value>(&save(&mut odd)).unwrap()["header"][COPIED_FROM], v["header"][COPIED_FROM]);
}

#[test]
fn who_is_working_is_said_once_and_read_back() {
    let w = Who::new(" Ana  Ruiz ", "plumbing").unwrap();
    let s = w.signed("laser", "2026-12-25");
    assert_eq!(s, "laser, Ana Ruiz, plumbing, 2026-12-25");
    assert_eq!(w.signed(&s, "2026-12-25"), s);
    assert_eq!(w.signed("", "2026-12-25"), "", "a source not given is still asked for");
    assert_eq!(signer(&s), Some(w));
    assert_eq!(signer("laser"), None);
    assert_eq!(signer("2026-12-25"), None);
    for (n, t) in [("", "plumbing"), ("Ana Ruiz", " "), ("Ana, Ruiz", "plumbing"), ("Ana Ruiz", "a;b")] {
        assert!(Who::new(n, t).is_err());
    }
    assert_eq!(division_of_words("Reyes Plumbing"), Some(Division::Mechanical));
    assert_eq!(division_of_words("electrician"), Some(Division::Electrical));
    assert_eq!(division_of_words("Ott and Sons"), None);
}

/// The day a value was measured is the value's own (call 474): a value measured in the copy is one change, never three,
/// its day comes with it when it is taken, and the job's own day stays where the job's value stays.
#[test]
fn the_day_a_value_was_measured_follows_its_value() {
    use buildos_world::measured;
    let row = |job: &mut Job, level: &str| view::elements(job).into_iter().find(|e| e.path == level).unwrap().rows.into_iter().find(|r| r.label == "level height").unwrap();
    let read = |job: &mut Job, level: &str, reading: ed::Reading, who: &str, day: &str| measured::on_day(job, day, |job| ed::measure(job, level, "level height", reading, None, who)).unwrap();
    let on = |job: &mut Job, level: &str, who: &str, day: &str| read(job, level, ed::Reading::Same, who, day);

    let mut h = house();
    let mut c = sent(&mut h.job);
    on(&mut c, &h.level, "AR with the laser", "2026-12-20");
    let list = compare(&mut h.job, &mut c).unwrap();
    assert_eq!(list.changes.len(), 1, "{:?}", list.changes.iter().map(|x| x.said()).collect::<Vec<_>>());
    let done = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert_eq!((done.taken.len(), done.left.len()), (1, 0));
    let r = row(&mut h.job, &h.level);
    assert_eq!(measured::day_of(&mut h.job, &r).as_deref(), Some("2026-12-20"), "{r:?}");
    assert!(compare(&mut h.job, &mut c).unwrap().changes.is_empty(), "taken, the copy and the job agree");

    // Found as drawn by both: no difference, and each keeps its own day.
    let mut h = house();
    let mut c = sent(&mut h.job);
    on(&mut c, &h.level, "AR with the laser", "2026-12-20");
    on(&mut h.job, &h.level, "JM with the tape", "2026-12-22");
    assert!(compare(&mut h.job, &mut c).unwrap().changes.is_empty());
    let r = row(&mut h.job, &h.level);
    assert_eq!(measured::day_of(&mut h.job, &r).as_deref(), Some("2026-12-22"));

    // Measured in both and read differently: one thing both changed, left for a hand, and the job's own day stands.
    let mut h = house();
    let mut c = sent(&mut h.job);
    read(&mut c, &h.level, ed::Reading::Length("8 ft 1 in"), "AR with the laser", "2026-12-20");
    read(&mut h.job, &h.level, ed::Reading::Length("8 ft 2 in"), "JM with the tape", "2026-12-22");
    let done = take(&mut h.job, &mut c, &Which::All).unwrap();
    assert_eq!((done.list.changes.len(), done.list.count(Word::BothChanged), done.taken.len()), (1, 1, 0));
    let r = row(&mut h.job, &h.level);
    assert_eq!(measured::day_of(&mut h.job, &r).as_deref(), Some("2026-12-22"));
}
