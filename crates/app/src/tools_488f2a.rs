//! Contract 488F piece 2a, point 2 (call 515): what the window says of a wall just laid. The figures are worked by hand in
//! demos/outsidewalls.md.

use super::*;

const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

/// A level with the wall tool in hand, walls 6 in and 9 ft high on their center lines.
fn started() -> Doc {
    let mut doc = crate::build_doc("/nonexistent/w488f2a-test.json".to_string(), None).expect("a new job");
    doc.job = buildos_world::Job::new("made up", "test", "test");
    doc.draw.priced.clear();
    let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
    doc.job.derive();
    doc.show.storey = Some(level);
    doc.draw.tool = Some(Tool::Wall);
    doc.draw.settings.insert("Wall", vec!["6 in".to_string(), "9 ft".to_string()]);
    set_by(&mut doc, false);
    doc
}

/// A U of 16, 24 and 16 ft: alone the first wall is its own length; the second, from a corner, 24 ft 3 in outside; the third, 16 ft 3 in.
#[test]
fn a_wall_laid_says_its_outside_face_first_where_that_is_another_length() {
    for turned in [false, true] {
        let mut points = [[0.0, 0.0], [0.0, 16.0], [24.0, 16.0], [24.0, 0.0]];
        if turned {
            points.reverse();
        }
        let mut doc = started();
        let mut said = Vec::new();
        for p in points {
            pick(&mut doc, p, None);
            said.push(doc.message.clone());
        }
        assert!(said[1].contains("16' 0\" long."), "{said:?}");
        assert!(said[2].contains("24' 3\" on its outside face, 24' 0\" on its center line."), "{said:?}");
        assert!(said[3].contains("16' 3\" on its outside face, 16' 0\" on its center line."), "{said:?}");
    }
}
