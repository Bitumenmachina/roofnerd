//! What a file is (call 242 point 1): one rule, for the command line and the window alike. It is an offer: nothing comes in until
//! the file is brought in, and where a file could be two things both are said, the first being the likelier.
//!
//! The ending of a file says which reader looks at it, and the reader decides whether the file is what its ending says: a table
//! is a kind when that kind's own reader finds the headings it needs (the tables' own tests; this file keeps no list of
//! headings); a file with the wrong ending is not read, with the reader's reason, and is never guessed from its inside.

use buildos_world::name::NAME;
use buildos_world::{database, fieldsheet, file, tables};

/// What a file may be. `MeasuredMarks` is not something a file is said to be: it is the marks of a PDF, brought in as
/// quantities, and is named so that `bring` has a word for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plan,
    MakerSheet,
    Scan,
    DesignersModel,
    MakersModel,
    FieldSheet,
    MyDatabase,
    Assemblies,
    Items,
    Shapes,
    Connections,
    CabinetRules,
    CrewRates,
    MountingHeights,
    PriceList,
    PriorEstimate,
    /// A bid request filled in and come back.
    Bid,
    /// A job of this program: opened, not brought in.
    Job,
    MeasuredMarks,
}

impl Kind {
    /// The words for it, as they are on the screen.
    pub fn words(self) -> &'static str {
        match self {
            Kind::Plan => "a plan",
            Kind::MakerSheet => "a maker's sheet",
            Kind::Scan => "a scan",
            Kind::DesignersModel => "a designer's model",
            Kind::MakersModel => "a maker's model",
            Kind::FieldSheet => "a field sheet",
            Kind::MyDatabase => "my database",
            Kind::Assemblies => "assemblies",
            Kind::Items => "items",
            Kind::Shapes => "shapes",
            Kind::Connections => "connections",
            Kind::CabinetRules => "cabinet rules",
            Kind::CrewRates => "crew rates",
            Kind::MountingHeights => "mounting heights",
            Kind::PriceList => "a price list",
            Kind::PriorEstimate => "a prior estimate",
            Kind::Bid => "a bid",
            Kind::Job => "a job",
            Kind::MeasuredMarks => "measured marks",
        }
    }

    /// The word `buildos import` takes for it; none for a kind that is not brought in by that verb.
    pub fn import_word(self) -> Option<&'static str> {
        Some(match self {
            Kind::MakerSheet => "spec",
            Kind::Scan => "scan",
            Kind::DesignersModel => "ifc",
            Kind::MakersModel => "maker-model",
            Kind::FieldSheet => "field-sheet",
            Kind::MyDatabase => "database",
            Kind::Assemblies => "assemblies",
            Kind::Items => "items",
            Kind::Shapes => "shapes",
            Kind::Connections => "connections",
            Kind::CabinetRules => "cabinet-rules",
            Kind::CrewRates => "crew-rates",
            Kind::MountingHeights => "mounting-heights",
            Kind::PriceList => "prices",
            Kind::PriorEstimate => "prior",
            Kind::Bid => "bid",
            Kind::MeasuredMarks => "marks",
            Kind::Plan | Kind::Job => return None,
        })
    }

    /// The kind an `import` word names.
    pub fn from_import_word(word: &str) -> Option<Kind> {
        [Kind::MakerSheet, Kind::Scan, Kind::DesignersModel, Kind::MakersModel, Kind::FieldSheet, Kind::MyDatabase, Kind::Assemblies, Kind::Items, Kind::Shapes, Kind::Connections, Kind::CabinetRules, Kind::CrewRates, Kind::MountingHeights, Kind::PriceList, Kind::PriorEstimate, Kind::Bid, Kind::MeasuredMarks]
            .into_iter()
            .find(|k| k.import_word() == Some(word))
    }
}

/// One thing a file may be, and what is said of it (a plan with measured marks says how many).
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub kind: Kind,
    pub words: String,
}

fn said(kind: Kind) -> Said {
    Said { kind, words: kind.words().to_string() }
}

/// The two answers for a file (call 247 point 2): what it is said to be, and every kind whose reader would take it.
#[derive(Clone, Debug, PartialEq)]
pub struct Answers {
    /// What it is said to be, the likelier first: the line `buildos kind` prints and the list the window shows.
    pub said: Vec<Said>,
    /// Every kind whose reader would take it, what is said first: for a person who says it is something else.
    pub taken_by: Vec<Said>,
}

