//! Contract 500W, piece B: things drawn so a trade knows them. Measured in the window's own drawing, as `scene_drawn.rs` measures it.

use super::*;

/// Point B5: under a shed roof the wall at the high edge stops under the roof across its whole thickness. The roof is 6 in 12 up from
/// the south eave at 9 ft, so over the north wall (its line 16 ft north, 6 in thick) it is 17.375 ft up at the wall's inside face and
/// 17.625 at its outside face; a top drawn level at the 17.5 ft of the wall's line came 1 1/2 in through the roof inside.
#[test]
fn no_wall_comes_through_a_shed_roof() {
    use buildos_world::{units, Footprint, Len, Rise, Val};
    let mut job = Job::new("Drawn", "made-up", "test");
    four_walls(&mut job);
    let val = |r: Rise| Val { value: Some(r), unit: units::PITCH.into(), status: Status::Known, source: "made-up plan".into() };
    let gable = || Val { value: Some(Rise::Gable), unit: String::new(), status: Status::Known, source: "made-up plan".into() };
    let footprint = Footprint {
        points: Val { value: Some(vec![[-1.0, -1.0], [25.0, -1.0], [25.0, 17.0], [-1.0, 17.0]]), unit: units::FT.into(), status: Status::Known, source: "made-up plan".into() },
        eave_height: Val { value: Some(Len::One(9.0)), unit: units::FT.into(), status: Status::Known, source: "made-up plan".into() },
        edges: vec![val(Rise::Pitch(6.0)), gable(), gable(), gable()],
        overhang: None,
        height_above_plate: None,
    };
    buildos_world::solve::new_roof(&mut job, "Shed roof", footprint).expect("a roof");
    let s = seen(&mut job, |_| ());
    let plane = s.snap().planes[0].solid.clone().expect("the one plane");
    let mut top = f64::MIN;
    for w in s.snap().drawn.iter().filter(|p| p.kind == Kind::Wall) {
        for p in s.of(&w.path).flat_map(|d| &d.at) {
            let over = p[2] - plane.height_at([p[0], p[1]]);
            assert!(over < 1e-4, "{} is {:.2} in over the roof at {:.2} east, {:.2} north", w.name, over * 12.0, p[0], p[1]);
            top = top.max(p[2]);
        }
    }
    // It still goes up to the roof: 17.625 at the outside face (the walls beside it end there).
    assert!(top > 17.5 && top < 17.6251, "{top}");
}

/// A device set down on the inside face of the south wall (3 in north of its line), its back or its front to the wall.
fn device(what: &str, deep: f64) -> (Seen, String) {
    let mut job = Job::new("Drawn", "made-up", "test");
    let (level, _) = four_walls(&mut job);
    let path = ed::place(&mut job, &level, Kind::Fixture, what, [12.0, 0.25 + deep / 2.0], "1 ft", Some([0.25, deep, 0.4]), None, how()).expect("placed");
    (seen(&mut job, |_| ()), path)
}

/// Point 5: a receptacle 1.2 in deep against the wall is drawn from the wall's face out by a device's own 1/2 in and no more, and casts no
/// shadow to stand off by. Off the wall (nothing at its back) it is drawn as deep as it is, for the model says so.
#[test]
fn a_receptacle_on_a_wall_is_flush() {
    let (s, path) = device("Duplex receptacle", 0.1);
    let (near, far) = (s.of(&path).map(|d| d.lo(1)).fold(f64::MAX, f64::min), s.of(&path).map(|d| d.hi(1)).fold(f64::MIN, f64::max));
    assert!((near - 0.25).abs() < 1e-4, "it stands off the wall: {near}");
    assert!((far - near - 0.5 / 12.0).abs() < 1e-4, "it is {:.2} in proud", (far - near) * 12.0);
    assert!(s.of(&path).all(|d| !d.casts), "it casts a shadow that reads as a gap");
    // Its width and height are the thing's own.
    let (w, e) = (s.of(&path).map(|d| d.lo(0)).fold(f64::MAX, f64::min), s.of(&path).map(|d| d.hi(0)).fold(f64::MIN, f64::max));
    assert!((e - w - 0.25).abs() < 1e-4, "{}", e - w);

    let mut job = Job::new("Drawn", "made-up", "test");
    let (level, _) = four_walls(&mut job);
    let off = ed::place(&mut job, &level, Kind::Fixture, "Duplex receptacle", [12.0, 5.0], "1 ft", Some([0.25, 0.1, 0.4]), None, how()).expect("placed");
    let s = seen(&mut job, |_| ());
    let (near, far) = (s.of(&off).map(|d| d.lo(1)).fold(f64::MAX, f64::min), s.of(&off).map(|d| d.hi(1)).fold(f64::MIN, f64::max));
    assert!((far - near - 0.1).abs() < 1e-4, "{}", far - near);
}

