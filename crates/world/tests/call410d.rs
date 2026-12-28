//! Contract 410D: the ceiling under the roof and the roofer's rows in the starter (call 421 point 1, call 420), the
//! slab's yards exact on the line and a roof plane's sheathing with its waste (call 433 point 3). The figures are worked
//! by hand in `demos/samplejob.md` round 9, `demos/starterrows.md` round 4 and `demos/yard.md` y23. Points 1 and 3, and
//! the sample's whole roof of point 4, are stopped (round 9 says why); nothing here holds them. Every job and price here
//! is made up.

use buildos_world::building::shape::csv_rows;
use buildos_world::components::*;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::value::Status;
use buildos_world::*;
use std::collections::BTreeMap;

type Row = BTreeMap<String, String>;

const MADE_UP: Entered = Entered { status: Status::Assumed, source: "made-up plan" };

fn starter() -> Vec<Vec<String>> {
    csv_rows(tables::STARTER_LIBRARY)
}

fn rows_of(rows: &[Vec<String>], assembly: &str) -> Vec<Row> {
    let head = &rows[0];
    rows[1..].iter().filter(|r| r.first().map(String::as_str) == Some(assembly)).map(|r| head.iter().cloned().zip(r.iter().cloned()).collect()).collect()
}

fn one<'a>(rows: &'a [Row], line: &str) -> &'a Row {
    let got: Vec<&Row> = rows.iter().filter(|r| r["Line"] == line).collect();
    assert_eq!(got.len(), 1, "{line}: {:?}", rows.iter().map(|r| &r["Line"]).collect::<Vec<_>>());
    got[0]
}

fn cells<'a>(r: &'a Row, keys: &[&str]) -> Vec<&'a str> {
    keys.iter().map(|k| r.get(*k).map(String::as_str).unwrap_or("")).collect()
}

const ROW: [&str; 11] = ["Goes on", "Cost type", "Quantity", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Unit cost", "Division", "Made of", "Waste %"];

/// One line of the estimate on one thing: its quantity to four places, its amount to the cent, how sure the amount is.
fn line(est: &view::Estimate, path: &str, name: &str) -> (Option<f64>, Option<f64>, Status) {
    let four = |x: Option<f64>| x.map(|v| (v * 1.0e4).round() / 1.0e4);
    let cents = |x: Option<f64>| x.map(|v| (v * 100.0).round() / 100.0);
    let got: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.path == path).collect();
    let l = got.iter().find(|l| l.description == name).unwrap_or_else(|| panic!("{path} has no {name:?}: {:?}", got.iter().map(|l| &l.description).collect::<Vec<_>>()));
    (four(l.priced.value), cents(l.amount.value), l.amount.status)
}

#[test]
fn d1_the_ceiling_under_a_roof_is_joists_insulation_and_two_labor_rows() {
    let rows = starter();
    let c = rows_of(&rows, "Ceiling under a roof");
    assert_eq!(c.iter().map(|r| r["Line"].as_str()).collect::<Vec<_>>(), ["Ceiling joists, 2x8 at 16 in", "Attic insulation, blown, R-49", "Frame the ceiling", "Blow the attic"]);
    assert_eq!(cells(one(&c, "Ceiling joists, 2x8 at 16 in"), &ROW), ["Floor", "Material", "joists", "", "", "", "", "$?/EA", "6", "Joist, 2x8", ""]);
    let i = one(&c, "Attic insulation, blown, R-49");
    assert_eq!(cells(i, &ROW), ["Floor", "Material", "plan_area", "bag", "39.9 SF/bag", "no", "Assumed", "$?/bag", "7", "Attic insulation, blown", ""]);
    let from = &i["Ordered at: where from"];
    assert!(from.starts_with("Owens Corning, AttiCat PINK") && from.contains("R-49") && from.contains("17 in settled") && from.contains("39.9 SF"), "{from}");
    for (l, per, div) in [("Frame the ceiling", "40 SF/hr", "6"), ("Blow the attic", "62 SF/hr", "7")] {
        assert_eq!(cells(one(&c, l), &ROW), ["Floor", "Labor", "plan_area", "hr", per, "no", "Assumed", "$?/hr", div, "", ""], "{l}");
    }
    assert!(c.iter().all(|r| !r["Line"].contains("Subfloor") && !r["Line"].contains("Rim")), "no subfloor, no rim");
}