impl Answers {
    fn same(said: Vec<Said>) -> Answers {
        Answers { taken_by: said.clone(), said }
    }
}

/// What the file at `path` is said to be, in order, the likelier first. `Ok` and empty: it is not a kind the program reads. `Err`: it
/// is not read, and why.
pub fn of(path: &str) -> Result<Vec<Said>, String> {
    answers(path).map(|a| a.said)
}

/// Every kind whose reader would take the file at `path`, what it is said to be first.
pub fn taken_by(path: &str) -> Result<Vec<Said>, String> {
    answers(path).map(|a| a.taken_by)
}

/// Both answers for the file at `path`.
pub fn answers(path: &str) -> Result<Answers, String> {
    let ending = ending_of(path);
    // A file is opened only for an ending the program reads; for any other, its first six bytes are read, and no more, to know a DWG by
    // how it begins (call 327, point 1). A file that cannot be opened, or is shorter, is not a kind the program reads.
    if !matches!(ending.as_str(), "pdf" | "png" | "jpg" | "jpeg" | "tif" | "tiff" | "dxf" | "ply" | "las" | "laz" | "e57" | "ifc" | "obj" | "step" | "stp" | "dwg" | "csv" | "xlsx" | "xls" | "ods" | "json") {
        use std::io::Read as _;
        let mut head = [0u8; 6];
        let begins = std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut head)).is_ok();
        return if begins && buildos_bodies::written_as_dwg(&head) { dwg_answers(&head) } else { Ok(Answers::same(Vec::new())) };
    }
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    answers_of_bytes(path, &bytes)
}

/// What a file whose bytes are in hand is said to be.
pub fn of_bytes(path: &str, bytes: &[u8]) -> Result<Vec<Said>, String> {
    answers_of_bytes(path, bytes).map(|a| a.said)
}

/// Both answers for a file whose bytes are in hand.
pub fn answers_of_bytes(path: &str, bytes: &[u8]) -> Result<Answers, String> {
    use buildos_plans::Sort;
    let ending = ending_of(path);
    let plan_of = |want: Sort| -> Result<(usize, Sort), String> {
        let (sort, pages, _) = buildos_plans::size_of(bytes, 1)?;
        if sort != want {
            return Err(format!("the file is not what its ending says: it is a {}", sort.said()));
        }
        Ok((pages, sort))
    };
    let one = |words: String| Ok(Answers::same(vec![Said { kind: Kind::Plan, words }]));
    // A file that begins as a DWG does is one, whatever it is called (call 327, point 1).
    if buildos_bodies::written_as_dwg(bytes) {
        return dwg_answers(bytes);
    }
    match ending.as_str() {
        "pdf" => {
            plan_of(Sort::Pdf)?;
            // The measured marks of its first page, counted as `buildos marks` and `import marks` count them.
            let (measured, unread) = buildos_plans::marks::read(bytes, 1).map(|got| crate::marks::measured_and_unread(&got)).unwrap_or((0, 0));
            let mark = |n: usize| if n == 1 { "mark" } else { "marks" };
            let words = match (measured, unread) {
                (0, 0) => "a plan".to_string(),
                (m, 0) => format!("a plan, with {m} measured {}", mark(m)),
                (0, u) => format!("a plan, with no measured marks ({u} not read)"),
                (m, u) => format!("a plan, with {m} measured {} ({u} more not read)", mark(m)),
            };
            Ok(Answers::same(vec![Said { kind: Kind::Plan, words }, said(Kind::MakerSheet)]))
        }
        "png" | "jpg" | "jpeg" => {
            plan_of(if ending == "png" { Sort::Png } else { Sort::Jpeg })?;
            one("a plan (a picture)".into())
        }
        "tif" | "tiff" => {
            let (pages, _) = plan_of(Sort::Tiff)?;
            one(if pages > 1 { format!("a plan (a picture of {pages} pages)") } else { "a plan (a picture)".to_string() })
        }
        "dxf" => {
            plan_of(Sort::Dxf)?;
            one("a plan (a CAD drawing)".into())
        }
        "ply" | "las" | "laz" | "e57" => {
            use buildos_plans::scan::Kind as S;
            let want = match ending.as_str() {
                "ply" => S::Ply,
                "las" => S::Las,
                "laz" => S::Laz,
                _ => S::E57,
            };
            match buildos_plans::scan::kind_of(bytes) {
                Some(k) if k == want => Ok(Answers::same(vec![said(Kind::Scan)])),
                Some(k) => Err(format!("the file is not what its ending says: it is {} {} file", if k == S::E57 { "an" } else { "a" }, k.said())),
                None => Err("it is not a scan file of a kind this program reads (PLY, LAS, LAZ or E57)".to_string()),
            }
        }
        "ifc" => ifc_answers(bytes),
        // A maker's body (call 307): an OBJ file, or a STEP file whose schema is not IFC. A STEP file of an IFC schema is a model like any other.
        "obj" => {
            if !buildos_bodies::looks_like_obj(bytes) {
                return Err("the file is not what its ending says: it has no vertex line (v x y z), which an OBJ file has".to_string());
            }
            Ok(Answers::same(vec![said(Kind::MakersModel)]))
        }
        "step" | "stp" => match buildos_bodies::step_schema(bytes) {
            Some(schema) if schema.to_ascii_uppercase().starts_with("IFC") => ifc_answers(bytes),
            _ if buildos_bodies::written_as_step(bytes) => Ok(Answers::same(vec![said(Kind::MakersModel)])),
            _ => Err("the file is not what its ending says: it is not written as a STEP file (ISO-10303-21 first)".to_string()),
        },
        // A maker's DWG model (call 320): a file that begins as a DWG does.
        "dwg" => Err("the file is not what its ending says: it is not written as a DWG file".to_string()),
        "csv" | "xlsx" => table_answers(bytes, ending == "xlsx"),
        // Said for what it is and what to save it as (contract 461S); under one of these endings nothing else is read.
        "xls" | "ods" => Err(buildos_sheets::not_read(bytes).unwrap_or_else(|| "it is not a table of a kind this program reads: save it as XLSX or CSV".to_string())),
        "json" => {
            let text = std::str::from_utf8(bytes).map_err(|_| "it is not text".to_string())?;
            file::load(text).map(|_| Answers::same(vec![said(Kind::Job)])).map_err(|why| why.to_string())
        }
        _ => Ok(Answers::same(Vec::new())),
    }
}

