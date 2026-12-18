//! What the second judgment of 2026-12-11 found (call 312, contract 301F1b-fix2), each held by a test that was red on the program of before:
//! every length unit a context lists is followed (N1); INCHES and FEET are the inch and the foot (N2); a context that lists no length unit in a
//! file that states none is a file that states no unit (N3); the three bytes a Windows editor writes first are not part of the file (N4); a
//! point's fourth number is not used (N5); a person's unit in any letter case (N6); a STEP file's curves read to within 0.1 mm whatever its
//! unit (N8).

use std::path::PathBuf;

use plumbline_bodies::{format_of, looks_like_obj, read_apart, read_here, step_schema, written_as_step, Format, Limits, Program, Unit};

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demos/maker-shape").join(name)
}

fn reader() -> Program {
    Program { exe: PathBuf::from(env!("CARGO_BIN_EXE_plumbline-body-reader")), lead: Vec::new() }
}

/// A made-up file written for one test, in a folder of its own.
fn made(name: &str, bytes: &[u8]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bodies-judged2-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

const BOM: &[u8] = b"\xEF\xBB\xBF";

fn with_bom(bytes: &[u8]) -> Vec<u8> {
    let mut out = BOM.to_vec();
    out.extend_from_slice(bytes);
    out
}

fn inch_file() -> String {
    std::fs::read_to_string(file("base-box-inch.step")).unwrap()
}

// ---------------------------------------------------------------- N1

#[test]
fn one_context_listing_the_inch_and_the_millimetre_reads_no_unit_and_names_both_in_either_order() {
    let text = inch_file();
    assert!(text.contains("((#351,#347,#348))"));
    for (list, said) in [("((#351,#346,#347,#348))", "names two different length units (inches and millimetres)"), ("((#346,#351,#347,#348))", "names two different length units (millimetres and inches)")] {
        let body = read_here(&made("two-units.step", text.replace("((#351,#347,#348))", list).as_bytes()), Format::Step).unwrap();
        assert_eq!(body.unit, None, "{list}");
        assert_eq!(body.unit_unread.as_deref(), Some(said), "{list}");
    }
}

#[test]
fn one_context_listing_the_same_unit_twice_reads_that_unit() {
    let text = std::fs::read_to_string(file("base-box.step")).unwrap();
    let mm = "#346 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );\n";
    assert!(text.contains(mm) && text.contains("((#346,#347,#348))"));
    let twice = text.replace(mm, &format!("{mm}#9999 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );\n")).replace("((#346,#347,#348))", "((#346,#9999,#347,#348))");
    let body = read_here(&made("mm-twice.step", twice.as_bytes()), Format::Step).unwrap();
    assert_eq!((body.unit, body.unit_unread), (Some(Unit::Mm), None));
}

// ---------------------------------------------------------------- N2

#[test]
fn a_unit_named_inches_or_feet_is_the_inch_or_the_foot_checked_against_its_measure() {
    let text = inch_file();
    assert!(text.contains("CONVERSION_BASED_UNIT('INCH',"));
    let inches = text.replace("CONVERSION_BASED_UNIT('INCH',", "CONVERSION_BASED_UNIT('INCHES',");
    assert_eq!(read_here(&made("inches.step", inches.as_bytes()), Format::Step).unwrap().unit, Some(Unit::In));
    let feet = text.replace("CONVERSION_BASED_UNIT('INCH',", "CONVERSION_BASED_UNIT('FEET',").replace("LENGTH_MEASURE(25.4)", "LENGTH_MEASURE(304.8)");
    assert_eq!(read_here(&made("feet.step", feet.as_bytes()), Format::Step).unwrap().unit, Some(Unit::Ft));
    // A name and a measure that disagree are not read, the plural as the singular.
    let wrong = inches.replace("LENGTH_MEASURE(25.4)", "LENGTH_MEASURE(10.)");
    let body = read_here(&made("inches-wrong.step", wrong.as_bytes()), Format::Step).unwrap();
    assert_eq!(body.unit, None);
    assert!(body.unit_unread.unwrap().contains("names inches but gives one as 10 millimetres"));
}

// ---------------------------------------------------------------- N3

#[test]
fn a_context_that_lists_no_length_unit_in_a_file_that_states_none_states_no_unit() {
    let text = std::fs::read_to_string(file("base-box.step")).unwrap();
    // The millimetre statement made an angle, so that nothing in the file is a length unit, and the context listing no length unit.
    let none = text.replace("#346 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );", "#346 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );").replace("((#346,#347,#348))", "((#347,#348))");
    assert!(!none.contains("LENGTH_UNIT"));
    let body = read_here(&made("no-unit.step", none.as_bytes()), Format::Step).unwrap();
    assert_eq!((body.unit, body.unit_unread.clone()), (None, None), "{:?}", body.unit_unread);
    // A context that names a unit the file does not have is still a unit that could not be found.
    let dangling = text.replace("((#346,#347,#348))", "((#9999,#347,#348))").replace("#346 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );", "#346 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );");
    let body = read_here(&made("dangling-unit.step", dangling.as_bytes()), Format::Step).unwrap();
    assert_eq!(body.unit_unread.as_deref(), Some("names a length unit that could not be found"));
}

// ---------------------------------------------------------------- N4

#[test]
fn an_obj_file_with_the_three_bytes_a_windows_editor_writes_first_reads_as_without_them() {
    let plain = std::fs::read(file("two-boxes.obj")).unwrap();
    let marked = made("two-boxes-bom.obj", &with_bom(&plain));
    let (a, b) = (read_here(&file("two-boxes.obj"), Format::Obj).unwrap(), read_here(&marked, Format::Obj).unwrap());
    assert_eq!(b.extent(), a.extent());
    assert_eq!((b.solids, b.triangles, b.unused), (a.solids, a.triangles, a.unused));
    // The judge's file: the first point, at x = -90, lost and every face one point off.
    let judge = "v -90 0 0\nv 10 0 0\nv 10 10 0\nv 10 0 10\nv 0 0 0\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n";
    let body = read_apart(&reader(), &made("bom6.obj", &with_bom(judge.as_bytes())), Format::Obj, Limits::default()).unwrap();
    assert_eq!(body.extent(), [100.0, 10.0, 10.0]);
    assert_eq!(body.unused, 1);
    assert!(looks_like_obj(&with_bom(b"v 0 0 0\n")));
}

#[test]
fn a_step_file_with_the_three_bytes_a_windows_editor_writes_first_reads_as_without_them() {
    let plain = std::fs::read(file("base-box.step")).unwrap();
    let marked = with_bom(&plain);
    assert!(written_as_step(&marked));
    assert_eq!(step_schema(&marked), step_schema(&plain));
    assert_eq!(format_of("x.step", &marked), Some(Format::Step));
    assert_eq!(format_of("x", &marked), Some(Format::Step));
    let body = read_apart(&reader(), &made("base-box-bom.step", &marked), Format::Step, Limits::default()).unwrap();
    let before = read_here(&file("base-box.step"), Format::Step).unwrap();
    assert_eq!((body.unit, body.solids, body.faces), (Some(Unit::Mm), 1, 6));
    assert_eq!(body.extent(), before.extent());
}

// ---------------------------------------------------------------- N5

const CUBE_FACES: &str = "f 1 2 3\nf 1 3 4\nf 5 6 7\nf 5 7 8\nf 1 2 6\nf 1 6 5\nf 4 3 7\nf 4 7 8\n";

#[test]
fn a_points_fourth_number_is_not_used() {
    let text = format!("v 0 0 0\nv 10 0 0 2\nv 10 10 0\nv 0 10 0 0.5\nv 0 0 10\nv 10 0 10\nv 10 10 10 0\nv 0 10 10\n{CUBE_FACES}");
    let body = read_apart(&reader(), &made("weight.obj", text.as_bytes()), Format::Obj, Limits::default()).unwrap();
    assert_eq!(body.extent(), [10.0, 10.0, 10.0]);
}

#[test]
fn a_colour_after_a_point_is_not_read_and_does_not_refuse_the_file() {
    for (name, colour) in [("rgb.obj", " 0.5 0.5 0.5"), ("rgba.obj", " 0.5 0.5 0.5 1"), ("two-more.obj", " 0.5 0.5")] {
        let text = format!("v 0 0 0{colour}\nv 10 0 0{colour}\nv 10 10 0{colour}\nv 0 10 0{colour}\nv 0 0 10{colour}\nv 10 0 10{colour}\nv 10 10 10{colour}\nv 0 10 10{colour}\n{CUBE_FACES}");
        let body = read_apart(&reader(), &made(name, text.as_bytes()), Format::Obj, Limits::default()).unwrap_or_else(|why| panic!("{name}: {why}"));
        assert_eq!(body.extent(), [10.0, 10.0, 10.0], "{name}");
    }
}

// ---------------------------------------------------------------- N6

#[test]
fn a_unit_is_taken_in_any_letter_case_and_by_its_whole_word() {
    for (word, unit) in [("IN", Unit::In), ("In", Unit::In), ("inch", Unit::In), ("Inches", Unit::In), ("FT", Unit::Ft), ("foot", Unit::Ft), ("FEET", Unit::Ft), ("Mm", Unit::Mm), ("CM", Unit::Cm), ("M", Unit::M)] {
        assert_eq!(Unit::from_word(word), Some(unit), "{word}");
    }
    assert_eq!(Unit::from_word("yd"), None);
}

// ---------------------------------------------------------------- N8

#[test]
fn a_step_file_in_metres_is_read_to_within_a_tenth_of_a_millimetre_as_the_same_file_in_millimetres() {
    let mm = read_here(&file("hinge-leaf.step"), Format::Step).unwrap();
    let m = read_here(&file("hinge-leaf-m.step"), Format::Step).unwrap();
    assert_eq!(m.unit, Some(Unit::M));
    assert_eq!((m.solids, m.faces, m.unmeshed), (mm.solids, mm.faces, 0));
    // Each size within 0.1 mm of the millimetre file's, and of the thing (100 x 45 x 10 mm).
    for ((got, same), hand) in m.extent().iter().zip(mm.extent()).zip([100.0, 45.0, 10.0]) {
        assert!((got * 1000.0 - same).abs() <= 0.1, "{got} m against {same} mm");
        assert!((got * 1000.0 - hand).abs() <= 0.1, "{got} m against {hand} mm by hand");
    }
    // The curves cut at least as finely as in the millimetre file, not a thousand times coarser. (The reader does not cut to the same count at
    // the two scales: 9,724 triangles in metres against 2,938 in millimetres, each within the tenth of a millimetre.)
    assert!(m.triangles >= mm.triangles, "{} triangles in metres, {} in millimetres", m.triangles, mm.triangles);
}
