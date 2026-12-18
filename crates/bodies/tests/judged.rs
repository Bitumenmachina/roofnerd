//! What the judgment of 2026-12-11 found (call 310, contract 301F1b-fix), each held by a test that was red on the first build: the unit a STEP
//! file's context names; a unit not read said in words; several bodies; only faces make a body; a number the program does not hold; a face
//! that points to nothing; a refusal in a person's words; a reader that ends any other way.

use std::ffi::OsString;
use std::path::PathBuf;

use plumbline_bodies::{read_apart, read_here, Format, Limits, Program, Unit};

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demos/maker-shape").join(name)
}

fn reader() -> Program {
    Program { exe: PathBuf::from(env!("CARGO_BIN_EXE_plumbline-body-reader")), lead: Vec::new() }
}

/// A made-up file written for one test, in a folder of its own.
fn made(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bodies-judged-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn obj(name: &str, text: &str) -> Result<plumbline_bodies::Body, String> {
    read_apart(&reader(), &made(name, text), Format::Obj, Limits::default())
}

/// A refusal is a person's words: no library, no wrapper of the program's own, no path.
fn plain(why: &str) {
    for bad in ["tobj", "monstertruck", "Parse(", "TokenizeFailed", "exit status", "panicked", ".rs", "FaceVertexOutOfBounds", "f64"] {
        assert!(!why.contains(bad), "{why:?} names {bad}");
    }
}

#[test]
fn a_step_file_stated_in_inches_is_read_as_inches_the_millimetre_statement_standing_first() {
    let body = read_here(&file("base-box-inch.step"), Format::Step).unwrap();
    assert_eq!(body.unit, Some(Unit::In));
    assert_eq!(body.unit_unread, None);
    for (got, want) in body.extent().iter().zip([600.0, 500.0, 850.0]) {
        assert!((got - want).abs() <= 0.01);
    }
}

#[test]
fn the_same_file_with_its_two_unit_statements_the_other_way_about_says_the_same() {
    let text = std::fs::read_to_string(file("base-box-inch.step")).unwrap();
    let mm = "#346 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );\n";
    assert!(text.contains(mm));
    let turned = text.replace(mm, "").replace("ENDSEC;\nEND-ISO", &format!("{mm}ENDSEC;\nEND-ISO"));
    let body = read_here(&made("inch-turned.step", &turned), Format::Step).unwrap();
    assert_eq!(body.unit, Some(Unit::In));
}

#[test]
fn a_unit_not_read_is_said_in_words_and_the_files_own_statement_is_not_printed() {
    let text = std::fs::read_to_string(file("base-box.step")).unwrap().replace("SI_UNIT(.MILLI.,.METRE.)", "SI_UNIT(.KILO.,.METRE.)");
    let body = read_here(&made("km.step", &text), Format::Step).unwrap();
    assert_eq!(body.unit, None);
    let said = body.unit_unread.unwrap();
    assert!(said.contains("kilometres"), "{said}");
    for bad in ["SI_UNIT", "LENGTH_UNIT", "#346"] {
        assert!(!said.contains(bad), "{said}");
    }
}

#[test]
fn a_name_and_a_measure_that_disagree_are_not_read() {
    let text = std::fs::read_to_string(file("base-box-inch.step")).unwrap().replace("LENGTH_MEASURE(25.4)", "LENGTH_MEASURE(10.)");
    let body = read_here(&made("disagree.step", &text), Format::Step).unwrap();
    assert_eq!(body.unit, None);
    let said = body.unit_unread.unwrap();
    assert!(said.contains("inches") && said.contains("10"), "{said}");
}

#[test]
fn an_obj_of_two_objects_says_two() {
    let body = read_here(&file("two-boxes.obj"), Format::Obj).unwrap();
    assert_eq!(body.solids, 2);
    for (got, want) in body.extent().iter().zip([110.0, 10.0, 10.0]) {
        assert!((got - want).abs() <= 0.01);
    }
}

#[test]
fn a_flat_sheet_is_read_with_its_two_sizes_and_no_third() {
    let body = read_here(&file("flat-sheet.obj"), Format::Obj).unwrap();
    assert_eq!(body.extent(), [10.0, 20.0, 0.0]);
}

#[test]
fn points_and_no_faces_is_no_body() {
    let why = obj("points.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\n").unwrap_err();
    assert!(why.contains("no faces") && why.contains("no body to size"), "{why}");
    plain(&why);
}

#[test]
fn lines_and_no_faces_is_no_body() {
    let why = obj("lines.obj", "v 0 0 0\nv 9 9 9\nl 1 2\n").unwrap_err();
    assert!(why.contains("no faces"), "{why}");
    plain(&why);
}

#[test]
fn a_face_that_names_a_point_the_file_does_not_have_is_a_damaged_file() {
    let why = obj("badidx.obj", "v 0 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 9\n").unwrap_err();
    assert!(why.contains("damaged") && why.contains("export it again"), "{why}");
    plain(&why);
}

#[test]
fn a_comma_for_a_decimal_point_is_said_so() {
    let why = obj("comma.obj", "v 0,5 0 0\nv 1 0 0\nv 1 1 0\nf 1 2 3\n").unwrap_err();
    assert!(why.contains("decimal point"), "{why}");
    plain(&why);
}

#[test]
fn a_point_that_is_not_a_number_the_program_holds_is_refused_and_not_dropped() {
    for (name, bad) in [("nan.obj", "nan"), ("inf.obj", "inf"), ("huge.obj", "1e308")] {
        let why = obj(name, &format!("v 0 0 0\nv 1 0 0\nv 1 {bad} 0\nf 1 2 3\n")).unwrap_err();
        assert!(why.contains("not a number the program holds"), "{name}: {why}");
        plain(&why);
    }
}

#[test]
fn a_point_no_face_uses_is_left_out_of_the_extent_and_counted() {
    let body = obj("unused.obj", "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 5000 5000 5000\nv 7 7 7\nf 1 2 3\n").unwrap();
    assert_eq!(body.unused, 2);
    assert_eq!(body.extent(), [1.0, 1.0, 0.0]);
}

#[test]
fn a_negative_index_counts_as_the_point_it_names() {
    let body = obj("negative.obj", "v 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\n").unwrap();
    assert_eq!(body.unused, 0);
}

#[test]
fn a_step_file_cut_short_is_refused_in_a_persons_words_with_the_readers_message_in_brackets() {
    let why = read_apart(&reader(), &file("cut-short.step"), Format::Step, Limits::default()).unwrap_err();
    assert!(why.starts_with("the file is not a whole STEP file, or it is damaged: export it again from the program that made it ("), "{why}");
    assert!(why.ends_with(')'), "{why}");
    assert!(!why.contains('\n'), "{why}");
    plain(&why);
}

#[test]
fn a_step_face_that_points_to_nothing_leaves_the_extent_not_to_be_vouched_for() {
    let text = std::fs::read_to_string(file("base-box.step")).unwrap();
    let broken = text.replacen("CLOSED_SHELL('',(#17,", "CLOSED_SHELL('',(#99999,#17,", 1);
    assert_ne!(text, broken);
    let body = read_here(&made("dangling.step", &broken), Format::Step).unwrap();
    assert!(body.unmeshed > 0, "{body:?}");
}

#[test]
fn a_step_file_whole_has_nothing_unread() {
    for name in ["base-box.step", "hinge-leaf.step", "base-box-inch.step"] {
        let body = read_here(&file(name), Format::Step).unwrap();
        assert_eq!(body.unmeshed, 0, "{name}");
    }
}

#[test]
fn a_reader_that_ends_any_other_way_says_it_stopped_and_names_nothing_of_the_program() {
    for script in ["exit 3", "echo \"thread 'main' panicked at src/step.rs:12\" >&2; exit 101", "echo not-an-answer", "kill -9 $$"] {
        let program = Program { exe: PathBuf::from("/bin/sh"), lead: vec![OsString::from("-c"), OsString::from(script), OsString::from("reader")] };
        let why = read_apart(&program, &file("range-hood.obj"), Format::Obj, Limits::default()).unwrap_err();
        assert_eq!(why, "the reader stopped without an answer: the file was not read", "{script}");
    }
}