/// A file that begins as a DWG does: a maker's model, read no further than how it begins; one the reader refuses by its first six bytes
/// (saved before Release 13, or in a year not read) is refused in the import's words (call 327, point 2; call 331, point 5).
fn dwg_answers(bytes: &[u8]) -> Result<Answers, String> {
    if let Some(why) = buildos_bodies::refused_by_first_bytes(bytes) {
        return Err(why);
    }
    Ok(Answers::same(vec![said(Kind::MakersModel)]))
}

/// A model written as IFC: a designer's model where it has a level and a wall or a floor, and a maker's model besides.
fn ifc_answers(bytes: &[u8]) -> Result<Answers, String> {
    let model = buildos_ifc::step::parse(bytes)?;
    Ok(Answers::same(if has_a_level_and_a_wall_or_floor(&model) { vec![said(Kind::DesignersModel), said(Kind::MakersModel)] } else { vec![said(Kind::MakersModel)] }))
}

/// The answers for a table, by each table's own reader. A particular table whose reader finds every heading it needs is said alone, the
/// first of them in this order: a field sheet, assemblies, items, shapes, connections, cabinet rules, crew rates, mounting heights. A price list and a prior estimate
/// are said only where there is no particular table (a prior estimate first where there is a quantity or an amount column). A workbook
/// with two or more tabs named as the program's tables is my database. Everything the readers take is in `taken_by`.
fn table_answers(bytes: &[u8], workbook: bool) -> Result<Answers, String> {
    use buildos_sheets::Sort;
    if let Some(why) = buildos_sheets::not_read(bytes) {
        return Err(why);
    }
    if buildos_sheets::sort_of(bytes) != Some(if workbook { Sort::Xlsx } else { Sort::Csv }) {
        return Err(format!("the file is not what its ending says: it is {}", match buildos_sheets::sort_of(bytes) {
            Some(Sort::Csv) => "a CSV file",
            Some(Sort::Xlsx) => "an XLSX workbook",
            None => "not a table",
        }));
    }
    // Which tab is read: the first, or, in a workbook with exactly one tab named as one of the program's tables, that tab.
    let (mut sheet_name, mut named) = (None, 0);
    if workbook {
        let names: Vec<String> = buildos_sheets::read_tabs(bytes)?.into_iter().map(|t| t.name).collect();
        named = database::tabs_named(&names);
        if database::is_database(&names) {
            return Ok(Answers::same(vec![said(Kind::MyDatabase)]));
        }
        if named == 1 {
            sheet_name = names.into_iter().find(|n| database::tabs_named(std::slice::from_ref(n)) == 1);
        }
    }
    // A workbook whose first tab is no table (a cover) and has one that reads as an estimate is that tab (call 543 point 9); where
    // none does and one reads as a price list, it is that one (call 542).
    let (mut estimate, mut behind) = (None, None);
    if workbook && sheet_name.is_none() {
        match estimate_sheets(bytes)? {
            its if its.first_reads || its.all.len() < 2 => {}
            its => match its.reads.as_slice() {
                [] => match crate::bring::price_list_sheet(bytes, "") {
                    Ok((list, Some(_))) => behind = Some(list),
                    _ => return Err(its.none_said()),
                },
                [one] => {
                    sheet_name = Some(one.clone());
                    estimate = Some(format!("the sheet \"{one}\""));
                }
                several => {
                    sheet_name = several.first().cloned();
                    estimate = Some(format!("name the sheet: {}", quoted(several)));
                }
            },
        }
    }
    let sheet = match behind {
        Some(list) => list,
        None => buildos_sheets::read(bytes, sheet_name.as_deref())?,
    };
    let rows = &sheet.rows;
    let (particular, general) = kinds_of(rows);
    // The sheet to quote come back is a price list, though its Quantity and Work columns are a prior estimate's (call 389).
    let quote_sheet = tables::quote_sheet_headings(rows);
    let said_kinds: Vec<Kind> = match particular.first() {
        Some(first) => vec![*first],
        None if quote_sheet => vec![Kind::PriceList],
        // A bid request come back is said before the estimate its columns also make it (contract 498X): the window asks which.
        None if bid_headings(rows) => [Kind::Bid].into_iter().chain(general.iter().copied()).collect(),
        None => general.clone(),
    };
    // What the readers take: what is said first, then the rest, then my database for a workbook with one tab named as a table.
    let mut taken: Vec<Kind> = said_kinds.clone();
    for k in particular.iter().chain(&general) {
        if !taken.contains(k) {
            taken.push(*k);
        }
    }
    if named == 1 {
        taken.push(Kind::MyDatabase);
    }
    let said = |k: Kind| match &estimate {
        Some(sheet) if k == Kind::PriorEstimate => Said { kind: k, words: format!("{} ({sheet})", k.words()) },
        _ => said(k),
    };
    Ok(Answers { said: said_kinds.into_iter().map(said).collect(), taken_by: taken.into_iter().map(said).collect() })
}

