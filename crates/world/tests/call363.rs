//! Call 363: a thing is priced as its type or its kind is. The rule is the item's (calls 196, 199): what is drawn of the
//! type or the kind takes the assembly, what had it follows, what a person gave another is left and named, and what is
//! drawn after arrives priced. The saved job holds it on the three types and, for the kinds that have no type, on the
//! job; a job that says neither is written as before. A made-up cottage; every name and figure is invented.

use buildos_world::editing as ed;
use buildos_world::tables;
use buildos_world::value::{Status, Val};
use buildos_world::*;

const SIDING: &str = "Exterior wall, 2x6, lap siding";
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

/// An empty job with the starter assemblies, a level, a wall type, four walls round 30 by 20 ft and two rooms.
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

fn condition(job: &mut Job, path: &str) -> Option<Val<String>> {
    let e = job.find(path).unwrap();
    job.world.get::<components::Condition>(e).map(|c| c.0.clone())
}

fn lines(job: &mut Job, path: &str) -> Vec<components::CostLine> {
    let e = job.find(path).unwrap();
    job.world.get::<components::Cost>(e).map(|c| c.lines.clone()).unwrap_or_default()
}

fn said<T>(v: T, unit: &str) -> Val<T> {
    Val { value: Some(v), unit: unit.into(), status: Status::Assumed, source: "made-up".into() }
}

fn hip_roof(points: Vec<[f64; 2]>) -> components::Footprint {
    components::Footprint { overhang: None, height_above_plate: None, edges: points.iter().map(|_| said(components::Rise::Pitch(6.0), units::PITCH)).collect(), points: said(points.clone(), units::FT), eave_height: said(units::Len::One(9.0), "ft") }
}

