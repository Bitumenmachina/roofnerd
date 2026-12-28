//! Contract 488F, piece 2: the sample house's own mistakes, mended (calls 455, 473, 475, 487, 488, 495, 501, 505 and 515).
//! The figures are worked by hand in `demos/samplejob.md`. Nothing here is from a real job.

use buildos_world::building::clash::clashes;
use buildos_world::building::storey_totals;
use buildos_world::sample::{house, house_assembled, house_priced};
use buildos_world::value::Status;
use buildos_world::*;

#[allow(dead_code)]
mod common;
use common::{measure_of, path_named};

fn floor(job: &mut Job, storey: &str) -> Floor {
    let level = path_named(job, storey);
    let mut q = job.world.query::<(&Node, &Floor)>();
    q.iter(&job.world).find(|(n, _)| n.parent.as_deref() == Some(level.as_str())).map(|(_, f)| f.clone()).expect("the level has a floor")
}

/// Point 6. The walls' lines are 40 ft by 28 ft and an outside wall is 6 in: their outside faces are 40 ft 6 in by 28 ft
/// 6 in, 1,154.25 SF and 2 x 69 = 138 LF round.
#[test]
fn the_slab_goes_to_the_outside_face_of_the_outside_walls() {
    let mut job = house();
    let slab = floor(&mut job, "first floor");
    assert_eq!(slab.area_and_edge(), Some((1154.25, 138.0)));
    assert_eq!(slab.edge_said(), Some("to the outside face of the walls"));
    assert_eq!(slab.boundary.status, Status::Known);
    let follows = slab.by_walls.expect("it is laid by its walls");
    assert_eq!((follows.line.status, follows.laid), (Status::Known, Status::Known));
}

/// It is what the verb lays: a slab laid on the same walls by `floor --walls` has the same outline, line and words.
#[test]
fn the_slab_is_the_one_the_floor_verb_lays() {
    use buildos_world::editing::{self as ed, Entered, FloorBy};
    let mut job = house();
    let ours = floor(&mut job, "first floor");
    let level = path_named(&mut job, "first floor");
    let was = {
        let mut q = job.world.query::<(&Node, &Floor)>();
        q.iter(&job.world).find(|(n, f)| f.follows() && n.parent.as_deref() == Some(level.as_str())).map(|(n, _)| n.path.clone()).expect("a floor by its walls")
    };
    ed::remove(&mut job, &was).unwrap();
    let laid = ed::floor(&mut job, &level, &ours.type_name.value.clone().unwrap(), FloorBy::Walls, Entered { status: Status::Known, source: "sample plan A-101" }).unwrap();
    assert_eq!(laid.said, "1,154.25 SF, 138 LF, to the outside face of the walls");
    let e = job.find(&laid.path).unwrap();
    let theirs = job.world.get::<Floor>(e).unwrap();
    assert_eq!((&theirs.boundary, &theirs.by_walls), (&ours.boundary, &ours.by_walls));
}

/// Point 4. The hard clashes, by name: five, each two trades' drawings, or two of a trade's systems, in one place. No
/// fixture is in the pipe that serves it, and no branch lies along its own main.
#[test]
fn the_clashes_are_the_ones_the_sample_means_to_show() {
    let want = [
        ("first-floor trunk, west, piece 2 of 3", "soil stack", Status::Assumed),
        ("riser to the attic, piece 2 of 2", "vent through the roof", Status::Assumed),
        ("return grille, first floor", "cold main to the baths, piece 2 of 2", Status::Known),
        ("water service, piece 4 of 4", "waste from the kitchen sink, piece 2 of 3", Status::Known),
        ("waste from tub 2, piece 1 of 3", "first-floor lights, piece 2 of 4", Status::Assumed),
    ];
    for mut job in [house(), house_priced(), house_assembled()] {
        let found = clashes(&mut job, None).unwrap();
        let mut named = |path: &str| job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_default();
        let hard: Vec<(String, String, Status)> = found.in_the_same_space().into_iter().map(|c| (named(&c.a), named(&c.b), c.status)).collect();
        assert_eq!(hard, want.map(|(a, b, sure)| (a.to_string(), b.to_string(), sure)));
    }
}

