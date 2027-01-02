//! Call 575 (contract 545N, N27): a countertop is not a furnishing and is counted apart. The names are made up.

use buildos_world::building::{SetDown, SetDownKind};
use buildos_world::value::Status;
use buildos_world::Kind;

fn kind(kind: Kind, names: &[&str], status: Status) -> SetDownKind {
    SetDownKind { kind, count: names.len(), names: names.iter().map(|n| n.to_string()).collect(), paths: Vec::new(), status, not_priced: 0, not_priced_status: Status::Known, not_drawn: 0 }
}

#[test]
fn a_countertop_is_counted_apart_from_the_furnishings() {
    let five = kind(Kind::Furnishing, &["B18", "DB18", "SB36", "B24", "B36", "countertop"], Status::Assumed);
    assert_eq!(five.counted(), "5 furnishings, 1 countertop");
    assert_eq!(kind(Kind::Furnishing, &["countertop", "Countertop #2"], Status::Known).counted(), "2 countertops");
    assert_eq!(kind(Kind::Furnishing, &["B18"], Status::Known).counted(), "1 furnishing");
    // A fixture named for one is still a fixture: only a furnishing's count is split.
    assert_eq!(kind(Kind::Fixture, &["countertop lavatory"], Status::Known).counted(), "1 fixture");
    let said = SetDown { kinds: vec![five] }.said();
    assert_eq!(said[0], "~5 furnishings, 1 countertop: B18, DB18, SB36, B24, B36, countertop");
}