/// Point 7: seen through the house, what is set down of a trade is outlined, so that a white panelboard is found in a white glass
/// house: the twelve edges of its box, in its own trade's color. In the solid house it has none.
#[test]
fn seen_through_the_house_a_panelboard_and_a_receptacle_are_outlined() {
    let mut job = buildos_world::sample::house();
    let edges = |s: &Seen, p: &buildos_world::building::Placement| {
        let Shape::Box { at, size, .. } = &p.shape else { unreachable!() };
        let on = |v: [f64; 3]| (v[0] - at[0]).abs() < size[0] / 2.0 + 0.01 && (v[1] - at[1]).abs() < size[1] / 2.0 + 0.01 && v[2] > at[2] - 0.01 && v[2] < at[2] + size[2] + 0.01;
        s.world.resource::<Drawing>().lines.iter().filter(|(a, b, ..)| on(s.feet(*a)) && on(s.feet(*b))).count()
    };
    let through = seen(&mut job, |d| d.show.ghost = true);
    let solid = seen(&mut job, |_| ());
    let things: Vec<_> = through.snap().drawn.iter().filter(|p| p.discipline == Discipline::Electrical && matches!(p.kind, Kind::Equipment | Kind::Fixture)).cloned().collect();
    assert!(things.iter().any(|p| p.name == "panel") && things.iter().filter(|p| p.name.starts_with("receptacle")).count() == 2);
    for p in &things {
        assert!(edges(&through, p) >= 12, "{}: {} edges", p.name, edges(&through, p));
        assert_eq!(edges(&solid, p), 0, "{}", p.name);
    }
}

/// Point B8: a line on a plan is still read when the page is seen small. A black line one point wide on a white page 16 points across:
/// each smaller copy stands half way from the mean to the darkest of what it is made of, so the line is 64, then 112, then 148 of 255 (by the
/// mean alone it was 128, 192, 224, and a page lying on the ground was a blank card). White paper stays white, and a photo, with no paper in it, is the mean as before: of 40 and 200, 120.
#[test]
fn a_plans_lines_are_read_when_it_is_seen_small() {
    let page: Vec<u8> = (0..16 * 16).flat_map(|i| if i % 16 == 5 { [0, 0, 0, 255] } else { [255; 4] }).collect();
    let (copies, levels) = crate::plans::smaller_copies(&page, 16, 16);
    assert_eq!(levels, 5);
    let (mut from, mut darkest) = (0, Vec::new());
    for across in [8usize, 4, 2] {
        let row: Vec<u8> = copies[from..from + across * 4].chunks(4).map(|p| p[0]).collect();
        darkest.push(*row.iter().min().expect("a row"));
        assert_eq!(row.iter().filter(|v| **v == 255).count(), across - 1, "{row:?}");
        from += across * across * 4;
    }
    assert_eq!(darkest, [64, 112, 148]);
    let photo: Vec<u8> = (0..4 * 4).flat_map(|i| [if i % 2 == 0 { 40 } else { 200 }; 3].into_iter().chain([255])).collect();
    assert_eq!(crate::plans::smaller_copies(&photo, 4, 4).0[..4], [120, 120, 120, 255]);
}

