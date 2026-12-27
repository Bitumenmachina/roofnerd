//! Contract 496D: a roof drawn in what it is priced in, its courses along each plane's own eave, and a window on a plan. Measured
//! in the window's own drawing, as `scene_drawn.rs` measures it.

use super::*;

/// Contract 496D point 3: on a plan a window is its frame at the two jambs, the wall's two faces across the opening and the
/// glass between them, the last three fine; the wall's heavy outline stops at the jambs. A 3 ft window with jambs at 4.5 and 7.5 ft
/// east, faces 3 in north and south of the wall's line: the glass on the line, the frame 1 1/4 in.
#[test]
fn a_window_on_a_plan_is_its_frame_the_two_faces_and_the_glass() {
    let (s, path) = one_in_the_south_wall(Kind::Window, "2.5 ft", None, None, true);
    let drawing = s.world.resource::<Drawing>();
    let c = drawing.openings.iter().find(|o| o.0 == path).expect("the window").2;
    let how = *drawing.on_plan.get(&path).expect("a window says how it is drawn on a plan, as a door does");
    let shape = on_plan(c, how);
    let has = |lines: &[(Vec3, Vec3)], a: [f64; 2], b: [f64; 2]| {
        let near = |p: [f64; 3], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-3;
        lines.iter().any(|(p, q)| { let (p, q) = (s.feet(*p), s.feet(*q)); (near(p, a) && near(q, b)) || (near(p, b) && near(q, a)) })
    };
    assert_eq!((shape.solid.len(), shape.fine.len(), shape.broken.len(), shape.mark.len()), (2, 5, 0, 0));
    for x in [4.5, 7.5] {
        assert!(has(&shape.solid, [x, -0.25], [x, 0.25]), "a jamb at {x}");
    }
    for y in [-0.25, 0.25] {
        assert!(has(&shape.fine, [4.5, y], [7.5, y]), "the wall's face at {y}");
    }
    let f = 1.25 / 12.0;
    assert!(has(&shape.fine, [4.5 + f, 0.0], [7.5 - f, 0.0]), "the glass, between the frame's two sides");
    for x in [4.5 + f, 7.5 - f] {
        assert!(has(&shape.fine, [x, -0.25], [x, 0.25]), "the frame's inner edge at {x}");
    }
    // The wall's heavy faces are open across it.
    assert!(!drawing.wall_ink.iter().any(|(a, b)| { let (p, q) = (s.feet(*a), s.feet(*b)); p[1].abs() < 0.3 && q[1].abs() < 0.3 && p[0].min(q[0]) < 6.0 && p[0].max(q[0]) > 6.0 }));
}

/// Where the pattern falls on each corner of a roof plane's skin, with the corner: (east, north, up) and the pattern's (across, down).
fn laid(s: &Seen, plane: &str) -> Vec<([f64; 3], [f64; 2])> {
    let (drawing, meshes) = (s.world.resource::<Drawing>(), s.world.resource::<Assets<Mesh>>());
    let handles: Vec<_> = drawing.surfaces.iter().filter(|x| x.path == plane).map(|x| x.handle.id()).collect();
    let mut found = Vec::new();
    for e in s.world.iter_entities() {
        let (Some(mesh), Some(material)) = (e.get::<Mesh3d>(), e.get::<MeshMaterial3d<StandardMaterial>>()) else { continue };
        if !handles.contains(&material.0.id()) { continue }
        let mesh = meshes.get(&mesh.0).expect("its mesh");
        let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else { continue };
        let at = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).expect("its corners");
        found.extend(at.iter().zip(uv).map(|(p, t)| (s.feet(Vec3::from(*p)), [f64::from(t[0]), f64::from(t[1])])));
    }
    found
}

/// Contract 496D point 2: on every plane of a hip roof and of a gable roof the courses run level, along the plane's own eave, the first
/// one starting at it, and as many of them up the slope as the line's exposure makes. The eave is at 9 ft; 6 in 12 rises 0.4472 ft for
/// each foot of slope. Three-tab shingles are 5 in to the weather, laminated 5 5/8, and eight courses are one repeat of the pattern.
#[test]
fn shingles_lie_in_courses_from_each_planes_own_eave_at_the_lines_exposure() {
    for gables in [false, true] {
        for (words, exposure) in [("Three-tab shingles", 5.0 / 12.0), ("Laminated shingles", 5.625 / 12.0), ("Laminated shingles, 7 in exposure", 7.0 / 12.0)] {
            let mut job = Job::new("Drawn", "made-up", "test");
            four_walls(&mut job);
            roof_over(&mut job, gables);
            priced(&mut job, &[Kind::RoofPlane], words, "surface_area");
            let s = seen(&mut job, |_| ());
            let planes: Vec<String> = s.snap().planes.iter().map(|p| p.path.clone()).collect();
            assert_eq!(planes.len(), if gables { 2 } else { 4 });
            for plane in planes {
                let corners = laid(&s, &plane);
                assert!(corners.len() >= 3, "{plane}: drawn in a pattern");
                for (p, t) in corners {
                    let courses = (p[2] - 9.0) / (6.0f64 / 12.0).atan().sin() / exposure;
                    assert!((-t[1] * 8.0 - courses).abs() < 0.01, "{words}, gables {gables}, {plane}: {} ft up is course {courses:.2}, drawn as {:.2}", p[2] - 9.0, -t[1] * 8.0);
                }
            }
        }
    }
}

/// Contract 496D point 1: the copper a roof is priced in is the copper it is drawn in, the pattern's own middle tone read back.
#[test]
fn a_roof_of_copper_sheet_wears_the_copper_pattern() {
    let mut job = Job::new("Drawn", "made-up", "test");
    four_walls(&mut job);
    roof_over(&mut job, false);
    job.derive();
    let planes: Vec<String> = job.order.iter().filter(|e| job.world.get::<Kind>(**e) == Some(&Kind::RoofPlane)).filter_map(|e| job.world.get::<buildos_world::Node>(*e)).map(|n| n.path.clone()).collect();
    for p in &planes {
        job.put(p, buildos_world::components::MadeOf(buildos_world::Val::known("Copper, 16 oz".to_string(), "", "made-up schedule"))).expect("a material");
        job.add_line(p, "Standing seam panels", "surface_area", None, true).expect("a line");
    }
    let s = seen(&mut job, |_| ());
    for p in &planes {
        assert_eq!(s.snap().dress.roofs[p].tone.map(|t| t.rgb), Some([0xB7, 0x73, 0x3B]), "{p}");
    }
}