/// Which sheets of a workbook read as an estimate made before, by its own reader.
struct EstimateSheets {
    all: Vec<String>,
    reads: Vec<String>,
    /// Whether the first sheet, which is the one read unasked, is a table of some kind.
    first_reads: bool,
}

impl EstimateSheets {
    fn none_said(&self) -> String {
        format!("none of its sheets ({}) reads as an estimate: one has a column for what each line is and one for what it comes to; name one with --sheet", quoted(&self.all))
    }
}

fn quoted(names: &[String]) -> String {
    names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ")
}

fn estimate_sheets(bytes: &[u8]) -> Result<EstimateSheets, String> {
    let tabs = buildos_sheets::read_tabs(bytes)?;
    Ok(EstimateSheets {
        first_reads: tabs.first().is_some_and(|t| a_table(&t.rows)),
        reads: tabs.iter().filter(|t| tables::prior_reads(&t.rows)).map(|t| t.name.clone()).collect(),
        all: tabs.into_iter().map(|t| t.name).collect(),
    })
}

/// Whether rows are a table of any kind the program reads.
fn a_table(rows: &[Vec<String>]) -> bool {
    let (particular, general) = kinds_of(rows);
    !particular.is_empty() || !general.is_empty()
}

/// The sheet of a file an estimate made before is on: the one asked for; a CSV file's own; a workbook's one sheet that reads as an
/// estimate. Where none does, or several do, they are named (call 543 point 9).
pub fn estimate_sheet(bytes: &[u8], asked: Option<&str>) -> Result<buildos_sheets::Sheet, String> {
    if asked.is_some() || buildos_sheets::sort_of(bytes) != Some(buildos_sheets::Sort::Xlsx) {
        return buildos_sheets::read(bytes, asked);
    }
    let its = estimate_sheets(bytes)?;
    match its.reads.as_slice() {
        // One sheet alone: its own refusal says what it lacks.
        [] if its.all.len() < 2 => buildos_sheets::read(bytes, None),
        [] => Err(its.none_said()),
        [one] => buildos_sheets::read(bytes, Some(one)),
        several => Err(format!("{} of its sheets read as an estimate ({}): name the one with --sheet", several.len(), quoted(several))),
    }
}