/// Point 6: nothing on a roof goes without a name. The sample's supply riser turned at 20 ft, 18.4 east and 26.2 north, where the roof is
/// 19 + (29 - 26.2) / 2 = 20.4 ft up: the elbow, 8 in high round 20 ft and 12 in square, came through it on its low side (20.33 against 20.15).
/// Contract 488F2 brought the attic's ducts down 15 in, under the roof, and nothing of the house comes through it now. With every fitting
/// put back up the 15 in, that elbow alone is through, and pointed at it says what it is; one inside the house says nothing, as before.
#[test]
fn an_elbow_through_the_roof_says_what_it_is() {
    use buildos_world::building::through_roof::name_on_model;
    let s = seen(&mut buildos_world::sample::house(), |_| ());
    let planes: Vec<_> = s.snap().planes.iter().filter_map(|p| p.solid.clone()).collect();
    let mut fittings: Vec<_> = s.snap().drawn.iter().filter(|p| p.kind == Kind::Fitting).cloned().collect();
    let named = |all: &[buildos_world::building::Placement]| all.iter().filter_map(|p| name_on_model(p, &planes)).collect::<Vec<_>>();
    assert_eq!(named(&fittings), Vec::<String>::new());
    for p in &mut fittings {
        if let Shape::Box { at, .. } = &mut p.shape {
            at[2] += 1.25;
        }
    }
    assert_eq!(named(&fittings), ["riser to the attic, elbow 1 through roof"]);
}

