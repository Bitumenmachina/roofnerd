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

// ---------------------------------------------------------------- the second judgment (call 312, contract 301F1b-fix2)

/// A made-up file written into the test's folder.
fn write(dir: &Path, name: &str, bytes: &[u8]) -> String {
    let file = dir.join(name);
    std::fs::write(&file, bytes).unwrap();
    file.to_str().unwrap().to_string()
}

fn import_at(dir: &Path, file: &str, more: &[&str]) -> (bool, String) {
    let mut args = vec!["import", "maker-model", "j.json", file];
    args.extend_from_slice(more);
    run(dir, &args)
}

/// The height of an item, in inches, as the reply shows it.
fn inches_of(said: &str, start: &str) -> f64 {
    let line = line_of(said, start);
    line.split_whitespace().nth(2).unwrap().parse::<f64>().unwrap_or_else(|_| panic!("no figure in {line:?}"))
}

#[test]
fn n1_one_context_listing_two_different_length_units_gives_no_size_and_names_both() {
    let dir = folder("n1");
    let text = std::fs::read_to_string(demo("base-box-inch.step")).unwrap();
    for (name, list, both) in [("inch-mm.step", "((#351,#346,#347,#348))", "(inches and millimetres)"), ("mm-inch.step", "((#346,#351,#347,#348))", "(millimetres and inches)")] {
        let file = write(&dir, name, text.replace("((#351,#347,#348))", list).as_bytes());
        let (ok, said) = import_at(&dir, &file, &["--as", "furnishing"]);
        assert!(ok, "{said}");
        for size in ["? width", "? depth", "? height"] {
            assert!(line_of(&said, size).contains(&format!("names two different length units {both}")), "{said}");
        }
        assert!(!said.contains("~ width"), "{said}");
        assert!(!said.contains("the file states inches") && !said.contains("the file states millimetres"), "{said}");
    }
}

#[test]
fn n4_an_obj_file_with_the_three_bytes_a_windows_editor_writes_first_reads_as_without_them() {
    let dir = folder("n4");
    // two-boxes.obj with its notes left out and its first object named after its points, so that the three bytes stand before a point.
    let mut text = String::new();
    let mut named = false;
    for line in std::fs::read_to_string(demo("two-boxes.obj")).unwrap().lines() {
        if line.starts_with('#') || line == "o left" {
            continue;
        }
        if line.starts_with("f ") && !named {
            text.push_str("o left\n");
            named = true;
        }
        text.push_str(line);
        text.push('\n');
    }
    assert!(text.starts_with("v 0 0 0\n"));
    let mut marked = b"\xEF\xBB\xBF".to_vec();
    marked.extend_from_slice(text.as_bytes());
    let file = write(&dir, "two-boxes-bom.obj", &marked);
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file holds 2 objects, and the sizes are of the box round all of them"), "{said}");
    assert!(line_of(&said, "~ width").contains("110 in"), "{said}");
    assert!(line_of(&said, "~ depth").contains("10 in"), "{said}");
    assert!(line_of(&said, "~ height").contains("10 in"), "{said}");
    assert!(!said.contains("no face uses"), "{said}");
    // And a STEP file so marked.
    let mut step = b"\xEF\xBB\xBF".to_vec();
    step.extend_from_slice(&std::fs::read(demo("base-box.step")).unwrap());
    let file = write(&dir, "base-box-bom.step", &step);
    let (ok, said) = import_at(&dir, &file, &["--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file states millimetres") && line_of(&said, "~ width").contains("23.622 in"), "{said}");
    let (_, kind) = run(&dir, &["kind", &file]);
    assert!(kind.contains("base-box-bom.step: a maker's model"), "{kind}");
}

