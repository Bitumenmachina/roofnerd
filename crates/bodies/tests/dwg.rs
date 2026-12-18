//! The DWG reader on each made-up file of `demos/maker-dwg/` (call 320, piece F1c): its extent to four places, its unit, the year it
//! was saved in, what was counted, and each refusal; and the reader run apart.

use std::path::PathBuf;

use plumbline_bodies::{format_of, note_words, read_apart, read_here, written_as_dwg, Body, Format, Limits, Program, Unit};

fn file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../demos/maker-dwg").join(name)
}

fn read(name: &str) -> Body {
    read_here(&file(name), Format::Dwg).unwrap_or_else(|why| panic!("{name}: {why}"))
}

fn refused(name: &str) -> String {
    read_here(&file(name), Format::Dwg).expect_err(name)
}

/// To four places, as the item is shown.
fn near(a: [f64; 3], b: [f64; 3]) {
    for i in 0..3 {
        assert!((a[i] - b[i]).abs() <= 0.00005, "{a:?} is not {b:?} to four places");
    }
}

fn year(body: &Body) -> &str {
    body.dwg.as_ref().map(|d| d.saved_as.as_str()).unwrap_or("")
}

#[test]
fn a_box_of_3d_faces_is_read_in_inches_millimetres_and_feet() {
    let b = read("box-faces-in.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!((b.unit, b.unit_unread.clone()), (Some(Unit::In), None));
    assert_eq!(year(&b), "AutoCAD 2000");
    assert_eq!((b.solids, b.faces, b.triangles, b.unread), (1, 6, 12, 0));
    let d = b.dwg.clone().unwrap();
    assert_eq!((d.meshes, d.blocks, d.sheets, d.old_meshes), (0, 0, 0, 0));
    assert!(d.left_out.is_empty());

    let b = read("box-faces-mm.dwg");
    near(b.extent(), [610.0, 457.0, 876.0]);
    assert_eq!(b.unit, Some(Unit::Mm));
    assert_eq!(year(&b), "AutoCAD 2018");

    let b = read("box-faces-ft.dwg");
    near(b.extent(), [2.0, 1.5, 2.875]);
    assert_eq!(b.unit, Some(Unit::Ft));
    assert_eq!(year(&b), "AutoCAD 2007");
}

#[test]
fn a_mesh_with_no_unit_stated_is_read_as_it_lies() {
    let b = read("box-mesh-nounit.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!((b.unit, b.unit_unread.clone()), (None, None));
    assert_eq!(year(&b), "AutoCAD 2010");
    let d = b.dwg.unwrap();
    assert_eq!((d.meshes, d.old_meshes, b.faces, b.solids), (1, 0, 0, 1));
}

#[test]
fn a_block_is_read_where_it_is_set_and_at_the_size_turn_and_tilt_it_is_set() {
    let b = read("box-in-block-x2.dwg");
    near(b.extent(), [48.0, 18.0, 34.5]);
    assert_eq!(year(&b), "AutoCAD 2013");
    let d = b.dwg.clone().unwrap();
    assert_eq!((d.meshes, d.blocks, b.solids), (1, 1, 1));
    // Turned 90 degrees at (10, 5, 0): x from -8 to 10, y from 5 to 29.
    let b = read("box-in-block-turned.dwg");
    near(b.extent(), [18.0, 24.0, 34.5]);
    near(b.lo, [-8.0, 5.0, 0.0]);
    assert_eq!(b.faces, 6);
    let b = read("block-in-block.dwg");
    near(b.extent(), [18.0, 48.0, 34.5]);
    // Up along x: the arbitrary axis algorithm lays the block's x along y, its y along z, its z along x.
    let b = read("box-in-block-tilted.dwg");
    near(b.extent(), [34.5, 24.0, 18.0]);
    assert_eq!(year(&b), "AutoCAD 2004");
}

#[test]
fn two_bodies_are_counted_and_the_extent_is_round_both() {
    let b = read("two-boxes.dwg");
    near(b.extent(), [124.0, 18.0, 34.5]);
    assert_eq!(b.solids, 2);
    assert_eq!(b.dwg.unwrap().meshes, 2);
}

#[test]
fn what_is_on_a_sheet_for_printing_is_left_out_and_counted() {
    let b = read("box-and-sheet.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!(b.dwg.unwrap().sheets, 1);
}

#[test]
fn lines_circles_texts_and_notes_are_left_out_of_the_sizes_and_counted() {
    let b = read("box-with-notes.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!(b.unread, 0, "{:?}", b.unread_first);
    assert_eq!(b.dwg.unwrap().left_out, vec!["2 lines", "1 circle", "1 text", "1 label", "1 construction line"]);
}

#[test]
fn a_solid_is_counted_and_costs_the_file_its_sizes() {
    let b = read("solid-body.dwg");
    assert_eq!(b.unread, 1);
    assert_eq!(b.unread_first.as_deref(), Some("1 solid"));
    assert_eq!(b.unit, Some(Unit::In));
    assert_eq!(year(&b), "AutoCAD 2018");
}

#[test]
fn a_mesh_in_a_2000_file_is_not_vouched_for() {
    let b = read("mesh-ac1015.dwg");
    assert_eq!(year(&b), "AutoCAD 2000");
    assert_eq!(b.dwg.unwrap().old_meshes, 1);
}

#[test]
fn a_drawing_with_no_body_is_refused_with_its_count_by_kind() {
    assert_eq!(refused("drawing-only.dwg"), "the file is a drawing, not a model: 8 lines and 1 circle, and no body");
}

#[test]
fn a_file_with_nothing_read_is_refused() {
    let why = refused("nothing-read.dwg");
    assert!(why.starts_with("nothing in the file was read"), "{why}");
}

#[test]
fn a_file_cut_short_is_refused_in_one_line_with_the_readers_words() {
    let why = refused("cut-short.dwg");
    assert!(why.starts_with("the file is not a whole DWG file, or it is damaged: save it again from the program that made it ("), "{why}");
    assert!(!why.contains('\n') && !why.to_ascii_lowercase().contains("cadkit"), "{why}");
}

#[test]
fn a_year_not_read_and_a_file_not_written_as_a_dwg_are_refused() {
    let dir = std::env::temp_dir().join(format!("bodies-dwg-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let old = dir.join("old.dwg");
    std::fs::write(&old, b"AC1009\0\0\0\0\0\0\0\0").unwrap();
    assert_eq!(read_here(&old, Format::Dwg).unwrap_err(), "the file is a DWG saved before AutoCAD Release 13, which is not read: save it as AutoCAD 2004 or later");
    let text = dir.join("plan.dwg");
    std::fs::write(&text, "A plan, written as text.\n").unwrap();
    assert_eq!(read_here(&text, Format::Dwg).unwrap_err(), "the file is not written as a DWG file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_a_file_is_is_told_by_its_ending_and_its_first_bytes() {
    let dwg = std::fs::read(file("box-faces-in.dwg")).unwrap();
    assert!(written_as_dwg(&dwg));
    assert!(!written_as_dwg(b"AC10"));
    assert!(!written_as_dwg(b"ACAD15"));
    assert_eq!(format_of("box-faces-in.dwg", &dwg), Some(Format::Dwg));
    assert_eq!(format_of("BOX.DWG", &dwg), Some(Format::Dwg));
    assert_eq!(format_of("plan.dwg", b"A plan, written as text."), None);
    assert_eq!(Format::from_word("dwg"), Some(Format::Dwg));
    assert_eq!(Format::Dwg.said(), "DWG");
}

#[test]
fn run_apart_the_dwg_reader_gives_what_it_gives_here_and_its_refusals() {
    let reader = Program { exe: PathBuf::from(env!("CARGO_BIN_EXE_plumbline-body-reader")), lead: Vec::new() };
    for name in ["box-faces-mm.dwg", "box-in-block-tilted.dwg", "box-with-notes.dwg", "solid-body.dwg"] {
        let apart = read_apart(&reader, &file(name), Format::Dwg, Limits::default()).unwrap();
        assert_eq!(apart, read(name), "{name}");
    }
    let why = read_apart(&reader, &file("cut-short.dwg"), Format::Dwg, Limits::default()).unwrap_err();
    assert!(why.starts_with("the file is not a whole DWG file, or it is damaged: "), "{why}");
    let why = read_apart(&reader, &file("drawing-only.dwg"), Format::Dwg, Limits::default()).unwrap_err();
    assert_eq!(why, "the file is a drawing, not a model: 8 lines and 1 circle, and no body");
}

#[test]
fn a_tilted_block_set_away_from_the_origin_is_placed_along_its_own_directions() {
    let b = read("block-tilted-away.dwg");
    near(b.extent(), [74.5, 34.0, 34.5]);
    near(b.lo, [0.0, 0.0, 0.0]);
    assert_eq!(b.solids, 2);
}

#[test]
fn what_is_not_shown_is_left_out_of_the_sizes_and_counted() {
    let b = read("box-and-hidden.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!(b.unread, 0, "{:?}", b.unread_first);
    let d = b.dwg.unwrap();
    assert_eq!(d.hidden, vec!["7 faces"]);
    assert_eq!(b.faces, 6);
}

#[test]
fn each_kind_the_lead_listed_as_a_note_is_a_note_and_a_solid_is_not() {
    for name in [
        "ATTDEF", "ATTRIB", "SHAPE", "ACAD_TABLE", "OLE2FRAME", "MLINE", "RAY", "XLINE", "TOLERANCE", "VIEWPORT", "IMAGE", "WIPEOUT",
        "MULTILEADER", "MLEADER", "ARC_DIMENSION", "LARGE_RADIAL_DIMENSION", "HELIX", "LIGHT", "CAMERA", "SUN", "GEOPOSITIONMARKER",
        "SECTIONOBJECT", "PDFUNDERLAY", "DWFUNDERLAY", "DGNUNDERLAY",
    ] {
        assert!(note_words(name).is_some(), "{name} is not a note");
    }
    assert_eq!(note_words("MULTILEADER"), Some(("leader", "leaders")));
    assert_eq!(note_words("HELIX"), Some(("spiral", "spirals")));
    assert_eq!(note_words("PDFUNDERLAY"), Some(("underlay", "underlays")));
    for name in ["3DSOLID", "REGION", "BODY", "MESH", "PLANESURFACE", "ACAD_PROXY_ENTITY", "SOMETHING_NEW"] {
        assert!(note_words(name).is_none(), "{name} is a note");
    }
}

#[test]
fn a_block_on_a_layer_only_switched_off_shows_its_parts_on_layers_of_their_own() {
    let b = read("block-on-off-layer.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    let d = b.dwg.unwrap();
    assert_eq!(d.hidden, vec!["6 faces"]);
}

#[test]
fn a_block_on_a_frozen_layer_is_left_out_whole() {
    let b = read("block-on-frozen-layer.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    let d = b.dwg.unwrap();
    assert_eq!(d.hidden, vec!["1 block"]);
    assert_eq!(d.blocks, 0);
}

#[test]
fn a_body_none_of_which_is_shown_is_refused() {
    assert_eq!(refused("all-hidden.dwg"), "nothing in the file is shown (left out, on layers not shown: 6 faces)");
}

#[test]
fn loose_faces_that_share_no_corner_are_bodies_of_their_own() {
    // 150 cubes of 1 in, one every 2 in: 149 x 2 + 1 = 299 in across (call 325).
    let b = read("row.dwg");
    near(b.extent(), [299.0, 1.0, 1.0]);
    assert_eq!((b.solids, b.faces), (150, 900));
    let b = read("two-face-boxes.dwg");
    near(b.extent(), [124.0, 18.0, 34.5]);
    assert_eq!((b.solids, b.faces), (2, 12));
}

#[test]
fn a_file_that_fails_its_own_check_is_refused() {
    for name in ["row-damaged.dwg", "row-damaged-2000.dwg"] {
        assert_eq!(refused(name), "the file is damaged (it fails its own check): save it again from the program that made it", "{name}");
    }
}

#[test]
fn a_face_of_no_size_is_left_out_and_said() {
    let b = read("box-and-stray-face.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!((b.solids, b.faces), (1, 6));
    assert_eq!(b.dwg.unwrap().left_out, vec!["1 face of no size"]);
}

#[test]
fn a_point_of_a_mesh_no_face_uses_is_left_out_and_said() {
    let b = read("box-and-stray-point.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!(b.unused, 0, "the OBJ count is not used for a DWG");
    let d = b.dwg.unwrap();
    assert_eq!((d.meshes, d.left_out.clone()), (1, vec!["1 point no face uses".to_string()]));
}

#[test]
fn an_xref_that_shows_is_a_body_not_read() {
    let b = read("box-and-xref.dwg");
    assert_eq!((b.unread, b.unread_first.as_deref()), (1, Some("1 xref")));
    assert_eq!(b.dwg.unwrap().xrefs, 1);
}

#[test]
fn a_code_the_reader_does_not_know_keeps_its_words() {
    let dir = std::env::temp_dir().join(format!("bodies-dwg-code-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let odd = dir.join("odd.dwg");
    std::fs::write(&odd, b"AC1040\0\0\0\0\0\0\0\0").unwrap();
    assert_eq!(read_here(&odd, Format::Dwg).unwrap_err(), "the file is a DWG saved in a year that is not read (AC1040): save it as AutoCAD 2004 or later");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_body_only_on_a_sheet_is_refused_and_the_sheet_said() {
    assert_eq!(refused("sheet-only.dwg"), "nothing is in model space (1 layout sheet left out): put the body in model space in the CAD program and save");
    assert_eq!(refused("lines-and-sheet-body.dwg"), "the file is a drawing, not a model: 1 line, and no body (1 layout sheet left out)");
}

#[test]
fn a_thing_hidden_by_its_own_mark_is_counted_apart_from_its_layer() {
    let b = read("hidden-face.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    let d = b.dwg.unwrap();
    assert_eq!((d.hidden_self.clone(), d.hidden.len()), (vec!["1 face".to_string()], 0));
}

#[test]
fn a_mesh_with_no_points_is_of_no_size() {
    let b = read("box-and-empty-mesh.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!(b.unread, 0);
    let d = b.dwg.unwrap();
    assert_eq!((d.meshes, d.left_out), (0, vec!["1 mesh of no size".to_string()]));
}

#[test]
fn yards_decimetres_and_us_survey_feet_are_read() {
    for (name, unit) in [("box-yd.dwg", Unit::Yd), ("box-dm.dwg", Unit::Dm), ("box-usft.dwg", Unit::UsFt)] {
        let b = read(name);
        assert_eq!((b.unit, b.unit_unread.clone()), (Some(unit), None), "{name}");
        let e = b.extent();
        near([e[0] * unit.inches(), e[1] * unit.inches(), e[2] * unit.inches()], [24.0, 18.0, 34.5]);
    }
}

#[test]
fn a_damaged_part_alone_is_counted_as_damage() {
    let b = read("cut-past-model.dwg");
    assert_eq!((b.unread, b.unread_first.as_deref()), (1, Some("1 damaged part of the file")));
    assert_eq!(b.dwg.unwrap().damaged, 1);
}

#[test]
fn a_face_is_of_no_size_as_it_stands_after_its_block_is_set() {
    let b = read("face-set-at-no-size.dwg");
    near(b.extent(), [24.0, 18.0, 34.5]);
    assert_eq!((b.solids, b.faces), (1, 6));
    assert_eq!(b.dwg.unwrap().left_out, vec!["1 face of no size"]);
}

#[test]
fn a_mesh_set_more_than_once_is_a_body_each_time() {
    let b = read("mesh-in-a-row.dwg");
    near(b.extent(), [84.0, 18.0, 34.5]);
    assert_eq!(b.solids, 3);
}

#[test]
fn a_mesh_face_that_names_a_point_the_mesh_does_not_hold_is_a_damaged_part() {
    let b = read("mesh-face-no-point.dwg");
    assert_eq!((b.unread, b.unread_first.as_deref()), (1, Some("1 damaged part of the file")));
    assert_eq!(b.dwg.unwrap().damaged, 1);
    // A whole mesh is not called damaged.
    assert_eq!(read("two-boxes.dwg").unread, 0);
}

#[test]
fn a_dwg_refused_by_its_first_bytes_is_refused_in_one_sentence_and_2004_is_advised() {
    let words = "the file is a DWG saved in a year that is not read (AC1099): save it as AutoCAD 2004 or later";
    assert_eq!(plumbline_bodies::refused_by_first_bytes(b"AC1099").as_deref(), Some(words));
    assert_eq!(plumbline_bodies::refused_by_first_bytes(b"AC1009").as_deref(), Some(plumbline_bodies::BEFORE_RELEASE_13));
    assert_eq!(plumbline_bodies::refused_by_first_bytes(b"AC1018"), None);
    assert_eq!(plumbline_bodies::refused_by_first_bytes(b"ISO-10303-21;"), None);
}
