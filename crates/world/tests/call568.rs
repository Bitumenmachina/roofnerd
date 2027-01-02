//! Call 568 (contract 543M ruling 2): a reading makes Known the thing it was read on. One duct's width read gives that duct a type
//! of its own size; the others of the type it had stay as they were, each still a question. A reading on the type itself, as a row
//! of the field's sheet that stands for several is, is taken for every one of them and names them. Every name and figure is made up.

use buildos_world::editing::{measure, Reading};
use buildos_world::value::Status;
use buildos_world::{fieldsheet, sample, Job, Node, Segment, SegmentType};

const OLD: &str = "Duct 20 in × 10 in, assumed";
const JM: &str = "JM, tape";

fn house() -> Job {
    let mut job = sample::house_priced();
    job.derive();
    job
}

fn type_path(job: &mut Job, name: &str) -> String {
    let mut q = job.world.query::<(&Node, &SegmentType)>();
    q.iter(&job.world).find(|(n, _)| n.name == name).map(|(n, _)| n.path.clone()).unwrap_or_else(|| panic!("no type {name}"))
}

fn runs_of(job: &mut Job, of: &str) -> Vec<String> {
    let mut q = job.world.query::<(&Node, &Segment)>();
    let mut all: Vec<String> = q.iter(&job.world).filter(|(_, s)| s.type_name.value.as_deref() == Some(of)).map(|(n, _)| n.path.clone()).collect();
    all.sort();
    all
}

fn section(job: &mut Job, path: &str) -> (SegmentType, String) {
    let e = job.find(path).unwrap_or_else(|| panic!("no {path}"));
    (job.world.get::<SegmentType>(e).cloned().unwrap(), job.world.get::<Node>(e).unwrap().name.clone())
}

fn type_of(job: &mut Job, run: &str) -> String {
    let e = job.find(run).unwrap();
    job.world.get::<Segment>(e).unwrap().type_name.value.clone().unwrap()
}

fn near(a: Option<f64>, inches: f64) -> bool {
    a.is_some_and(|a| (a - inches / 12.0).abs() < 1.0e-9)
}

#[test]
fn one_duct_read_is_the_only_one_known() {
    let mut job = house();
    let old = type_path(&mut job, OLD);
    let runs = runs_of(&mut job, &old);
    assert_eq!(runs.len(), 3, "the sample's return has three pieces of this size");
    let done = measure(&mut job, &runs[0], "width", Reading::Length("18 in"), None, JM).unwrap();
    assert!(done.said.contains("width is 18 in, measured (it was 20 in, Assumed"), "{}", done.said);
    assert!(done.also.iter().any(|l| l == "it is duct 18 in × 10 in now, a type of its own"), "{:?}", done.also);
    assert!(done.also.iter().any(|l| l == "2 ducts stay Duct 20 in × 10 in, assumed, as they were: return riser, piece 2 of 2; first-floor return"), "{:?}", done.also);
    assert!(done.also.iter().any(|l| l == "its depth is still to measure"), "{:?}", done.also);
    // The one read: 18 in Known from the reading, and its depth as it was.
    let own = type_of(&mut job, &runs[0]);
    assert_ne!(own, old);
    let (s, name) = section(&mut job, &own);
    assert_eq!(name, "duct 18 in × 10 in");
    assert!(near(s.width.feet(), 18.0) && s.width.status == Status::Known && s.width.source.contains(JM), "{:?}", s.width);
    let depth = s.depth.expect("a rectangular duct");
    assert!(near(depth.feet(), 10.0) && depth.status == Status::Assumed, "{depth:?}");
    // The others: of the type they had, as sure as they were.
    assert_eq!(runs_of(&mut job, &old), runs[1..].to_vec());
    let (t, _) = section(&mut job, &old);
    assert!(near(t.width.feet(), 20.0) && t.width.status == Status::Assumed, "{:?}", t.width);
}

#[test]
fn the_others_are_still_asked_and_the_one_read_is_asked_only_what_is_left() {
    let mut job = house();
    let old = type_path(&mut job, OLD);
    let runs = runs_of(&mut job, &old);
    measure(&mut job, &runs[0], "width", Reading::Length("18 in"), None, JM).unwrap();
    let table = fieldsheet::make(&mut job).table();
    let asks = |item: &str, ask: &str| table.iter().filter(|r| r.len() > 9 && r[1] == item && r[2].contains(ask)).map(|r| r[2].clone()).collect::<Vec<_>>();
    let width = asks(OLD, "its width");
    assert_eq!(width.len(), 1, "{width:?}");
    assert!(width[0].contains("It stands for 2 ducts"), "{width:?}");
    assert!(asks("duct 18 in × 10 in", "its width").is_empty(), "a width that was read is not asked again");
    assert_eq!(asks("duct 18 in × 10 in", "its depth").len(), 1, "its depth was not read");
}

#[test]
fn a_second_duct_read_the_same_takes_the_first_ones_type() {
    let mut job = house();
    let old = type_path(&mut job, OLD);
    let runs = runs_of(&mut job, &old);
    measure(&mut job, &runs[0], "width", Reading::Length("18 in"), None, JM).unwrap();
    let done = measure(&mut job, &runs[1], "width", Reading::Length("18 in"), None, JM).unwrap();
    assert!(done.also.iter().any(|l| l == "it is duct 18 in × 10 in now"), "{:?}", done.also);
    assert!(done.also.iter().any(|l| l.starts_with("1 duct stays Duct 20 in × 10 in, assumed, as it was: ")), "{:?}", done.also);
    assert_eq!(type_of(&mut job, &runs[1]), type_of(&mut job, &runs[0]));
    // The last of a type is the type: it is read in place.
    measure(&mut job, &runs[2], "width", Reading::Length("18 in"), None, JM).unwrap();
    assert_eq!(type_of(&mut job, &runs[2]), old);
    let (t, _) = section(&mut job, &old);
    assert!(near(t.width.feet(), 18.0) && t.width.status == Status::Known, "{:?}", t.width);
}

#[test]
fn a_reading_on_the_type_is_for_every_one_and_names_them() {
    let mut job = house();
    let old = type_path(&mut job, OLD);
    let runs = runs_of(&mut job, &old);
    let done = measure(&mut job, &old, "width", Reading::Length("18 in"), None, JM).unwrap();
    let line = done.also.iter().find(|l| l.contains("of this type and changed with it")).unwrap_or_else(|| panic!("{:?}", done.also));
    assert_eq!(line, "3 ducts are of this type and changed with it: return riser (2 pieces); first-floor return");
    assert_eq!(runs_of(&mut job, &old), runs, "all three are still of it");
    let (t, _) = section(&mut job, &old);
    assert!(near(t.width.feet(), 18.0) && t.width.status == Status::Known, "{:?}", t.width);
}

#[test]
fn a_round_run_has_no_depth_to_read() {
    let mut job = house();
    let mut q = job.world.query::<(&Node, &Segment)>();
    let pipe = q.iter(&job.world).find(|(n, _)| n.path.starts_with("pipe-")).map(|(n, _)| n.path.clone()).expect("the sample has pipe");
    let before = buildos_world::file::save(&mut job);
    let why = measure(&mut job, &pipe, "depth", Reading::Length("2 in"), None, JM).unwrap_err();
    assert!(why.contains("has no entered value called \"depth\""), "{why}");
    assert_eq!(buildos_world::file::save(&mut job), before);
}
