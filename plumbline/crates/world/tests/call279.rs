//! A cable's tag does not read its jacket (call 279; `demos/tagsw.md`, "The model"). The
//! jacket's thickness is what the model holds so that a cable takes room and clashes; a
//! cable's size is its conductors, which the model does not hold, so its tag says so.

use plumbline_world::building;
use plumbline_world::sample::house;
use plumbline_world::*;

#[test]
fn a_cables_tag_says_what_it_carries_and_that_its_size_is_not_known() {
    let mut job = house();
    let (drawn, _) = building::placements(&mut job);
    let cables: Vec<&str> = drawn.iter().filter(|p| p.kind == Kind::Cable).map(|p| p.tag.as_deref().unwrap_or_else(|| panic!("{} has no tag", p.path))).collect();
    // The made-up house has four cable runs, two on power and two on lighting, each drawn as
    // four pieces (five points, four lines between them): 16 pieces, 8 of each.
    assert_eq!(cables.len(), 16, "{cables:?}");
    assert_eq!(cables.iter().filter(|t| **t == "power, size not known").count(), 8, "{cables:?}");
    assert_eq!(cables.iter().filter(|t| **t == "lighting, size not known").count(), 8, "{cables:?}");
    // No cable's tag gives a size in inches.
    assert!(cables.iter().all(|t| !t.contains(" in ") && !t.starts_with("0.")), "{cables:?}");
    // A pipe's and a duct's tags are as they were.
    let tags: Vec<&str> = drawn.iter().filter_map(|p| p.tag.as_deref()).collect();
    assert!(tags.contains(&"3/4 in cold water"), "{tags:?}");
    assert!(tags.contains(&"16 x 8 supply"), "{tags:?}");
}

/// A cable on no system is called a cable, and its size is not known.
#[test]
fn a_cable_on_no_system_is_a_cable_size_not_known() {
    assert_eq!(building::run_tag(Some("cable"), None, None, None).as_deref(), Some("cable, size not known"));
}
