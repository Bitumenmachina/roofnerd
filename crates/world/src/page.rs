//! The job written out as one page any party opens (contract 396P, `record/PROPOSALS.md` 52): the house in 3D and what that
//! party is given today, in one file that opens in a browser, on a phone, with nothing installed and nothing asked for.
//!
//! **No figure is worked here.** The yard's rows, the subcontractor's and the PM's are the rows `export::lens_out_for` writes
//! on their own sheets; the list to verify is `vif::vif`; the price is `view::estimate`'s; how sure a thing is drawn is
//! `building::placements`' own word for it. This file chooses which of them a party is given and sets them as a page.
//!
//! **What a party is not given is not in the file**: the page is written from that party's rows alone, so there is nothing to
//! hide. The estimate is read whole for the owner's one figure, the price, and only that figure is written. What rides on a
//! thing to verify is the builder's cost of it: the PM is shown it, as on his sheet today; the owner and the architect are
//! given the same list by place, without it.
//!
//! The page's own markup, its style and the viewer that draws the house are files a person can read, beside this one in
//! `page/`. The viewer is ours and uses no library. The 3D file is `export gltf`'s, carried as it is; its writer is in the
//! crate of the building files, so the caller hands it in.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;

use crate::building::{forms, placements, Discipline, Placement, Shape};

use crate::export::{by_size, laid_out_by_size, laid_out_cut, lens_out_for, on_systems::Systems, read_ref, things_sure, trade_words, Lens, Out, OutSheet, Trade};
use crate::names_out::Names;
use crate::owner::Row;
use crate::value::{Status, Val};
use crate::vif::{self, Question};
use crate::{view, Division, Item, Job, Kind, Level, Node, SystemInfo};

/// A title longer than this is cut off over the house and said whole where the list starts.
const LONG_TITLE: usize = 80;

const PAGE: &str = include_str!("page/page.html");
const STYLE: &str = include_str!("page/page.css");
const VIEWER: &str = include_str!("page/view.js");

/// Whose copy it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Party {
    Owner,
    Architect,
    Supplier,
    Subcontractor,
    Pm,
}

/// The parties as the command line takes them, for a refusal.
pub const PARTIES: &str = "owner, architect, supplier, subcontractor or pm";

impl Party {
    pub fn parse(word: &str) -> Result<Party, String> {
        Ok(match word {
            "owner" => Party::Owner,
            "architect" => Party::Architect,
            "supplier" => Party::Supplier,
            "subcontractor" | "sub" => Party::Subcontractor,
            "pm" => Party::Pm,
            other => return Err(format!("a page is for the owner, architect, supplier, subcontractor or pm; {other:?} is none of them")),
        })
    }

    /// As the page says who it is for.
    pub fn said(self) -> &'static str {
        match self {
            Party::Owner => "homeowner",
            Party::Architect => "architect",
            Party::Supplier => "supplier",
            Party::Subcontractor => "subcontractor",
            Party::Pm => "project manager",
        }
    }
}

/// The page, and what is said of it when it is written.
#[derive(Clone, Debug)]
pub struct Page {
    pub html: String,
    /// What is on it beside the house, each list with how many rows.
    pub lists: Vec<(&'static str, usize)>,
}

/// The job as one page for `party`. `house` is the 3D file, or why there is none; `day` is written `2026-01-31`.
pub fn page(job: &mut Job, party: Party, division: Option<&str>, house: Result<&[u8], &str>, day: &str) -> Result<Page, String> {
    page_good_until(job, party, division, house, day, None)
}

/// The same, the homeowner's price said good until a day (`2027-01-31`). No other party's page says it.
pub fn page_good_until(job: &mut Job, party: Party, division: Option<&str>, house: Result<&[u8], &str>, day: &str, good_until: Option<&str>) -> Result<Page, String> {
    page_cut(job, party, division, None, house, day, good_until)
}

/// The same, the subcontractor's page cut to a system as the bid request is (contract 499P), or to Plumbing or HVAC by that name.
pub fn page_cut(job: &mut Job, party: Party, division: Option<&str>, system: Option<&str>, house: Result<&[u8], &str>, day: &str, good_until: Option<&str>) -> Result<Page, String> {
    if good_until.is_some() && party != Party::Owner {
        return Err("only the homeowner's page says how long the price is good".into());
    }
    if division.is_some() && party != Party::Subcontractor {
        return Err("only the subcontractor's page is cut to one division".into());
    }
    if system.is_some() && party != Party::Subcontractor {
        return Err("only the subcontractor's page is cut to one system".into());
    }
    let cut = Cut::of(job, division.map(Division::parse).transpose()?, system)?;
    let mut set = Set::default();
    if house.is_ok() {
        set.drawn = Some(Drawn::of(job)?);
    }
    match party {
        Party::Owner => owner(job, day, good_until, &mut set)?,
        Party::Architect => architect(job, &mut set),
        Party::Supplier => supplier(job, &mut set)?,
        Party::Subcontractor => subcontractor(job, &cut, &mut set)?,
        Party::Pm => pm(job, &mut set)?,
    }
    let title = job.world.get::<crate::JobInfo>(job.root()).map(|j| j.title.clone()).unwrap_or_default();
    let mut whose = format!("For the {}", party.said());
    if let Some(d) = cut.division {
        let _ = write!(whose, ", {} {}", d.number(), d.title());
    }
    if let Some(of) = cut.trade.or(cut.system.as_deref()) {
        let _ = write!(whose, ", {of}");
    }
    // Whose price or request it is, where the job says, on every page (calls 505 and 511).
    if let Some(b) = job.builder() {
        let _ = write!(whose, ", {}", crate::owner::from(b));
    }
    // A title too long to stand over the house is cut off up there, and said whole where the list starts.
    let mut body = String::new();
    if title.chars().count() > LONG_TITLE {
        let _ = write!(body, "\n<p class=\"full\">{}</p>", safe(&title));
    }
    body.push_str(&set.html);
    // A page that leaves the builder's hands names no thing by the program's tag (call 482 point 6): in its rows, in what the
    // viewer is told and in the 3D file it carries, each stands under its number alone. The PM's page is the builder's.
    let keys = if party == Party::Pm { HashMap::new() } else { keys(job) };
    let mut body = unnamed(&body, &keys);
    let told = unnamed(&data(&trades(job, &set.work)), &keys);
    let house_of = house.ok().map(|b| unnamed_house(b, &keys));
    if !set.not_drawn.is_empty() {
        let n = set.not_drawn.len();
        let _ = write!(body, "\n<p class=\"said\">{} listed {} not in the 3D.</p>", view::so_many(n, "thing"), if n == 1 { "is" } else { "are" });
    }
    let cannot = match house {
        Ok(_) => "The house cannot be drawn in 3D here. The rest reads as it is.",
        Err(_) => "Nothing is drawn yet, so there is no house to show.",
    };
    let html = filled(
        PAGE,
        &[
            ("style", STYLE),
            ("title", &safe(&title)),
            ("whose", &safe(&whose)),
            ("day", &day_said(day)),
            ("cannot", cannot),
            ("body", &body),
            // The homeowner's rows carry no marks: the price says for itself that it is not firm.
            ("legend", if party == Party::Owner { "" } else { "<p>Assumed: not yet measured. Unknown: no figure yet. No mark: Known.</p>\n" }),
            ("trades", &told),
            ("house", &house_of.as_deref().map(base64).unwrap_or_default()),
            ("viewer", VIEWER),
        ],
    );
    Ok(Page { html, lists: set.lists })
}

/// Each thing's path, and the key it stands under on a page handed out: its number, which no other thing of the job has.
fn keys(job: &mut Job) -> HashMap<String, String> {
    let mut q = job.world.query::<&Node>();
    q.iter(&job.world).filter_map(|n| n.path.rsplit_once('-').map(|(_, number)| (n.path.clone(), format!("n{}", number.trim_start_matches('0'))))).collect()
}

/// The words with each of those paths, where it stands whole, written as its key.
fn unnamed(text: &str, keys: &HashMap<String, String>) -> String {
    let part = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        let at = rest.find(part).unwrap_or(rest.len());
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.find(|c| !part(c)).unwrap_or(rest.len());
        let word = &rest[..end];
        out.push_str(keys.get(word).map_or(word, String::as_str));
        rest = &rest[end..];
    }
    out
}

