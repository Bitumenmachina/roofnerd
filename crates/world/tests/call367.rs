//! Call 367: the mends of the pricing rule's judgment. Work that stands or is taken down is never priced as new by a rule;
//! said again, a rule takes up what missed it; an assembly a type or a kind is priced as is not removed; the rule is read
//! back; wording. A made-up cottage; every name and figure is invented.

use buildos_world::editing as ed;
use buildos_world::tables;
use buildos_world::value::{Status, Val};
use buildos_world::*;

const LAP: &str = "Exterior wall, 2x6, lap siding";
const STUCCO: &str = "Exterior wall, 2x6, stucco";
const ROOM: &str = "Room, hardwood floor";

fn assumed() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "made-up" }
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines()
        .map(|line| {
            let (mut out, mut cell, mut quoted) = (Vec::new(), String::new(), false);
            for c in line.chars() {
                match (c, quoted) {
                    ('"', _) => quoted = !quoted,
                    (',', false) => out.push(std::mem::take(&mut cell)),
                    (c, _) => cell.push(c),
                }
            }
            out.push(cell);
            out
        })
        .collect()
}

struct Cottage {
    job: Job,
    level: String,
    outside: String,
    walls: Vec<String>,
    rooms: [String; 2],
}

fn cottage() -> Cottage {
    let mut job = Job::new("A made-up cottage (not a real job)", "test", "2026-12-15");
    tables::assemblies_in(&mut job, &rows(tables::STARTER_LIBRARY), None).unwrap();
    let level = ed::storey(&mut job, "Main", "0 ft", "9 ft", assumed()).unwrap();
    let outside = ed::wall_type(&mut job, "Outside, 6 in", "6 in", assumed()).unwrap();
    let walls = ed::walls(&mut job, &level, &outside, &[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]], true, ed::Top::Height("9 ft"), assumed()).unwrap();
    // The rooms are parted by room dividers: a space takes one room (call 533).
    for x in [12.0, 18.0] {
        ed::room_lines(&mut job, &level, &[[x, 0.0], [x, 20.0]], assumed()).unwrap();
    }
    let living = ed::room(&mut job, &level, "Living", [8.0, 10.0], assumed()).unwrap();
    let bath = ed::room(&mut job, &level, "Bath", [24.0, 10.0], assumed()).unwrap();
    job.derive();
    Cottage { job, level, outside, walls, rooms: [living, bath] }
}

fn mark(job: &mut Job, thing: &str, what: WorkStatus, lines: ed::ItsLines) {
    ed::mark(job, &[thing.to_string()], what, lines, ed::Entered { status: Status::Known, source: "made-up survey" }).unwrap();
}

fn condition(job: &mut Job, path: &str) -> Option<String> {
    let e = job.find(path).unwrap();
    job.world.get::<components::Condition>(e).and_then(|c| c.0.value.clone())
}

fn lines(job: &mut Job, path: &str) -> Vec<components::CostLine> {
    let e = job.find(path).unwrap();
    job.world.get::<components::Cost>(e).map(|c| c.lines.clone()).unwrap_or_default()
}

fn assembly_path(job: &mut Job, name: &str) -> String {
    let mut q = job.world.query::<(&Node, &Kind)>();
    q.iter(&job.world).find(|(n, k)| **k == Kind::Condition && n.name == name).map(|(n, _)| n.path.clone()).unwrap()
}

