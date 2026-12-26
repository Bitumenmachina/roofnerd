//! The rows of Import and Export, how each is reached, and the words said over the model (contract 498X).

use super::*;

#[test]
fn no_control_of_the_two_sheets_has_the_name_of_another_and_none_of_before_is_gone() {
    let mut all: Vec<String> = Vec::new();
    for menu in [Menu::Bring, Menu::Write] {
        let (first, under) = rows_of(menu);
        all.extend(first.iter().map(|n| n.to_string()));
        for (head, rows) in under {
            all.push(head.named(menu));
            all.extend(rows.iter().map(|n| n.to_string()));
        }
    }
    let mut once = all.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), all.len(), "a name stands twice: {all:?}");
    for had in ["Drawing", "3D scan", "IFC model", "Spec sheet", "Price list", "Estimate", "Assemblies", "Sample assemblies", "Catalog", "Sample catalog", "IFC", "Estimate (Excel)", "Estimate (CSV)", "Supplier report", "Subcontractor report", "PM report", "Catalog (CSV)", "VIF list", "3D file", "Clash list"] {
        assert!(all.iter().any(|n| n == had), "{had} is gone");
    }
}

/// Every kind the command line brings in or writes out has a row: `kind`'s and `write`'s lists are walked by a match, so that a kind added
/// there does not compile here until it has been given one.
#[test]
fn every_kind_that_is_written_has_a_row() {
    let row = |out: Out| match out {
        Out::Estimate => "Estimate (Excel)",
        Out::MyDatabase => "Database (Excel)",
        Out::Assemblies => "Assemblies (CSV)",
        Out::Items => "Catalog (CSV)",
        Out::Connections => "Connections (CSV)",
        Out::CabinetRules => "Cabinet codes (CSV)",
        Out::CrewRates => "Crew rates (CSV)",
        Out::MountingHeights => "Mounting heights (CSV)",
        Out::Shapes => "Shapes (CSV)",
        Out::Prices => "Price list (CSV)",
        Out::VerifyList => "VIF list",
        Out::FieldSheet => "Field sheet (Excel)",
        Out::Ifc => "IFC",
        Out::Gltf => "3D file",
        Out::Issues => "Clash list",
    };
    let (first, under) = rows_of(Menu::Write);
    let all: Vec<&str> = first.into_iter().chain(under.into_iter().flat_map(|(_, r)| r)).collect();
    for word in ["estimate", "database", "assemblies", "items", "connections", "cabinet-rules", "crew-rates", "mounting-heights", "shapes", "prices", "vif", "field-sheet", "ifc", "gltf", "bcf"] {
        let out = Out::from_word(word).unwrap_or_else(|| panic!("{word} is not written"));
        assert!(all.contains(&row(out)), "{word} has no row");
    }
}

#[test]
fn a_row_under_a_head_is_reached_by_the_head_and_the_head_by_its_sheet() {
    let mut doc = crate::build_doc("/nonexistent/sheets-498x.json".to_string(), None).expect("a new job");
    let of = |ways: &[(String, String)], n: &str| ways.iter().find(|(c, _)| c == n).map(|(_, o)| o.clone());
    let shut = ways(&doc, None);
    assert_eq!(of(&shut, "Shapes (CSV)").as_deref(), Some("Export: Database"));
    assert_eq!(of(&shut, "Export: Database").as_deref(), Some("Export"));
    assert_eq!(of(&shut, "IFC").as_deref(), Some("Export"));
    assert_eq!(of(&shut, "Bid").as_deref(), Some("Import: Bids"));
    // Open, with one head open: its rows and the first ones are in view, and the other heads' are not.
    doc.glass.menu = Some(Menu::Write);
    doc.glass.head = Some(Head::Database);
    let open = ways(&doc, Some(Menu::Write));
    assert_eq!(of(&open, "Shapes (CSV)"), None);
    assert_eq!(of(&open, "Export: Database"), None);
    assert_eq!(of(&open, "Job page").as_deref(), Some("Export: Reports"));
}

