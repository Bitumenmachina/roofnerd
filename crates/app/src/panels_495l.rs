//! Contract 495L: a wall's size on the drawing is the size a builder reads, read back from what the panels put on the screen.

use super::*;
use bevy::ecs::system::RunSystemOnce;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::Job;

const HOW: Entered = Entered { status: Status::Known, source: "made-up plan" };

fn opened(job: &mut Job, set: impl FnOnce(&mut Doc)) -> World {
    let text = buildos_world::file::save(job);
    let mut doc = crate::build_doc_with("/nonexistent/w495l.json".to_string(), None, Some(text)).expect("the job opens");
    set(&mut doc);
    let mut world = World::new();
    world.insert_resource(doc);
    world.init_resource::<Snapshot>();
    world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
    world.run_system_once(crate::model::refresh).expect("worked");
    world
}

fn gather(world: &World, e: Entity, out: &mut Vec<String>) {
    out.extend(world.get::<Text>(e).map(|t| t.0.clone()));
    if let Some(children) = world.get::<Children>(e) {
        children.iter().for_each(|c| gather(world, c, out));
    }
}

fn drawn(world: &mut World, draw: impl Fn(&mut ChildSpawnerCommands, &Fonts, &Doc, &Snapshot) + Send + Sync + 'static) -> Vec<String> {
    let root = world.run_system_once(move |mut commands: Commands, fonts: Res<Fonts>, doc: Res<Doc>, snap: Res<Snapshot>| commands.spawn(Node::default()).with_children(|p| draw(p, &fonts, &doc, &snap)).id()).expect("drawn");
    let mut out = Vec::new();
    gather(world, root, &mut out);
    out
}

/// Made up: 41' 3" by 23' 11" outside, 6 in walls 8 ft high, center lines 3 in inside; a partition across it at 20 ft east from
/// the south wall's inside face to the north wall's, 23' 11" - 2 x 6" = 22' 11"; two rooms. The level, the four walls, the partition.
fn house() -> (Job, String, Vec<String>, String) {
    let (e, n) = (41.25, 23.0 + 11.0 / 12.0);
    let mut job = Job::new("a traced house", "made-up", "2026-12-26");
    let level = ed::storey(&mut job, "Ground", "0 ft", "8 ft", HOW).expect("a level");
    let t = ed::wall_type(&mut job, "wall 6 in", "6 in", HOW).expect("a type");
    let ring = [[0.25, 0.25], [e - 0.25, 0.25], [e - 0.25, n - 0.25], [0.25, n - 0.25]];
    let walls = ed::walls(&mut job, &level, &t, &ring, true, ed::Top::Height("8 ft"), HOW).expect("walls");
    let partition = ed::walls(&mut job, &level, &t, &[[20.0, 0.5], [20.0, n - 0.5]], false, ed::Top::Height("8 ft"), HOW).expect("a partition").remove(0);
    ed::room(&mut job, &level, "Living", [10.0, 12.0], HOW).expect("a room");
    ed::room(&mut job, &level, "Kitchen", [30.0, 12.0], HOW).expect("a room");
    (job, level, walls, partition)
}

/// Each wall's size on the plan: its words, its places and its lettering.
fn sizes(world: &mut World) -> Vec<(String, SizeOf)> {
    drawn(world, overlay);
    let found: Vec<(Entity, SizeOf)> = world.query::<(Entity, &SizeOf)>().iter(world).map(|(e, s)| (e, s.clone())).collect();
    found
        .into_iter()
        .map(|(e, s)| {
            let mut words = Vec::new();
            gather(world, e, &mut words);
            (words.concat(), s)
        })
        .collect()
}

/// Point 1, on the plan: 41' 3" and 23' 11", the plan's own, and never the center lines' 40' 9" and 23' 5".
#[test]
fn an_outside_wall_wears_its_outside_length_on_the_plan() {
    let (mut job, level, ..) = house();
    let mut said: Vec<String> = sizes(&mut opened(&mut job, |doc| (doc.plan, doc.show.storey) = (true, Some(level)))).into_iter().map(|s| s.0).collect();
    said.sort();
    assert_eq!(said, ["22' 11\"", "23' 11\"", "23' 11\"", "41' 3\"", "41' 3\""]);
}

/// Point 1 and call 504: a picked wall's tag has the length and the area its panel leads with. 41.25 x 8 = 330.00 SF outside, where
/// its line's is 40.75 x 8 = 326.00; the partition's 22.9167 x 8 = 183.33 SF.
#[test]
fn a_picked_walls_tag_says_what_its_panel_says() {
    for (outside, long, area) in [(true, "41' 3\" outside", "330.00"), (false, "22' 11\"", "183.33")] {
        let (mut job, _, walls, partition) = house();
        let picked = if outside { walls[0].clone() } else { partition };
        let mut world = opened(&mut job, |doc| doc.selected = Some(picked));
        let tag = drawn(&mut world, overlay);
        assert!(tag.iter().any(|w| *w == format!("{long} \u{b7} {area} SF")), "{tag:?}");
        assert!(!tag.iter().any(|w| w.contains("326.00")), "{tag:?}");
        let panel = drawn(&mut world, |p, fonts, doc, snap| selection(p, fonts, doc, snap, snap.selected.as_ref().expect("a wall picked")));
        assert!(panel.iter().any(|w| w == area), "{panel:?}");
    }
}

/// Where a size stands with the plan at so many dots a foot, its lettering half 24 by 9 dots (`half`), as `place_labels` asks it.
fn stands(size: &SizeOf, dots: f32) -> Vec<Vec2> {
    let seen = |at: Vec3| Some(Vec2::new(at.x, at.z) * dots);
    let wall: Vec<Vec2> = size.corners.iter().filter_map(|c| seen(*c)).collect();
    size_stands(size, &wall, Vec2::new(24.0, 9.0), seen)
}

