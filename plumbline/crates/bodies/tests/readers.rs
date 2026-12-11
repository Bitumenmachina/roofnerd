//! Each reader on the made-up files of `demos/maker-shape/`: the extent to 0.01 of the file's unit, the counts, the unit, the refusal of
//! a broken file; and the reader run apart under a limit, a stopped reader said so (the limit set small for the test).

use std::path::PathBuf;
use std::time::Duration;

use plumbline_bodies::{format_of, read_apart, read_here, step_schema, Format, Limits, Program, Unit};

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demos/maker-shape").join(name)
}

fn near(a: [f64; 3], b: [f64; 3]) {
    for i in 0..3 {
        assert!((a[i] - b[i]).abs() <= 0.01, "{a:?} is not {b:?} to 0.01");
    }
}

fn reader() -> Program {
    Program { exe: PathBuf::from(env!("CARGO_BIN_EXE_plumbline-body-reader")), lead: Vec::new() }
}

#[test]
fn an_obj_gives_its_extent_its_triangles_and_no_unit() {
    let body = read_here(&file("range-hood.obj"), Format::Obj).unwrap();
    near(body.extent(), [76.2, 45.72, 50.8]);
    assert_eq!(body.triangles, 12);
    assert_eq!(body.unit, None);
    assert_eq!(body.unit_unread, None);
}

#[test]
fn a_step_box_gives_its_extent_its_unit_and_its_counts() {
    let body = read_here(&file("base-box.step"), Format::Step).unwrap();
    near(body.extent(), [600.0, 500.0, 850.0]);
    assert_eq!(body.unit, Some(Unit::Mm));
    assert_eq!((body.solids, body.faces, body.unmeshed), (1, 6, 0));
    assert!(body.triangles >= 12);
}

#[test]
fn a_step_part_with_arcs_is_read_in_all_its_faces() {
    let body = read_here(&file("hinge-leaf.step"), Format::Step).unwrap();
    near(body.extent(), [100.0, 45.0, 10.0]);
    assert_eq!(body.unit, Some(Unit::Mm));
    assert_eq!((body.solids, body.faces, body.unmeshed), (1, 12, 0));
}

#[test]
fn a_step_file_cut_short_is_refused_in_the_readers_own_words() {
    let why = read_here(&file("cut-short.step"), Format::Step).unwrap_err();
    assert!(why.starts_with("the file is not a whole STEP file, or it is damaged: "), "{why}");
}

#[test]
fn a_file_that_is_no_obj_is_refused_in_the_readers_own_words() {
    let dir = std::env::temp_dir().join(format!("bodies-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let broken = dir.join("broken.obj");
    std::fs::write(&broken, "v 1 two 3\nf 1 2 3\n").unwrap();
    let why = read_here(&broken, Format::Obj).unwrap_err();
    assert!(why.contains("numbers are written with a decimal point") && why.ends_with("(position parse error)"), "{why}");
    let empty = dir.join("empty.obj");
    std::fs::write(&empty, "# nothing\n").unwrap();
    assert!(read_here(&empty, Format::Obj).unwrap_err().contains("no body"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_a_file_is_is_told_by_its_ending_and_its_header() {
    let obj = std::fs::read(file("range-hood.obj")).unwrap();
    let step = std::fs::read(file("base-box.step")).unwrap();
    assert_eq!(format_of("range-hood.obj", &obj), Some(Format::Obj));
    assert_eq!(format_of("base-box.step", &step), Some(Format::Step));
    assert_eq!(format_of("a-name-with-no-ending", &step), Some(Format::Step));
    assert!(step_schema(&step).unwrap().contains("AUTOMOTIVE_DESIGN"));
    let ifc = b"ISO-10303-21;\nHEADER;\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\nENDSEC;\nEND-ISO-10303-21;\n";
    assert_eq!(step_schema(ifc).as_deref(), Some("IFC4"));
    assert_eq!(format_of("x.ifc", ifc), None);
    assert_eq!(format_of("x.step", ifc), None);
    assert_eq!(format_of("notes.txt", b"hello"), None);
}

#[test]
fn run_apart_a_reader_gives_what_it_gives_here() {
    let here = read_here(&file("hinge-leaf.step"), Format::Step).unwrap();
    let apart = read_apart(&reader(), &file("hinge-leaf.step"), Format::Step, Limits::default()).unwrap();
    assert_eq!(here, apart);
    let obj = read_apart(&reader(), &file("range-hood.obj"), Format::Obj, Limits::default()).unwrap();
    assert_eq!(obj.triangles, 12);
}

#[test]
fn run_apart_a_reader_that_fails_says_in_its_own_words() {
    let why = read_apart(&reader(), &file("cut-short.step"), Format::Step, Limits::default()).unwrap_err();
    assert!(why.starts_with("the file is not a whole STEP file, or it is damaged: "), "{why}");
}

#[test]
fn a_reader_stopped_at_its_limit_on_time_is_said_so() {
    let limits = Limits { time: Duration::from_millis(1), ..Limits::default() };
    let why = read_apart(&reader(), &file("hinge-leaf.step"), Format::Step, limits).unwrap_err();
    assert_eq!(why, "the reader was stopped at its limit on time (1 ms): the file was not read");
}

#[test]
fn a_reader_stopped_at_its_limit_on_memory_is_said_so() {
    // Room enough for the process to start and not for the reading.
    let limits = Limits { memory: 24 * 1024 * 1024, ..Limits::default() };
    let why = read_apart(&reader(), &file("hinge-leaf.step"), Format::Step, limits).unwrap_err();
    assert_eq!(why, "the reader was stopped at its limit on memory (24 MB): the file was not read");
}
