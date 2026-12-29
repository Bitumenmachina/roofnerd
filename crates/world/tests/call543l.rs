//! Call 543, contract 543L: a line changed on the sheet. Worked by hand in demos/linechanged.md. Every name and dollar is made up.

use buildos_world::components::{Condition, Cost};
use buildos_world::editing::{self as ed, Entered, Top};
use buildos_world::export::{estimate_out, Out};
use buildos_world::{file, line_changed, sample, solve, view, Job, Kind, Node, Rise, Status};
use std::collections::BTreeMap;

mod common;

const HOW: &str = "a made-up plan";
const STUDS: &str = "Studs, 2x6 at 16 in";

fn how() -> Entered<'static> {
    Entered { status: Status::Known, source: HOW }
}

type Rows = BTreeMap<(String, String), (Option<f64>, Option<f64>)>;

/// Every line of the job: its thing and name, what is priced and what it comes to.
fn rows(job: &mut Job) -> Rows {
    view::estimate(job).lines.iter().map(|l| ((l.path.clone(), l.description.clone()), (l.priced.value, l.amount.value))).collect()
}

fn cost(job: &mut Job) -> f64 {
    view::estimate(job).job_cost.value.unwrap()
}

fn is(x: f64, by_hand: f64, what: &str) {
    assert!((x - by_hand).abs() < 0.005, "{what}: {x}, by hand {by_hand}");
}

/// The assembled sample with each assembly of the starter library on something: those the house does not use go on the first
/// thing of their kind, with a beam, a post, a pad, a low-slope area and a gable roof drawn for those it has none of.
fn every_assembly() -> Job {
    let mut job = sample::house_assembled();
    let level = job.world.query::<(&Node, &Kind)>().iter(&job.world).find(|(n, k)| **k == Kind::Storey && n.name == "first floor").unwrap().0.path.clone();
    let of = |job: &mut Job, name: &str, kind: Kind| ed::framing_type(job, name, kind, "12 in", Some("12 in"), None, how()).unwrap();
    let beam = of(&mut job, "A made-up beam", Kind::Beam);
    ed::beams(&mut job, &level, &beam, &[[100.0, 0.0], [116.0, 0.0]], "9 ft", how()).unwrap();
    let post = of(&mut job, "A made-up post", Kind::Post);
    ed::post(&mut job, &level, &post, [100.0, 0.0], Some("8 ft"), Some("0 ft"), how()).unwrap();
    let pad = of(&mut job, "A made-up pad", Kind::PadFooting);
    ed::pad(&mut job, &level, &pad, [100.0, 0.0], "12 in", "-1 ft", how()).unwrap();
    ed::low_slope(&mut job, "A made-up porch", &[[100.0, 20.0], [120.0, 20.0], [120.0, 30.0], [100.0, 30.0]], "1/4:12", "11 ft", how()).unwrap();
    let rises = [Rise::Pitch(6.0), Rise::Gable, Rise::Pitch(6.0), Rise::Gable];
    let shed = common::footprint(vec![[100.0, 40.0], [120.0, 40.0], [120.0, 52.0], [100.0, 52.0]], &rises, 10.0);
    solve::new_roof(&mut job, "A made-up shed roof", shed).unwrap();
    let of: Vec<(String, Kind, Option<String>)> = job.world.query::<(&Node, &Kind, Option<&Condition>)>().iter(&job.world).map(|(n, k, c)| (n.path.clone(), *k, c.and_then(|c| c.0.value.clone()))).collect();
    let table = buildos_world::tables::assemblies_out(&mut job);
    let mut on: BTreeMap<String, String> = BTreeMap::new();
    for row in table.iter().skip(1) {
        on.insert(row[0].clone(), row[1].clone());
    }
    let mut taken: Vec<String> = Vec::new();
    let mut none: Vec<String> = Vec::new();
    for (assembly, goes_on) in on {
        if of.iter().any(|(_, _, c)| c.as_deref() == Some(assembly.as_str())) {
            continue;
        }
        let kinds: Vec<&str> = goes_on.split(", ").collect();
        // One more thing of the kind, on which nothing else was put here.
        let Some((path, ..)) = of.iter().find(|(p, k, _)| kinds.contains(&format!("{k:?}").as_str()) && !taken.contains(p)) else {
            none.push(format!("{assembly:?} goes on {goes_on}"));
            continue;
        };
        taken.push(path.clone());
        job.change_assembly(path, &assembly, Status::Known, HOW).unwrap_or_else(|why| panic!("{assembly} on {path}: {why}"));
    }
    assert!(none.is_empty(), "the house has nothing for: {none:#?}");
    job.derive();
    job
}

