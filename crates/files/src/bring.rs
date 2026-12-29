//! A file brought into a job: the body of each verb that brings one in, moved here from the command line (call 242 point 2) so
//! that the command line and the window call the one function. A function takes the job, the file, what kind it is and what
//! the verb's flags say, and gives back what is said and whether the job changed. It writes no job: whoever calls it saves.

use buildos_world::name::WORD;
use std::fmt::Write as _;

use buildos_world::editing as ed;
use buildos_world::value::Status;
use buildos_world::{plans, view, Job};

use crate::cad;
use crate::kind::Kind;
use crate::marks;
use crate::said::{brought_body, brought_said, count, nothing_to_say, from_the_jobs_folder, lines_said, page_unit};

/// What a verb was given beside its files: each flag by its name, and the verb's own words (they are in what is said when a
/// flag is one the verb does not take).
#[derive(Clone, Debug, Default)]
pub struct Flags {
    /// `import` or `export`.
    pub cmd: String,
    /// What was asked for, as it was typed: `items`, `cabinet-rules`, `sub`.
    pub what: String,
    pub pairs: Vec<(String, Option<String>)>,
}

impl Flags {
    pub fn new(cmd: &str, what: &str) -> Flags {
        Flags { cmd: cmd.to_string(), what: what.to_string(), pairs: Vec::new() }
    }
    pub fn push(&mut self, name: &str, value: Option<&str>) {
        self.pairs.push((name.to_string(), value.map(str::to_string)));
    }
    pub fn get(&self, name: &str) -> Option<&str> {
        self.pairs.iter().find(|(f, _)| f == name).and_then(|(_, v)| v.as_deref())
    }
    pub fn has(&self, name: &str) -> bool {
        self.pairs.iter().any(|(f, _)| f == name)
    }
    /// A flag the verb does not take is refused by name.
    pub fn only(&self, allowed: &[&str]) -> Result<(), String> {
        match self.pairs.iter().find(|(f, _)| !allowed.contains(&f.as_str())) {
            Some((f, _)) => Err(format!("{} {} does not take {f}", self.cmd, self.what)),
            None => Ok(()),
        }
    }
    /// How sure what is brought in is, and where it came from, when the table does not say.
    pub fn how(&self) -> Result<Option<(Status, String)>, String> {
        Ok(match (self.get("--status"), self.get("--source")) {
            (None, None) => None,
            (Some(status), Some(source)) => {
                let status = match status {
                    "Known" => Status::Known,
                    "Assumed" => Status::Assumed,
                    other => return Err(format!("--status {other:?}: what is brought in is Known or Assumed")),
                };
                if source.trim().is_empty() {
                    return Err("--source says where it came from; it is empty".into());
                }
                Some((status, source.to_string()))
            }
            _ => return Err("--status and --source go together: how sure it is, and where it came from".into()),
        })
    }
}

/// What bringing a file in said, and whether the job is changed (and is to be saved).
#[derive(Clone, Debug)]
pub struct Done {
    pub said: String,
    pub changed: bool,
}

macro_rules! say {
    ($out:expr) => {{
        let _ = writeln!($out);
    }};
    ($out:expr, $($arg:tt)*) => {{
        let _ = writeln!($out, $($arg)*);
    }};
}

/// The one sheet of a workbook that reads as a price list (call 542): a yard's workbook begins with a cover, or its terms. A file
/// of one sheet is that sheet, whatever it reads as. Where none of several does, or more than one, they are named, and `to_say`
/// is how the one to read is told. Gives with it its name, where it is not the first.
pub fn price_list_sheet(bytes: &[u8], to_say: &str) -> Result<(buildos_sheets::Sheet, Option<String>), String> {
    let names = buildos_sheets::shown_tabs(bytes);
    if names.len() < 2 {
        return Ok((buildos_sheets::read(bytes, None)?, None));
    }
    let mut lists: Vec<(usize, buildos_sheets::Sheet)> = names.iter().enumerate().filter_map(|(i, n)| Some((i, buildos_sheets::read(bytes, Some(n)).ok()?))).filter(|(_, s)| buildos_world::tables::prices_headings(&s.rows)).collect();
    let named = |of: &[String]| of.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ");
    match lists.len() {
        1 => {
            let (i, sheet) = lists.remove(0);
            Ok((sheet, (i > 0).then(|| names[i].clone())))
        }
        0 => Err(format!("none of its sheets reads as a price list, with a heading for what is priced and one for the price: {}; {to_say}", named(&names))),
        n => Err(format!("{n} of its sheets read as price lists: {}; {to_say}", named(&lists.iter().map(|l| names[l.0].clone()).collect::<Vec<_>>()))),
    }
}

/// A workbook's unit costs shown by a unit ("$0.55/EA" is 0.55 in the cell and the rest in how it is shown): read as shown, so
/// that a price is never taken for one by another unit (contract 543R point 4).
fn shown_per_unit(sheet: &mut buildos_sheets::Sheet, bytes: &[u8]) {
    let Some(at) = sheet.rows.first().and_then(|head| head.iter().position(|h| h.trim().eq_ignore_ascii_case("unit cost"))) else { return };
    let shown = buildos_sheets::shown(bytes, &sheet.name);
    for (row, number) in sheet.rows.iter_mut().zip(&sheet.numbers).skip(1) {
        let Some(format) = shown.formats.get(&(*number, at)) else { continue };
        let plain: String = format.split(';').next().unwrap_or("").chars().filter(|c| !matches!(c, '"' | '\\')).collect();
        let unit: String = plain.split_once('/').map(|(_, u)| u.trim().chars().take_while(|c| c.is_alphanumeric()).collect()).unwrap_or_default();
        if let (true, Some(cell)) = (unit.starts_with(|c: char| c.is_ascii_alphabetic()), row.get_mut(at)) {
            *cell = format!("${}/{unit}", cell.trim());
        }
    }
}