#[test]
fn nothing_said_on_the_screen_is_for_whoever_types_commands() {
    let to_compare = format!("wrote a: a copy for Architect. When it comes back: {} compare b a", buildos_world::name::WORD);
    for (told, shown) in [
        ("wrote a: 13 issues\n  not handed over: 111 penetrations (work to do, not a clash; --holes adds them)", "wrote a: 13 issues\n  not handed over: 111 penetrations (work to do, not a clash)"),
        ("wrote a: the homeowner's page, Price $468,084.30\n  \"Price good until\" is left off: no date given (--good-until 2027-01-31)", "wrote a: the homeowner's page, Price $468,084.30\n  \"Price good until\" is left off: no date given"),
        (to_compare.as_str(), "wrote a: a copy for Architect"),
        ("  A held price is not taken: if it is right, set it, or bring the list again with --take-far", "  A held price is not taken: if it is right, set it"),
        ("made up: nothing is filled in; tab B has prices, $5,000.00: read it with --tab \"B\"", "made up: nothing is filled in; tab B has prices, $5,000.00"),
        ("a plain line (with brackets); and more. And more", "a plain line (with brackets); and more. And more"),
    ] {
        assert_eq!(for_the_screen(told), shown);
        assert!(!is_a_command(&for_the_screen(told)));
    }
}

#[test]
fn a_reply_is_read_outcome_first_and_a_line_for_nothing_is_not_there() {
    assert_eq!(in_order("\u{201c}house shapes\u{201d} (CSV): 101 rows under its headings\n  set: 0\n  the same as the job already has: 27\n  not used: 0\n  NOTE: one thing"), "\u{201c}house shapes\u{201d}: 101 lines read, 0 set\nthe same as the job already has: 27\nNote: one thing");
    assert_eq!(in_order("the book: brought in whole\nthe tab Items: 2 rows under its headings\n  set: 1\n    Range: added\n  not used: 1\nin all: 1 set; 1 row refused"), "the book: brought in whole\nin all: 1 set; 1 row refused\nthe tab Items: 2 lines read, 1 set\nRange: added\nnot used: 1");
    assert_eq!(in_order("row 2: wall: 30 ft\n1 value was measured; 3 rows were blank and left alone"), "1 value was measured; 3 rows were blank and left alone\nrow 2: wall: 30 ft");
    assert!(to_see("not used: 1") && !to_see("not used: 0") && !to_see("Range: added"));
}

/// A file kept in the repository for the demonstrations.
fn demo(file: &str) -> String {
    format!("{}/../../demos/{file}", env!("CARGO_MANIFEST_DIR"))
}

fn picks(doc: &Doc) -> Vec<String> {
    doc.glass.ask.as_ref().map(|a| a.picks.iter().map(|p| p.words.clone()).collect()).unwrap_or_default()
}

/// The line of the list with these words pressed.
fn press(doc: &mut Doc, words: &str) {
    let then = doc.glass.ask.as_ref().and_then(|a| a.picks.iter().find(|p| p.words.starts_with(words))).unwrap_or_else(|| panic!("no {words} in {:?}", picks(doc))).then.clone();
    picked(doc, then);
}