/// Ruling 1: the first line of every thing is taken off, then the second of every thing, and so on: every pair of lines of every
/// assembly, and each time the lines that stay are what they were.
#[test]
fn a_line_taken_off_changes_no_other_line() {
    let mut job = every_assembly();
    let before = rows(&mut job);
    let things: Vec<(String, Cost)> = job.world.query::<(&Node, &Cost)>().iter(&job.world).filter(|(_, c)| !c.lines.is_empty()).map(|(n, c)| (n.path.clone(), c.clone())).collect();
    let most = things.iter().map(|(_, c)| c.lines.len()).max().unwrap();
    let mut tried = 0;
    let mut moved: Vec<String> = Vec::new();
    for at in 0..most {
        let mut off: Vec<(String, String)> = Vec::new();
        for (path, c) in &things {
            if let Some(l) = c.lines.get(at) {
                job.remove_line(path, &l.description).unwrap();
                off.push((path.clone(), l.description.clone()));
            }
        }
        tried += off.len();
        job.derive();
        let now = rows(&mut job);
        assert_eq!(now.len() + off.len(), before.len());
        for (line, is) in &now {
            if *is != before[line] {
                moved.push(format!("{line:?} was {:?} and is {is:?} with {:?} off", before[line], things.iter().find(|t| t.0 == line.0).and_then(|t| t.1.lines.get(at)).map(|l| l.description.as_str())));
            }
        }
        for (path, c) in &things {
            let e = job.find(path).unwrap();
            job.world.entity_mut(e).insert(c.clone());
        }
    }
    assert!(moved.is_empty(), "{} moved: {:#?}", moved.len(), &moved[..moved.len().min(20)]);
    assert_eq!(tried, before.len(), "every line was taken off once");
    job.derive();
    assert!(rows(&mut job) == before, "put back, every line is as it was");
}

/// 57 studs at $6.85 are $390.45, and the wall's plates, headers and sills are the wall's; the line put back comes to the cent.
#[test]
fn studs_off_the_south_wall() {
    let mut job = sample::house_assembled();
    let was = cost(&mut job);
    let before = rows(&mut job);
    let e = job.find("wall-0010").unwrap();
    let held = job.world.get::<Cost>(e).unwrap().clone();
    job.remove_line("wall-0010", STUDS).unwrap();
    job.derive();
    is(was - cost(&mut job), 390.45, "the job cost fell");
    // Through the file: what is saved without the line reads back the same.
    let text = file::save(&mut job);
    let (mut again, _) = file::load(&text).unwrap();
    is(was - cost(&mut again), 390.45, "from its file, the job cost fell");
    job.world.entity_mut(e).insert(held);
    job.derive();
    is(cost(&mut job), was, "put back");
    assert!(rows(&mut job) == before);
}

/// Four walls about a room 20 ft by 10 ft, 8 ft high, 6 in thick, with nothing on them; and a partition. The drawn line is the
/// outside face's: the short wall is 10 ft on it.
fn walls() -> (Job, String, String) {
    let mut job = Job::new("A made-up shed", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "8 ft", how()).unwrap();
    let six = ed::wall_type(&mut job, "Outside, 6 in", "6 in", how()).unwrap();
    let four = ed::wall_type(&mut job, "Partition, 4 in", "4 in", how()).unwrap();
    ed::walls(&mut job, &level, &six, &[[0.25, 0.25], [19.75, 0.25], [19.75, 9.75], [0.25, 9.75]], true, Top::Height("8 ft"), how()).unwrap();
    let inner = ed::walls(&mut job, &level, &four, &[[8.0, 0.25], [8.0, 9.75]], false, Top::Height("8 ft"), how()).unwrap();
    job.derive();
    // The short wall on the east.
    let q: Vec<String> = job.world.query::<(&Node, &Kind)>().iter(&job.world).filter(|(_, k)| **k == Kind::Wall).map(|(n, _)| n.path.clone()).collect();
    let mut q = q;
    q.sort();
    (job, q[1].clone(), inner[0].clone())
}

