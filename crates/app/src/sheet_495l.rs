//! Contract 495L, point 2: the Takeoff says which length a column is.

use super::*;
use bevy::ecs::system::RunSystemOnce;
use buildos_world::editing::{self as ed, Entered};
use buildos_world::Job;

fn said_on(world: &World, at: Entity, out: &mut Vec<String>) {
    out.extend(world.get::<Text>(at).map(|t| t.0.clone()));
    if let Some(below) = world.get::<Children>(at) {
        below.iter().for_each(|e| said_on(world, e, out));
    }
}

/// A made-up house 40 ft by 26 ft outside, 6 in walls 9 ft high, a partition of 25 LF wall to wall, and a slab.
/// Outside lengths 40 and 26; on the walls' lines 39.5 + 25.5 + 39.5 + 25.5 + 25 = 155 LF.
#[test]
fn each_walls_length_says_which_it_is_and_so_does_their_total() {
    const HOW: Entered = Entered { status: Status::Known, source: "made-up plan" };
    let mut job = Job::new("a takeoff", "made-up", "2026-12-26");
    let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
    let t = ed::wall_type(&mut job, "wall 6 in", "6 in", HOW).expect("a type");
    ed::walls(&mut job, &level, &t, &[[0.25, 0.25], [39.75, 0.25], [39.75, 25.75], [0.25, 25.75]], true, ed::Top::Height("9 ft"), HOW).expect("walls");
    ed::walls(&mut job, &level, &t, &[[15.75, 0.5], [15.75, 25.5]], false, ed::Top::Height("9 ft"), HOW).expect("a partition");
    let text = buildos_world::file::save(&mut job);
    let doc = crate::build_doc_with("/nonexistent/w495l-sheet.json".to_string(), None, Some(text)).expect("the job opens");
    let mut world = World::new();
    world.insert_resource(doc);
    world.init_resource::<Snapshot>();
    world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
    world.run_system_once(crate::model::refresh).expect("worked");
    let root = world
        .run_system_once(|mut commands: Commands, fonts: Res<Fonts>, doc: Res<Doc>, snap: Res<Snapshot>| commands.spawn(Node::default()).with_children(|p| building(p, &fonts, &doc, &snap)).id())
        .expect("drawn");
    let mut said = Vec::new();
    said_on(&world, root, &mut said);
    let before = |figure: &str| said.iter().enumerate().filter(|(_, t)| *t == figure).map(|(i, _)| said[i - 1].clone()).collect::<Vec<_>>();
    // Call 511: the face is said once, under the wall's name in the takeoff's own words (call 505), and the length follows it.
    assert_eq!(before("40.00 LF"), ["wall 6 in, outside face", "wall 6 in, outside face"], "{said:?}");
    assert_eq!(before("26.00 LF"), ["wall 6 in, outside face", "wall 6 in, outside face"], "{said:?}");
    assert!(!said.iter().any(|t| t == "39.50 LF" || t == "25.50 LF"), "{said:?}");
    // The partition's is its own, by one face. The total is the model's, each wall as it is read (40 + 26 + 40 + 26 outside and
    // 25: 157, where the walls' lines came to 155), and says which faces.
    assert_eq!(before("25.00 LF"), ["wall 6 in, one face"], "{said:?}");
    assert_eq!(before("157.00 LF"), ["outside walls at the outside face, partitions one face"], "{said:?}");
    assert!(!said.iter().any(|t| t == "155.00 LF" || t == "on centerlines"), "{said:?}");
}
