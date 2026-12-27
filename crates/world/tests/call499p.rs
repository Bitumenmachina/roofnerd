//! Contract 499P: a fixture is on the systems it is piped to, a bid is read back against the same rows, and a run is written the
//! trade's way. The sample house and made-up jobs; the figures are worked by hand in `demos/page.md`.

use buildos_world::editing as ed;
use buildos_world::export::{self, Lens};
use buildos_world::page::{page, Party};
use buildos_world::value::Status;
use buildos_world::{bids, file, sample, Class, Job, Kind};

const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

fn request(job: &mut Job, division: Option<&str>, system: Option<&str>) -> Vec<Vec<String>> {
    export::values(&export::lens_out_for(job, Lens::Subcontractor, division, system).unwrap())
}

/// Each row's place and one of its cells, by heading.
fn column(rows: &[Vec<String>], heading: &str) -> Vec<(String, String)> {
    let head = rows.iter().position(|r| r.first().is_some_and(|c| c == "Ref")).unwrap();
    let at = rows[head].iter().position(|h| h == heading).unwrap();
    rows[head + 1..].iter().take_while(|r| r.len() > at).map(|r| (r[1].clone(), r[at].clone())).collect()
}

fn cell(rows: &[Vec<String>], place: &str, heading: &str) -> String {
    column(rows, heading).into_iter().find(|r| r.0 == place).unwrap_or_else(|| panic!("no row on {place} in {:?}", column(rows, "Scope"))).1
}

#[test]
fn a_fixture_is_on_every_system_it_is_piped_to() {
    let mut job = sample::house_priced();
    let all = request(&mut job, Some("15"), None);
    for (thing, on) in [
        ("kitchen sink", "Cold water, Hot water, Sanitary"),
        ("tub 1", "Cold water, Hot water, Sanitary"),
        ("water closet 1", "Cold water, Sanitary"),
        ("water heater", "Cold water, Hot water"),
        ("register, office", "Supply air"),
    ] {
        assert_eq!(cell(&all, thing, "System"), on, "{thing}");
    }
    // Drained: a kitchen sink, two lavatories, two tubs, two water closets. On hot water: those less the closets, and the heater.
    // Contract 501F: all of them are on cold water too, which is first in the job's order, so they are priced on its request and
    // named on these two under a head with no place for a price: the same seven and six, and none lost.
    let priced = |rows: &[Vec<String>]| column(rows, "Scope").into_iter().filter(|r| r.1 == "Set and connected").map(|r| r.0).collect::<Vec<_>>();
    let cold = priced(&request(&mut job, None, Some("Cold water")));
    for (system, fixtures) in [("Sanitary", 7), ("Hot water", 6)] {
        let rows = request(&mut job, None, Some(system));
        assert_eq!(priced(&rows).len(), 0, "{system}");
        let head = rows.iter().position(|r| r.first().is_some_and(|c| c == "Priced on the request for Cold water, not here:")).unwrap();
        let named: Vec<&Vec<String>> = rows[head + 1..].iter().take_while(|r| r.len() == 1 && !r[0].is_empty()).collect();
        assert_eq!(named.len(), fixtures, "{system}: {named:?}");
        assert!(named.iter().all(|r| cold.iter().any(|place| r[0].contains(place.as_str()))), "{system}: {named:?}; {cold:?}");
    }
}

#[test]
fn a_bid_on_sanitary_comes_back_against_the_rows_it_was_sent() {
    let mut job = sample::house_priced();
    let mut rows = request(&mut job, None, Some("Sanitary"));
    let sent = column(&rows, "Scope").len();
    rows.iter_mut().find(|r| r.first().is_some_and(|c| c == "Total")).unwrap()[1] = "4200".into();
    let numbers: Vec<usize> = (1..=rows.len()).collect();
    let said = bids::bring(&mut job, &rows, &numbers, &[], "Made-up Plumbing", "made up/back.csv").unwrap().said;
    // 29 runs and fittings: what he was sent is what his bid is set against. The seven fixtures it drains are priced on the
    // request for Cold water since contract 501F (36 rows and 36 lines before it: 29 + 7).
    assert_eq!(sent, 29);
    assert!(said.iter().any(|l| l.contains("the Estimate: ") && l.contains(", 29 lines;")), "{said:#?}");
}

#[test]
fn a_run_is_written_the_trades_way_and_a_size_not_held_is_said() {
    let mut job = Job::new("A made-up cabin", "made up", "2026-12-26");
    let level = ed::storey(&mut job, "Main", "0 ft", "8 ft", HOW).unwrap();
    for (i, (name, kind, size, reads)) in [
        ("Copper, type L", Kind::Pipe, "3/4 in", "3/4\" pipe, copper, type L"),
        ("Pipe 1 1/2 in round", Kind::Pipe, "1 1/2 in", "1 1/2\" pipe, material not said"),
        ("PVC drain", Kind::Pipe, "3 in", "3\" pipe, PVC drain"),
        ("Main line", Kind::Pipe, "4 in", "4\" pipe, Main line, material not said"),
        ("Round duct, 6 in", Kind::Duct, "6 in", "6\" round duct, material not said"),
        ("EMT", Kind::Conduit, "3/4 in", "3/4\" conduit, EMT"),
        ("12/2 NM-B", Kind::Cable, "0.4 in", "12/2 NM-B cable"),
        ("14-3 MC cable", Kind::Cable, "1/2 in", "14/3 MC cable"),
        ("Cable, 12/2", Kind::Cable, "1/2 in", "12/2 cable, kind not said"),
        ("Cable 0.4 in round, assumed", Kind::Cable, "0.4 in", "cable, gauge, conductors and kind not said"),
    ]
    .into_iter()
    .enumerate()
    {
        let of = ed::segment_type(&mut job, name, kind, size, None, HOW).unwrap();
        let y = 2.0 + i as f64;
        let run = ed::runs(&mut job, &level, kind, &of, &[[2.0, y], [12.0, y]], "2 ft", None, HOW).unwrap().remove(0);
        job.add_line(&run, "Installed", "true_length", Some(Class::Subcontract), false).unwrap();
        job.derive();
        let e = job.find(&run).unwrap();
        let place = job.world.get::<buildos_world::Node>(e).unwrap().name.clone();
        assert_eq!(cell(&request(&mut job, None, None), &place, "Size"), reads, "{name}");
    }
}

/// Every length of the architect's page in feet and inches, and the sample saved as it was: a page reads the job.
#[test]
fn the_architects_page_is_in_feet_and_inches_and_changes_nothing() {
    let mut job = sample::house_priced();
    let was = file::save(&mut job);
    let html = page(&mut job, Party::Architect, None, Err("no house here"), "2026-12-26").unwrap().html;
    for has in ["height 6&#39;-8&quot;", "sill ", "head ", "W1, ", "D1, "] {
        assert!(html.contains(has), "{has}");
    }
    for not in ["6.67 ft", " in round", " LF</span>"] {
        assert!(!html.contains(not), "{not}");
    }
    assert_eq!(file::save(&mut job), was);
}
