//! Call 409 point 2 (contract 409N): a model is written with its property sets under the program's name, and a model written
//! under the name of before still reads, whole. One file of each, of the made-up sample house, read into two jobs that must
//! come out the same.

use buildos_ifc::{import, write::export};
use buildos_world::editing::Entered;
use buildos_world::name::NAME;
use buildos_world::{file, sample, Job, Status};

const HOW: Entered = Entered { status: Status::Known, source: "their model (made up)" };

/// The model read into an empty job: the job as it is saved, what was made, what was left out, what was said.
fn read(text: &str) -> (String, String) {
    let mut job = Job::new("Read back (not a real job)", "test", "2026-12-24");
    let b = import(&mut job, text.as_bytes(), "house.ifc", HOW).unwrap();
    (file::save(&mut job), format!("{:#?}\n{:#?}\n{:#?}", b.made, b.left_out, b.notes))
}

#[test]
fn a_model_reads_the_same_with_its_sets_under_this_name_and_under_the_name_of_before() {
    let now = export(&mut sample::house_priced(), "house.ifc", "2026-12-24T09:00:00").unwrap().text;
    let (values, roof) = (format!("'{NAME}_Values'"), format!("'{NAME}_Roof'"));
    assert!(now.contains(&values) && now.contains(&roof), "the sets are not written under {NAME}");
    let old = now.replace(&values, "'Plumbline_Values'").replace(&roof, "'Plumbline_Roof'");
    assert!(!old.contains(&values) && !old.contains(&roof));
    let (new_job, new_said) = read(&now);
    let (old_job, old_said) = read(&old);
    // The roof, the types and the marks are what the two sets carry: a reader that passed the sets over would lose all three.
    assert!(new_said.contains("\"roof planes\": 4"), "{new_said}");
    assert!(new_said.contains(&format!("written by {NAME} and marks")), "{new_said}");
    assert_eq!(old_said, new_said);
    assert_eq!(old_job, new_job);
    // And a set of another program's is not taken for ours.
    let (_, other) = read(&now.replace(&values, "'Somebody_Values'").replace(&roof, "'Somebody_Roof'"));
    assert!(!other.contains("roof planes\":") && !other.contains(&format!("written by {NAME}")), "{other}");
}