/// The 3D file with the same done to its words (its first part); its shapes are as they were. What is not such a file is
/// left as it is.
fn unnamed_house(glb: &[u8], keys: &HashMap<String, String>) -> Vec<u8> {
    let long = glb.get(12..16).and_then(|b| b.try_into().ok()).map(|b| u32::from_le_bytes(b) as usize);
    let Some((words, rest)) = long.and_then(|n| Some((std::str::from_utf8(glb.get(20..20 + n)?).ok()?, glb.get(20 + n..)?))) else {
        return glb.to_vec();
    };
    if keys.is_empty() {
        return glb.to_vec();
    }
    let mut words = unnamed(words, keys).trim_end().to_string();
    while words.len() % 4 != 0 {
        words.push(' ');
    }
    let mut out = glb[..20].to_vec();
    out[8..12].copy_from_slice(&((20 + words.len() + rest.len()) as u32).to_le_bytes());
    out[12..16].copy_from_slice(&(words.len() as u32).to_le_bytes());
    out.extend_from_slice(words.as_bytes());
    out.extend_from_slice(rest);
    out
}

// ---- What each party is given ----

/// The homeowner: the proposal itself (`owner::proposal`), row for row, word for word as the printed page and the PDF
/// say it (contract 469H). The list to verify is the builder's and is not here.
fn owner(job: &mut Job, day: &str, good_until: Option<&str>, set: &mut Set) -> Result<(), String> {
    let mut proposal = crate::owner::proposal(job, day);
    if let Some(date) = good_until {
        proposal.good_until(date)?;
    }
    set.open("", "price");
    for row in proposal.rows() {
        match row {
            // The page's head carries these.
            Row::Title(_) | Row::From(_) | Row::Day(_) => {}
            Row::Price(figure) => {
                let sure = if proposal.assumed { Status::Assumed } else { Status::Known };
                set.row("price", "big", &Cells { what: "Price".into(), figure, sure: proposal.price.map(|_| sure), unmarked: true, ..Cells::default() });
            }
            Row::NotFirm(said) => set.firm(said),
            Row::Short(said) => set.short(&said),
            Row::Heading(title) => {
                set.close();
                set.open(title, "price");
            }
            Row::Amount(what, figure, at) => set.row("part", "", &Cells { what, figure, at: at.into_iter().collect(), ..Cells::default() }),
            Row::Bought(what, said, assumed) => set.row("buying", "buying", &Cells { what, size: said, sure: Some(if assumed { Status::Assumed } else { Status::Known }), ..Cells::default() }),
            Row::Total(what, figure) => set.row("part", "total", &Cells { what: what.into(), figure, ..Cells::default() }),
            Row::Line(said) => set.note(&said),
            Row::GoodUntil(said) => {
                set.close();
                set.open("", "price");
                set.note(&said);
            }
        }
    }
    set.close();
    set.listed("price", 1);
    Ok(())
}

/// The architect: what was drawn, level by level, each thing with how sure it is, and the list to verify.
fn architect(job: &mut Job, set: &mut Set) {
    drawn(job, set);
    let none = if set.lists.iter().any(|l| l.1 > 0) { "Nothing: everything that can be measured has been." } else { "Nothing yet." };
    to_verify_by_place(job, set, none);
}

/// The yard: the rows of its sheet.
fn supplier(job: &mut Job, set: &mut Set) -> Result<(), String> {
    let laid = laid_out_by_size(job, Lens::Supplier, None, None, false)?;
    let sheet = Read::of(&laid.sheets[0]);
    set.open("To quote", "quote");
    set.count(sheet.rows.iter().map(|r| sheet.sure(r)));
    set.none_yet(sheet.rows.len());
    // The size a row is of stands in its name (contract 469Y); on the sheet, which is read back by the name, it leads the Note.
    for (r, size) in sheet.rows.iter().zip(&laid.sizes) {
        let what = [Some(sheet.said(r, "What to quote")), size.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
        let cells = Cells { what, figure: sheet.quantity(r, "Quantity", "Unit"), sure: sheet.sure(r), note: quoted(&sheet.said(r, "Note"), sheet.said(r, "Quantity") != "no quantity"), ..Cells::default() };
        set.row("quote", "", &cells);
    }
    sheet.under(set);
    set.close();
    set.listed("materials to quote", sheet.rows.len());
    Ok(())
}

/// What a sub's page is cut to (contract 499P): a division, a system of the job, and one of the two trades that share division 15.
struct Cut {
    division: Option<Division>,
    system: Option<String>,
    trade: Option<&'static str>,
}

pub(crate) const PLUMBING: &str = "Plumbing";
pub(crate) const HVAC: &str = "HVAC";

/// The trade a name typed is, in any capitals.
pub(crate) fn a_trade(name: &str) -> Option<&'static str> {
    [PLUMBING, HVAC].into_iter().find(|t| t.eq_ignore_ascii_case(name.trim()))
}

/// Whether a thing is one of a trade's, plumbing's or HVAC's, within division 15.
pub(crate) fn is_of_trade(job: &mut Job, path: &str, trade: &str) -> bool {
    trade_in(job, path, "15", "") == Some(trade)
}

impl Cut {
    /// A name is a system's first, as the bid request takes it; then a trade's, in any capitals, whose division is 15.
    fn of(job: &mut Job, division: Option<Division>, system: Option<&str>) -> Result<Cut, String> {
        let mut q = job.world.query::<(&Node, &SystemInfo)>();
        let all: Vec<(String, String)> = q.iter(&job.world).map(|(n, _)| (n.path.clone(), n.name.clone())).collect();
        let Some(asked) = system else { return Ok(Cut { division, system: None, trade: None }) };
        if let Some((_, name)) = all.iter().find(|(p, n)| n == asked || p == asked) {
            return Ok(Cut { division, system: Some(name.clone()), trade: None });
        }
        match a_trade(asked) {
            Some(trade) if division.is_none_or(|d| d == Division::Mechanical) => Ok(Cut { division: Some(Division::Mechanical), system: None, trade: Some(trade) }),
            Some(trade) => Err(format!("{trade} is division 15, Mechanical: leave --division off, or give 15")),
            None if all.is_empty() => Err(format!("no system called {asked:?}: this job has no systems; Plumbing and HVAC are taken too")),
            None => Err(format!("no system called {asked:?}: this job has {}; Plumbing and HVAC are taken too", all.iter().map(|(_, n)| format!("{n:?}")).collect::<Vec<_>>().join(", "))),
        }
    }

    /// Whether the page is division 15's in two parts.
    fn two_parts(&self) -> bool {
        self.division == Some(Division::Mechanical) && self.system.is_none() && self.trade.is_none()
    }

    /// The things of the trade the page is for; none where a division or a system says it all. Nothing electrical is on division 15's.
    fn things(&self, job: &mut Job, on: &[String]) -> Option<Trade> {
        if self.trade.is_none() && !self.two_parts() {
            return None;
        }
        let of = on.iter().filter(|p| match self.trade {
            Some(trade) => is_of_trade(job, p, trade),
            None => discipline_of(job, p) != Some(Discipline::Electrical),
        });
        Some(Trade { of: of.cloned().collect(), others: if self.trade.is_none() { "electrical" } else { "other" }, named: self.trade })
    }
}

