//! Contract 461S (call 461 point 5): a yard's unit words by one table, a price by another size of the same measure
//! converted and said, and every pair that needs a size the row does not give refused. The figures by hand are beside
//! each; every name and price is made up.

use buildos_world::editing::Entered;
use buildos_world::tables::{self, Brought};
use buildos_world::units::{parse_measure, parse_price, price_by, same_unit_word, unit_meant, unit_word};
use buildos_world::value::Status;
use buildos_world::{sample, Job, Supply};

fn known() -> Entered<'static> {
    Entered { status: Status::Known, source: "a yard's list (made up)" }
}

fn list(rows: &[[&str; 3]]) -> Vec<Vec<String>> {
    let head = ["Item", "UOM", "Price"];
    std::iter::once(&head).chain(rows).map(|r| r.iter().map(|c| c.to_string()).collect()).collect()
}

fn bring(job: &mut Job, rows: &[[&str; 3]], add: bool) -> Brought {
    tables::prices_in(job, &list(rows), None, None, add, Some(known())).unwrap()
}

fn material(job: &mut Job, name: &str) -> Supply {
    let at = tables::prices_out(job).iter().any(|r| r[0] == name);
    assert!(at, "{name} is not in the price list");
    let path = buildos_world::pricelist::price_list(job).rows.into_iter().find(|r| r.name == name).unwrap().path;
    let e = job.find(&path).unwrap();
    job.world.get::<Supply>(e).unwrap().clone()
}

/// A job with one material bought by `by`, at `price`.
fn bought_by(by: &str, price: &str) -> Job {
    let mut job = sample::house();
    let b = bring(&mut job, &[["Made-up stock", by, price]], true);
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    job
}

#[test]
fn a_yards_words_are_the_units_they_mean() {
    for (unit, words) in [
        ("sheet", "SHT sht sheets Sheet."),
        ("gal", "gallon gallons GAL."),
        ("roll", "rl rolls"),
        ("box", "bx boxes"),
        ("bundle", "bdl BNDL"),
        ("lb", "lbs pound"),
        ("SQ", "square squares"),
        ("EA", "each EA."),
        ("piece", "pc pcs"),
    ] {
        for w in words.split(' ') {
            assert_eq!(unit_word(w), Some(unit), "{w}");
        }
    }
    for (unit, words) in [("SF", ["SQFT", "sq ft", "Sq. Ft.", "s.f.", "square feet"]), ("LF", ["lin ft", "lin. ft.", "l.f.", "linear feet", "LF"]), ("CY", ["cu yd", "yd3", "cubic yards", "C.Y.", "yd\u{b3}"])] {
        for w in words {
            assert_eq!(unit_word(w), Some(unit), "{w}");
        }
    }
    // Written as the program writes it but for its capitals: left as written. A word not in the table is only itself.
    assert_eq!((unit_meant("Gal."), unit_meant("tube"), unit_meant("SHT")), ("Gal".into(), "tube".into(), "sheet".into()));
    assert_eq!(unit_word("sq in"), None);
    assert!(!same_unit_word("tube", "roll") && !same_unit_word("SF", "SQ"));
}

#[test]
fn a_price_is_by_another_size_only_where_the_size_is_exact() {
    for (x, from, to, by_hand) in [
        (310.0, "SQ", "SF", 3.10),
        (3.10, "SF", "SQ", 310.0),
        (72.0, "SY", "SF", 8.0),
        (45.0, "M", "EA", 0.045),
        (7.33, "C", "EA", 0.0733),
        (650.0, "M", "BF", 0.65),
        (650.0, "MBF", "BF", 0.65),
        (88.0, "C", "LF", 0.88),
        (120.0, "MSF", "SF", 0.12),
    ] {
        assert_eq!(price_by(x, from, to), Some(by_hand), "{x} {from} {to}");
    }
    for (from, to) in [("LF", "piece"), ("EA", "LF"), ("SF", "roll"), ("SQ", "roll"), ("SF", "sheet"), ("M", "SF"), ("C", "sheet"), ("MBF", "EA"), ("MBF", "LF"), ("bundle", "SQ"), ("CY", "SF"), ("EA", "BF")] {
        assert_eq!((price_by(1.0, from, to), price_by(1.0, to, from)), (None, None), "{from} {to}");
    }
}

#[test]
fn a_converted_price_is_said_and_keeps_the_yards_own_figure() {
    // 310 by the SQ is 3.10 by the SF.
    let mut job = bought_by("SF", "2.90");
    let b = bring(&mut job, &[["Made-up stock", "SQ", "310"]], false);
    assert_eq!(b.done, ["Made-up stock: $2.90/SF becomes $3.10/SF; $310.00/SQ taken as $3.10/SF"]);
    let s = material(&mut job, "Made-up stock");
    assert_eq!((s.price.value, s.price.unit.as_str(), s.price.source.as_str(), s.price.status), (Some(3.1), "$/SF", "a yard's list (made up) ($310.00/SQ)", Status::Known));
    // 650 by the thousand on a material by the BF is 0.65, said to the places it needs where it needs more: 4.55 by the M is 0.00455.
    let mut job = bought_by("BF", "0.60");
    assert_eq!(bring(&mut job, &[["Made-up stock", "M", "650"]], false).done, ["Made-up stock: $0.60/BF becomes $0.65/BF; $650.00/M taken as $0.65/BF"]);
    let mut job = bought_by("EA", "0.005");
    assert!(bring(&mut job, &[["Made-up stock", "EA", "$4.55/M"]], false).done[0].ends_with("$4.55/M taken as $0.00455/EA"));
    // A row of pcs at a price by the thousand: 6 by the M is 0.006 each. A thing bought by the piece is not the each.
    let mut job = bought_by("EA", "0.005");
    assert!(bring(&mut job, &[["Made-up stock", "pcs", "$6/M"]], false).done[0].ends_with("$6.00/M taken as $0.006/EA"));
    let mut job = bought_by("piece", "0.005");
    assert_eq!(bring(&mut job, &[["Made-up stock", "piece", "$6/M"]], false).not_used.len(), 1);
    // Far from the job's once converted: held, and the yard's figure said. 45 by the SQ is 0.45, under half of 2.90.
    let mut job = bought_by("SF", "2.90");
    let b = bring(&mut job, &[["Made-up stock", "SQ", "45"]], false);
    assert!(b.done.is_empty() && b.held.len() == 1 && b.held[0].ends_with("$45.00/SQ taken as $0.45/SF"), "{:?}", b.held);
}

