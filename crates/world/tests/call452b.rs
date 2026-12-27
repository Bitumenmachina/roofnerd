//! Call 452 (W4, W10), contract 452B2: the starter's rows carry the waste the books carry, and no two rows of one assembly
//! are one name. The figures are worked by hand in `demos/starterrows.md`, round 5, and `demos/samplejob.md`. Every job,
//! price and rate here is made up.

use buildos_world::building::shape::csv_rows;
use buildos_world::database::{self, Given};
use buildos_world::editing::{self as ed, Entered};
use buildos_world::value::{Status, Val};
use buildos_world::*;
use std::collections::BTreeMap;

type Row = BTreeMap<String, String>;

const CRAFTSMAN: &str = "Craftsman, National Construction Estimator: ";
const FIELD_ONLY: &str = "field shingles only: starter, cap, drip edge and ice barrier are on the whole roof";
const PARTITIONS: [&str; 2] = ["Interior partition, 2x4", "Interior partition, 2x6"];

fn starter() -> Vec<Row> {
    let rows = csv_rows(tables::STARTER_LIBRARY);
    rows[1..].iter().map(|r| rows[0].iter().cloned().zip(r.iter().cloned()).collect()).collect()
}

fn one<'a>(rows: &'a [Row], assembly: &str, line: &str) -> &'a Row {
    let got: Vec<&Row> = rows.iter().filter(|r| r["Assembly"] == assembly && r["Line"] == line).collect();
    assert_eq!(got.len(), 1, "{assembly}: {line}");
    got[0]
}

fn how() -> Entered<'static> {
    Entered { status: Status::Assumed, source: "made up" }
}

/// What one line of one thing comes to, and what it orders.
fn line(job: &mut Job, path: &str, name: &str) -> (Option<f64>, Option<f64>) {
    let est = view::estimate(job);
    let its: Vec<_> = est.lines.iter().filter(|l| l.path == path && l.description == name).collect();
    assert_eq!(its.len(), 1, "{path}: {name}: {:?}", est.lines.iter().filter(|l| l.path == path).map(|l| l.description.as_str()).collect::<Vec<_>>());
    (its[0].priced.value, its[0].amount.value)
}

fn near(got: Option<f64>, hand: f64) {
    let got = got.unwrap_or_else(|| panic!("no figure, by hand {hand}"));
    assert!((got - hand).abs() < 0.00006, "{got}, by hand {hand}");
}

#[test]
fn each_row_of_the_kinds_the_books_give_a_waste_carries_it_and_says_whose() {
    let rows = starter();
    // Line, waste, where from, and how many rows of the starter are of that name.
    for (name, waste, from, many) in [
        ("Lap siding", "10", "siding, 10% for waste and fasteners", 2),
        ("Weather barrier", "10", "building wrap, including 10% waste", 4),
        ("Wall sheathing", "5", "wall sheathing, 5% waste", 4),
        ("Subfloor", "5", "plywood subfloor, 5% waste", 1),
    ] {
        let its: Vec<&Row> = rows.iter().filter(|r| r["Line"] == name && r["Cost type"] == "Material").collect();
        assert_eq!(its.len(), many, "{name}");
        for r in its {
            assert_eq!((r["Waste %"].as_str(), r["Waste: how sure"].as_str(), r["Waste: where from"].clone()), (waste, "Assumed", format!("{CRAFTSMAN}{from}")), "{}: {name}", r["Assembly"]);
        }
    }
    for a in ["Asphalt shingle roof", "Standing seam roof"] {
        let r = one(&rows, a, "Underlayment");
        assert_eq!((r["Waste %"].as_str(), r["Waste: how sure"].as_str(), r["Waste: where from"].as_str()), ("10", "Assumed", "GAF, planning worksheet: add 10% waste"), "{a}");
        // What had a waste keeps it.
        let r = one(&rows, a, "Roof sheathing");
        assert_eq!((r["Waste %"].as_str(), r["Waste: where from"].as_str()), ("10", "cuts at the hips and valleys: the estimator's allowance; no standard sets it"), "{a}");
    }
}

