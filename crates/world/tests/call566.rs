//! Call 566 (contract 543V ruling 3): every row of the verify-in-field list says where, in the words the clash list says a place in: the
//! level, the room or the wall, and how far from the room's southwest corner. A type's row names the things it stands for. The figures
//! are `demos/listwhole.md`'s, worked by hand from where the made-up whole house puts each thing.

use buildos_world::building::clash;
use buildos_world::{fieldsheet, sample, vif};

fn house() -> buildos_world::Job {
    let mut job = sample::house_priced();
    job.derive();
    job
}

fn row<'a>(list: &'a vif::Vif, name: &str) -> &'a vif::Question {
    list.questions.iter().find(|q| q.name == name && q.clash.is_none()).unwrap_or_else(|| panic!("no row for {name}"))
}

#[test]
fn a_thing_in_a_room_is_so_far_from_the_rooms_corner() {
    let list = vif::vif(&mut house());
    // The utility room's southwest corner is at (14.1875, 22.25): the partition at 14 is 4 1/2 in, the wet wall at 22 is 6 in.
    assert_eq!(row(&list, "air handler").where_whole(), "first floor, utility, 4' 10\" E, 2' 9\" N of the SW corner");
    assert_eq!(row(&list, "water heater").where_whole(), "first floor, utility, 2' 5\" E, 4' 2\" N of the SW corner");
    // What a page groups its rows by did not move.
    assert_eq!(row(&list, "air handler").where_said(), "first floor, utility");
}

#[test]
fn a_thing_outside_is_by_the_room_nearest_it() {
    let list = vif::vif(&mut house());
    assert_eq!(row(&list, "heat pump").where_whole(), "first floor, outside, by office, 18' 10\" E, 8' 10\" N of the SW corner");
}

#[test]
fn a_door_is_in_its_wall_at_the_middle_of_its_sill() {
    let list = vif::vif(&mut house());
    let door = list.questions.iter().find(|q| q.path == "door-0038" && q.clash.is_none()).expect("the door of the partition at 14");
    assert_eq!(door.where_whole(), "first floor, in the wall of kitchen, 13' 9\" E, 9' 1\" N of the SW corner");
    assert_eq!(row(&list, "front door").where_whole(), "first floor, in the wall of living room, 19' 9\" E, 0' 3\" S of the SW corner");
}

#[test]
fn a_types_row_names_the_things_it_stands_for() {
    let list = vif::vif(&mut house());
    let duct = row(&list, "Duct 20 in × 10 in, assumed");
    assert_eq!(duct.at, None);
    assert_eq!(duct.where_whole(), "first floor: return riser (2 pieces); first-floor return");
}

#[test]
fn no_row_of_the_sample_is_left_at_a_level_alone() {
    let list = vif::vif(&mut house());
    let bare: Vec<&str> = list.questions.iter().chain(&list.findings).filter(|q| q.at.is_none() && q.stands_for.is_empty()).map(|q| q.name.as_str()).collect();
    assert_eq!(bare, Vec::<&str>::new());
    assert_eq!(list.questions.len(), 90);
}

#[test]
fn a_clashs_row_is_where_the_clash_list_says_it_is() {
    let mut job = house();
    let list = vif::vif(&mut job);
    let found = clash::clashes(&mut job, None).expect("the clashes");
    let (at, _) = clash::places_of(&mut job, &found);
    let said: Vec<String> = at.iter().map(|w| w.said()).collect();
    let rows: Vec<&vif::Question> = list.questions.iter().chain(&list.findings).filter(|q| q.clash.as_ref().is_some_and(|c| !c.through)).collect();
    assert!(!rows.is_empty());
    for q in rows {
        assert!(said.contains(&q.where_whole()), "{} is said at {}, which the clash list does not say", q.name, q.where_whole());
    }
}

#[test]
fn the_fields_sheet_says_it_on_every_row() {
    let mut job = house();
    let table = fieldsheet::make(&mut job).table();
    let head = table.iter().position(|r| r.first().map(String::as_str) == Some("Location")).expect("the headings");
    let body: Vec<&Vec<String>> = table[head + 1..].iter().filter(|r| r.get(1).is_some_and(|item| !item.is_empty())).collect();
    assert!(body.len() > 100);
    let nowhere: Vec<&str> = body.iter().filter(|r| r[0].is_empty() || r[0] == "first floor" || r[0] == "second floor").map(|r| r[1].as_str()).collect();
    assert_eq!(nowhere, Vec::<&str>::new());
}