/// The subcontractor: the rows of the bid request, under each division and each kind of work.
fn subcontractor(job: &mut Job, cut: &Cut, set: &mut Set) -> Result<(), String> {
    let division = cut.division;
    let est = view::estimate(job);
    let mut on: Vec<String> = est.lines.iter().map(|l| l.path.clone()).collect();
    on.dedup();
    let of_trade = cut.things(job, &on);
    let laid = laid_out_cut(job, Lens::Subcontractor, division.map(|d| d.number().to_string()).as_deref(), cut.system.as_deref(), false, of_trade.as_ref())?;
    // A Ref has the thing's number (call 464 part D); the house on the page finds it by its place in the job.
    let names = Names::of(job);
    let sheet = Read::of(&laid.sheets[0]);
    set.open("Scope", "scope");
    set.count_and_verify(sheet.rows.iter().map(|r| sheet.sure(r)), sheet.rows.iter().filter(|r| crate::export::carries_to_verify(&sheet.said(r, "Note"))).count());
    set.none_yet(sheet.rows.len());
    // One division's page opens on that division's work: the viewer is told which things its rows are on.
    if division.is_some() || cut.system.is_some() {
        set.work = sheet.rows.iter().filter_map(|r| read_ref(&sheet.said(r, "Ref")).map(|(on, _)| names.path(&on))).collect();
    }
    // Plumbing stands apart from HVAC, and rough carpentry from finish; a run's rows are together by its size and its level
    // (contract 469Y). A row names its thing with its level (call 482 point 6).
    let on = |r: &[Out]| read_ref(&sheet.said(r, "Ref")).map(|(on, _)| names.path(&on)).unwrap_or_default();
    let trades: HashMap<String, Option<&str>> = sheet.rows.iter().map(|r| (sheet.said(r, "Ref"), trade_in(job, &on(r), &sheet.said(r, "Division"), &sheet.said(r, "Scope")))).collect();
    let mut by_division = grouped(&sheet.rows, |r| match (sheet.said(r, "Division"), trades.get(&sheet.said(r, "Ref")).copied().flatten()) {
        (division, Some(trade)) => format!("{division}: {trade}"),
        (division, None) => division,
    });
    // Division 15 is two subs' work: the one with more of the job's dollars stands first (contract 499P).
    if cut.two_parts() {
        let dollars = |rows: &[&Vec<Out>]| {
            let of: HashSet<(String, String)> = rows.iter().map(|r| (on(r), sheet.said(r, "Scope"))).collect();
            est.lines.iter().filter(|l| of.contains(&(l.path.clone(), l.description.clone()))).filter_map(|l| l.amount.value).sum::<f64>()
        };
        by_division.sort_by(|a, b| dollars(&b.1).total_cmp(&dollars(&a.1)));
    }
    let run = |r: &[Out]| {
        let size = sheet.said(r, "Size");
        (!size.is_empty() && sheet.said(r, "Unit") == "LF").then(|| (sheet.said(r, "Scope"), size, sheet.said(r, "Level")))
    };
    for (title, rows) in &by_division {
        if by_division.len() > 1 {
            set.heading(if title.is_empty() { "No division" } else { title });
        }
        // A scope's sizes stand together, and a size's levels.
        let first = |of: &dyn Fn(&[Out]) -> bool| rows.iter().position(|r| of(r)).unwrap_or(rows.len());
        let mut rows = rows.clone();
        rows.sort_by_cached_key(|r| {
            let (scope, size) = (sheet.said(r, "Scope"), run(r).map(|k| k.1));
            (first(&|q| sheet.said(q, "Scope") == scope), first(&|q| sheet.said(q, "Scope") == scope && run(q).map(|k| k.1) == size))
        });
        for (title, rows) in grouped(&rows, |r| run(r).map_or_else(|| sheet.said(r, "Scope"), |(scope, size, level)| [scope, size, level].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "))) {
            // The feet of a size on a level, as the sheet's own sums under its rows have them.
            let feet = run(rows[0]).and_then(|(scope, size, level)| laid.feet.iter().find(|f| f.scope == scope && f.size == size)?.levels.iter().find(|l| l.0 == level).map(|l| l.1));
            let many = [Some(view::so_many(rows.len(), "place")), feet.map(|x| format!("{} LF", by_size::feet(x)))].into_iter().flatten().collect::<Vec<_>>().join(", ");
            set.fold(&title, &many, sheet.rows.len() <= 12, rows.iter().map(|r| sheet.sure(r)));
            for r in rows {
                let reference = sheet.said(r, "Ref");
                let work = sheet.said(r, "Work");
                let cells = Cells {
                    what: sheet.said(r, "Scope"),
                    place: match (sheet.said(r, "Where"), sheet.said(r, "Level")) {
                        (place, level) if place.ends_with(&level) => place,
                        (place, level) => format!("{place}, {level}"),
                    },
                    figure: sheet.to_the_hundredth(r),
                    // A run's size is over it, on the fold; a fitting's or a device's is on its row.
                    size: if run(r).is_none() { sheet.said(r, "Size") } else { String::new() },
                    sure: sheet.sure(r),
                    note: quoted(&sheet.said(r, "Note"), false),
                    also: [if work == "new work" { String::new() } else { work }, system_on_a_row(sheet.said(r, "System"))].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
                    at: read_ref(&reference).map(|(on, _)| vec![names.path(&on)]).unwrap_or_default(),
                    reference,
                    ..Cells::default()
                };
                set.row("scope", "placed", &cells);
            }
            set.unfold();
        }
    }
    sheet.under(set);
    set.close();
    set.listed("lines of scope", sheet.rows.len());
    Ok(())
}

/// A row that says only "Unknown" of its system would be read as the row's own mark.
fn system_on_a_row(said: String) -> String {
    if said == "Unknown" { "system unknown".to_string() } else { said }
}

/// The PM: the budget, what is to verify by the dollars riding on it, and every line, as on the three sheets of his workbook.
fn pm(job: &mut Job, set: &mut Set) -> Result<(), String> {
    let sheets = lens_out_for(job, Lens::Pm, None, None)?;
    let named = |name: &str| sheets.iter().find(|s| s.name == name).ok_or_else(|| format!("the PM's workbook has no sheet {name}"));
    let est = view::estimate(job);
    let empty = est.lines.is_empty() && !view::elements(job).iter().any(|e| building(e.kind));
    // The awarded bids, in the price or beside it, stand open under the budget and not in its fold (call 538).
    let awards: Vec<String> = est.awards.iter().map(view::Award::said).collect();
    if empty {
        set.open("Budget", "budget");
        set.note("Nothing yet.");
        set.close();
    } else {
        budget(named("Budget")?, &awards, set);
    }
    set.open("", "budget");
    for said in &awards {
        set.note(said);
    }
    set.note("Overhead, profit and the price are not on this page.");
    set.close();

    let list = vif::vif(job);
    set.open("To verify in the field", "verify");
    if list.questions.is_empty() {
        set.note(if empty { "Nothing yet." } else { "Nothing to verify." });
    }
    const FIRST: usize = 8;
    let of = |q: &Question| Cells { figure: q.dollars.map(view::money).unwrap_or_else(|| "no dollars".into()), ..asked(q) };
    for q in list.questions.iter().take(FIRST) {
        set.row("verify", "", &of(q));
    }
    if list.questions.len() > FIRST {
        set.fold(&format!("{} more", list.questions.len() - FIRST), "", false, std::iter::empty());
        for q in list.questions.iter().skip(FIRST) {
            set.row("verify", "", &of(q));
        }
        set.unfold();
    }
    if let Some(why) = &list.clashes_not_tested {
        set.note(&format!("Clashes were not looked for: {why}"));
    }
    set.close();
    set.listed("things to verify", list.questions.len());
    findings(&list, set, of);
    if let Some(said) = list.findings_said(false) {
        set.open("", "verify");
        set.note(&said);
        set.close();
    }

    taken_from_copies(job, set);

    // Every line, folded under its division: the sheet's own rows, each with the thing it is on (the sheet is written from
    // the estimate's lines in their order, a row a line).
    let sheet = Read::of(named("Lines")?);
    let est = view::estimate(job);
    let on: Vec<String> = est.lines.iter().map(|l| l.path.clone()).chain(est.allowance_on.iter().map(|(path, _, _)| path.clone())).collect();
    if on.len() != sheet.rows.len() {
        return Err(format!("the PM's sheet has {} lines and the estimate {}", sheet.rows.len(), on.len()));
    }
    let rows: Vec<(&Vec<Out>, &String)> = sheet.rows.iter().copied().zip(&on).collect();
    set.open("Every line", "line");
    set.none_yet(rows.len());
    // In the order of the divisions, 1 to 16, and what is in none of them last.
    let mut by_division = grouped(&rows, |(r, _)| sheet.said(r, "Division"));
    by_division.sort_by_key(|(title, _)| title.split(' ').next().and_then(|n| n.parse::<u8>().ok()).unwrap_or(u8::MAX));
    for (title, rows) in by_division {
        set.fold(if title.is_empty() { "No division" } else { &title }, &view::so_many(rows.len(), "line"), false, rows.iter().map(|(r, _)| sheet.sure(r)));
        for (r, path) in rows {
            let work = sheet.said(r, "Work");
            let cells = Cells {
                what: sheet.said(r, "Line"),
                place: sheet.said(r, "Element"),
                figure: sheet.dollars(r, "Amount"),
                hours: sheet.hours(r, "Hours"),
                sure: sheet.sure(r),
                note: sheet.said(r, "Note"),
                also: [sheet.said(r, "Cost type"), sheet.said(r, "Code"), if sheet.hours(r, "Hours").is_empty() { sheet.quantity(r, "Quantity", "Unit") } else { String::new() }, if work == "new work" { String::new() } else { work }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "),
                at: vec![path.clone()],
                ..Cells::default()
            };
            set.row("line", "", &cells);
        }
        set.unfold();
    }
    set.close();
    set.listed("lines", sheet.rows.len());
    Ok(())
}

/// What was taken into the job from its copies, the newest first, each take folded (contract 544T point 9). A job that took nothing has no such head.
fn taken_from_copies(job: &Job, set: &mut Set) {
    let all = crate::copyback::taken(job);
    if all.is_empty() {
        return;
    }
    set.open("Taken from copies", "taken");
    for t in all.iter().rev() {
        set.fold(&t.said(), &view::so_many(t.rows.len(), "change"), false, std::iter::empty());
        for r in &t.rows {
            let was = r.was_said();
            set.row("taken", "", &Cells { what: r.named(), also: r.now_said(), note: if was.is_empty() { was } else { format!("was {was}") }, ..Cells::default() });
        }
        set.unfold();
    }
    set.close();
}

/// The Budget sheet as it stands: a row for each cost type and the job cost, then one for each division with work in it.
fn budget(sheet: &OutSheet, said_open: &[String], set: &mut Set) {
    set.open("Budget", "budget");
    let mut rows = 0;
    // What has nothing in it: the kinds of cost, said under them, and then the divisions, under theirs.
    let (mut empty, mut seen) = (Vec::new(), false);
    let nothing_in = |set: &mut Set, empty: &mut Vec<String>, one: &str, many: &str| {
        if !empty.is_empty() {
            set.note(&format!("Nothing in {}: {}.", if empty.len() == 1 { one } else { many }, empty.join(", ")));
            empty.clear();
        }
    };
    // What the builder has yet to enter, and why a figure is as sure as it is: under one shut fold with its count.
    let mut held: Vec<String> = Vec::new();
    for r in &sheet.rows[sheet.head + 1..] {
        let cell = |i: usize| r.get(i).map(Out::said).unwrap_or_default();
        match r.as_slice() {
            [] => continue,
            // The one heading inside the sheet: from here the same money is read by division.
            [Out::Text(a), Out::Text(b), ..] if a == "Division" && b == "Amount" => {
                nothing_in(set, &mut empty, "this cost type", "these cost types");
                set.close();
                set.open("Budget by division", "budget");
                seen = true;
            }
            // A sentence under the figures.
            [Out::Text(said)] if said_open.contains(said) => {}
            [Out::Text(said)] => held.push(said.clone()),
            [_, Out::Text(none), ..] if none == "none" => empty.push(cell(0)),
            _ => {
                let sure = cell(4);
                let (status, more) = status_said(&sure);
                let cells = Cells {
                    what: cell(0),
                    figure: match r.get(1) {
                        Some(Out::Dollars(x)) => view::money(*x),
                        other => other.map(Out::said).unwrap_or_default(),
                    },
                    hours: match r.get(2) {
                        Some(Out::Number(x)) => shown(*x, crate::components::HOURS),
                        _ => String::new(),
                    },
                    sure: status,
                    ..Cells::default()
                };
                if !more.is_empty() {
                    held.push(format!("{}: {more}", cells.what));
                }
                set.row("budget", if cells.what == "Job cost" { "total" } else { "" }, &cells);
                rows += 1;
            }
        }
    }
    let (one, many) = if seen { ("this division", "these divisions") } else { ("this cost type", "these cost types") };
    nothing_in(set, &mut empty, one, many);
    if !held.is_empty() {
        set.fold("Notes on the budget", &held.len().to_string(), false, std::iter::empty());
        for said in &held {
            set.note(said);
        }
        set.unfold();
    }
    set.close();
    set.listed("rows of budget", rows);
}

/// A run's type as its trade writes it: `6" round duct`. None where a path is no run's type.
fn run_type(job: &mut Job, path: &str) -> Option<String> {
    let e = job.find(path)?;
    let (name, of) = (job.world.get::<Node>(e)?.name.clone(), job.world.get::<crate::SegmentType>(e)?);
    of.category.is_segment().then(|| trade_words::run(of.category, Some((&name, of)), &[]).drawn)
}

/// What is to verify in the field, by place, with no dollars: for a party who is not shown the builder's costs.
fn to_verify_by_place(job: &mut Job, set: &mut Set, none: &str) {
    let list = vif::vif(job);
    set.open("Still to verify on site", "verify");
    if list.questions.is_empty() {
        set.note(none);
    }
    let few = list.questions.len() <= 8;
    let all: Vec<&Question> = list.questions.iter().collect();
    for (place, questions) in grouped(&all, |q| q.where_said()) {
        set.fold(if place.is_empty() { "The job" } else { &place }, &questions.len().to_string(), few, std::iter::empty());
        for q in questions {
            let mut cells = asked(q);
            // A run's type is said as its runs are over it, by its size and not by "in round" (contract 499P).
            if let Some(said) = run_type(job, &q.path).filter(|_| q.clash.is_none()) {
                cells.what = said;
            }
            set.row("verify", "in-place", &cells);
        }
        set.unfold();
    }
    if let Some(why) = &list.clashes_not_tested {
        set.note(&format!("Clashes were not looked for: {why}"));
    }
    set.close();
    set.listed("things to verify", list.questions.len());
    findings(&list, set, asked);
}

/// The clashes that are findings, under their own heading, as the verify sheet has them (call 462): nothing to measure,
/// and one of the two has to move. None, and nothing is headed.
fn findings(list: &vif::Vif, set: &mut Set, row: impl Fn(&Question) -> Cells) {
    if list.findings.is_empty() {
        return;
    }
    set.open("Findings", "verify");
    for q in &list.findings {
        // Marked apart: a finding is not one of the things to verify, which the bid request counts.
        set.row("verify", "finding", &row(q));
    }
    set.close();
    set.listed("findings", list.findings.len());
}

/// A question as every list says it, less its dollars.
fn asked(q: &Question) -> Cells {
    let at = std::iter::once(q.path.clone()).chain(q.clash.as_ref().map(|c| c.other.clone())).collect();
    // Where it is, whole, as the sheet written out says it (call 566); the rows are folded under the level and the room.
    Cells { what: q.what(), place: q.where_whole(), note: q.to_do(), at, ..Cells::default() }
}

/// Which of a kind's sizes are said, after the name of its type: each with the word it is said under (none for what a
/// placed thing is) and the figure of the job it is. A wall read at its outside face (`outside`, call 505) has that face's length.
fn sizes_of(kind: Kind, outside: bool) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Wall if outside => &[("outside length", "outside length"), ("height", "height")],
        Kind::Wall => &[("length", "plan length"), ("height", "height")],
        Kind::Footing => &[("length", "plan length"), ("depth", "depth")],
        // A door's hand and how it opens are said after its size, bare, as they were before sizes took words (call 485).
        Kind::Door => &[("width", "width"), ("height", "height"), ("sill", "sill"), ("head", HEAD), ("", crate::building::hand::HAND), ("", crate::building::hand::OPENS)],
        Kind::Window | Kind::Opening => &[("width", "width"), ("height", "height"), ("sill", "sill"), ("head", HEAD)],
        Kind::Floor => &[("area", "plan area")],
        Kind::Room => &[("area", "floor area")],
        Kind::Roof => &[("area", "surface area")],
        Kind::RoofPlane => &[("area", "surface area"), ("pitch", "pitch")],
        Kind::Beam => &[("length", "length")],
        Kind::Post => &[("height", "height")],
        k if k.is_placed() => &[("", "what it is")],
        _ => &[("length", "true length")],
    }
}

