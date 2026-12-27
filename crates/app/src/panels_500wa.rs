//! Contract 500W, piece A: a door and an opening say their size, whose hand is whose, and where a door's hinges are as a carpenter
//! says it. Read back from what the panel puts on the screen, with no window. The figures are worked by hand in demos/doorhandw.md.
use super::*;
use bevy::ecs::system::RunSystemOnce;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::Job;

const KNOWN: Entered = Entered { status: Status::Known, source: "made-up plan" };
const ASSUMED: Entered = Entered { status: Status::Assumed, source: "made-up sketch" };

/// Four 6 in walls round 32 by 16 ft, the south wall drawn west to east; one in the middle of the house, drawn south to north.
fn house() -> (Job, Vec<String>) {
    let mut job = Job::new("doors", "made-up", "2026-12-26");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", KNOWN).expect("a level");
    let t = ed::wall_type_for(&mut job, "6 in", KNOWN).expect("a wall type");
    let mut walls = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [32.0, 0.0], [32.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), KNOWN).expect("four walls");
    walls.extend(ed::walls(&mut job, &level, &t, &[[16.0, 0.0], [16.0, 16.0]], false, ed::Top::Height("9 ft"), KNOWN).expect("a partition"));
    (job, walls)
}

/// One set in a wall, `along` it, of a width and a height, how sure its sizes are, and its two facts where they are said.
fn set(job: &mut Job, wall: &str, kind: Kind, along: &str, size: (&str, &str), how: Entered, facts: [Option<(&str, Status)>; 2]) -> String {
    let t = ed::opening_type_for(job, kind, size.0, size.1, how).expect("a type");
    let path = ed::opening(job, wall, kind, &t, ed::OnWall::Offset(along), "0 ft", KNOWN).expect("in the wall");
    for (what, fact) in ["hinge", "swing"].into_iter().zip(facts) {
        if let Some((value, status)) = fact {
            job.set(&path, what, Some(value), status, "made-up schedule").expect("said");
        }
    }
    path
}

/// The panel of one thing with its rows open: its words in order, and "[Assumed]" or "[Unknown]" where a mark stands.
fn panel(job: &mut Job, path: &str) -> Vec<String> {
    drawn(job, path, true)
}

/// The same as a person first meets it, its rows shut.
fn first_seen(job: &mut Job, path: &str) -> Vec<String> {
    drawn(job, path, false)
}

fn drawn(job: &mut Job, path: &str, open: bool) -> Vec<String> {
    let mut doc = crate::build_doc_with("/nonexistent/w500wa.json".to_string(), None, Some(buildos_world::file::save(job))).expect("the job opens");
    doc.selected = Some(path.to_string());
    doc.glass.rows_open[1] = open;
    let mut world = World::new();
    world.insert_resource(doc);
    world.init_resource::<Snapshot>();
    world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
    world.run_system_once(crate::model::refresh).expect("worked");
    let root = world
        .run_system_once(|mut commands: Commands, fonts: Res<Fonts>, doc: Res<Doc>, snap: Res<Snapshot>| commands.spawn(Node::default()).with_children(|p| selection(p, &fonts, &doc, &snap, snap.selected.as_ref().expect("picked"))).id())
        .expect("drawn");
    fn gather(world: &World, e: Entity, out: &mut Vec<String>) {
        if let Some(m) = world.get::<theme::SureMark>(e) {
            out.push(format!("[{:?}]", m.0));
        }
        if let Some(t) = world.get::<Text>(e) {
            out.push(t.0.clone());
        }
        if let Some(children) = world.get::<Children>(e) {
            children.iter().for_each(|c| gather(world, c, out));
        }
    }
    let mut out = Vec::new();
    gather(&world, root, &mut out);
    out
}

/// What stands after a label: the mark, where it has one, and the value.
fn after(words: &[String], label: &str) -> String {
    let Some(i) = words.iter().position(|w| w == label) else { return format!("no {label}") };
    let marked = words.get(i + 1).is_some_and(|w| w.starts_with('['));
    words[i + 1..(i + 2 + usize::from(marked)).min(words.len())].join(" ")
}

