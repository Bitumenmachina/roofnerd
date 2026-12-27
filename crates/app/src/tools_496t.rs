//! Contract 496T: several picked and one refused after others went; a run's size typed on its panel. The figures are those of
//! `demos/teeoff.md` and `demos/teeoffw.md`.

use buildos_world::building::Segment;
use buildos_world::components::{Footprint, Rise};
use buildos_world::solve;

use super::*;

const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

/// Two ducts at $10.00/LF, 12 and 30 LF, and a hip roof: the job, the ducts, a plane of the roof (which is not taken out alone).
fn job() -> (Doc, String, String, String) {
    let mut doc = crate::build_doc("/nonexistent/w496t.json".to_string(), None).expect("a new job");
    let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
    let of = ed::segment_type(&mut doc.job, "6 in round", Kind::Duct, "6 in", None, HOW).expect("a type");
    let run = |doc: &mut Doc, y: f64, long: f64| {
        let run = ed::runs(&mut doc.job, &level, Kind::Duct, &of, &[[0.0, y], [long, y]], "8 ft", None, HOW).expect("a run").remove(0);
        doc.job.add_line(&run, "Duct", "true_length", Some(buildos_world::Class::Material), false).expect("a line");
        doc.job.set_on_line(&run, "unit_cost", Some("Duct"), Some("10"), Status::Known, "made-up").expect("a price");
        run
    };
    let (a, b) = (run(&mut doc, 5.0, 12.0), run(&mut doc, 12.0, 30.0));
    let known = |x| Val { value: Some(x), unit: units::PITCH.into(), status: Status::Known, source: "made-up plan".to_string() };
    let (len, unit) = units::parse_length("9 ft").expect("a height");
    let footprint = Footprint {
        overhang: None,
        height_above_plate: None,
        edges: (0..4).map(|_| known(Rise::Pitch(6.0))).collect(),
        points: Val { value: Some(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 24.0], [0.0, 24.0]]), unit: units::FT.into(), status: Status::Known, source: "made-up plan".to_string() },
        eave_height: Val { value: Some(len), unit: unit.into(), status: Status::Known, source: "made-up plan".to_string() },
    };
    let (roof, _) = solve::new_roof(&mut doc.job, "roof", footprint).expect("a roof");
    let under: Vec<String> = doc.job.children()[&roof].values().cloned().collect();
    let plane = under.into_iter().find(|p| doc.job.kind(p) == Some(Kind::RoofPlane)).expect("a plane");
    doc.job.derive();
    doc.carried = buildos_world::view::carried_now(&mut doc.job);
    (doc, a, b, plane)
}

fn job_cost(doc: &mut Doc) -> Option<f64> {
    doc.job.derive();
    buildos_world::view::estimate(&mut doc.job).job_cost.value
}

/// The first duct goes, $120.00 with it; the plane is refused; the second duct is not tried. One line each, and one Undo puts
/// back the one duct that went.
#[test]
fn what_went_what_was_refused_and_what_was_not_tried_are_said() {
    let (mut doc, a, b, plane) = job();
    assert_eq!(job_cost(&mut doc), Some(420.0));
    let before = buildos_world::file::save(&mut doc.job);
    (doc.together, doc.selected) = (vec![b.clone(), plane.clone()], Some(a.clone()));
    delete(&mut doc);
    let lines: Vec<&str> = doc.message.lines().collect();
    assert_eq!(lines.len(), 3, "{}", doc.message);
    assert!(lines[0].starts_with(&format!("Deleted 1 thing: {a}. 1 ")) && lines[0].ends_with(" went with it: $120.00 is out of the job cost."), "{}", lines[0]);
    assert!(lines[1].starts_with(&format!("Not deleted: {plane} is solved from ")), "{}", lines[1]);
    assert_eq!(lines[2], format!("Not tried: {b}."));
    assert!(doc.tone == Tone::Warned);
    assert!(doc.job.find(&a).is_none() && doc.job.find(&b).is_some() && doc.job.find(&plane).is_some());
    assert_eq!(job_cost(&mut doc), Some(300.0));
    doc.draw.history.record("deleted it", before.clone(), &mut doc.job);
    doc.draw.history.undo(&mut doc.job).expect("one step back");
    assert!(buildos_world::file::save(&mut doc.job) == before, "the job is not the one before the delete");
}

/// The refused one last: nothing was left untried, and nothing is said of any.
#[test]
fn the_last_one_refused_leaves_nothing_untried() {
    let (mut doc, a, b, plane) = job();
    (doc.together, doc.selected) = (vec![plane.clone(), b.clone()], Some(a.clone()));
    delete(&mut doc);
    assert!(doc.message.starts_with(&format!("Deleted 2 things: {a}, {b}. ")) && doc.message.contains(&format!("\nNot deleted: {plane} is solved from ")), "{}", doc.message);
    assert!(!doc.message.contains("Not tried"), "{}", doc.message);
}

/// The first one refused: nothing went, and what was not tried is said too.
#[test]
fn the_first_one_refused_says_what_was_not_tried() {
    let (mut doc, a, b, plane) = job();
    (doc.together, doc.selected) = (vec![b.clone(), a.clone()], Some(plane.clone()));
    delete(&mut doc);
    assert!(doc.message.starts_with(&format!("Can't delete them: {plane} is solved from ")) && doc.message.ends_with(&format!("\nNot tried: {a}, {b}.")), "{}", doc.message);
    assert!(doc.tone == Tone::Refused);
    assert_eq!(job_cost(&mut doc), Some(420.0));
}

/// A size typed on a run's panel is the run's from then on, Assumed, as every size typed in the window is; it is no
/// measurement. One that is no size is refused and the run stays as it was.
#[test]
fn a_runs_size_typed_on_its_panel_is_assumed() {
    let (mut doc, a, b, _) = job();
    doc.measuring = Some((a.clone(), "size".to_string(), true));
    measured(&mut doc, "8 in round");
    assert!(doc.message.contains("size is 8 in round, Assumed (it was 6 in round, Known: made-up plan)"), "{}", doc.message);
    let of = |doc: &mut Doc, path: &str| {
        let e = doc.job.find(path).expect("the run");
        let t = doc.job.world.get::<Segment>(e).expect("its line").type_name.clone();
        let e = doc.job.find(t.value.as_deref().expect("a type")).expect("the type");
        (doc.job.world.get::<buildos_world::SegmentType>(e).expect("a size").round_ft().map(|d| (d * 12.0 * 1000.0).round() / 1000.0), t.status)
    };
    assert_eq!(of(&mut doc, &a), (Some(8.0), Status::Assumed));
    assert_eq!(of(&mut doc, &b), (Some(6.0), Status::Known), "the other duct of that size is as it was");
    doc.measuring = Some((a.clone(), "size".to_string(), true));
    measured(&mut doc, "10");
    assert!(doc.tone == Tone::Refused && doc.message.contains("has no unit"), "{}", doc.message);
    assert_eq!(of(&mut doc, &a), (Some(8.0), Status::Assumed));
}