#[test]
fn shingles_by_the_plane_are_bought_as_the_whole_roofs_are_and_say_they_are_the_field_only() {
    let rows = starter();
    let (plane, whole) = (one(&rows, "Asphalt shingle roof", "Asphalt shingles"), one(&rows, "Asphalt shingle roof, whole roof", "Field shingles"));
    for k in ["Quantity", "Waste %", "Waste: how sure", "Ordered by", "Ordered at", "Ordered at: how sure", "Ordered at: where from", "Unit cost"] {
        assert_eq!(plane[k], whole[k], "{k}");
    }
    // A roofer orders bundles for the roof: a plane's line is its share, rounded up once on the job as its sheathing is (the
    // lead's ruling 9). The whole roof's one line is the roof, and is whole on the line.
    assert_eq!((plane["Whole ones only"].as_str(), whole["Whole ones only"].as_str()), ("no", "yes"));
    assert_eq!(plane["Waste %"], "15");
    assert_eq!(plane["Waste: where from"], format!("{}; {FIELD_ONLY}", whole["Waste: where from"]));
    // Once, in the whole library.
    assert_eq!(tables::STARTER_LIBRARY.matches(FIELD_ONLY).count(), 1);
}

#[test]
fn no_two_rows_of_one_assembly_are_one_name() {
    let rows = starter();
    let mut twice = Vec::new();
    for (i, a) in rows.iter().enumerate() {
        for b in rows[i + 1..].iter().filter(|b| b["Assembly"] == a["Assembly"]) {
            if check::same_name(&a["Line"], &b["Line"]) {
                twice.push(format!("{}: {:?} ({}) and {:?} ({})", a["Assembly"], a["Line"], a["Cost type"], b["Line"], b["Cost type"]));
            }
        }
    }
    assert!(twice.is_empty(), "{twice:#?}");
    for a in PARTITIONS {
        assert_eq!(one(&rows, a, "Interior paint, both sides")["Cost type"], "Material", "{a}");
        assert_eq!(one(&rows, a, "Paint the partition")["Cost type"], "Labor", "{a}");
    }
}

/// The fault the join found: the labor row changed in the job's own database reaches the wall priced with it.
#[test]
fn the_painting_changed_in_the_database_reaches_the_partition() {
    let mut job = Job::new("Two rows (not a real job)", "test", "test");
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", how()).unwrap();
    let kind = ed::wall_type(&mut job, "Partition", "4 1/2 in", how()).unwrap();
    let wall = ed::walls(&mut job, &level, &kind, &[[0.0, 0.0], [12.0, 0.0]], false, ed::Top::Height("9 ft"), how()).unwrap().remove(0);
    tables::assemblies_in(&mut job, &csv_rows(tables::STARTER_LIBRARY), None).unwrap();
    job.apply(&wall, PARTITIONS[0], "made up").unwrap();
    job.derive();
    // 2 x 12 x 9 = 216 SF: 216 / 67 = 3.2239 hr, 216 / 200 = 1.08 gal.
    near(line(&mut job, &wall, "Paint the partition").0, 3.2239);
    near(line(&mut job, &wall, "Interior paint, both sides").0, 1.08);
    let mut given: Vec<Given> = database::out(&mut job).into_iter().map(|(name, rows)| Given { name: name.to_string(), numbers: (1..=rows.len()).collect(), rows, lost: Vec::new() }).collect();
    let tab = given.iter_mut().find(|t| t.name == "Assemblies").unwrap();
    let at = |h: &str| tab.rows[0].iter().position(|c| c == h).unwrap();
    let (line_at, order_at) = (at("Line"), at("Ordered at"));
    let row = tab.rows.iter_mut().find(|r| r[0] == PARTITIONS[0] && r[line_at] == "Paint the partition").unwrap();
    row[order_at] = "54 SF/hr".into();
    database::bring_in(&mut job, &given, false).unwrap();
    // 216 / 54 = 4 hr on the wall, and its paint as it was.
    near(line(&mut job, &wall, "Paint the partition").0, 4.0);
    near(line(&mut job, &wall, "Interior paint, both sides").0, 1.08);
}

