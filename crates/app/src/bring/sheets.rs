//! The Import and Export sheets (contract 498X, call 498): a row for every kind the command line writes or brings in, the few a
//! person needs first and the rest under six heads, one open at a time. A row that has to know more (which level, which
//! party, whose bid) asks by a list to pick from. Each row calls the command line's own function, in `buildos_files`; the
//! words it says are that function's, less what only a command line has.

use std::path::Path;

use bevy::prelude::*;
use buildos_files::bring::{Done, Flags};
use buildos_files::kind::{self, Kind as FileKind};
use buildos_files::write::Out;
use buildos_files::{cad, marks, party};
use buildos_world::copyback::{self, Which, Word};
use buildos_world::page::Party;
use buildos_world::{file, view, Division, Job};

use super::{found, handed, titled};
use crate::clusters::Menu;
use crate::model::{Bring, Doc, Entry, Tone, WriteOut};
use crate::theme::{self, text, Fonts, Weight};

// ---------------------------------------------------------------- the rows

/// The heads the rows of both sheets stand under, in their order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Head {
    Estimate,
    Reports,
    Model,
    Field,
    Bids,
    Database,
}

impl Head {
    pub fn word(self) -> &'static str {
        match self {
            Head::Estimate => "Estimate",
            Head::Reports => "Reports",
            Head::Model => "Model",
            Head::Field => "Field",
            Head::Bids => "Bids",
            Head::Database => "Database",
        }
    }
    /// Its name on the map: both sheets have the head, and Import has a row called Estimate and one called Database.
    pub fn named(self, menu: Menu) -> String {
        format!("{}: {}", menu.opener(), self.word())
    }
}

/// A row of Export.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Goes {
    /// One the window had before this contract.
    Had(WriteOut),
    House,
    Clashes,
    Proposal,
    Page,
    PlanSet,
    Drawing,
    Copy,
    FieldSheet,
    Request,
    /// One of `TABLES`.
    Table(Out),
}

/// The tables written out one at a time: the row, what is said of it, the word the command line asks for it by, and what the
/// file is called after the job's name.
const TABLES: [(Out, &str, &str, &str, &str); 8] = [
    (Out::MyDatabase, "Database (Excel)", "database", "database", " database.xlsx"),
    (Out::Assemblies, "Assemblies (CSV)", "assemblies", "assemblies", " assemblies.csv"),
    (Out::Prices, "Price list (CSV)", "price list", "prices", " price list.csv"),
    (Out::Shapes, "Shapes (CSV)", "shapes", "shapes", " shapes.csv"),
    (Out::Connections, "Connections (CSV)", "connections", "connections", " connections.csv"),
    (Out::CabinetRules, "Cabinet codes (CSV)", "cabinet codes", "cabinet-rules", " cabinet codes.csv"),
    (Out::CrewRates, "Crew rates (CSV)", "crew rates", "crew-rates", " crew rates.csv"),
    (Out::MountingHeights, "Mounting heights (CSV)", "mounting heights", "mounting-heights", " mounting heights.csv"),
];

impl Goes {
    pub fn name(self) -> &'static str {
        match self {
            Goes::Had(what) => what.name(),
            Goes::House => super::HANDED[0].name,
            Goes::Clashes => super::HANDED[1].name,
            Goes::Proposal => "Proposal (PDF)",
            Goes::Page => "Job page",
            Goes::PlanSet => "Plan set (PDF)",
            Goes::Drawing => "CAD drawing (DXF)",
            Goes::Copy => "Job copy",
            Goes::FieldSheet => "Field sheet (Excel)",
            Goes::Request => "Bid request",
            Goes::Table(out) => TABLES.iter().find(|t| t.0 == out).map_or("", |t| t.1),
        }
    }
}

/// What Export opens on.
pub const EXPORT_FIRST: [Goes; 4] = [Goes::Had(WriteOut::Workbook), Goes::Had(WriteOut::Supplier), Goes::Had(WriteOut::Subcontractor), Goes::Had(WriteOut::Model)];
/// The rest, each under its head.
pub const EXPORT_UNDER: [(Head, &[Goes]); 6] = [
    (Head::Estimate, &[Goes::Had(WriteOut::Rows), Goes::Proposal]),
    (Head::Reports, &[Goes::Had(WriteOut::Pm), Goes::Page]),
    (Head::Model, &[Goes::PlanSet, Goes::Drawing, Goes::House, Goes::Clashes, Goes::Copy]),
    (Head::Field, &[Goes::Had(WriteOut::Field), Goes::FieldSheet]),
    (Head::Bids, &[Goes::Request]),
    (
        Head::Database,
        &[
            Goes::Table(Out::MyDatabase),
            Goes::Had(WriteOut::Items),
            Goes::Table(Out::Assemblies),
            Goes::Table(Out::Prices),
            Goes::Table(Out::Shapes),
            Goes::Table(Out::Connections),
            Goes::Table(Out::CabinetRules),
            Goes::Table(Out::CrewRates),
            Goes::Table(Out::MountingHeights),
        ],
    ),
];

/// A row of Import.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Comes {
    Drawing,
    /// A file of a kind, picked from the list.
    From(Bring),
    SampleAssemblies,
    SampleCatalog,
    SampleDatabase,
}

impl Comes {
    pub fn name(self) -> &'static str {
        match self {
            Comes::Drawing => "Drawing",
            Comes::From(what) => what.name(),
            Comes::SampleAssemblies => "Sample assemblies",
            Comes::SampleCatalog => "Sample catalog",
            Comes::SampleDatabase => "Sample database",
        }
    }
}

/// What Import opens on.
pub const IMPORT_FIRST: [Comes; 5] = [Comes::From(Bring::Any), Comes::Drawing, Comes::From(Bring::Prices), Comes::SampleAssemblies, Comes::SampleCatalog];
/// The rest, each under its head. (Nothing comes in that is a report.)
pub const IMPORT_UNDER: [(Head, &[Comes]); 5] = [
    (Head::Estimate, &[Comes::From(Bring::Prior), Comes::From(Bring::Markups)]),
    (Head::Model, &[Comes::From(Bring::Scan), Comes::From(Bring::Model), Comes::From(Bring::Systems), Comes::From(Bring::Product), Comes::From(Bring::Sheet), Comes::From(Bring::Copy)]),
    (Head::Field, &[Comes::From(Bring::FieldSheet)]),
    (Head::Bids, &[Comes::From(Bring::Bid)]),
    (
        Head::Database,
        &[
            Comes::From(Bring::Database),
            Comes::From(Bring::Items),
            Comes::From(Bring::Assemblies),
            Comes::From(Bring::Shapes),
            Comes::From(Bring::Connections),
            Comes::From(Bring::CabinetCodes),
            Comes::From(Bring::CrewRates),
            Comes::From(Bring::MountingHeights),
            Comes::SampleDatabase,
        ],
    ),
];

