//! A conduit's tag says it is one (call 284, point 2): "2 in power" read as a cable's size.
//! Its size, the word "conduit", a comma, what it carries.

use plumbline_world::building;
use plumbline_world::sample::house;
use plumbline_world::*;

#[test]
fn a_conduits_tag_says_it_is_a_conduit_its_size_and_what_it_carries() {
    let mut job = house();
    let (drawn, _) = building::placements(&mut job);
    let conduits: Vec<&str> = drawn.iter().filter(|p| p.kind == Kind::Conduit).map(|p| p.tag.as_deref().unwrap_or_else(|| panic!("{} has no tag", p.path))).collect();
    // The made-up house's service conduit is 2 in, on power, drawn as two pieces.
    assert!(!conduits.is_empty(), "the made-up house has a conduit");
    assert!(conduits.iter().all(|t| *t == "2 in conduit, power"), "{conduits:?}");
    // A cable's, a pipe's and a duct's tags do not move.
    let tags: Vec<&str> = drawn.iter().filter_map(|p| p.tag.as_deref()).collect();
    assert!(tags.contains(&"power, size not known"), "{tags:?}");
    assert!(tags.contains(&"3/4 in cold water"), "{tags:?}");
    assert!(tags.contains(&"16 x 8 supply"), "{tags:?}");
    assert!(tags.contains(&"3 in waste stack"), "{tags:?}");
}