#[test]
fn a_rule_leaves_work_that_stands_or_comes_down_by_every_road() {
    let mut c = cottage();
    // The east wall stands; a wing is to come down.
    mark(&mut c.job, &c.walls[1], WorkStatus::Existing, ed::ItsLines::Ask);
    let wing = ed::walls(&mut c.job, &c.level, &c.outside, &[[30.0, 0.0], [40.0, 0.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap().remove(0);
    mark(&mut c.job, &wing, WorkStatus::Demolish, ed::ItsLines::Ask);
    // Said: 3 take it; the two are named with their marks and carry nothing.
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(LAP)).unwrap();
    assert_eq!(said.followed.len(), 3);
    assert_eq!(said.left, vec![(c.walls[1].clone(), "existing to remain".to_string()), (wing.clone(), "to demolish".to_string())]);
    assert!(said.said().iter().any(|l| l.ends_with("is left as it was: existing to remain")) && said.said().iter().any(|l| l.ends_with("is left as it was: to demolish")));
    for w in [&c.walls[1], &wing] {
        assert!(condition(&mut c.job, w).is_none() && lines(&mut c.job, w).is_empty());
    }
    // Drawn after, marked at once is not a case; a thing marked and then asked of the rule's road is not priced either.
    assert!(!ed::price_as_drawn(&mut c.job, &c.walls[1]).unwrap());
    assert!(ed::drawn_said(&mut c.job, &[c.walls[1].clone()]).iter().all(|l| l.contains("existing to remain")));
    // A thing marked after the rule, its lines kept, stays as it is when the rule changes and when it is said unknown.
    mark(&mut c.job, &c.walls[3], WorkStatus::Existing, ed::ItsLines::Keep);
    let had = lines(&mut c.job, &c.walls[3]);
    assert!(!had.is_empty());
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(STUCCO)).unwrap();
    assert_eq!(said.followed.len(), 2);
    assert!(said.left.contains(&(c.walls[3].clone(), "existing to remain".to_string())));
    assert_eq!((condition(&mut c.job, &c.walls[3]).as_deref(), lines(&mut c.job, &c.walls[3])), (Some(LAP), had.clone()));
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", None).unwrap();
    assert!(said.left.contains(&(c.walls[3].clone(), "existing to remain".to_string())));
    assert_eq!((condition(&mut c.job, &c.walls[3]).as_deref(), lines(&mut c.job, &c.walls[3])), (Some(LAP), had));
    // By kind, once: the marked ones are named and not given the assembly.
    let done = ed::apply_to_kind(&mut c.job, Kind::Wall, "Interior partition, 2x4", "made-up").unwrap();
    assert!(done.left.contains(&(c.walls[1].clone(), "existing to remain".to_string())) && done.left.contains(&(wing.clone(), "to demolish".to_string())), "{:?}", done.left);
    assert!(done.said().contains("left, existing to remain"));
    assert!(condition(&mut c.job, &c.walls[1]).is_none() && condition(&mut c.job, &wing).is_none());
}

#[test]
fn said_again_a_rule_takes_up_what_missed_it_and_a_third_time_changes_nothing() {
    let mut c = cottage();
    mark(&mut c.job, &c.walls[1], WorkStatus::Existing, ed::ItsLines::Ask);
    let wing = ed::walls(&mut c.job, &c.level, &c.outside, &[[30.0, 0.0], [40.0, 0.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap().remove(0);
    mark(&mut c.job, &wing, WorkStatus::Demolish, ed::ItsLines::Ask);
    ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(LAP)).unwrap();
    // The wing is new work after all; the rule said again takes it up, and names the east wall.
    mark(&mut c.job, &wing, WorkStatus::New, ed::ItsLines::Ask);
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(LAP)).unwrap();
    assert_eq!(said.followed, vec![wing.clone()]);
    assert_eq!(said.said()[0], "\"Outside, 6 in\" is already priced as \"Exterior wall, 2x6, lap siding\"; 1 wall takes it");
    assert!(said.said().iter().any(|l| l.ends_with("is left as it was: existing to remain")));
    assert_eq!(condition(&mut c.job, &wing).as_deref(), Some(LAP));
    // A twin that took it by hand has the same lines.
    let mut twin = cottage();
    let w2 = ed::walls(&mut twin.job, &twin.level, &twin.outside, &[[30.0, 0.0], [40.0, 0.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap().remove(0);
    twin.job.apply(&w2, LAP, "made-up").unwrap();
    assert_eq!(lines(&mut c.job, &wing), lines(&mut twin.job, &w2));
    // A third time: nothing changes, the east wall is named, and the job is the same bytes.
    let before = file::save(&mut c.job);
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(LAP)).unwrap();
    assert_eq!(said.said()[0], "\"Outside, 6 in\" is already priced as \"Exterior wall, 2x6, lap siding\"; nothing changes");
    assert!(said.said().iter().any(|l| l.contains("is left as it was: existing to remain")));
    assert_eq!(file::save(&mut c.job), before);
}

#[test]
fn an_assembly_a_type_or_a_kind_is_priced_as_is_not_removed() {
    let mut c = cottage();
    let garage = ed::wall_type(&mut c.job, "Garage, 6 in", "6 in", assumed()).unwrap();
    let _ = garage;
    ed::type_priced_as(&mut c.job, "Garage, 6 in", Some("Exterior wall, 2x6, brick veneer")).unwrap();
    let brick = assembly_path(&mut c.job, "Exterior wall, 2x6, brick veneer");
    let before = file::save(&mut c.job);
    assert_eq!(ed::remove(&mut c.job, &brick).unwrap_err(), format!("{brick} is what \"Garage, 6 in\" is priced as: price it as something else first"));
    assert_eq!(file::save(&mut c.job), before);
    // A kind: both rooms given another by hand, and the rule still names it.
    ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    c.job.change_assembly_said(&c.rooms[0], "Kitchen", Status::Known, "made-up").unwrap();
    c.job.change_assembly_said(&c.rooms[1], "Bath, tile floor", Status::Known, "made-up").unwrap();
    let hard = assembly_path(&mut c.job, ROOM);
    let before = file::save(&mut c.job);
    assert_eq!(ed::remove(&mut c.job, &hard).unwrap_err(), format!("{hard} is what rooms are priced as: price them as something else first"));
    assert_eq!(file::save(&mut c.job), before);
    // Said unknown, the removal goes through.
    ed::kind_priced_as(&mut c.job, Kind::Room, None).unwrap();
    ed::remove(&mut c.job, &hard).unwrap();
    // Three holders are listed in one sentence.
    ed::type_priced_as(&mut c.job, "Garage, 6 in", Some(STUCCO)).unwrap();
    ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(STUCCO)).unwrap();
    let stucco = assembly_path(&mut c.job, STUCCO);
    let why = ed::remove(&mut c.job, &stucco).unwrap_err();
    assert!(why.contains("is what \"Garage, 6 in\", \"Outside, 6 in\" are priced as: price them as something else first"), "{why}");
}

#[test]
fn the_rule_is_read_back() {
    let mut c = cottage();
    assert_eq!(ed::type_rule_said(&mut c.job, &c.outside), None);
    assert!(ed::kind_rules_said(&mut c.job).is_empty());
    ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(LAP)).unwrap();
    ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    assert_eq!(ed::type_rule_said(&mut c.job, &c.outside).as_deref(), Some(LAP));
    assert_eq!(ed::kind_rules_said(&mut c.job), vec![format!("rooms are priced as {ROOM:?}")]);
}

#[test]
fn a_thing_is_said_to_be_priced_one_way_and_the_words_are_plain() {
    let mut c = cottage();
    // A word that is no kind: the kinds that are priced by kind are named.
    let said = ed::not_a_rule_word("planes");
    assert!(said.starts_with("\"planes\" is no item, no type of this job and no kind priced by kind: ") && said.contains("rooms") && said.contains("low-slope areas") && !said.contains("status"), "{said}");
    // Footings with no footing type: no stray colon.
    assert_eq!(ed::kind_priced_as(&mut c.job, Kind::Footing, Some("Gutter")).unwrap_err(), "footings are priced by their type, and this job has no footing type yet");
    // A low-slope area and its roof are two things, each said by its own rule.
    ed::kind_priced_as(&mut c.job, Kind::LowSlopeArea, Some("Low-slope roof, tapered insulation, single-ply membrane")).unwrap();
    let area = ed::low_slope(&mut c.job, "Porch", &[[40.0, 0.0], [60.0, 0.0], [60.0, 10.0], [40.0, 10.0]], "1/4:12", "11 ft", assumed()).unwrap();
    assert_eq!(ed::drawn_said(&mut c.job, &[area.clone()]), vec!["priced as \"Low-slope roof, tapered insulation, single-ply membrane\", as every low-slope area is".to_string()]);
}

#[test]
fn a_rule_for_roofs_leaves_the_roof_that_holds_a_low_slope_area() {
    // Call 368. The cottage's hip roof is a roof a rule prices; the roof a low-slope area is drawn under is not: a
    // whole-roof assembly would put a steep roof's shingles on it.
    let mut c = cottage();
    let pitched = |v: f64| Val { value: Some(components::Rise::Pitch(v)), status: Status::Assumed, source: "made-up".to_string(), unit: units::PITCH.to_string() };
    let points: Vec<[f64; 2]> = vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]];
    let footprint = components::Footprint {
        overhang: None,
        height_above_plate: None,
        edges: points.iter().map(|_| pitched(6.0)).collect(),
        points: Val { value: Some(points.clone()), status: Status::Assumed, source: "made-up".to_string(), unit: units::FT.to_string() },
        eave_height: Val { value: Some(units::Len::One(9.0)), status: Status::Assumed, source: "made-up".to_string(), unit: "ft".to_string() },
    };
    solve::new_roof(&mut c.job, "Main roof", footprint).unwrap();
    let whole = "Asphalt shingle roof, whole roof";
    let flat = "Low-slope roof, tapered insulation, single-ply membrane";
    // Drawn before the rule is said: said, the rule leaves it and names it with why.
    let before = ed::low_slope(&mut c.job, "Porch", &[[40.0, 0.0], [60.0, 0.0], [60.0, 10.0], [40.0, 10.0]], "1/4:12", "11 ft", assumed()).unwrap();
    let roof_of = |job: &mut Job, area: &str| job.find(area).and_then(|e| job.world.get::<Node>(e)).and_then(|n| n.parent.clone()).unwrap();
    let porch = roof_of(&mut c.job, &before);
    let said = ed::kind_priced_as(&mut c.job, Kind::Roof, Some(whole)).unwrap();
    assert_eq!(said.followed.len(), 1, "{:?}", said.said());
    assert_eq!(said.left, vec![(porch.clone(), "a low-slope roof, priced on its area".to_string())]);
    assert!(said.said().iter().any(|l| l.contains("is left as it was: a low-slope roof, priced on its area")), "{:?}", said.said());
    assert_eq!((condition(&mut c.job, &porch), lines(&mut c.job, &porch).len()), (None, 0));
    // Drawn after: the area takes its own rule, and its roof takes nothing.
    ed::kind_priced_as(&mut c.job, Kind::LowSlopeArea, Some(flat)).unwrap();
    let after = ed::low_slope(&mut c.job, "Stoop", &[[40.0, 12.0], [50.0, 12.0], [50.0, 20.0], [40.0, 20.0]], "1/4:12", "11 ft", assumed()).unwrap();
    let stoop = roof_of(&mut c.job, &after);
    assert_eq!(condition(&mut c.job, &after).as_deref(), Some(flat));
    assert_eq!((condition(&mut c.job, &stoop), lines(&mut c.job, &stoop).len()), (None, 0));
    // Once, to the kind: the same two are left and named.
    ed::kind_priced_as(&mut c.job, Kind::Roof, None).unwrap();
    let once = ed::apply_to_kind(&mut c.job, Kind::Roof, whole, "made-up").unwrap();
    assert_eq!((once.took.len(), once.left.len()), (1, 2), "{}", once.said());
    assert!(once.said().contains("left, a low-slope roof, priced on its area: "), "{}", once.said());
    // No shingle line is on either low-slope roof.
    for roof in [&porch, &stoop] {
        assert!(lines(&mut c.job, roof).is_empty());
    }
}