/// A job not yet saved, in a folder of its own that is there (a drawing's place is kept from the job's folder).
fn new_doc() -> Doc {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("sheets-498x-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    crate::build_doc(dir.join("job.json").to_str().unwrap().to_string(), None).expect("a new job")
}

/// The job the command line's function leaves with the same file and flags.
fn theirs(doc: &Doc, from: &str, file_at: &str, kind: FileKind, flags: &[(&str, Option<&str>)]) -> String {
    let (mut job, _) = file::load(from).unwrap();
    let mut f = Flags::new("import", kind.import_word().unwrap());
    for (n, v) in flags {
        f.push(n, *v);
    }
    buildos_files::bring(&mut job, doc.path.to_str().unwrap(), file_at, kind, &f).unwrap();
    job.derive();
    file::save(&mut job)
}

/// Its unit is asked next, by the program that reads it apart, which a test is not: demos/outinw.sh i5 has that.
#[test]
fn a_makers_model_is_asked_what_it_is() {
    let (mut doc, hood) = (new_doc(), demo("maker-shape/range-hood.obj"));
    let before = file::save(&mut doc.job);
    super::super::bring(&mut doc, Bring::Any, &hood);
    assert_eq!(picks(&doc), ["Equipment", "Fixture", "Furnishing"]);
    assert_eq!(file::save(&mut doc.job), before, "nothing is in the job until it is said what the thing is");
}

#[test]
fn a_cad_drawing_comes_in_by_any_file_under_the_level_on_show_and_not_without_a_level() {
    let (mut doc, dxf) = (new_doc(), demo("dxf/plan-inches.dxf"));
    super::super::bring(&mut doc, Bring::Any, &dxf);
    assert!(doc.message.starts_with("Can't add the drawing: this job has no level"), "{}", doc.message);
    doc.job = buildos_world::sample::house();
    super::super::bring(&mut doc, Bring::Any, &dxf);
    assert!(doc.message.starts_with("Imported the CAD drawing"), "{}", doc.message);
    assert!(file::save(&mut doc.job).contains("plan-inches"));
    assert!(!is_a_command(&doc.message), "{}", doc.message);
}

#[test]
fn a_model_brings_its_runs_alone_when_that_is_the_row() {
    let dir = std::env::temp_dir().join(format!("sheets-498x-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ifc = dir.join("house.ifc");
    std::fs::write(&ifc, buildos_ifc::write::export(&mut buildos_world::sample::house(), "house.ifc", &buildos_world::job::now()).unwrap().text).unwrap();
    let ifc = ifc.to_str().unwrap().to_string();
    let mut doc = new_doc();
    super::super::bring(&mut doc, Bring::Systems, &ifc);
    assert!(doc.message.contains("Add the building's levels first"), "{}", doc.message);
    // The house's levels, with no house on them.
    let how = buildos_world::editing::Entered { status: buildos_world::value::Status::Assumed, source: "made up" };
    buildos_world::editing::storey(&mut doc.job, "first floor", "0 ft", "9 ft", how).unwrap();
    buildos_world::editing::storey(&mut doc.job, "second floor", "10 ft", "9 ft", how).unwrap();
    let before = file::save(&mut doc.job);
    let walls = before.matches("\"pl::wall\"").count();
    super::super::bring(&mut doc, Bring::Systems, &ifc);
    assert!(doc.message.starts_with("Imported the IFC model, MEP only"), "{}", doc.message);
    let has = file::save(&mut doc.job);
    assert_eq!(has, theirs(&doc, &before, &ifc, FileKind::DesignersModel, &[("--status", Some("Assumed")), ("--source", Some("house.ifc, brought in on screen")), ("--only", Some("runs"))]));
    assert!(has != before && has.matches("\"pl::wall\"").count() == walls, "runs and no wall");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_bid_on_two_tabs_is_asked_its_tab_and_then_whose_it_is() {
    let dir = std::env::temp_dir().join(format!("sheets-498x-bid-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut doc = new_doc();
    doc.job = buildos_world::sample::house_priced();
    let scope = dir.join("scope.csv").to_str().unwrap().to_string();
    let mut flags = Flags::new("export", "subcontractor");
    flags.push("--division", Some("9"));
    buildos_files::write::write(&mut doc.job, "job.json", &scope, Out::Estimate, &flags).unwrap();
    let rows = buildos_sheets::read(&std::fs::read(&scope).unwrap(), None).unwrap().rows;
    let tab = |name: &str, total: &str| buildos_sheets::Tab {
        name: name.into(),
        rows: rows.iter().map(|r| {
            let mut r = r.clone();
            if r.first().is_some_and(|c| c == "Total") {
                r.resize(r.len().max(2), String::new());
                r[1] = total.into();
            }
            r.into_iter().map(|c| if c.is_empty() { buildos_sheets::Cell::Empty } else { buildos_sheets::Cell::Text(c) }).collect()
        }).collect(),
        head: 0,
        widths: vec![12.0; 14],
    };
    let two = dir.join("two tabs.xlsx").to_str().unwrap().to_string();
    std::fs::write(&two, buildos_sheets::xlsx_of("bid", &[tab("Base bid", "21500"), tab("Alternate", "19000")]).unwrap()).unwrap();
    super::super::bring(&mut doc, Bring::Bid, &two);
    assert_eq!(picks(&doc), ["Base bid", "Alternate"]);
    press(&mut doc, "Alternate");
    assert!(picks(&doc).contains(&"two tabs".to_string()), "{:?}", picks(&doc));
    press(&mut doc, "two tabs");
    assert!(doc.message.starts_with("Imported the bid") && doc.message.contains("$19,000.00") && !is_a_command(&doc.message), "{}", doc.message);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_job_of_its_own_is_opened_and_not_imported_and_a_copy_lists_a_thing_once() {
    let dir = std::env::temp_dir().join(format!("sheets-498x-copy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let at = |n: &str| dir.join(n).to_str().unwrap().to_string();
    let mut doc = new_doc();
    doc.job = buildos_world::sample::house();
    std::fs::write(at("other.json"), file::save(&mut doc.job)).unwrap();
    super::super::bring(&mut doc, Bring::Any, &at("other.json"));
    assert!(doc.message.contains("is a job of its own") && doc.glass.ask.is_none(), "{}", doc.message);
    std::fs::write(at("copy.json"), copyback::copy_for(&mut doc.job, "Reyes Plumbing").unwrap()).unwrap();
    super::super::bring(&mut doc, Bring::Copy, &at("copy.json"));
    assert!(doc.message.starts_with("Job copy from Reyes Plumbing") && doc.message.contains("nothing in it to take"), "{}", doc.message);
    let _ = std::fs::remove_dir_all(&dir);
}
