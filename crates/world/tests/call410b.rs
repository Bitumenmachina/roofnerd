//! Call 410 point 5 (b), contract 410B: the finish trades' labor, and ceilings as rows a trade can read. The figures are
//! worked by hand in `demos/samplejob.md`, round 7, and `demos/starterrows.md`, round 2. Every job and price here is made up.

use buildos_world::building::shape::csv_rows;
use buildos_world::components::*;
use buildos_world::value::Status;
use buildos_world::*;

/// The starter's rows, under its headings.
fn starter() -> Vec<Vec<String>> {
    csv_rows(tables::STARTER_LIBRARY)
}

/// One assembly's rows, each as its cells by heading.
fn rows_of(rows: &[Vec<String>], assembly: &str) -> Vec<std::collections::BTreeMap<String, String>> {
    let head = &rows[0];
    rows[1..].iter().filter(|r| r.first().map(String::as_str) == Some(assembly)).map(|r| head.iter().cloned().zip(r.iter().cloned()).collect()).collect()
}

fn find<'a>(rows: &'a [std::collections::BTreeMap<String, String>], line: &str) -> Vec<&'a std::collections::BTreeMap<String, String>> {
    rows.iter().filter(|r| r["Line"] == line).collect()
}

/// A labor row of the starter: by the hour and no wage; its production rate Assumed, from a page of a published guide
/// (contract 464L), or, where no guide gave one, none, and said.
fn is_labor_row(r: &std::collections::BTreeMap<String, String>, quantity: &str, per: &str, division: &str) {
    let cells = |k: &str| r[k].as_str();
    let from = cells("Ordered at: where from");
    let (sure, from_as) = if per.starts_with("unknown") { ("Unknown", "no production rate entered") } else { ("Assumed", from) };
    assert!(per.starts_with("unknown") || (from.starts_with("starter, to be confirmed: ") && from.contains(", p. ")), "{:?}: {from}", r["Line"]);
    assert_eq!(
        (cells("Cost type"), cells("Quantity"), cells("Ordered by"), cells("Ordered at"), cells("Whole ones only"), cells("Ordered at: how sure"), cells("Ordered at: where from"), cells("Unit cost"), cells("Unit cost: how sure"), cells("Division"), cells("Made of")),
        ("Labor", quantity, "hr", per, "no", sure, from_as, "$?/hr", "Unknown", division, ""),
        "{:?}",
        r["Line"]
    );
}

const OUTSIDE: [&str; 4] = ["Exterior wall, 2x6, lap siding", "Exterior wall, 2x6, lap siding over a stone wainscot", "Exterior wall, 2x6, brick veneer", "Exterior wall, 2x6, stucco"];
const ROOMS: [&str; 4] = ["Room, hardwood floor", "Bath, tile floor", "Kitchen", "Laundry or utility room"];

#[test]
fn the_outside_walls_name_the_board_by_its_face_and_carry_three_labor_rows() {
    let rows = starter();
    for a in OUTSIDE {
        let r = rows_of(&rows, a);
        assert!(find(&r, "Gypsum board, hung and finished").is_empty(), "{a}");
        let board = find(&r, "Gypsum board, inside face");
        assert_eq!(board.len(), 1, "{a}");
        let b = board[0];
        assert_eq!((b["Cost type"].as_str(), b["Quantity"].as_str(), b["Waste %"].as_str(), b["Ordered by"].as_str(), b["Ordered at"].as_str(), b["Whole ones only"].as_str(), b["Made of"].as_str(), b["Division"].as_str()), ("Material", "inside_net_area", "10", "sheet", "32 SF/sheet", "no", "Gypsum board", "9"), "{a}");
        for (line, per, division) in [("Insulate the wall", "83 SF/hr", "7"), ("Hang and finish the board", "21 SF/hr", "9"), ("Paint the inside face", "67 SF/hr", "9")] {
            let l = find(&r, line);
            assert_eq!(l.len(), 1, "{a}: {line}");
            is_labor_row(l[0], if line == "Insulate the wall" { "net_area" } else { "inside_net_area" }, per, division);
        }
    }
    for a in ["Interior partition, 2x4", "Interior partition, 2x6"] {
        let r = rows_of(&rows, a);
        for (line, per) in [("Hang and finish the board", "21 SF/hr"), ("Paint the partition", "67 SF/hr")] {
            let l = find(&r, line);
            assert_eq!(l.len(), 1, "{a}: {line}");
            is_labor_row(l[0], "both_faces_net_area", per, "9");
        }
    }
}