/// A file of a kind brought into a job. `job_file` is the job's own file as it is said (a folder is taken from it), `file` the
/// file brought in (`starter` where a kind has one the program ships with), `kind` what it is.
pub fn bring(mut job: &mut Job, job_file: &str, file: &str, kind: Kind, flags: &Flags) -> Result<Done, String> {
    use buildos_world::tables;
    if kind == Kind::Bid {
        return crate::bid::bring(job, file, flags);
    }
    let (path, other) = (job_file, file);
    let what = flags.what.as_str();
    let mut told = String::new();
    // How sure what is brought in is, and where it came from, when the table does not say.
    let how = flags.how()?;
    let table = |sheet: Option<&str>| -> Result<buildos_sheets::Sheet, String> {
        // "starter" in place of an assembly library's file is the one the program ships with.
        let starter = matches!(what, "assemblies" | "items" | "connections" | "cabinet-rules") && other == "starter" && !std::path::Path::new(other).exists();
        let shipped = match what {
            "items" => buildos_world::tables::STARTER_ITEMS,
            "connections" => buildos_world::tables::STARTER_CONNECTIONS,
            "cabinet-rules" => buildos_world::tables::STARTER_CABINET_RULES,
            _ => buildos_world::tables::STARTER_LIBRARY,
        };
        let bytes = if starter { shipped.as_bytes().to_vec() } else { std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))? };
        buildos_sheets::read(&bytes, sheet).map_err(|why| format!("{other}: {why}"))
    };
    match kind {
        Kind::MyDatabase => {
            flags.only(&[])?;
            let said = database_in(job, other)?;
            told.push_str(&said);
            Ok(Done { said: told, changed: true })
        }
        Kind::Assemblies => {
            flags.only(&["--sheet", "--change"])?;
            let mut sheet = table(flags.get("--sheet"))?;
            if sheet.sort == buildos_sheets::Sort::Xlsx {
                shown_per_unit(&mut sheet, &std::fs::read(other).unwrap_or_default());
            }
            let change = flags.has("--change");
            let before = change.then(|| buildos_world::pricelist::job_cost_now(job));
            let from = std::path::Path::new(other).file_name().and_then(|n| n.to_str()).unwrap_or(other);
            let brought = tables::assemblies_in_from(&mut job, &sheet.rows, Some(&sheet.numbers), from, change).map_err(|why| format!("{other}: {why}"))?;
            told.push_str(&brought_said(other, &sheet, &brought));
            if let Some(before) = before {
                say!(told, "  {}", buildos_world::pricelist::job_cost_said(before, buildos_world::pricelist::job_cost_now(job)));
            } else if brought.not_used.iter().any(|(_, why)| why.contains(tables::LEFT)) {
                let tab = flags.get("--sheet").map(|s| format!(" --sheet {s:?}")).unwrap_or_default();
                say!(told, "  to take the file's in place of the job's: `{WORD} import assemblies {path} {other}{tab} --change`");
            }
            Ok(Done { said: told, changed: true })
        }
        // The item library: the things that can be placed, by trade, as a table a
        // person can open, change and bring back in.
        Kind::FieldSheet => {
            flags.only(&["--anyway"])?;
            let sheet = table(None)?;
            let name = std::path::Path::new(other).file_name().and_then(|n| n.to_str()).unwrap_or(other);
            let brought = buildos_world::fieldsheet::bring(&mut job, &sheet.rows, &sheet.numbers, name, flags.has("--anyway")).map_err(|why| why.join("\n"))?;
            // A sheet with nothing filled changes nothing, and the job is not written again.
            let changed = !(brought.done.is_empty() && brought.noted.is_empty());
            let mut said = String::new();
            for d in &brought.done {
                for line in d.lines() {
                    said.push_str(&line);
                    said.push('\n');
                }
            }
            for line in brought.noted.iter().map(|n| &n.said).chain(&brought.not_taken) {
                said.push_str(line);
                said.push('\n');
            }
            said.push_str(&brought.closing());
            said.push('\n');
            if let Some(count) = brought.count_said() {
                said.push_str(&count);
                said.push('\n');
            }
            told.push_str(&said);
            Ok(Done { said: told, changed })
        }
        Kind::Connections => {
            flags.only(&["--sheet"])?;
            let sheet = table(flags.get("--sheet"))?;
            // The ones the program ships with are given to an item that has none and leave an item's own as they are.
            let shipped = other == "starter" && !std::path::Path::new(other).exists();
            let (brought, kept) = if shipped {
                tables::connections_in_missing(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?
            } else {
                (tables::connections_in(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?, Vec::new())
            };
            told.push_str(&brought_said(other, &sheet, &brought));
            if !kept.is_empty() {
                say!(told, "  items that have connections already, and keep them: {}", kept.len());
            }
            Ok(Done { said: told, changed: true })
        }
        Kind::CabinetRules => {
            flags.only(&["--sheet"])?;
            let sheet = table(flags.get("--sheet"))?;
            // The program's own rules are always in force: `starter` keeps whatever the job holds for their letters.
            let shipped = other == "starter" && !std::path::Path::new(other).exists();
            let (brought, kept) = if shipped {
                tables::cabinet_rules_in_missing(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?
            } else {
                (tables::cabinet_rules_in(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?, Vec::new())
            };
            told.push_str(&brought_said(other, &sheet, &brought));
            if !kept.is_empty() {
                say!(told, "  the program's own rules are in force already, and are left as the job has them: {}", kept.len());
            }
            Ok(Done { said: told, changed: true })
        }
        // How high a panel, a receptacle, a switch and a thermostat hang (call 493H), the table alone (contract 498X).
        Kind::MountingHeights => {
            flags.only(&["--sheet"])?;
            let sheet = table(flags.get("--sheet"))?;
            let brought = tables::mounting_heights_in(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?;
            told.push_str(&brought_said(other, &sheet, &brought));
            Ok(Done { said: told, changed: !brought.done.is_empty() })
        }
        // What an hour of each trade costs (call 464 part B).
        Kind::CrewRates => {
            flags.only(&["--sheet"])?;
            let sheet = table(flags.get("--sheet"))?;
            let brought = tables::crew_rates_in(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?;
            told.push_str(&brought_said(other, &sheet, &brought));
            Ok(Done { said: told, changed: !brought.done.is_empty() })
        }
        Kind::Shapes => {
            flags.only(&["--sheet"])?;
            let sheet = table(flags.get("--sheet"))?;
            let brought = tables::shapes_in(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?;
            told.push_str(&brought_said(other, &sheet, &brought));
            Ok(Done { said: told, changed: true })
        }
        Kind::Items => {
            flags.only(&["--sheet"])?;
            let sheet = table(flags.get("--sheet"))?;
            // The library the program ships with adds what the job has not got and
            // writes over nothing the job has (J25A-18); a person's own file changes
            // the items it names.
            let shipped = other == "starter" && !std::path::Path::new(other).exists();
            let (brought, kept) = if shipped {
                tables::items_in_missing(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?
            } else {
                (tables::items_in(&mut job, &sheet.rows, Some(&sheet.numbers)).map_err(|why| format!("{other}: {why}"))?, Vec::new())
            };
            told.push_str(&brought_said(other, &sheet, &brought));
            if !kept.is_empty() {
                say!(told, "  in the job already, and left as the job has them: {}", kept.len());
            }
            Ok(Done { said: told, changed: true })
        }
        Kind::DesignersModel => {
            flags.only(&["--status", "--source", "--only", "--take", "--take-out"])?;
            let (status, source) = how.clone().ok_or("say how sure the model is and where it came from: --status, --source")?;
            // What of the model is brought in (call 210): all of it, or only its runs and what they serve.
            let choice = match flags.get("--only") {
                None => buildos_ifc::Bring::Whole,
                Some("runs") => buildos_ifc::Bring::RunsOnly,
                Some(other) => return Err(format!("--only {other:?}: the choice is runs (the model's ducts, pipes, conduit and cable, their fittings, and the fixtures and equipment they serve; its walls, floors and the rest are not asked for)")),
            };
            let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
            let called = std::path::Path::new(other).file_name().and_then(|s| s.to_str()).unwrap_or("the model");
            // The job's own model come back with changes (call 533 F2): what differs is said and nothing is changed; --take is the
            // second step, and is said again as it is made.
            if flags.has("--take-out") && !flags.has("--take") {
                return Err("--take-out goes with --take: it takes out of the job what a revised model has not".to_string());
            }
            if flags.has("--take") && choice != buildos_ifc::Bring::Whole {
                return Err("--take and --only are not given together: --take takes what a revised model changes, --only what a model is brought in for".to_string());
            }
            if choice == buildos_ifc::Bring::Whole {
                let revised = buildos_ifc::revised(&mut job, &bytes).map_err(|why| format!("{other}: {why}"))?;
                match revised.filter(|r| !r.differs.is_empty()) {
                    Some(r) if flags.has("--take") => {
                        let before = view::estimate(&mut job);
                        let corners = buildos_world::trim::corner_counts(&job);
                        let taken = buildos_ifc::take_revised(&mut job, &bytes, called, ed::Entered { status, source: &source }, flags.has("--take-out")).map_err(|why| format!("{other}: {why}"))?;
                        let _ = writeln!(told, "{other} ({}): this job's model, revised: {} taken, {} left as the job has {}", r.schema, taken.taken.len(), taken.left.len(), if taken.left.len() == 1 { "it" } else { "them" });
                        if let Some(cut) = &r.cut {
                            let _ = writeln!(told, "  {cut}");
                        }
                        if !taken.taken.is_empty() {
                            let _ = writeln!(told, "  taken, each Assumed until it is measured, its source the file:");
                        }
                        for line in &taken.taken {
                            let _ = writeln!(told, "    {line}");
                        }
                        if !taken.left.is_empty() {
                            let _ = writeln!(told, "  left:");
                            for line in &taken.left {
                                let _ = writeln!(told, "    {line}");
                            }
                        }
                        if !taken.stayed.is_empty() {
                            let one = taken.stayed.len() == 1;
                            let _ = writeln!(told, "  in the job and not in the model: {} {}", count(taken.stayed.len(), "thing", "things"), if one { "stays" } else { "stay" });
                            for line in &taken.stayed {
                                let _ = writeln!(told, "    {line}");
                            }
                            let _ = writeln!(told, "  to take {} out of the job as well: `{WORD} import ifc {path} {other} --take --take-out --status Assumed --source \"<where from>\"`", if one { "it" } else { "them" });
                        }
                        if !taken.out.is_empty() {
                            let _ = writeln!(told, "  taken out of the job, not being in the model:");
                            for (what, gone) in &taken.out {
                                let lines: Vec<_> = before.lines.iter().filter(|l| l.path == *gone).collect();
                                let dollars: Vec<f64> = lines.iter().filter(|l| l.counts() && l.class.is_some()).filter_map(|l| l.amount.value).collect();
                                let _ = match (lines.len(), dollars.is_empty()) {
                                    (0, _) => writeln!(told, "    {what}: nothing priced on it"),
                                    (n, true) => writeln!(told, "    {what}: {}, no figure in the job cost", count(n, "cost line", "cost lines")),
                                    (n, false) => writeln!(told, "    {what}: {}, {}", count(n, "cost line", "cost lines"), view::money(dollars.iter().sum())),
                                };
                            }
                            if let Some(went) = view::went_with_said(&before, &mut job) {
                                let _ = writeln!(told, "  in all, {went}");
                            }
                        }
                        for note in r.notes() {
                            let _ = writeln!(told, "  note: {note}");
                        }
                        let after = view::estimate(&mut job);
                        if let (Some(was), Some(is)) = (before.job_cost.value, after.job_cost.value) {
                            let _ = writeln!(told, "  the job cost was {} and is {}", view::money(was), view::money(is));
                        }
                        // A line that had a figure and has none now is out of that cost, and is said.
                        let had: Vec<(&str, &str)> = before.lines_left_out().map(|(l, _)| (l.path.as_str(), l.description.as_str())).collect();
                        for (line, why) in after.lines_left_out().filter(|(l, _)| !had.contains(&(l.path.as_str(), l.description.as_str()))) {
                            let _ = writeln!(told, "    left out of it now: {}, {}: {why}", line.element, line.description);
                        }
                        // The corners the change made or unmade, on the walls priced by them, and no other (542C).
                        for wall in buildos_world::trim::corners_moved(&corners, &mut job) {
                            let _ = writeln!(told, "    {wall}");
                        }
                        return Ok(Done { said: told, changed: !taken.taken.is_empty() || !taken.out.is_empty() });
                    }
                    Some(r) => {
                        let _ = writeln!(told, "{other} ({}): this job's model, revised: {}", r.schema, r.count_said());
                        if let Some(cut) = &r.cut {
                            let _ = writeln!(told, "  {cut}");
                        }
                        for line in r.lines() {
                            let _ = writeln!(told, "    {line}");
                        }
                        let stays = r.stays_lines();
                        if !stays.is_empty() {
                            let _ = writeln!(told, "  in the job and not in the model, and {}:", if stays.len() == 1 { "it stays" } else { "they stay" });
                            for line in &stays {
                                let _ = writeln!(told, "    {line}");
                            }
                        }
                        let _ = writeln!(told, "  the same in both: {}", count(r.same, "thing", "things"));
                        for note in r.notes() {
                            let _ = writeln!(told, "  note: {note}");
                        }
                        let word = |more: &str| format!("`{WORD} import ifc {path} {other} --take{more} --status Assumed --source \"<where from>\"`");
                        let mut how_to = if r.to_take() { format!(". To take what differs: {}", word("")) } else { String::new() };
                        // Not offered of a file with lines gone from it: what it has not may be only that (call 543).
                        if !stays.is_empty() && r.cut.is_none() {
                            how_to += &format!(". To take out of the job what the model has not{}: {}", if r.to_take() { " as well" } else { "" }, word(" --take-out"));
                        }
                        let _ = writeln!(told, "  nothing in the job was changed{how_to}");
                        return Ok(Done { said: told, changed: false });
                    }
                    None if flags.has("--take") => return Err(format!("{other}: there is nothing to take: --take is for this job's own model come back with changes")),
                    None => {}
                }
            }
            // The word that makes the choice at the command line is said where the model's own words offer it.
            let with_the_word = |said: String| said.replace("choose only its runs and the equipment they serve", "choose only its runs and the equipment they serve (--only runs)").replace("can be brought in alone, without its walls and floors", "can be brought in alone, without its walls and floors (--only runs)");
            let b = buildos_ifc::import_choosing(&mut job, &bytes, called, buildos_world::editing::Entered { status, source: &source }, choice).map_err(|why| format!("{other}: {}", with_the_word(why)))?;
            let mut out = format!("{other} ({}): brought in{}\n", b.schema, if choice == buildos_ifc::Bring::RunsOnly { ", only its runs and what they serve" } else { "" });
            if let Some(cut) = &b.cut {
                let _ = writeln!(out, "  {cut}");
            }
            // One of a thing is said as one: "1 door", not "1 doors" (J17B-19).
            for (what, n) in &b.made {
                let _ = writeln!(out, "    {n} {}", if *n == 1 { buildos_ifc::one_of(what) } else { what });
            }
            let _ = writeln!(out, "  not brought in: {}", count(b.left_out.iter().map(|l| l.1).sum(), "thing", "things"));
            for line in b.left_out_said() {
                let _ = writeln!(out, "    {line}");
            }
            if let Some(said) = b.not_asked_said() {
                let _ = writeln!(out, "  {said}");
            }
            for note in &b.notes {
                let _ = writeln!(out, "  note: {}", with_the_word(note.clone()));
            }
            // What it was done for (call 210 point 4): the clashes the things brought in make, where they are listed.
            let said = b.clashes_said();
            if !said.is_empty() {
                let _ = writeln!(out, "  clashes:");
                for line in said {
                    let _ = writeln!(out, "    {}", line.replace("they are in the clash list, with the job's own", &format!("they are listed with the job's own by `{WORD} clashes {path}`")));
                }
            }
            told.push_str(&out);
            Ok(Done { said: told, changed: true })
        }
        Kind::Scan => {
            use buildos_plans::scan::{Units, Up};
            flags.only(&["--level", "--units", "--up", "--cut"])?;
            let level = flags.get("--level").ok_or("say which level the scan is of: --level <level>")?.to_string();
            // What the person said of the unit: nothing, or m or ft. Where nothing is said, a LAS or LAZ file's own word is
            // taken and said, and meters where it has none (call 230).
            let said_units = match flags.get("--units") {
                None => None,
                Some("m") => Some(Units::Metres),
                Some("ft") => Some(Units::Feet),
                Some(other) => return Err(format!("--units {other:?}: a scan is in m or ft")),
            };
            let up = match flags.get("--up") {
                None | Some("z") => Up::Z,
                Some("y") => Up::Y,
                Some(other) => return Err(format!("--up {other:?}: up is z or y")),
            };
            let cut_at = match flags.get("--cut") {
                None => 4.0,
                Some(text) => {
                    let (len, unit) = buildos_world::units::parse_length(text).map_err(|why| format!("--cut {text:?}: {why}"))?;
                    len.feet(unit).map_err(|why| format!("--cut {text:?}: {why}"))?
                }
            };
            let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
            let units = buildos_plans::scan::units_to_use(&bytes, said_units).map_err(|why| format!("{other}: {why}"))?;
            let kind = buildos_plans::scan::kind_of(&bytes);
            let called = std::path::Path::new(other).file_stem().and_then(|s| s.to_str()).unwrap_or("scan").to_string();
            let folder = std::path::Path::new(path).parent().map(|p| p.to_path_buf()).unwrap_or_default();
            let ext = kind.map_or("ply", |k| match k {
                buildos_plans::scan::Kind::Ply => "ply",
                buildos_plans::scan::Kind::Las => "las",
                buildos_plans::scan::Kind::Laz => "laz",
                buildos_plans::scan::Kind::E57 => "e57",
            });
            // The one way a scan is brought in, here and in the window (call 153).
            let brought = buildos_plans::scan::bring_in(&bytes, other, &called, &buildos_plans::scan::Said { units, up: Some(up), cut_at }, &mut |s| {
                buildos_world::plans::lay_scan_sheet_of(&mut job, &level, &folder, s.called, ext, s.taken, s.cut_at, s.png, s.checksum, s.size, s.cut.size, s.cut.dots, s.cut.corner)
            })?;
            let (made, taken, cut, floor, ceiling, leaned, scan_points) = (brought.laid.clone(), brought.taken.clone(), &brought.cut, brought.floor, brought.ceiling, brought.leaned, brought.points);
            let ft_in = |x: f64| buildos_world::units::feet_as_ft_in(x, 16);
            let drawn = job.find(&made).ok_or("the drawing is not in the job")?;
            let kept = job.world.get::<buildos_world::plans::Drawing>(drawn).and_then(|d| d.file.value.clone()).unwrap_or_default();
            job.derive();
            let mut out = format!("{made}: scan {called:?}: {} points, {taken} (--units ft or --up y says otherwise)\n", view::figure(scan_points as f64, 0));
            // To the inch: a scan's points are each a little out, and its edge with them.
            let about = |x: f64| buildos_world::units::feet_as_ft_in((x * 12.0).round() / 12.0, 16);
            if let Some(k) = kind.filter(|k| *k != buildos_plans::scan::Kind::Ply) {
                let _ = writeln!(out, "  read as {} {} file", if k == buildos_plans::scan::Kind::E57 { "an" } else { "a" }, k.said());
            }
            for note in &brought.file_said {
                let _ = writeln!(out, "  {note}");
            }
            if let Some(lo) = brought.moved {
                let _ = writeln!(out, "  the file puts the scan {} east and {} north of its zero (a map grid's), farther than a job can lie: that is taken off, and the sheet lies with the scan's southwest corner at the job's zero", buildos_world::units::length_said(lo[0]), buildos_world::units::length_said(lo[1]));
            }
            let _ = writeln!(out, "  on plan, where it is cut, it is about {} by {}", about(cut.extent[0]), about(cut.extent[1]));
            if let Some(lean) = leaned.filter(|l| *l * 120.0 >= 0.125) {
                let _ = writeln!(out, "  it leaned {} in 10 ft and was levelled by its own floor (level it where it was cleaned for a truer sheet)", buildos_world::units::show_length(&buildos_world::units::Len::One((lean * 120.0 * 16.0).round() / 16.0), "in"));
            }
            match (floor, ceiling) {
                (Some(f), Some(c)) => {
                    let _ = writeln!(out, "  floor to ceiling reads about {} on the scan (it is not given to the level: measure the level's height with it if you take it)", about(c - f));
                }
                (Some(_), None) => {
                    let _ = writeln!(out, "  its floor shows and no ceiling does: no height read");
                }
                _ => {
                    let _ = writeln!(out, "  no floor shows in it: it is cut {} above its lowest point", ft_in(cut_at));
                }
            }
            let _ = writeln!(out, "  cut {} above the floor: {} points drawn on {kept}, {} by {} dots at {} to the foot", ft_in(cut_at), view::figure(cut.points as f64, 0), cut.size[0], cut.size[1], view::num(cut.dots));
            if cut.strays > 0 {
                let _ = writeln!(out, "  left off the sheet: {} stray points at that height, each alone in its square foot of plan", view::figure(cut.strays as f64, 0));
            }
            let _ = writeln!(out, "  it is a drawing under {level}, to scale and in the scan's own place, Assumed: trace over it as over any sheet");
            for lost in &brought.lost {
                let _ = writeln!(out, "  not kept: {lost}");
            }
            told.push_str(&out);
            Ok(Done { said: told, changed: true })
        }
        Kind::MakersModel => {
            // An OBJ file, or a STEP file whose schema is not IFC, is a body (call 307); anything else is read as an IFC model.
            let head = {
                use std::io::Read as _;
                let mut head = Vec::new();
                std::fs::File::open(other).and_then(|f| f.take(1 << 20).read_to_end(&mut head)).map_err(|e| format!("cannot read {other}: {e}"))?;
                head
            };
            // A file whose ending is that of a body and which is not written as its ending says is refused in the words `kind` gives it, and
            // never sent down the IFC road (call 312, N7). A STEP file of an IFC schema is a model and goes on.
            let ending = std::path::Path::new(other).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
            let ifc_schema = buildos_bodies::step_schema(&head).is_some_and(|s| s.to_ascii_uppercase().starts_with("IFC"));
            // A DWG that is not written as one is refused the same way, and told to be saved again as a DWG (call 320).
            if ending == "dwg" && !buildos_bodies::written_as_dwg(&head) {
                crate::kind::answers_of_bytes(other, &head).map_err(|why| format!("{other}: not read: {why}; save it again as a DWG file, or give it the ending of what it is"))?;
            }
            if matches!(ending.as_str(), "obj" | "step" | "stp") && !ifc_schema {
                // What to do follows `kind`'s words (call 314, T5).
                crate::kind::answers_of_bytes(other, &head).map_err(|why| format!("{other}: not read: {why}; save it again as an OBJ or a STEP file, or give it the ending of what it is"))?;
            }
            if let Some(format) = buildos_bodies::format_of(other, &head) {
                return crate::body::bring_body(&mut job, path, other, format, flags);
            }
            for f in ["--unit", "--up"] {
                if flags.has(f) {
                    return Err(format!("{f} is for an OBJ file or a STEP file: a model written as IFC states its own unit and which way is up"));
                }
            }
            if flags.has("--name") {
                return Err("--name is for an OBJ file or a STEP file: a model written as IFC names its own things".to_string());
            }
            flags.only(&["--as"])?;
            let as_kind = match flags.get("--as") {
                Some("equipment") => Some(buildos_world::Kind::Equipment),
                Some("fixture") => Some(buildos_world::Kind::Fixture),
                Some("furnishing") => Some(buildos_world::Kind::Furnishing),
                Some(other) => return Err(format!("--as {other:?}: a thing of no stated kind is equipment, a fixture or a furnishing")),
                None => None,
            };
            let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
            let called = std::path::Path::new(other).file_name().and_then(|s| s.to_str()).unwrap_or(other).to_string();
            let brought = buildos_ifc::maker_model(&mut job, &bytes, &called, as_kind).map_err(|why| format!("{other}: {why}"))?;
            let lines = brought.said(&called, path);
            if brought.made.is_empty() {
                return Err(format!("{other}: no item was made\n{}", lines.join("\n")));
            }
            for line in lines {
                say!(told, "{line}");
            }
            Ok(Done { said: told, changed: true })
        }
        Kind::MakerSheet => {
            flags.only(&["--page", "--as", "--name", "--model"])?;
            let page = match flags.get("--page") {
                Some(p) => p.parse::<usize>().ok().filter(|n| *n >= 1).ok_or_else(|| format!("--page {p:?} is not a page number"))?,
                None => 1,
            };
            let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
            let words = buildos_plans::words(&bytes, page).map_err(|why| format!("{other}: {why}"))?;
            let called = std::path::Path::new(other).file_name().and_then(|s| s.to_str()).unwrap_or(other).to_string();
            if words.is_empty() {
                return Err(format!("{other}, page {page}: there are no words on it to read. A scanned sheet is a picture of words: enter the item's sizes by hand"));
            }
            let lines: Vec<(String, f64)> = words.into_iter().map(|w| (w.text, w.size)).collect();
            let sheet = buildos_world::spec::read_model(&lines, flags.get("--model")).map_err(|why| format!("{other}: {why}"))?;
            if flags.get("--model").is_none() && sheet.models.len() > 1 {
                return Err(format!("{other}: {} models on it: {}. Nothing is made: say which with --model {:?}", sheet.models.len(), sheet.models.join(", "), sheet.models[0]));
            }
            let name = flags.get("--name").map(str::to_string).or_else(|| sheet.called()).unwrap_or_else(|| called.clone());
            let (kind, why) = match flags.get("--as") {
                Some("equipment") => (buildos_world::Kind::Equipment, "as you said".to_string()),
                Some("fixture") => (buildos_world::Kind::Fixture, "as you said".to_string()),
                Some("furnishing") => (buildos_world::Kind::Furnishing, "as you said".to_string()),
                Some(other) => return Err(format!("--as {other:?}: an item is equipment, a fixture or a furnishing")),
                None => match sheet.what_it_is(&name) {
                    Some((kind, why)) => (kind, format!("{why}; --as says otherwise")),
                    None => return Err(format!("{other}: \u{201c}{name}\u{201d} does not say what kind of thing it is. Say which with --as equipment, --as fixture or --as furnishing")),
                },
            };
            let made = buildos_world::spec::item_of(&sheet, &called, page, kind);
            let path_made = buildos_world::editing::item(&mut job, &name, made.item.clone()).map_err(|why| format!("{other}: {why}"))?;
            say!(told, "{path_made}: {name}, {} ({why}), from {called}, page {page}", kind.a());
            if !made.read.is_empty() {
                say!(told, "  read off the sheet, each Assumed until it is checked against the thing:");
                for (what, value, line, note) in &made.read {
                    say!(told, "    ~ {what:<7} {value:<22} \u{201c}{line}\u{201d}{}", note.as_ref().map(|n| format!("  ({n})")).unwrap_or_default());
                }
            }
            if !made.unsure.is_empty() {
                say!(told, "  on the sheet and not one figure, so Unknown until entered:");
                for u in &made.unsure {
                    say!(told, "    ? {:<7} {}  {}", u.what, u.why, u.lines.iter().map(|l| format!("\u{201c}{l}\u{201d}")).collect::<Vec<_>>().join(", "));
                }
            }
            if !made.missing.is_empty() {
                say!(told, "  not found on the sheet, and Unknown until entered:");
                for what in &made.missing {
                    say!(told, "    ? {what}");
                }
            }
            if let Some(not_read) = sheet.not_read_said() {
                say!(told, "  {not_read}");
            }
            if sheet.models.len() > 1 {
                let others: Vec<&str> = sheet.models.iter().map(String::as_str).filter(|m| made.item.model.value.as_deref() != Some(*m)).collect();
                say!(told, "  the other {} on the sheet: {}", if others.len() == 1 { "model" } else { "models" }, others.join(", "));
            }
            if [&made.item.width, &made.item.depth, &made.item.height].iter().any(|v| v.value.is_none()) {
                say!(told, "  Without all three sizes it has no shape: placed, it is not drawn solid and not tested for clashes. Enter one with: {WORD} measure {path} {path_made} <width|depth|height> \"34 in\" --source \"<where from>\"");
            }
            Ok(Done { said: told, changed: true })
        }
        Kind::MeasuredMarks => {
            flags.only(&["--page", "--counts"])?;
            let page = marks::page_of(flags.get("--page"))?;
            let (said, changed) = marks::import(&mut job, other, page, flags.has("--counts"))?;
            told.push_str(&said);
            Ok(Done { said: told, changed })
        }
        Kind::PriorEstimate => {
            flags.only(&["--sheet", "--name", "--status", "--source"])?;
            let (status, source) = how.clone().ok_or("say how sure the prior estimate is and where it came from: --status, --source")?;
            let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
            let sheet = crate::kind::estimate_sheet(&bytes, flags.get("--sheet")).map_err(|why| format!("{other}: {why}"))?;
            let name = match flags.get("--name") {
                Some(n) => n.to_string(),
                None => std::path::Path::new(other).file_stem().and_then(|s| s.to_str()).unwrap_or("prior estimate").to_string(),
            };
            let (made, brought) = tables::prior_in(&mut job, &name, &sheet.rows, Some(&sheet.numbers), buildos_world::editing::Entered { status, source: &source }).map_err(|why| format!("{other}: {why}"))?;
            say!(told, "{made}: {name}");
            told.push_str(&brought_said(other, &sheet, &brought));
            Ok(Done { said: told, changed: true })
        }
        Kind::PriceList => {
            flags.only(&["--sheet", "--supplier", "--add", "--status", "--source", "--take-far"])?;
            let (sheet, from) = match flags.get("--sheet") {
                Some(asked) => (table(Some(asked))?, None),
                None => price_list_sheet(&std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?, "name the one to read with --sheet").map_err(|why| format!("{other}: {why}"))?,
            };
            let entered = how.as_ref().map(|(status, source)| buildos_world::editing::Entered { status: *status, source });
            let before = buildos_world::pricelist::job_cost_then(&mut job);
            // A price far from what it is compared with is held unless the estimator says to take it (contract 410Y4 point 1).
            let brought = tables::prices_in_taking(&mut job, &sheet.rows, Some(&sheet.numbers), &sheet.unsaved, flags.get("--supplier"), flags.has("--add"), entered, flags.has("--take-far")).map_err(|why| format!("{other}: {why}"))?;
            told.push_str(&brought_said(other, &sheet, &brought));
            if let Some(name) = from {
                say!(told, "  read from the sheet {name:?}");
            }
            // What the job came to before and after, in the words of `set ... price`, where a price was set or held (contract
            // 410Y2 point 5; 410Y4 point 1), and under it what moved most (call 416 point 4; 410Y4 point 6), each worked in the model.
            if !brought.done.is_empty() || !brought.held.is_empty() {
                let after = buildos_world::pricelist::job_cost_then(&mut job);
                say!(told, "  {}", buildos_world::pricelist::job_cost_said(before.cost, after.cost));
                if let Some(most) = buildos_world::pricelist::most_of_it_said(&before, &after) {
                    say!(told, "  {most}");
                }
            }
            Ok(Done { said: told, changed: true })
        }
        Kind::Plan | Kind::Job | Kind::Bid => Err(format!("{} {} is not brought in by this", flags.cmd, flags.what)),
    }
}

/// A plan file (a PDF, a picture, a CAD drawing) brought into the job as a drawing under a level: the sheet to trace over, kept by
/// its path from the job's folder. `page` counts from 1. Returns what is said. (`drawing` at the command line; call 242.)
#[allow(clippy::too_many_arguments)]
pub fn plan(mut job: &mut Job, path: &str, storey: &str, name: &str, given: &str, page: usize, status: Status, source: &str) -> Result<String, String> {
            let bytes = std::fs::read(&given).map_err(|e| format!("cannot read {given}: {e}"))?;
            // A closed format is refused by name, whatever the file is called (call 221 point 7).
            if let Some(why) = buildos_plans::dxf::closed_format(&bytes, &given) {
                return Err(why);
            }
            // Kept in the job by its path from the job's folder, so the two can be moved together.
            let kept = from_the_jobs_folder(path, &given)?;
            Ok(if buildos_plans::sort_of(&bytes) == Some(buildos_plans::Sort::Dxf) {
                if page != 1 {
                    return Err(format!("{given}: a CAD drawing has one page; page {page} was asked for"));
                }
                cad::bring_in(&mut job, &kept, storey, name, &bytes, status, &source).map_err(|why| format!("{given}: {why}"))?
            } else {
            let read = buildos_plans::read(&bytes, page).map_err(|why| format!("{given}: {why}"))?;
            let made = plans::add(&mut job, storey, name, plans::Read { file: &kept, page, bytes: bytes.len() as u64, checksum: &buildos_plans::checksum(&bytes), size: read.size }, ed::Entered { status, source: &source })?;
            let mut out = format!("{made}: drawing {name:?}: page {page} of {} of {kept} ({}), {} by {} {}, {}; no scale yet", read.pages, read.sort.said(), view::num(read.size[0]), view::num(read.size[1]), page_unit(read.sort), lines_said(read.lines.len()));
            for lost in &read.lost {
                out.push_str(&format!("\n  not read: {lost}"));
            }
            // The marks of a marked-up PDF are kept with the sheet (call 227 point 7), and said; a page with none is as it was.
            if read.sort == buildos_plans::Sort::Pdf {
                match buildos_plans::marks::read(&bytes, page) {
                    Ok(got) if !got.marks.is_empty() => {
                        buildos_world::marks::set_shapes(&mut job, &made, marks::shapes(&marks::file_name(&given), page, &got))?;
                        out.push_str(&marks::kept_said(&got));
                    }
                    Ok(got) => out.push_str(&marks::kept_said(&got)),
                    Err(why) => out.push_str(&format!("\n  not read: its marks could not be read: {why}")),
                }
            }
            out
            })
}

/// My database brought in, whole: a workbook's tabs, the tables of a folder, or the one the program comes with (`starter`).
fn database_in(job: &mut buildos_world::Job, other: &str) -> Result<String, String> {
    use buildos_world::database::{self, Given};
    let starter = other == "starter" && !std::path::Path::new(other).exists();
    let (given, from): (Vec<Given>, String) = if starter {
        let mut given = Vec::new();
        for (name, text) in database::starter_files() {
            let sheet = buildos_sheets::read(text.as_bytes(), None).map_err(|why| format!("the starter {name}: {why}"))?;
            given.push(Given { name: name.to_string(), rows: sheet.rows, numbers: sheet.numbers, lost: Vec::new() });
        }
        (given, "the starter database".to_string())
    } else if std::path::Path::new(other).is_dir() {
        let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(other).map_err(|e| format!("cannot read {other}: {e}"))?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_file()).collect();
        files.sort();
        let mut given = Vec::new();
        for file in files {
            let name = file.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            let called = file.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string();
            if !called.to_lowercase().ends_with(".csv") {
                // A file that is not a table is named with the tabs it is not read as.
                given.push(Given { name: called, rows: Vec::new(), numbers: Vec::new(), lost: Vec::new() });
                continue;
            }
            let bytes = std::fs::read(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))?;
            let sheet = buildos_sheets::read(&bytes, None).map_err(|why| format!("{called}: {why}"))?;
            given.push(Given { name, rows: sheet.rows, numbers: sheet.numbers, lost: sheet.lost });
        }
        let from = format!("{other} (a folder, {})", count(given.len(), "file", "files"));
        (given, from)
    } else {
        let bytes = std::fs::read(other).map_err(|e| format!("cannot read {other}: {e}"))?;
        if let Some(why) = buildos_sheets::not_read(&bytes) {
            return Err(format!("{other}: {why}"));
        }
        if buildos_sheets::sort_of(&bytes) != Some(buildos_sheets::Sort::Xlsx) {
            return Err(format!("{other} is one table: my database is a workbook with a tab for each table, or a folder of tables. For one table, import items, shapes, connections, assemblies or prices"));
        }
        let given: Vec<Given> = buildos_sheets::read_tabs(&bytes).map_err(|why| format!("{other}: {why}"))?.into_iter().map(|s| Given { name: s.name, rows: s.rows, numbers: s.numbers, lost: s.lost }).collect();
        let from = format!("{other} (a workbook, {})", count(given.len(), "tab", "tabs"));
        (given, from)
    };
    let whole = database::bring_in(job, &given, starter).map_err(|why| format!("{other}: {why}"))?;
    // A price left empty refuses its own row (call 461 point 3): the rest came in, and the reply does not say "whole".
    let refused: usize = whole.tabs.iter().map(|t| t.brought.not_used.len()).sum();
    let mut out = if refused == 0 { format!("{from}: brought in whole\n") } else { format!("{from}: brought in, less {}\n", count(refused, "row", "rows")) };
    let mut added = 0usize;
    // What a workbook says of every tab alike (how its cells are shown) is said once, after the tabs, and not under each (call 226 point 3).
    let mut said_once: Vec<String> = Vec::new();
    for t in &whole.tabs {
        let (alike, own): (Vec<String>, Vec<String>) = t.lost.iter().cloned().partition(|l| l.starts_with("how its cells are shown"));
        for l in alike {
            if !said_once.contains(&l) {
                said_once.push(l);
            }
        }
        added += t.brought.done.len();
        // A tab with nothing to say is one line, and one with no rows none (call 543).
        if t.kept == 0 && nothing_to_say(&t.brought, &own) {
            if t.brought.rows > 0 {
                let _ = writeln!(out, "the tab {}: {}, the same as the job already has: {}", t.name, count(t.brought.rows, "row", "rows"), t.brought.same);
            }
            continue;
        }
        let _ = writeln!(out, "the tab {}: {} under its headings", t.name, count(t.brought.rows, "row", "rows"));
        out.push_str(&brought_body(&t.brought, &own));
        if t.kept > 0 {
            let _ = writeln!(out, "  in the job already, and left as the job has them: {}", t.kept);
        }
    }
    for l in &said_once {
        let _ = writeln!(out, "not read: {l}");
    }
    // A tab the program has no table for is named as it was typed, in the quotes a name goes in, and not as a program writes a string.
    for name in &whole.not_read {
        let _ = writeln!(out, "not read: the tab \"{name}\": this program has no table of that name");
    }
    for name in &whole.absent {
        let _ = writeln!(out, "no tab for {name}: what the job has is left as it is");
    }
    let _ = writeln!(out, "in all: {} set; {}", added, if refused == 0 { "no row refused".to_string() } else { format!("{} refused", count(refused, "row", "rows")) });
    Ok(out)
}