/// The two pipes that were joined on paper and not in the model stay joined: every connection of the water heater, the
/// lavatories and the water closets still has its run's end on it.
#[test]
fn every_plumbing_fixture_is_still_joined_to_its_pipes() {
    let mut job = house();
    let net = buildos_world::building::network::network(&mut job, None, None, buildos_world::building::network::TOLERANCE_FT).unwrap();
    for (name, joined) in [("water heater", 2), ("lavatory 1", 3), ("lavatory 2", 3), ("water closet 1", 2), ("water closet 2", 2), ("tub 1", 3), ("tub 2", 3), ("kitchen sink", 3)] {
        let path = path_named(&mut job, name);
        let on = net.nodes.iter().filter(|n| n.joints.len() > 1 && n.joints.iter().any(|j| j.element() == path)).count();
        assert_eq!(on, joined, "{name}");
    }
}

/// Call 487. A 6-8 door is 6 ft 8 in, and its size is said so.
#[test]
fn the_doors_are_made_in_feet_and_inches() {
    let mut job = house();
    let mut q = job.world.query::<(&Node, &OpeningType)>();
    let mut doors: Vec<(String, f64, f64)> = q.iter(&job.world).filter(|(_, t)| t.category == Kind::Door).map(|(n, t)| (n.name.clone(), t.width.feet().unwrap() * 12.0, t.height.feet().unwrap() * 12.0)).collect();
    doors.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(doors, [("Door 2 ft 8 in × 6 ft 8 in".to_string(), 32.0, 80.0), ("Door 2.5 ft × 6 ft 8 in".to_string(), 30.0, 80.0), ("Door 3 ft × 6 ft 8 in".to_string(), 36.0, 80.0)]);
    // The south wall inside, on its line: 40 x 10, less the door's 20 SF and two windows of 25: 330 SF.
    let south = path_named(&mut job, "south wall");
    assert_eq!(measure_of(&mut job, &south, "net_area").value, Some(330.0));
}

/// Call 501. The service conduit's elbow is Division 16's, in both houses.
#[test]
fn the_service_conduits_elbow_is_electrical() {
    for mut job in [house_priced(), house_assembled()] {
        let elbow = path_named(&mut job, "service entrance, elbow 1");
        let e = job.find(&elbow).unwrap();
        let divisions: Vec<Option<Division>> = job.world.get::<Cost>(e).unwrap().lines.iter().map(|l| l.division).collect();
        assert_eq!(divisions, [Some(Division::Electrical)]);
    }
}

/// Call 475. Every duct is under the rafters: 7 1/4 in of rafter, square to a 6:12 roof, is 8.1 in plumb, and the roof is
/// 18.625 ft at its eaves, 1 ft out from the walls' lines, and rises 1/2 ft in each foot.
#[test]
fn no_duct_stands_through_the_roof() {
    let mut job = house();
    let slope = (1.0f64 + 0.25).sqrt();
    let under = |x: f64, y: f64| 18.625 + (x + 1.0).min(41.0 - x).min(y + 1.0).min(29.0 - y) / 2.0 - 7.25 / 12.0 * slope;
    let (mut met, mut least) = (0, f64::MAX);
    for p in buildos_world::building::placements(&mut job).0.into_iter().filter(|p| p.kind == Kind::Duct) {
        let buildos_world::building::Shape::Run { a, b, .. } = &p.shape else { continue };
        if a[2] < 17.0 && b[2] < 17.0 {
            continue;
        }
        met += 1;
        // 4 in up from its line, and 6 in to each side.
        for end in [a, b] {
            for (dx, dy) in [(0.5, 0.0), (-0.5, 0.0), (0.0, 0.5), (0.0, -0.5)] {
                least = least.min(under(end[0] + dx, end[1] + dy) - (end[2] + 4.0 / 12.0));
            }
        }
    }
    assert!(met >= 11, "{met} pieces of duct in the attic");
    assert!(least > 0.0, "a duct is {least:.3} ft clear of the rafters");
}

/// Calls 473 (point 6) and 505. The rooms add to their total as they are written: 614.72, 156.82, 53.54, 52.94 and 179.94.
#[test]
fn the_rooms_add_to_their_total_as_written() {
    let mut job = house();
    let totals = storey_totals(&mut job);
    for storey in totals.iter().filter(|s| s.rooms.members > 0) {
        assert_eq!((storey.rooms.members, storey.rooms.value.map(view::figure2)), (5, Some("1,057.96".to_string())));
    }
    let written: f64 = ["living room", "kitchen", "bath", "utility", "office"].iter().map(|n| { let r = path_named(&mut job, n); view::figure2(measure_of(&mut job, &r, "floor_area").value.unwrap()).parse::<f64>().unwrap() }).sum();
    assert_eq!(view::figure2(written), "1,057.96");
}

