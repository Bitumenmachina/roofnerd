//! Call 361 (M1 of call 357): a database's tabs are taken in the order they need one another, and a
//! unit typed is the line's unit whatever its letters' case. Made-up jobs, no real job.

use buildos_world::database::{self, Given};
use buildos_world::editing::item_priced_as;
use buildos_world::file::save;
use buildos_world::tables;
use buildos_world::units::parse_price;
use buildos_world::value::Status;
use buildos_world::*;

fn rows(text: &str) -> Vec<Vec<String>> {
    buildos_world::building::shape::csv_rows(text)
}

fn given_from(out: Vec<(&'static str, Vec<Vec<String>>)>) -> Vec<Given> {
    out.into_iter().map(|(n, r)| Given { name: n.to_string(), rows: r, numbers: Vec::new(), lost: Vec::new() }).collect()
}

/// A job with the starter database and the starter assemblies, and the range priced as an assembly the workbook also has.
fn priced_as_job() -> Job {
    let mut job = Job::new("A made-up job (not a real job)", "test", "2026-12-15");
    tables::items_in_missing(&mut job, &rows(tables::STARTER_ITEMS), None).unwrap();
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    item_priced_as(&mut job, "Range, 30 in", Some("Electrical equipment")).unwrap();
    job
}

#[test]
fn an_item_priced_as_an_assembly_comes_in_with_the_assembly_in_one_workbook() {
    let mut a = priced_as_job();
    let out = database::out(&mut a);
    assert_eq!(out.iter().map(|(n, _)| *n).collect::<Vec<_>>(), ["Shapes", "Items", "Cabinet codes", "Connections", "Assemblies", "Prices", "Mounting heights"]);
    // The tabs as written, and in the reverse order: each comes in whole, and the same.
    for reversed in [false, true] {
        let mut given = given_from(database::out(&mut a));
        if reversed {
            given.reverse();
        }
        let mut b = Job::new("Another (not a real job)", "test", "2026-12-15");
        let whole = database::bring_in(&mut b, &given, false).unwrap_or_else(|why| panic!("{why}"));
        // What is listed to a person is in the order the tabs are written in.
        assert_eq!(whole.tabs.iter().map(|t| t.name).collect::<Vec<_>>(), ["Shapes", "Items", "Cabinet codes", "Connections", "Assemblies", "Prices", "Mounting heights"]);
        assert_eq!(database::out(&mut b), database::out(&mut a));
    }
}

#[test]
fn an_item_priced_as_an_assembly_the_workbook_lacks_is_refused_whole_and_the_job_is_as_it_was() {
    let mut a = priced_as_job();
    let mut given = given_from(database::out(&mut a));
    let tab = given.iter_mut().find(|g| g.name == "Assemblies").unwrap();
    tab.rows.retain(|r| r.first().map(String::as_str) != Some("Electrical equipment"));
    let mut b = Job::new("Another (not a real job)", "test", "2026-12-15");
    let before = save(&mut b);
    let err = database::bring_in(&mut b, &given, false).unwrap_err();
    assert!(err.contains("Range, 30 in") && err.contains("Electrical equipment") && err.contains("the job is as it was"), "{err}");
    assert_eq!(save(&mut b), before);
}

#[test]
fn refusals_are_listed_in_the_order_the_tabs_are_written_in() {
    let mut a = priced_as_job();
    let mut given = given_from(database::out(&mut a));
    // A bad row in Assemblies (taken first now) and in Items (written first): Items is named first.
    given.iter_mut().find(|g| g.name == "Assemblies").unwrap().rows.retain(|r| r.first().map(String::as_str) != Some("Electrical equipment"));
    let mut b = Job::new("Another (not a real job)", "test", "2026-12-15");
    let err = database::bring_in(&mut b, &given, false).unwrap_err();
    assert!(err.contains("tab Items, row"), "{err}");
}

#[test]
fn a_price_typed_takes_its_unit_whatever_the_case_of_its_letters() {
    assert_eq!(parse_price("$1.10/lb", "$/LB"), Ok(1.10));
    assert_eq!(parse_price("$1.10/LB", "$/lb"), Ok(1.10));
    assert_eq!(parse_price("$4.25/lf", "$/LF"), Ok(4.25));
    assert_eq!(parse_price("$2/sf", "$/SF"), Ok(2.0));
    assert_eq!(parse_price("$30/Ea", "$/EA"), Ok(30.0));
    // A different unit is still refused, in the same words.
    let why = parse_price("$4.25/LF", "$/SF").unwrap_err();
    assert!(why.contains("a price does not carry from one unit to another"), "{why}");
    assert!(why.contains("is a price per LF, and this is priced per SF"), "{why}");
}

#[test]
fn an_order_conversion_names_the_lines_unit_whatever_its_letters() {
    let mut job = sample::house();
    let wall = job.order.clone().into_iter().find_map(|e| job.world.get::<Node>(e).filter(|n| n.name == "south wall").map(|n| n.path.clone())).unwrap();
    job.add_line(&wall, "Wall sheathing", "net_area", Some(Class::Material), false).unwrap();
    job.set_on_line(&wall, "order", Some("Wall sheathing"), Some("32 sf/sheet"), Status::Known, "a 4 ft by 8 ft sheet").unwrap();
    let mut other = sample::house();
    other.add_line(&wall, "Wall sheathing", "net_area", Some(Class::Material), false).unwrap();
    other.set_on_line(&wall, "order", Some("Wall sheathing"), Some("32 SF/sheet"), Status::Known, "a 4 ft by 8 ft sheet").unwrap();
    assert_eq!(save(&mut job), save(&mut other), "the same line, whatever the letters typed");
    // A unit that is not the line's is still refused.
    let why = job.set_on_line(&wall, "order", Some("Wall sheathing"), Some("32 LF/sheet"), Status::Known, "made up").unwrap_err();
    assert!(why.contains("does not convert this line"), "{why}");
}
