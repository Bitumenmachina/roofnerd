//! Call 574 (contract 545N point 6): a message that sets an allowance says its unit and what it comes to. The house and the rate are
//! made up.
use buildos_world::value::Status;
use buildos_world::{sample, view, Kind};

#[test]
fn a_walls_allowance_is_said_by_the_sf_with_what_it_comes_to() {
    let mut job = sample::house_priced();
    job.derive();
    let wall = view::pricing(&mut job).elements.into_iter().find(|e| e.kind == Kind::Wall).map(|e| e.path).expect("a wall");
    assert_eq!(crate::tools::allowance_said(&mut job, &wall), None, "it has none yet");
    job.set_on_line_priced(&wall, "allowance", None, Some("28"), Status::Assumed, "made-up").unwrap();
    job.derive();
    let its = view::pricing(&mut job).elements.into_iter().find(|e| e.path == wall).unwrap();
    let by = its.figure.as_ref().and_then(|f| f.2.value).expect("the figure it is by");
    let comes = view::money(buildos_world::lines::cents(28.0 * by));
    assert_eq!(crate::tools::allowance_said(&mut job, &wall), Some(format!("$28.00/SF, ~{comes}")));
}

#[test]
fn a_fixtures_allowance_is_each() {
    let mut job = sample::house_priced();
    job.derive();
    let thing = view::pricing(&mut job).elements.into_iter().find(|e| e.kind == Kind::Fixture).map(|e| e.path).expect("a fixture");
    job.set_on_line_priced(&thing, "allowance", None, Some("1200"), Status::Assumed, "made-up").unwrap();
    job.derive();
    assert_eq!(crate::tools::allowance_said(&mut job, &thing), Some("$1,200.00 each".to_string()));
}