/// The names of a sheet's rows: those it opens on, and each head with those under it.
pub fn rows_of(menu: Menu) -> (Vec<&'static str>, Vec<(Head, Vec<&'static str>)>) {
    match menu {
        Menu::Write => (EXPORT_FIRST.iter().map(|g| g.name()).collect(), EXPORT_UNDER.iter().map(|(h, rows)| (*h, rows.iter().map(|g| g.name()).collect())).collect()),
        Menu::Bring => (IMPORT_FIRST.iter().map(|g| g.name()).collect(), IMPORT_UNDER.iter().map(|(h, rows)| (*h, rows.iter().map(|g| g.name()).collect())).collect()),
        _ => Default::default(),
    }
}

/// The controls of the two sheets that are not in view, each with what opens it: a row under a head by its head, a head and a
/// first row by the sheet's own row of the job's menu. `open` is the menu that is open.
pub fn ways(doc: &Doc, open: Option<Menu>) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for menu in [Menu::Bring, Menu::Write] {
        let (first, under) = rows_of(menu);
        // A list being picked from stands in the sheet's place: its rows are reached by opening the sheet again.
        let shown = open == Some(menu) && doc.glass.ask.is_none() && doc.entry.is_none();
        if !shown {
            out.extend(first.iter().map(|n| (n.to_string(), menu.opener().to_string())));
        }
        for (head, rows) in under {
            if !shown {
                out.push((head.named(menu), menu.opener().to_string()));
            }
            if !shown || doc.glass.head != Some(head) {
                out.extend(rows.iter().map(|n| (n.to_string(), head.named(menu))));
            }
        }
    }
    out
}

// ---------------------------------------------------------------- what is asked, by a pick

/// Something a row has to know, asked by a list to pick from, in the sheet the row was in.
#[derive(Clone, Debug)]
pub struct Ask {
    pub menu: Menu,
    pub title: String,
    pub picks: Vec<Pick>,
}

/// One line of the list. On the map it is "Pick" and its words.
#[derive(Clone, Debug)]
pub struct Pick {
    pub words: String,
    pub more: String,
    pub then: Then,
}

/// What a pick does.
#[derive(Clone, Debug)]
pub enum Then {
    /// The job's page, for a party; for a subcontractor, one division or all of them.
    Page(Party, Option<u8>),
    /// The divisions a page for a subcontractor can be cut to.
    PageDivisions,
    PlanSet(String),
    Drawing(String),
    Copy(String),
    Request(u8),
    /// The file picked is of this kind.
    Is(FileKind, String),
    Markups(String, usize, bool),
    Product(String, &'static str, Option<&'static str>),
    ProductNoUnit(String, &'static str),
    FieldSheetAnyway(String),
    /// The bid on this tab, or on the one tab there is: whose it is comes next.
    BidTab(String, Option<String>),
    Bid(String, Option<String>, String),
    Take(String, Option<String>),
    Leave,
}

fn pick(words: impl Into<String>, more: impl Into<String>, then: Then) -> Pick {
    Pick { words: words.into(), more: more.into(), then }
}

fn ask(doc: &mut Doc, menu: Menu, title: impl Into<String>, picks: Vec<Pick>) {
    let title = title.into();
    doc.glass.menu = Some(menu);
    doc.say(Tone::Ask, format!("{title}: pick from the list."));
    doc.glass.ask = Some(Ask { menu, title, picks });
    crate::panels::set_goal(2, 0.0);
    doc.touch();
}

/// Each level of the job, lowest first.
fn level_picks(doc: &mut Doc, then: impl Fn(String) -> Then) -> Vec<Pick> {
    let mut levels = buildos_world::building::storey_totals(&mut doc.job);
    levels.sort_by(|a, b| a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX)));
    levels.into_iter().map(|l| pick(l.name, "", then(l.path))).collect()
}

/// The divisions the job has lines in, in their order, each with how many.
fn divisions(doc: &mut Doc) -> Vec<(Division, usize)> {
    let est = view::estimate(&mut doc.job);
    let mut out: Vec<(Division, usize)> = Vec::new();
    for d in est.lines.iter().filter(|l| !l.off).filter_map(|l| l.division) {
        match out.iter_mut().find(|(have, _)| *have == d) {
            Some(e) => e.1 += 1,
            None => out.push((d, 1)),
        }
    }
    out.sort_by_key(|(d, _)| d.number());
    out
}

/// Who the job knows by name: whoever has bid on it, and whoever has quoted a material.
fn names(doc: &mut Doc) -> Vec<String> {
    let mut out: Vec<String> = {
        let mut q = doc.job.world.query::<&buildos_world::components::Bid>();
        q.iter(&doc.job.world).map(|b| b.from.clone()).collect()
    };
    out.extend(view::estimate(&mut doc.job).suppliers);
    out.sort();
    out.dedup();
    out
}

/// The parties a job goes to that have no name on it yet.
const PARTIES: [&str; 5] = ["Homeowner", "Architect", "Supplier", "Subcontractor", "Project manager"];

// ---------------------------------------------------------------- out

/// A row of Export pressed.
pub fn export(doc: &mut Doc, what: Goes) {
    match what {
        Goes::Had(what) => super::write_out(doc, what),
        Goes::House => super::hand_out(doc, super::HANDED[0]),
        Goes::Clashes => super::hand_out(doc, super::HANDED[1]),
        Goes::Proposal => handed(doc, "proposal", " proposal.pdf", |job, path, out| {
            let over = party::owner_refuse(path, out)?;
            party::owner(job, out, None, over)
        }),
        Goes::FieldSheet => handed(doc, "field sheet", " field sheet.xlsx", |job, path, out| table(job, path, out, Out::FieldSheet, "field-sheet")),
        Goes::Table(kind) => {
            if let Some((out_kind, _, said, word, ending)) = TABLES.iter().find(|t| t.0 == kind) {
                handed(doc, said, ending, |job, path, out| table(job, path, out, *out_kind, word));
            }
        }
        Goes::Page => {
            let mut picks: Vec<Pick> = [(Party::Owner, "Homeowner"), (Party::Architect, "Architect"), (Party::Supplier, "Supplier")].into_iter().map(|(p, words)| pick(words, "", Then::Page(p, None))).collect();
            picks.push(pick("Subcontractor", "", Then::PageDivisions));
            picks.push(pick("Project manager", "", Then::Page(Party::Pm, None)));
            return ask(doc, Menu::Write, "Job page for", picks);
        }
        Goes::PlanSet | Goes::Drawing => {
            let picks = level_picks(doc, |l| if what == Goes::PlanSet { Then::PlanSet(l) } else { Then::Drawing(l) });
            if picks.is_empty() {
                return crate::tools::cant(doc, "export it", "this job has no level to draw. Add a level first");
            }
            return ask(doc, Menu::Write, format!("{}, level", if what == Goes::PlanSet { "Plan set" } else { "CAD drawing" }), picks);
        }
        Goes::Copy => {
            let mut who = names(doc);
            who.extend(PARTIES.map(String::from));
            let picks = who.into_iter().map(|n| pick(n.clone(), "", Then::Copy(n))).collect();
            return ask(doc, Menu::Write, "Job copy for", picks);
        }
        Goes::Request => {
            let picks: Vec<Pick> = divisions(doc).into_iter().map(|(d, n)| pick(d.said(), view::so_many(n, "line"), Then::Request(d.number()))).collect();
            if picks.is_empty() {
                return crate::tools::cant(doc, "write a bid request", "the job has no line item with a division yet");
            }
            return ask(doc, Menu::Write, "Bid request for", picks);
        }
    }
    done(doc);
}