#[test]
fn a_rooms_ceiling_is_board_and_paint_and_the_work_of_each_and_its_floor_is_laid() {
    let rows = starter();
    assert!(rows.iter().all(|r| r.get(7).map(String::as_str) != Some("Ceiling, gypsum board and paint")), "the old ceiling row is gone");
    for a in ROOMS {
        let r = rows_of(&rows, a);
        let board = find(&r, "Ceiling board");
        assert_eq!(board.len(), 1, "{a}");
        let b = board[0];
        assert_eq!(
            (b["Cost type"].as_str(), b["Quantity"].as_str(), b["Waste %"].as_str(), b["Ordered by"].as_str(), b["Ordered at"].as_str(), b["Whole ones only"].as_str(), b["Ordered at: how sure"].as_str(), b["Made of"].as_str(), b["Division"].as_str()),
            // Worked exact on the line and bought whole once on the job (call 423 point 3, contract 411D): "no".
            ("Material", "floor_area", "10", "sheet", "32 SF/sheet", "no", "Known", "Gypsum board", "9"),
            "{a}"
        );
        let paint = find(&r, "Ceiling paint, two coats");
        assert_eq!(paint.len(), 1, "{a}");
        let p = paint[0];
        // The walls' paint row's order, word for word.
        let walls = rows_of(&rows, "Interior partition, 2x4");
        let w = find(&walls, "Interior paint, both sides")[0];
        assert_eq!((p["Cost type"].as_str(), p["Quantity"].as_str(), p["Made of"].as_str(), p["Division"].as_str()), ("Material", "floor_area", "Paint", "9"), "{a}");
        for k in ["Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: where from", "Waste %"] {
            assert_eq!(p[k], w[k], "{a}: {k}");
        }
        for (line, per) in [("Hang and finish the ceiling", "16 SF/hr"), ("Paint the ceiling", "67 SF/hr")] {
            let l = find(&r, line);
            assert_eq!(l.len(), 1, "{a}: {line}");
            is_labor_row(l[0], "floor_area", per, "9");
        }
        let flooring: Vec<_> = r.iter().filter(|x| x["Cost type"] == "Material" && x["Line"].ends_with(" flooring")).collect();
        assert_eq!(flooring.len(), 1, "{a}");
        let lay = find(&r, "Lay the flooring");
        assert_eq!(lay.len(), 1, "{a}");
        is_labor_row(lay[0], "floor_area", if matches!(a, "Room, hardwood floor" | "Kitchen") { "31 SF/hr" } else { "6 SF/hr" }, &flooring[0]["Division"]);
    }
    let kitchen = rows_of(&rows, "Kitchen");
    let set = find(&kitchen, "Set the cabinets and tops");
    assert_eq!(set.len(), 1);
    is_labor_row(set[0], "1", "unknown hr/EA", "6");
    // 208 rows and 33 more; the assemblies as they were.
    // 291 with contract 410C's fifty rows (demos/starterrows.md, round 3); 298 and 47 with contract 410D's seven (round 4).
    assert_eq!(rows.len() - 1, 298);
    let mut job = Job::new("Starter rows (not a real job)", "test", "test");
    tables::assemblies_in(&mut job, &rows, None).unwrap();
    let mut q = job.world.query::<&Kind>();
    // 45 with contract 410C's ridge board and framed hip.
    assert_eq!(q.iter(&job.world).filter(|k| **k == Kind::Condition).count(), 47);
}

/// The lines of the estimate on one thing: (description, hours or ordered, amount to the cent, how sure the amount is).
fn on(est: &view::Estimate, path: &str) -> Vec<(String, Option<f64>, Option<f64>, Status)> {
    let four = |x: Option<f64>| x.map(|v| (v * 1.0e4).round() / 1.0e4);
    let cents = |x: Option<f64>| x.map(|v| (v * 100.0).round() / 100.0);
    est.lines.iter().filter(|l| l.path == path).map(|l| (l.description.clone(), four(l.priced.value), cents(l.amount.value), l.amount.status)).collect()
}

fn line(est: &view::Estimate, path: &str, name: &str) -> (Option<f64>, Option<f64>, Status) {
    let got = on(est, path);
    let l = got.iter().find(|l| l.0 == name).unwrap_or_else(|| panic!("{path} has no {name:?}: {:?}", got.iter().map(|l| &l.0).collect::<Vec<_>>()));
    (l.1, l.2, l.3)
}

