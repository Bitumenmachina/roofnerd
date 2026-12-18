//! A maker's DWG model imported as an item (call 320, piece F1c): what a person is told and what the job holds, at the command line,
//! over the made-up files of demos/maker-dwg/.

use std::path::{Path, PathBuf};
use std::process::Command;

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_plumbline")).current_dir(dir).args(args).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("plumbline-makerdwg-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    run(&dir, &["new", "j.json", "A job (not a real one)"]);
    dir
}

fn demo(name: &str) -> String {
    format!("{}/../../demos/maker-dwg/{name}", env!("CARGO_MANIFEST_DIR"))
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

/// One of an item's sizes as the saved job holds it: the job names the item's path under its name, and the item holds its sizes.
fn size_in_job(dir: &Path, item: &str, what: &str) -> serde_json::Value {
    let job: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("j.json")).unwrap()).unwrap();
    let rows = job["data"].as_array().expect("the job's rows");
    let path = rows.iter().find_map(|r| r["children"][item].as_str()).unwrap_or_else(|| panic!("no item {item} in the job"));
    let row = rows.iter().find(|r| r["path"] == path).unwrap_or_else(|| panic!("no row {path}"));
    row["attributes"]["pl::item"][what].clone()
}

#[test]
fn each_size_is_assumed_and_names_the_file_the_extent_and_the_unit() {
    let dir = folder("assumed");
    let (ok, said) = import(&dir, "box-faces-mm.dwg", &["--as", "fixture", "--name", "Box, metric"]);
    assert!(ok, "{said}");
    assert!(said.contains("box-faces-mm.dwg: a maker's model (DWG saved as AutoCAD 2018, the file states millimetres): 1 item made"), "{said}");
    for (what, shown, axis) in [("width", "24.0157 in", "across (the file's x)"), ("depth", "17.9921 in", "front to back (the file's y)"), ("height", "34.4882 in", "up (the file's z)")] {
        let line = line_of(&said, &format!("~ {what}"));
        assert!(line.contains(shown) && line.contains(&format!("box-faces-mm.dwg: the extent of its body, {axis}; the file states millimetres")), "{line}");
        let size = size_in_job(&dir, "Box, metric", what);
        assert_eq!(size["status"], "Assumed", "{size}");
        assert!(size["source"].as_str().unwrap().contains("box-faces-mm.dwg: the extent of its body"), "{size}");
    }
    assert!(!said.contains("curves read"), "{said}");
}

#[test]
fn a_solid_and_a_mesh_of_2000_leave_each_size_unknown_and_say_why() {
    let dir = folder("unknown");
    let (ok, said) = import(&dir, "solid-body.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    for what in ["width", "depth", "height"] {
        assert!(line_of(&said, &format!("? {what}")).ends_with("1 solid not read: export the model as STEP or OBJ"), "{said}");
        let size = size_in_job(&dir, "solid-body", what);
        assert_eq!(size["status"], "Unknown", "{size}");
        assert!(size["source"].as_str().unwrap().contains("1 solid not read"), "{size}");
    }
    let (ok, said) = import(&dir, "mesh-ac1015.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    for what in ["width", "depth", "height"] {
        assert!(line_of(&said, &format!("? {what}")).ends_with("a mesh in a DWG saved as AutoCAD 2000 is not vouched for: save it as AutoCAD 2004 or later"), "{said}");
        assert_eq!(size_in_job(&dir, "mesh-ac1015", what)["status"], "Unknown");
    }
}

