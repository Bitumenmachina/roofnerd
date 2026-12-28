// Contract 488F piece 1 (call 505), in the window: a roof's overhang and height above plate typed on its panel; the builder on the
// job's menu; a wall and a room with the figures the takeoff has. Figures by hand in demos/onewall.md and demos/roofmeets.md.
use super::*;

/// The job from before: 24 ft by 16 ft outside, a partition at 12 ft, a roof at 6:12 and 9 ft with 1 ft of overhang.
fn old() -> Job {
    buildos_world::file::load(include_str!("../../world/tests/data/house-before-488f1.json")).expect("opens").0
}

fn with(set: impl FnOnce(&mut Doc)) -> Shown {
    opened(&mut old(), set)
}

fn foot(doc: &mut Doc) -> buildos_world::Footprint {
    let roof = doc.job.find("roof-0014").expect("its roof");
    doc.job.world.get::<buildos_world::Footprint>(roof).expect("a footprint").clone()
}

#[test]
fn a_roofs_panel_shows_its_overhang_and_height_above_plate_and_takes_them() {
    let words = with(|doc| {
        doc.selected = Some("roof-0014".into());
        doc.glass.rows_open[1] = true;
    })
    .panel();
    assert_eq!(after(&words, "Overhang"), Some("1 ft"), "{words:?}");
    assert_eq!(after(&words, "Height above plate"), Some("0 in"), "{words:?}");
    assert!(words.iter().any(|w| w == "Roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft"), "{words:?}");
    let mut doc = crate::build_doc_with("/nonexistent/roof.json".to_string(), None, Some(buildos_world::file::save(&mut old()))).expect("opens");
    for (what, typed) in [("height above plate", "2 in"), ("overhang", "1 ft 2 in")] {
        doc.open(Entry::Measure, "");
        doc.measuring = Some(("roof-0014".into(), what.into(), true));
        crate::tools::measured(&mut doc, typed);
        assert!(!doc.message.starts_with("Can't"), "{}", doc.message);
    }
    let f = foot(&mut doc);
    let held = |v: &Option<buildos_world::Val<units::Len>>| v.as_ref().map(|v| (v.feet().map(|x| (x * 12.0).round()), v.status));
    assert_eq!((held(&f.height_above_plate), held(&f.overhang)), (Some((Some(2.0), Status::Known)), Some((Some(14.0), Status::Known))));
    // The height above plate moved nothing; the overhang took the eave line 2 in out and its edge 1 in down, at 6:12 (call 511, ruling 2).
    assert_eq!((f.eave_height.feet(), f.points.value.as_ref().map(|p| p[0])), (Some(8.916667), Some([-1.166667, -1.166667])));
}

#[test]
fn a_walls_panel_and_its_tag_have_the_takeoffs_figures_and_their_face() {
    let mut outside = with(|doc| doc.selected = Some("wall-0005".into()));
    let words = outside.panel();
    assert_eq!((after(&words, "Outside face"), after(&words, "Length")), (Some("195.00"), Some("24.00")), "{words:?}");
    let tag = |shown: &Shown, path: &str| picked_figure(shown.snap(), shown.snap().drawn.iter().find(|p| p.path == path).expect("drawn")).map(|t| t.0);
    // Joined with contract 495L (call 511): the tag is the length the wall wears and that face's net, the panel's two leading figures.
    assert_eq!(tag(&outside, "wall-0005").as_deref(), Some("24' 0\" outside \u{b7} 195.00 SF"));
    let mut inside = with(|doc| doc.selected = Some("wall-0009".into()));
    let words = inside.panel();
    assert_eq!((after(&words, "One face"), after(&words, "Length")), (Some("135.00"), Some("15.00")), "{words:?}");
    assert_eq!(tag(&inside, "wall-0009").as_deref(), Some("15' 0\" \u{b7} 135.00 SF"));
}

#[test]
fn a_room_says_its_clear_size_on_its_panel_and_on_a_plan() {
    let mut shown = with(|doc| {
        doc.selected = Some("room-0012".into());
        doc.plan = true;
        doc.show.roof = false;
        doc.show.storey = Some("level-0002".to_string());
    });
    let words = shown.panel();
    assert_eq!(after(&words, "Clear size"), Some("11' 4\" × 15' 0\""), "{words:?}");
    let over = shown.over_the_model();
    assert_eq!(over.iter().filter(|w| *w == "11' 4\" × 15' 0\"").count(), 2, "{over:?}");
    // Each wall's length on the plan is the takeoff's: 24 and 16 ft to the outside corners (23 ft 6 in and 15 ft 6 in on their center lines), the
    // partition its own 15 ft.
    let sizes: Vec<&str> = over.iter().map(String::as_str).filter(|w| w.contains('\'') && w.ends_with('"')).collect();
    assert_eq!(["24' 0\"", "16' 0\"", "15' 0\""].map(|size| sizes.iter().filter(|w| **w == size).count()), [2, 2, 1], "{sizes:?}");
}

#[test]
fn the_builder_is_typed_on_the_jobs_menu() {
    let mut doc = crate::build_doc_with("/nonexistent/builder.json".to_string(), None, Some(buildos_world::file::save(&mut old()))).expect("opens");
    crate::tools::builder_named(&mut doc, " Example Homes (made up) ");
    assert_eq!((doc.job.builder(), doc.message.as_str()), (Some("Example Homes (made up)"), "Builder: Example Homes (made up)."));
    crate::tools::builder_named(&mut doc, "");
    assert_eq!((doc.job.builder(), doc.message.as_str()), (None, "No builder said."));
    assert_eq!(buildos_world::file::save(&mut doc.job).trim_end(), include_str!("../../world/tests/data/house-before-488f1.json").trim_end());
    // The menu's row, and its field while it is typed; it is not typed in the panel for a thing.
    let mut shown = with(|doc| {
        doc.glass.menu = Some(crate::clusters::Menu::Job);
        doc.job.set_builder(Some("Example Homes")).expect("said");
        doc.open(Entry::Builder, "Example");
    });
    assert!(!panels_on(shown.0.resource::<Doc>())[1]);
    let words = shown.words(|p, fonts, doc, snap| crate::clusters::menus(p, fonts, doc, snap, &crate::plans::Plans::default(), 0.0));
    assert!(after(&words, "Builder") == Some("Example Homes") && words.iter().any(|w| w == "Builder's name"), "{words:?}");
}

// Call 519: a fold is not shown over nothing. A room is not existing, new or to demolish and has nothing done to it from its panel.
#[test]
fn a_things_panel_has_a_work_row_only_where_something_is_under_it() {
    let room = with(|doc| doc.selected = Some("room-0012".into())).panel();
    assert!(!room.iter().any(|w| w == "Work"), "{room:?}");
    let wall = with(|doc| doc.selected = Some("wall-0005".into())).panel();
    assert!(wall.iter().any(|w| w == "Work"), "{wall:?}");
}
