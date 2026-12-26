//! The name of the thing under the pointer, written on the model (contract 490D; call 490). A thing set down says its name and
//! a run its size and what it carries (`through_roof::name_on_model`, the model's words); with nothing pointed at there is no
//! name. What is picked wears its own (`panels::overlay`). It is a way of looking: nothing here is saved.

use bevy::prelude::*;
use buildos_world::building::through_roof::name_on_model;
use buildos_world::building::Shape;
use buildos_world::roof::SolidPlane;

use crate::model::{to_view, Doc, Snapshot};
use crate::panels::{pill, quiet, Label, OverModel};
use crate::theme::{self, Fonts, Named, Weight};

/// The one name that is up, and the thing it is of.
#[derive(Component)]
pub struct PointedName(String);

/// What a thing that comes down says beside its name.
pub fn coming_down(snap: &Snapshot, path: &str) -> Option<&'static str> {
    (snap.work.get(path) == Some(&buildos_world::WorkStatus::Demolish)).then_some("Demolish")
}

/// The thing pointed at, its name and where the name stands: over a thing's top; on a run, where it is pointed at.
fn wanted(doc: &Doc, snap: &Snapshot) -> Option<(String, String, Vec3)> {
    // On a plan the drawing keeps its own words; with a tool in hand the pointer is the tool's.
    if doc.plan || doc.bench.is_some() || doc.draw.tool.is_some() || doc.placing.is_some() {
        return None;
    }
    let path = doc.hover.as_ref()?;
    if doc.is_selected(path) {
        return None;
    }
    let p = snap.drawn.iter().find(|p| p.path == *path)?;
    let planes: Vec<SolidPlane> = if doc.show.roof { snap.planes.iter().filter_map(|i| i.solid.clone()).collect() } else { Vec::new() };
    // What comes down says so beside its name, a wall too, which says nothing when it stays (contract 490D, point 7).
    let words = match (name_on_model(p, &planes), coming_down(snap, path)) {
        (named, Some(down)) => format!("{} · {down}", named.unwrap_or_else(|| p.name.clone())),
        (named, None) => named?,
    };
    let at = match &p.shape {
        Shape::Box { at, size, .. } => [at[0], at[1], at[2] + size[2]],
        Shape::Run { a, b, .. } => doc.pointer.unwrap_or([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0]),
        Shape::Wall { a, b, base, height, .. } => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, base + height],
        Shape::Floor { top, .. } => doc.pointer.unwrap_or([0.0, 0.0, *top]),
    };
    Some((path.clone(), words, to_view(doc.origin, at)))
}

