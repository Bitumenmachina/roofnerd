//! A body whose points were read two ways that do not agree in one direction (call 335, ruling 2): that direction is Unknown and says why;
//! the other two are as they were. Where the file states no unit, every direction is Unknown for that reason, and the disagreement is not
//! said. The body is made up here, as a reader would give it.

use plumbline_bodies::{Body, Format};
use plumbline_files::body::bring_body_read;
use plumbline_files::Flags;
use plumbline_world::Job;

fn body(read_two_ways: [bool; 3]) -> Body {
    Body {
        format: Format::Obj,
        lo: [0.0; 3],
        hi: [24.0, 18.0, 34.5],
        unit: None,
        unit_unread: None,
        triangles: 12,
        solids: 1,
        faces: 0,
        unmeshed: 0,
        unused: 0,
        weighted: 0,
        unread: 0,
        unread_first: None,
        dwg: None,
        read_two_ways,
    }
}

fn line<'a>(said: &'a str, start: &str) -> &'a str {
    said.lines().find(|l| l.trim_start().starts_with(start)).unwrap_or_else(|| panic!("no line {start:?} in:\n{said}"))
}

#[test]
fn a_direction_read_two_ways_is_unknown_and_says_so_and_the_other_two_are_as_they_were() {
    let sentence = "the file's points were read two ways and do not agree";
    let mut flags = Flags::new("import", "maker-model");
    flags.push("--as", Some("fixture"));
    flags.push("--unit", Some("in"));
    let mut job = Job::new("A job (not a real one)", "plumbline", "2026-12-12");
    let done = bring_body_read(&mut job, "j.json", "made-up.obj", Format::Obj, &flags, |_| Ok(body([true, false, false]))).unwrap();
    let said = done.said;
    assert_eq!(line(&said, "? width").trim_start().strip_prefix("? width").unwrap().trim(), sentence, "{said}");
    assert!(line(&said, "~ depth").contains("18 in"), "{said}");
    assert!(line(&said, "~ height").contains("34 1/2 in"), "{said}");
    // The same body read one way gives all three, as before.
    let mut job = Job::new("A job (not a real one)", "plumbline", "2026-12-12");
    let said = bring_body_read(&mut job, "j.json", "made-up.obj", Format::Obj, &flags, |_| Ok(body([false; 3]))).unwrap().said;
    assert!(line(&said, "~ width").contains("24 in"), "{said}");
    assert!(!said.contains(sentence), "{said}");
    // No unit stated or said: Unknown for that reason, and the disagreement is not said (ruling 2, as the lead ruled it).
    let mut flags = Flags::new("import", "maker-model");
    flags.push("--as", Some("fixture"));
    let mut job = Job::new("A job (not a real one)", "plumbline", "2026-12-12");
    let said = bring_body_read(&mut job, "j.json", "made-up.obj", Format::Obj, &flags, |_| Ok(body([true, false, false]))).unwrap().said;
    assert!(line(&said, "? width").contains("the file states no unit"), "{said}");
    assert!(!said.contains(sentence), "{said}");
}
