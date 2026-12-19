//! Call 399, contract 399D: the sample whole house made the way a job is made. `sample::house_assembled()` is the house
//! of `house_priced()` priced from the starter's assemblies and a made-up price list. The figures are worked by hand in
//! `demos/samplejob.md`. Every name and price is made up.

use plumbline_world::components::*;
use plumbline_world::sample;
use plumbline_world::value::Status;
use plumbline_world::view;
use plumbline_world::*;

/// The lines of the estimate on one thing, by path.
fn on<'a>(est: &'a view::Estimate, path: &str) -> Vec<&'a view::SheetLine> {
    est.lines.iter().filter(|l| l.path == path).collect()
}

fn amount(est: &view::Estimate, path: &str, line: &str) -> Option<f64> {
    on(est, path).into_iter().find(|l| l.description == line).and_then(|l| l.amount.value).map(|x| (x * 100.0).round() / 100.0)
}

/// Every material of the job, by name.
fn materials(job: &mut Job) -> Vec<(String, Supply)> {
    let mut q = job.world.query::<(&Node, &Kind, &Supply)>();
    q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Material).map(|(n, _, s)| (n.name.clone(), s.clone())).collect()
}

#[test]
fn every_material_line_is_made_of_a_material_of_the_price_list() {
    let mut job = sample::house_assembled();
    let have = materials(&mut job);
    assert!(have.len() > 30, "the price list has the house's materials: {}", have.len());
    let est = view::estimate(&mut job);
    let material_lines: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.class == Some(Class::Material)).collect();
    assert!(material_lines.len() > 300, "{}", material_lines.len());
    for l in &material_lines {
        let made = l.made_of.as_deref().unwrap_or_else(|| panic!("{} {:?} is priced by itself", l.path, l.description));
        let (_, supply) = have.iter().find(|(n, _)| n == made).unwrap_or_else(|| panic!("{} {:?}: {made:?} is not in the price list", l.path, l.description));
        assert!(supply.price.value.is_some(), "{made:?} has a price");
    }
}

#[test]
fn the_yards_are_known_and_the_estimators_own_are_assumed() {
    let mut job = sample::house_assembled();
    let have = materials(&mut job);
    let get = |n: &str| have.iter().find(|(m, _)| m == n).map(|(_, s)| s.clone()).unwrap();
    // Three yards side by side on the framing lumber, the sheathing and the gypsum board; the first list in is the job's price.
    for m in ["Stud, 2x6", "Plate, 2x4", "Wall sheathing", "Roof sheathing", "Gypsum board"] {
        let s = get(m);
        assert_eq!(s.quotes.keys().map(String::as_str).collect::<Vec<_>>(), sample::assembled::YARDS.to_vec(), "{m}: the three, in the order of their names");
        assert!(s.quotes.values().all(|q| q.status == Status::Known && q.source.ends_with("price list")), "{m}: {:?}", s.quotes);
        assert_eq!(s.price.status, Status::Known, "{m}");
        assert!(s.price.source.contains("Cedar Flats Lumber (made up)"), "{m}: {}", s.price.source);
    }
    assert_eq!(get("Stud, 2x6").price.value, Some(6.85));
    assert_eq!(get("Gypsum board").quotes.get("Harlow Building Supply (made up)").and_then(|q| q.value), Some(13.85));
    // One yard quotes the siding and the trim.
    let siding = get("Lap siding");
    assert_eq!(siding.quotes.len(), 1);
    assert_eq!(siding.price.value, Some(4.35));
    // Everything else is the estimator's own: Assumed, from the made-up price book.
    for m in ["Paint", "Batt insulation", "Window unit", "Hip cap, metal"] {
        let s = get(m);
        assert!(s.quotes.is_empty(), "{m}");
        assert_eq!((s.price.status, s.price.source.as_str()), (Status::Assumed, sample::assembled::BOOK), "{m}");
    }
}

#[test]
fn the_east_wall_and_a_partition_come_to_the_figures_worked_by_hand() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let east = "wall-0011";
    for (line, want) in [
        ("Studs, 2x6 at 16 in", 267.15),
        ("Plates, 2x6", 81.60),
        ("Headers, two plies", 59.25),
        ("Rough sills, 2x6", 6.02),
        ("Wall sheathing", 192.60),
        ("Weather barrier", 54.56),
        ("Batt insulation", 235.60),
        ("Lap siding", 722.10),
        ("Stone veneer wainscot, 3 ft", 2660.00),
        ("Gypsum board, hung and finished", 127.80),
        ("Paint, two coats", 104.16),
        ("Frame and sheathe the wall", 406.00),
        ("Hang the siding", 298.80),
    ] {
        assert_eq!(amount(&est, east, line), Some(want), "the east wall's {line:?}");
    }
    let part = "wall-0016";
    for (line, want) in [("Studs, 2x4 at 16 in", 45.65), ("Plates, 2x4", 26.70), ("Gypsum board, both sides", 113.60), ("Paint, both sides", 90.72), ("Frame the partition", 104.40)] {
        assert_eq!(amount(&est, part, line), Some(want), "the partition's {line:?}");
    }
    // The framing labor is in hours: 108 SF at 60 SF/hr.
    let frame = on(&est, part).into_iter().find(|l| l.description == "Frame the partition").unwrap();
    assert_eq!(frame.class, Some(Class::Labor));
    assert_eq!(frame.priced.value.map(|h| (h * 1.0e4).round() / 1.0e4), Some(1.8));
    assert_eq!(frame.amount.status, Status::Assumed);
}

#[test]
fn the_recap_has_labor_in_hours_and_dollars() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let labor = est.classes.iter().find(|c| c.class == Class::Labor).expect("a Labor row");
    assert!(labor.total.value.is_some_and(|x| x > 0.0), "{:?}", labor.total.value);
    assert!(labor.hours.is_some_and(|(h, _)| h > 0.0), "{:?}", labor.hours);
    assert!(est.price.value.is_some(), "the job has a price");
}

#[test]
fn what_the_starter_has_no_assembly_for_keeps_its_line() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let fittings: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.kind == Kind::Fitting).collect();
    assert!(!fittings.is_empty());
    assert!(fittings.iter().all(|l| l.description == "Fitting, installed" && l.amount.value == Some(38.0) && l.amount.status == Status::Known), "every elbow keeps its line, Known");
    let root = "job-0001";
    for line in ["Superintendent, days on site", "Site clearing and grading", "Driveway and walks", "Sauna, prefabricated", "Residential elevator, two stops", "Building permit", "Dumpsters"] {
        assert!(amount(&est, root, line).is_some(), "{line:?} on the job");
    }
    assert_eq!(amount(&est, root, "Superintendent, days on site"), Some(40_800.0), "60 days of 8 hours at $85");
}

#[test]
fn the_house_is_the_same_house_and_the_flagless_sample_is_untouched() {
    let mut a = sample::house_assembled();
    let mut p = sample::house_priced();
    let shape = |job: &mut Job| -> Vec<(String, Kind)> {
        let mut q = job.world.query::<(&Node, &Kind)>();
        let mut v: Vec<(String, Kind)> = q.iter(&job.world).filter(|(_, k)| !matches!(**k, Kind::Material | Kind::Condition)).map(|(n, k)| (n.path.clone(), *k)).collect();
        v.sort_by(|x, y| x.0.cmp(&y.0));
        v
    };
    // The same things at the same paths; the assembled one adds only materials and assemblies (the price list and the starter).
    assert_eq!(shape(&mut a), shape(&mut p));
    assert_eq!(file::save(&mut sample::house_priced()), file::save(&mut p));
}