/// `data/partition-before-452.json` was saved by the program at 92bd5591, before the rows were renamed: a partition 12 ft by
/// 9 ft priced with the starter's 2x4 assembly, its paint at $40/gal and its painting at $40/hr, both made up. A saved job's
/// rows are its own: they keep the names and the prices they were saved with, and the starter brought in again changes
/// neither.
#[test]
fn a_job_saved_before_the_rename_opens_and_keeps_its_prices() {
    let before = include_str!("data/partition-before-452.json");
    let (mut job, _) = file::load(before).unwrap();
    job.derive();
    let as_saved = |job: &mut Job| {
        // 216 / 200 = 1.08 gal x $40 = $43.20; 216 / 67 = 3.2239 hr x $40 = $128.96.
        let (paint, labor) = (line(job, "wall-0004", "Paint, both sides"), line(job, "wall-0004", "Paint both sides"));
        near(paint.0, 1.08);
        near(paint.1, 43.20);
        near(labor.0, 3.2239);
        near(labor.1, 128.96);
    };
    as_saved(&mut job);
    tables::assemblies_in(&mut job, &csv_rows(tables::STARTER_LIBRARY), None).unwrap();
    job.derive();
    as_saved(&mut job);
    let (mut again, _) = file::load(&file::save(&mut job)).unwrap();
    again.derive();
    as_saved(&mut again);
}

const PLANE: &str = "Asphalt shingle roof";
const SHINGLES: &str = "Asphalt shingles";

/// A 24 ft by 16 ft roof at 6:12, hipped all round, its four planes priced with the starter's shingle roof; and its planes,
/// the first drawn first.
fn hip_roof() -> (Job, String, Vec<String>) {
    let mut job = Job::new("A made-up roof (not a real job)", "test", "test");
    ed::storey(&mut job, "Main", "0 ft", "9 ft", how()).unwrap();
    let made_up = |v, unit: &str| Val { value: Some(v), unit: unit.into(), status: Status::Assumed, source: "made up".to_string() };
    let edges = (0..4).map(|_| made_up(Rise::Pitch(6.0), "in/12")).collect();
    let height = Val { value: Some(units::Len::One(9.0)), unit: "ft".into(), status: Status::Assumed, source: "made up".into() };
    let points = Val { value: Some(vec![[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]]), unit: "ft".into(), status: Status::Assumed, source: "made up".into() };
    let (roof, _) = solve::new_roof(&mut job, "Main roof", Footprint { overhang: None, height_above_plate: None, points, edges, eave_height: height }).unwrap();
    tables::assemblies_in(&mut job, &csv_rows(tables::STARTER_LIBRARY), None).unwrap();
    job.derive();
    let planes: Vec<String> = job.children()[&roof].values().filter(|p| job.kind(p) == Some(Kind::RoofPlane)).cloned().collect();
    for p in &planes {
        job.apply(p, PLANE, "made up").unwrap();
    }
    job.derive();
    (job, roof, planes)
}

fn shingles(job: &mut Job) -> Vec<(Option<f64>, Option<f64>)> {
    view::estimate(job).lines.iter().filter(|l| l.description == SHINGLES).map(|l| (l.priced.value, l.amount.value)).collect()
}

