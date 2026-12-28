//! A job written out as a file of a kind: the body of each verb that writes one, moved here from the command line (call 242 point 2)
//! so that the command line and the window call the one function. It writes the file asked for and says what it holds; the job
//! is read and is not changed.

use buildos_world::name::WORD;
use std::fmt::Write as _;

use buildos_world::file;
use buildos_world::Job;

use crate::bring::Flags;
use crate::said::{count, table_bytes};
use buildos_world::export::title;

/// What is written out. A new kind is a row here and an arm in `write`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    MyDatabase,
    Assemblies,
    Items,
    Connections,
    CabinetRules,
    CrewRates,
    MountingHeights,
    Shapes,
    Prices,
    /// What is to verify in the field, as a list.
    VerifyList,
    /// The sheet to fill on site.
    FieldSheet,
    /// The building as an IFC4 model.
    Ifc,
    /// The house as one glTF file.
    Gltf,
    /// The clashes as an issue list (BCF).
    Issues,
    /// The estimate, or one lens on it (`estimate`, `supplier`, `subcontractor` or `sub`, `pm`).
    Estimate,
}

impl Out {
    /// The word `buildos export` takes for it; none for a word it does not take.
    pub fn from_word(word: &str) -> Option<Out> {
        Some(match word {
            "database" => Out::MyDatabase,
            "assemblies" => Out::Assemblies,
            "items" => Out::Items,
            "connections" => Out::Connections,
            "cabinet-rules" => Out::CabinetRules,
            "crew-rates" => Out::CrewRates,
            "mounting-heights" => Out::MountingHeights,
            "shapes" => Out::Shapes,
            "prices" => Out::Prices,
            "vif" => Out::VerifyList,
            "field-sheet" => Out::FieldSheet,
            "ifc" => Out::Ifc,
            "gltf" => Out::Gltf,
            "bcf" => Out::Issues,
            "estimate" | "supplier" | "subcontractor" | "sub" | "pm" => Out::Estimate,
            _ => return None,
        })
    }
}

macro_rules! say {
    ($out:expr, $($arg:tt)*) => {{
        let _ = writeln!($out, $($arg)*);
    }};
    ($out:expr) => {{
        let _ = writeln!($out);
    }};
}