/// Call 495. The kitchen sink's rim is at a counter's height, 36 in, and it is on no floor.
#[test]
fn the_kitchen_sink_is_at_counter_height() {
    let mut job = house();
    let sink = path_named(&mut job, "kitchen sink");
    let e = job.find(&sink).unwrap();
    let placed = job.world.get::<buildos_world::building::Placed>(e).unwrap();
    let (at, high) = (placed.offset.feet().unwrap(), placed.size.value.unwrap()[2]);
    assert!((at + high - 3.0).abs() < 1.0e-9, "its bottom at {at} ft and {high} ft high");
}

/// Call 488 ruling 1, on both floors: the second floor is laid by its own walls, as wide as the slab.
#[test]
fn the_second_floor_goes_to_the_outside_face_too() {
    let mut job = house();
    let framed = floor(&mut job, "second floor");
    assert_eq!(framed.area_and_edge(), Some((1154.25, 138.0)));
    assert_eq!((framed.edge_said(), framed.boundary.status), (Some("to the outside face of the walls"), Status::Known));
}

/// A made-up box, 20 ft by 12 ft on its walls' lines, 6 in walls, with a floor of `name` laid by its walls: outside, 20.5 x 12.5
/// = 256.25 SF; on the lines, 240.
fn box_with(name: &str, storey: &str, elevation: &str) -> (Job, String, Vec<String>) {
    use buildos_world::editing::{self as ed, Entered, FloorBy, Top};
    let how = || Entered { status: Status::Known, source: "made up" };
    let mut job = Job::new("Box (not a real job)", "test", "2026-12-27");
    ed::storey(&mut job, "ground", "0 ft", "9 ft", how()).unwrap();
    let level = if storey == "ground" { path_named(&mut job, "ground") } else { ed::storey(&mut job, storey, elevation, "9 ft", how()).unwrap() };
    let wall = ed::wall_type(&mut job, "w6", "6 in", how()).unwrap();
    ed::walls(&mut job, &level, &wall, &[[0.0, 0.0], [20.0, 0.0], [20.0, 12.0], [0.0, 12.0]], true, Top::Height("9 ft"), how()).unwrap();
    let kind = ed::floor_type(&mut job, name, "10 in", how()).unwrap();
    let laid = ed::floor(&mut job, &level, &kind, FloorBy::Walls, how()).unwrap();
    (job, laid.path, laid.notes)
}

/// Call 488 ruling 1: framed, on any level, the program picks the outside face. How sure the line is does not move: Assumed until
/// a person says it.
#[test]
fn a_framed_floor_by_its_walls_goes_to_their_outside_face() {
    for (name, storey) in [("Floor joists, 2x10 at 16 in", "upper"), ("Main floor", "upper"), ("Crawlspace floor", "ground")] {
        let (mut job, path, notes) = box_with(name, storey, "10 ft");
        let e = job.find(&path).unwrap();
        let f = job.world.get::<Floor>(e).unwrap();
        assert_eq!(f.area_and_edge(), Some((256.25, 66.0)), "{name}");
        assert_eq!((f.edge_said(), f.boundary.status), (Some("to the outside face of the walls"), Status::Assumed), "{name}");
        assert!(notes.iter().any(|n| n.starts_with("Assumed: the line of the walls")), "{notes:?}");
    }
}

/// The job as the program before call 488 saved it: the framed floor on its walls' center lines by its own pick (Assumed), or, `known`,
/// because a person set them.
fn saved_before(known: bool) -> (Job, String) {
    let (mut job, path, _) = box_with("Floor joists, 2x10 at 16 in", "upper", "10 ft");
    let e = job.find(&path).unwrap();
    let mut f = job.world.get::<Floor>(e).unwrap().clone();
    f.boundary = Val::assumed(vec![[0.0, 0.0], [20.0, 0.0], [20.0, 12.0], [0.0, 12.0]], "ft", "the outline of the walls on upper (made up)");
    f.by_walls.as_mut().unwrap().line = Val::assumed("center lines".to_string(), "", "by what its type is called, as laid");
    job.put(&path, f).unwrap();
    if known {
        job.put(&path, buildos_world::building::FloorEdge(Val::known("center lines".to_string(), "", "the framer"))).unwrap();
    }
    job.derive();
    let text = file::save(&mut job);
    (file::load(&text).unwrap().0, path)
}

