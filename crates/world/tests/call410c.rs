//! Call 410 point 5 (c), contract 410C: the roof's members, waste where an estimator puts it, and what a finisher buys
//! beside the board. The figures are worked by hand in `demos/samplejob.md`, round 8, and `demos/starterrows.md`, round 3.
//! Every job and price here is made up.

use buildos_world::building::shape::csv_rows;
use buildos_world::components::*;
use buildos_world::value::Status;
use buildos_world::*;
use std::collections::BTreeMap;

type Row = BTreeMap<String, String>;

/// The starter's rows, under its headings.
fn starter() -> Vec<Vec<String>> {
    csv_rows(tables::STARTER_LIBRARY)
}

/// One assembly's rows, each as its cells by heading.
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

const ORDER: [&str; 8] = ["Cost type", "Quantity", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Division", "Made of"];
const OUTSIDE: [&str; 4] = ["Exterior wall, 2x6, lap siding", "Exterior wall, 2x6, lap siding over a stone wainscot", "Exterior wall, 2x6, brick veneer", "Exterior wall, 2x6, stucco"];
const PARTITIONS: [&str; 2] = ["Interior partition, 2x4", "Interior partition, 2x6"];
const ROOMS: [&str; 4] = ["Room, hardwood floor", "Bath, tile floor", "Kitchen", "Laundry or utility room"];

#[test]
fn the_ridge_and_the_hips_are_framed_in_wood_and_the_steel_ridge_stays() {
    let rows = starter();
    let ridge = rows_of(&rows, "Ridge, board and cap");
    assert_eq!(ridge.iter().map(|r| r["Line"].as_str()).collect::<Vec<_>>(), ["Ridge board, 2x10", "Ridge cap and vent"]);
    assert!(ridge.iter().all(|r| r["Goes on"] == "Ridge"));
    assert_eq!(cells(one(&ridge, "Ridge board, 2x10"), &["Cost type", "Quantity", "Unit cost", "Division", "Made of"]), ["Material", "true_length", "$?/LF", "6", "Ridge board, 2x10"]);
    let hip = rows_of(&rows, "Hip, rafter and cap");
    assert_eq!(hip.iter().map(|r| r["Line"].as_str()).collect::<Vec<_>>(), ["Hip rafter, 2x10", "Hip cap"]);
    assert!(hip.iter().all(|r| r["Goes on"] == "Hip"));
    assert_eq!(cells(one(&hip, "Hip rafter, 2x10"), &["Cost type", "Quantity", "Unit cost", "Division", "Made of"]), ["Material", "true_length", "$?/LF", "6", "Hip rafter, 2x10"]);
    // The caps as the old assemblies have them, cell for cell but the assembly's own.
    let steel = rows_of(&rows, "Ridge, steel beam and cap");
    let cap = rows_of(&rows, "Hip cap");
    for (new, old) in [(one(&ridge, "Ridge cap and vent"), one(&steel, "Ridge cap and vent")), (one(&hip, "Hip cap"), one(&cap, "Hip cap"))] {
        for k in rows[0].iter().filter(|k| *k != "Assembly") {
            assert_eq!(new.get(k), old.get(k), "{k}");
        }
    }
    assert_eq!(steel.len(), 2, "the steel ridge stays");
    assert_eq!(cap.len(), 1, "the plain hip cap stays");
}

#[test]
fn waste_goes_on_the_floors_and_the_slab_and_says_where_from() {
    let rows = starter();
    for (a, line, waste, from) in [
        ("Room, hardwood floor", "Hardwood flooring", "5", "AHF (Bruce), solid strip installation instructions"),
        ("Kitchen", "Hardwood flooring", "5", "AHF (Bruce), solid strip installation instructions"),
        ("Bath, tile floor", "Tile flooring", "10", "search extract, not opened"),
        ("Laundry or utility room", "Tile flooring", "10", "search extract, not opened"),
        ("Slab on grade, 4 in", "Concrete, 4 in slab", "5", "NRMCA CIP 31"),
    ] {
        let r = rows_of(&rows, a);
        let w = one(&r, line);
        assert_eq!((w["Waste %"].as_str(), w["Waste: how sure"].as_str()), (waste, "Assumed"), "{a}");
        assert!(w["Waste: where from"].contains(from), "{a}: {}", w["Waste: where from"]);
    }
}

#[test]
fn every_board_row_has_compound_tape_and_screws_beside_it_and_every_paint_row_a_primer() {
    let rows = starter();
    let usg = "USG, Sheetrock finishing handbook";
    let mut found = 0;
    for (assemblies, board, paint, qty, s) in [(&OUTSIDE[..], "Gypsum board, inside face", "Paint, inside face, two coats", "inside_net_area", ""), (&PARTITIONS[..], "Gypsum board, both sides", "Interior paint, both sides", "both_faces_net_area", ", both sides"), (&ROOMS[..], "Ceiling board", "Ceiling paint, two coats", "floor_area", "")] {
        for a in assemblies {
            let r = rows_of(&rows, a);
            let names: Vec<&str> = r.iter().map(|x| x["Line"].as_str()).collect();
            let at = names.iter().position(|n| *n == board).unwrap_or_else(|| panic!("{a}"));
            let primer = if s.is_empty() { "Primer, one coat".to_string() } else { "Primer, both sides, one coat".to_string() };
            assert_eq!(names[at + 1..at + 4], [format!("Joint compound{s}"), format!("Joint tape{s}"), format!("Board screws{s}")], "{a}: the three after the board");
            let p = names.iter().position(|n| *n == paint).unwrap_or_else(|| panic!("{a}"));
            assert_eq!(names[p - 1], primer, "{a}: the primer before the paint");
            for (line, by, at, made) in [(format!("Joint compound{s}"), "pail", "0.002088889 pail/SF", "Joint compound"), (format!("Joint tape{s}"), "roll", "0.00148 roll/SF", "Joint tape"), (format!("Board screws{s}"), "lb", "0.0027 lb/SF", "Board screws"), (primer.clone(), "gal", "350 SF/gal", "Primer")] {
                let x = one(&r, &line);
                assert_eq!(cells(x, &ORDER), ["Material", qty, by, at, "no", "Assumed", "9", made], "{a}: {line}");
                assert_eq!(x["Waste %"], "", "{a}: {line}");
                let maker = if made == "Primer" { "Benjamin Moore, Ultra Spec 500 Interior Latex Primer N534" } else { usg };
                assert!(x["Ordered at: where from"].starts_with(maker), "{a}: {line}: {}", x["Ordered at: where from"]);
                found += 1;
            }
        }
    }
    assert_eq!(found, 40);
}

#[test]
fn tile_has_thinset_and_grout_and_hardwood_its_paper() {
    let rows = starter();
    for a in ROOMS {
        let r = rows_of(&rows, a);
        let names: Vec<&str> = r.iter().map(|x| x["Line"].as_str()).collect();
        if let Some(t) = names.iter().position(|n| *n == "Tile flooring") {
            assert_eq!(names[t + 1..t + 3], ["Thinset mortar", "Grout"], "{a}");
            assert_eq!(cells(one(&r, "Thinset mortar"), &ORDER), ["Material", "floor_area", "bag", "85 SF/bag", "no", "Assumed", "9", "Thinset mortar"], "{a}");
            assert_eq!(cells(one(&r, "Grout"), &ORDER), ["Material", "floor_area", "bag", "177 SF/bag", "no", "Assumed", "9", "Grout"], "{a}");
            assert!(one(&r, "Thinset mortar")["Ordered at: where from"].starts_with("Custom Building Products"));
            assert!(one(&r, "Grout")["Ordered at: where from"].starts_with("Custom Building Products"));
            assert!(!names.contains(&"Underlayment paper"), "{a}");
        } else {
            let h = names.iter().position(|n| *n == "Hardwood flooring").unwrap_or_else(|| panic!("{a}"));
            assert_eq!(names[h + 1], "Underlayment paper", "{a}");
            let p = one(&r, "Underlayment paper");
            // By the roll of 500 SF since contract 411D (Roberts' Aquabar B, the maker's page).
            assert_eq!(cells(p, &["Cost type", "Quantity", "Ordered by", "Unit cost", "Division", "Made of"]), ["Material", "floor_area", "roll", "$?/roll", "9", "Underlayment paper"], "{a}");
            assert!(!names.contains(&"Thinset mortar"), "{a}");
        }
    }
}

#[test]
fn the_starter_comes_in_whole_with_its_fifty_rows_more() {
    let rows = starter();
    // 241 at contract 410B, and 2 + 2 + 30 + 10 + 4 + 2 (demos/starterrows.md, round 3); 298, 47 and 65 with contract
    // 410D's 4 + 3 rows, two assemblies and two materials (round 4).
    assert_eq!(rows.len() - 1, 298);
    let mut job = Job::new("Starter rows (not a real job)", "test", "test");
    let brought = tables::assemblies_in(&mut job, &rows, None).unwrap();
    assert!(brought.not_used.is_empty(), "{:?}", brought.not_used);
    let mut q = job.world.query::<&Kind>();
    assert_eq!(q.iter(&job.world).filter(|k| **k == Kind::Condition).count(), 47);
    let mut q = job.world.query::<(&Node, &Kind)>();
    let materials: Vec<String> = q.iter(&job.world).filter(|(_, k)| **k == Kind::Material).map(|(n, _)| n.name.clone()).collect();
    assert_eq!(materials.len(), 65, "{materials:?}");
    for m in ["Ridge board, 2x10", "Hip rafter, 2x10", "Joint compound", "Joint tape", "Board screws", "Primer", "Thinset mortar", "Grout", "Underlayment paper"] {
        assert!(materials.iter().any(|x| x == m), "{m}");
    }
}

/// The lines of the estimate on one thing: (description, ordered to four places, amount to the cent, how sure the amount is).
fn line(est: &view::Estimate, path: &str, name: &str) -> (Option<f64>, Option<f64>, Status) {
    let four = |x: Option<f64>| x.map(|v| (v * 1.0e4).round() / 1.0e4);
    let cents = |x: Option<f64>| x.map(|v| (v * 100.0).round() / 100.0);
    let got: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.path == path).collect();
    let l = got.iter().find(|l| l.description == name).unwrap_or_else(|| panic!("{path} has no {name:?}: {:?}", got.iter().map(|l| &l.description).collect::<Vec<_>>()));
    (four(l.priced.value), cents(l.amount.value), l.amount.status)
}