/// Point 3. An outside wall's size is on a dimension line 1/2 in off the wall on a 1/4 in plan, 2 ft: outside the house at every size of
/// the plan, never on a wall's line. A partition's is beside it, off its face by the 1/16 in gap, 3 in, and off every other wall.
#[test]
fn a_dimension_stands_off_the_wall() {
    let (mut job, level, ..) = house();
    let mut world = opened(&mut job, |doc| (doc.plan, doc.show.storey) = (true, Some(level)));
    let all = sizes(&mut world);
    let origin = world.resource::<Doc>().origin;
    let (lo, hi) = (to_view(origin, [0.0, 23.0 + 11.0 / 12.0, 0.0]), to_view(origin, [41.25, 0.0, 0.0]));
    let half = Vec2::new(24.0, 9.0);
    for dots in [6.0, 12.0, 24.0, 48.0_f32] {
        let walls: Vec<Vec<Vec2>> = all.iter().map(|(_, s)| s.corners.iter().map(|c| Vec2::new(c.x, c.z) * dots).collect()).collect();
        let house = Rect::from_corners(Vec2::new(lo.x, lo.z) * dots, Vec2::new(hi.x, hi.z) * dots);
        for (words, size) in &all {
            let places = stands(size, dots);
            assert!(!places.is_empty(), "{words} at {dots} dots a foot has no place");
            for at in places {
                assert!(!walls.iter().any(|w| lies_over(w, at, half)) || words == "22' 11\"", "{words} at {at} lies on a wall, {dots} dots a foot");
                let off = (house.min - at).max(at - house.max).max_element();
                if words == "22' 11\"" {
                    assert!(off < 0.0, "a partition's size is in the house: {at}");
                    let face = (at.x - (20.0 - origin[0] as f32) * dots).abs() - 0.25 * dots - half.x;
                    assert!(face >= 0.25 * dots - 0.1, "{words} is {face} dots off the face at {dots} dots a foot");
                } else {
                    assert!(off >= 2.0 * dots - 0.1, "{words} stands {off} dots outside the house at {dots} dots a foot, not 2 ft");
                }
            }
        }
    }
}

/// Points 3 and 4. No wall's size is written on a room's name and area, and a partition's stands nearer its own wall than the room's name.
#[test]
fn a_partitions_size_is_not_read_as_a_rooms() {
    let (mut job, level, ..) = house();
    let mut world = opened(&mut job, |doc| (doc.plan, doc.show.storey) = (true, Some(level)));
    let all = sizes(&mut world);
    let origin = world.resource::<Doc>().origin;
    let (_, partition) = all.iter().find(|(w, _)| w == "22' 11\"").expect("the partition's size");
    // The names are at 12 ft north, the wall's middle: its size is first looked for a fifth of the way along, 7 ft from being level with them.
    let north = f64::from(-partition.places[0].0.z) + origin[1];
    assert!((north - 12.0).abs() > 6.0, "beside the rooms' names, at {north} ft north");
    let (dots, own) = (12.0, (20.0 - origin[0] as f32) * 12.0);
    for at in stands(partition, dots) {
        for room in [[10.0, 12.0], [30.0, 12.0]] {
            let named = to_view(origin, [room[0], room[1], 0.0]);
            assert!((at.x - own).abs() < at.distance(Vec2::new(named.x, named.z) * dots), "{at}");
        }
    }
}

/// Point 5. While a wall is drawn by its face the readout says the face; while a length is typed it says the length typed.
#[test]
fn the_readout_says_the_length_typed_and_the_face() {
    let said = |entry: Option<&str>, by_face: bool, inside: bool| {
        let mut world = World::new();
        let mut doc = crate::build_doc("/nonexistent/w495l-readout.json".to_string(), None).expect("a new job");
        doc.plan = true;
        doc.draw.tool = Some(crate::tools::Tool::Wall);
        doc.draw.picked = vec![[0.0, 0.0]];
        doc.draw.found = Some(buildos_world::editing::snap::Found { at: [30.5, 0.0], kind: buildos_world::editing::snap::SnapKind::Free, guide: None, source: None });
        doc.pointer = Some([30.5, 0.0, 0.0]);
        doc.draw.ahead = Some(crate::tools::Ahead { by_face, inside, side: by_face.then(|| "Face on the south side".to_string()), length: Some(30.5), ..Default::default() });
        doc.entry = entry.map(|t| (Entry::Length, t.to_string()));
        world.insert_resource(doc);
        world.init_resource::<Snapshot>();
        let text = world.spawn((Text::new(""), PointerText)).id();
        world.run_system_once(write_pointer).expect("written");
        world.get::<Text>(text).expect("the readout").0.clone()
    };
    assert!(said(None, true, false).starts_with("30' 6\" outside "), "{}", said(None, true, false));
    assert!(said(Some("41' 3\""), true, false).starts_with("41' 3\" outside "), "{}", said(Some("41' 3\""), true, false));
    // Inside the house a face is not the house's outside; a centerline is said as it was; a word half typed is no length.
    assert!(said(Some("12 ft"), true, true).starts_with("12' 0\" on its face "), "{}", said(Some("12 ft"), true, true));
    assert!(said(Some("12 ft"), false, true).starts_with("12' 0\"     E "), "{}", said(Some("12 ft"), false, true));
    assert!(said(Some("12' x"), false, true).starts_with("30' 6\"     E "), "{}", said(Some("12' x"), false, true));
}