#[test]
fn a_wall_given_the_rules_assembly_by_hand_follows_a_change_of_rule_and_what_was_entered_is_named() {
    let mut c = cottage();
    // Given by hand, with a figure entered on one of its lines.
    c.job.apply(&c.walls[0], LAP, "made-up").unwrap();
    // The material priced first, so the figure typed next is the line's own (call 392 rule 2).
    buildos_world::pricelist::set_price(&mut c.job, "Lap siding", None, Some("$4.00/SF"), ed::Entered { status: Status::Assumed, source: "made-up" }).unwrap();
    c.job.set_on_line(&c.walls[0], "unit_cost", Some("Lap siding"), Some("$4.50/SF"), Status::Assumed, "made-up").unwrap();
    // The rule then names that assembly: the wall is the rule's, whoever put it there (call 367 point 7).
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(LAP)).unwrap();
    assert_eq!(said.followed.len(), 4);
    let said = ed::type_priced_as(&mut c.job, "Outside, 6 in", Some(STUCCO)).unwrap();
    assert!(said.followed.contains(&c.walls[0]));
    assert_eq!(condition(&mut c.job, &c.walls[0]).as_deref(), Some(STUCCO));
    // What was entered on the line that came off is named as it goes.
    assert!(said.said().iter().any(|l| l.contains("\"Lap siding\" came off") && l.contains("$4.50/SF entered on it")), "{:?}", said.said());
    let _: Option<Val<String>> = None;
}