/// Contract 488F2: the second floor ends on the outside face of its walls, 40.5 by 28.5 ft, and is drawn 7/16 in inside it all round. Drawn in
/// the face's own plane the two flickered: a speckled band across the siding, 9 to 10 ft up. Its figures are the model's and do not move.
#[test]
fn a_floors_edge_is_not_drawn_in_the_plane_of_the_walls_face() {
    let mut job = buildos_world::sample::house();
    let s = seen(&mut job, |_| ());
    let floors: Vec<_> = s.snap().drawn.iter().filter(|p| p.kind == Kind::Floor).cloned().collect();
    assert_eq!(floors.len(), 2);
    for f in &floors {
        let Shape::Floor { boundary, .. } = &f.shape else { unreachable!() };
        for (k, side) in [(0, [-0.25, 40.25]), (1, [-0.25, 28.25])] {
            let own = [boundary.iter().map(|p| p[k]).fold(f64::MAX, f64::min), boundary.iter().map(|p| p[k]).fold(f64::MIN, f64::max)];
            assert_eq!(own, side, "{}", f.name);
            let back = 7.0 / 16.0 / 12.0;
            let (lo, hi) = (s.of(&f.path).map(|d| d.lo(k)).fold(f64::MAX, f64::min), s.of(&f.path).map(|d| d.hi(k)).fold(f64::MIN, f64::max));
            assert!((lo - side[0] - back).abs() < 1e-4 && (side[1] - back - hi).abs() < 1e-4, "{}: {lo} to {hi}", f.name);
        }
    }
    // Round an L, whichever way it is drawn, every edge goes in, and the inside corner with them.
    let ell = [[0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [6.0, 4.0], [6.0, 8.0], [0.0, 8.0]];
    let want = [[1.0, 1.0], [9.0, 1.0], [9.0, 3.0], [5.0, 3.0], [5.0, 7.0], [1.0, 7.0]];
    let backward = |r: &[[f64; 2]]| r.iter().rev().copied().collect::<Vec<_>>();
    assert_eq!(pulled_in(&ell, 1.0), want);
    assert_eq!(pulled_in(&backward(&ell), 1.0), backward(&want));
}

/// Point B5: the closed end of a hip cap is lit as what it is. At the foot of a hip each half's end lies along its own eave and faces out
/// over it, as the fascia under it does; every face of a cap that stands plumb has the light of the way it faces (its own square), where
/// they had the light of the hip's way, 45 degrees off, and the ends were black over a sunny fascia.
#[test]
fn a_hip_caps_end_is_lit_the_way_it_faces() {
    let mut job = Job::new("Drawn", "made-up", "test");
    four_walls(&mut job);
    roof_over(&mut job, false);
    priced(&mut job, &[Kind::Hip], "Hip cap, metal", "true_length");
    let mut s = seen(&mut job, |_| ());
    let hips: Vec<String> = s.snap().lines.iter().filter(|l| l.kind == Kind::Hip).map(|l| l.path.clone()).collect();
    let mut q = s.world.query::<(&Mesh3d, &MeshMaterial3d<StandardMaterial>)>();
    let (drawing, meshes) = (s.world.resource::<Drawing>(), s.world.resource::<Assets<Mesh>>());
    let of: std::collections::HashMap<_, _> = drawing.surfaces.iter().map(|x| (x.handle.id(), x.path.clone())).collect();
    let mut plumb = 0;
    for (mesh, _) in q.iter(&s.world).filter(|(_, m)| of.get(&m.0.id()).is_some_and(|p| hips.contains(p))) {
        let mesh = meshes.get(&mesh.0).expect("a mesh");
        let read = |a| mesh.attribute(a).and_then(|a| a.as_float3()).expect("three figures a point").to_vec();
        let (at, lit) = (read(Mesh::ATTRIBUTE_POSITION), read(Mesh::ATTRIBUTE_NORMAL));
        for (four, normal) in at.chunks(4).zip(lit.chunks(4)) {
            let [a, b, .., d] = [0, 1, 2, 3].map(|i| Vec3::from(four[i]));
            let faces = (b - a).cross(d - a).normalize_or_zero();
            if faces.y.abs() < 0.01 && faces != Vec3::ZERO {
                plumb += 1;
                let on = faces.dot(Vec3::from(normal[0])).abs();
                assert!(on > 0.99, "a face is lit {:.0} degrees off the way it faces", on.clamp(0.0, 1.0).acos().to_degrees());
            }
        }
    }
    // Four hips, two halves each, a lower edge and two ends to a half.
    assert_eq!(plumb, 24);
}

/// Point B6: a wall that comes down is a ghost and is evenly lit. The sun through a window behind it lay on both its faces, a red spike
/// at its foot. The walls that stay take shadow as before.
#[test]
fn a_wall_that_comes_down_takes_no_shadow_on_it() {
    use bevy::light::NotShadowReceiver;
    let mut job = Job::new("Drawn", "made-up", "test");
    let (_, walls) = four_walls(&mut job);
    ed::mark(&mut job, &walls[3..], buildos_world::WorkStatus::Demolish, ed::ItsLines::Ask, how()).expect("marked");
    let mut s = seen(&mut job, |_| ());
    let mut q = s.world.query::<(&MeshMaterial3d<StandardMaterial>, Has<NotShadowReceiver>)>();
    let of: std::collections::HashMap<_, _> = s.world.resource::<Drawing>().surfaces.iter().map(|x| (x.handle.id(), x.path.clone())).collect();
    let mut even = |wall: &str| q.iter(&s.world).filter(|(m, _)| of.get(&m.0.id()).is_some_and(|p| p == wall)).map(|(_, e)| e).collect::<Vec<_>>();
    let (down, stays) = (even(&walls[3]), even(&walls[0]));
    assert!(!down.is_empty() && down.iter().all(|e| *e), "{down:?}");
    assert!(!stays.is_empty() && stays.iter().all(|e| !*e), "{stays:?}");
}

/// Point B6: with a system picked, what is set down on it is outlined through the walls in the system's color, as its runs are. The
/// sample's water heater was outlined in its own white: a wire cage at the corner of the house.
#[test]
fn a_picked_systems_water_heater_is_outlined_in_the_systems_color() {
    let s = seen(&mut buildos_world::sample::house(), |_| ());
    let heater = s.snap().drawn.iter().find(|p| p.name.to_lowercase().contains("water heater")).expect("a water heater").clone();
    let system = heater.system.clone().expect("on a system");
    let own = theme::system_colour(s.snap().classification(Some(&system)));
    let lines = system_outlined(s.snap(), s.world.resource::<Drawing>(), &system);
    assert!(lines.len() > 12 && lines.iter().all(|l| l.2 == own.with_alpha(1.0)), "{:?}", lines.iter().find(|l| l.2 != own.with_alpha(1.0)));
}