#[test]
fn d2_the_roof_edges_take_the_drip_edge_and_the_ice_barrier_as_the_shingle_roof_buys_them() {
    let rows = starter();
    let e = rows_of(&rows, "Roof edges and flashing");
    assert_eq!(e.iter().map(|r| r["Line"].as_str()).collect::<Vec<_>>(), ["Drip edge", "Ice barrier, eaves and valleys", "Pipe boots"]);
    assert!(e.iter().all(|r| r["Goes on"] == "Roof"));
    let whole = rows_of(&rows, "Asphalt shingle roof, whole roof");
    for l in ["Drip edge", "Ice barrier, eaves and valleys"] {
        for k in rows[0].iter().filter(|k| !matches!(k.as_str(), "Assembly" | "Goes on")) {
            assert_eq!(one(&e, l).get(k), one(&whole, l).get(k), "{l}: {k}");
        }
    }
    let b = one(&e, "Pipe boots");
    assert_eq!(cells(b, &["Cost type", "Quantity", "Unit cost", "Division", "Made of", "Figure 1", "Figure 1: how sure", "Figure 1: where from"]), ["Material", "boots", "$?/EA", "7", "Pipe boot", "boots = unknown EA", "Unknown", "how many is the job's to say: give the count"]);
}

#[test]
fn d3_the_slab_buys_its_yards_once_and_each_plane_s_sheathing_takes_ten_percent() {
    let rows = starter();
    let slab = rows_of(&rows, "Slab on grade, 4 in");
    for l in ["Gravel base, 4 in", "Concrete, 4 in slab"] {
        assert_eq!(cells(one(&slab, l), &["Ordered by", "Ordered at", "Whole ones only"]), ["CY", "81 SF/CY", "no"], "{l}");
    }
    for a in ["Asphalt shingle roof", "Standing seam roof"] {
        let r = rows_of(&rows, a);
        assert_eq!(cells(one(&r, "Roof sheathing"), &["Waste %", "Waste: how sure", "Waste: where from", "Ordered at", "Whole ones only"]), ["10", "Assumed", "cuts at the hips and valleys: the estimator's allowance; no standard sets it", "32 SF/sheet", "no"], "{a}");
    }
}

