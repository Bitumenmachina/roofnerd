//! Call 490, contract 490C: a clash says where it is as a builder says it. The houses are made up; every place is worked by hand.

use buildos_world::building::clash;
use buildos_world::editing as ed;
use buildos_world::value::Status;
use buildos_world::{vif, Job, Kind};

/// The sample whole house's rooms are its walls' faces: outside walls 6 in on their lines (0 and 40 east, 0 and 28 north), so 0.25 in from them;
/// the partitions at 14 and 24 east and at 16 north 4 1/2 in, so 0.1875 each side; the wet wall at 22 north 6 in, 0.25 each side. The SW corners:
/// bath (14.1875, 16.1875), utility and hall closet (14.1875, 22.25), kitchen (0.25, 16.1875). First floor at 0, second at 10 and 9 high.
///
/// The eleven, each its place less its room's corner, to the inch:
/// 1  trunk and stack (18.5, 22, 8.4): 22 is the wet wall's middle, as near bath as utility, and bath is first: 4.3125, 5.8125, 8.4.
/// 2  riser and vent (18.5, 22, 20): over the second floor's 19: 4.3125, 5.8125, 10 over its floor.
/// 3  return grille and cold main (21.2, 22.4, 0.7): utility, 7.0125, 0.15.
/// 4  heater and service (15.25, 27.479): utility, 1.0625, 5.229.   5  and cold main (15.5, 26.5): 1.3125, 4.25.
/// 6  and its cold (15.5, 27.484, 2.85): 1.3125, 5.234.
/// 7  closet 1 and stack (18.5, 21.8875, 1.2): past bath's 21.75, in the wall, and the closet stands in bath: 4.3125, 5.7.
/// 8  closet 2 and stack, the same over the second floor's 10: 10.75 is 0.75 up.
/// 9  service and sink waste (11, 27.529, 0.7): kitchen, 10.75, 11.342.
/// 10 hot main and hot (16.3, 22.7, 1.5): utility, 2.1125, 0.45.
/// 11 tub 2's waste and the lights (22.6, 20.5, 9.5): half a foot under the second floor's bath, 8.4125, 4.3125.
const ELEVEN: [(&str, &str, &str); 11] = [
    ("first floor, in the wall of bath", "4' 4\" E, 5' 10\" N of the SW corner, 8' 5\" up", "16 x 8 supply duct and 3 in waste stack"),
    ("second floor, above bath", "4' 4\" E, 5' 10\" N of the SW corner, 10' 0\" up", "12 x 8 supply duct and 2 in vent"),
    ("first floor, utility", "7' 0\" E, 0' 2\" N of the SW corner, 0' 8\" up", "Return grille, 20 × 20 and 3/4 in cold water"),
    ("first floor, utility", "1' 1\" E, 5' 3\" N of the SW corner, 0' 8\" up", "Water heater, 50 gal and 1 in cold water"),
    ("first floor, utility", "1' 4\" E, 4' 3\" N of the SW corner, 0' 8\" up", "Water heater, 50 gal and 3/4 in cold water"),
    ("first floor, utility", "1' 4\" E, 5' 3\" N of the SW corner, 2' 10\" up", "Water heater, 50 gal and 3/4 in cold water"),
    ("first floor, in the wall of bath", "4' 4\" E, 5' 8\" N of the SW corner, 1' 2\" up", "Water closet and 3 in waste stack"),
    ("second floor, in the wall of bath", "4' 4\" E, 5' 8\" N of the SW corner, 0' 9\" up", "Water closet and 3 in waste stack"),
    ("first floor, kitchen", "10' 9\" E, 11' 4\" N of the SW corner, 0' 8\" up", "1 in cold water and 2 in waste"),
    ("first floor, utility", "2' 1\" E, 0' 5\" N of the SW corner, 1' 6\" up", "3/4 in hot water and 1/2 in hot water"),
    ("second floor, under bath", "8' 5\" E, 4' 4\" N of the SW corner, 0' 6\" down", "2 in waste and lighting cable, size not known"),
];