fn element(job: &mut Job, path: &str) -> view::PricedElement {
    view::pricing(job).elements.into_iter().find(|e| e.path == path).unwrap()
}

/// Ruling 3: 10 ft by 8 ft outside is 80 SF, and at $50.00 $4,000.00; a line of $400.00 on it is $5.00 a SF of the same 80. The
/// partition is on the figure its lines read, `net_area`.
#[test]
fn a_walls_allowance_is_on_the_area_its_lines_read() {
    let (mut job, short, inner) = walls();
    job.set_on_line(&short, "allowance", None, Some("50"), Status::Known, HOW).unwrap();
    job.add_line(&short, "Panels", "net_area", None, false).unwrap();
    job.set_on_line(&short, "unit_cost", Some("Panels"), Some("5"), Status::Known, HOW).unwrap();
    job.set_on_line(&inner, "allowance", None, Some("50"), Status::Known, HOW).unwrap();
    job.derive();
    let e = element(&mut job, &short);
    let (name, unit, area) = e.figure.clone().unwrap();
    assert_eq!((name.as_str(), unit.as_str()), ("outside_net_area", "SF"));
    is(area.value.unwrap(), 80.0, "the outside wall's area");
    is(e.allowance.unwrap().value.unwrap(), 4000.0, "its allowance");
    is(e.detail_rate.unwrap().value.unwrap(), 5.0, "its line's rate");
    let e = element(&mut job, &inner);
    let (name, _, area) = e.figure.clone().unwrap();
    assert_eq!(name, "net_area");
    is(e.allowance.unwrap().value.unwrap(), area.value.unwrap() * 50.0, "the partition's");
}

/// Ruling 4: siding hung at 30 SF an hour. A plain 24 is asked which; 24 hr are 24 hr at the crew's $54.00: $1,296.00, saved and
/// read back; 30 after it is hours; a formula in SF put on again waits for a production rate.
#[test]
fn hours_typed_on_a_line_in_hours() {
    let mut job = sample::house_assembled();
    let hang = "Hang the siding";
    let on = |job: &mut Job| view::estimate(job).lines.into_iter().find(|l| l.path == "wall-0010" && l.description == hang).unwrap();
    let was = on(&mut job);
    let why = job.set_formula("wall-0010", Some(hang), "24", &[], Status::Known, "a tape").unwrap_err();
    assert!(why.contains("24 SF of work, or 24 hr") && why.contains("30 SF/hr") && !why.contains('\n'), "{why}");
    let text = file::save(&mut job);
    job.set_formula("wall-0010", Some(hang), "24 SF", &[], Status::Known, "a tape").unwrap();
    job.derive();
    is(on(&mut job).amount.value.unwrap(), 43.20, "24 SF at 30 SF/hr are 0.8 hr, at $54.00");
    let (mut job, _) = file::load(&text).unwrap();
    job.set_formula("wall-0010", Some(hang), "24 hr", &[], Status::Known, "a tape").unwrap();
    job.derive();
    let text = file::save(&mut job);
    let (mut job, report) = file::load(&text).unwrap();
    assert!(report.stale.is_empty());
    let now = on(&mut job);
    assert_eq!((now.priced.value, now.priced.unit.as_str(), now.rate_said()), (Some(24.0), "hr", None));
    is(now.amount.value.unwrap(), 1296.0, "24 hr at $54.00");
    let said = line_changed::hours_said(Some(&was), &now).unwrap();
    assert_eq!(said, "the line's hours are 24 hr, as typed; they were 7.5833 hr, worked at 30 SF/hr, and that production rate no longer works them");
    job.set_formula("wall-0010", Some(hang), "30", &[], Status::Assumed, "a guess").unwrap();
    job.derive();
    is(on(&mut job).amount.value.unwrap(), 1620.0, "30 hr at $54.00");
    job.set_formula("wall-0010", Some(hang), "net_area", &[], Status::Known, "a tape").unwrap();
    job.derive();
    let now = on(&mut job);
    assert!(now.priced.value.is_none() && now.amount.note.contains("no production rate"), "{:?}", now.amount);
    job.set_on_line("wall-0010", "order", Some(hang), Some("40 SF/hr"), Status::Known, "a tape").unwrap();
    job.derive();
    is(on(&mut job).amount.value.unwrap(), 452.25, "335 SF at 40 SF/hr are 8.375 hr, at $54.00");
}