/// The height of an opening's head above its level: its sill and its height, added here for the drawing's reading alone.
const HEAD: &str = "head";

/// A thing's size as the list says it: its mark, then what it is, then its sizes, each under its word. A run is as its trade writes it
/// (`of`), a type by its name. One that is not known is said so under its word.
fn size_said(kind: Kind, outside: bool, rows: &[view::Row], mark: Option<&String>, of: Option<&str>) -> String {
    let row = |label: &str| rows.iter().filter(|r| view::words(&r.label) == label).max_by_key(|r| r.number.is_some());
    let said = |label: &str| row(label).map(sized).unwrap_or_default();
    let its = |label: &str| row(label).and_then(in_feet);
    let what = if kind.is_segment() || kind.is_placed() {
        of.map(trade_words::feet_and_inches)
    } else {
        let name = row("type").filter(|r| r.text != "unknown").map(|r| trade_words::feet_and_inches(r.text.rsplit_once(" (").map_or(r.text.as_str(), |t| t.0)));
        // A type named for nothing but its size says it once: the width and the height follow.
        name.filter(|n| !kind.is_opening() || !n.eq_ignore_ascii_case(&format!("{} {} x {}", kind.said(), said("width"), said("height"))))
    };
    let sizes = sizes_of(kind, outside).iter().filter(|_| !kind.is_placed()).filter_map(|(word, label)| {
        if *label == HEAD {
            let head = its("sill").zip(its("height")).map(|(sill, height)| trade_words::on_a_drawing(sill + height));
            return Some(format!("{word} {}", head.unwrap_or_else(|| "unknown".into())));
        }
        let r = row(label)?;
        let figure = if *word == "pitch" { r.text.clone() } else { sized(r) };
        match (word.is_empty(), figure.is_empty()) {
            (true, _) => (r.text != "unknown").then_some(figure),
            (false, false) => Some(format!("{word} {figure}")),
            (false, true) => None,
        }
    });
    mark.cloned().into_iter().chain(what).chain(sizes).collect::<Vec<_>>().join(", ")
}

