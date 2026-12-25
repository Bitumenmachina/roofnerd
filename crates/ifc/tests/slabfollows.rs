//! A slab on grade is written as one, and an opening left in a floor is an opening in it (contract 452C2, call 460).
//! Every figure is made up.

use buildos_world::editing::{self as ed, ByWalls, Entered, FloorBy, Top};
use buildos_world::value::Status;
use buildos_world::Job;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };

/// The words after `IFCSLAB` of every slab of a house of two levels, a floor of `types` on each.
fn slabs(types: [&str; 2], open: bool) -> (Vec<String>, String) {
    let mut job = Job::new("Slabs (not a real job)", "test", "test");
    let wall = ed::wall_type(&mut job, "wall 6 in", "6 in", KNOWN).unwrap();
    for (name, up, called) in [("ground", "0 ft", types[0]), ("second", "9 ft", types[1])] {
        let level = ed::storey(&mut job, name, up, "9 ft", KNOWN).unwrap();
        let ft = ed::floor_type(&mut job, called, "4 in", KNOWN).unwrap();
        ed::walls(&mut job, &level, &wall, &[[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
        if open {
            ed::walls(&mut job, &level, &wall, &[[15.0, 15.0], [25.0, 15.0], [25.0, 25.0], [15.0, 25.0]], true, Top::Height("9 ft"), KNOWN).unwrap();
        }
        let at: &[[f64; 2]] = if open { &[[20.0, 20.0]] } else { &[] };
        ed::floor(&mut job, &level, &ft, FloorBy::WallsAs(ByWalls { open: at, ..ByWalls::default() }), KNOWN).unwrap();
    }
    let text = buildos_ifc::write::export(&mut job, "slabs.ifc", "2026-01-31T09:30:00").unwrap().text;
    (text.lines().filter(|l| l.contains("=IFCSLAB(")).map(|l| l.rsplit(',').next().unwrap().trim_end_matches(");").to_string()).collect(), text)
}

#[test]
fn a_slab_on_the_ground_is_a_base_slab_and_any_other_floor_is_not() {
    assert_eq!(slabs(["House slab, 4 in", "Concrete, 4 in"], false).0, [".BASESLAB.", ".FLOOR."], "concrete over a level below lies on no ground");
    // Call 476 point 3: the first is 4 in thick whatever it is called and says neither slab nor frame, so on the lowest
    // level it is taken for a slab.
    assert_eq!(slabs(["Floor, 12 in", "Garage floor, 4 in"], false).0, [".BASESLAB.", ".BASESLAB."]);
}

#[test]
fn an_opening_left_in_a_floor_is_left_out_of_its_profile() {
    let (_, text) = slabs(["House slab, 4 in", "Subfloor"], true);
    assert_eq!(text.matches("IFCARBITRARYPROFILEDEFWITHVOIDS(").count(), 2);
    assert_eq!(slabs(["House slab, 4 in", "Subfloor"], false).1.matches("WITHVOIDS").count(), 0);
}