/// The sheet put away once a row has done what it does.
fn done(doc: &mut Doc) {
    doc.glass.menu = None;
    doc.glass.ask = None;
    doc.touch();
}

/// A kind `buildos_files::write` writes, as `buildos export` writes it.
fn table(job: &mut Job, path: &str, out: &str, kind: Out, word: &str) -> Result<String, String> {
    buildos_files::write::refuse_over_a_job(path, out)?;
    buildos_files::write::write(job, path, out, kind, &Flags::new("export", word))
}

/// The name of a level, for the name of a file.
fn level_name(doc: &mut Doc, path: &str) -> String {
    buildos_world::building::storey_totals(&mut doc.job).into_iter().find(|l| l.path == path).map(|l| safe(&l.name)).unwrap_or_default()
}

/// Words that can be part of a file's name on any machine.
fn safe(words: &str) -> String {
    words.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '-' } else { c }).collect::<String>().trim().to_string()
}

// ---------------------------------------------------------------- in

/// A row of Import pressed.
pub fn import(doc: &mut Doc, what: Comes) {
    match what {
        Comes::Drawing => {
            doc.browse = None;
            doc.open(Entry::Drawing, "");
            doc.say(Tone::Done, "Drawing: pick from the list, or drop the file here.");
            crate::panels::set_goal(2, 0.0);
        }
        // A table dropped on the window and waiting to be told what it is.
        Comes::From(what) => match doc.dropped.take() {
            Some(file) if what == Bring::Any || of_a_table(what) => {
                super::bring(doc, what, &file);
                if doc.glass.ask.is_none() {
                    done(doc);
                }
            }
            _ => crate::panels::ask_file(doc, what),
        },
        Comes::SampleAssemblies => {
            super::starter(doc);
            done(doc);
        }
        Comes::SampleCatalog => {
            super::starter_items(doc);
            done(doc);
        }
        Comes::SampleDatabase => {
            through(doc, "the sample database", "starter", FileKind::MyDatabase, &Flags::new("import", "database"));
            done(doc);
        }
    }
}

fn of_a_table(what: Bring) -> bool {
    endings(what).is_some_and(|all| all.contains(&".csv"))
}

/// The endings a kind's files have; none where every file is listed.
pub fn endings(what: Bring) -> Option<&'static [&'static str]> {
    Some(match what {
        Bring::Any => return None,
        Bring::Model | Bring::Systems => &[".ifc"],
        Bring::Product => &[".ifc", ".obj", ".step", ".stp", ".dwg"],
        Bring::Sheet | Bring::Markups => &[".pdf"],
        Bring::Scan => &[".ply"],
        Bring::Copy => &[".json"],
        Bring::Database => &[".xlsx"],
        _ => &[".csv", ".xlsx"],
    })
}

/// Whether a kind is brought in here, by the command line's own function, and not by the window's older ways.
pub fn is_here(what: Bring) -> bool {
    !matches!(what, Bring::Prices | Bring::Assemblies | Bring::Prior | Bring::Model | Bring::Sheet | Bring::Items | Bring::Scan)
}

/// A file picked for one of the kinds `is_here` names. `typed` is its name from the job's folder.
pub fn bring_here(doc: &mut Doc, what: Bring, typed: &str) {
    let typed = typed.trim();
    if typed.is_empty() {
        crate::tools::cant(doc, "import it", "no file was picked. Click it in the list, or drop it on this window");
        return doc.touch();
    }
    let f = typed.to_string();
    let table = |doc: &mut Doc, kind: FileKind| {
        through(doc, what.said(), &f, kind, &Flags::new("import", kind.import_word().unwrap_or("")));
    };
    match what {
        Bring::Any => any(doc, &f),
        Bring::Markups => markups(doc, &f),
        Bring::Systems => {
            let mut flags = Flags::new("import", "ifc");
            flags.push("--status", Some("Assumed"));
            flags.push("--source", Some(&super::source_of(&f)));
            flags.push("--only", Some("runs"));
            if through(doc, what.said(), &f, FileKind::DesignersModel, &flags) {
                doc.framed = false;
            }
        }
        Bring::Product => product(doc, &f),
        Bring::Copy => copy_back(doc, &f, None),
        Bring::FieldSheet => field_sheet(doc, &f, false),
        Bring::Bid => bid(doc, &f),
        Bring::Database => table(doc, FileKind::MyDatabase),
        Bring::Shapes => table(doc, FileKind::Shapes),
        Bring::Connections => table(doc, FileKind::Connections),
        Bring::CabinetCodes => table(doc, FileKind::CabinetRules),
        Bring::CrewRates => table(doc, FileKind::CrewRates),
        Bring::MountingHeights => table(doc, FileKind::MountingHeights),
        Bring::Prices | Bring::Assemblies | Bring::Prior | Bring::Model | Bring::Sheet | Bring::Items | Bring::Scan => super::bring(doc, what, &f),
    }
}

/// A file brought in by the command line's own function, and what it said. A refusal leaves the job as it was: the command line
/// throws away the job it read, and this one is the job on the screen.
fn attempt(doc: &mut Doc, typed: &str, kind: FileKind, flags: &Flags) -> Result<Done, String> {
    let given = if typed == "starter" { typed.to_string() } else { found(doc, typed).to_string_lossy().into_owned() };
    let path = doc.path.to_string_lossy().into_owned();
    let before = file::save(&mut doc.job);
    let done = buildos_files::bring(&mut doc.job, &path, &given, kind, flags);
    if done.is_err() {
        put_back(doc, &before);
    }
    done
}

/// The job as it was before something was tried on it.
fn put_back(doc: &mut Doc, before: &str) {
    if file::save(&mut doc.job) != before {
        if let Ok((job, _)) = file::load(before) {
            doc.job = job;
            doc.job.derive();
        }
    }
}