/// The mark each window and each door has on this page (contract 499P): W1, W2 and D1, D2, the letter a door and window schedule uses, one
/// for each opening, level by level and wall by wall as they were drawn, and along each wall from its first end. An opening with
/// nothing in it has none. The page gives them; the job holds none.
pub fn marks(job: &mut Job, elements: &[view::ElementRows]) -> HashMap<String, (usize, String)> {
    let mut walls: Vec<(String, Vec<(f64, String, Kind)>)> = Vec::new();
    for e in elements.iter().filter(|e| matches!(e.kind, Kind::Door | Kind::Window)) {
        let Some(at) = job.find(&e.path) else { continue };
        let on = job.world.get::<Node>(at).and_then(|n| n.parent.clone()).unwrap_or_default();
        let along = job.world.get::<crate::Opening>(at).and_then(|o| o.offset.feet()).unwrap_or(f64::MAX);
        match walls.iter_mut().find(|w| w.0 == on) {
            Some(w) => w.1.push((along, e.path.clone(), e.kind)),
            None => walls.push((on, vec![(along, e.path.clone(), e.kind)])),
        }
    }
    let (mut windows, mut doors, mut out) = (0, 0, HashMap::new());
    for (_, mut on) in walls {
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, path, kind) in on {
            let (letter, n) = if kind == Kind::Window { ("W", &mut windows) } else { ("D", &mut doors) };
            *n += 1;
            out.insert(path, (*n, format!("{letter}{n}")));
        }
    }
    out
}

/// How the part of a request's Note that says what is still to verify opens.
const TO_VERIFY_ON_SITE: &str = "to verify on site: ";

/// What of a note of the yard's or a sub's sheet is for them (call 482 point 6): the waste it holds, work that is not new,
/// what a whole number was rounded from and a floor on its last outline. Why a quantity is Assumed and what the builder has yet to enter are the
/// builder's; lines a row's quantity leaves out are still counted, so that it is not read as whole.
fn quoted(note: &str, has_quantity: bool) -> String {
    // What is still to verify on a sub's row is for them (482E writes it in the Note, last): kept whole, semicolons and all.
    let (note, to_verify) = match note.find(TO_VERIFY_ON_SITE) {
        Some(at) => (note[..at].trim_end_matches("; "), Some(&note[at..])),
        None => (note, None),
    };
    let said = note.split("; ").filter_map(|p| {
        if let Some((n, _)) = p.split_once(" of its lines ") {
            return has_quantity.then(|| format!("{n} {} not in this quantity", if n == "1" { "line" } else { "lines" }));
        }
        (p == crate::export::request::VERIFY || p == crate::export::request::NO_PRICE || crate::joints::is_of_the_joints(p) || p.ends_with(" AFF") || p.starts_with("includes ") || p.starts_with("all of it on ") || p.ends_with(" worked out") || by_size::is_of_the_size(p) || p.contains(crate::building::LAST_OUTLINE)).then(|| p.to_string())
    });
    said.chain(to_verify.map(str::to_string)).collect::<Vec<_>>().join("; ")
}

/// Which trade a thing is of: its system's; with no system, what it is drawn as.
pub(crate) fn discipline_of(job: &mut Job, path: &str) -> Option<Discipline> {
    let e = job.find(path)?;
    let (kind, name) = (*job.world.get::<Kind>(e)?, job.world.get::<Node>(e)?.name.clone());
    let system = job.world.get::<crate::building::InSystem>(e).and_then(|s| s.0.value.clone());
    match system.and_then(|s| job.find(&s)).and_then(|s| job.world.get::<SystemInfo>(s)).map_or(kind.discipline(), |s| s.discipline) {
        d @ (Discipline::Plumbing | Discipline::Mechanical | Discipline::Electrical) => Some(d),
        // On no system: by what it is drawn as, which its name says.
        _ => match forms::form_of(&name)? {
            forms::Form::Wc | forms::Form::Washbasin | forms::Form::Bathtub | forms::Form::Sink | forms::Form::Tank => Some(Discipline::Plumbing),
            forms::Form::OutdoorUnit | forms::Form::AirHandler => Some(Discipline::Mechanical),
            forms::Form::Panelboard | forms::Form::Receptacle | forms::Form::Switch | forms::Form::CeilingLight | forms::Form::RecessedLight => Some(Discipline::Electrical),
            _ => None,
        },
    }
}

/// The trade within a division that two subs share: plumbing or HVAC, rough or finish carpentry; None where the job does not tell.
fn trade_in(job: &mut Job, path: &str, division: &str, scope: &str) -> Option<&'static str> {
    match division.split(' ').next()? {
        // A fitting on no system may be a duct's or a pipe's.
        "15" if job.find(path).is_some_and(|e| job.world.get::<Kind>(e) == Some(&Kind::Fitting) && job.world.get::<crate::building::InSystem>(e).is_none()) => None,
        "15" => match discipline_of(job, path)? {
            Discipline::Plumbing => Some(PLUMBING),
            Discipline::Mechanical => Some(HVAC),
            _ => None,
        },
        "6" => {
            const FINISH: [&str; 16] = ["trim", "base", "baseboard", "casing", "cabinet", "countertop", "shelving", "shelf", "mantel", "handrail", "wainscot", "crown", "molding", "millwork", "paneling", "finish"];
            const ROUGH: [&str; 20] = ["frame", "framing", "stud", "plate", "header", "sill", "joist", "rafter", "sheathe", "sheathing", "subfloor", "underlayment", "rough", "truss", "beam", "post", "blocking", "hanger", "plywood", "deck"];
            let words: Vec<String> = scope.to_lowercase().split(|c: char| !c.is_alphabetic()).map(|w| w.trim_end_matches('s').to_string()).collect();
            let any = |of: &[&str]| words.iter().any(|w| of.iter().any(|o| o.trim_end_matches('s') == w));
            if any(&FINISH) { Some("Finish carpentry") } else if any(&ROUGH) { Some("Rough carpentry") } else { None }
        }
        _ => None,
    }
}

/// The division the work on a thing of the pipes, the ducts or the wiring is in.
pub(crate) fn division_of(job: &mut Job, path: &str) -> Option<Division> {
    match discipline_of(job, path)? {
        Discipline::Plumbing | Discipline::Mechanical => Some(Division::Mechanical),
        Discipline::Electrical => Some(Division::Electrical),
        _ => None,
    }
}

/// The things of a sub's trade that are drawn and have nothing priced on them, by path (call 482 point 7): a row each of its request and
/// of its page (contracts 533E and 538F). With no division, no system and no trade, those of the pipes, the ducts and the wiring, and
/// any on a system.
pub(crate) fn drawn_no_price(job: &mut Job, division: Option<Division>, system: Option<&str>, trade: Option<&str>) -> Vec<String> {
    if division.is_some_and(|d| !matches!(d, Division::Mechanical | Division::Electrical)) {
        return Vec::new();
    }
    let bare: Vec<String> = view::not_priced_things(job).into_iter().filter_map(|(e, _)| job.world.get::<Node>(e).map(|n| n.path.clone())).collect();
    if bare.is_empty() {
        return bare;
    }
    let systems = Systems::of(job);
    let its = |job: &mut Job, p: &str| {
        let of = division_of(job, p);
        match (system, trade, division) {
            (Some(s), _, asked) => systems.on(p, s) && asked.is_none_or(|d| of == Some(d)),
            (_, Some(trade), _) => is_of_trade(job, p, trade),
            (_, _, Some(asked)) => of == Some(asked),
            _ => of.is_some() || !systems.all_on(p).is_empty(),
        }
    };
    bare.into_iter().filter(|p| its(job, p)).collect()
}

