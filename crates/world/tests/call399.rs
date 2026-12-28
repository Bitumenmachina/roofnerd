//! Call 399, contract 399D: the sample whole house made the way a job is made. `sample::house_assembled()` is the house
//! of `house_priced()` priced from the starter's assemblies and a made-up price list. The figures are worked by hand in
//! `demos/samplejob.md`. Every name and price is made up.

use buildos_world::components::*;
use buildos_world::sample;
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::*;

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
    for m in ["Stud, 2x6", "Plate, 2x4", "Wall sheathing", "Roof sheathing", "Gypsum board", "Rafter, 2x8"] {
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
        ("Headers, two 2x10", 59.25),
        ("Rough sills, 2x6", 6.02),
        // Contract 464F: the east wall is 28.5 ft on its outside face and 27.125 ft inside, so sheathing is 285 SF, the barrier and
        // siding are on 253 SF, the board and paint inside on 239.25 SF.
        // Worked exact on the line since contract 411D: 280 SF / 32 = 8.75 sheet x $21.40 = $187.25; the board 248 SF x
        // 1.10 / 32 = 8.525 sheet x $14.20 = $121.055, $121.06 (were 9 sheets each, $192.60 and $127.80).
        // Contract 452B2, the starter's waste: 285 x 1.05 / 32 = 9.3516 sheet x $21.40 = $200.12 (was $190.59); 253 x 1.10 /
        // 900 = 0.3092 roll x $175 = $54.11 (was $49.19); 169.5 x 1.10 = 186.45 SF x $4.35 = $811.06 (was $737.33).
        ("Wall sheathing", 200.12),
        ("Weather barrier", 54.11),
        // Call 511, ruling 1: batts and framing are of the outside face, 285 SF less 32 of window at $0.95, and 285 / 40 = 7.125 hr at $58.00.
        ("Batt insulation", 240.35),
        ("Lap siding", 811.06),
        ("Stone veneer wainscot, 3 ft", 2707.50),
        ("Gypsum board, inside face", 116.78),
        ("Paint, inside face, two coats", 55.03),
        ("Frame and sheathe the wall", 413.25),
        ("Hang the siding", 305.10),
    ] {
        assert_eq!(amount(&est, east, line), Some(want), "the east wall's {line:?}");
    }
    // The partition's board, both faces (contract 464F): 11.3125 ft of face each side x 2 x 9 ft = 203.625 SF x 1.10 / 32 x $14.20 = $99.39.
    let part = "wall-0016";
    for (line, want) in [("Studs, 2x4 at 16 in", 45.65), ("Plates, 2x4", 26.70), ("Gypsum board, both sides", 99.39), ("Interior paint, both sides", 46.83), ("Frame the partition", 104.40)] {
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
fn what_the_starter_has_no_assembly_for_keeps_its_line_as_the_estimators_own() {
    // Call 402: the lines kept from `house_priced` keep its quantity and its price, and are the estimator's own made-up
    // prices: Assumed, from the made-up price book (they were Known at round 1).
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let mut priced = sample::house_priced();
    let was = view::estimate(&mut priced);
    let kept = |l: &view::SheetLine| l.kind == Kind::Fitting || (l.description == "Set and connected" && (l.element.starts_with("register") || l.element.starts_with("return grille"))) || (l.path == "job-0001" && ["Superintendent, days on site", "Site clearing and grading", "Driveway and walks", "Sauna, prefabricated", "Residential elevator, two stops"].contains(&l.description.as_str()));
    let lines: Vec<&view::SheetLine> = est.lines.iter().filter(|l| kept(l)).collect();
    assert_eq!(lines.len(), was.lines.iter().filter(|l| kept(l)).count(), "every kept line is there");
    assert!(lines.len() > 40, "{}", lines.len());
    let mut unknown = 0;
    for l in lines {
        let w = was.lines.iter().find(|x| x.path == l.path && x.description == l.description).unwrap_or_else(|| panic!("{} {:?} is a line of house_priced", l.path, l.description));
        assert_eq!(l.quantity.value, w.quantity.value, "{} {:?}: its quantity", l.path, l.description);
        assert_eq!(l.unit_cost.as_ref().and_then(|u| u.value), w.unit_cost.as_ref().and_then(|u| u.value), "{} {:?}: its price", l.path, l.description);
        assert_eq!(l.amount.value, w.amount.value, "{} {:?}: its amount", l.path, l.description);
        let u = l.unit_cost.as_ref().unwrap();
        assert_eq!((u.status, u.source.as_str()), (Status::Assumed, sample::assembled::BOOK), "{} {:?}", l.path, l.description);
        // Contract 482E point 2: every one read Assumed before, by its price; now no surer than its thing. Two are fittings on a run
        // whose place or size is not known, and read Unknown, as they do in `house_priced`.
        assert_eq!(l.amount.status, w.amount.status.max(Status::Assumed), "{} {:?}", l.path, l.description);
        unknown += usize::from(l.amount.status == Status::Unknown);
    }
    assert_eq!(unknown, 2);
    assert_eq!(amount(&est, "job-0001", "Superintendent, days on site"), Some(40_800.0), "60 days of 8 hours at $85");
    for line in ["Building permit", "Dumpsters"] {
        assert!(amount(&est, "job-0001", line).is_some(), "{line:?} on the job");
    }
}

#[test]
fn the_roof_is_framed_and_the_floor_is_not_framed_twice() {
    // Call 402; the figures are worked by hand in demos/samplejob.md, "Round 2".
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    // On the four planes, each on its own figures, and nothing on the roof (round 3: lines at two levels are counted twice).
    assert!(est.lines.iter().all(|l| l.kind != Kind::Roof), "nothing is priced on the roof itself");
    let on_planes = |line: &str| -> Vec<&view::SheetLine> { est.lines.iter().filter(|l| l.kind == Kind::RoofPlane && l.description == line).collect() };
    let rafters = on_planes("Rafters, 2x8 at 24 in");
    assert_eq!(rafters.len(), 4);
    assert!(rafters.iter().all(|l| l.made_of.as_deref() == Some("Rafter, 2x8")));
    let mut counts: Vec<f64> = rafters.iter().filter_map(|l| l.quantity.value).collect();
    counts.sort_by(f64::total_cmp);
    assert_eq!(counts, vec![14.0, 14.0, 20.0, 20.0], "south and north 20, east and west 14");
    let cents = |x: f64| (x * 100.0).round() / 100.0;
    let mut amounts: Vec<f64> = rafters.iter().filter_map(|l| l.amount.value).map(cents).collect();
    amounts.sort_by(f64::total_cmp);
    assert_eq!(amounts, vec![257.60, 257.60, 368.00, 368.00]);
    let frames = on_planes("Frame the roof");
    assert_eq!(frames.len(), 4);
    assert!(frames.iter().all(|l| l.class == Some(Class::Labor) && l.amount.status == Status::Assumed));
    let mut hours: Vec<f64> = frames.iter().filter_map(|l| l.priced.value).map(|h| (h * 1.0e4).round() / 1.0e4).collect();
    hours.sort_by(f64::total_cmp);
    assert_eq!(hours, vec![7.1874, 7.1874, 12.9373, 12.9373]);
    let mut labor: Vec<f64> = frames.iter().filter_map(|l| l.amount.value).map(cents).collect();
    labor.sort_by(f64::total_cmp);
    assert_eq!(labor, vec![416.87, 416.87, 750.36, 750.36]);
    let have = materials(&mut job);
    let rafter = have.iter().find(|(n, _)| n == "Rafter, 2x8").map(|(_, s)| s.clone()).unwrap();
    assert_eq!(rafter.quotes.len(), 3, "the three yards quote the rafter");
    assert_eq!(rafter.price.value, Some(18.40));
    assert!(est.lines.iter().all(|l| l.description != "Floor framing"), "no floor is framed twice");
    assert!(have.iter().all(|(n, _)| n != "Floor framing"), "no Floor framing material is made");
    // The recap, as worked by hand.
    let row = |c: Class| est.classes.iter().find(|x| x.class == c).and_then(|x| x.total.value).map(|x| (x * 100.0).round() / 100.0);
    // Round 7 (contract 410B): the ceilings as board and paint, the old line by the SF out.
    // Contract 410C (round 8): +2,200.01. Contract 411D: -332.24 (sheets exact on the line, paper by the roll, tape by
    // the roll, compound by the pail; demos/yard.md y22).
    // Contract 410D: +17.90 (the slab's yards exact, the planes' sheathing with 10 %; demos/samplejob.md round 9).
    // Contract 452B2, the starter's waste: siding +824.51, wall sheathing +87.70, subfloor +63.88, weather barrier +44.55,
    // underlayment +13.38 = +1,034.02 (demos/samplejob.md; 125,257.25, job cost 353,959.81 and price 420,504.25 before it).
    // Contract 488F2a (call 511, ruling 1), round 11 of demos/samplejob.md: Material +36.11, Labor +67.28, job cost +103.39.
    // Contract 488F2: Material +171.93, Labor +44.98, the slab's subcontract lines +145.56, the attic ducts -112.50: +249.97.
    assert_eq!(row(Class::Material), Some(126_499.31));
    // Round 3: the four planes' labor is rounded plane by plane and added as shown, one cent over round 2. Round 7: the
    // finish trades' labor, 71 lines.
    assert_eq!(row(Class::Labor), Some(41_993.79));
    assert_eq!(est.job_cost.value.map(|x| (x * 100.0).round() / 100.0), Some(355_347.19));
    assert_eq!(est.price.value.map(|x| (x * 100.0).round() / 100.0), Some(422_152.46));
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