/// What a file did, said over the model: the first line whole, the rest under More. `what` is the kind in a sentence.
fn say_done(doc: &mut Doc, what: &str, typed: &str, done: &Done) {
    let mut told = in_order(&for_the_screen(&by_name(doc, typed, &done.said)));
    // What was taken off a copy opens with a word in capitals, and a bid's reply with its number in the job: neither is a person's.
    if let Some(rest) = told.strip_prefix("TAKEN from ") {
        told = format!("Taken from {rest}");
    }
    if let Some((_, rest)) = told.split_once(": ").filter(|(number, _)| number.strip_prefix("bid-").is_some_and(|n| n.chars().all(|c| c.is_ascii_digit()))) {
        told = rest.to_string();
    }
    // The program's own database is a file nobody has: its name is not said.
    told = told.replace("the \u{201c}starter\u{201d} database: brought in whole\n", "");
    told = theme::capital(&told);
    let see = told.lines().any(to_see);
    if done.changed {
        doc.job.derive();
        doc.edit(&format!("imported the {}", what.trim_start_matches("the ")));
    }
    // "Imported the shapes “house shapes”: 101 lines read, 27 set": the file is named after what it is, where the reply begins with it.
    let what = format!("the {}", what.trim_start_matches("the "));
    doc.say(if see { Tone::Warned } else { Tone::Done }, format!("Imported {what}{} {told}", if told.starts_with('\u{201c}') { "" } else { "." }));
    doc.redraw();
}

fn say_cannot(doc: &mut Doc, what: &str, typed: &str, why: &str) {
    let why = for_the_screen(&by_name(doc, typed, why));
    crate::tools::cant(doc, &format!("import the {}", what.trim_start_matches("the ")), if why.is_empty() { "the file could not be read".to_string() } else { why });
    doc.redraw();
}

/// A file brought in whole or not at all, and said. True where the job took it.
fn through(doc: &mut Doc, what: &str, typed: &str, kind: FileKind, flags: &Flags) -> bool {
    match attempt(doc, typed, kind, flags) {
        Ok(done) => {
            say_done(doc, what, typed, &done);
            true
        }
        Err(why) => {
            say_cannot(doc, what, typed, &why);
            false
        }
    }
}

/// Any file: what it is said to be is `kind::answers`' answer, and where it can be two things that is asked.
fn any(doc: &mut Doc, typed: &str) {
    let path = found(doc, typed);
    let called = format!("\u{201c}{}\u{201d}", titled(typed));
    match kind::answers(&path.to_string_lossy()) {
        Err(why) => say_cannot(doc, "file", typed, &why),
        Ok(all) if all.said.is_empty() => {
            crate::tools::cant(doc, "import the file", format!("{called} is not a kind of file this program reads"));
            doc.redraw();
        }
        Ok(all) if all.said.len() == 1 => is(doc, all.said[0].kind, typed),
        Ok(all) => {
            let picks = all.said.iter().map(|s| pick(theme::capital(&s.words), "", Then::Is(s.kind, typed.to_string()))).collect();
            ask(doc, Menu::Bring, format!("{called} is"), picks);
        }
    }
}

/// A file of a kind that has been said, by its row's own way.
fn is(doc: &mut Doc, kind: FileKind, typed: &str) {
    let ending = Path::new(typed).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    let row = match kind {
        FileKind::Plan => return plan(doc, typed, &ending),
        FileKind::Scan if ending != "ply" => return other_scan(doc, typed),
        FileKind::Scan => Bring::Scan,
        FileKind::MakerSheet => Bring::Sheet,
        FileKind::DesignersModel => Bring::Model,
        FileKind::MakersModel => Bring::Product,
        FileKind::FieldSheet => Bring::FieldSheet,
        FileKind::MyDatabase => Bring::Database,
        FileKind::Assemblies => Bring::Assemblies,
        FileKind::Items => Bring::Items,
        FileKind::Shapes => Bring::Shapes,
        FileKind::Connections => Bring::Connections,
        FileKind::CabinetRules => Bring::CabinetCodes,
        FileKind::CrewRates => Bring::CrewRates,
        FileKind::MountingHeights => Bring::MountingHeights,
        FileKind::PriceList => Bring::Prices,
        FileKind::PriorEstimate => Bring::Prior,
        FileKind::MeasuredMarks => Bring::Markups,
        FileKind::Bid => Bring::Bid,
        // A job is opened, not brought in; a copy of this one is compared.
        FileKind::Job => Bring::Copy,
    };
    super::bring(doc, row, typed);
}

/// The level a sheet goes under: the one on show, or the lowest with the whole house on show.
fn level_on_show(doc: &mut Doc) -> Option<String> {
    if doc.show.storey.is_none() {
        doc.show.storey = buildos_world::building::storey_totals(&mut doc.job).into_iter().min_by(|a, b| a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX))).map(|s| s.path);
    }
    doc.show.storey.clone()
}

/// A plan: a PDF of several pages lists them, a CAD drawing comes in at its own size as the command line brings it, and any other is
/// laid as the Drawing row lays it.
fn plan(doc: &mut Doc, typed: &str, ending: &str) {
    if ending != "dxf" {
        let pages = std::fs::read(found(doc, typed)).ok().and_then(|b| buildos_plans::size_of(&b, 1).ok()).map_or(1, |(_, n, _)| n);
        if pages > 1 && ending == "pdf" {
            doc.open(Entry::Drawing, format!("{typed}, 1"));
            doc.say(Tone::Done, format!("Picked {}: {pages} pages. Pick a page.", titled(typed)));
            return doc.touch();
        }
        return crate::plans::add(doc, &format!("{typed}, 1"));
    }
    let Some(level) = level_on_show(doc) else {
        crate::tools::cant(doc, "add the drawing", "this job has no level for it to be a plan of. Add a level first.");
        return doc.touch();
    };
    let (path, given) = (doc.path.to_string_lossy().into_owned(), found(doc, typed).to_string_lossy().into_owned());
    let before = file::save(&mut doc.job);
    match buildos_files::bring::plan(&mut doc.job, &path, &level, &titled(typed), &given, 1, buildos_world::value::Status::Assumed, &super::source_of(typed)) {
        Ok(said) => {
            doc.framed = false;
            say_done(doc, "CAD drawing", typed, &Done { said, changed: true });
        }
        Err(why) => {
            put_back(doc, &before);
            say_cannot(doc, "CAD drawing", typed, &why);
        }
    }
}

/// A scan that is not a PLY file, as the command line brings it in, under the level on show.
fn other_scan(doc: &mut Doc, typed: &str) {
    let Some(level) = level_on_show(doc) else {
        crate::tools::cant(doc, "import the scan", "this job has no level for it to be a scan of. Add a level first.");
        return doc.touch();
    };
    let mut flags = Flags::new("import", "scan");
    flags.push("--level", Some(&level));
    if through(doc, "scan", typed, FileKind::Scan, &flags) {
        doc.framed = false;
        doc.redraw();
    }
}

