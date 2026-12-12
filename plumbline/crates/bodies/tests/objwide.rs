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