/// Everything drawn, by level and by kind: its size and how sure it is.
fn drawn(job: &mut Job, set: &mut Set) {
    let elements = view::elements(job);
    let marks = marks(job, &elements);
    let at = by_size::Places::of(job);
    let sure_of = things_sure(job, &elements);
    let storeys = crate::building::storeys_of(job);
    let names: HashMap<&str, &str> = elements.iter().map(|e| (e.path.as_str(), e.name.as_str())).collect();
    struct Thing<'a> {
        level: String,
        kind: Kind,
        cells: Cells,
        name: &'a str,
    }
    let mut things = Vec::new();
    for e in elements.iter().filter(|e| building(e.kind)) {
        if job.find(&e.path).is_some_and(|at| job.world.get::<Item>(at).is_some()) {
            continue;
        }
        let sure = sure_of.get(&e.path).copied().unwrap_or(Status::Unknown);
        let mark = marks.get(&e.path).map(|m| &m.1);
        let outside = job.find(&e.path).and_then(|at| crate::building::wall_read(&job.world, at)).is_some_and(|r| r.outside);
        let size = size_said(e.kind, outside, &e.rows, mark, at.drawn(&e.path));
        let level = storeys.get(&e.path).and_then(|s| names.get(s.as_str())).map(|s| s.to_string()).unwrap_or_else(|| "roof".to_string());
        things.push(Thing { level, kind: e.kind, name: &e.name, cells: Cells { what: e.name.clone(), size, sure: Some(sure), at: vec![e.path.clone()], ..Cells::default() } });
    }
    set.open("What was drawn", "drawn");
    set.count(things.iter().map(|t| t.cells.sure));
    if things.is_empty() {
        set.note("Nothing yet.");
    }
    if !things.is_empty() {
        set.note("Lengths and heights to the nearest 1/4 in, areas to a tenth of a SF. A sill and a head are above their level.");
    }
    // Each level says how high its floor is.
    let mut q = job.world.query::<(&Node, &Level)>();
    let floors: HashMap<String, String> = q.iter(&job.world).map(|(n, l)| (n.name.clone(), l.elevation.feet().map_or("unknown".into(), trade_words::on_a_drawing))).collect();
    let all: Vec<&Thing> = things.iter().collect();
    for (level, on) in grouped(&all, |t| t.level.clone()) {
        set.heading(&floors.get(&level).map_or(level.clone(), |up| format!("{level}, elevation {up}")));
        for (_, mut of) in grouped(&on, |t| t.kind.said().to_string()) {
            // Windows and doors in the order of their marks.
            of.sort_by_key(|t| t.cells.at.first().and_then(|p| marks.get(p)).map_or(0, |m| m.0));
            let said = of[0].kind.plural();
            set.fold(&capital(&said), &of.len().to_string(), things.len() <= 12, of.iter().map(|t| t.cells.sure));
            for t in of {
                debug_assert_eq!(t.name, t.cells.what);
                set.row("drawn", "", &t.cells);
            }
            set.unfold();
        }
    }
    set.close();
    set.listed("things drawn", things.len());
}

/// A size as it is listed on a drawing: feet and inches to the quarter inch, an area to a tenth of a SF, anything else as it is held.
fn sized(r: &view::Row) -> String {
    match (in_feet(r), r.number) {
        (Some(feet), _) => trade_words::on_a_drawing(feet),
        (None, Some(x)) if r.unit == "SF" => shown((x * 10.0).round() / 10.0, "SF"),
        (None, Some(x)) => shown(x, &r.unit),
        (None, None) => r.text.clone(),
    }
}

/// A row that is a length, in feet.
fn in_feet(r: &view::Row) -> Option<f64> {
    match r.number {
        Some(x) => matches!(r.unit.as_str(), "LF" | "ft").then_some(x),
        None => crate::units::parse_length(&r.text).ok().and_then(|(l, unit)| Val { value: Some(l), unit: unit.to_string(), status: r.status, source: String::new() }.feet()),
    }
}

fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// A thing built, as a list has it: what is set up about the job is not.
fn building(k: Kind) -> bool {
    !matches!(k, Kind::Job | Kind::Storey | Kind::System | Kind::Type | Kind::Condition | Kind::Material | Kind::Drawing | Kind::Prior | Kind::Bid | Kind::RoomLine)
}

/// The things of the job, and which of them the 3D file has something of.
struct Drawn {
    things: HashSet<String>,
    shaped: HashSet<String>,
}

impl Drawn {
    fn of(job: &mut Job) -> Result<Drawn, String> {
        let things = view::elements(job).iter().filter(|e| building(e.kind)).map(|e| e.path.clone()).collect();
        // The 3D file is written from these solids, part for part; a roof stands there by its planes.
        let shaped = crate::solids::solids(job)?.parts.into_iter().flat_map(|p| std::iter::once(p.path).chain(p.roof)).collect();
        Ok(Drawn { things, shaped })
    }
}

// ---- The switches ----

/// The switches, in the order they are listed, each with whether it is on when the page opens. A room is a space and not a
/// thing built: it is drawn when it is asked for.
const TRADES: [(&str, bool); 12] = [
    ("Roof", true),
    ("Walls", true),
    ("Doors and windows", true),
    ("Floors", true),
    ("Framing", true),
    ("Foundation", true),
    ("Plumbing", true),
    ("HVAC", true),
    ("Electrical", true),
    ("Cabinets and furnishings", true),
    ("Equipment", true),
    ("Rooms", false),
];

/// Which switch a thing is under: the trade of the system it is on, else what it is. A wall on a level below the ground is
/// the foundation's, as in the window's Show.
fn trade(kind: Kind, placed: Option<&Placement>, below: bool) -> &'static str {
    match (kind, placed.map(|p| p.discipline)) {
        (Kind::RoofPlane, _) => "Roof",
        (Kind::Footing | Kind::PadFooting, _) => "Foundation",
        (Kind::Wall, _) => if below { "Foundation" } else { "Walls" },
        (Kind::Door | Kind::Window, _) => "Doors and windows",
        (Kind::Opening, _) => "Walls",
        (Kind::Floor, _) => "Floors",
        (Kind::Room, _) => "Rooms",
        (Kind::Beam | Kind::Post, _) => "Framing",
        (_, Some(Discipline::Plumbing)) => "Plumbing",
        (_, Some(Discipline::Mechanical)) => "HVAC",
        (_, Some(Discipline::Electrical)) => "Electrical",
        (Kind::Furnishing, _) => "Cabinets and furnishings",
        _ => "Equipment",
    }
}

/// What a run carries, as a key says it, and the colour it is drawn in. Cold water blue and hot water red, as coloured
/// plumbing drawings have them; waste green, as Revit's plumbing template has it; no source read gives a vent, refrigerant or
/// wiring a colour, so those are ours, and none is hot water's red (`demos/page.md`, 469P).
const CARRIED: [(&str, [u8; 3]); 8] = [
    ("Cold water", [25, 100, 216]),
    ("Hot water", [214, 40, 40]),
    ("Waste", [20, 125, 70]),
    ("Vent", [190, 150, 10]),
    ("Refrigerant", [0, 155, 165]),
    ("Wiring", [128, 64, 180]),
    ("Conduit", [85, 60, 120]),
    ("Other pipe", [125, 130, 135]),
];

/// Which of those a run or a fitting is: by what its system is classed as. None: it keeps the 3D file's own colour.
fn carries(kind: Kind, class: Option<&str>) -> Option<usize> {
    let name = match (kind, class) {
        (Kind::Cable, _) => "Wiring",
        (Kind::Conduit, _) => "Conduit",
        (Kind::Pipe | Kind::Fitting, Some("Domestic Cold Water")) => "Cold water",
        (Kind::Pipe | Kind::Fitting, Some("Domestic Hot Water")) => "Hot water",
        (Kind::Pipe | Kind::Fitting, Some("Sanitary")) => "Waste",
        (Kind::Pipe | Kind::Fitting, Some("Vent")) => "Vent",
        (Kind::Pipe | Kind::Fitting, Some("Refrigerant")) => "Refrigerant",
        (Kind::Fitting, Some("Power" | "Lighting")) => "Wiring",
        (Kind::Pipe, _) => "Other pipe",
        _ => return None,
    };
    CARRIED.iter().position(|c| c.0 == name)
}

/// The blocks of a placed thing that is drawn as something: its shape's own, from the model, set where the thing stands, in
/// the 3D file's axes (`(x, z, -y)`) and whole millimetres. Each is its middle, its size (along its width, up, front to
/// back), whether it is round, and what it is made of.
fn blocks(job: &mut Job, p: &Placement) -> Option<serde_json::Value> {
    let Shape::Box { at, size, angle } = p.shape else { return None };
    if !p.kind.is_placed() || p.kind == Kind::Fitting {
        return None;
    }
    let blocks = match p.form {
        Some(form) => forms::blocks(form, size),
        // A shape of the job's own, named by the thing's item.
        None => {
            let item = job.find(&p.path).and_then(|e| job.world.get::<crate::Placed>(e)).and_then(|c| c.item.clone())?;
            let said = job.find(&item).and_then(|e| job.world.get::<Item>(e)).and_then(|it| it.form.clone())?;
            job.shapes.iter().find(|s| s.name.eq_ignore_ascii_case(said.trim()))?.worked(size).ok()?
        }
    };
    const MM: f64 = 304.8;
    let whole = |x: f64| (x * MM).round() as i64;
    let (sin, cos) = angle.to_radians().sin_cos();
    let out: Vec<_> = blocks
        .iter()
        .map(|b| {
            let mid = |k: usize| (b.lo[k] + b.hi[k]) / 2.0;
            let (x, y, z) = (at[0] + cos * mid(0) - sin * mid(1), at[1] + sin * mid(0) + cos * mid(1), at[2] + mid(2));
            serde_json::json!([whole(x), whole(z), whole(-y), whole(b.hi[0] - b.lo[0]), whole(b.hi[2] - b.lo[2]), whole(b.hi[1] - b.lo[1]), u8::from(b.round), b.made.word()])
        })
        .collect();
    Some(serde_json::json!({ "a": (angle * 1000.0).round() as i64, "b": out }))
}

