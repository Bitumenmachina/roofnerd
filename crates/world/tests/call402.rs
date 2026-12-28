//! Call 402, contract 402L: the starter's rows a yard can quote, and a floor framed once. The figures are worked by hand
//! in `demos/starterrows.md`. Every job here is made up.

use buildos_world::building::shape::csv_rows;
use buildos_world::components::*;
use buildos_world::editing as ed;
use buildos_world::value::Status;
use buildos_world::view;
use buildos_world::*;

fn assumed() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "made-up" }
}

/// The starter's rows, under its headings.
fn starter() -> Vec<Vec<String>> {
    csv_rows(tables::STARTER_LIBRARY)
}

fn rows_of<'a>(rows: &'a [Vec<String>], assembly: &str) -> Vec<&'a Vec<String>> {
    rows.iter().filter(|r| r.first().map(String::as_str) == Some(assembly)).collect()
}

/// A new job with the starter in it.
fn job_with_starter() -> Job {
    let mut job = Job::new("Starter rows (not a real job)", "test", "test");
    tables::assemblies_in(&mut job, &starter(), None).unwrap();
    job
}

#[test]
fn the_framed_floor_has_no_floor_framing_line() {
    let rows = starter();
    let at = rows[0].iter().position(|h| h == "Line").unwrap();
    let lines: Vec<&str> = rows_of(&rows, "Framed floor").iter().map(|r| r[at].as_str()).collect();
    assert_eq!(lines, ["Subfloor", "Floor joists, 2x10 at 16 in", "Rim joist, 2x10", "Frame the floor and lay the subfloor"]);
}

#[test]
fn the_2x6_partition_is_the_2x4_one_in_2x6_and_follows_it() {
    let rows = starter();
    let four = rows_of(&rows, "Interior partition, 2x4");
    let six = rows_of(&rows, "Interior partition, 2x6");
    assert_eq!(six.len(), four.len());
    for (a, b) in four.iter().zip(&six) {
        let mut want: Vec<String> = a.iter().map(|c| if c == "Interior partition, 2x4" { "Interior partition, 2x6".to_string() } else { c.replace("2x4", "2x6") }).collect();
        // Contract 464L: its framing has 1.125 bd ft/SF where the 2x4's has 0.75, so at one guide's 45 man-hours to 1,000 bd ft it
        // goes slower: 1,000 / (45 x 1.125) = 19.75, 20 SF/hr, where the 2x4's is 1,000 / (45 x 0.75) = 29.63, 30.
        if a[7] == "Frame the partition" {
            assert_eq!(a[17], "30 SF/hr");
            want[17] = "20 SF/hr".into();
            want[20] = want[20].replace("0.75 bd ft/SF", "1.125 bd ft/SF");
        }
        assert_eq!(b.as_slice(), want.as_slice());
    }
    // Placed after it: the row after the 2x4's last is the 2x6's first.
    let last = rows.iter().rposition(|r| r[0] == "Interior partition, 2x4").unwrap();
    assert_eq!(rows[last + 1][0], "Interior partition, 2x6");
    // It comes in with the rest: 43 assemblies.
    let mut job = Job::new("Starter rows (not a real job)", "test", "test");
    tables::assemblies_in(&mut job, &rows, None).unwrap();
    let mut q = job.world.query::<&Kind>();
    // 45 with contract 410C's two.
    assert_eq!(q.iter(&job.world).filter(|k| **k == Kind::Condition).count(), 47);
}

#[test]
fn paint_weather_barrier_underlayment_and_vapor_barrier_are_bought_at_a_makers_coverage() {
    let mut job = job_with_starter();
    let mut q = job.world.query::<(&Node, &Kind, &Supply)>();
    let have: Vec<(String, Supply)> = q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Material).map(|(n, _, s)| (n.name.clone(), s.clone())).collect();
    for (material, unit, factor, per, maker) in [
        ("Paint", "gal", 200.0, "SF/gal", "Benjamin Moore"),
        ("Weather barrier", "roll", 900.0, "SF/roll", "DuPont"),
        ("Underlayment", "roll", 1000.0, "SF/roll", "IKO"),
        ("Vapor barrier", "roll", 2940.0, "SF/roll", "Stego Industries"),
    ] {
        let s = &have.iter().find(|(n, _)| n == material).unwrap_or_else(|| panic!("{material} is a material of the starter")).1;
        let o = s.order.as_ref().unwrap_or_else(|| panic!("{material} is ordered"));
        assert_eq!((o.unit.as_str(), o.factor.value, o.factor.unit.as_str(), o.round_up), (unit, Some(factor), per, false), "{material}: a line carries its share (call 408)");
        assert_eq!(o.factor.status, Status::Assumed, "{material}: the product bought decides");
        assert!(o.factor.source.contains(maker), "{material}: {}", o.factor.source);
        assert_eq!(s.price.unit, format!("$/{unit}"), "{material}: bought by the {unit}");
    }
}