/// Point 1. A door 3 ft by 6 ft 8 in and an opening 4 ft by 7 ft, each figure as sure as its type's; one nobody measured says unknown.
/// The model holds no rough opening, and the panel makes none up.
#[test]
fn a_door_and_an_opening_show_their_width_and_height() {
    let (mut job, w) = house();
    let door = set(&mut job, &w[0], Kind::Door, "4 ft", ("3 ft", "6 ft 8 in"), ASSUMED, [None, None]);
    let words = first_seen(&mut job, &door);
    assert_eq!(after(&words, "Width"), "[Assumed] 3' 0\"", "{words:?}");
    assert_eq!(after(&words, "Height"), "[Assumed] 6' 8\"", "{words:?}");
    let gap = set(&mut job, &w[2], Kind::Opening, "8 ft", ("4 ft", "7 ft"), KNOWN, [None, None]);
    let words = first_seen(&mut job, &gap);
    assert_eq!(after(&words, "Width"), "4' 0\"", "{words:?}");
    assert_eq!(after(&words, "Height"), "7' 0\"", "{words:?}");
    assert!(!words.iter().any(|w| w.to_lowercase().contains("rough")), "{words:?}");
    let e = job.find(&door).expect("the door");
    let t = job.world.get::<buildos_world::Opening>(e).expect("its opening").type_name.value.clone().expect("its type");
    let t = job.find(&t).expect("the type");
    let mut size = job.world.get_mut::<buildos_world::OpeningType>(t).expect("its sizes");
    (size.height.value, size.height.status) = (None, Status::Unknown);
    let words = first_seen(&mut job, &door);
    assert_eq!(after(&words, "Width"), "[Assumed] 3' 0\"", "{words:?}");
    assert_eq!(after(&words, "Height"), "[Unknown] unknown", "{words:?}");
}

/// Point 2. The door that read "RHR (hardware), left hand (yard)" on one line: hinged at the south wall's east jamb and swung out.
/// From outside, looking north, the hinges are on my right and it comes at me: RHR. Back to them, looking west, it opens south, my left.
#[test]
fn the_two_hands_are_on_two_lines_and_each_says_whose_it_is() {
    let (mut job, w) = house();
    let door = set(&mut job, &w[0], Kind::Door, "28 ft", ("3 ft", "6 ft 8 in"), KNOWN, [Some(("second", Status::Known)), Some(("right", Status::Known))]);
    let words = panel(&mut job, &door);
    assert_eq!(after(&words, "Hardware hand"), "RHR", "{words:?}");
    assert_eq!(after(&words, "Yard hand"), "left hand", "{words:?}");
    let at = |label: &str| words.iter().position(|w| w == label).expect("said above");
    assert!(at("Hardware hand") < at("Yard hand"), "the hardware's first: {words:?}");
    assert_eq!(words[at("Hardware hand") + 2], "hinges right from outside, swings out", "{words:?}");
    assert_eq!(words[at("Yard hand") + 2], "back to the hinges, it opens to the left", "{words:?}");
    assert!(!words.iter().any(|w| w.contains("(hardware)") || w.contains("(yard)")), "no line says both: {words:?}");
}

/// Point 3. Known carries what every Known value carries (VISUAL.md A6 as G amends it: no mark), beside a hinge still Assumed.
#[test]
fn a_known_swing_is_marked_as_every_known_value_is() {
    let (mut job, w) = house();
    let door = set(&mut job, &w[0], Kind::Door, "4 ft", ("3 ft", "6 ft 8 in"), KNOWN, [Some(("first", Status::Assumed)), Some(("left", Status::Known))]);
    let words = panel(&mut job, &door);
    assert!(after(&words, "Hinge").starts_with("[Assumed] "), "{words:?}");
    assert!(!after(&words, "Swing").starts_with('['), "{words:?}");
    assert!(words.iter().any(|w| w == "Mark Known"), "the hinge's: {words:?}");
}

/// Point 4. Where the hinges are and where it opens, from where a person stands; with one of the two not said, by the compass.
#[test]
fn a_hinge_and_a_swing_are_said_as_a_carpenter_says_them() {
    let (mut job, w) = house();
    let k = Status::Known;
    let cases = [
        // The south wall runs east and outdoors is south of it. Its first end is west: on my left as I look north.
        (0, "4 ft", [Some(("first", k)), Some(("left", k))], "left from outside", "in"),
        (0, "28 ft", [Some(("second", k)), Some(("right", k))], "right from outside", "out"),
        // The partition runs north, indoors both sides. Swung left it opens west; I stand east and look west, and north is on my right.
        (4, "8 ft", [Some(("second", k)), Some(("left", k))], "right from the push side", "to the west"),
        // Only one of the two said: the partition's second end is north, and right of it is east.
        (4, "4 ft", [Some(("second", k)), None], "north jamb", "[Unknown] not said"),
        (4, "12 ft", [None, Some(("right", k))], "[Unknown] not said", "to the east"),
    ];
    for (wall, along, facts, hinge, swing) in cases {
        let door = set(&mut job, &w[wall], Kind::Door, along, ("2 ft 8 in", "6 ft 8 in"), KNOWN, facts);
        let words = panel(&mut job, &door);
        assert_eq!(after(&words, "Hinge"), hinge, "{words:?}");
        assert_eq!(after(&words, "Swing"), swing, "{words:?}");
        // Nor lower on the panel, where each value says where it came from.
        assert!(!words.iter().any(|w| w.contains("first end") || w.contains("second end") || w.contains("wall's line")), "{words:?}");
    }
}