/// The centre line of a pipe, a cable or a conduit, its two ends in the 3D file's axes and whole millimetres: the viewer
/// draws a thin one no thinner than can be seen, about that line.
fn axis(p: &Placement) -> Option<[i64; 6]> {
    let Shape::Run { a, b, .. } = p.shape else { return None };
    matches!(p.kind, Kind::Pipe | Kind::Cable | Kind::Conduit).then(|| {
        let whole = |x: f64| (x * 304.8).round() as i64;
        [whole(a[0]), whole(a[2]), whole(-a[1]), whole(b[0]), whole(b[2]), whole(-b[1])]
    })
}

/// What the viewer is told beside the 3D file: the switches and which one each thing is under, what each run carries, the
/// shapes of the things that have one, and the things of the one division this copy is for.
fn trades(job: &mut Job, work: &[String]) -> serde_json::Value {
    let all = placements(job).0;
    let shapes: BTreeMap<String, serde_json::Value> = all.iter().filter_map(|p| blocks(job, p).map(|b| (p.path.clone(), b))).collect();
    let carried: BTreeMap<String, usize> = all
        .iter()
        .filter_map(|p| {
            let class = p.system.as_ref().and_then(|s| job.find(s)).and_then(|e| job.world.get::<SystemInfo>(e)).map(|s| s.classification.clone());
            carries(p.kind, class.as_deref()).map(|c| (p.path.clone(), c))
        })
        .collect();
    let runs: BTreeMap<String, [i64; 6]> = all.iter().filter_map(|p| axis(p).map(|a| (p.path.clone(), a))).collect();
    let placed: HashMap<String, Placement> = all.into_iter().map(|p| (p.path.clone(), p)).collect();
    let storeys = crate::building::storeys_of(job);
    let mut q = job.world.query::<(&Node, &Kind, Option<&Level>)>();
    let below: Vec<String> = q.iter(&job.world).filter(|(_, _, l)| l.and_then(|l| l.elevation.feet()).is_some_and(|e| e < -0.5)).map(|(n, _, _)| n.path.clone()).collect();
    let of: BTreeMap<String, usize> = q
        .iter(&job.world)
        .filter(|(_, k, _)| matches!(k, Kind::Wall | Kind::Footing | Kind::PadFooting | Kind::Door | Kind::Window | Kind::Floor | Kind::Room | Kind::RoofPlane) || k.is_segment() || k.is_placed() || k.is_framing())
        .map(|(n, k, _)| {
            let name = trade(*k, placed.get(&n.path), storeys.get(&n.path).is_some_and(|s| below.contains(s)));
            (n.path.clone(), TRADES.iter().position(|t| t.0 == name).unwrap_or(TRADES.len() - 2))
        })
        .collect();
    serde_json::json!({
        "trades": TRADES.iter().map(|(name, on)| serde_json::json!({ "name": name, "on": on })).collect::<Vec<_>>(),
        "of": of,
        "lines": CARRIED.iter().map(|(name, rgb)| serde_json::json!({ "name": name, "rgb": rgb })).collect::<Vec<_>>(),
        "carries": carried,
        "shapes": shapes,
        "runs": runs,
        "work": work,
    })
}

// ---- A sheet read by its headings ----

struct Read<'a> {
    head: Vec<String>,
    rows: Vec<&'a Vec<Out>>,
    notes: Vec<String>,
}

impl<'a> Read<'a> {
    /// The rows under the headings, and the sentences under those. The blanks a bid is filled in on are not a reader's.
    fn of(sheet: &'a OutSheet) -> Read<'a> {
        let head: Vec<String> = sheet.rows[sheet.head].iter().map(Out::said).collect();
        let under = &sheet.rows[sheet.head + 1..];
        let rows = under.iter().filter(|r| r.len() == head.len()).collect();
        let notes = under.iter().filter(|r| r.len() == 1).map(|r| r[0].said()).collect();
        Read { head, rows, notes }
    }

    fn cell<'r>(&self, row: &'r [Out], heading: &str) -> Option<&'r Out> {
        self.head.iter().position(|h| h == heading).and_then(|i| row.get(i))
    }

    fn said(&self, row: &[Out], heading: &str) -> String {
        self.cell(row, heading).map(Out::said).unwrap_or_default()
    }

    fn sure(&self, row: &[Out]) -> Option<Status> {
        status_said(&self.said(row, "How sure")).0
    }

    /// A quantity with its unit; a word ("no quantity") where the sheet has a word.
    fn quantity(&self, row: &[Out], heading: &str, unit: &str) -> String {
        match self.cell(row, heading) {
            Some(Out::Number(x) | Out::Whole(x)) => shown(*x, &self.said(row, unit)),
            other => other.map(Out::said).unwrap_or_default(),
        }
    }

    /// A row's quantity, a length to the hundredth of a foot: a trade reads `1.02 LF`, never four places (contract 499P).
    fn to_the_hundredth(&self, row: &[Out]) -> String {
        match self.cell(row, "Quantity") {
            Some(Out::Number(x)) if self.said(row, "Unit") == "LF" => {
                let near = (x * 100.0).round() / 100.0;
                if near == 0.0 && *x != 0.0 { "under 0.01 LF".into() } else { shown(near, "LF") }
            }
            _ => self.quantity(row, "Quantity", "Unit"),
        }
    }

    fn dollars(&self, row: &[Out], heading: &str) -> String {
        match self.cell(row, heading) {
            Some(Out::Dollars(x)) => view::money(*x),
            _ => "no figure".into(),
        }
    }

    fn hours(&self, row: &[Out], heading: &str) -> String {
        match self.cell(row, heading) {
            Some(Out::Number(x)) => shown(*x, crate::components::HOURS),
            _ => String::new(),
        }
    }

    fn under(&self, set: &mut Set) {
        let mut notes = self.notes.iter();
        while let Some(said) = notes.next() {
            // The lines with no cost type are the builder's to see to: they are counted here, and not named.
            match said.strip_prefix("Not in this list: ").and_then(|s| s.split_once(" line")).and_then(|(n, _)| n.parse::<usize>().ok()) {
                Some(n) => {
                    set.note(&format!("{} of the estimate {} not in this list", view::so_many(n, "line"), if n == 1 { "is" } else { "are" }));
                    notes.by_ref().take(n).for_each(drop);
                }
                None => set.note(said),
            }
        }
    }
}

/// The word of the How sure column, and what the sheet says after it.
fn status_said(word: &str) -> (Option<Status>, String) {
    let (first, more) = word.split_once("; ").unwrap_or((word, ""));
    let status = match first {
        "Known" => Some(Status::Known),
        "Assumed" => Some(Status::Assumed),
        "Unknown" => Some(Status::Unknown),
        _ => None,
    };
    (status, if status.is_some() { more.to_string() } else { word.to_string() })
}

/// A quantity as the estimate shows it, to the places `view::priced_places` gives it; a whole one with none.
fn shown(x: f64, unit: &str) -> String {
    let places = if x == x.round() { 0 } else { view::priced_places(x, unit) };
    let figure = view::figure_shown(x, places);
    let figure = if figure.contains('.') { figure.trim_end_matches('0').trim_end_matches('.') } else { &figure };
    format!("{figure} {unit}").trim().to_string()
}

/// Rows under what they share, in the order each is first met.
fn grouped<T: Copy>(rows: &[T], by: impl Fn(T) -> String) -> Vec<(String, Vec<T>)> {
    let mut out: Vec<(String, Vec<T>)> = Vec::new();
    for r in rows {
        let key = by(*r);
        match out.iter_mut().find(|(k, _)| *k == key) {
            Some((_, of)) => of.push(*r),
            None => out.push((key, vec![*r])),
        }
    }
    out
}

// ---- The markup ----

/// One row as it is read, on a phone and at a desk alike: what it is, its figure, where it is and what is said of it.
#[derive(Clone, Debug, Default)]
struct Cells {
    what: String,
    place: String,
    figure: String,
    hours: String,
    size: String,
    also: String,
    note: String,
    sure: Option<Status>,
    /// The things it is on, by path: a tap turns the house to them.
    at: Vec<String>,
    reference: String,
    /// How sure it is, kept on the row and not set as a mark beside it: a sentence under it says so.
    unmarked: bool,
}