#[test]
fn the_sample_house_prices_the_new_rows_as_worked_by_hand() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let a = Status::Assumed;
    // The ridge as wood, the four hips framed.
    assert_eq!(line(&est, "ridge-0085", "Ridge board, 2x10"), (Some(12.0), Some(30.00), a));
    assert_eq!(line(&est, "ridge-0085", "Ridge cap and vent").1, Some(174.00));
    assert!(est.lines.iter().all(|l| l.description != "Steel ridge beam"), "no steel beam on a ridge of 2x8 rafters");
    for hip in ["hip-0081", "hip-0082", "hip-0083", "hip-0084"] {
        assert_eq!(line(&est, hip, "Hip rafter, 2x10"), (Some(22.5), Some(56.25), a), "{hip}");
        assert_eq!(line(&est, hip, "Hip cap").1, Some(288.00), "{hip}");
    }
    // Waste: the living room's hardwood, the bath's tile, the slab's concrete.
    assert_eq!(line(&est, "room-0039", "Hardwood flooring"), (Some(645.4547), Some(5034.55), a));
    assert_eq!(line(&est, "room-0041", "Tile flooring"), (Some(58.893), Some(376.92), a));
    assert_eq!(line(&est, "floor-0009", "Concrete, 4 in slab"), (Some(14.9625), Some(2468.81), a));
    // What a finisher buys, on the east wall, the partition at 24 and the living room's ceiling. Contract 411D: compound by
    // the pail (SF x 0.002088889, $21.75), tape by the roll (SF x 0.00148, $4.80): 248 SF 0.518 pail $11.27, 0.367 roll
    // $1.76; (contract 464F: the east wall's inside face is
    // 239.25 SF, 0.4998 pail $10.87, 0.3541 roll $1.70; the partition's two faces 203.625 SF, 0.4254 pail $9.25, 0.3014 roll $1.45) 614.7188 SF 1.2841 pail $27.93, 0.9098 roll $4.37.
    for (path, s, want) in [
        ("wall-0011", "", [(0.4998, 10.87), (0.3541, 1.70), (0.646, 3.88), (0.6836, 21.88)]),
        ("wall-0016", ", both sides", [(0.4254, 9.25), (0.3014, 1.45), (0.5498, 3.30), (0.5818, 18.62)]),
        ("room-0039", "", [(1.2841, 27.93), (0.9098, 4.37), (1.6597, 9.96), (1.7563, 56.20)]),
    ] {
        let primer = if s.is_empty() { "Primer, one coat".to_string() } else { "Primer, both sides, one coat".to_string() };
        let names = [format!("Joint compound{s}"), format!("Joint tape{s}"), format!("Board screws{s}"), primer];
        for (n, (q, d)) in names.iter().zip(want) {
            assert_eq!(line(&est, path, n), (Some(q), Some(d), a), "{path}: {n}");
        }
    }
    // Tile's setting materials and hardwood's paper.
    assert_eq!(line(&est, "room-0041", "Thinset mortar"), (Some(0.6299), Some(15.12), a));
    assert_eq!(line(&est, "room-0041", "Grout"), (Some(0.3025), Some(6.66), a));
    // By the roll since contract 411D: 614.7188 / 500 = 1.2294 roll x $58 = $71.31 (was 614.7188 SF at $0.12, $73.77).
    assert_eq!(line(&est, "room-0039", "Underlayment paper"), (Some(1.2294), Some(71.31), a));
    // How many of each: 26 boards, 3 tile floors, 7 hardwood.
    let count = |p: &dyn Fn(&str) -> bool| est.lines.iter().filter(|l| p(&l.description)).count();
    assert_eq!(count(&|d| d.starts_with("Joint compound")), 26);
    assert_eq!(count(&|d| d.starts_with("Primer")), 26);
    assert_eq!(count(&|d| d == "Thinset mortar" || d == "Grout"), 6);
    assert_eq!(count(&|d| d == "Underlayment paper"), 7);
    // The recap, as worked by hand.
    let row = |c: Class| est.classes.iter().find(|x| x.class == c).and_then(|x| x.total.value).map(|x| (x * 100.0).round() / 100.0);
    // Contract 411D: -332.24 (demos/yard.md y22). Contract 410D: +17.90 (demos/samplejob.md round 9).
    // Contract 452B2, the starter's waste: +1,034.02.
    // Contract 488F2a (call 511, ruling 1): Material +36.11, Labor +67.28, job cost +103.39 (demos/samplejob.md round 11).
    // Contract 488F2, the house's mistakes mended: Material +171.93, Labor +44.98, job cost +249.97 (demos/samplejob.md).
    assert_eq!(row(Class::Material), Some(126_499.31));
    assert_eq!(row(Class::Labor), Some(41_993.79));
    assert_eq!(est.job_cost.value.map(|x| (x * 100.0).round() / 100.0), Some(355_347.19));
    assert_eq!(est.price.value.map(|x| (x * 100.0).round() / 100.0), Some(422_152.46));
    // 354 Material lines and 121 more (104 beside the board, 6 beside the tile, 7 of paper, 4 hip rafters; the ridge's one for one).
    assert_eq!(est.classes.iter().find(|x| x.class == Class::Material).map(|x| x.total.members), Some(475));
}