#[test]
fn the_samples_eleven_clashes_each_say_their_level_room_place_and_sizes() {
    let mut job = buildos_world::sample::house_priced();
    let found = clash::clashes(&mut job, None).unwrap();
    let (at, holes) = clash::places_of(&mut job, &found);
    let pairs = clash::pairs_said(&mut job, &found);
    assert_eq!((at.len(), holes.len(), pairs.len()), (found.found.len(), found.holes.len(), found.found.len()));
    let same: Vec<usize> = found.in_the_same_space().iter().map(|c| found.found.iter().position(|x| std::ptr::eq(x, *c)).unwrap()).collect();
    // No clash is added, dropped or counted again: eleven, five of them findings.
    assert_eq!(same.len(), 11);
    assert_eq!(same.iter().filter(|i| found.found[**i].status == Status::Known).count(), 5);
    for (i, (room, place, pair)) in same.iter().zip(ELEVEN) {
        assert_eq!((at[*i].level_and_room().as_str(), at[*i].place.as_str(), pairs[*i].as_str()), (room, place, pair), "{} and {}", found.found[*i].a_name, found.found[*i].b_name);
        assert_eq!(at[*i].said(), format!("{room}, {place}"));
    }
    // Every one of them, holes and what is set against a wall as well, says where.
    assert!(at.iter().chain(&holes).all(|w| w.level.is_some() && !w.said().contains("outside any room")));
    // Holes: the refrigerant line through the east wall at 25 ft is in the office's wall (24.1875 to 40); the building drain, 1.6 ft down and past the
    // 4 in slab, is on the foundation's level, which has no room, and is off the building's corner.
    let hole = |run: &str, through: &str| found.holes.iter().position(|h| h.pieces[0].1.starts_with(run) && h.through_name == through).map(|i| holes[i].level_and_room()).unwrap();
    assert_eq!(hole("refrigerant line set, piece 1", "east wall"), "first floor, in the wall of office");
    assert_eq!(hole("waste from tub 1, piece 1", "floor"), "first floor, under bath");
    assert_eq!(hole("building drain", "wall 3"), "foundation");
    // A hole in the second floor is in the second floor, though the riser is drawn from the first: under the closet at (18.4, 26.2).
    assert_eq!(hole("riser to the attic, piece 1", "floor"), "second floor, under hall closet");
}

/// The verify-in-field list sends a person to the same place, and its dollars do not move.
#[test]
fn the_verify_list_says_a_clash_where_the_clash_list_does() {
    let mut job = buildos_world::sample::house_priced();
    let found = clash::clashes(&mut job, None).unwrap();
    let (at, _) = clash::places_of(&mut job, &found);
    let list = vif::vif(&mut job);
    let mut met = 0;
    for (c, w) in found.found.iter().zip(&at) {
        for q in list.questions.iter().chain(&list.findings).filter(|q| q.path == c.a && q.clash.as_ref().is_some_and(|b| !b.through && b.other == c.b && b.at == c.at)) {
            assert_eq!(q.where_said(), w.level_and_room());
            met += 1;
        }
    }
    // The eleven, and what is in a door's way, of which the sample has none.
    assert_eq!(met, 11 + found.in_a_door_way().len());
}

/// A level with no room drawn: 24 by 16 ft of 6 in walls on their lines, so the building's corner is (-0.25, -0.25). A 6 in duct from (2, 8) to
/// (20, 8) and a 1 in pipe from (4, 1) to (4, 15), both 8 ft up, meet at (4, 8): 4.25 and 8.25 from the corner.
#[test]
fn with_no_room_drawn_it_is_the_level_and_the_buildings_corner_and_with_one_it_is_the_room() {
    let known = || ed::Entered { status: Status::Known, source: "made-up plan" };
    let mut job = Job::new("Crossing (not a real job)", "test", "2026-12-25");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let wall = ed::wall_type(&mut job, "w6", "6 in", known()).unwrap();
    ed::walls(&mut job, &level, &wall, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), known()).unwrap();
    let duct = ed::segment_type(&mut job, "6 in round", Kind::Duct, "6 in", None, known()).unwrap();
    let pipe = ed::segment_type(&mut job, "1 in", Kind::Pipe, "1 in", None, known()).unwrap();
    ed::runs(&mut job, &level, Kind::Duct, &duct, &[[2.0, 8.0], [20.0, 8.0]], "8 ft", None, known()).unwrap();
    ed::runs(&mut job, &level, Kind::Pipe, &pipe, &[[4.0, 1.0], [4.0, 15.0]], "8 ft", None, known()).unwrap();
    let of = |job: &mut Job| {
        let found = clash::clashes(job, None).unwrap();
        assert_eq!(found.in_the_same_space().len(), 1);
        (clash::places_of(job, &found).0.remove(0).said(), clash::pairs_said(job, &found).remove(0))
    };
    // On no system each is said to be a duct and a pipe.
    assert_eq!(of(&mut job), ("ground, 4' 3\" E, 8' 3\" N of the building's SW corner, 8' 0\" up".to_string(), "6 in round duct and 1 in pipe".to_string()));
    // The shop drawn inside its walls: off its own corner, (0.25, 0.25).
    ed::room(&mut job, &level, "shop", [12.0, 4.0], known()).unwrap();
    assert_eq!(of(&mut job).0, "ground, shop, 3' 9\" E, 7' 9\" N of the SW corner, 8' 0\" up");
}