/// The kinds a table's rows are by each reader's own test: the particular tables, then a price list and a prior estimate.
fn kinds_of(rows: &[Vec<String>]) -> (Vec<Kind>, Vec<Kind>) {
    let particular: Vec<Kind> = [
        (fieldsheet::field_sheet_headings(rows), Kind::FieldSheet),
        (tables::assemblies_headings(rows), Kind::Assemblies),
        (tables::items_headings(rows), Kind::Items),
        (tables::shapes_headings(rows), Kind::Shapes),
        (tables::connections_headings(rows), Kind::Connections),
        (tables::cabinet_rules_headings(rows), Kind::CabinetRules),
        (tables::crew_rates_headings(rows), Kind::CrewRates),
        (tables::mounting_heights_in(&mut buildos_world::Job::new("", "", ""), rows, None).is_ok(), Kind::MountingHeights),
    ]
    .into_iter()
    .filter(|(yes, _)| *yes)
    .map(|(_, k)| k)
    .collect();
    // A table with a quantity or an amount column is a prior estimate before it is a price list.
    let (prices, prior) = (tables::prices_headings(rows), tables::prior_headings(rows));
    let general: Vec<Kind> = if tables::prior_has_quantity_or_amount(rows) {
        [(prior, Kind::PriorEstimate), (prices, Kind::PriceList)]
    } else {
        [(prices, Kind::PriceList), (prior, Kind::PriorEstimate)]
    }
    .into_iter()
    .filter(|(yes, _)| *yes)
    .map(|(_, k)| k)
    .collect();
    (particular, general)
}

/// Whether a row has the bid request's own headings: its Ref, its Scope and its Unit price. (`bids::has_headings` finds the row to read once
/// a sheet is known to be a bid, and takes any row with a Ref: too little to tell a bid from another table by.)
fn bid_headings(rows: &[Vec<String>]) -> bool {
    let has = |r: &[String], h: &str| r.iter().any(|c| c.trim().eq_ignore_ascii_case(h));
    rows.iter().take(40).any(|r| ["Ref", "Scope", "Unit price"].iter().all(|h| has(r, h)))
}

/// A level, and a wall or a floor slab, anywhere in the file: the test for a designer's model. How the file
/// joins the two (held on the level, or made part of it) is the writer's choice and is not asked (call 242, as built).
fn has_a_level_and_a_wall_or_floor(model: &buildos_ifc::step::File) -> bool {
    let any = |is: &dyn Fn(&str) -> bool| model.entities.values().any(|e| is(&e.name));
    let built = |name: &str| (name.starts_with("IFCWALL") || name.starts_with("IFCSLAB")) && !name.ends_with("TYPE");
    any(&|name| name == "IFCBUILDINGSTOREY") && any(&built)
}

fn ending_of(path: &str) -> String {
    std::path::Path::new(path).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default()
}

/// The words for what a file may be: the first, then "or" and the others.
pub fn said_of(kinds: &[Said]) -> String {
    match kinds {
        [] => format!("not a kind {NAME} reads"),
        [one] => one.words.clone(),
        [a, b] => format!("{}, or {}", a.words, b.words),
        [init @ .., last] => format!("{}, or {}", init.iter().map(|k| k.words.as_str()).collect::<Vec<_>>().join(", "), last.words),
    }
}

/// The line `buildos kind` prints for a file.
pub fn line(path: &str) -> String {
    match of(path) {
        Ok(kinds) => format!("{path}: {}", said_of(&kinds)),
        Err(why) => format!("{path}: not read: {why}"),
    }
}