#[test]
fn the_bodies_alone_are_sized_and_what_is_left_out_is_said() {
    let dir = folder("notes");
    let (ok, said) = import(&dir, "box-with-notes.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ depth").contains("18 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
    assert!(said.contains("left out of its sizes: 2 lines, 1 circle, 1 text, 1 label and 1 construction line"), "{said}");
    let (ok, said) = import(&dir, "box-and-sheet.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(said.contains("1 layout sheet left out"), "{said}");
    let (ok, said) = import(&dir, "two-boxes.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(said.contains("the file holds 2 bodies, and the sizes are of the box round all of them"), "{said}");
}

#[test]
fn each_refusal_is_one_plain_line_and_the_job_is_as_it_was() {
    let dir = folder("refused");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    for (name, words) in [
        ("drawing-only.dwg", "the file is a drawing, not a model: 8 lines and 1 circle, and no body"),
        ("nothing-read.dwg", "nothing in the file was read"),
        ("cut-short.dwg", "the file is not a whole DWG file, or it is damaged: save it again from the program that made it ("),
    ] {
        let (ok, said) = import(&dir, name, &["--as", "fixture"]);
        assert!(!ok, "{name} was taken: {said}");
        assert!(said.contains(words), "{said}");
        for bad in ["cadkit", "entity", "polyface", "layout", "parse", "dwg."] {
            assert!(!said.to_lowercase().contains(bad), "{bad} in {said}");
        }
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before, "{name} changed the job");
    }
    let (ok, said) = import(&dir, "box-faces-in.dwg", &["--as", "fixture", "--unit", "mm"]);
    assert!(!ok && said.contains("--unit is for a file that states no unit, and this one states inches"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    let text = dir.join("plan.dwg");
    std::fs::write(&text, "A plan, written as text.\n").unwrap();
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", text.to_str().unwrap(), "--as", "fixture"]);
    assert!(!ok && said.contains("not read: the file is not what its ending says") && said.contains("save it again as a DWG file"), "{said}");
    assert!(!said.contains("IFC"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    let (_, kind) = run(&dir, &["kind", &demo("box-faces-in.dwg"), text.to_str().unwrap()]);
    assert!(kind.contains("box-faces-in.dwg: a maker's model"), "{kind}");
    assert!(kind.lines().any(|l| l.ends_with("plan.dwg: not read: the file is not what its ending says: it is not written as a DWG file")), "{kind}");
}

#[test]
fn what_is_not_shown_is_left_out_and_counted() {
    let dir = folder("hidden");
    let (ok, said) = import(&dir, "box-and-hidden.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ depth").contains("18 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
    assert!(said.contains("left out, on layers not shown: 7 faces"), "{said}");
    let (ok, said) = import(&dir, "block-tilted-away.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("74 1/2 in") && line_of(&said, "~ depth").contains("34 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
}

#[test]
fn a_block_is_shown_as_autocad_shows_it_and_a_body_none_of_which_is_shown_is_refused() {
    let dir = folder("blocks-hidden");
    let (ok, said) = import(&dir, "block-on-off-layer.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ depth").contains("18 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
    assert!(said.contains("left out, on layers not shown: 6 faces"), "{said}");
    let (ok, said) = import(&dir, "block-on-frozen-layer.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
    assert!(said.contains("left out, on layers not shown: 1 block"), "{said}");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let (ok, said) = import(&dir, "all-hidden.dwg", &["--as", "fixture"]);
    assert!(!ok, "{said}");
    assert!(said.trim_end().ends_with("all-hidden.dwg: nothing in the file is shown (left out, on layers not shown: 6 faces)"), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}

#[test]
fn no_wrong_size_is_given_as_right() {
    let dir = folder("no-wrong-size");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    for name in ["row-damaged.dwg", "row-damaged-2000.dwg"] {
        let (ok, said) = import(&dir, name, &["--as", "fixture"]);
        assert!(!ok, "{said}");
        assert!(said.trim_end().ends_with(&format!("{name}: the file is damaged (it fails its own check): save it again from the program that made it")), "{said}");
        assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before, "{name} changed the job");
    }
    let (ok, said) = import(&dir, "row.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("299 in") && line_of(&said, "~ depth").contains("1 in") && line_of(&said, "~ height").contains("1 in"), "{said}");
    assert!(said.contains("the file holds 150 bodies, and the sizes are of the box round all of them"), "{said}");
    for (name, left) in [("box-and-stray-face.dwg", "left out of its sizes: 1 face of no size"), ("box-and-stray-point.dwg", "left out of its sizes: 1 point no face uses")] {
        let (ok, said) = import(&dir, name, &["--as", "fixture"]);
        assert!(ok, "{said}");
        assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ depth").contains("18 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
        assert!(said.contains(left), "{said}");
    }
    let (ok, said) = import(&dir, "two-face-boxes.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("124 in"), "{said}");
    assert!(said.contains("the file holds 2 bodies, and the sizes are of the box round all of them"), "{said}");
    let (ok, said) = import(&dir, "box-and-xref.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    for what in ["? width", "? depth", "? height"] {
        assert!(line_of(&said, what).ends_with("1 xref not read: bind it in the CAD program and save"), "{said}");
    }
    assert!(!said.contains("~ width") && !said.contains("the sizes are of the box round all of them"), "{said}");
    assert_eq!(size_in_job(&dir, "box-and-xref", "width")["status"], "Unknown");
}

#[test]
fn the_two_readers_hold_one_figure_for_each_unit_both_read() {
    use plumbline_bodies::Unit;
    // Autodesk's codes for each unit (the plan reader's table, call 327 point 11).
    for (unit, code) in [(Unit::In, 1), (Unit::Ft, 2), (Unit::Mm, 4), (Unit::Cm, 5), (Unit::M, 6), (Unit::Yd, 10), (Unit::Dm, 14), (Unit::UsFt, 21)] {
        let plan = plumbline_plans::dxf::units_of(code).unwrap_or_else(|| panic!("the plan reader has no code {code}"));
        assert_eq!(unit.inches(), plan.inches, "{} against {}", unit.said(), plan.name);
    }
}

#[test]
fn the_words_of_call_327() {
    let dir = folder("words-327");
    let (ok, said) = import(&dir, "tiny.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    for (what, axis) in [("? width", "x"), ("? depth", "y"), ("? height", "z")] {
        assert!(line_of(&said, what).ends_with(&format!("its body is under 0.0001 in in that direction (the file's {axis})")), "{said}");
    }
    for name in ["box.pdf", "box"] {
        let copy = dir.join(name);
        std::fs::copy(demo("box-faces-in.dwg"), &copy).unwrap();
        let (_, kind) = run(&dir, &["kind", copy.to_str().unwrap()]);
        assert!(kind.trim_end().ends_with(&format!("{name}: a maker's model")), "{kind}");
        let label = format!("Box by the name {name}");
        let (ok, said) = run(&dir, &["import", "maker-model", "j.json", copy.to_str().unwrap(), "--as", "fixture", "--name", &label]);
        assert!(ok, "{said}");
        assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ depth").contains("18 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
    }
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let old = dir.join("old.dwg");
    std::fs::write(&old, b"AC1009\0\0\0\0\0\0\0\0").unwrap();
    let words = "the file is a DWG saved before AutoCAD Release 13, which is not read: save it as AutoCAD 2004 or later";
    let (_, kind) = run(&dir, &["kind", old.to_str().unwrap()]);
    assert!(kind.trim_end().ends_with(&format!("old.dwg: not read: {words}")), "{kind}");
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", old.to_str().unwrap(), "--as", "fixture"]);
    assert!(!ok && said.trim_end().ends_with(&format!("old.dwg: {words}")), "{said}");
    for (name, words) in [
        ("sheet-only.dwg", "nothing is in model space (1 layout sheet left out): put the body in model space in the CAD program and save"),
        ("lines-and-sheet-body.dwg", "the file is a drawing, not a model: 1 line, and no body (1 layout sheet left out)"),
    ] {
        let (ok, said) = import(&dir, name, &["--as", "fixture"]);
        assert!(!ok && said.trim_end().ends_with(&format!("{name}: {words}")), "{said}");
    }
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
    let (ok, said) = import(&dir, "hidden-face.dwg", &["--as", "fixture"]);
    assert!(ok && said.contains("left out, hidden: 1 face") && !said.contains("on layers not shown"), "{said}");
    let (ok, said) = import(&dir, "box-and-empty-mesh.dwg", &["--as", "fixture"]);
    assert!(ok && line_of(&said, "~ width").contains("24 in") && said.contains("left out of its sizes: 1 mesh of no size"), "{said}");
    let (ok, said) = import(&dir, "mesh-ac1015.dwg", &["--as", "fixture"]);
    assert!(ok && said.contains("1 mesh, not vouched for") && !said.contains("1 mesh read"), "{said}");
    for (name, unit) in [("box-yd.dwg", "yards"), ("box-dm.dwg", "decimetres"), ("box-usft.dwg", "US survey feet")] {
        let (ok, said) = import(&dir, name, &["--as", "fixture"]);
        assert!(ok, "{said}");
        assert!(line_of(&said, "~ width").contains("24 in") && line_of(&said, "~ depth").contains("18 in") && line_of(&said, "~ height").contains("34 1/2 in"), "{said}");
        assert!(line_of(&said, "~ width").ends_with(&format!("the file states {unit}")), "{said}");
    }
    let (ok, said) = import(&dir, "cut-past-model.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "? width").ends_with("1 damaged part of the file not read: save it again from the program that made it"), "{said}");
}

#[test]
fn what_the_second_judge_found() {
    let dir = folder("judge-331");
    let (ok, said) = import(&dir, "face-set-at-no-size.dwg", &["--as", "fixture"]);
    assert!(ok, "{said}");
    assert!(line_of(&said, "~ width").contains("24 in") && said.contains("left out of its sizes: 1 face of no size") && !said.contains("the file holds"), "{said}");
    let (ok, said) = import(&dir, "mesh-in-a-row.dwg", &["--as", "fixture"]);
    assert!(ok && line_of(&said, "~ width").contains("84 in") && said.contains("the file holds 3 bodies, and the sizes are of the box round all of them"), "{said}");
    let (ok, said) = import(&dir, "mesh-face-no-point.dwg", &["--as", "fixture"]);
    assert!(ok && line_of(&said, "? width").ends_with("1 damaged part of the file not read: save it again from the program that made it"), "{said}");
    let before = std::fs::read(dir.join("j.json")).unwrap();
    let mut later = b"AC1099".to_vec();
    later.extend_from_slice(&std::fs::read(demo("box-faces-in.dwg")).unwrap()[6..]);
    let file = dir.join("later.dwg");
    std::fs::write(&file, later).unwrap();
    let words = "the file is a DWG saved in a year that is not read (AC1099): save it as AutoCAD 2004 or later";
    let (_, kind) = run(&dir, &["kind", file.to_str().unwrap()]);
    assert!(kind.trim_end().ends_with(&format!("later.dwg: not read: {words}")), "{kind}");
    let (ok, said) = run(&dir, &["import", "maker-model", "j.json", file.to_str().unwrap(), "--as", "fixture"]);
    assert!(!ok && said.trim_end().ends_with(&format!("later.dwg: {words}")), "{said}");
    assert_eq!(std::fs::read(dir.join("j.json")).unwrap(), before);
}

#[test]
fn the_plan_road_names_a_year_as_the_reader_does() {
    use plumbline_plans::dxf::closed_format;
    let mut old = b"AC1009".to_vec();
    old.extend([0u8; 20]);
    assert_eq!(closed_format(&old, "r12.dwg").unwrap(), "r12.dwg is an AutoCAD drawing (DWG, before Release 13). To trace over it, save it as a DXF in the CAD program (Save As, DXF) and bring that in");
    for (code, year) in [(&b"AC1012"[..], "AutoCAD Release 13"), (b"AC1014", "AutoCAD Release 14"), (b"AC1018", "AutoCAD 2004")] {
        let mut bytes = code.to_vec();
        bytes.extend([0u8; 20]);
        assert!(closed_format(&bytes, "x.bin").unwrap().contains(&format!("(DWG, {year})")), "{year}");
    }
}

#[test]
fn a_file_named_dwg_and_not_written_as_one_is_said_so_on_the_plan_road() {
    use plumbline_plans::dxf::closed_format;
    assert_eq!(closed_format(b"AC10AB and words", "not-a.dwg").unwrap(), "not-a.dwg is not read: the file is not what its ending says: it is not written as a DWG file");
    let mut dwg = b"AC1018".to_vec();
    dwg.extend([0u8; 20]);
    assert!(closed_format(&dwg, "house.bin").unwrap().contains("is an AutoCAD drawing (DWG, AutoCAD 2004). To trace over it, save it as a DXF"));
    assert!(closed_format(&dwg, "house.dwg").unwrap().contains("is an AutoCAD drawing (DWG, AutoCAD 2004)"));
    assert!(closed_format(b"%PDF-1.4 plain", "plan.dwg").is_none(), "a PDF named .dwg is left to the PDF reader, as before");
}