/// The lists of the page as they are written.
#[derive(Default)]
struct Set {
    html: String,
    lists: Vec<(&'static str, usize)>,
    /// What there is to check a row's things against; None where there is no 3D at all.
    drawn: Option<Drawn>,
    /// The things listed that the 3D has nothing of.
    not_drawn: HashSet<String>,
    /// The things of the one division this copy is for.
    work: Vec<String>,
}

fn sure_word(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

impl Set {
    fn open(&mut self, title: &str, class: &str) {
        let _ = write!(self.html, "\n<section class=\"{class}\">");
        if !title.is_empty() {
            let _ = write!(self.html, "<h2>{}</h2>", safe(title));
        }
    }

    fn close(&mut self) {
        self.html.push_str("</section>");
    }

    fn none_yet(&mut self, rows: usize) {
        if rows == 0 {
            self.note("Nothing yet.");
        }
    }

    fn listed(&mut self, what: &'static str, n: usize) {
        self.lists.push((what, n));
    }

    fn heading(&mut self, said: &str) {
        let _ = write!(self.html, "<h3>{}</h3>", safe(&capital(said)));
    }

    fn note(&mut self, said: &str) {
        let _ = write!(self.html, "<p class=\"said\">{}</p>", safe(said));
    }

    /// That the price is not firm, as plainly as the price.
    fn firm(&mut self, said: &str) {
        let _ = write!(self.html, "<p class=\"said firm\">{}</p>", safe(said));
    }

    /// What the price is short of, in the price's size of type (contract 538I point 5).
    fn short(&mut self, said: &str) {
        let _ = write!(self.html, "<p class=\"said short\">{}</p>", safe(said));
    }

    /// How many of a list are Known, Assumed and Unknown, said once over it: a row then marks only what is not Known.
    fn count(&mut self, all: impl Iterator<Item = Option<Status>>) {
        self.count_and_verify(all, 0);
    }

    /// The same, with how many of the rows carry something to verify: where any does, the head never says "All".
    fn count_and_verify(&mut self, all: impl Iterator<Item = Option<Status>>, to_verify: usize) {
        let all: Vec<Status> = all.flatten().collect();
        let of = |s: Status| all.iter().filter(|x| **x == s).count();
        let mut said: Vec<String> = [Status::Known, Status::Assumed, Status::Unknown].into_iter().filter(|s| of(*s) > 0).map(|s| if of(s) == all.len() && to_verify == 0 { format!("All {}", sure_word(s)) } else { format!("{} {}", of(s), sure_word(s)) }).collect();
        if to_verify > 0 {
            said.push(format!("{to_verify} to verify on site"));
        }
        if !said.is_empty() {
            let _ = write!(self.html, "<p class=\"count\">{}</p>", said.join(", "));
        }
    }

    /// A group put away under its name, with how many are in it and how many of them are not Known.
    fn fold(&mut self, title: &str, many: &str, open: bool, all: impl Iterator<Item = Option<Status>>) {
        let (mut assumed, mut unknown) = (0, 0);
        for s in all.flatten() {
            assumed += usize::from(s == Status::Assumed);
            unknown += usize::from(s == Status::Unknown);
        }
        let mark = |n: usize, class: &str, word: &str| if n == 0 { String::new() } else { format!("<i class=\"{class}\">{n} {word}</i>") };
        let _ = write!(self.html, "<details{}><summary><b>{}</b>{}{}<span>{}</span></summary>", if open { " open" } else { "" }, safe(&capital(title)), mark(assumed, "assumed", "Assumed"), mark(unknown, "unknown", "Unknown"), safe(many));
    }

    fn unfold(&mut self) {
        self.html.push_str("</details>");
    }

    fn row(&mut self, list: &str, class: &str, c: &Cells) {
        let _ = write!(self.html, "<div class=\"row {class}\" data-row=\"{list}\"");
        if let Some(s) = c.sure {
            let _ = write!(self.html, " data-sure=\"{}\"", sure_word(s));
        }
        if !c.at.is_empty() {
            let _ = write!(self.html, " data-at=\"{}\"", safe(&c.at.join(" ")));
        }
        if !c.reference.is_empty() {
            let _ = write!(self.html, " data-ref=\"{}\"", safe(&c.reference));
        }
        self.html.push('>');
        for (name, said) in [("what", &c.what), ("figure", &c.figure), ("where", &c.place), ("hours", &c.hours), ("size", &c.size), ("also", &c.also), ("note", &c.note)] {
            if !said.is_empty() {
                let _ = write!(self.html, "<span class=\"{name}\" data-cell=\"{name}\">{}</span>", safe(said));
            }
        }
        // A thing on the list that the 3D has nothing of is said so on its row.
        if let Some(d) = &self.drawn {
            let things = || c.at.iter().filter(|a| d.things.contains(*a));
            if things().next().is_some() && !c.at.iter().any(|a| d.shaped.contains(a)) {
                self.not_drawn.extend(things().cloned());
                self.html.push_str("<span class=\"no3d\" data-cell=\"no3d\">Not in 3D</span>");
            }
        }
        match c.sure.filter(|_| !c.unmarked) {
            Some(Status::Assumed) => self.html.push_str("<i class=\"assumed\">Assumed</i>"),
            Some(Status::Unknown) => self.html.push_str("<i class=\"unknown\">Unknown</i>"),
            _ => {}
        }
        self.html.push_str("</div>");
    }
}

/// Words as words: nothing typed in a job opens a tag or ends a quotation.
fn safe(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// What the viewer reads, as text that cannot end the element it stands in.
fn data(v: &serde_json::Value) -> String {
    v.to_string().replace('<', "\\u003c")
}

/// The page with each `{{name}}` filled, once: what is put in is not read again for another.
fn filled(page: &str, with: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(page.len() + with.iter().map(|w| w.1.len()).sum::<usize>());
    let mut rest = page;
    while let Some((before, after)) = rest.split_once("{{") {
        out.push_str(before);
        let (name, more) = after.split_once("}}").expect("the page's own markup closes what it opens");
        out.push_str(with.iter().find(|w| w.0 == name).expect("the page's own markup names what it is given").1);
        rest = more;
    }
    out.push_str(rest);
    out
}

/// `2026-01-31` as it is written in the United States: January 31, 2026.
fn day_said(day: &str) -> String {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let parts: Vec<usize> = day.split('T').next().unwrap_or("").split('-').filter_map(|p| p.parse().ok()).collect();
    match parts.as_slice() {
        [y, m, d] if (1..=12).contains(m) => format!("{} {d}, {y}", MONTHS[m - 1]),
        _ => safe(day),
    }
}

/// The 3D file as letters a page can carry (RFC 4648).
fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for three in bytes.chunks(3) {
        let n = (u32::from(three[0]) << 16) | (u32::from(*three.get(1).unwrap_or(&0)) << 8) | u32::from(*three.get(2).unwrap_or(&0));
        for k in 0..4 {
            out.push(if k <= three.len() { char::from(LETTERS[(n >> (18 - 6 * k)) as usize & 63]) } else { '=' });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_are_the_standards_own() {
        // The examples RFC 4648 gives, section 10.
        for (plain, said) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(plain.as_bytes()), said);
        }
    }

    #[test]
    fn a_subs_note_keeps_what_is_to_verify_and_drops_why_it_is_assumed() {
        // What is to verify has its own semicolons and is kept whole, with whatever else the Note holds for him.
        let said = "to verify on site: Measure its height; check its type and its wall line.";
        assert_eq!(super::quoted(said, false), said);
        assert_eq!(super::quoted(&format!("its quantity: counted off a sketch; includes 10 % waste; {said}"), false), format!("includes 10 % waste; {said}"));
        assert_eq!(super::quoted("its quantity: counted off a sketch", false), "");
    }

    #[test]
    fn what_is_put_in_is_not_read_again() {
        assert_eq!(filled("a {{x}} b {{y}}", &[("x", "{{y}}"), ("y", "2")]), "a {{y}} b 2");
    }

    #[test]
    fn a_figure_is_shown_as_the_estimate_shows_it() {
        assert_eq!(shown(2584.0, "SF"), "2,584 SF");
        assert_eq!(shown(2253.49, "SF"), "2,253.49 SF");
        assert_eq!(shown(2.0741, "CY"), "2.0741 CY");
        assert_eq!(shown(4.5, "hr"), "4.5 hr");
        assert_eq!(shown(0.0004, "CY"), "0.0004 CY");
    }

    #[test]
    fn a_day_is_written_out() {
        assert_eq!(day_said("2026-01-31T09:30:00"), "January 31, 2026");
    }
}
