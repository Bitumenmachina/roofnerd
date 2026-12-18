//! The rule of call 242 point 1 as call 247 put it right, over files made up and kept in demos/ and library/.

use plumbline_files::kind;

fn at(path: &str) -> String {
    format!("{}/../../{path}", env!("CARGO_MANIFEST_DIR"))
}

fn words(kinds: Vec<kind::Said>) -> Vec<String> {
    kinds.into_iter().map(|k| k.words).collect()
}

#[test]
fn a_particular_table_is_said_alone() {
    for (file, said) in [("library/sixteen-divisions.csv", "assemblies"), ("library/items.csv", "items"), ("library/shapes.csv", "shapes"), ("library/connections.csv", "connections"), ("library/cabinet-rules.csv", "cabinet rules")] {
        assert_eq!(words(kind::of(&at(file)).unwrap()), vec![said.to_string()], "{file}");
    }
}

#[test]
fn a_price_list_is_a_price_list_or_a_prior_estimate_and_the_other_way_with_a_quantity() {
    assert_eq!(words(kind::of(&at("demos/tables/tinners-yard.csv")).unwrap()), ["a price list", "a prior estimate"]);
    assert_eq!(words(kind::of(&at("demos/tables/prior-estimate.csv")).unwrap()), ["a prior estimate", "a price list"]);
}

#[test]
fn a_workbook_with_one_table_tab_is_said_by_that_table_and_taken_by_my_database_last() {
    let file = at("demos/tables/tinners-yard.xlsx");
    assert_eq!(words(kind::of(&file).unwrap()), ["a price list", "a prior estimate"]);
    assert_eq!(words(kind::taken_by(&file).unwrap()), ["a price list", "a prior estimate", "my database"]);
}

#[test]
fn marks_are_counted_as_marks_counts_them() {
    assert_eq!(words(kind::of(&at("demos/marks/marked-plan.pdf")).unwrap()), ["a plan, with 6 measured marks", "a maker's sheet"]);
    assert_eq!(words(kind::of(&at("demos/marks/unreadable.pdf")).unwrap()), ["a plan, with 1 measured mark (3 more not read)", "a maker's sheet"]);
}

#[test]
fn a_file_whose_inside_is_not_its_ending_is_not_read() {
    let dir = std::env::temp_dir().join(format!("kind-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let wrong = dir.join("table.png");
    std::fs::copy(at("demos/tables/tinners-yard.csv"), &wrong).unwrap();
    assert!(kind::of(wrong.to_str().unwrap()).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

/// A made-up model whose wall is made part of its level and not held on it, and one with a kind of wall and no wall.
fn model(body: &str) -> Vec<u8> {
    format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('made-up.ifc','2026-11-28T00:00:00',('made up'),('made up'),'made up','made up','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n{body}ENDSEC;\nEND-ISO-10303-21;\n").into_bytes()
}

#[test]
fn a_model_with_a_level_and_a_wall_is_a_designers_however_the_file_joins_them() {
    let joined_as_a_part = model("#1=IFCBUILDINGSTOREY('0000000000000000000001',$,'Level 1',$,$,$,$,$,.ELEMENT.,0.);\n#2=IFCWALL('0000000000000000000002',$,'Wall',$,$,$,$,$,$);\n#3=IFCRELAGGREGATES('0000000000000000000003',$,$,$,#1,(#2));\n");
    assert_eq!(words(kind::answers_of_bytes("made-up.ifc", &joined_as_a_part).unwrap().said), ["a designer's model", "a maker's model"]);
    let a_kind_of_wall_only = model("#1=IFCBUILDINGSTOREY('0000000000000000000001',$,'Level 1',$,$,$,$,$,.ELEMENT.,0.);\n#2=IFCWALLTYPE('0000000000000000000002',$,'Wall kind',$,$,$,$,$,$,.STANDARD.);\n");
    assert_eq!(words(kind::answers_of_bytes("made-up.ifc", &a_kind_of_wall_only).unwrap().said), ["a maker's model"]);
    let no_level = model("#2=IFCWALL('0000000000000000000002',$,'Wall',$,$,$,$,$,$);\n");
    assert_eq!(words(kind::answers_of_bytes("made-up.ifc", &no_level).unwrap().said), ["a maker's model"]);
}

#[test]
fn an_obj_file_and_a_step_file_that_is_not_ifc_are_a_makers_model() {
    assert_eq!(words(kind::of(&at("demos/maker-shape/range-hood.obj")).unwrap()), ["a maker's model"]);
    assert_eq!(words(kind::of(&at("demos/maker-shape/base-box.step")).unwrap()), ["a maker's model"]);
    assert_eq!(words(kind::of(&at("demos/maker-shape/cut-short.step")).unwrap()), ["a maker's model"]);
}

#[test]
fn a_file_with_the_ending_of_a_body_and_none_of_its_inside_is_not_read() {
    let dir = std::env::temp_dir().join(format!("kind-body-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (obj, step) = (dir.join("notes.obj"), dir.join("notes.step"));
    std::fs::write(&obj, "just some words\n").unwrap();
    std::fs::write(&step, "just some words\n").unwrap();
    assert!(kind::of(obj.to_str().unwrap()).unwrap_err().contains("not what its ending says"));
    assert!(kind::of(step.to_str().unwrap()).unwrap_err().contains("not what its ending says"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_step_file_of_an_ifc_schema_is_read_as_a_model_of_that_kind() {
    let dir = std::env::temp_dir().join(format!("kind-ifc-step-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("product.step");
    std::fs::copy(at("demos/maker-model/nl-2018.ifc"), &file).unwrap();
    assert_eq!(words(kind::of(file.to_str().unwrap()).unwrap()), ["a maker's model"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_body_file_with_the_three_bytes_a_windows_editor_writes_first_is_said_to_be_what_it_is_without_them() {
    for file in ["demos/maker-shape/two-boxes.obj", "demos/maker-shape/base-box.step"] {
        let plain = std::fs::read(at(file)).unwrap();
        let mut marked = b"\xEF\xBB\xBF".to_vec();
        marked.extend_from_slice(&plain);
        assert_eq!(words(kind::of_bytes(file, &marked).unwrap()), ["a maker's model"], "{file}");
    }
    // An OBJ file whose first line, marked, is its first point.
    assert_eq!(words(kind::of_bytes("one.obj", b"\xEF\xBB\xBFv 0 0 0\nf 1 1 1\n").unwrap()), ["a maker's model"]);
}