/// The measured marks of a marked-up drawing: of the one page that has some, or of the page picked.
fn markups(doc: &mut Doc, typed: &str) {
    let bytes = std::fs::read(found(doc, typed)).unwrap_or_default();
    let pages = buildos_plans::size_of(&bytes, 1).map_or(1, |(_, n, _)| n);
    let with: Vec<(usize, usize)> = (1..=pages.min(200)).filter_map(|p| buildos_plans::marks::read(&bytes, p).ok().map(|got| (p, marks::measured_and_unread(&got).0))).filter(|(_, n)| *n > 0).collect();
    if with.len() < 2 {
        return markups_of(doc, typed, with.first().map_or(1, |w| w.0), false);
    }
    let picks = with.into_iter().map(|(p, n)| pick(format!("Page {p}"), view::so_many(n, "markup"), Then::Markups(typed.to_string(), p, false))).collect();
    ask(doc, Menu::Bring, format!("Markups of \u{201c}{}\u{201d}", titled(typed)), picks);
}

fn markups_of(doc: &mut Doc, typed: &str, page: usize, counts: bool) {
    let mut flags = Flags::new("import", "marks");
    flags.push("--page", Some(&page.to_string()));
    if counts {
        flags.push("--counts", None);
    }
    match attempt(doc, typed, FileKind::MeasuredMarks, &flags) {
        Ok(done) => {
            say_done(doc, "markups", typed, &done);
            // The file states no count of its symbols: the page's are counted when that is asked for, and not before.
            if !counts && done.said.contains("counts left:") {
                doc.glass.menu = Some(Menu::Bring);
                doc.glass.ask = Some(Ask { menu: Menu::Bring, title: "Symbols are on the page too".into(), picks: vec![pick("Count them", "a line each", Then::Markups(typed.to_string(), page, true)), pick("Leave them", "", Then::Leave)] });
                doc.touch();
            }
        }
        Err(why) => say_cannot(doc, "markups", typed, &why),
    }
}

/// A maker's model: what kind of thing it is is asked where the file does not say, and its unit where the file has none.
fn product(doc: &mut Doc, typed: &str) {
    product_of(doc, typed, None, None);
}

const AS: [(&str, &str); 3] = [("Equipment", "equipment"), ("Fixture", "fixture"), ("Furnishing", "furnishing")];
const UNITS: [(&str, &str); 5] = [("Inches", "in"), ("Feet", "ft"), ("Millimeters", "mm"), ("Centimeters", "cm"), ("Meters", "m")];

fn product_of(doc: &mut Doc, typed: &str, kind: Option<&'static str>, unit: Option<Option<&'static str>>) {
    let mut flags = Flags::new("import", "maker-model");
    if let Some(k) = kind {
        flags.push("--as", Some(k));
    }
    if let Some(Some(u)) = unit {
        flags.push("--unit", Some(u));
    }
    let before = file::save(&mut doc.job);
    match attempt(doc, typed, FileKind::MakersModel, &flags) {
        Err(why) if kind.is_none() && why.contains("--as") => {
            let picks = AS.map(|(words, word)| pick(words, "", Then::Product(typed.to_string(), word, None))).to_vec();
            ask(doc, Menu::Bring, format!("\u{201c}{}\u{201d} is", titled(typed)), picks);
        }
        // No size is read off a file with no unit until it is said.
        Ok(done) if unit.is_none() && kind.is_some() && done.said.contains("the file states no unit") => {
            put_back(doc, &before);
            let k = kind.unwrap_or("equipment");
            let mut picks = UNITS.map(|(words, word)| pick(words, "", Then::Product(typed.to_string(), k, Some(word)))).to_vec();
            picks.push(pick("Not known", "no sizes", Then::ProductNoUnit(typed.to_string(), k)));
            ask(doc, Menu::Bring, "The file has no unit. Drawn in", picks);
        }
        Ok(done) => say_done(doc, "product model", typed, &done),
        Err(why) => say_cannot(doc, "product model", typed, &why),
    }
}

/// The field's sheet filled in. A value that changed since the sheet went out is put over only when that is said.
fn field_sheet(doc: &mut Doc, typed: &str, anyway: bool) {
    let mut flags = Flags::new("import", "field-sheet");
    if anyway {
        flags.push("--anyway", None);
    }
    match attempt(doc, typed, FileKind::FieldSheet, &flags) {
        Ok(done) => say_done(doc, "field sheet", typed, &done),
        Err(why) => {
            say_cannot(doc, "field sheet", typed, &why);
            if !anyway && why.contains("without --anyway") {
                doc.glass.menu = Some(Menu::Bring);
                doc.glass.ask = Some(Ask { menu: Menu::Bring, title: "The job changed since the sheet went out".into(), picks: vec![pick("Import anyway", "the field's figures", Then::FieldSheetAnyway(typed.to_string())), pick("Leave the job as it is", "", Then::Leave)] });
                doc.touch();
            }
        }
    }
}

/// A bid come back: the tab it is on where the workbook has more than one, then whose it is.
fn bid(doc: &mut Doc, typed: &str) {
    let bytes = std::fs::read(found(doc, typed)).unwrap_or_default();
    let tabs: Vec<String> = if buildos_sheets::sort_of(&bytes) == Some(buildos_sheets::Sort::Xlsx) { buildos_sheets::read_tabs(&bytes).unwrap_or_default().into_iter().filter(|t| buildos_world::bids::has_headings(&t.rows)).map(|t| t.name).collect() } else { Vec::new() };
    if tabs.len() > 1 {
        let picks = tabs.into_iter().map(|t| pick(t.clone(), "", Then::BidTab(typed.to_string(), Some(t)))).collect();
        return ask(doc, Menu::Bring, format!("The bid in \u{201c}{}\u{201d} is on", titled(typed)), picks);
    }
    bid_from(doc, typed, None);
}

/// Whose bid it is: who the sheet says made it out, then the names the job has, then the file's own name.
fn bid_from(doc: &mut Doc, typed: &str, tab: Option<String>) {
    let bytes = std::fs::read(found(doc, typed)).unwrap_or_default();
    let by = buildos_sheets::read(&bytes, tab.as_deref()).ok().and_then(|sheet| {
        let row = sheet.rows.iter().find(|r| r.first().is_some_and(|c| c.trim().trim_end_matches(':').eq_ignore_ascii_case("Bid by")))?;
        row.iter().skip(1).map(|c| c.trim().to_string()).find(|c| !c.is_empty())
    });
    let mut who: Vec<(String, &str)> = by.into_iter().map(|n| (n, "on the sheet")).collect();
    for n in names(doc) {
        if !who.iter().any(|(have, _)| have.eq_ignore_ascii_case(&n)) {
            who.push((n, ""));
        }
    }
    let file = titled(typed);
    if !who.iter().any(|(have, _)| have.eq_ignore_ascii_case(&file)) {
        who.push((file, "the file's name"));
    }
    let picks = who.into_iter().map(|(n, more)| pick(n.clone(), more, Then::Bid(typed.to_string(), tab.clone(), n))).collect();
    ask(doc, Menu::Bring, "Bid from", picks);
}