#[test]
fn d4_the_starter_comes_in_whole_with_its_seven_rows_more() {
    let rows = starter();
    // 291 at contract 410C, and 4 + 3 (demos/starterrows.md, round 4).
    assert_eq!(rows.len() - 1, 298);
    let mut job = Job::new("Starter rows (not a real job)", "test", "test");
    let brought = tables::assemblies_in(&mut job, &rows, None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    let mut q = job.world.query::<&Kind>();
    assert_eq!(q.iter(&job.world).filter(|k| **k == Kind::Condition).count(), 47);
    let mut q = job.world.query::<(&Node, &Kind)>();
    let materials: Vec<String> = q.iter(&job.world).filter(|(_, k)| **k == Kind::Material).map(|(n, _)| n.name.clone()).collect();
    assert_eq!(materials.len(), 65, "{materials:?}");
    for m in ["Joist, 2x8", "Attic insulation, blown"] {
        assert!(materials.iter().any(|x| x == m), "{m}");
    }
}

/// A job with the starter: a ceiling 24 ft by 16 ft on a level at 18 ft, and a porch roof 30 ft by 12 ft at 6:12, gables at
/// its two short ends, each priced as the new assemblies (demos/starterrows.md, round 4).
#[test]
fn d5_a_ceiling_and_a_porch_roof_order_as_worked_by_hand() {
    let mut job = Job::new("Ceiling and porch (not a real job)", "test", "test");
    tables::assemblies_in(&mut job, &starter(), None).unwrap();
    let attic = ed::storey(&mut job, "attic", "18 ft", "8 ft", MADE_UP).unwrap();
    let ct = ed::floor_type(&mut job, "Ceiling, 8 in", "8 in", MADE_UP).unwrap();
    let ceiling = ed::floor(&mut job, &attic, &ct, ed::FloorBy::Points(&[[0.0, 30.0], [24.0, 30.0], [24.0, 46.0], [0.0, 46.0]]), MADE_UP).unwrap().path;
    job.apply(&ceiling, "Ceiling under a roof", "made up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    // 24 / (16 / 12) = 18 spaces: 19 joists of 16 ft; 384 SF / 39.9 = 9.6241 bag; at the starter's 40 SF/hr
    // 384 / 40 = 9.6 hr, and no crew's rate, no dollars (contract 464L; until then no rate and no hours).
    assert_eq!(line(&est, &ceiling, "Ceiling joists, 2x8 at 16 in").0, Some(19.0));
    assert_eq!(line(&est, &ceiling, "Attic insulation, blown, R-49").0, Some(9.6241));
    assert_eq!(line(&est, &ceiling, "Frame the ceiling"), (Some(9.6), None, Status::Unknown));
    let e = job.find(&ceiling).unwrap();
    let m = job.world.get::<Measure>(e).unwrap();
    assert_eq!((m.0["joist_longest"].value, m.0["joist_length"].value, m.0["plan_area"].value), (Some(16.0), Some(304.0), Some(384.0)));
    // The porch: eaves 2 x 30 = 60 LF; four rakes of sqrt(6^2 + 3^2) = 6.7082 ft on the slope; drip edge 86.8328 / 9.8333
    // = 8.8305, whole on the line as the row buys it: 9 pieces; ice barrier 60 x 3 = 180 SF / 200 = 0.9, whole: 1 roll; the
    // boots Unknown, with no quantity.
    let pitch = || Val::assumed(Rise::Pitch(6.0), "in/12", "made-up plan");
    let gable = || Val::assumed(Rise::Gable, "", "made-up plan");
    let footprint = Footprint {
        overhang: None,
        height_above_plate: None,
        points: Val::assumed(vec![[200.0, 0.0], [230.0, 0.0], [230.0, 12.0], [200.0, 12.0]], "ft", "made-up plan"),
        eave_height: Val::assumed(units::Len::One(9.0), "ft", "made-up plan"),
        edges: vec![pitch(), gable(), pitch(), gable()],
    };
    let (roof, _) = solve::new_roof(&mut job, "Porch roof", footprint).unwrap();
    job.apply(&roof, "Roof edges and flashing", "made up").unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    assert_eq!(line(&est, &roof, "Drip edge").0, Some(9.0));
    assert_eq!(line(&est, &roof, "Ice barrier, eaves and valleys").0, Some(1.0));
    let boots = est.lines.iter().find(|l| l.path == roof && l.description == "Pipe boots").unwrap();
    assert_eq!((boots.priced.value, boots.quantity.status), (None, Status::Unknown));
    assert!(view::pricing(&mut job).twice.is_empty(), "the porch's planes are priced as nothing: nothing is counted twice");
}

#[test]
fn d6_the_sample_house_prices_the_slab_and_the_sheathing_as_worked_by_hand() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let a = Status::Assumed;
    // Contract 488F2: the slab to the outside face, 40.5 x 28.5 = 1,154.25 SF / 81 = 14.25 CY x $38; x 1.05 = 14.9625 CY x $165.
    assert_eq!(line(&est, "floor-0009", "Gravel base, 4 in"), (Some(14.25), Some(541.50), a));
    assert_eq!(line(&est, "floor-0009", "Concrete, 4 in slab"), (Some(14.9625), Some(2468.81), a));
    for (plane, sheets, dollars) in [("plane-0073", 15.5651, 367.34), ("plane-0074", 8.6473, 204.08), ("plane-0075", 15.5651, 367.34), ("plane-0076", 8.6473, 204.08)] {
        assert_eq!(line(&est, plane, "Roof sheathing"), (Some(sheets), Some(dollars), a), "{plane}");
    }
    // The job cost: 353,959.81 (since call 464) and the starter's waste, +1,034.02 (contract 452B2; demos/samplejob.md round 10);
    // the price 355,097.22 + 35,509.72 + 31,248.56. Contract 488F2: +249.97; 355,347.19 + 35,534.72 + 31,270.55.
    assert_eq!(est.job_cost.value, Some(355347.19));
    assert_eq!(est.price.value.map(|v| (v * 100.0).round() / 100.0), Some(422152.46));
}