#[test]
fn a_pair_that_needs_a_size_is_refused_by_name_and_sets_nothing() {
    for (by, unit, price) in [("roll", "SF", "0.20"), ("roll", "SQ", "30"), ("piece", "LF", "0.90"), ("SF", "M", "800"), ("LF", "MBF", "650"), ("sheet", "M", "900")] {
        let mut job = bought_by(by, "5.00");
        let b = bring(&mut job, &[["Made-up stock", unit, price]], false);
        assert_eq!(b.not_used.len(), 1, "{by} {unit}");
        assert_eq!(b.not_used[0].1, format!("Made-up stock: priced by the {unit}; the job buys Made-up stock by the {by}"));
        assert_eq!(material(&mut job, "Made-up stock").price.value, Some(5.0));
    }
    // The price's thousand is of the each the row says, and the job buys by the LF: an each is not a length.
    let mut job = bought_by("LF", "5.00");
    assert_eq!(bring(&mut job, &[["Made-up stock", "EA", "$5000/M"]], false).not_used.len(), 1);
}

#[test]
fn a_price_is_read_with_a_word_for_its_stroke_and_words_are_not_a_price() {
    for typed in ["13.90 per sheet", "$13.90 / sheet", "13.90/sht", "13.90 PER SHT", "$13.90 sheets", "13.90"] {
        let mut job = bought_by("sheet", "14.20");
        assert_eq!(bring(&mut job, &[["Made-up stock", "sheet", typed]], false).done, ["Made-up stock: $14.20/sheet becomes $13.90/sheet"], "{typed}");
    }
    for typed in ["call for price", "13.90 net", "1e3", "2 weeks", "per sheet", "0.27 SF"] {
        let mut job = bought_by("sheet", "14.20");
        assert_eq!(bring(&mut job, &[["Made-up stock", "sheet", typed]], false).not_used.len(), 1, "{typed}");
    }
}

#[test]
fn two_rows_of_a_material_the_job_has_not_are_set_against_each_other_by_one_unit() {
    let mut job = sample::house();
    let b = bring(&mut job, &[["Made-up new stock", "SQ", "450"], ["Made-up new stock", "SF", "4.60"]], true);
    assert_eq!(b.not_used.len(), 2, "{:?}", b.not_used);
    assert!(b.not_used[0].1.contains("two prices, $450.00/SQ and $460.00/SQ; neither was used"), "{}", b.not_used[0].1);
}

#[test]
fn a_typed_measure_and_a_typed_price_read_the_same_words() {
    assert_eq!((parse_measure("60 square feet"), parse_measure("4 pcs"), parse_measure("10 yd3")), (Ok((60.0, "SF")), Ok((4.0, "EA")), Ok((10.0, "CY"))));
    assert!(parse_measure("4 rolls").is_err());
    assert_eq!(parse_price("$4.25/Sq. Ft.", "$/SF"), Ok(4.25));
    // A price typed on a line is not carried from one unit to another.
    assert!(parse_price("$310/SQ", "$/SF").is_err());
}

#[test]
fn an_assembly_library_and_a_workbooks_order_say_their_units_in_the_yards_words() {
    // The same library with its sheets, squares and pounds written another way is the same library: nothing differs.
    let mut job = sample::house();
    let sheet: Vec<Vec<String>> = {
        tables::assemblies_out(&mut job)
    };
    let other: Vec<Vec<String>> = sheet.iter().map(|r| r.iter().map(|c| c.replace("/sheet", "/SHT").replace("/SF", "/SQFT").replace("/lb", "/lbs")).collect()).collect();
    let mut fresh = sample::house();
    let b = tables::assemblies_in(&mut fresh, &other, None).unwrap();
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    // How a material is ordered: "1.1 lbs/sq ft" on one bought by the lb is lb to the SF.
    let mut job = bought_by("lb", "2.00");
    let rows: Vec<Vec<String>> = [["Material", "Bought by", "Price", "Ordered at"], ["Made-up stock", "LBS", "2.10", "1.1 lbs/sq ft"]].iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect();
    let b = tables::prices_in(&mut job, &rows, None, None, false, Some(known())).unwrap();
    assert!(b.not_used.is_empty(), "{:?}", b.not_used);
    let order = material(&mut job, "Made-up stock").order.unwrap();
    assert_eq!((order.unit.as_str(), order.factor.unit.as_str(), order.factor.value), ("lb", "lb/SF", Some(1.1)));
}