/// A copy of the job come back: with `take` none, what it changed, listed to be taken; else that change, or ("") all of them.
fn copy_back(doc: &mut Doc, typed: &str, take: Option<Which>) {
    let path = found(doc, typed);
    let read = std::fs::read_to_string(&path).map_err(|e| format!("{} {}", titled(typed), crate::plans::why_not_opened(&e))).and_then(|text| file::load(&text).map_err(|e| e.to_string()));
    let (mut copy, _) = match read {
        Ok(read) => read,
        Err(why) => return say_cannot(doc, "job copy", typed, &why),
    };
    if !matches!(copyback::copied_from(&copy), Ok(Some(_))) {
        crate::tools::cant(doc, "import the job copy", format!("\u{201c}{}\u{201d} is a job of its own, not a copy sent out of this one: it is opened, not imported", titled(typed)));
        return doc.redraw();
    }
    let called = path.to_string_lossy().into_owned();
    let taken = take.is_some();
    if let Some(which) = take {
        let before = file::save(&mut doc.job);
        match party::take(&mut doc.job, &mut copy, &called, &which) {
            Ok(done) => say_done(doc, "job copy", typed, &done),
            Err(why) => {
                put_back(doc, &before);
                return say_cannot(doc, "job copy", typed, &why);
            }
        }
    }
    let list = match party::compare(&mut doc.job, &mut copy, &called) {
        Ok(list) => list,
        Err(why) => return say_cannot(doc, "job copy", typed, &why),
    };
    let takes: Vec<&copyback::Change> = list.changes.iter().filter(|c| c.cannot.is_none() && c.word != Word::BothChanged).collect();
    if takes.is_empty() {
        if !taken {
            let whose = list.from.as_ref().map(|f| f.party.clone()).unwrap_or_default();
            doc.say(Tone::Done, format!("Job copy from {whose}: nothing in it to take\n{}", for_the_screen(&list.lines().join("\n")).replacen("COMPARED: ", "", 1)));
        }
        return done(doc);
    }
    let whose = list.from.as_ref().map(|f| f.party.clone()).unwrap_or_default();
    let cost = |m: copyback::Money| m.0.map_or("not priced".to_string(), view::money);
    let mut picks = vec![pick(if taken { "Take the rest" } else { "Take all" }, format!("job cost {}", cost(list.job_cost_all)), Then::Take(typed.to_string(), None))];
    // One row a thing: a thing is taken with everything the copy changed on it, as the command line takes it by its name.
    let by = |c: &copyback::Change| if c.path.is_empty() { c.name.clone() } else { c.path.clone() };
    let mut things: Vec<(String, Vec<&copyback::Change>)> = Vec::new();
    for c in &takes {
        match things.iter_mut().find(|(k, _)| *k == by(c)) {
            Some((_, all)) => all.push(*c),
            None => things.push((by(c), vec![*c])),
        }
    }
    for (key, all) in things {
        // A change that is about a cost line names the line, as the model's own list does ("..., line Pipe hangers"): a line added
        // to a pipe is not the pipe added (contract 499C; the join of call 506).
        let said: Vec<String> = all
            .iter()
            .map(|c| {
                let line = c.line.as_ref().map(|l| format!("line {l} ")).unwrap_or_default();
                if c.what.is_empty() { format!("{line}{}", c.word.said()) } else { format!("{line}{}: {} to {}", c.what, c.job_has, c.copy_has) }
            })
            .collect();
        // What each moves is worked out change by change: a figure stands beside a thing with one.
        let moves = if let [only] = all.as_slice() { only.job_cost.map(|m| format!("job cost {}", cost(m))).unwrap_or_default() } else { String::new() };
        picks.push(pick(format!("{}, {}", all[0].name, said.join("; ")), moves, Then::Take(typed.to_string(), Some(key))));
    }
    picks.push(pick(if taken { "Leave the rest" } else { "Take none" }, "", Then::Leave));
    let (n, both) = (takes.len(), list.count(Word::BothChanged));
    let told = list.lines().join("\n");
    if !taken {
        // Nothing is in the job yet: it is a list.
        doc.say(Tone::Ask, format!("Job copy from {whose}: {} to take or leave\n{}", view::so_many(n, "change"), for_the_screen(&told).replacen("COMPARED: ", "", 1)));
    }
    doc.glass.menu = Some(Menu::Bring);
    doc.glass.ask = Some(Ask { menu: Menu::Bring, title: format!("{whose}: {}{}", view::so_many(n, "change"), if both > 0 { format!(", {both} both changed") } else { String::new() }), picks });
    crate::panels::set_goal(2, 0.0);
    doc.touch();
}

// ---------------------------------------------------------------- a pick made

/// A line of the list pressed.
pub fn picked(doc: &mut Doc, then: Then) {
    done(doc);
    match then {
        Then::Leave => doc.say(Tone::Done, "Left as it is."),
        Then::PageDivisions => {
            let mut picks = vec![pick("Every division", "", Then::Page(Party::Subcontractor, None))];
            picks.extend(divisions(doc).into_iter().map(|(d, n)| pick(d.said(), view::so_many(n, "line"), Then::Page(Party::Subcontractor, Some(d.number())))));
            ask(doc, Menu::Write, "Job page for the subcontractor of", picks);
        }
        Then::Page(who, division) => {
            let of = division.and_then(Division::of_number).map(|d| format!(", {}", safe(&d.said()))).unwrap_or_default();
            handed(doc, "job page", &format!(" page for the {}{of}.html", who.said()), |job, path, out| {
                party::page_refuse(path, out)?;
                party::page(job, path, out, who, division.map(|d| d.to_string()).as_deref(), None)
            });
        }
        Then::PlanSet(level) => {
            let ending = format!(" plan set, {}.pdf", level_name(doc, &level));
            handed(doc, "plan set", &ending, |job, path, out| {
                let opts = buildos_files::write::plan_set_options(None, None, None)?;
                let over = buildos_files::write::plan_set_refuse(path, out)?;
                buildos_files::write::plan_set(job, &level, out, &opts, over, false)
            });
        }
        Then::Drawing(level) => {
            let ending = format!(" {}.dxf", level_name(doc, &level));
            handed(doc, "CAD drawing", &ending, |job, path, out| {
                cad::refuse(path, out)?;
                cad::export(job, out, &level).map(|said| format!("{said}\n"))
            });
        }
        Then::Copy(who) => handed(doc, "job copy", &format!(" for {}.json", safe(&who)), |job, path, out| {
            party::copy_refuse(out)?;
            // The takeoff alone: the builder's costs and price are sent by the command line's `--with` until the window asks which (call 506).
            party::copy(job, path, out, &who, buildos_world::copyback::Sent::Unpriced)
        }),
        Then::Request(n) => {
            let of = Division::of_number(n).map(|d| safe(&d.said())).unwrap_or_default();
            handed(doc, "bid request", &format!(" bid request, {of}.xlsx"), |job, path, out| {
                buildos_files::write::refuse_over_a_job(path, out)?;
                let mut flags = Flags::new("export", "subcontractor");
                flags.push("--division", Some(&n.to_string()));
                buildos_files::write::write(job, path, out, Out::Estimate, &flags)
            });
        }
        Then::Is(kind, f) => is(doc, kind, &f),
        Then::Markups(f, page, counts) => markups_of(doc, &f, page, counts),
        Then::Product(f, kind, unit) => product_of(doc, &f, Some(kind), unit.map(Some)),
        Then::ProductNoUnit(f, kind) => product_of(doc, &f, Some(kind), Some(None)),
        Then::FieldSheetAnyway(f) => field_sheet(doc, &f, true),
        Then::BidTab(f, tab) => bid_from(doc, &f, tab),
        Then::Bid(f, tab, who) => {
            let mut flags = Flags::new("import", "bid");
            flags.push("--from", Some(&who));
            if let Some(t) = &tab {
                flags.push("--tab", Some(t));
            }
            through(doc, "bid", &f, FileKind::Bid, &flags);
        }
        Then::Take(f, which) => copy_back(doc, &f, Some(which.map_or(Which::All, |n| Which::Only(vec![n])))),
    }
    doc.touch();
}