#[test]
fn a_wet_wall_of_2x6_and_a_floor_framed_once_come_to_the_figures_worked_by_hand() {
    let mut job = job_with_starter();
    let ground = ed::storey(&mut job, "ground", "0 ft", "9 ft", assumed()).unwrap();
    let upper = ed::storey(&mut job, "upper", "9 ft", "9 ft", assumed()).unwrap();
    let wet = ed::wall_type(&mut job, "Wet wall, 6 in", "6 in", assumed()).unwrap();
    let wall = ed::walls(&mut job, &ground, &wet, &[[40.0, 0.0], [52.0, 0.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap().remove(0);
    ed::type_priced_as(&mut job, &wet, Some("Interior partition, 2x6")).unwrap();
    let ft = ed::floor_type(&mut job, "Floor, 12 in", "12 in", assumed()).unwrap();
    let floor = ed::floor(&mut job, &upper, &ft, ed::FloorBy::Points(&[[0.0, 10.0], [20.0, 10.0], [20.0, 26.0], [0.0, 26.0]]), assumed()).unwrap().path;
    ed::type_priced_as(&mut job, &ft, Some("Framed floor")).unwrap();
    job.derive();
    let est = view::estimate(&mut job);
    let on = |path: &str| -> Vec<(String, Option<String>, Option<f64>, Option<f64>, String)> {
        est.lines.iter().filter(|l| l.path == path).map(|l| (l.description.clone(), l.made_of.clone(), l.quantity.value, l.priced.value, l.priced.unit.clone())).collect()
    };
    let r = |x: Option<f64>| x.map(|v| (v * 1.0e4).round() / 1.0e4);
    let got: Vec<(String, Option<String>, Option<f64>, Option<f64>, String)> = on(&wall).into_iter().map(|(d, m, q, p, u)| (d, m, r(q), r(p), u)).collect();
    let s = |x: &str| x.to_string();
    let want = vec![
        (s("Studs, 2x6 at 16 in"), Some(s("Stud, 2x6")), Some(10.0), Some(11.0), s("EA")),
        (s("Plates, 2x6"), Some(s("Plate, 2x6")), Some(36.0), Some(3.0), s("piece")),
        (s("Headers, two 2x10"), Some(s("Header")), Some(0.0), Some(0.0), s("LF")),
        (s("Rough sills, 2x6"), Some(s("Sill, 2x6")), Some(0.0), Some(0.0), s("LF")),
        // Worked exact on the line since contract 411D: 216 x 1.10 / 32 = 7.425 sheet; tape 216 x 0.00148 = 0.31968,
        // 0.3197 roll; compound 216 x 0.002088889 = 0.4512 pail (USG's rate over the package).
        (s("Gypsum board, both sides"), Some(s("Gypsum board")), Some(216.0), Some(7.425), s("sheet")),
        // Contract 410C: beside the board, what a finisher buys; before the paint, its primer (demos/starterrows.md, round 3).
        (s("Joint compound, both sides"), Some(s("Joint compound")), Some(216.0), Some(0.4512), s("pail")),
        (s("Joint tape, both sides"), Some(s("Joint tape")), Some(216.0), Some(0.3197), s("roll")),
        (s("Board screws, both sides"), Some(s("Board screws")), Some(216.0), Some(0.5832), s("lb")),
        (s("Primer, both sides, one coat"), Some(s("Primer")), Some(216.0), Some(0.6171), s("gal")),
        (s("Interior paint, both sides"), Some(s("Paint")), Some(216.0), Some(1.08), s("gal")),
    ];
    assert_eq!(got[..10], want[..], "the wet wall's material lines");
    assert_eq!((got[10].0.as_str(), got[10].2), ("Frame the partition", Some(108.0)));
    let lines: Vec<String> = on(&floor).into_iter().map(|l| l.0).collect();
    assert_eq!(lines, ["Subfloor", "Floor joists, 2x10 at 16 in", "Rim joist, 2x10", "Frame the floor and lay the subfloor"]);
    let fl = on(&floor);
    assert_eq!((fl[0].3, fl[1].3, fl[2].3, fl[3].2), (Some(10.5), Some(16.0), Some(40.0), Some(320.0)), "320 x 1.05 / 32 = 10.5 sheets (10 with no waste: contract 452B2), 16 joists, 40 LF of rim, 320 SF framed");
}

#[test]
fn the_sample_prices_its_wet_walls_as_2x6_and_buys_paint_by_the_gallon_and_three_materials_by_the_roll() {
    // Worked by hand in demos/samplejob.md, "Round 4".
    let mut job = buildos_world::sample::house_assembled();
    let est = view::estimate(&mut job);
    let cents = |x: Option<f64>| x.map(|v| (v * 100.0).round() / 100.0);
    for wet in ["wall-0017", "wall-0052"] {
        let lines: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.path == wet).collect();
        let names: Vec<&str> = lines.iter().map(|l| l.description.as_str()).collect();
        assert_eq!(names, ["Studs, 2x6 at 16 in", "Plates, 2x6", "Headers, two 2x10", "Gypsum board, both sides", "Joint compound, both sides", "Joint tape, both sides", "Board screws, both sides", "Primer, both sides, one coat", "Interior paint, both sides", "Frame the partition", "Hang and finish the board", "Paint the partition"], "{wet}");
        assert_eq!(cents(lines[0].amount.value), Some(68.50), "{wet}: 10 studs at $6.85");
        assert_eq!(cents(lines[1].amount.value), Some(40.80), "{wet}: 3 plates at $13.60");
    }
    let mut q = job.world.query::<(&Node, &Kind, &Supply)>();
    let have: Vec<(String, Supply)> = q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Material).map(|(n, _, s)| (n.name.clone(), s.clone())).collect();
    for (material, price, unit) in [("Paint", 46.0, "$/gal"), ("Weather barrier", 175.0, "$/roll"), ("Underlayment", 95.0, "$/roll"), ("Vapor barrier", 340.0, "$/roll")] {
        let s = &have.iter().find(|(n, _)| n == material).unwrap().1;
        assert_eq!((s.price.value, s.price.unit.as_str(), s.price.status, s.price.source.as_str()), (Some(price), unit, Status::Assumed, buildos_world::sample::assembled::BOOK), "{material}");
    }
    // Contract 464F: paint on the inside faces (32.2692 gal; was 33.0479) and the barrier on the outside faces (2.546 rolls;
    // was 2.5039: 37.9 SF more at the outside corners).
    // What each orders over the house, the lines' shares added (call 408; the job's total is not rounded up yet): 25.6778
    // gal, 2.5039 rolls, 1.4088 rolls (four shares at four places), 0.3810 roll. The paint is 33.0479 gal with the ten
    // ceilings' 10.5796 (contract 410B, samplejob.md round 7; 22.4683 at round 6). With the 10 % waste of contract 452B2 the
    // eight walls' barrier is 2.8006 rolls and the four planes' underlayment 1.5496. Contract 488F2: the slab to the outside face, 1,154.25 /
    // 1,120 of 0.3810 = 0.3926 roll; the doors 6 ft 8 in and 2 ft 8 in, 0.0015 gal of paint beside them.
    let ordered = |m: &str| -> f64 { (est.lines.iter().filter(|l| l.made_of.as_deref() == Some(m)).filter_map(|l| l.priced.value).sum::<f64>() * 1.0e4).round() / 1.0e4 };
    assert_eq!((ordered("Paint"), ordered("Weather barrier"), ordered("Underlayment"), ordered("Vapor barrier")), (32.2707, 2.8006, 1.5496, 0.3926));
}
