//! Contract 542E (call 542; the builder's judge of 2026-12-28, finding 6): what the field finds to be another thing is still priced as
//! what it was, and that is said until someone prices it. The figures are worked by hand in `demos/foundother.md`, but for the small
//! jobs here, whose figures stand beside them. Every price is made up.

use buildos_world::copyback::{self, Which};
use buildos_world::editing::{self as ed, Entered, Reading};
use buildos_world::value::Status;
use buildos_world::vif::{vif, Question};
use buildos_world::*;

const PLAN: Entered = Entered { status: Status::Assumed, source: "a made-up plan" };
const MADE_UP: &str = "a made-up price";
const WAS: &str = "Air handler, vertical";
const IS: &str = "Air handler, horizontal";
const ASK: &str = "Priced as Air handler, vertical; found Air handler, horizontal: price it.";
const ON_IT: &str = "priced as Air handler, vertical; found Air handler, horizontal: price it";

/// One air handler on a level, everything of it but what it is Known, with a line at $4,300.00.
fn unit() -> (Job, String) {
    let mut job = Job::new("The unit (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "First floor", "0 ft", "9 ft", Entered { status: Status::Known, source: "taped" }).unwrap();
    let path = ed::place(&mut job, &level, Kind::Equipment, WAS, [5.0, 5.0], "0 ft", Some([2.0, 2.5, 5.0]), None, PLAN).unwrap();
    // What it is was read off the plan, and nobody has looked.
    let e = job.find(&path).unwrap();
    let mut placed = job.world.get::<Placed>(e).unwrap().clone();
    placed.what.status = Status::Assumed;
    job.put(&path, placed).unwrap();
    for label in ed::takes(&mut job, &path).into_iter().map(|t| t.0).filter(|l| l != "what it is") {
        let _ = ed::measure(&mut job, &path, &label, Reading::Same, None, "J. Moss");
    }
    job.add_line(&path, "Set and connected", "1", Some(Class::Subcontract), false).unwrap();
    job.set_on_line(&path, "unit_cost", Some("Set and connected"), Some("$4,300"), Status::Known, MADE_UP).unwrap();
    (job, path)
}

fn find(job: &mut Job, path: &str, what: &str) -> Vec<String> {
    ed::measure(job, path, "what it is", Reading::Length(what), None, "J. Moss, on site").unwrap().also
}

fn row(job: &mut Job, path: &str) -> Option<Question> {
    job.derive();
    let mut rows: Vec<Question> = vif(job).questions.into_iter().filter(|q| q.path == path && q.clash.is_none()).collect();
    assert!(rows.len() < 2, "one row for one thing");
    rows.pop()
}

fn cost(job: &mut Job) -> Option<f64> {
    job.derive();
    view::estimate(job).job_cost.value
}

fn source_of(job: &mut Job, path: &str, line: usize) -> (Status, String) {
    let e = job.find(path).unwrap();
    let v = job.world.get::<Cost>(e).unwrap().lines[line].unit_cost.clone();
    (v.status, v.source)
}

#[test]
fn the_reply_and_the_list_say_the_old_price_until_the_line_is_priced() {
    let (mut job, path) = unit();
    assert_eq!(row(&mut job, &path).unwrap().dollars, Some(4300.0));
    let also = find(&mut job, &path, IS);
    assert!(also.contains(&"still priced as Air handler, vertical: 1 line, $4,300.00; price it as found".to_string()), "{also:?}");
    // One row, with nothing left to measure on it, and the same dollars.
    let q = row(&mut job, &path).expect("the question stays");
    assert_eq!((q.dollars, q.lines, q.to_do().as_str()), (Some(4300.0), 1, ASK));
    assert!(q.values.is_empty());
    assert_eq!((vif(&mut job).riding, cost(&mut job)), (Some(4300.0), Some(4300.0)));
    // It is a question for the office and not for a tape: on the field's sheet it is under the rows; a sub is not sent it.
    let sheet = fieldsheet::make(&mut job);
    assert!(sheet.rows.iter().all(|r| !r.reference.contains("what it is")));
    assert!(sheet.left.iter().any(|l| l.why.contains(ON_IT.trim_start_matches('p'))), "the sheet says why it has no row");
    assert_eq!(vif(&mut job).to_verify_on(&path), None);
    // Saved and read again it is still asked.
    let (mut again, _) = file::load(&file::save(&mut job)).unwrap();
    assert_eq!(row(&mut again, &path).unwrap().to_do(), ASK);
    // Priced: it is gone.
    job.set_on_line(&path, "unit_cost", Some("Set and connected"), Some("$4,650"), Status::Known, "a made-up quote").unwrap();
    assert_eq!((row(&mut job, &path), cost(&mut job)), (None, Some(4650.0)));
}

#[test]
fn the_same_figure_with_a_new_source_ends_it_and_moves_nothing() {
    let (mut job, path) = unit();
    find(&mut job, &path, IS);
    assert_eq!(source_of(&mut job, &path, 0).0, Status::Assumed, "the price of another thing is not Known for this one");
    job.set_on_line(&path, "unit_cost", None, Some("$4,300"), Status::Known, "the same for either, says the yard").unwrap();
    assert_eq!((row(&mut job, &path), cost(&mut job)), (None, Some(4300.0)));
    assert_eq!(source_of(&mut job, &path, 0), (Status::Known, "the same for either, says the yard".to_string()));
}

#[test]
fn found_to_be_what_it_was_after_all_leaves_no_trace() {
    let (mut job, path) = unit();
    find(&mut job, &path, IS);
    // Found a third thing: it is still at the price of the first.
    let also = find(&mut job, &path, "Air handler, multi-position");
    assert!(also.iter().any(|a| a.starts_with("still priced as Air handler, vertical: 1 line, $4,300.00")), "{also:?}");
    let also = find(&mut job, &path, WAS);
    assert!(!also.iter().any(|a| a.contains("priced as")), "{also:?}");
    assert_eq!(row(&mut job, &path), None);
    assert_eq!(source_of(&mut job, &path, 0), (Status::Known, MADE_UP.to_string()));
}

#[test]
fn what_it_is_found_as_drawn_and_a_size_found_are_as_they_were() {
    let (mut job, path) = unit();
    let done = ed::measure(&mut job, &path, "what it is", Reading::Same, None, "J. Moss").unwrap();
    assert!(done.also.is_empty(), "{:?}", done.also);
    assert_eq!(row(&mut job, &path), None);
    let done = ed::measure(&mut job, &path, "height", Reading::Length("5 ft 2 in"), None, "J. Moss").unwrap();
    assert!(!done.also.iter().any(|a| a.contains("priced as")), "{:?}", done.also);
    assert_eq!((row(&mut job, &path), source_of(&mut job, &path, 0).1.as_str()), (None, MADE_UP));
}

/// The unit's price is a material's, $3,000.00, and a crew sets it: 8 hr at $95.00. $3,760.00 in all.
fn by_the_list() -> (Job, String) {
    let (mut job, path) = unit();
    job.remove_line(&path, "Set and connected").unwrap();
    for (name, at) in [(WAS, "$3,000"), (IS, "$3,300")] {
        job.add_material(name, "EA").unwrap();
        pricelist::set_price(&mut job, name, None, Some(at), Entered { status: Status::Known, source: "a made-up yard" }).unwrap();
    }
    job.add_line(&path, "The unit", "1", Some(Class::Material), false).unwrap();
    job.set_on_line(&path, "made_of", Some("The unit"), Some(WAS), Status::Known, MADE_UP).unwrap();
    job.add_line_in_hours(&path, "Set it", "1", Class::Labor, "8 hr/EA", Status::Known, MADE_UP).unwrap();
    job.set_on_line(&path, "unit_cost", Some("Set it"), Some("$95/hr"), Status::Known, MADE_UP).unwrap();
    assert_eq!(cost(&mut job), Some(3760.0), "{:?}", view::estimate(&mut job).lines);
    (job, path)
}

#[test]
fn a_line_priced_by_the_price_list_is_asked_till_it_is_made_of_what_was_found() {
    let (mut job, path) = by_the_list();
    let also = find(&mut job, &path, IS);
    assert!(also.contains(&"still priced as Air handler, vertical: 2 lines, $3,760.00; price it as found".to_string()), "{also:?}");
    assert_eq!(row(&mut job, &path).unwrap().dollars, Some(3760.0));
    // The old unit's own price moved in the list prices the old unit.
    pricelist::set_price(&mut job, WAS, None, Some("$3,100"), Entered { status: Status::Known, source: "a made-up yard, June" }).unwrap();
    assert_eq!(row(&mut job, &path).unwrap().dollars, Some(3860.0));
    // Made of what was found, by its name in the list: 3,300 + 760. A crew's hour is a crew's hour.
    job.set_on_line(&path, "made_of", Some("The unit"), Some(IS), Status::Known, MADE_UP).unwrap();
    assert_eq!((row(&mut job, &path), cost(&mut job)), (None, Some(4060.0)));
}

#[test]
fn the_lists_price_said_to_stand_ends_it() {
    let (mut job, path) = by_the_list();
    find(&mut job, &path, IS);
    let typed = job.set_on_line_priced(&path, "unit_cost", Some("The unit"), Some("$3,000"), Status::Known, "the same for either").unwrap().unwrap();
    assert!(typed.changed && typed.said.iter().any(|s| s == "the price stands for Air handler, horizontal"), "{:?}", typed.said);
    assert_eq!((row(&mut job, &path), cost(&mut job)), (None, Some(3760.0)));
}

#[test]
fn a_run_found_to_be_another_type_is_asked_too() {
    let (mut job, _) = unit();
    let level = view::elements(&mut job).into_iter().find(|e| e.kind == Kind::Storey).unwrap().path;
    let steel = ed::segment_type(&mut job, "Steel pipe", Kind::Pipe, "1 in", None, PLAN).unwrap();
    ed::segment_type(&mut job, "Copper pipe", Kind::Pipe, "1 in", None, PLAN).unwrap();
    let run = ed::runs(&mut job, &level, Kind::Pipe, &steel, &[[1.0, 1.0], [11.0, 1.0]], "8 ft", None, PLAN).unwrap().remove(0);
    job.add_line(&run, "Pipe", "true_length", Some(Class::Material), false).unwrap();
    job.set_on_line(&run, "unit_cost", Some("Pipe"), Some("$6"), Status::Known, MADE_UP).unwrap();
    // 10 LF at $6.00.
    let done = ed::measure(&mut job, &run, "type", Reading::Length("Copper pipe"), None, "J. Moss").unwrap();
    assert!(done.also.contains(&"still priced as Steel pipe: 1 line, $60.00; price it as found".to_string()), "{:?}", done.also);
    assert!(row(&mut job, &run).unwrap().to_do().contains("Priced as Steel pipe; found Copper pipe: price it."));
}

#[test]
fn a_copy_that_says_it_is_another_thing_leaves_the_old_price_said() {
    let (mut job, path) = unit();
    let (mut copy, _) = file::load(&copyback::copy_for(&mut job, "Reed Air (HVAC)").unwrap()).unwrap();
    measured::on_day(&mut copy, "2026-12-28", |c| ed::measure(c, &path, "what it is", Reading::Length(IS), None, "Reed Air")).unwrap();
    let taken = copyback::take(&mut job, &mut copy, &Which::All).unwrap();
    assert!(taken.notes.iter().any(|n| n.contains("still priced as Air handler, vertical: 1 line, $4,300.00; price it as found")), "{:?}", taken.notes);
    assert_eq!(row(&mut job, &path).unwrap().to_do(), ASK);
    assert_eq!(cost(&mut job), Some(4300.0));
    // The day it was measured came with it.
    let what = view::elements(&mut job).into_iter().find(|e| e.path == path).unwrap().rows.into_iter().find(|r| r.label == "what it is").unwrap();
    assert_eq!(measured::day_of(&mut job, &what).as_deref(), Some("2026-12-28"));
}

#[test]
fn a_copy_that_found_and_priced_it_ends_it() {
    let (mut job, path) = unit();
    let (mut copy, _) = file::load(&copyback::copy_for(&mut job, "Reed Air (HVAC)").unwrap()).unwrap();
    find(&mut copy, &path, IS);
    copy.set_on_line(&path, "unit_cost", Some("Set and connected"), Some("$4,650"), Status::Known, "Reed Air").unwrap();
    let taken = copyback::take(&mut job, &mut copy, &Which::All).unwrap();
    assert!(!taken.notes.iter().any(|n| n.contains("priced as")), "{:?}", taken.notes);
    assert_eq!((row(&mut job, &path), cost(&mut job)), (None, Some(4650.0)));
}

#[test]
fn the_estimate_written_out_says_it_on_the_line() {
    let (mut job, path) = unit();
    let note = |job: &mut Job| -> String { export::estimate_out(job, true).into_iter().flat_map(|s| s.rows).flatten().map(|c| format!("{c:?}\n")).collect() };
    assert!(!note(&mut job).contains("priced as"));
    find(&mut job, &path, IS);
    assert_eq!(note(&mut job).matches(ON_IT).count(), 1);
}

/// Made another assembly, its lines are what the found thing is priced by: nothing is left of the old price to ask about.
#[test]
fn given_another_assembly_it_is_asked_no_more() {
    let (mut job, path) = unit();
    tables::assemblies_in(&mut job, &building::shape::csv_rows(tables::STARTER_LIBRARY), None).unwrap();
    let e = job.find(&path).unwrap();
    job.world.entity_mut(e).remove::<Cost>();
    job.apply(&path, "Mechanical equipment", "me").unwrap();
    job.set_on_line(&path, "unit_cost", Some("Equipment, set and connected"), Some("$4,300"), Status::Known, MADE_UP).unwrap();
    assert!(find(&mut job, &path, IS).iter().any(|s| s.starts_with("still priced as Air handler, vertical: 1 line, $4,300.00")));
    assert!(row(&mut job, &path).unwrap().also.contains(&ASK.to_string()));
    job.change_assembly_said(&path, "Bought and set", Status::Known, "me").unwrap();
    assert!(row(&mut job, &path).is_none_or(|q| q.also.is_empty()));
}

/// Point 4: called by what it was, it is called what it is; a name of its own stays, and so does its price's mark.
#[test]
fn the_thing_is_named_as_found_and_its_price_is_no_surer() {
    let (mut job, path) = unit();
    assert!(find(&mut job, &path, IS).contains(&format!("it is called {IS} now")));
    assert_eq!(view::elements(&mut job).into_iter().find(|e| e.path == path).unwrap().name, IS);
    assert_eq!(source_of(&mut job, &path, 0).0, Status::Assumed);
    let (mut job, path) = unit();
    let e = job.find(&path).unwrap();
    job.world.get_mut::<Node>(e).unwrap().name = "Unit by the stairs".into();
    assert!(!find(&mut job, &path, IS).iter().any(|s| s.contains("it is called")));
    assert_eq!(view::elements(&mut job).into_iter().find(|e| e.path == path).unwrap().name, "Unit by the stairs");
}

/// Point 5: a thing that is not there keeps what it was drawn as, and is a question even where the plan had said it.
#[test]
fn not_there_is_a_note_and_unknown_is_nothing() {
    for known in [false, true] {
        for word in ["not there", "None", "not installed", "removed"] {
            let (mut job, path) = unit();
            if known {
                let e = job.find(&path).unwrap();
                job.world.get_mut::<Placed>(e).unwrap().what.status = Status::Known;
            }
            let done = ed::measure(&mut job, &path, "what it is", Reading::Length(word), None, "J. Moss").unwrap();
            assert_eq!(done.said, format!("{WAS}: noted \"{word}\"; it stays {WAS}, Assumed, still to verify"));
            assert_eq!(done.also, [format!("to take it out of the job: remove {path}")]);
            let q = row(&mut job, &path).unwrap();
            assert!(q.also.contains(&format!("On what it is, the field says \"{word}\" (J. Moss).")), "{:?}", q.also);
            assert_eq!(q.dollars, Some(4300.0));
        }
    }
    for word in ["unknown", "?", "N/A", "not known", " "] {
        let (mut job, path) = unit();
        job.derive();
        let before = file::save(&mut job);
        assert!(ed::measure(&mut job, &path, "what it is", Reading::Length(word), None, "J. Moss").unwrap_err().contains("nothing is changed"));
        assert!(file::save(&mut job) == before, "{word:?}");
    }
}

/// A wall with two windows of one type, their units bought by the each: one at its own price, one by the price list.
fn windows(name: &str) -> (Job, String, [String; 2]) {
    let mut job = Job::new("The windows (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "First floor", "0 ft", "9 ft", PLAN).unwrap();
    let wall = ed::wall_type_for(&mut job, "6 in", PLAN).unwrap();
    let wall = ed::walls(&mut job, &level, &wall, &[[0.0, 0.0], [30.0, 0.0]], false, ed::Top::Height("9 ft"), PLAN).unwrap().remove(0);
    let of = ed::opening_type(&mut job, name, Kind::Window, "5 ft", "5 ft", PLAN).unwrap();
    let both = ["5 ft", "15 ft"].map(|at| ed::opening(&mut job, &wall, Kind::Window, &of, ed::OnWall::Offset(at), "2 ft", PLAN).unwrap());
    for w in &both {
        job.add_line(w, "Window unit", "1", Some(Class::Material), false).unwrap();
        job.set_on_line(w, "unit_cost", Some("Window unit"), Some("$1,080"), Status::Known, MADE_UP).unwrap();
        job.add_line(w, "Trim", "1", Some(Class::Material), false).unwrap();
        job.set_on_line(w, "unit_cost", Some("Trim"), Some("$95"), Status::Known, MADE_UP).unwrap();
    }
    (job, of, both)
}

/// Point 6: a type measured to another size, wider or narrower, called by its size or not: each unit is asked its price, and its trim is
/// not. Measured back, or priced, it is asked no more.
#[test]
fn a_window_type_of_another_size_asks_each_units_price() {
    for (name, was, now) in [("Window 5 ft × 5 ft", "Window 5 ft × 5 ft", "Window 6 ft × 5 ft"), ("Picture window", "Picture window, 5 ft × 5 ft", "Picture window, 6 ft × 5 ft")] {
        let (mut job, of, both) = windows(name);
        let size = |job: &mut Job, to: &str| ed::measure(job, &of, "width", Reading::Length(to), None, "tape").unwrap();
        size(&mut job, "6 ft");
        for w in &both {
            let q = row(&mut job, w).unwrap();
            assert!(q.also.contains(&format!("Priced as {was}; now {now}: price it.")), "{:?}", q.also);
            let est = view::estimate(&mut job);
            let still = found_other::still_priced(&mut job, &est).into_iter().find(|s| s.path == *w).unwrap();
            assert_eq!((still.lines, still.dollars), (vec!["Window unit".to_string()], 1080.0));
        }
        job.set_on_line(&both[0], "unit_cost", Some("Window unit"), Some("$1,240"), Status::Known, "a made-up quote").unwrap();
        let asked = |job: &mut Job, w: &str| row(job, w).is_some_and(|q| q.also.iter().any(|s| s.ends_with("price it.")));
        assert!(!asked(&mut job, &both[0]) && asked(&mut job, &both[1]));
        size(&mut job, "5 ft");
        assert!(!asked(&mut job, &both[1]), "{:?}", source_of(&mut job, &both[1], 0));
        assert_eq!(source_of(&mut job, &both[1], 0), (Status::Known, MADE_UP.to_string()));
        assert!(asked(&mut job, &both[0]), "priced at 6 ft wide, and 5 ft again");
        size(&mut job, "4 ft");
        assert!(asked(&mut job, &both[1]), "narrower is asked too");
    }
}

/// Point 6 on a copy: the type measured there, and taken.
#[test]
fn a_window_type_measured_on_a_copy_asks_when_it_is_taken() {
    let (mut job, of, both) = windows("Window 5 ft × 5 ft");
    let mut copy = file::load(&copyback::copy_for(&mut job, "Reed Millwork (made up)").unwrap()).unwrap().0;
    ed::measure(&mut copy, &of, "width", Reading::Length("6 ft"), None, "tape").unwrap();
    copyback::take(&mut job, &mut copy, &Which::All).unwrap();
    for w in &both {
        assert!(row(&mut job, w).unwrap().also.contains(&"Priced as Window 5 ft × 5 ft; now Window 6 ft × 5 ft: price it.".to_string()));
    }
}