// ---------------------------------------------------------------- the words

/// The files named as a person names them: no folder, no ending.
fn by_name(doc: &Doc, typed: &str, text: &str) -> String {
    let quoted = |name: &str| format!("\u{201c}{}\u{201d}", titled(name));
    let full = found(doc, typed).to_string_lossy().into_owned();
    let job = doc.path.to_string_lossy().into_owned();
    let file = Path::new(typed).file_name().and_then(|n| n.to_str()).unwrap_or(typed);
    let mut out = text.replace(&full, &quoted(typed)).replace(&job, "the job");
    if file.contains('.') {
        out = out.replace(file, &quoted(typed));
    }
    out
}

/// Whether some words are for whoever types commands: a flag, a command in its marks, or the program's own word before a verb.
fn is_a_command(words: &str) -> bool {
    let flag = words.match_indices("--").any(|(i, _)| words[i + 2..].starts_with(|c: char| c.is_ascii_lowercase()) && (i == 0 || words[..i].ends_with([' ', '(', '`'])));
    flag || words.contains('`') || words.starts_with(&format!("{} ", buildos_world::name::WORD)) || words.contains(&format!(" {} ", buildos_world::name::WORD))
}

/// What the command line says, less what only a command line has: a clause that tells which flag to add, or which command to give,
/// is left out, and the rest stands as it was.
pub fn for_the_screen(told: &str) -> String {
    let told = told.replace("if it is right, set it, or bring the list again with --take-far", "if it is right, set it");
    let mut out: Vec<String> = Vec::new();
    for line in told.trim_end().lines() {
        if !is_a_command(line) {
            out.push(line.to_string());
            continue;
        }
        let kept = clauses(&without_brackets(line));
        if !kept.trim().is_empty() {
            out.push(kept);
        }
    }
    out.join("\n")
}

/// The line with what stands in brackets cut to the clauses that are not a command, and an empty pair of brackets left out.
fn without_brackets(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(open) = rest.find('(') {
        let mut deep = 0;
        let close = rest[open..].char_indices().find_map(|(i, c)| {
            deep += (c == '(') as i32 - (c == ')') as i32;
            (c == ')' && deep == 0).then_some(open + i)
        });
        let Some(close) = close else { break };
        out.push_str(&rest[..open]);
        let inside = &rest[open + 1..close];
        let kept = if is_a_command(inside) { clauses(inside) } else { inside.to_string() };
        if kept.trim().is_empty() {
            out.truncate(out.trim_end().len());
        } else {
            out.push_str(&format!("({})", kept.trim()));
        }
        rest = &rest[close + 1..];
    }
    out + rest
}

/// The clauses of a line that are not a command, joined as they were.
fn clauses(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    let mut before = "";
    loop {
        let at = [rest.find("; "), rest.find(". ")].into_iter().flatten().min();
        let (piece, mark, next) = match at {
            Some(i) => (&rest[..i], &rest[i..i + 2], &rest[i + 2..]),
            None => (rest, "", ""),
        };
        // What a clause says before it tells which flag to add stands: "tab B has prices, $5,000.00: read it with --tab".
        let piece = match piece.find(" --").and_then(|flag| piece[..flag].rfind(": ")) {
            Some(cut) if is_a_command(piece) => &piece[..cut],
            _ => piece,
        };
        if !is_a_command(piece) {
            if !out.is_empty() {
                out.push_str(before);
            }
            out.push_str(piece);
            before = mark;
        }
        if at.is_none() {
            break;
        }
        rest = next;
    }
    out
}

/// The lines in the order a person reads them on the card, the outcome first: what a table set goes on the line that counts its rows,
/// and the closing line of a field sheet or of a database goes to the head.
fn in_order(told: &str) -> String {
    let mut lines: Vec<String> = told.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    if let Some(i) = lines.iter().position(|l| l.starts_with("in all: ") || l.contains(" value was measured") || l.contains(" values were measured")) {
        let closing = lines.remove(i);
        let at = usize::from(closing.starts_with("in all: "));
        lines.insert(at.min(lines.len()), closing);
    }
    // A table: what was read and what was set on one line, as the window has always said it of a price list; and no line for nothing.
    let mut i = 0;
    while i < lines.len() {
        let read = lines[i].strip_suffix(" under its headings").map(|l| {
            // Counted in lines, as the window counts what it has no word of its own for (call 178), and not in rows.
            let l = l.replace(" (CSV): ", ": ").replace(" (XLSX): ", ": ");
            l.strip_suffix(" rows").map(|n| format!("{n} lines")).or_else(|| l.strip_suffix(" row").map(|n| format!("{n} line"))).unwrap_or(l)
        });
        if let (Some(read), Some(set)) = (read, lines.get(i + 1).and_then(|l| l.strip_prefix("set: ")).map(str::to_string)) {
            lines.remove(i + 1);
            lines[i] = format!("{read} read, {set} set");
        }
        i += 1;
    }
    lines.retain(|l| l != "the same as the job already has: 0" && l != "not used: 0");
    for l in lines.iter_mut().filter(|l| l.starts_with("NOTE: ")) {
        l.replace_range(..4, "Note");
    }
    lines.join("\n")
}

/// Whether a line says something was left out, not read or not taken: the card is then one to look at.
fn to_see(line: &str) -> bool {
    let l = line.trim_start();
    let none = l.ends_with(": 0") || l.ends_with("no row refused");
    !none && (["not used:", "not read", "not brought in:", "not kept", "not written", "held:", "refused", "! ", "left out", "left  ", "both changed"].iter().any(|w| l.starts_with(w)) || l.contains(" not taken"))
}

// ---------------------------------------------------------------- the two sheets drawn

