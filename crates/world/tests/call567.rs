//! Call 567 (contract 543M rulings 3 and 4): a filled row of the field's sheet that names no one is not taken, and the rest of the sheet
//! is; a cell with a figure in it that does not read as the row's measure is not taken and says what to write, and only words with no
//! figure are kept as a note. Every name and figure is made up.

use buildos_world::{file, fieldsheet, sample, Job};

fn house() -> Job {
    let mut job = sample::house_priced();
    job.derive();
    job
}

/// The sheet with one row filled: the row of `item` that asks `ask` ("its size", "its width").
fn fill(table: &mut [Vec<String>], item: &str, ask: &str, found: &str, by: &str) -> String {
    let row = table.iter_mut().find(|r| r.len() > 9 && r[1] == item && r[2].contains(ask)).unwrap_or_else(|| panic!("no row of {item} that asks {ask}"));
    row[6] = found.to_string();
    row[7] = by.to_string();
    row[8] = if by.is_empty() { String::new() } else { "2026-12-30".to_string() };
    row[9].clone()
}

fn bring(job: &mut Job, table: &[Vec<String>]) -> Result<fieldsheet::Brought, Vec<String>> {
    let numbers: Vec<usize> = (1..=table.len()).collect();
    fieldsheet::bring(job, table, &numbers, "walk.csv", false)
}

#[test]
fn a_size_with_no_unit_is_not_taken_and_is_not_a_note() {
    let mut job = house();
    let before = file::save(&mut job);
    let mut table = fieldsheet::make(&mut job).table();
    let reference = fill(&mut table, "air handler", "its size", "36 x 36 x 36", "JM");
    let refused = bring(&mut job, &table).expect_err("one row, and it does not read");
    assert!(refused[0].contains(&format!("({reference}) not taken: \"36 x 36 x 36\"")), "{refused:?}");
    assert!(refused[0].contains("unit"), "it says what to write: {refused:?}");
    assert_eq!(file::save(&mut job), before);
}

#[test]
fn a_weight_on_a_width_is_not_taken_and_is_not_a_note() {
    let mut job = house();
    let before = file::save(&mut job);
    let mut table = fieldsheet::make(&mut job).table();
    let reference = fill(&mut table, "Duct 16 in × 8 in, assumed", "its width", "16 lb", "JM");
    let refused = bring(&mut job, &table).expect_err("one row, and it does not read");
    assert!(refused[0].contains(&format!("({reference}) not taken: \"16 lb\"")), "{refused:?}");
    assert_eq!(file::save(&mut job), before);
}

#[test]
fn words_with_no_figure_are_still_a_note() {
    let mut job = house();
    let mut table = fieldsheet::make(&mut job).table();
    fill(&mut table, "air handler", "its size", "behind the finished wall, cannot reach", "JM");
    let brought = bring(&mut job, &table).expect("a note is kept");
    assert_eq!((brought.done.len(), brought.noted.len(), brought.not_taken.len()), (0, 1, 0));
}

#[test]
fn words_that_say_not_as_drawn_are_a_note_with_a_figure_in_them() {
    let mut job = house();
    let mut table = fieldsheet::make(&mut job).table();
    fill(&mut table, "air handler", "its size", "not as drawn: 2 units stacked here", "JM");
    let brought = bring(&mut job, &table).expect("a note is kept");
    assert_eq!((brought.done.len(), brought.noted.len(), brought.not_taken.len()), (0, 1, 0));
}

#[test]
fn a_row_that_names_no_one_is_not_taken() {
    let mut job = house();
    let before = file::save(&mut job);
    let mut table = fieldsheet::make(&mut job).table();
    let reference = fill(&mut table, "Duct 16 in × 8 in, assumed", "its width", "14 in", "");
    let refused = bring(&mut job, &table).expect_err("one row, and nobody's");
    assert_eq!(refused[0], format!("row {} ({reference}) not taken: \"14 in\": {}", row_number(&table, &reference), fieldsheet::NO_ONE));
    assert_eq!(file::save(&mut job), before);
    // "same" is a man's word too.
    let mut table = fieldsheet::make(&mut job).table();
    fill(&mut table, "Duct 16 in × 8 in, assumed", "its width", "same", "");
    assert!(bring(&mut job, &table).is_err());
}

fn row_number(table: &[Vec<String>], reference: &str) -> usize {
    table.iter().position(|r| r.len() > 9 && r[9] == reference && !r[6].is_empty()).expect("the filled row") + 1
}

#[test]
fn the_rest_of_the_sheet_is_taken() {
    let mut job = house();
    let mut table = fieldsheet::make(&mut job).table();
    let nobody = fill(&mut table, "Duct 16 in × 8 in, assumed", "its width", "14 in", "");
    let named = fill(&mut table, "Duct 20 in × 10 in, assumed", "its width", "18 in", "JM");
    let brought = bring(&mut job, &table).expect("one row is somebody's");
    assert_eq!((brought.done.len(), brought.not_taken.len()), (1, 1));
    assert_eq!(brought.done[0].reference, named);
    assert!(brought.not_taken[0].contains(&nobody) && brought.not_taken[0].ends_with(fieldsheet::NO_ONE), "{:?}", brought.not_taken);
    // What was taken says whose it is.
    let source = buildos_world::view::elements(&mut job).into_iter().flat_map(|e| e.rows).find(|r| r.basis.contains("walk.csv")).map(|r| r.basis).expect("the reading's source");
    assert!(source.starts_with("measured in the field by JM on 2026-12-30"), "{source}");
}

#[test]
fn a_size_with_its_unit_written_once_is_all_three_in_that_unit() {
    // The sheet prints a size as "36 × 36 × 36 in"; a man writes his the same way. 36 in, 36 in and 30 in.
    let mut job = house();
    let mut table = fieldsheet::make(&mut job).table();
    let has = table.iter().find(|r| r.len() > 9 && r[1] == "heat pump" && r[2].contains("its size")).expect("the heat pump's size is asked")[3].clone();
    assert_eq!(has, "36 × 36 × 36 in", "the form the sheet itself writes");
    fill(&mut table, "heat pump", "its size", "36 x 36 x 30 in", "JM");
    let brought = bring(&mut job, &table).expect("it reads");
    assert_eq!((brought.done.len(), brought.noted.len(), brought.not_taken.len()), (1, 0, 0), "{:?}", brought.done);
    let after = fieldsheet::make(&mut job).table();
    assert!(!after.iter().any(|r| r.len() > 9 && r[1] == "heat pump" && r[2].contains("its size")), "a size that was read is not asked again");
}

#[test]
fn a_unit_is_not_lent_from_feet_and_inches_or_from_nothing() {
    for found in ["36 x 36 x 2 ft 6 in", "36 x 36 x 36", "36 in x 36 x 30"] {
        let mut job = house();
        let before = file::save(&mut job);
        let mut table = fieldsheet::make(&mut job).table();
        fill(&mut table, "heat pump", "its size", found, "JM");
        let refused = bring(&mut job, &table).expect_err("it does not read");
        assert!(refused[0].contains("has no unit"), "{found}: {refused:?}");
        assert_eq!(file::save(&mut job), before, "{found}");
    }
}