#[test]
fn the_sample_house_puts_the_finish_trades_to_work_and_prices_its_ceilings_as_worked_by_hand() {
    let mut job = sample::house_assembled();
    let est = view::estimate(&mut job);
    let a = Status::Assumed;
    // The east wall (wall-0011): the board by its new name; three new labor lines. Contract 464F: the inside face
    // is 27.125 ft, 239.25 SF: x 1.10 / 32 x $14.20 = $116.78; 239.25 / 30 SF/hr = 7.975 hr; 239.25 / 100 = 2.3925 hr.
    assert_eq!(line(&est, "wall-0011", "Gypsum board, inside face").1, Some(116.78));
    assert_eq!(line(&est, "wall-0011", "Insulate the wall"), (Some(1.6867), Some(80.96), a)); // 253 SF of its outside face since call 511 / 150; 248 before
    assert_eq!(line(&est, "wall-0011", "Hang and finish the board"), (Some(7.975), Some(446.60), a));
    assert_eq!(line(&est, "wall-0011", "Paint the inside face"), (Some(2.3925), Some(124.41), a));
    // The partition at 24 (wall-0016), both sides: 203.625 SF of face (contract 464F).
    assert_eq!(line(&est, "wall-0016", "Hang and finish the board"), (Some(6.7875), Some(380.10), a));
    assert_eq!(line(&est, "wall-0016", "Paint the partition"), (Some(2.0363), Some(105.89), a));
    // The living room (room-0039), hardwood, and the bath (room-0041), tile.
    // Contract 411D: 614.7188 SF x 1.10 / 32 = 21.131 sheet x $14.20 = $300.06 (was 22 sheets, $312.40); the bath's
    // 53.5391 x 1.10 / 32 = 1.8404 sheet x $14.20 = $26.13 (was 2, $28.40).
    assert_eq!(line(&est, "room-0039", "Ceiling board").0, Some(21.131), "21.131 sheets");
    for (room, want) in [("room-0039", [300.06, 141.39, 1376.97, 399.57, 1376.97]), ("room-0041", [26.13, 12.31, 119.93, 34.80, 249.85])] {
        let got: Vec<Option<f64>> = ["Ceiling board", "Ceiling paint, two coats", "Hang and finish the ceiling", "Paint the ceiling", "Lay the flooring"].iter().map(|n| line(&est, room, n).1).collect();
        assert_eq!(got, want.iter().map(|x| Some(*x)).collect::<Vec<_>>(), "{room}");
    }
    assert_eq!(line(&est, "room-0041", "Lay the flooring").0, Some(4.4616), "tile, 12 SF/hr");
    assert_eq!(line(&est, "room-0040", "Set the cabinets and tops"), (Some(16.0), Some(896.00), a));
    // No old line is left, and no material is made for the old ceiling.
    assert!(est.lines.iter().all(|l| l.description != "Ceiling, gypsum board and paint" && l.description != "Gypsum board, hung and finished"));
    let mut q = job.world.query::<(&Node, &Kind)>();
    assert!(q.iter(&job.world).all(|(n, k)| !(*k == Kind::Material && n.name == "Ceiling, gypsum board and paint")));
    // Every new labor line has its hours and is the estimator's own.
    let new = ["Insulate the wall", "Hang and finish the board", "Paint the inside face", "Paint the partition", "Hang and finish the ceiling", "Paint the ceiling", "Lay the flooring", "Set the cabinets and tops"];
    let labor: Vec<&view::SheetLine> = est.lines.iter().filter(|l| new.contains(&l.description.as_str())).collect();
    assert_eq!(labor.len(), 71);
    assert!(labor.iter().all(|l| l.class == Some(Class::Labor) && l.priced.value.is_some() && l.amount.status == Status::Assumed), "every new labor line has hours and is Assumed");
    // The recap, as worked by hand.
    let row = |c: Class| est.classes.iter().find(|x| x.class == c).and_then(|x| x.total.value).map(|x| (x * 100.0).round() / 100.0);
    // Contract 410C (round 8): +2,200.01. Contract 411D: -332.24. Contract 410D (round 9): +17.90.
    // Contract 452B2, the starter's waste: +1,034.02.
    // Contract 488F2a (call 511, ruling 1): Material +36.11, Labor +67.28, job cost +103.39 (demos/samplejob.md round 11).
    // Contract 488F2: Material +171.93, Labor +44.98, the slab's subcontract lines +145.56, the attic ducts -112.50: +249.97.
    assert_eq!(row(Class::Material), Some(126_499.31));
    assert_eq!(row(Class::Labor), Some(41_993.79));
    let hours = est.classes.iter().find(|x| x.class == Class::Labor).and_then(|x| x.hours).map(|(h, _)| (h * 1.0e4).round() / 1.0e4);
    assert_eq!(hours, Some(756.0469));
    assert_eq!(est.job_cost.value.map(|x| (x * 100.0).round() / 100.0), Some(355_347.19));
    assert_eq!(est.price.value.map(|x| (x * 100.0).round() / 100.0), Some(422_152.46));
}
