//! What moved behind `buildos_files` for contract 498X says and writes what the command line did: the replies held word for word, the files
//! against what the model's own writer gives; and the two kinds that are new to `kind`.

use buildos_files::{bring, kind, party, write, Flags, Kind, Out};
use buildos_world::copyback::Which;
use buildos_world::page::Party;
use buildos_world::{file, tables, Job};

fn folder(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("out-498x-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The part of a file that is not the day or the hour it was written.
fn undated(text: &str) -> String {
    let day = &buildos_world::job::now()[..10];
    text.lines().filter(|l| !l.contains(day)).collect::<Vec<_>>().join("\n")
}

#[test]
fn the_homeowners_page_is_the_models_own_pdf_and_says_what_it_said() {
    let dir = folder("owner");
    let (job_file, out) = (dir.join("job.json"), dir.join("page.pdf"));
    let (job_file, out) = (job_file.to_str().unwrap(), out.to_str().unwrap());
    let mut job = Job::new("Made up", "made up", "2026-12-26T00:00:00Z");
    assert_eq!(party::owner_refuse(job_file, &format!("{out}.txt")).unwrap_err(), format!("{out}.txt does not end in .pdf: the homeowner's page is written as a PDF. Name it {out}.txt.pdf"));
    assert!(!party::owner_refuse(job_file, out).unwrap());
    let said = party::owner(&mut job, out, None, false).unwrap();
    assert!(said.starts_with(&format!("wrote {out}: the homeowner's page, with no price\n  the page has no Contract price yet: ")), "{said}");
    assert!(said.ends_with("  \"Price good until\" is left off: no date given (--good-until 2027-01-31)\n"), "{said}");
    assert_eq!(std::fs::read(out).unwrap(), buildos_world::owner::proposal(&mut job, &buildos_world::job::now()).pdf());
    // Over the PDF that is there, which is said; never over what is not one.
    assert!(party::owner_refuse(job_file, out).unwrap());
    assert!(party::owner(&mut job, out, None, true).unwrap().starts_with("wrote over the PDF that was there\n"));
    std::fs::write(out, "not one").unwrap();
    assert_eq!(party::owner_refuse(job_file, out).unwrap_err(), format!("{out} is there and is not a PDF: it is not written over. Give the page a name that is not in use"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_partys_page_and_a_copy_are_the_models_own_and_are_refused_as_they_were() {
    let dir = folder("page");
    let at = |n: &str| dir.join(n).to_str().unwrap().to_string();
    let mut job = Job::new("Made up", "made up", "2026-12-26T00:00:00Z");
    std::fs::write(at("job.json"), file::save(&mut job)).unwrap();
    assert!(party::page_refuse(&at("job.json"), &at("page.txt")).unwrap_err().ends_with("page.txt: the page is written as a .html file; name the file with that"));
    let said = party::page(&mut job, &at("job.json"), &at("page.html"), Party::Architect, None, None).unwrap();
    assert!(said.starts_with(&format!("wrote {}: {} as one page for the architect, ", at("page.html"), at("job.json"))), "{said}");
    let house = buildos_ifc::gltf::export(&mut job);
    let own = buildos_world::page::page_good_until(&mut job, Party::Architect, None, house.as_ref().map(|h| h.bytes.as_slice()).map_err(String::as_str), &buildos_world::job::now(), None).unwrap();
    assert_eq!(undated(&std::fs::read_to_string(at("page.html")).unwrap()), undated(&own.html));

    // The copy is the model's own for that party, the takeoff alone, and says what went and what did not (contract 499Y, call 506).
    let said = party::copy(&mut job, "job.json", &at("copy.json"), " Reyes Plumbing ", buildos_world::copyback::Sent::Unpriced).unwrap();
    let sent = buildos_world::copyback::copy_sent(&mut job, " Reyes Plumbing ", buildos_world::copyback::Sent::Unpriced).unwrap();
    assert!(!sent.said.is_empty());
    assert_eq!(said, format!("wrote {}: a copy for Reyes Plumbing. When it comes back: buildos compare job.json {}\n{}\n", at("copy.json"), at("copy.json"), sent.said.join("\n")));
    let own = sent.text;
    assert_eq!(undated(&std::fs::read_to_string(at("copy.json")).unwrap()), undated(&own));
    assert_ne!(undated(&own), undated(&buildos_world::copyback::copy_for(&mut job, " Reyes Plumbing ").unwrap()), "a copy with every price in it is not what is sent");
    assert_eq!(party::copy_refuse(&at("copy.json")).unwrap_err(), format!("{} is already there; a copy is not written over a file. Give it a name that is not in use", at("copy.json")));
    // Back with nothing changed: nothing is taken, and the job is not to be saved.
    let (mut copy, _) = file::load(&own).unwrap();
    assert!(party::compare(&mut job, &mut copy, "copy.json").unwrap().changes.is_empty());
    assert!(!party::take(&mut job, &mut copy, "copy.json", &Which::All).unwrap().changed);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mounting_heights_go_out_and_come_back_as_a_table_of_their_own() {
    let dir = folder("heights");
    let out = dir.join("heights.csv").to_str().unwrap().to_string();
    let mut job = Job::new("Made up", "made up", "2026-12-26T00:00:00Z");
    let said = write(&mut job, "job.json", &out, Out::MountingHeights, &Flags::new("export", "mounting-heights")).unwrap();
    assert_eq!(said, format!("wrote {out}: the mounting heights of job.json, 4 rows under its headings\n"));
    assert_eq!(kind::of(&out).unwrap().into_iter().map(|s| s.words).collect::<Vec<_>>(), ["mounting heights"]);
    let text = std::fs::read_to_string(&out).unwrap();
    assert!(text.contains("switch,top 4 ft up,"), "{text}");
    std::fs::write(&out, text.replace("switch,top 4 ft up,", "switch,top 3 ft 10 in up,")).unwrap();
    let done = bring(&mut job, "job.json", &out, Kind::MountingHeights, &Flags::new("import", "mounting-heights")).unwrap();
    assert!(done.changed && done.said.contains("4 rows under its headings\n  set: 1\n"), "{}", done.said);
    assert!(tables::mounting_heights_out(&mut job).iter().any(|r| r[0] == "switch" && r[1].contains("3 ft 10 in")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_bid_request_is_said_to_be_a_bid_before_the_estimate_its_columns_also_make_it() {
    let words = |text: &str| kind::answers_of_bytes("table.csv", text.as_bytes()).unwrap().said.into_iter().map(|s| s.words).collect::<Vec<_>>();
    assert_eq!(words("Ref,Where,Scope,Quantity,Unit,Unit price,Amount\n1,hall,Board,10,sheet,20,200\n").first().map(String::as_str), Some("a bid"));
    // A table that has a Ref column and is not a request is not one.
    assert!(!words("Ref,Item,Quantity,Unit,Amount\n1,Board,10,sheet,200\n").contains(&"a bid".to_string()));
    assert_eq!(Kind::from_import_word("bid"), Some(Kind::Bid));
    let mut job = Job::new("Made up", "made up", "2026-12-26T00:00:00Z");
    let mut flags = Flags::new("import", "bid");
    flags.push("--division", Some("9"));
    assert_eq!(bring(&mut job, "job.json", "no such file.csv", Kind::Bid, &flags).unwrap_err(), "import bid does not take --division");
}

#[test]
fn every_word_the_command_line_writes_by_has_its_kind() {
    assert_eq!(Out::from_word("mounting-heights"), Some(Out::MountingHeights));
    assert_eq!(write::Out::from_word("crew-rates"), Some(Out::CrewRates));
}