/// Puts the name up when a thing comes under the pointer and takes it down when it goes.
pub fn name_pointed(mut commands: Commands, doc: Res<Doc>, snap: Res<Snapshot>, fonts: Res<Fonts>, over: Query<Entity, With<OverModel>>, up: Query<(Entity, &PointedName)>) {
    let want = wanted(&doc, &snap);
    let mut stands = false;
    for (e, shown) in &up {
        if want.as_ref().is_some_and(|w| w.0 == shown.0) {
            stands = true;
        } else {
            commands.entity(e).despawn();
        }
    }
    let (false, Some((path, words, at)), Ok(over)) = (stands, want, over.single()) else { return };
    commands.entity(over).with_children(|o| {
        let said = crate::panels::pretty(&words);
        let id = pill(o, Label { at, facing: None, rank: 0 }, false, |l| quiet(l, &fonts, theme::spoken(&said), 12.0, Weight::Semibold, theme::ink()));
        o.commands().entity(id).insert((PointedName(path), Named { name: format!("Tag {said}"), scrolls: false }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use buildos_world::building::forms::{Paint, Part};
    use buildos_world::editing as ed;
    use buildos_world::value::Status;
    use buildos_world::Kind;

    const IN: f64 = 1.0 / 12.0;

    /// A job with a level and these things set down on it (made-up sizes): their kind, name, place, height up and size.
    fn with(things: &[(Kind, &str, [f64; 2], &str, [f64; 3])]) -> (Doc, Snapshot) {
        let mut doc = crate::build_doc("/nonexistent/pointed-test.json".to_string(), None).expect("a new job");
        let how = || ed::Entered { status: Status::Known, source: "made-up plan" };
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        for (kind, name, at, up, size) in things {
            ed::place(&mut doc.job, &level, *kind, name, *at, up, Some(*size), None, how()).expect("set down");
        }
        doc.origin = [0.0; 3];
        let snap = Snapshot { drawn: buildos_world::building::placements(&mut doc.job).0, ..Default::default() };
        (doc, snap)
    }

    fn parts(snap: &Snapshot, name: &str) -> Vec<Part> {
        let p = snap.drawn.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
        let Shape::Box { at, size, angle } = &p.shape else { panic!("a box") };
        crate::scene::parts_of(snap, p, *at, *size, *angle).expect("drawn with parts")
    }

    fn highest_tap(parts: &[Part]) -> f64 {
        parts.iter().filter(|p| p.paint == Paint::Tap).map(|p| p.block.hi[2]).fold(0.0, f64::max)
    }

    #[test]
    fn a_name_is_up_only_over_the_thing_pointed_at() {
        let (mut doc, snap) = with(&[(Kind::Equipment, "Water heater, 50 gal", [19.0, 8.0], "0 ft", [22.0 * IN, 22.0 * IN, 5.0])]);
        assert_eq!(wanted(&doc, &snap), None);
        let path = snap.drawn[0].path.clone();
        doc.hover = Some(path.clone());
        // Over its top: 5 ft up, 19 east, 8 north.
        assert_eq!(wanted(&doc, &snap), Some((path.clone(), "Water heater, 50 gal".to_string(), Vec3::new(19.0, 5.0, -8.0))));
        // Picked, it wears the picked thing's name; on a plan the drawing keeps its own words.
        doc.selected = Some(path);
        assert_eq!(wanted(&doc, &snap), None);
        doc.selected = None;
        doc.plan = true;
        assert_eq!(wanted(&doc, &snap), None);
    }

    /// A wall that comes down says so where it is pointed at, and where it is picked (contract 490D, point 7).
    #[test]
    fn a_wall_to_demolish_says_so_on_its_tag() {
        let mut doc = crate::build_doc("/nonexistent/pointed-wall.json".to_string(), None).expect("a new job");
        let how = || ed::Entered { status: Status::Known, source: "made-up plan" };
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        let t = ed::wall_type(&mut doc.job, "wall 6 in", "6 in", how()).expect("a type");
        let walls = ed::walls(&mut doc.job, &level, &t, &[[0.0, 0.0], [10.0, 0.0], [10.0, 8.0]], false, ed::Top::Height("9 ft"), how()).expect("walls");
        doc.origin = [0.0; 3];
        let work = std::collections::HashMap::from([(walls[0].clone(), buildos_world::WorkStatus::Demolish), (walls[1].clone(), buildos_world::WorkStatus::Existing)]);
        let snap = Snapshot { drawn: buildos_world::building::placements(&mut doc.job).0, work, ..Default::default() };
        doc.hover = Some(walls[0].clone());
        let (_, words, at) = wanted(&doc, &snap).expect("a tag on the wall");
        assert!(words.ends_with("Demolish"), "{words}");
        assert_eq!(at, Vec3::new(5.0, 9.0, 0.0));
        assert_eq!(coming_down(&snap, &walls[0]), Some("Demolish"));
        // A wall that stays has no tag of its own when it is only pointed at, as before.
        doc.hover = Some(walls[1].clone());
        assert_eq!(wanted(&doc, &snap), None);
        assert_eq!(coming_down(&snap, &walls[1]), None);
    }

    /// The sink base's faucet is on the countertop when one lies over it, on the box when none does, and is the sink's own
    /// where a sink is set in the top: one faucet, never two.
    #[test]
    fn a_sink_has_one_faucet() {
        let base = (Kind::Furnishing, "Cabinet, sink base, 36 in", [6.0, 8.0], "0 ft", [3.0, 2.0, 34.5 * IN]);
        let top = (Kind::Furnishing, "Countertop", [6.0, 7.9375], "34.5 in", [6.0, 2.125, 1.5 * IN]);
        let sink = (Kind::Fixture, "Kitchen sink", [6.0, 7.9], "30 in", [2.0, 1.2, 8.0 * IN]);
        let (_, alone) = with(&[base]);
        assert!((highest_tap(&parts(&alone, base.1)) - (34.5 + 9.0) * IN).abs() < 1e-9);
        let (_, topped) = with(&[base, top]);
        assert!((highest_tap(&parts(&topped, base.1)) - 34.5 * IN).abs() < 1e-9, "under the top it has none of its own");
        assert!((highest_tap(&parts(&topped, "Countertop")) - (1.5 + 9.0) * IN).abs() < 1e-9);
        let (_, set) = with(&[base, top, sink]);
        assert!((highest_tap(&parts(&set, "Countertop")) - 1.5 * IN).abs() < 1e-9, "the sink set in it has its own");
    }

    #[test]
    fn a_tall_cabinet_opens_for_the_oven_in_it() {
        let cabinet = (Kind::Furnishing, "Oven cabinet, 30 in", [15.0, 8.0], "0 ft", [2.5, 2.0, 7.0]);
        let oven = (Kind::Equipment, "Wall oven, 27 in", [15.0, 8.0], "30 in", [2.25, 2.0, 29.0 * IN]);
        let covers = |parts: &[Part]| parts.iter().any(|p| p.block.lo[0] < 0.0 && p.block.hi[0] > 0.0 && p.block.lo[2] < 3.5 && p.block.hi[2] > 3.5);
        assert!(covers(&parts(&with(&[cabinet]).1, cabinet.1)));
        assert!(!covers(&parts(&with(&[cabinet, oven]).1, cabinet.1)));
    }
}