#[test]
fn a_type_prices_what_is_drawn_of_it_and_what_is_drawn_after() {
    let mut c = cottage();
    let said = ed::type_priced_as(&mut c.job, "outside, 6 in", Some(SIDING)).unwrap();
    assert_eq!(said.followed, c.walls);
    assert_eq!(said.said()[0], format!("\"Outside, 6 in\" is now priced as {SIDING:?}; 4 walls take it"));
    // Known, a person said the rule; sourced to the type by name (point 6).
    for w in &c.walls {
        let cond = condition(&mut c.job, w).unwrap();
        assert_eq!((cond.value.as_deref(), cond.status, cond.source.as_str()), (Some(SIDING), Status::Known, "the type Outside, 6 in: priced as Exterior wall, 2x6, lap siding"));
        assert_eq!(ed::priced_by_rule(&mut c.job, w).as_deref(), Some("by its type \"Outside, 6 in\""));
    }
    // One road: the lines are those `apply` on the thing puts, value for value, status for status.
    let mut twin = cottage();
    twin.job.apply(&twin.walls[0], SIDING, "made-up").unwrap();
    assert_eq!(lines(&mut c.job, &c.walls[0]), lines(&mut twin.job, &twin.walls[0]));
    // Drawn after: it arrives priced, and what drew it can say so in one line.
    let more = ed::walls(&mut c.job, &c.level, &c.outside, &[[30.0, 0.0], [40.0, 0.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap();
    assert_eq!(condition(&mut c.job, &more[0]).and_then(|v| v.value).as_deref(), Some(SIDING));
    assert_eq!(ed::drawn_said(&mut c.job, &more), vec![format!("priced as {SIDING:?}, by its type \"Outside, 6 in\"")]);
    // A type that says nothing: what is drawn of it is not priced, and nothing is said.
    let part = ed::wall_type(&mut c.job, "Partition, 4 in", "4 in", assumed()).unwrap();
    let p = ed::walls(&mut c.job, &c.level, &part, &[[18.0, 0.0], [18.0, 20.0]], false, ed::Top::Height("9 ft"), assumed()).unwrap();
    assert!(condition(&mut c.job, &p[0]).is_none());
    assert!(ed::drawn_said(&mut c.job, &p).is_empty());
}

#[test]
fn a_kind_with_no_type_is_held_on_the_job_and_a_kind_with_types_is_refused() {
    let mut c = cottage();
    let said = ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    assert_eq!(said.said()[0], format!("Rooms are now priced as {ROOM:?}; 2 rooms take it"));
    let cond = condition(&mut c.job, &c.rooms[0]).unwrap();
    assert_eq!((cond.status, cond.source.as_str()), (Status::Known, "every room: priced as Room, hardwood floor"));
    let third = ed::room(&mut c.job, &c.level, "Hall", [15.0, 18.0], assumed()).unwrap();
    assert_eq!(condition(&mut c.job, &third).and_then(|v| v.value).as_deref(), Some(ROOM));
    // Walls are priced by their type, which is named; the job is as it was.
    let before = file::save(&mut c.job);
    let why = ed::kind_priced_as(&mut c.job, Kind::Wall, Some(SIDING)).unwrap_err();
    assert_eq!(why, "walls are priced by their type: set \"Outside, 6 in\" priced_as the assembly");
    // An assembly for another kind, and one the job does not have.
    assert_eq!(ed::type_priced_as(&mut c.job, "Outside, 6 in", Some("Window")).unwrap_err(), "\"Window\" goes on a window, not a wall");
    assert_eq!(ed::kind_priced_as(&mut c.job, Kind::Room, Some("No such")).unwrap_err(), "no assembly \"No such\" in this job");
    assert_eq!(file::save(&mut c.job), before);
    // A kind is read from its word, one or many.
    assert_eq!((ed::kind_said("roof planes"), ed::kind_said("Eaves"), ed::kind_said("low-slope areas"), ed::kind_said("room"), ed::kind_said("wall-0004")), (Some(Kind::RoofPlane), Some(Kind::Eave), Some(Kind::LowSlopeArea), Some(Kind::Room), None));
}

#[test]
fn a_thing_given_its_own_is_left_and_said_as_nothing_takes_off_what_the_rule_brought() {
    let mut c = cottage();
    ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    c.job.change_assembly_said(&c.rooms[1], "Bath, tile floor", Status::Known, "made-up").unwrap();
    let said = ed::kind_priced_as(&mut c.job, Kind::Room, Some("Kitchen")).unwrap();
    assert_eq!(said.followed, vec![c.rooms[0].clone()]);
    assert_eq!(said.left, vec![(c.rooms[1].clone(), "it has an assembly of its own, \"Bath, tile floor\"".to_string())]);
    assert!(said.said().iter().any(|l| l == &format!("  Bath ({}) is left as it was: it has an assembly of its own, \"Bath, tile floor\"", c.rooms[1])), "{:?}", said.said());
    assert_eq!(condition(&mut c.job, &c.rooms[0]).and_then(|v| v.value).as_deref(), Some("Kitchen"));
    // Said as nothing: what the rule brought comes off, and nothing else.
    let said = ed::kind_priced_as(&mut c.job, Kind::Room, None).unwrap();
    assert_eq!(said.followed, vec![c.rooms[0].clone()]);
    assert!(condition(&mut c.job, &c.rooms[0]).is_none() && lines(&mut c.job, &c.rooms[0]).is_empty());
    assert_eq!(condition(&mut c.job, &c.rooms[1]).and_then(|v| v.value).as_deref(), Some("Bath, tile floor"));
    // The same again: nothing changes.
    assert_eq!(ed::kind_priced_as(&mut c.job, Kind::Room, None).unwrap().said(), vec!["Rooms are already priced as nothing; nothing changes".to_string()]);
}

#[test]
fn apply_to_a_kind_is_once_and_changes_none() {
    let mut c = cottage();
    let (roof, _) = solve::new_roof(&mut c.job, "Main roof", hip_roof(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]])).unwrap();
    let done = ed::apply_to_kind(&mut c.job, Kind::Eave, "Gutter", "made-up").unwrap();
    assert_eq!((done.took.len(), done.had_it, done.had_other), (4, 0, 0));
    assert_eq!(done.said(), "4 eaves took it (\"Gutter\")");
    // Nothing is held: a second roof's eaves arrive with none.
    let (porch, report) = solve::new_roof(&mut c.job, "Porch", hip_roof(vec![[40.0, 0.0], [60.0, 0.0], [60.0, 10.0], [40.0, 10.0]])).unwrap();
    assert_ne!(roof, porch);
    let eaves: Vec<String> = report.added.iter().filter(|p| c.job.kind(p) == Some(Kind::Eave)).cloned().collect();
    assert_eq!(eaves.len(), 4);
    assert!(eaves.iter().all(|e| condition(&mut c.job, e).is_none()));
    let done = ed::apply_to_kind(&mut c.job, Kind::Eave, "Gutter", "made-up").unwrap();
    assert_eq!(done.said(), "4 eaves took it (\"Gutter\"); 4 had it already");
    // A kind that every one of already has an assembly: none is changed, and the job is as it was.
    ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    let before = file::save(&mut c.job);
    let done = ed::apply_to_kind(&mut c.job, Kind::Room, "Kitchen", "made-up").unwrap();
    assert_eq!((done.took.len(), done.had_other), (0, 2));
    assert_eq!(file::save(&mut c.job), before);
    // Roof planes priced by kind arrive priced on a roof solved after.
    ed::kind_priced_as(&mut c.job, Kind::RoofPlane, Some("Asphalt shingle roof")).unwrap();
    let (_, report) = solve::new_roof(&mut c.job, "Shed", hip_roof(vec![[0.0, 30.0], [10.0, 30.0], [10.0, 40.0], [0.0, 40.0]])).unwrap();
    let planes: Vec<String> = report.added.iter().filter(|p| c.job.kind(p) == Some(Kind::RoofPlane)).cloned().collect();
    assert_eq!(planes.len(), 4);
    assert!(planes.iter().all(|p| condition(&mut c.job, p).and_then(|v| v.value).as_deref() == Some("Asphalt shingle roof")));
}

#[test]
fn the_saved_job_holds_it_and_a_job_that_says_nothing_is_written_as_before() {
    let mut c = cottage();
    let before = file::save(&mut c.job);
    assert!(!before.contains("priced_as"), "a job that says nothing names no priced_as");
    ed::type_priced_as(&mut c.job, &c.outside.clone(), Some(SIDING)).unwrap();
    ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    let text = file::save(&mut c.job);
    assert!(text.contains("\"pl::priced_as\""), "the job holds the kind's rule and the schema names it");
    assert!(text.contains(&format!("\"priced_as\": {SIDING:?}")), "the wall type holds its own");
    // Read and written again, the same to the byte; and what is drawn after the read takes it.
    let (mut back, _) = file::load(&text).unwrap();
    assert_eq!(file::save(&mut back), text);
    let r = ed::room(&mut back, &c.level, "Hall", [15.0, 18.0], assumed()).unwrap();
    assert_eq!(condition(&mut back, &r).and_then(|v| v.value).as_deref(), Some(ROOM));
    // Said as nothing again: the key and the field are gone.
    ed::type_priced_as(&mut c.job, &c.outside.clone(), None).unwrap();
    ed::kind_priced_as(&mut c.job, Kind::Room, None).unwrap();
    assert!(!file::save(&mut c.job).contains("priced_as"));
}

#[test]
fn an_old_job_reads_and_a_bad_one_is_refused() {
    // The sample whole house, saved before any of this: read and written, the same to the byte.
    let mut house = sample::house_priced();
    let text = file::save(&mut house);
    assert!(!text.contains("pl::priced_as"), "the sample house says no kind is priced as anything");
    let (mut back, _) = file::load(&text).unwrap();
    assert_eq!(file::save(&mut back), text);
    let mut c = cottage();
    ed::type_priced_as(&mut c.job, &c.outside.clone(), Some(SIDING)).unwrap();
    ed::kind_priced_as(&mut c.job, Kind::Room, Some(ROOM)).unwrap();
    let good = file::save(&mut c.job);
    let bad = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        file::load(&good.replacen(from, to, 1)).map(|_| ()).unwrap_err()
    };
    assert!(bad(&format!("\"priced_as\": {SIDING:?}"), "\"priced_as\": \" Exterior wall\"").contains("priced as: has to name an assembly"));
    assert!(bad(&format!("\"Room\": {ROOM:?}"), &format!("\"Wall\": {ROOM:?}")).contains("walls are priced by their type"));
    assert!(bad(&format!("\"Room\": {ROOM:?}"), &format!("\"Shed\": {ROOM:?}")).contains("\"Shed\" is not a kind of thing"));
    assert!(bad(&format!("\"Room\": {ROOM:?}"), "\"Room\": \"\"").contains("has to name an assembly"));
}