/// Call 488 ruling 3: a floor the program took to the center lines opens as it was saved, and is worked again at the next change of the
/// job, both areas said; one a person set to them is left.
#[test]
fn a_floor_saved_on_the_center_lines_by_the_programs_pick_is_worked_again() {
    use buildos_world::editing::{self as ed, Entered};
    let how = || Entered { status: Status::Known, source: "made up" };
    let area = |job: &mut Job, path: &str| job.find(path).and_then(|e| job.world.get::<Floor>(e)).and_then(|f| f.area_and_edge()).unwrap().0;
    let (mut job, path) = saved_before(false);
    assert_eq!(area(&mut job, &path), 240.0, "it opens and reads as it was saved");
    // Any change at all: a door type is made.
    ed::wall_type(&mut job, "another", "4 in", how()).unwrap();
    assert_eq!(area(&mut job, &path), 256.25);
    let said = ed::floors_followed_said(&mut job).join("; ");
    assert!(said.contains("240 SF") && said.contains("256.25 SF") && said.contains("to the outside face of the walls"), "{said}");
    // Once: the next change says nothing of it.
    ed::wall_type(&mut job, "a third", "4 in", how()).unwrap();
    assert_eq!(ed::floors_followed_said(&mut job), Vec::<String>::new());

    let (mut job, path) = saved_before(true);
    ed::wall_type(&mut job, "another", "4 in", how()).unwrap();
    assert_eq!(area(&mut job, &path), 240.0, "a person set it");
    assert_eq!(ed::floors_followed_said(&mut job), Vec::<String>::new());
}

/// A floor that says neither slab nor frame is still taken for a slab by its place and its thickness, not by the line the program now
/// gives every floor (call 488 ruling 2): 6 in or less on the lowest level.
#[test]
fn the_line_does_not_make_a_slab_of_a_thick_floor() {
    use buildos_world::editing as ed;
    for (thickness, slab) in [("6 in", true), ("10 in", false)] {
        let (mut job, path, _) = box_with("Main floor", "ground", "0 ft");
        let kind = job.find(&path).and_then(|e| job.world.get::<Floor>(e)).and_then(|f| f.type_name.value.clone()).unwrap();
        let e = job.find(&kind).unwrap();
        let mut t = job.world.get::<FloorType>(e).unwrap().clone();
        t.thickness = Val::known(Len::One(if thickness == "6 in" { 0.5 } else { 10.0 / 12.0 }), "ft", "made up");
        job.put(&kind, t).unwrap();
        assert_eq!(ed::slab_on_grade(&mut job, &path, &kind, true), slab, "{thickness}");
    }
}

/// Point 2: the rows of the yard's sheet that read Unknown for want of a size (call 499) have the starter's, Assumed.
#[test]
fn the_yard_has_a_size_for_every_sheet_and_header_and_each_is_assumed() {
    use buildos_world::export::{lens_out, values, Lens};
    let sheet = values(&lens_out(&mut house_assembled(), Lens::Supplier));
    let head = sheet.iter().position(|r| r.first().is_some_and(|c| c == "What to quote")).unwrap();
    let column = |name: &str| sheet[head].iter().position(|c| c == name).unwrap();
    let (sure, note) = (column("How sure"), column("Note"));
    for (what, size) in [("Header", "2x10, 8 ft"), ("Rim joist", "2x10"), ("Wall sheathing", "4x8, 7/16 in"), ("Roof sheathing", "4x8, 7/16 in"), ("Subfloor", "4x8, 23/32 in"), ("Gypsum board", "4x8, 1/2 in")] {
        let row = sheet.iter().find(|r| r.first().is_some_and(|c| c == what)).unwrap_or_else(|| panic!("no {what}"));
        assert_eq!((row[sure].as_str(), row[note].split("; ").next().unwrap()), ("Assumed", size), "{what}");
    }
    assert!(!sheet.iter().skip(head).any(|r| r.get(sure).is_some_and(|s| s == "Unknown") || r.iter().any(|c| c.contains("not said") && !c.contains("hand"))), "{sheet:?}");
}

/// Point 5: a block is lumber or a countertop on every screen, a table written before is read, and a saved job's words stay.
#[test]
fn a_shape_is_of_lumber_or_a_countertop() {
    use buildos_world::building::forms::Made;
    assert_eq!(Made::ALL.map(Made::word), ["lumber", "countertop", "porcelain", "fabric", "steel", "enamel"]);
    for (old, now) in [("timber", "lumber"), ("Worktop", "countertop"), ("LUMBER", "lumber")] {
        assert_eq!(Made::named(old).map(Made::word), Some(now));
    }
    assert_eq!(serde_json::to_string(&[Made::Timber, Made::Worktop]).unwrap(), "[\"timber\",\"worktop\"]");
    assert!(!buildos_world::tables::STARTER_SHAPES.contains("timber") && !buildos_world::tables::STARTER_SHAPES.contains("worktop"));
}
