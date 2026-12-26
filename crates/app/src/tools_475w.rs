//! Contract 475W: a wall drawn inside the house is offered the job's partition, until a person picks on the card.

use super::*;

const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

/// A house 24 ft by 16 ft outside, 6 in walls, 9 ft high, drawn as the card offers it; with the starter's assemblies.
fn house(starter: bool) -> Doc {
    let mut doc = crate::build_doc("/nonexistent/w475w-test.json".to_string(), None).expect("a new job");
    if !starter {
        doc.job = buildos_world::Job::new("made up", "test", "test");
        doc.draw.priced.clear();
    }
    let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
    doc.job.derive();
    doc.show.storey = Some(level);
    doc.draw.tool = Some(Tool::Wall);
    doc.draw.settings.insert("Wall", vec!["6 in".to_string(), "9 ft".to_string()]);
    clicked(&mut doc, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0], [0.0, 0.0]]);
    doc.draw.picked.clear();
    doc
}

fn clicked(doc: &mut Doc, at: &[[f64; 2]]) {
    for p in at {
        pick(doc, *p, None);
        assert!(!doc.message.starts_with("Can't"), "{}", doc.message);
    }
}

/// What each wall is priced as, in the order drawn.
fn priced(doc: &mut Doc) -> Vec<String> {
    let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Wall)>();
    let mut v: Vec<(String, String)> = q.iter(&doc.job.world).map(|(n, w)| (n.path.clone(), w.type_name.value.clone().expect("a type"))).collect();
    v.sort();
    v.into_iter().map(|(_, t)| doc.job.find(&t).and_then(|e| doc.job.world.get::<buildos_world::WallType>(e)?.priced_as.clone()).unwrap_or_default()).collect()
}

fn reads(doc: &mut Doc, at: [f64; 2]) -> Option<String> {
    doc.draw.ahead = Some(wall_ahead(doc, at));
    let sizes = doc.draw.settings.get("Wall").cloned().expect("its sizes");
    card_reads(doc, Tool::Wall, &sizes).expect("the card reads")
}

const OUTSIDE: &str = "Exterior wall, 2x6, lap siding";
const PARTITION: &str = "Interior partition, 2x6";

#[test]
fn a_wall_across_the_house_is_the_jobs_partition() {
    let mut doc = house(true);
    assert_eq!(reads(&mut doc, [12.0, 8.0]).as_deref(), Some(PARTITION), "the card shows it before the first click");
    assert_eq!(reads(&mut doc, [40.0, 8.0]).as_deref(), Some(OUTSIDE), "outside it reads as it did");
    clicked(&mut doc, &[[12.0, 0.0], [12.0, 16.0]]);
    assert!(doc.message.contains(&format!("priced as \"{PARTITION}\"")), "{}", doc.message);
    // Beside the house, and from the house out: as offered before.
    doc.draw.picked.clear();
    clicked(&mut doc, &[[24.0, 8.0], [34.0, 8.0]]);
    assert_eq!(priced(&mut doc), [OUTSIDE, OUTSIDE, OUTSIDE, OUTSIDE, PARTITION, OUTSIDE]);
    // By a person's own Face inside, the same type.
    set_by(&mut doc, true);
    doc.draw.picked.clear();
    clicked(&mut doc, &[[6.0, 0.5], [6.0, 15.5]]);
    assert_eq!(priced(&mut doc)[6], PARTITION, "{}", doc.message);
}

#[test]
fn a_pick_is_kept_inside_until_the_tool_is_put_away() {
    let mut doc = house(true);
    card_priced_as(&mut doc, Tool::Wall, Some(OUTSIDE.to_string()));
    assert_eq!(reads(&mut doc, [12.0, 8.0]).as_deref(), Some(OUTSIDE));
    clicked(&mut doc, &[[12.0, 0.0], [12.0, 16.0]]);
    assert!(doc.message.contains(&format!("priced as \"{OUTSIDE}\"")), "{}", doc.message);
    start(&mut doc, Tool::Wall);
    doc.entry = None;
    doc.draw.tool = Some(Tool::Wall);
    clicked(&mut doc, &[[6.0, 0.0], [6.0, 16.0]]);
    assert_eq!(priced(&mut doc)[4..], [OUTSIDE, PARTITION]);
}

#[test]
fn a_thin_wall_inside_is_the_2x4_partition_and_the_jobs_own_goes_first() {
    let mut doc = house(true);
    doc.draw.settings.insert("Wall", vec!["4 1/2 in".to_string(), "9 ft".to_string()]);
    clicked(&mut doc, &[[12.0, 0.0], [12.0, 16.0]]);
    assert_eq!(priced(&mut doc)[4], "Interior partition, 2x4");
    // A 6 in partition type of the job's own, priced as the 2x4 one: that is the job's partition at 6 in.
    ed::wall_type_priced(&mut doc.job, "6 in", Some("Interior partition, 2x4"), HOW).expect("a type");
    doc.draw.settings.insert("Wall", vec!["6 in".to_string(), "9 ft".to_string()]);
    assert_eq!(reads(&mut doc, [6.0, 8.0]).as_deref(), Some("Interior partition, 2x4"));
}

#[test]
fn a_job_with_no_partition_draws_as_before_and_says_so() {
    let mut doc = house(false);
    assert_eq!(reads(&mut doc, [12.0, 8.0]), None);
    clicked(&mut doc, &[[12.0, 0.0], [12.0, 16.0]]);
    assert!(doc.message.contains("This job has no partition type."), "{}", doc.message);
    assert_eq!(priced(&mut doc), ["", "", "", "", ""]);
    doc.draw.picked.clear();
    clicked(&mut doc, &[[24.0, 8.0], [34.0, 8.0]]);
    assert!(!doc.message.contains("partition"), "{}", doc.message);
}
