//! Call 482 points 1 to 4 (contract 482E): a line is no surer than the thing it is on. The figures are worked by hand in
//! `demos/linesure.md`. Every name and price is made up.

use buildos_world::export::{self, Lens};
use buildos_world::value::Status;
use buildos_world::{sample, view, vif, Division};

/// The sample's lines on things not Known are marked, each as its thing is, and each keeps its dollars: a total with a
/// figure is Assumed at worst, so the price keeps its figure over lines that read Unknown.
#[test]
fn a_line_on_an_unknown_thing_reads_unknown_and_the_price_keeps_its_figure() {
    let mut job = sample::house_priced();
    let est = view::estimate(&mut job);
    let of = |s: Status| est.lines.iter().filter(|l| l.sure() == s).count();
    // 432 lines; 81 on things Assumed and 5 on things Unknown (the judge's count from the architect's page).
    assert_eq!([of(Status::Known), of(Status::Assumed), of(Status::Unknown)], [346, 81, 5]);
    assert!(est.lines.iter().all(|l| l.amount.value.is_some() && l.amount.status == l.sure()));
    assert_eq!((est.job_cost.value, est.job_cost.status), (Some(394_705.37), Status::Assumed));
    assert_eq!((est.price.value, est.price.status), (Some(468_909.98), Status::Assumed)); // 394,230.75 and 468,346.14 before contract 488F2
    // What a total says rests on something assumed is a statement of the marks: the 86 lines' dollars, by hand (0.00 before): $20,146.70, less the
    // attic ducts' 6.25 LF at $18.00 since contract 488F2.
    // Call 565: Assumed and Unknown apart. The 81 lines' $19,868.90 and the 5 lines' $165.30; together, the $20,034.20 it was.
    assert_eq!((est.job_cost.assumed, est.job_cost.unknown), (19_868.90, 165.30));
    // The divisions that hold them are marked, and no other.
    let marked: Vec<Division> = est.divisions.iter().filter(|d| d.total.value.is_some() && d.total.status != Status::Known).map(|d| d.division).collect();
    assert_eq!(marked.iter().map(|d| d.number()).collect::<Vec<_>>(), [15, 16]);
}

/// Every row of a bid request on a thing in the list to verify says it is to verify on site, and has the mark the estimate's line
/// has. What there is to verify is the builder's own list, and since contract 501F no word of it is on his sheet.
#[test]
fn a_row_to_verify_says_what_is_to_verify_and_keeps_its_lines_mark() {
    let mut job = sample::house_priced();
    let list = vif::vif(&mut job);
    let est = view::estimate(&mut job);
    for division in ["6", "15", "16"] {
        let rows = export::values(&export::lens_out_for(&mut job, Lens::Subcontractor, Some(division), None).unwrap());
        let body: Vec<&Vec<String>> = rows.iter().filter(|r| r.len() == export::BID_HEADINGS.len() && r[0] != "Ref").collect();
        let mut listed = 0;
        for r in &body {
            // A row's Ref is the thing's number since call 464, and no longer its path.
            let (number, line) = export::read_ref(&r[0]).unwrap();
            let of = |path: &str| path.rsplit_once('-').and_then(|(_, n)| n.parse::<u32>().ok());
            let found = est.lines.iter().find(|l| of(&l.path) == number.parse().ok() && l.description == line).unwrap();
            let (path, on_the_estimate) = (found.path.clone(), found.sure());
            assert_eq!(r[5], format!("{on_the_estimate:?}"), "{r:?}");
            match list.to_verify_on(&path) {
                Some(said) => {
                    listed += 1;
                    assert_eq!(r[6].split("; ").last(), Some("verify on site"), "{r:?}");
                    assert!(!said.is_empty() && !r[6].contains(&said), "{r:?}");
                }
                None => assert!(!r[6].contains("verify on site"), "{r:?}"),
            }
        }
        assert!(listed > 0 && rows.iter().any(|r| r.as_slice() == [format!("{listed} rows are on things still to verify on site")]), "{division}: {listed}");
    }
}

/// The list to verify asks where a thing is and which way it faces, and a measurement is taken by those words as by its own.
#[test]
fn a_thing_is_asked_where_it_is_and_which_way_it_faces() {
    use buildos_world::editing::{self, Entered};
    let how = Entered { status: Status::Assumed, source: "made-up" };
    let mut job = buildos_world::Job::new("A made-up heat pump (not a real job)", "test", "2026-12-25");
    let level = editing::storey(&mut job, "Main", "0 ft", "9 ft", how).unwrap();
    let pump = editing::place(&mut job, &level, buildos_world::Kind::Equipment, "Heat pump", [4.0, 4.0], "0 ft", Some([3.0, 3.0, 3.0]), None, how).unwrap();
    editing::turn(&mut job, &pump, 90.0, how).unwrap();
    let list = vif::vif(&mut job);
    let to_do: Vec<String> = list.questions.iter().map(|q| q.to_do()).collect();
    assert!(to_do.iter().any(|s| s.contains("where it is") && s.contains("which way it faces")), "{to_do:?}");
    assert!(to_do.iter().all(|s| !s.contains("its position") && !s.contains("its turned") && !s.contains("its angle")), "{to_do:?}");
    let q = list.questions.iter().find(|q| q.values.iter().any(|v| v.0 == "position")).unwrap();
    let path = q.path.clone();
    buildos_world::editing::measure(&mut job, &path, "where it is", buildos_world::editing::Reading::Same, None, "a made-up tape").unwrap();
    let after = vif::vif(&mut job);
    assert!(after.questions.iter().filter(|q| q.path == path).all(|q| q.values.iter().all(|v| v.0 != "position")));
}
