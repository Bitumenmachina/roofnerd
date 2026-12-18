//! An OBJ file's points are kept in double width from the file to the size (call 331, point 1): a body set at a site's own
//! coordinates keeps its size.

use std::path::PathBuf;

use plumbline_bodies::{read_here, Format};

#[test]
fn a_body_far_from_the_origin_keeps_its_size() {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demos/maker-shape/box-far-from-origin.obj");
    let body = read_here(&file, Format::Obj).unwrap();
    // By hand, in metres: 0.6103 by 0.4572 by 0.8763, at (500000, 4500000, 0).
    let e = body.extent();
    for (got, want) in e.iter().zip([0.6103, 0.4572, 0.8763]) {
        assert!((got - want).abs() < 1.0e-9, "{e:?}");
    }
    assert_eq!((body.lo[0], body.lo[1]), (500000.0, 4500000.0));
}

#[test]
fn the_two_readings_agree_in_every_direction_for_the_made_up_files() {
    // Call 335, ruling 2: the extent in double width and the reader's own agree, so no direction is marked read two ways.
    let at = |name: &str| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demos/maker-shape").join(name);
    for name in ["box-far-from-origin.obj", "two-parts-faces-first.obj", "far-faces-before-points.obj", "far-half-points-after.obj", "box-and-a-line.obj"] {
        let body = read_here(&at(name), Format::Obj).unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(body.read_two_ways, [false; 3], "{name}");
    }
    // A file of lines and no face gives no body at all, so no direction of it is marked (ruling 3).
    let why = read_here(&at("lines-only.obj"), Format::Obj).unwrap_err();
    assert!(why.starts_with("the file has no faces, so there is no body to size"), "{why}");
}