/// Ruling 5: the south wall's net area is 330 SF on its center line and 335 SF outside.
#[test]
fn a_formula_put_in_the_outside_faces_figures_is_said() {
    let mut job = sample::house_assembled();
    let line = Some("Batt insulation");
    job.set_formula("wall-0010", line, "net_area", &[], Status::Known, HOW).unwrap();
    job.derive();
    assert_eq!(line_changed::outside_said(&mut job, "wall-0010", line, "net_area").as_deref(), Some("net_area on an outside wall is its outside face: outside_net_area, 335 SF"));
    assert_eq!(line_changed::outside_said(&mut job, "wall-0010", line, "outside_net_area"), None);
}

/// Ruling 6, by a price list's own test: 9,500 is 1,000 times 9.50; twice is far and just under it is not; half is, and nothing is
/// far from no price.
#[test]
fn a_price_far_from_the_one_it_replaces() {
    let far = |x: f64, was: f64| line_changed::far_said("Pipe", Some((x, "$/LF")), Some((was, "$/LF")));
    assert_eq!(far(9500.0, 9.5).as_deref(), Some("Pipe: $9,500.00/LF is 1,000 times the job's $9.50/LF"));
    assert_eq!(far(4.75, 9.5).as_deref(), Some("Pipe: $4.75/LF is half of the job's $9.50/LF"));
    assert!(far(19.0, 9.5).is_some() && far(18.99, 9.5).is_none() && far(9.75, 9.5).is_none() && far(0.0, 9.5).is_none());
    assert!(line_changed::far_said("Pipe", Some((5.0, "$/LF")), None).is_none());
}

/// Ruling 7: $100.00 a foot on 10 ft is $1,000.00, and on 80 SF that is $12.50 a SF.
#[test]
fn an_allowance_typed_by_the_foot_of_a_wall() {
    let (mut job, short, _) = walls();
    let why = job.set_on_line(&short, "allowance", None, Some("$100/LF"), Status::Known, HOW).unwrap_err();
    assert_eq!(why, "an allowance on a wall is by the SF: $100.00/LF on 10 LF is $1,000.00, and on its 80 SF that is $12.50/SF: type that");
}

/// Ruling 9: the recap's counts of lines with no price, and its hours, are formulas and come to the job's own.
#[test]
fn the_recap_counts_its_lines_with_no_price() {
    let mut job = sample::house_assembled();
    let studs = |job: &mut Job| {
        let e = job.find("wall-0010").unwrap();
        let at = job.world.get::<Cost>(e).unwrap().lines.iter().position(|l| l.description == "Lap siding").unwrap();
        let mut c = job.world.get::<Cost>(e).unwrap().clone();
        c.lines[at].made_of = None;
        c.lines[at].unit_cost.value = None;
        c.lines[at].unit_cost.unit = "$/SF".into();
        c.lines[at].unit_cost.status = Status::Unknown;
        c.lines[at].unit_cost.source = "no price entered".into();
        c.lines[at].order = None;
        job.world.entity_mut(e).insert(c);
        job.derive();
    };
    let count = |job: &mut Job, row: &str| {
        let sheets = estimate_out(job, true);
        let recap = &sheets[1];
        assert_eq!(recap.rows[2][5], Out::Text("Lines with no price".into()));
        match &recap.rows.iter().find(|r| r.first() == Some(&Out::Text(row.into()))).unwrap()[5] {
            Out::FormulaCount { text, value } => {
                assert!(text.starts_with('='));
                *value
            }
            other => panic!("{other:?}"),
        }
    };
    assert_eq!((count(&mut job, "Material"), count(&mut job, "Job cost")), (0, 0));
    studs(&mut job);
    assert_eq!((count(&mut job, "Material"), count(&mut job, "Job cost")), (1, 1));
    let sheets = estimate_out(&mut job, true);
    let labor = sheets[1].rows.iter().find(|r| r.first() == Some(&Out::Text("Labor".into()))).unwrap();
    let hours = view::estimate(&mut job).classes.iter().find(|c| c.class.title() == "Labor").unwrap().hours.unwrap().0;
    assert!(matches!(&labor[3], Out::FormulaNumber { text, value: Some(x) } if text.contains("SUMIFS(Estimate!$D$") && (x - hours).abs() < 1e-9), "{:?}", labor[3]);
}