/// What is written out is never written over a job: not the job it is written from, and not any other file that is a job,
/// whatever its name ends in (J17C-1).
pub fn refuse_over_a_job(path: &str, other: &str) -> Result<(), String> {
        let same = match (std::fs::canonicalize(path), std::fs::canonicalize(other)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        if same {
            return Err(format!("{other} is the job itself: what is written out of a job is not written over it. Give the table a name of its own"));
        }
        if std::fs::read_to_string(other).ok().is_some_and(|text| file::load(&text).is_ok()) {
            return Err(format!("{other} is a job: what is written out is not written over a job. Give the table a name that is not in use"));
        }
    Ok(())
}

/// The job written out as a file of a kind. `job_file` is the job's own file as it is said, `out` the file written, `flags`
/// what the verb was given beside them. Returns what is said.
pub fn write(mut job: &mut Job, job_file: &str, out: &str, kind: Out, flags: &Flags) -> Result<String, String> {
    use buildos_world::tables;
    let (path, other) = (job_file, out);
    let what = flags.what.as_str();
    let mut told = String::new();
    // How sure what is entered is and where it came from is looked at whatever is written, as it was before (a flag that is wrong is refused first).
    flags.how()?;
    match kind {
        Out::MyDatabase => {
            flags.only(&[])?;
            told.push_str(&database_out(job, path, other)?);
            Ok(told)
        }
        Out::Assemblies => {
            flags.only(&[])?;
            let rows = tables::assemblies_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, "Assemblies", &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: the assemblies of {path}, {} under its headings", count(rows.len() - 1, "row", "rows"));
            Ok(told)
        }
        // What is to verify in the field, as a sheet to print and take to the job.
        Out::VerifyList => {
            flags.only(&[])?;
            let (rows, questions) = buildos_world::vif::verify_sheet(&mut job);
            let bytes = if other.to_lowercase().ends_with(".xlsx") {
                let tab = buildos_sheets::Tab { name: "Field list".into(), rows: rows.iter().map(|r| r.iter().map(|c| if c.is_empty() { buildos_sheets::Cell::Empty } else { buildos_sheets::Cell::Text(c.clone()) }).collect()).collect(), head: 0, widths: vec![6.0, 14.0, 24.0, 44.0, 52.0, 28.0, 30.0] };
                buildos_sheets::xlsx_of(&title(job), &[tab])?
            } else {
                buildos_sheets::csv(&rows).into_bytes()
            };
            std::fs::write(other, bytes).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: what is to verify in the field in {path}, {} under its headings, the most dollars first", count(questions, "row", "rows"));
            Ok(told)
        }
        // The list to verify as a sheet to fill on site, a row for each value to measure (call 234); and what was found, brought back.
        Out::FieldSheet => {
            flags.only(&[])?;
            let sheet = buildos_world::fieldsheet::make(&mut job);
            let mut rows = sheet.table();
            // Its last row says its rows share lines. It has no reference, so it is never read back as a measurement.
            if !sheet.rows.is_empty() {
                let mut foot = vec![String::new(); rows[0].len()];
                foot[2] = buildos_world::vif::vif(job).once_said();
                rows.push(foot);
            }
            let bytes = if other.to_lowercase().ends_with(".xlsx") {
                use buildos_sheets::Cell;
                let cells: Vec<Vec<Cell>> = rows
                    .iter()
                    .enumerate()
                    .map(|(r, row)| {
                        row.iter()
                            .enumerate()
                            .map(|(c, text)| match (r, c, sheet.rows.get(r.wrapping_sub(1)).and_then(|x| x.dollars)) {
                                _ if text.is_empty() => Cell::Empty,
                                (r, 5, Some(dollars)) if r >= 1 => Cell::Dollars(dollars),
                                _ => Cell::Text(text.clone()),
                            })
                            .collect()
                    })
                    .collect();
                let tab = buildos_sheets::Tab { name: "Field sheet".into(), rows: cells, head: 0, widths: vec![24.0, 34.0, 60.0, 18.0, 10.0, 14.0, 20.0, 16.0, 12.0, 40.0] };
                buildos_sheets::xlsx_of(&title(job), &[tab])?
            } else {
                buildos_sheets::csv(&rows).into_bytes()
            };
            std::fs::write(other, bytes).map_err(|e| format!("cannot write {other}: {e}"))?;
            let mut said = format!("wrote {other}: a sheet to fill on site from {path}: {} to measure, the most dollars first, each with its reference; fill As found, Measured by and On", count(sheet.rows.len(), "row", "rows"));
            if let Some(left) = sheet.left_said() {
                said.push_str(&format!("\n{left}"));
            }
            say!(told, "{said}");
            Ok(told)
        }
        Out::Items => {
            flags.only(&[])?;
            let rows = tables::items_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, "Items", &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: the items of {path}, {} under its headings", count(rows.len() - 1, "row", "rows"));
            Ok(told)
        }
        // Where the items connect (call 211): one row a connection.
        Out::Connections => {
            flags.only(&[])?;
            let rows = tables::connections_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, "Connections", &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: where the items of {path} connect, {} under its headings", count(rows.len() - 1, "row", "rows"));
            Ok(told)
        }
        // How a cabinet's code is read (call 215): one row a rule, to open, change and bring back in.
        Out::CabinetRules => {
            flags.only(&[])?;
            let rows = tables::cabinet_rules_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, "Cabinet codes", &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: how the codes of cabinets are read in {path}, {} under its headings", count(rows.len() - 1, "rule", "rules"));
            Ok(told)
        }
        // What an hour of each trade costs (call 464 part B): a row a trade, empty where no rate is entered.
        Out::CrewRates => {
            flags.only(&[])?;
            let rows = tables::crew_rates_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, buildos_world::database::CREWS_TAB, &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: the crew rates of {path}, {} under its headings", count(rows.len() - 1, "trade", "trades"));
            Ok(told)
        }
        // How high the things on a wall hang (call 493H), the table alone (contract 498X).
        Out::MountingHeights => {
            flags.only(&[])?;
            let rows = tables::mounting_heights_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, buildos_world::database::MOUNTING_TAB, &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: the mounting heights of {path}, {} under its headings", count(rows.len() - 1, "row", "rows"));
            Ok(told)
        }
        Out::Shapes => {
            flags.only(&[])?;
            let (rows, unused) = tables::shapes_out_counted(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, "Shapes", &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            // The job's own shapes that no item is drawn as are written with the rest (call 213 point 13).
            let tail = if unused.is_empty() { String::new() } else { format!("; no item is drawn as {} of them: {}", unused.len(), unused.join(", ")) };
            say!(told, "wrote {other}: the shapes the items of {path} are drawn as and the job's own, {} under its headings{tail}", count(rows.len() - 1, "row", "rows"));
            Ok(told)
        }
        Out::Prices => {
            flags.only(&[])?;
            let rows = tables::prices_out(&mut job);
            std::fs::write(other, table_bytes(&title(job), other, "Prices", &rows)?).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: the price list of {path}, {} under its headings", count(rows.len() - 1, "row", "rows"));
            Ok(told)
        }
        // The building as a model another trade's or a designer's program reads.
        Out::Ifc => {
            flags.only(&[])?;
            if !other.to_ascii_lowercase().ends_with(".ifc") {
                return Err(format!("{other}: a model is written as an .ifc file; name the file with that"));
            }
            let file = std::path::Path::new(other).file_name().and_then(|f| f.to_str()).unwrap_or("model.ifc");
            let written = buildos_ifc::write::export(&mut job, file, &buildos_world::job::now())?;
            std::fs::write(other, &written.text).map_err(|e| format!("cannot write {other}: {e}"))?;
            say!(told, "wrote {other}: the building of {path} as an IFC4 model, lengths in feet");
            // One of a thing is said as one: "1 roof", "1 piece of equipment".
            let one = |what: &str| what.strip_prefix("pieces ").map(|rest| format!("piece {rest}")).unwrap_or_else(|| what.strip_suffix('s').unwrap_or(what).to_string());
            say!(told, "  written: {}", written.made.iter().map(|(what, n)| format!("{n} {}", if *n == 1 { one(what) } else { what.clone() })).collect::<Vec<_>>().join(", "));
            say!(told, "  every value entered on each goes with it, with how sure it is and where it came from");
            for note in &written.notes {
                say!(told, "  {note}");
            }
            if !written.not_written.is_empty() {
                say!(told, "  not written (a building model has no place for it, or it has no shape):");
                // The model says each in a builder's words; here, at the command line, the command that writes the estimate out is
                // added to its line (call 209 point 3). The window adds where it is: Estimate workbook, under Write out.
                for ((what, ..), line) in written.not_written.iter().zip(written.not_written_said()) {
                    if what == "cost line" {
                        say!(told, "    {line} ({WORD} export estimate <job> <out.xlsx>)");
                    } else {
                        say!(told, "    {line}");
                    }
                }
            }
            Ok(told)
        }
        // The house as one file to look at anywhere (call 229): glTF, one named part for each thing the BIM file writes a body for.
        Out::Gltf => {
            flags.only(&[])?;
            if !other.to_ascii_lowercase().ends_with(".glb") {
                return Err(format!("{other}: the house is written as a .glb file; name the file with that"));
            }
            let written = buildos_ifc::gltf::export(&mut job)?;
            std::fs::write(other, &written.bytes).map_err(|e| format!("cannot write {other}: {e}"))?;
            let one = |what: &str| what.strip_prefix("pieces ").map(|rest| format!("piece {rest}")).unwrap_or_else(|| what.strip_suffix('s').unwrap_or(what).to_string());
            say!(told, "wrote {other}: the house of {path} as {} parts in one glTF file, in metres, up as the format has it", written.parts);
            say!(told, "  written: {}", written.made.iter().map(|(what, n)| format!("{n} {}", if *n == 1 { one(what) } else { what.clone() })).collect::<Vec<_>>().join(", "));
            say!(told, "  each part is named as the clash list names it, and coloured by what the estimate finishes it in");
            say!(told, "  not carried:");
            for line in &written.not_carried {
                say!(told, "    {line}");
            }
            Ok(told)
        }
        // The clashes as an issue list another program opens (call 228): each names its two things as the BIM file does.
        Out::Issues => {
            flags.only(&["--holes"])?;
            let lower = other.to_ascii_lowercase();
            if !(lower.ends_with(".bcfzip") || lower.ends_with(".bcf")) {
                return Err(format!("{other}: an issue list is written as a .bcfzip file; name the file with that"));
            }
            let holes = flags.has("--holes");
            let written = buildos_ifc::bcf::export(&mut job, holes, &buildos_world::job::now())?;
            std::fs::write(other, &written.bytes).map_err(|e| format!("cannot write {other}: {e}"))?;
            let issues = |n: usize| buildos_world::view::so_many(n, "issue");
            if written.issues.is_empty() {
                say!(told, "wrote {other}: the clashes of {path} as an issue list (BCF 2.1): there was no clash in the same space to hand over, so the file has no issue");
            } else {
                let clashes = written.findings + written.questions;
                let what = if written.holes > 0 { format!("{} to cut", buildos_world::view::so_many(written.holes, "hole")) } else { String::new() };
                let ways = if written.door_ways > 0 { format!("; in a door's way: {} ({} finding{}, {} to verify in the field)", written.door_ways, written.door_way_findings, if written.door_way_findings == 1 { "" } else { "s" }, written.door_ways - written.door_way_findings) } else { String::new() };
                say!(told, "wrote {other}: {} from the clashes of {path}, as an issue list (BCF 2.1)", issues(written.issues.len()));
                say!(told, "  in the same space: {clashes} ({} finding{}, {} to verify in the field){ways}{}", written.findings, if written.findings == 1 { "" } else { "s" }, written.questions, if what.is_empty() { String::new() } else { format!("; and {what}") });
                say!(told, "  each names its two things by the identifiers the IFC file written from the same job gives them, and has a view: where to stand and what to look at");
            }
            if written.holes_left > 0 {
                say!(told, "  not handed over: {} to cut (a run through a wall or a floor is work to do, not a clash; --holes adds them)", buildos_world::view::so_many(written.holes_left, "hole"));
            }
            if written.set_against > 0 {
                say!(told, "  not handed over: {} set against a wall (not a clash)", written.set_against);
            }
            if !written.issues.is_empty() {
                say!(told, "  not carried: a picture of the place; what each rests on beyond what the issue says; prices other than the dollars riding on a question");
            }
            Ok(told)
        }
        // The estimate, or one lens on it, as a workbook (its figures formulas) or as
        // rows of values: by the name of the file asked for.
        Out::Estimate => {
            use buildos_world::export::{self, Lens, Out};
            flags.only(if matches!(what, "subcontractor" | "sub") { &["--division", "--system"][..] } else { &[] })?;
            let workbook = match std::path::Path::new(other).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref() {
                Some("xlsx") => true,
                Some("csv") => false,
                _ => return Err(format!("{other}: what is written is a workbook (.xlsx) or rows of values (.csv); name the file with one of those")),
            };
            let (sheets, said) = match Lens::parse(what) {
                None => (export::estimate_out(&mut job, workbook), "the estimate"),
                Some(Lens::Supplier) => (export::lens_out(&mut job, Lens::Supplier), "the materials to quote, with none of our prices"),
                Some(Lens::Subcontractor) => (export::lens_out_for(&mut job, Lens::Subcontractor, flags.get("--division"), flags.get("--system"))?, "the subcontract scope, with none of our prices"),
                Some(Lens::Pm) => (export::lens_out(&mut job, Lens::Pm), "the lines, the budget by cost type and by division, and what is to verify, at cost, with no overhead or profit"),
            };
            let lines: usize = sheets.first().map(|s| s.rows.len().saturating_sub(s.head + 1)).unwrap_or(0);
            // What is drawn of the trade that we have no price on is a row of its request, and that is said.
            let drawn = sheets.first().map_or(0, export::drawn_with_no_price);
            let drawn = if Lens::parse(what) == Some(Lens::Subcontractor) && drawn > 0 { format!("; {drawn} drawn with no price of ours") } else { String::new() };
            // The yard's sheet counts the rows to quote, not what is under "Not in this list" (call 418 point 6).
            let to_quote = (what == "supplier").then(|| count(sheets.first().map(export::rows_to_quote).unwrap_or(0), "row to quote", "rows to quote"));
            if workbook {
                let (bytes, formulas) = buildos_sheets::workbook(&title(job), &sheets)?;
                std::fs::write(other, bytes).map_err(|e| format!("cannot write {other}: {e}"))?;
                say!(told, "wrote {other}: {said} of {path}; {}: {}; {}{}", count(sheets.len(), "sheet", "sheets"), sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "), if formulas == 0 { "figures, no formulas".to_string() } else { count(formulas, "figure that is a formula", "figures that are formulas") }, to_quote.as_ref().map(|n| format!("; {n}")).unwrap_or(drawn));
            } else {
                // The estimate as values is its lines under their headings and nothing
                // else, so it reads back as an estimate made before.
                let rows = match Lens::parse(what) {
                    None => sheets[0].rows[sheets[0].head..].iter().map(|r| r.iter().map(Out::said).collect()).collect(),
                    Some(_) => export::values(&sheets),
                };
                // The bid request goes to be opened in a spreadsheet and come back: it carries the mark at its head that says
                // its letters are UTF-8 (call 468).
                let mark = if Lens::parse(what) == Some(Lens::Subcontractor) { "\u{feff}" } else { "" };
                std::fs::write(other, format!("{mark}{}", buildos_sheets::csv(&rows))).map_err(|e| format!("cannot write {other}: {e}"))?;
                say!(told, "wrote {other}: {said} of {path}, {}", to_quote.unwrap_or_else(|| format!("{} under its headings{drawn}", count(lines, "row", "rows"))));
            }
            Ok(told)
        }
    }
}

/// "My database" written out: one workbook with a tab for each table, or a folder with a CSV file for each. Each is the table's own
/// writing-out (`buildos_world::database::out`).
fn database_out(job: &mut buildos_world::Job, path: &str, other: &str) -> Result<String, String> {
    let mut told = String::new();
    let all = buildos_world::database::out(job);
    let said: Vec<String> = all.iter().map(|(name, rows)| format!("{name} {}", rows.len() - 1)).collect();
    if other.to_lowercase().ends_with(".xlsx") {
        let tabs: Vec<buildos_sheets::Tab> = all
            .iter()
            .map(|(name, rows)| {
                let widths = rows.first().map(|h| h.iter().map(|c| (c.chars().count() as f64 + 6.0).clamp(10.0, 40.0)).collect()).unwrap_or_default();
                buildos_sheets::Tab { name: name.to_string(), rows: rows.iter().map(|r| r.iter().map(|c| if c.is_empty() { buildos_sheets::Cell::Empty } else { buildos_sheets::Cell::Text(c.clone()) }).collect()).collect(), head: 0, widths }
            })
            .collect();
        std::fs::write(other, buildos_sheets::xlsx_of(&title(job), &tabs)?).map_err(|e| format!("cannot write {other}: {e}"))?;
        say!(told, "wrote {other}: my database from {path}, a tab for each table: {}", said.join(", "));
    } else {
        if std::path::Path::new(other).is_file() {
            return Err(format!("{other} is a file: my database is written to a workbook (name it with .xlsx) or to a folder"));
        }
        std::fs::create_dir_all(other).map_err(|e| format!("cannot make the folder {other}: {e}"))?;
        for (name, rows) in &all {
            let file = std::path::Path::new(other).join(format!("{}.csv", name.to_lowercase()));
            std::fs::write(&file, buildos_sheets::csv(rows)).map_err(|e| format!("cannot write {}: {e}", file.display()))?;
        }
        say!(told, "wrote {other}: my database from {path}, a file for each table: {}", said.join(", "));
    }
    Ok(told)
}

/// The options of a plan set (`--scale`, `--paper`, `--date`), each as it was typed (call 168).
pub fn plan_set_options(scale: Option<String>, paper: Option<String>, date: Option<String>) -> Result<buildos_world::plan_set::Options, String> {
    use buildos_world::paper::size;
    let opts = buildos_world::plan_set::Options {
        scale: match scale {
            None => None,
            Some(t) => Some(size::scale(&t).ok_or_else(|| format!("{t:?} is not a scale this program draws a plan set at: 1/8, 3/16, 1/4, 3/8 or 1/2 inch to the foot"))?),
        },
        paper: match paper {
            None => None,
            Some(t) => Some(size::paper(&t).ok_or_else(|| format!("{t:?} is not a paper this program writes a plan set on: ARCH A, ARCH B, ARCH C or ARCH D"))?),
        },
        date: match date {
            None => None,
            Some(t) => Some(buildos_world::plan_set::day(&t)?),
        },
    };
    Ok(opts)
}

/// Whether a plan set may be written to this file; true when it is written over a PDF that is there, and that is said.
pub fn plan_set_refuse(path: &str, out: &str) -> Result<bool, String> {
    // A plan set is a PDF, and its name ends as a PDF's does (call 179 D6).
    if !out.to_ascii_lowercase().ends_with(".pdf") {
        return Err(format!("{out} does not end in .pdf: a plan set is written as a PDF. Name it {out}.pdf, or any name that ends .pdf"));
    }
    // What is written out is never written over a job.
    if let (Ok(a), Ok(b)) = (std::fs::canonicalize(path), std::fs::canonicalize(out)) {
        if a == b {
            return Err(format!("{out} is the job itself: a plan set is not written over it. Give it a name of its own"));
        }
    }
    if std::fs::read_to_string(out).ok().is_some_and(|text| file::load(&text).is_ok()) {
        return Err(format!("{out} is a job: a plan set is not written over a job. Give it a name that is not in use"));
    }
    // A file that is there is written over only if it is a plan set or another PDF, and that is said.
    let over = match std::fs::read(out) {
        Ok(old) if old.starts_with(b"%PDF") => Some(()),
        Ok(_) => return Err(format!("{out} is there and is not a PDF: it is not written over. Give the plan set a name that is not in use")),
        Err(_) => None,
    };
    Ok(over.is_some())
}

/// A plan set of a level written as a PDF, and what is said of it. `over` is what `plan_set_refuse` said; `list` adds the list
/// of what is on its pages.
#[allow(clippy::too_many_arguments)]
pub fn plan_set(mut job: &mut Job, level: &str, out: &str, opts: &buildos_world::plan_set::Options, over: bool, list: bool) -> Result<String, String> {
    let mut told = String::new();
    let set = buildos_world::plan_set::plan_set(&mut job, level, &opts)?;
    std::fs::write(out, set.pdf()).map_err(|e| format!("cannot write {out}: {e}"))?;
    if over {
        say!(told, "wrote over the plan set that was there");
    }
    say!(told, "wrote {out}: {}, {}, {} paper, {}", count(set.pages.len(), "page", "pages"), set.pages.iter().map(|p| p.show.name()).collect::<Vec<_>>().join(", "), set.paper.name, buildos_world::paper::size::scale_said(set.scale));
    for (show, why) in &set.not_written {
        say!(told, "not written: {}: {why}", show.name());
    }
    let unlettered = set.unlettered();
    if !unlettered.is_empty() {
        let n: usize = unlettered.iter().map(|u| u.2).sum();
        say!(told, "{} could not be lettered as written: {}", count(n, "letter", "letters"), unlettered.iter().map(|(c, p, _)| format!("{c} as {}", p.map_or("?".to_string(), |p| p.to_string()))).collect::<Vec<_>>().join(", "));
    }
    let faults = set.faults();
    if !faults.is_empty() {
        say!(told, "{} not right on the pages as written:", count(faults.len(), "thing is", "things are"));
        for f in &faults {
            say!(told, "  {f}");
        }
    }
    if list {
        say!(told);
        told.push_str(&set.list());
    }
    Ok(told)
}