#[test]
fn n5_a_points_fourth_number_is_not_used_and_is_said() {
    let dir = folder("n5");
    let faces = "f 1 2 3\nf 1 3 4\nf 5 6 7\nf 5 7 8\nf 1 2 6\nf 1 6 5\nf 4 3 7\nf 4 7 8\n";
    // A wedge of four points, the last written with a fourth number, 2 (call 312, as ruled after the build): divided by it, the width read 5 in.
    let file = write(&dir, "weight.obj", b"v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0 2\nf 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n");
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    for size in ["~ width", "~ depth", "~ height"] {
        assert!(line_of(&said, size).contains("10 in"), "{said}");
    }
    // Call 314, T4: the words were "1 point carries a weight that is not used".
    assert!(said.contains("1 point has a fourth number, which is not used"), "{said}");
    // A colour after a point is not read, and is not a weight.
    let c = " 0.5 0.5 0.5 1";
    let file = write(&dir, "colour.obj", format!("v 0 0 0{c}\nv 10 0 0{c}\nv 10 10 0{c}\nv 0 10 0{c}\nv 0 0 10{c}\nv 10 0 10{c}\nv 10 10 10{c}\nv 0 10 10{c}\n{faces}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Colour"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("10 in") && !said.contains("fourth number"), "{said}");
}

#[test]
fn n8_a_step_file_in_metres_is_read_to_within_a_tenth_of_a_millimetre() {
    let dir = folder("n8");
    let (ok, said) = import(&dir, "hinge-leaf-m.step", &["--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file states metres"), "{said}");
    // Each size on a curve is the hand figure to within what is promised, 0.1 mm = 0.004 in, as a number (call 312, as ruled after the build).
    for (size, hand) in [("~ width", 3.937), ("~ depth", 1.7717), ("~ height", 0.3937)] {
        let got = inches_of(&said, size);
        assert!((got - hand).abs() <= 0.004, "{size} {got} in is not within 0.004 in of {hand}: {said}");
    }
    for size in ["~ width", "~ depth", "~ height"] {
        assert!(line_of(&said, size).contains("curves read to within 0.1 mm"), "{said}");
    }
    // A file in inches says the same tenth of a millimetre, not a tenth of an inch.
    let (ok, said) = import(&dir, "base-box-inch.step", &["--as", "furnishing", "--name", "Inch box"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("curves read to within 0.1 mm") && !said.contains("0.1 in"), "{said}");
}

#[test]
fn n7_a_file_that_is_not_what_its_ending_says_is_refused_in_the_words_kind_gives_it() {
    let dir = folder("n7");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let step_as_obj = write(&dir, "base-box.obj", &std::fs::read(demo("base-box.step")).unwrap());
    let obj_as_step = write(&dir, "two-boxes.step", &std::fs::read(demo("two-boxes.obj")).unwrap());
    for file in [&step_as_obj, &obj_as_step] {
        let (ok, said) = import_at(&dir, file, &["--as", "fixture", "--unit", "in"]);
        assert!(!ok, "{said}");
        let (_, kind) = run(&dir, &["kind", file]);
        let why = kind.trim().split(": not read: ").nth(1).unwrap_or_else(|| panic!("{kind}"));
        assert!(why.starts_with("the file is not what its ending says"), "{kind}");
        assert!(said.contains(why), "{said}\nagainst {kind}");
        assert!(!said.contains("IFC") && !said.contains("no faces"), "{said}");
        assert_eq!(before, std::fs::read(dir.join("j.json")).unwrap());
    }
}

#[test]
fn n2_a_step_unit_named_inches_is_the_inch() {
    let dir = folder("n2");
    let text = std::fs::read_to_string(demo("base-box-inch.step")).unwrap().replace("CONVERSION_BASED_UNIT('INCH',", "CONVERSION_BASED_UNIT('INCHES',");
    let file = write(&dir, "inches.step", text.as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file states inches") && line_of(&said, "~ width").contains("600 in"), "{said}");
}

#[test]
fn n3_a_step_file_that_states_no_unit_says_so_and_takes_the_persons_unit() {
    let dir = folder("n3");
    let text = std::fs::read_to_string(demo("base-box.step"))
        .unwrap()
        .replace("#346 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) );", "#346 = ( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) );")
        .replace("((#346,#347,#348))", "((#347,#348))");
    let file = write(&dir, "no-unit.step", text.as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(said.contains("no unit stated") && line_of(&said, "? width").contains("the file states no unit"), "{said}");
    assert!(said.contains("600 x 500 x 850 in the file's own numbers"), "{said}");
    assert!(!said.contains("could not be found"), "{said}");
    let (ok, said) = import_at(&dir, &file, &["--as", "furnishing", "--unit", "mm", "--name", "Said in mm"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("23.622 in"), "{said}");
    assert!(line_of(&said, "~ width").contains("the unit (mm) was said by the person, not by the file"), "{said}");
    assert!(line_of(&said, "~ width").contains("curves read to within 0.1 mm"), "{said}");
}

#[test]
fn n6_unit_and_up_take_their_word_in_any_letter_case() {
    let dir = folder("n6");
    let (ok, said) = import(&dir, "range-hood.obj", &["--as", "equipment", "--unit", "CM", "--up", "Y"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("30 in") && line_of(&said, "~ height").contains("18 in"), "{said}");
    assert!(said.contains("taken as standing on y"), "{said}");
    for (word, name) in [("inches", "Hood in inches"), ("IN", "Hood IN"), ("Feet", "Hood in feet")] {
        let (ok, said) = import(&dir, "range-hood.obj", &["--as", "equipment", "--unit", word, "--name", name]);
        assert!(ok, "{word}: {said}");
    }
    let (ok, said) = import(&dir, "range-hood.obj", &["--as", "equipment", "--unit", "yd", "--name", "Hood in yards"]);
    assert!(!ok && said.contains("the unit is in, ft, mm, cm or m"), "{said}");
}

#[test]
fn n9_a_body_more_than_a_job_can_hold_is_refused_naming_the_file_and_the_unit() {
    let dir = folder("n9");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let faces = "f 1 2 3\nf 1 3 4\n";
    for (name, far) in [("huge.obj", "1e30"), ("far.obj", "20000000")] {
        let file = write(&dir, name, format!("v 0 0 0\nv {far} 0 0\nv {far} 10 0\nv 0 10 0\n{faces}").as_bytes());
        let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
        assert!(!ok, "{said}");
        assert!(said.contains(name), "{said}");
        assert!(said.contains("more than a job can hold (1,000,000 ft)") && said.contains(" in ") && said.contains("check the unit"), "{said}");
        assert!(!said.contains("the new item width"), "{said}");
        assert_eq!(before, std::fs::read(dir.join("j.json")).unwrap());
    }
    // 10,000,000 in is 833,333 ft: a job holds it.
    let file = write(&dir, "long.obj", format!("v 0 0 0\nv 10000000 0 0\nv 10000000 10 0\nv 0 10 0\n{faces}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
}

// ---------------------------------------------------------------- the third judgment (call 314, contract 301F1b-fix3)

const WEDGE_FACES: &str = "f 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\n";

/// Each size Unknown, each saying how many lines were not read and quoting the first with its line number.
fn not_read(said: &str, lines: &str, first: &str) {
    for size in ["? width", "? depth", "? height"] {
        let why = line_of(said, size);
        assert!(why.contains(lines) && why.contains(first), "{size}: {said}");
    }
    assert!(!said.contains("~ width") && !said.contains("~ depth") && !said.contains("~ height"), "{said}");
}

#[test]
fn t1_a_line_obj_does_not_have_leaves_the_sizes_unknown_and_is_quoted_with_its_line_number() {
    let dir = folder("t1");
    // Step 19: the wedge's far point written with a capital, and a fifth point after it so that every face still finds a point.
    let file = write(&dir, "upper.obj", format!("v 0 0 0\nv 0 10 0\nv 0 0 10\nV 500 0 0\nv 1 0 0\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    not_read(&said, "1 line of the file was not read", "line 4: \"V 500 0 0\"");
    // The same with the three bytes a Windows editor writes first standing in the middle of the file (two files joined), and with no space.
    for (name, far) in [("mark.obj", "\u{feff}v -500 0 0"), ("nospace.obj", "v-500 0 0"), ("vv.obj", "vv -500 0 0")] {
        let file = write(&dir, name, format!("v 0 0 0\nv 0 10 0\nv 0 0 10\n{far}\nv 1 1 1\n{WEDGE_FACES}").as_bytes());
        let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", name]);
        assert!(ok, "{name}: {said}");
        not_read(&said, "1 line of the file was not read", "line 4");
    }
    // A point lost so that a face names a point the file does not have: not refused for that, the line is the cause.
    let file = write(&dir, "short.obj", format!("v 0 0 0\nv 0 10 0\nv 0 0 10\n\u{feff}v 100 0 0\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Short"]);
    assert!(ok, "{said}");
    not_read(&said, "1 line of the file was not read", "line 4");
    // Two lines, the first quoted, cut to 40 characters.
    let long = format!("xyz {}", "9".repeat(60));
    let file = write(&dir, "two.obj", format!("v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0\n{long}\nQ 1\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Two lines"]);
    assert!(ok, "{said}");
    not_read(&said, "2 lines of the file were not read", &format!("line 5: \"{}", &long[..40]));
    assert!(!said.contains(&long[..41]), "{said}");
    // Words OBJ has, comments, empty lines and a line that begins with a tab are read as before.
    let file = write(&dir, "words.obj", format!("# a note\n\nmtllib none.mtl\no wedge\ng part\ns off\nusemtl steel\nv 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0\nvt 0 0\nvn 0 0 1\ncstype bspline\n\t{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Words"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("10 in") && !said.contains("not read ("), "{said}");
    assert!(!said.contains("was not read") && !said.contains("were not read"), "{said}");
}

#[test]
fn t2_every_unit_a_context_names_is_named_each_once() {
    let dir = folder("t2");
    let text = std::fs::read_to_string(demo("base-box-inch.step")).unwrap();
    let cm = "#9998 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.) );\n";
    let three = text.replace("((#351,#347,#348))", "((#351,#346,#9998,#346,#347,#348))").replacen("#346 = ", &format!("{cm}#346 = "), 1);
    let file = write(&dir, "three.step", three.as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "furnishing"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "? width").contains("names three different length units (inches, millimetres and centimetres)"), "{said}");
}

#[test]
fn t3_a_fourth_word_that_is_not_a_number_is_a_line_not_read() {
    let dir = folder("t3");
    for (name, fourth) in [("x.obj", "x"), ("nan.obj", "nan"), ("inf.obj", "inf")] {
        let file = write(&dir, name, format!("v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0 {fourth}\n{WEDGE_FACES}").as_bytes());
        let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", name]);
        assert!(ok, "{name}: {said}");
        not_read(&said, "1 line of the file was not read", &format!("line 4: \"v 10 0 0 {fourth}\""));
        assert!(!said.contains("fourth number"), "{name}: {said}");
    }
}

#[test]
fn t4_points_with_a_fourth_number_are_counted_in_a_builders_words() {
    let dir = folder("t4");
    let file = write(&dir, "all.obj", format!("v 0 0 0 2\nv 0 10 0 2\nv 0 0 10 2\nv 10 0 0 2\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    assert!(said.contains("4 points have a fourth number, which is not used") && !said.contains("carry a weight"), "{said}");
    // (The reply's standing line "its weight, its material, its price ... are not read" is the item's weight, not a point's.)
}

#[test]
fn t5_a_file_whose_ending_lies_is_told_what_to_do() {
    let dir = folder("t5");
    let step_as_obj = write(&dir, "base-box.obj", &std::fs::read(demo("base-box.step")).unwrap());
    let (ok, said) = import_at(&dir, &step_as_obj, &["--as", "fixture", "--unit", "in"]);
    assert!(!ok);
    assert!(said.trim_end().ends_with("save it again as an OBJ or a STEP file, or give it the ending of what it is"), "{said}");
    let (_, kind) = run(&dir, &["kind", &step_as_obj]);
    assert!(!kind.contains("save it again"), "{kind}");
}

// ---------------------------------------------------------------- the fourth judgment (call 316)

/// Width, depth and height each 10 in, Assumed, and no word of a line not read.
fn ten_each(said: &str, name: &str) {
    for size in ["~ width", "~ depth", "~ height"] {
        assert!(line_of(said, size).contains("10 in"), "{name} {size}: {said}");
    }
    assert!(!said.contains("not read ("), "{name}: {said}");
    assert!(!said.contains("was not read") && !said.contains("were not read"), "{name}: {said}");
}

#[test]
fn u1_a_line_with_no_character_that_shows_is_an_empty_line() {
    let dir = folder("u1");
    let points = "v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0\n";
    // The end-of-file mark of old DOS programs, a form feed, a vertical tab, a byte of nothing, a next-line mark, a space of no width,
    // a no-break space: each on a line of its own after the faces.
    for (name, mark) in [("ctrlz.obj", "\u{1a}"), ("ff.obj", "\u{c}"), ("vtab.obj", "\u{b}"), ("nul.obj", "\u{0}"), ("nel.obj", "\u{85}"), ("zw.obj", "\u{200b}"), ("nbsp.obj", "\u{a0}")] {
        let file = write(&dir, name, format!("{points}{WEDGE_FACES}{mark}\n").as_bytes());
        let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", name]);
        assert!(ok, "{name}: {said}");
        ten_each(&said, name);
    }
    // The mark at the end of the last line of text, with no line end after it.
    let file = write(&dir, "tail.obj", format!("{points}f 1 2 3\nf 1 2 4\nf 1 3 4\nf 2 3 4\u{1a}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Tail"]);
    assert!(ok, "{said}");
    ten_each(&said, "tail.obj");
    // A point behind such a character is still a line not read: the point is lost, and no size is given.
    let file = write(&dir, "behind.obj", format!("v 0 0 0\nv 0 10 0\nv 0 0 10\n\u{a0}v 500 0 0\nv 1 0 0\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Behind"]);
    assert!(ok, "{said}");
    not_read(&said, "1 line of the file was not read", "line 4");
    // U2: the quote says a character in it does not show.
    assert!(line_of(&said, "? width").contains("with a character in it that does not show"), "{said}");
}

#[test]
fn u3_a_carriage_return_alone_ends_a_line() {
    let dir = folder("u3");
    let file = write(&dir, "cr.obj", b"v 0 0 0\rv 0 10 0\rv 0 0 10\rv 10 0 0\rf 1 2 3\rf 1 2 4\rf 1 3 4\rf 2 3 4\r");
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    ten_each(&said, "cr.obj");
    // A line not read in such a file is counted by its own lines.
    let file = write(&dir, "cr-upper.obj", b"v 0 0 0\rv 0 10 0\rv 0 0 10\rV 500 0 0\rv 1 0 0\rf 1 2 3\rf 1 2 4\rf 1 3 4\rf 2 3 4\r");
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Upper"]);
    assert!(ok, "{said}");
    not_read(&said, "1 line of the file was not read", "line 4: \"V 500 0 0\"");
}

#[test]
fn u5_the_first_is_said_only_where_there_are_more_lines_than_one() {
    let dir = folder("u5");
    let file = write(&dir, "one.obj", format!("v 0 0 0\nv 0 10 0\nv 0 0 10\nV 500 0 0\nv 1 0 0\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "? width").contains("1 line of the file was not read (line 4: \"V 500 0 0\")"), "{said}");
    assert!(!said.contains("the first"), "{said}");
    let file = write(&dir, "two.obj", format!("v 0 0 0\nv 0 10 0\nv 0 0 10\nv 10 0 0\nQ 1\nR 2\n{WEDGE_FACES}").as_bytes());
    let (ok, said) = import_at(&dir, &file, &["--as", "fixture", "--unit", "in", "--name", "Two"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "? width").contains("2 lines of the file were not read (the first, line 5: \"Q 1\")"), "{said}");
}