fn a_row(c: &mut ChildSpawnerCommands, fonts: &Fonts, name: String, words: &str, more: &str, act: impl Fn(&mut Doc) + Send + Sync + 'static) {
    crate::panels::row(c, false, name, act, |r| {
        r.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }, Pickable::IGNORE)).with_child((text(fonts, words, 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
        if !more.is_empty() {
            r.spawn((text(fonts, more, 11.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
        }
    });
}

/// A head: its word and an arrowhead, which turns when it is open.
fn a_head(c: &mut ChildSpawnerCommands, fonts: &Fonts, menu: Menu, head: Head, open: bool) {
    crate::panels::row(c, false, head.named(menu), move |doc| {
        doc.glass.head = if doc.glass.head == Some(head) { None } else { Some(head) };
        doc.touch();
    }, |r| {
        r.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE)).with_child((text(fonts, head.word(), 13.0, Weight::Semibold, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
        crate::clusters::caret(r, open, theme::ink_soft());
    });
}

/// The rows of a sheet: the first few, a line, and the heads, the open one with its rows under it, set in.
fn a_sheet<R: Copy + Send + Sync + 'static>(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, menu: Menu, first: &[R], under: &[(Head, &[R])], name: fn(R) -> &'static str, act: fn(&mut Doc, R)) {
    if let Some(ask) = doc.glass.ask.as_ref().filter(|a| a.menu == menu) {
        c.spawn(Node { padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, ask.title.clone(), 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
        for p in &ask.picks {
            let then = p.then.clone();
            a_row(c, fonts, format!("Pick {}", p.words), &p.words, &p.more, move |doc| picked(doc, then.clone()));
        }
        a_row(c, fonts, format!("Back to {}", menu.opener()), &format!("\u{2039}  {}", menu.opener()), "", |doc| {
            doc.glass.ask = None;
            crate::panels::set_goal(2, 0.0);
            doc.touch();
        });
        return;
    }
    for r in first {
        let r = *r;
        a_row(c, fonts, name(r).to_string(), name(r), "", move |doc| act(doc, r));
    }
    c.spawn((Node { height: px(1.0), margin: UiRect::vertical(px(4.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::glass_rule()), Pickable::IGNORE));
    for (head, rows) in under {
        let open = doc.glass.head == Some(*head);
        a_head(c, fonts, menu, *head, open);
        if open {
            c.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::left(px(14.0)), flex_shrink: 0.0, ..default() }).with_children(|c| {
                for r in *rows {
                    let r = *r;
                    a_row(c, fonts, name(r).to_string(), name(r), "", move |doc| act(doc, r));
                }
            });
        }
    }
}

pub fn export_sheet(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    a_sheet(c, fonts, doc, Menu::Write, &EXPORT_FIRST, &EXPORT_UNDER, Goes::name, export);
}

pub fn import_sheet(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    match doc.entry {
        Some((Entry::BringIn(what), _)) if has_its_own_list(what) => a_list(c, fonts, doc, what),
        Some((Entry::BringIn(_) | Entry::Drawing, _)) => crate::panels::picker(c, fonts, doc),
        _ => a_sheet(c, fonts, doc, Menu::Bring, &IMPORT_FIRST, &IMPORT_UNDER, Comes::name, import),
    }
}

/// Whether a kind's files are not the tables `panels::picker` lists for a kind it does not know: they are listed here.
fn has_its_own_list(what: Bring) -> bool {
    is_here(what) && endings(what) != Some(&[".csv", ".xlsx"])
}

/// A file's place as it lies from a folder.
fn lies_from(from: &Path, to: &Path) -> String {
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let same = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec!["..".to_string(); from.len() - same];
    parts.extend(to[same..].iter().map(|c| c.as_os_str().to_string_lossy().to_string()));
    parts.join("/")
}

/// The files of a kind in a folder, to click one. Nothing is typed.
fn a_list(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, what: Bring) {
    let home = crate::plans::folder_of(&doc.path);
    let home = std::fs::canonicalize(&home).unwrap_or(home);
    let here = doc.browse.clone().unwrap_or_else(|| home.clone());
    let (mut folders, mut files): (Vec<String>, Vec<String>) = Default::default();
    for e in std::fs::read_dir(&here).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let low = name.to_lowercase();
        match e.file_type() {
            Ok(t) if t.is_dir() => folders.push(name),
            // The job itself is not a file to bring into it.
            Ok(_) if here.join(&name) != doc.path && endings(what).is_none_or(|k| k.iter().any(|k| low.ends_with(k))) => files.push(name),
            _ => {}
        }
    }
    folders.sort_by_key(|n| n.to_lowercase());
    files.sort_by_key(|n| n.to_lowercase());
    let called = |p: &Path| p.file_name().map_or("this computer".to_string(), |n| n.to_string_lossy().to_string());
    let faint = |c: &mut ChildSpawnerCommands, words: String| {
        c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, words, 11.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
    };
    theme::heading(c, fonts, &format!("Import: {}", what.said()));
    faint(c, if here == home { "This job's folder".to_string() } else { format!("In {}", called(&here)) });
    let nothing = files.is_empty() && folders.is_empty();
    if let Some(up) = here.parent().map(Path::to_path_buf) {
        let words = if up == home { "\u{2039}  Back to this job's folder".to_string() } else if here == home { "\u{2039}  Up to the folder above".to_string() } else { format!("\u{2039}  Back to {}", called(&up)) };
        // With nothing else to pick, the row that goes back is the one thing lit (contract 490S point 16).
        crate::panels::row(c, nothing, "Up one folder".into(), move |doc| {
            doc.browse = Some(up.clone());
            doc.touch();
        }, |r| {
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }, Pickable::IGNORE)).with_child((text(fonts, words, 13.0, Weight::Medium, if nothing { theme::accent() } else { theme::ink() }), Pickable::IGNORE));
        });
    }
    for name in folders.iter().take(40) {
        let into = here.join(name);
        a_row(c, fonts, format!("Folder {name}"), name, "Folder", move |doc| {
            doc.browse = Some(into.clone());
            doc.touch();
        });
    }
    for name in files.iter().take(200) {
        let lies = lies_from(&home, &here.join(name));
        let ending = Path::new(name).extension().map_or(String::new(), |e| e.to_string_lossy().to_uppercase());
        a_row(c, fonts, format!("File {name}"), &titled(name), &ending, move |doc| {
            doc.entry = None;
            doc.form.clear();
            doc.browse = None;
            crate::panels::set_goal(2, 0.0);
            super::bring(doc, what, &lies);
            doc.touch();
        });
    }
    if files.is_empty() {
        faint(c, crate::panels::nothing_here(what.said(), &if here == home { "This job's folder".to_string() } else { format!("In {}", called(&here)) }, !folders.is_empty(), here.parent().is_some()));
    } else if files.len() > 200 || folders.len() > 40 {
        faint(c, "More than fit in this list: go into a folder.".to_string());
    }
}

#[cfg(test)]
#[path = "sheets_498x.rs"]
mod sheets_498x_tests;
