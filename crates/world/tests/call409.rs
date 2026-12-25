//! Call 409 (contract 409N): a new job's id and author take the program's lower-case word, and a job saved before opens as
//! it is and keeps the id and the author it has. A made-up job.

use buildos_world::name::WORD;
use buildos_world::{file, sample, Job};

fn header(text: &str) -> (String, String) {
    let v: serde_json::Value = serde_json::from_str(text).unwrap();
    (v["header"]["id"].as_str().unwrap().to_string(), v["header"]["author"].as_str().unwrap().to_string())
}

#[test]
fn a_new_job_takes_the_word_and_a_saved_one_keeps_its_own() {
    assert_eq!(header(&file::save(&mut Job::new("Made-up house", WORD, "2026-12-24"))), (format!("{WORD}/made-up-house"), WORD.to_string()));
    assert_eq!(header(&file::save(&mut sample::house_priced())).1, format!("{WORD} sample"));
    let before = include_str!("data/call227m_before.json");
    let was = header(before);
    assert!(was.0.ends_with("/a-made-up-house") && was.0 != format!("{WORD}/a-made-up-house"), "the file is one saved under the name of before: {was:?}");
    let (mut job, _) = file::load(before).unwrap();
    assert_eq!(header(&file::save(&mut job)), was);
}
