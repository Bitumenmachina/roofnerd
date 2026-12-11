//! A maker's OBJ or STEP model imported as an item, as the judgment of call 310 held it (contract 301F1b-fix): what a person is told, at
//! the command line, over the made-up files of demos/maker-shape/.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_plumbline")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("plumbline-makershape-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, &["new", "j.json", "A job (not a real one)"]);
    dir
}

fn demo(name: &str) -> String {
    format!("{}/../../demos/maker-shape/{name}", env!("CARGO_MANIFEST_DIR"))
}

fn import(dir: &Path, file: &str, more: &[&str]) -> (bool, String) {
    let file = demo(file);
    let mut args = vec!["import", "maker-model", "j.json", file.as_str()];
    args.extend_from_slice(more);
    run(dir, &args)
}

fn line_of<'a>(said: &'a str, start: &str) -> &'a str {
    said.lines().find(|l| l.trim_start().starts_with(start)).unwrap_or_else(|| panic!("no line begins {start:?}:\n{said}"))
}

#[test]
fn a_step_file_stated_in_inches_comes_in_as_inches() {
    let dir = folder("inch");
    let (ok, said) = import(&dir, "base-box-inch.step", &["--as", "furnishing", "--name", "Inch box"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file states inches"), "{said}");
    assert!(line_of(&said, "~ width").contains("600 in"), "{said}");
    assert!(line_of(&said, "~ depth").contains("500 in"), "{said}");
    assert!(line_of(&said, "~ height").contains("850 in"), "{said}");
    assert!(!said.contains("states millimetres"), "{said}");
}

#[test]
fn a_unit_not_read_is_said_in_words_in_the_head_and_in_the_reasons() {
    let dir = folder("km");
    let text = std::fs::read_to_string(demo("base-box.step")).unwrap().replace("SI_UNIT(.MILLI.,.METRE.)", "SI_UNIT(.KILO.,.METRE.)");
    let file = dir.join("km.step");
    std::fs::write(&file, text).unwrap();
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", file.to_str().unwrap(), "--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file states a length unit that is not read (kilometres)"), "{said}");
    assert!(!said.contains("no unit stated"), "{said}");
    for raw in ["SI_UNIT", "LENGTH_UNIT", "#346"] {
        assert!(!said.contains(raw), "{raw} in {said}");
    }
    let (bad, why) = run(&dir, &["import", "maker-model", "j.json", file.to_str().unwrap(), "--as", "furnishing", "--name", "Again", "--unit", "in"]);
    assert!(!bad && why.contains("--unit is for a file that states no unit") && why.contains("kilometres") && !why.contains("SI_UNIT"), "{why}");
}

#[test]
fn several_objects_are_said_and_the_sizes_are_of_the_box_round_all_of_them() {
    let dir = folder("two");
    let (ok, said) = import(&dir, "two-boxes.obj", &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file holds 2 objects, and the sizes are of the box round all of them"), "{said}");
    assert!(line_of(&said, "~ width").contains("110 in"), "{said}");
    let (_, one) = import(&dir, "range-hood.obj", &["--as", "equipment", "--unit", "cm"]);
    assert!(!one.contains("box round all of them"), "{one}");
}

#[test]
fn a_flat_body_keeps_the_two_sizes_it_has_and_names_the_direction_it_is_flat_in() {
    let dir = folder("flat");
    let (ok, said) = import(&dir, "flat-sheet.obj", &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("10 in"), "{said}");
    assert!(line_of(&said, "~ depth").contains("20 in"), "{said}");
    let height = line_of(&said, "? height");
    assert!(height.contains("flat in that direction (the file's z)"), "{said}");
    assert!(said.contains("Without all three sizes it has no shape"), "{said}");
}

#[test]
fn which_way_is_up_is_said_above_the_sizes() {
    let dir = folder("up");
    let (ok, said) = import(&dir, "range-hood.obj", &["--as", "equipment", "--unit", "cm"]);
    assert!(ok, "{said}");
    let (taken, width) = (said.find("taken as standing on z").expect("no line says which way is up"), said.find("~ width").unwrap());
    assert!(taken < width, "{said}");
}

#[test]
fn a_size_from_a_step_file_says_how_near_a_curve_is_read() {
    let dir = folder("curves");
    let (ok, said) = import(&dir, "hinge-leaf.step", &["--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("curves read to within 0.1 mm"), "{said}");
    let (_, obj) = import(&dir, "range-hood.obj", &["--as", "equipment", "--unit", "cm"]);
    assert!(!obj.contains("curves read"), "{obj}");
}

#[test]
fn a_refusal_is_a_plain_line_and_the_job_is_as_it_was() {
    let dir = folder("refused");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (ok, said) = import(&dir, "cut-short.step", &["--as", "furnishing"]);
    assert!(!ok);
    assert!(said.contains("the file is not a whole STEP file, or it is damaged: export it again from the program that made it ("), "{said}");
    for bad in ["monstertruck", "Parse(", "TokenizeFailed", "exit status"] {
        assert!(!said.contains(bad), "{bad} in {said}");
    }
    assert_eq!(before, std::fs::read(dir.join("j.json")).unwrap());
}

#[test]
fn as_with_a_flag_after_it_says_what_as_takes() {
    let dir = folder("as");
    let (ok, said) = import(&dir, "range-hood.obj", &["--as", "--unit", "in"]);
    assert!(!ok);
    assert!(said.contains("--as takes a word after it: fixture, equipment or furnishing"), "{said}");
    assert!(!said.contains("the table's file"), "{said}");
}

#[test]
fn a_name_on_a_model_written_as_ifc_is_refused_with_its_reason() {
    let dir = folder("ifc");
    let ifc = format!("{}/../../demos/maker-model/nl-2018.ifc", env!("CARGO_MANIFEST_DIR"));
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", &ifc, "--name", "Basin"]);
    assert!(!ok);
    assert!(said.contains("--name is for an OBJ file or a STEP file: a model written as IFC names its own things"), "{said}");
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", &ifc, "--unit", "in"]);
    assert!(!ok && said.contains("a model written as IFC states its own unit"), "{said}");
}

#[test]
fn a_point_no_face_uses_is_said() {
    let dir = folder("unused");
    let file = dir.join("stray.obj");
    std::fs::write(&file, "v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nv 5000 5000 5000\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n").unwrap();
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", file.to_str().unwrap(), "--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    assert!(said.contains("1 point no face uses is left out of the extent"), "{said}");
    assert!(line_of(&said, "~ width").contains("1 in"), "{said}");
}