/// The lead's ruling 8: a roofer prices shingles by the square as often as by the bundle. $105.00 by the square, at the row's 3
/// bundles to the square, is $35.00 by the bundle: the same dollars on every line, and where it is from says how it was typed.
#[test]
fn a_price_typed_by_the_square_prices_shingles_as_the_same_price_by_the_bundle() {
    // By hand: 143.1084 SF is 1.4311 SQ, x 1.15 = 1.6458, x 3 = 4.9374 bundles, at $35.00 $172.81; 71.5542 SF is 0.7155,
    // 0.8228, 2.4684 bundles, $86.39. Two of each: $518.40.
    let by_hand = |job: &mut Job| {
        let got = shingles(job);
        assert_eq!(got.len(), 4);
        for (bundles, dollars) in [(4.9374, 172.81), (2.4684, 86.39)] {
            assert_eq!(got.iter().filter(|(q, d)| (q.unwrap() - bundles).abs() < 0.00006 && (d.unwrap() - dollars).abs() < 0.005).count(), 2, "{got:?}");
        }
        assert!((view::estimate(job).job_cost.value.unwrap() - 518.40).abs() < 0.005);
    };
    let known = Entered { status: Status::Known, source: "made-up quote" };
    let (mut bundle, _, planes) = hip_roof();
    bundle.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$35/bundle"), Status::Known, "made-up quote").unwrap();
    bundle.derive();
    by_hand(&mut bundle);
    // On a plane's line, by the material's name, and written "per square": one answer.
    let (mut square, _, planes) = hip_roof();
    let said = square.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$105/SQ"), Status::Known, "made-up quote").unwrap().unwrap().said;
    assert!(said[0].ends_with("Asphalt shingles: $35.00/bundle; $105.00/SQ taken as $35.00/bundle"), "{said:?}");
    square.derive();
    by_hand(&mut square);
    for typed in ["$105.00/SQ", "105 per square"] {
        let (mut named, _, _) = hip_roof();
        buildos_world::pricelist::set_price(&mut named, SHINGLES, None, Some(typed), known).unwrap();
        named.derive();
        by_hand(&mut named);
    }
    // It says how it was typed and by what it was worked, and is no surer than the bundles to the square, which are Assumed.
    let held = |job: &mut Job| view::estimate(job).lines.iter().find(|l| l.description == SHINGLES).and_then(|l| l.unit_cost.clone()).unwrap();
    let price = held(&mut square);
    assert_eq!((price.value, price.unit.as_str(), price.status), (Some(35.0), "$/bundle", Status::Assumed));
    assert!(price.source.ends_with("made-up quote (typed as $105.00/SQ, 3 bundle/SQ)"), "{}", price.source);
    // The same price typed again, by the square, is the material's own: nothing changes.
    let again = square.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$105/SQ"), Status::Known, "made-up quote").unwrap().unwrap();
    assert!(!again.changed, "{:?}", again.said);
    // Another is the line's own, by the bundle as well: $111.00 by the square is $37.00, x 4.9374 = $182.68 or x 2.4684 = $91.33.
    assert!(square.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$111/SQ"), Status::Known, "made-up quote").unwrap().is_none());
    square.derive();
    let own = line(&mut square, &planes[0], SHINGLES);
    assert!([(4.9374, 182.68), (2.4684, 91.33)].iter().any(|(q, d)| (own.0.unwrap() - q).abs() < 0.00006 && (own.1.unwrap() - d).abs() < 0.005), "{own:?}");
    // It is saved and opened as it stands.
    let (mut opened, _) = file::load(&file::save(&mut square)).unwrap();
    opened.derive();
    assert_eq!(shingles(&mut opened), shingles(&mut square));
}

/// The lead's ruling on point 9: on a row bought by the bundle, a price typed by the bundle or by a unit of area (SF, SQ, SY,
/// MSF) prices the line; any other unit is refused with those named. $1.05 by the SF, at 100 SF to the square, $9.45 by the SY,
/// at 9 SF ($9.45 / 9 x 100), and $1,050.00 by the MSF, at 1,000 SF ($1,050.00 / 10), are each $105.00 by the square, and at 3 bundles to the square $35.00 by the bundle: 4.9374 bundles $172.81, 2.4684 $86.39, twice each, $518.40.
#[test]
fn a_price_typed_by_the_sf_prices_shingles_as_the_same_price_by_the_bundle() {
    let by_hand = |job: &mut Job, how_typed: &str| {
        job.derive();
        let got = shingles(job);
        for (bundles, dollars) in [(4.9374, 172.81), (2.4684, 86.39)] {
            assert_eq!(got.iter().filter(|(q, d)| (q.unwrap() - bundles).abs() < 0.00006 && (d.unwrap() - dollars).abs() < 0.005).count(), 2, "{how_typed}: {got:?}");
        }
        assert!((view::estimate(job).job_cost.value.unwrap() - 518.40).abs() < 0.005, "{how_typed}");
    };
    for typed in ["$35.00/bundle", "$105.00/SQ", "$1.05/SF", "$1.05/sq ft", "$9.45/SY", "$1,050.00/MSF"] {
        let (mut job, _, planes) = hip_roof();
        job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some(typed), Status::Known, "made-up quote").unwrap();
        by_hand(&mut job, typed);
    }
    let (mut job, _, planes) = hip_roof();
    let said = job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$1.05/SF"), Status::Known, "made-up quote").unwrap().unwrap().said;
    assert!(said[0].ends_with("Asphalt shingles: $35.00/bundle; $1.05/SF taken as $35.00/bundle"), "{said:?}");
    by_hand(&mut job, "said");
    let price = view::estimate(&mut job).lines.iter().find(|l| l.description == SHINGLES).and_then(|l| l.unit_cost.clone()).unwrap();
    assert_eq!((price.value, price.unit.as_str(), price.status), (Some(35.0), "$/bundle", Status::Assumed));
    assert!(price.source.ends_with("made-up quote (typed as $1.05/SF, 3 bundle/SQ)"), "{}", price.source);
    // Typed again it is the material's own; another is the line's own: $1.11 by the SF is $111.00, $37.00 by the bundle.
    assert!(!job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$1.05/SF"), Status::Known, "made-up quote").unwrap().unwrap().changed);
    assert!(job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$1.11/SF"), Status::Known, "made-up quote").unwrap().is_none());
    job.derive();
    let own = view::estimate(&mut job).lines.iter().find(|l| l.path == planes[0] && l.description == SHINGLES).and_then(|l| l.unit_cost.clone()).unwrap();
    assert!(own.value == Some(37.0) && own.source.ends_with("(typed as $1.11/SF, 3 bundle/SQ)"), "{own:?}");
    // By the material's name, and on a yard's list whose rows are by a unit of area or by the bundle.
    let (mut job, _, _) = hip_roof();
    buildos_world::pricelist::set_price(&mut job, SHINGLES, None, Some("$1.05/SF"), how()).unwrap();
    by_hand(&mut job, "by name");
    for (typed, said) in [("$9.45/SY", "$9.45/SY"), ("$1050/MSF", "$1,050.00/MSF")] {
        let (mut job, _, _) = hip_roof();
        buildos_world::pricelist::set_price(&mut job, SHINGLES, None, Some(typed), how()).unwrap();
        by_hand(&mut job, typed);
        let price = view::estimate(&mut job).lines.iter().find(|l| l.description == SHINGLES).and_then(|l| l.unit_cost.clone()).unwrap();
        assert!(price.value == Some(35.0) && price.source.ends_with(&format!("(typed as {said}, 3 bundle/SQ)")), "{price:?}");
    }
    for row in [["SF", "1.05"], ["bundle", "$1.05/SF"], ["SY", "9.45"], ["bundle", "$9.45/SY"], ["MSF", "1050"], ["bundle", "$1,050.00/MSF"]] {
        let (mut job, _, _) = hip_roof();
        let rows: Vec<Vec<String>> = [["Material", "Unit", "Price"], [SHINGLES, row[0], row[1]]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
        let said = tables::prices_in(&mut job, &rows, None, None, false, Some(how())).unwrap();
        assert!(said.done.len() == 1 && said.not_used.is_empty(), "{row:?}: {:?}", said.not_used);
        by_hand(&mut job, "a list");
    }
}

/// Any other unit is refused with those it takes named, on the material, on a line's own price and on a list; what is not bought so
/// many to the square is refused as it was. Nothing of the job moves.
#[test]
fn a_price_by_another_unit_is_still_refused() {
    const TAKES: &str = "; it takes a price by the bundle or a unit of area (SF, SQ, SY, MSF)";
    let (mut job, _, planes) = hip_roof();
    let before = file::save(&mut job);
    for typed in ["$1.05/LF", "$35/roll", "$35/EA"] {
        let said = job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some(typed), Status::Assumed, "made up").unwrap_err();
        assert!(said.contains("bought by the bundle and priced by the ") && said.ends_with(TAKES), "{typed}: {said}");
    }
    for (line, typed, why) in [("Underlayment", "$9.50/SQ", "bought by the roll and priced by the SQ"), ("Underlayment", "$0.10/SF", "bought by the roll and priced by the SF"), ("Roof sheathing", "$75/SQ", "bought by the sheet and priced by the SQ")] {
        let said = job.set_on_line_priced(&planes[0], "unit_cost", Some(line), Some(typed), Status::Assumed, "made up").unwrap_err();
        assert!(said.contains(why) && !said.contains("it takes a price by"), "{line}: {said}");
    }
    let rows: Vec<Vec<String>> = [["Material", "Unit", "Price"], [SHINGLES, "LF", "1.05"]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
    let said = tables::prices_in(&mut job, &rows, None, None, false, Some(how())).unwrap();
    assert!(said.done.is_empty() && said.not_used[0].1.ends_with(&format!("priced by the LF; the job buys Asphalt shingles by the bundle{TAKES}")), "{:?}", said.not_used);
    assert_eq!(file::save(&mut job), before);
    // Where the material has a price, a line's own is refused in the same words.
    job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$35/bundle"), Status::Assumed, "made up").unwrap();
    let said = job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$1.05/LF"), Status::Assumed, "made up").unwrap_err();
    assert!(said.contains("is a price per LF, and this is priced per bundle") && said.ends_with(TAKES), "{said}");
    let said = job.set_on_line_priced(&planes[0], "unit_cost", Some(SHINGLES), Some("$x/bundle"), Status::Assumed, "made up").unwrap_err();
    assert!(!said.contains("it takes a price by"), "{said}");
}

/// A supplier's list that quotes shingles by the square, and one that quotes them by both.
#[test]
fn a_list_that_quotes_by_the_square_is_taken() {
    let list = |rows: &[[&str; 3]]| -> Vec<Vec<String>> { [["Material", "Unit", "Price"]].iter().chain(rows).map(|r| r.iter().map(|c| c.to_string()).collect()).collect() };
    let brought = |rows: &[[&str; 3]]| {
        let (mut job, _, _) = hip_roof();
        let said = tables::prices_in(&mut job, &list(rows), None, None, false, Some(how())).unwrap();
        job.derive();
        (said.done.len(), said.not_used, shingles(&mut job).iter().filter_map(|x| x.1).sum::<f64>())
    };
    let (done, not_used, dollars) = brought(&[[SHINGLES, "SQ", "105.00"]]);
    assert!(done == 1 && not_used.is_empty() && (dollars - 518.40).abs() < 0.005, "{done} {not_used:?} {dollars}");
    // The bundle and the square at two prices: which is right is not the program's to guess ($36.00 against $105.00 / 3).
    let (done, not_used, dollars) = brought(&[[SHINGLES, "bundle", "36.00"], [SHINGLES, "SQ", "105.00"]]);
    assert!(done == 0 && dollars == 0.0 && not_used.iter().any(|(_, why)| why.contains("two prices, $36.00/bundle and $35.00/bundle")), "{not_used:?}");
}

/// The lead's ruling 9: bundles are bought once for the roof, however it is cut into planes. By hand, as a hip: 4.9374 x 2 +
/// 2.4684 x 2 = 14.8116 bundles. With its east edge a gable: the two long planes 178.8854 SF, 1.7889 SQ, x 1.15 = 2.0572, x 3 =
/// 6.1716 each, and the west hip's 2.4684: 14.8116. Both buy 15 (16 and 17 while each plane was rounded up on its own).
#[test]
fn a_roof_buys_the_same_bundles_however_it_is_cut_into_planes() {
    let bought = |job: &mut Job| {
        let est = view::estimate(job);
        let adds = export::whole_adds(&est);
        let its = adds.rows.iter().find(|a| a.what == SHINGLES).unwrap();
        (its.worked, its.whole)
    };
    let price = |job: &mut Job| {
        buildos_world::pricelist::set_price(job, SHINGLES, None, Some("$105/SQ"), how()).unwrap();
        job.derive();
    };
    let (mut job, roof, _) = hip_roof();
    price(&mut job);
    let hip = bought(&mut job);
    solve::edit(&mut job, &roof, solve::Change::Rise { edge: 2, rise: Val { value: Some(Rise::Gable), unit: String::new(), status: Status::Assumed, source: "made up".into() } }).unwrap();
    job.derive();
    assert_eq!(shingles(&mut job).len(), 3);
    let gable = bought(&mut job);
    near(Some(hip.0), 14.8116);
    near(Some(gable.0), 14.8116);
    assert_eq!((hip.1, gable.1), (15.0, 15.0));
}
