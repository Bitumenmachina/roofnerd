//! A subcontractor's bid (call 440): the bid request come back, read and kept on the job, and the bids set beside the
//! Estimate. A bid moves no number until it is awarded and carried in the price (`view::Award`, call 538), and the Estimate beside
//! it is the job's own figure either way.
//!
//! Ours. The pattern is the yard's sheet come back (`tables::prices_in`) and the field sheet's reference
//! (`fieldsheet`).

use crate::components::*;
use crate::export::{self, line_ref, on, on_systems::Systems, read_ref, request};
use crate::lines::cents;
use crate::value::{Status, Val};
use crate::view::{self, money, num, so_many, Estimate, SheetLine};
use crate::{check, units, Job};
use std::collections::{BTreeMap, BTreeSet};

/// What the workbook shows of the sheet's cells that their figures do not say (call 468), each cell by its row's number in the
/// file and its place in the row. Nothing for a CSV file.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub struck: BTreeSet<(usize, usize)>,
    pub hidden: BTreeSet<usize>,
    /// The number format of a cell that holds a figure.
    pub formats: BTreeMap<(usize, usize), String>,
    /// The cells that hold a figure and not words.
    pub figures: BTreeSet<(usize, usize)>,
    /// The cells written in white on no fill or a white one, which nobody sees (call 481's follow-up).
    pub white: BTreeSet<(usize, usize)>,
    /// The columns hidden, by their place in a row.
    pub hidden_columns: BTreeSet<usize>,
    /// The cells with some of their words struck through, and those words.
    pub part_struck: BTreeMap<(usize, usize), String>,
}

/// What bringing a bid in did: the bid's path, and what is said of it, line by line.
#[derive(Clone, Debug, PartialEq)]
pub struct Brought {
    pub path: String,
    pub said: Vec<String>,
}

/// The job's own figure for a scope, as the estimate has it.
struct Ours {
    value: Option<f64>,
    status: Status,
    /// The lines of the scope that are on, and how many of them have no figure.
    lines: usize,
    left_out: usize,
}

impl Ours {
    fn figure(&self) -> String {
        self.value.map(|v| format!("{}{}", self.status.flag().trim(), money(v))).unwrap_or_else(|| "no figure".into())
    }
    fn lines_said(&self) -> String {
        let left = if self.left_out == 0 { String::new() } else { format!(", {} not in that figure", self.left_out) };
        format!("{}{left}", so_many(self.lines, "line"))
    }
}

/// The trade a scope is, plumbing or HVAC, where the job has no system of that name (contract 533E point 8).
fn its_trade(job: &mut Job, scope: &BidScope) -> Option<&'static str> {
    let BidScope::System(name) = scope else { return None };
    let trade = crate::page::a_trade(name)?;
    let mut q = job.world.query::<(&Node, &crate::building::SystemInfo)>();
    (!q.iter(&job.world).any(|(n, _)| n.name == *name)).then_some(trade)
}

/// The lines of a scope that are on, as the bid request cut to it lists them.
/// A fixture on two systems is priced on the first's request alone (contract 501F).
pub(crate) fn scope_lines<'a>(job: &mut Job, est: &'a Estimate, scope: &BidScope) -> Vec<&'a SheetLine> {
    lines_of(job, est, scope, |systems, path, name| systems.first(path) == Some(name))
}

/// The same with every line on a thing the system runs to: what a sheet for it can name.
fn lines_on<'a>(job: &mut Job, est: &'a Estimate, scope: &BidScope) -> Vec<&'a SheetLine> {
    lines_of(job, est, scope, Systems::on)
}

fn lines_of<'a>(job: &mut Job, est: &'a Estimate, scope: &BidScope, on: impl Fn(&Systems, &str, &str) -> bool) -> Vec<&'a SheetLine> {
    if let Some(trade) = its_trade(job, scope) {
        return est.lines.iter().filter(|l| !l.off && l.kind != Kind::Bid && l.division == Some(Division::Mechanical)).filter(|l| crate::page::is_of_trade(job, &l.path, trade)).collect();
    }
    let systems = matches!(scope, BidScope::System(_)).then(|| Systems::of(job));
    est.lines
        .iter()
        .filter(|l| !l.off && l.kind != Kind::Bid)
        .filter(|l| match scope {
            BidScope::Division(d) => l.division == Some(*d),
            BidScope::System(s) => systems.as_ref().is_some_and(|its| on(its, &l.path, s)),
            BidScope::Class(c) => l.class == Some(*c),
        })
        .collect()
}

/// The Estimate for a scope: every line of ours in it that has a figure, in the price or not (call 462 A9). A line under a
/// standing allowance has a real one: a bid is set against the work, not against what the price carries.
fn ours(job: &mut Job, est: &Estimate, scope: &BidScope) -> Ours {
    let lines = scope_lines(job, est, scope);
    let priced: Vec<&&SheetLine> = lines.iter().filter(|l| l.amount.value.is_some()).collect();
    Ours {
        value: (!priced.is_empty()).then(|| cents(priced.iter().filter_map(|l| l.amount.value).sum())),
        status: priced.iter().map(|l| crate::sure::sum_sure(l.sure())).max().unwrap_or(Status::Unknown),
        lines: lines.len(),
        left_out: lines.iter().filter(|l| l.amount.value.is_none() && !crate::lines::waits_for_none(&l.amount)).count(),
    }
}

/// Words with the quotes a spreadsheet curls as he types put back as the request had them (call 499).
fn straight(words: &str) -> String {
    words.replace(['\u{201c}', '\u{201d}', '\u{201e}', '\u{2033}'], "\"").replace(['\u{2018}', '\u{2019}', '\u{2032}'], "'")
}

/// The thing and the line a Ref on his sheet names, its quotes curled or not.
fn his_ref(cell: &str) -> Option<(String, String)> {
    read_ref(cell).or_else(|| read_ref(&straight(cell)))
}

/// The rows with each Ref put as the job has its line, however it came back: in the letters a request writes it in, its quotes
/// curled, doubled or gone, with letters lost on the way (contract 501F). A Ref that is no line of the job's is left as it is.
/// The places are the rows whose Ref lost letters. One that fits two lines is not guessed.
fn refs_found(est: &Estimate, things: &crate::names_out::Names, rows: &[Vec<String>], numbers: &[usize], head: usize, at_ref: usize) -> Result<(Vec<Vec<String>>, BTreeSet<usize>), String> {
    let (mut out, mut lost) = (rows.to_vec(), BTreeSet::new());
    for (i, row) in out.iter_mut().enumerate().skip(head + 1) {
        let Some(cell) = row.get_mut(at_ref).filter(|c| !c.trim().is_empty()) else { continue };
        let read = [his_ref(cell), request::loosely(cell)];
        let mut found: Option<(String, &str, bool)> = None;
        for (on, line) in read.into_iter().flatten() {
            let on = on.trim_matches(['"', ':']).to_string();
            let path = things.path(&on);
            let its: Vec<&SheetLine> = est.lines.iter().filter(|l| l.path == path).collect();
            let fits = |by: &dyn Fn(&str) -> bool| its.iter().filter(|l| by(&l.description)).copied().collect::<Vec<_>>();
            for (by, letters) in [(fits(&|ours| ours == line), false), (fits(&|ours| request::same_line(ours, &line)), false), (fits(&|ours| request::lost_letters(ours, &line)), true)] {
                match by.as_slice() {
                    [] => continue,
                    [one] => found = Some((on.clone(), &one.description, letters)),
                    [one, ..] => {
                        let how = if letters { "was changed in transit and fits" } else { "fits" };
                        let named = by.iter().map(|l| format!("\"{}\"", l.description)).collect::<Vec<_>>().join(", ");
                        return Err(format!("row {}: its Ref, {:?}, {how} {} lines of {}: {named}: write the request again, and put their price on the right one", numbers.get(i).copied().unwrap_or(i + 1), cell.trim(), by.len(), export::on(one)));
                    }
                }
                break;
            }
            if found.is_some() {
                break;
            }
        }
        if let Some((on, line, letters)) = found {
            *cell = line_ref(&on, line);
            if letters {
                lost.insert(i);
            }
        }
    }
    Ok((out, lost))
}

/// A heading or a word under the rows, as it is compared.
fn plain(cell: &str) -> String {
    straight(cell).split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches([':', '.']).to_lowercase()
}

/// A heading as it is compared: a unit in brackets after it is no part of it ("Unit Price ($)").
fn heading(cell: &str) -> String {
    let c = cell.trim().trim_end_matches([':', '.']).trim_end();
    let c = c.strip_suffix(')').and_then(|c| c.rfind('(').map(|i| &c[..i])).filter(|c| !c.trim().is_empty()).unwrap_or(c);
    let h = plain(c);
    if h == "qty" { "quantity".into() } else { h }
}

/// What subs call a price for one, what they call what a row comes to, and the words that could be either (call 499).
const PRICE_HEADINGS: [&str; 6] = ["rate", "unit cost", "unit rate", "price each", "price per unit", "cost each"];
const AMOUNT_HEADINGS: [&str; 8] = ["total", "extended", "extension", "ext", "extended price", "extended amount", "total price", "line total"];
const EITHER_HEADING: [&str; 2] = ["price", "cost"];

/// Where his own heading stands in the place of the request's Unit price or Amount, and nothing else could be meant: the
/// columns the two are read from. `at` finds one of the request's own headings.
fn renamed(head: &[String], at: impl Fn(&str) -> Option<usize>) -> (Option<usize>, Option<usize>) {
    let ours: Vec<usize> = export::BID_HEADINGS.iter().filter_map(|h| at(&plain(h))).collect();
    let says = |i: usize, own: &[&str]| -> bool { head.get(i).is_some_and(|c| !ours.contains(&i) && (own.contains(&heading(c).as_str()) || EITHER_HEADING.contains(&heading(c).as_str()))) };
    let either = |i: usize| head.get(i).is_some_and(|c| EITHER_HEADING.contains(&heading(c).as_str()));
    let (price, amount) = (at("unit price"), at("amount"));
    let (after_note, before_work) = (at("note").map(|i| i + 1), at("work").and_then(|i| i.checked_sub(1)));
    // One column where the request had two: a word that could be either is neither.
    let one_place = price.is_none() && amount.is_none() && after_note.is_some() && after_note == before_work;
    let pick = |places: [Option<usize>; 2], own: &[&str]| places.into_iter().flatten().find(|i| says(*i, own) && !(one_place && either(*i)));
    let price = price.or_else(|| pick([after_note, amount.and_then(|i| i.checked_sub(1))], &PRICE_HEADINGS));
    let amount = amount.or_else(|| pick([price.map(|i| i + 1), before_work], &AMOUNT_HEADINGS).filter(|i| Some(*i) != price));
    (price, amount)
}

/// The row of the request's headings on a sheet: the first with a Ref column and two more of its headings, so that a
/// letterhead row that says "Ref:" is not taken for it (call 468).
fn head_of(rows: &[Vec<String>]) -> Option<usize> {
    let ours = |r: &Vec<String>| r.iter().filter(|c| export::BID_HEADINGS.iter().any(|h| heading(c) == plain(h))).count();
    let has_ref = |r: &Vec<String>| r.iter().any(|c| heading(c) == "ref");
    let first = rows.iter().take(40).position(|r| has_ref(r) && ours(r) >= 3);
    first.or_else(|| rows.iter().take(25).position(has_ref))
}

/// Whether a sheet has the bid request's headings: the tab to read where his workbook has a cover in front.
pub fn has_headings(rows: &[Vec<String>]) -> bool {
    head_of(rows).is_some()
}

/// What a unit measures and how many of the smallest it is, where the two are fixed: SF, SY and SQ; LF and FT; EA and each
/// (call 481).
fn measure_of(u: &str) -> Option<(u8, f64)> {
    let w: String = u.chars().filter(|c| !c.is_whitespace() && *c != '.').collect::<String>().to_lowercase();
    Some(match w.as_str() {
        "sf" | "sqft" | "squarefeet" | "squarefoot" | "ft2" => (1, 1.0),
        "sy" | "sqyd" | "squareyard" | "squareyards" => (1, 9.0),
        "sq" | "square" | "squares" => (1, 100.0),
        "lf" | "ft" | "linft" | "linearfeet" | "linearfoot" | "feet" | "foot" => (2, 1.0),
        "ea" | "each" => (3, 1.0),
        _ => return None,
    })
}

/// How many of `ours` one of `his` is, where both measure the same thing.
fn units_in(his: &str, ours: &str) -> Option<f64> {
    let (a, b) = (measure_of(his)?, measure_of(ours)?);
    (a.0 == b.0).then_some(a.1 / b.1)
}

/// Whether two words for a unit are one unit: "sq ft" is SF.
fn one_unit(a: &str, b: &str) -> bool {
    let unit = |u: &str| units::read_measure(&format!("1 {u}"), false).and_then(Result::ok).map(|(_, u)| u);
    plain(a) == plain(b) || units_in(a, b) == Some(1.0) || unit(a).is_some_and(|a| unit(b) == Some(a))
}

/// A price as subs write it, ".70 per SF" or "0.70/sq ft", with the unit as the row has it.
fn by_the_rows_unit(cell: &str, per: &str) -> String {
    let cell = cell.trim();
    let wanted = per.trim_start_matches('$').trim_start_matches('/');
    let cell = if wanted.is_empty() { cell } else { cell.strip_prefix('@').map_or(cell, str::trim_start) };
    let lower = cell.to_ascii_lowercase();
    let at = lower.find(" per ").map(|i| (i, 5)).or_else(|| lower.find('/').map(|i| (i, 1)));
    // "1.20 SF", "$33 each", "1.20 psf": the figure, then the row's own unit (call 481).
    if let (None, false) = (at, wanted.is_empty()) {
        if let Some(i) = lower.find(|c: char| c.is_ascii_alphabetic()) {
            let (number, unit) = (cell[..i].trim(), lower[i..].trim());
            let unit = if unit == "psf" { "sf" } else { unit };
            if number.bytes().any(|c| c.is_ascii_digit()) && one_unit(unit.trim_end_matches('.'), wanted) {
                return number.to_string();
            }
        }
    }
    match at {
        Some((i, n)) if !wanted.is_empty() && one_unit(cell[i + n..].trim(), wanted) => format!("{}/{wanted}", cell[..i].trim()),
        _ => cell.to_string(),
    }
}

/// Dollars said in words beside a figure, "1.20 USD", "US$1.20", as the figure alone; anything else as it is (call 499).
fn in_dollars(cell: &str) -> String {
    let c = cell.trim();
    let lower = c.to_ascii_lowercase();
    let Some(i) = lower.find("us$").or_else(|| lower.find("usd")).filter(|_| lower.bytes().any(|b| b.is_ascii_digit())) else { return c.to_string() };
    let sign = if lower[i..].starts_with("us$") { "$" } else { "" };
    format!("{}{sign}{}", c[..i].trim_end(), if i == 0 { c[i + 3..].trim_start() } else { &c[i + 3..] }).trim().to_string()
}

/// A price with a unit in its own cell, "1200/SQ", "10.80 SY", "1200 per square", "1200 a square": the figure and the unit
/// (call 499). With no "per" between them, only a unit of a fixed measure is one.
fn with_its_unit(cell: &str) -> Option<(String, String)> {
    let cell = cell.trim().trim_start_matches('@').trim_start();
    let lower = cell.to_ascii_lowercase();
    let digit = lower.find(|c: char| c.is_ascii_digit())?;
    let i = digit + lower[digit..].find(|c: char| c == '/' || c.is_ascii_alphabetic())?;
    let figure_typed = cell[..i].trim();
    matches!(figure(figure_typed, ""), Ok(Some(_))).then_some(())?;
    // Both trimmed at their ends, so what is left of the one stands at the same place in the other.
    let tail = lower[i..].trim();
    let per = ["/", "per ", "a ", "an "].iter().find_map(|p| tail.strip_prefix(p)).map(str::trim_start);
    let unit = per.unwrap_or(tail);
    let typed = cell[cell.len() - unit.len()..].trim_end_matches('.');
    let said = match measure_of(unit) {
        Some((1, n)) if n == 1.0 => "SF",
        Some((1, n)) if n == 9.0 => "SY",
        Some((1, _)) => "SQ",
        Some((2, _)) => "LF",
        Some(_) => "EA",
        None if per.is_some() && !typed.is_empty() && typed.len() <= 12 && typed.bytes().all(|b| b.is_ascii_alphabetic()) => typed,
        None => return None,
    };
    Some((figure_typed.into(), said.into()))
}

/// Whether a dollar figure has three decimals where a thousands mark could be meant: "1.100".
fn three_decimals(cell: &str) -> bool {
    let c = cell.trim().trim_start_matches('$').trim();
    c.split_once('.').is_some_and(|(a, b)| (1..=3).contains(&a.len()) && !a.starts_with('0') && b.len() == 3 && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()))
}

/// The words or the other currency a number format puts beside a figure, so that a man reads something the figure does not
/// say (call 468). None where it shows the figure, in dollars or with no sign; `unit` is what a price is per.
fn format_shows(code: &str, unit: &str) -> Option<String> {
    let foreign = |c: char| matches!(c, '\u{20ac}' | '\u{a3}' | '\u{a5}' | '\u{20b9}' | '\u{20a9}' | '\u{20bd}');
    let mut words = String::new();
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            ';' => break,
            '"' => words.extend(chars.by_ref().take_while(|c| *c != '"')),
            '\\' => words.extend(chars.next()),
            '_' | '*' => {
                chars.next();
            }
            '[' => {
                let inside: String = chars.by_ref().take_while(|c| *c != ']').collect();
                if let Some(sign) = inside.strip_prefix('$').map(|s| s.split('-').next().unwrap_or("")) {
                    if !matches!(sign, "" | "$" | "US$" | "USD") {
                        return Some(sign.to_string());
                    }
                }
            }
            c if foreign(c) => return Some(c.to_string()),
            _ => {}
        }
    }
    if let Some(c) = words.chars().find(|c| foreign(*c)) {
        return Some(c.to_string());
    }
    let allowed = |w: &str| matches!(w, "usd" | "us" | "per" | "ea" | "each") || (!unit.is_empty() && one_unit(w, unit));
    let left = words.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| w.chars().any(char::is_alphabetic) && !allowed(w));
    left.then(|| format!("\"{}\"", words.trim()))
}

/// A figure he wrote, by the one rule for a figure of money (`units::parse_price`: a dollar sign, spaces, commas that part
/// thousands). None where the cell is empty.
fn figure(cell: &str, per: &str) -> Result<Option<f64>, String> {
    let cell = cell.trim();
    if cell.is_empty() {
        return Ok(None);
    }
    match units::parse_price(cell, per) {
        Ok(x) if x > check::MAX_UNIT_COST => Err(format!("{cell:?} is more than $1,000,000,000, which is not a price")),
        Ok(x) => Ok(Some(x)),
        Err(why) if why.contains("below zero") => Err(format!("{cell:?} is under zero")),
        Err(why) if why.contains("comma") || why.contains("is a price per") => Err(why),
        Err(_) => Err(format!("{cell:?} is not a figure")),
    }
}

/// What a price cell says (call 449 point 4): a figure, or one of the words subs write in its place.
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Figure(f64),
    NoCharge,
    Excluded,
    /// He gave no price and says so: "TBD", "see note" (call 499).
    Open,
}

fn price_cell(cell: &str, per: &str) -> Result<Cell, String> {
    let word = as_a_word(cell);
    if is_left_open(&word) {
        return Ok(Cell::Open);
    }
    Ok(match word.as_str() {
        "incl" | "included" | "inc" | "nc" | "n/c" | "no charge" => Cell::NoCharge,
        w if in_the_row_above(w) => Cell::NoCharge,
        "nic" | "0 nic" | "not included" | "not incl" | "excluded" | "exclude" | "excl" | "by others" | "by gc" | "by owner" | "furnished by owner" | "owner furnished" | "ofci" | "ofoi" | "no bid" | "not in contract" | "n/a" | "na" => Cell::Excluded,
        "-" | "$-" | "$ -" => Cell::Empty,
        _ => figure(&by_the_rows_unit(&in_dollars(cell), per), per)?.map_or(Cell::Empty, Cell::Figure),
    })
}

fn as_a_word(cell: &str) -> String {
    cell.replace('.', "").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// What he writes on a row he has not priced yet or answers elsewhere.
fn is_left_open(word: &str) -> bool {
    matches!(word, "tbd" | "tba" | "to be determined" | "see note" | "see notes" | "see letter" | "see attached")
}

/// What a sub writes for a row whose price is in another: "w/ above", "incl w/ above", "w/ hang", "incl in tape" (call 481).
fn in_the_row_above(word: &str) -> bool {
    if word.chars().any(|c| c.is_ascii_digit()) || word.starts_with("w/o") {
        return false;
    }
    let with = ["w/", "with ", "incl w/", "incl with ", "incl in ", "included w/", "included with ", "included in ", "inc w/"].iter().any(|p| word.starts_with(p) && word.len() > p.len());
    with || (word.ends_with(" above") && ["incl", "inc ", "same", "see ", "in "].iter().any(|p| word.starts_with(p)))
}

/// Whether a price cell's word is one this reads that is said again on its row: what he wrote is not one of the few words
/// that say themselves.
fn said_again(cell: &str) -> bool {
    let w = as_a_word(cell);
    in_the_row_above(&w) || is_left_open(&w) || matches!(w.as_str(), "0 nic" | "not incl" | "exclude" | "excl" | "excluded" | "by others" | "by gc" | "by owner" | "furnished by owner" | "owner furnished" | "ofci" | "ofoi" | "no bid" | "not in contract" | "n/a" | "na")
}

/// The word he wrote on a row in place of a price, where it puts the row in another.
fn covered_word(r: &BidRow) -> Option<String> {
    let said = r.said.as_ref()?;
    ["Unit price", "Amount", "Quantity"].iter().filter_map(|h| said.get(*h)).map(|c| as_a_word(c)).find(|w| in_the_row_above(w))
}

/// The row a row of his is in, by his words (call 499): the one he names ("w/ hang"), where it is priced; else the nearest
/// above it, past those that are in it too, where that one is priced. None: nothing covers it.
fn covered_by(rows: &[BidRow], i: usize) -> Option<usize> {
    let word = covered_word(&rows[i])?;
    if !word.ends_with("above") {
        let named: Vec<&str> = word.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 2 && !matches!(*w, "with" | "inc" | "incl" | "included" | "the" | "and")).collect();
        let is_named = |r: &BidRow| r.line.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| named.contains(&w));
        if let Some(j) = (0..rows.len()).filter(|j| *j != i && is_priced(&rows[*j]) && is_named(&rows[*j])).min_by_key(|j| j.abs_diff(i)) {
            return Some(j);
        }
    }
    let above = (0..i).rev().find(|j| covered_word(&rows[*j]).is_none())?;
    is_priced(&rows[above]).then_some(above)
}

/// The words of a sum of his own rows (call 499): "Subtotal", "Sub-total wall 1".
fn is_subtotal(cell: &str) -> bool {
    let w = plain(cell);
    ["subtotal", "sub-total", "sub total"].iter().any(|p| w.strip_prefix(p).is_some_and(|rest| !rest.starts_with(char::is_alphanumeric)))
}

/// A row of his own that is offered beside his bid: "Alternate 1: ...", "Alt. 2", "Add 1", "Deduct #2" (call 481).
fn is_alternate(words: &str) -> bool {
    let lower = words.trim().to_lowercase();
    let mut w = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    let (first, second) = (w.next().unwrap_or(""), w.next().unwrap_or(""));
    let numbered = second.starts_with(|c: char| c.is_ascii_digit()) || second == "alternate" || second == "alt";
    let joined = |p: &str| first.strip_prefix(p).is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
    matches!(first, "alternate" | "alt") || joined("alternate") || joined("alt") || (matches!(first, "add" | "deduct") && numbered)
}

/// Whether an alternate's words take off (call 542): "Deduct alternate", or "deduct" where its figure would stand.
fn takes_off(words: &str) -> bool {
    let lower = words.to_lowercase();
    let mut w = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty());
    w.next() == Some("deduct") || w.last() == Some("deduct")
}

/// The one figure in an alternate's words, "add 1200", "deduct $400", under zero where it is taken off (call 542). None where
/// no number is plainly dollars (its sign, or 100 or more at the end of an "add"), or another could be.
fn in_its_words(words: &str) -> Option<f64> {
    let typed: Vec<&str> = words.split_whitespace().collect();
    let mut found = Vec::new();
    for (i, t) in typed.iter().enumerate() {
        let bare = t.trim_matches(|c| "(),;:+@".contains(c)).trim_end_matches('.');
        let Some(x) = figure(bare.trim_start_matches('-'), "").ok().flatten().filter(|x| *x > 0.0) else { continue };
        let dollars = bare.contains('$');
        if !dollars && x < 100.0 {
            continue;
        }
        let before = i.checked_sub(1).map(|j| as_a_word(typed[j].trim_end_matches([',', ':']))).unwrap_or_default();
        let off = bare.starts_with('-') || matches!(before.as_str(), "deduct" | "minus" | "less" | "credit");
        let ends = i + 1 == typed.len() || t.ends_with([',', ';', '.']);
        found.push((dollars || (ends && (off || matches!(before.as_str(), "add" | "plus")))).then_some(if off { -x } else { x }));
    }
    if let [one] = found.as_slice() { *one } else { None }
}

/// A heading under which he lists what he leaves out or holds to (call 481): on a tab's name, or a row of its own.
fn names_exclusions(words: &str) -> bool {
    plain(words).split(|c: char| !c.is_alphanumeric()).any(|w| ["exclu", "qualif", "clarif"].iter().any(|p| w.starts_with(p)) || w == "notes")
}
fn heads_exclusions(cell: &str) -> bool {
    matches!(plain(cell).as_str(), "exclusions" | "excluded" | "excludes" | "qualifications" | "clarifications" | "notes")
}

/// Where a request's row says how sure it is, and its Note (`export::BID_HEADINGS`).
const HOW_SURE: usize = 5;
const NOTE: usize = 6;
/// Where it says what a row is on, and that thing's level.
const WHERE: usize = 1;
const SCOPE: usize = 2;
const LEVEL: usize = 12;

/// A row of the bid request as it is laid out from the job now: the thing, the line, its quantity and unit, and its cells
/// under the headings (`export::BID_HEADINGS`).
struct Asked {
    on: String,
    line: String,
    quantity: Option<f64>,
    /// What the job works out, before the request writes it as its trade does.
    worked: Option<f64>,
    unit: String,
    cells: Vec<String>,
    /// Where, Note, Level and Size as a request sent before contract 501F had them.
    before: [String; 4],
    /// Its quantity is 0: the request no longer sends it, and one written before did (call 482 point 3).
    nothing: bool,
}

/// The request's own words above its headings and under its rows, each with how many rows it stands from the headings. His
/// sheet's are set against them (call 454): each is his once.
struct Words {
    ours: Vec<(i64, String, bool)>,
    /// Where his sheet has words that are none of ours, under the rows.
    his: Vec<i64>,
    /// What the list to verify can say in a row's Note.
    to_verify: crate::vif::Wording,
}

/// Whether words under the rows count the lines that are not in the list, or head them: ours whatever the count, which the
/// job changes without a word of his (call 468).
fn counts_the_rest(words: &str) -> bool {
    let w = plain(words);
    let number = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    let Some((n, rest)) = w.split_once(' ') else { return false };
    let counted = number(n)
        && ["other line, ", "other lines, "].iter().any(|p| rest.strip_prefix(p).is_some_and(|r| ["in other divisions or on other systems", "in other divisions or in none", "in other divisions", "on other systems or on none"].iter().any(|whose| ["is", "are"].iter().any(|be| r == format!("{whose}, {be} not in this list")))));
    let headed = w.strip_prefix("not in this list: ").and_then(|r| r.split_once(' ')).is_some_and(|(n, r)| number(n) && (r.starts_with("line with no cost type") || r.starts_with("lines with no cost type")));
    // Of a request cut to a trade: "51 other lines under 15 Mechanical are not in this list".
    let of_the_division = number(n) && ["other line under ", "other lines under "].iter().any(|p| rest.starts_with(p)) && rest.ends_with(" not in this list");
    // What a request has no row for (contract 538F).
    counted || headed || of_the_division || export::not_carried::counts_no_system(&w)
}

impl Words {
    /// Whether these words are the request's, and not met before.
    fn take(&mut self, words: &str) -> bool {
        let one = self.ours.iter_mut().find(|(_, w, met)| !met && same(w, words));
        one.map(|w| w.2 = true).is_some()
    }
    /// His sheet has the line of rows still to verify: ours, at whatever count the job has now (call 469).
    fn met_to_verify(&mut self) {
        self.ours.iter_mut().filter(|(_, w, _)| export::is_to_verify_said(w)).for_each(|w| w.2 = true);
    }
    /// The words under the rows that he is asked beside and his sheet no longer has, but for those he wrote his own over.
    fn gone(&self) -> Vec<String> {
        self.ours.iter().filter(|(at, w, met)| !met && *at > 0 && (export::BID_UNDER.contains(&w.as_str()) || export::is_to_verify_said(w)) && !self.his.contains(at)).map(|(_, w, _)| format!("{GONE}: {w}")).collect()
    }
}

/// Other names a sub gives his Total (call 481).
const OTHER_TOTALS: [&str; 12] = ["total price", "grand total", "bid total", "our price", "lump sum bid", "total bid price", "total (materials and labor)", "total (labor and materials)", "quote", "our quote", "our bid", "contract price"];
/// Those of them that are his Total only beside one figure: with none they are words of his (call 499).
const TOTALS_BY_A_FIGURE: [&str; 4] = ["quote", "our quote", "our bid", "contract price"];

/// What is said of a cell of the request that is empty on his sheet.
const GONE: &str = "taken out";

/// Whether his cell is ours: figures as figures, words without regard to capitals or the spaces round them.
fn same(ours: &str, his: &str) -> bool {
    let x = |c: &str| c.trim().parse::<f64>().ok().filter(|x| x.is_finite());
    plain(ours) == plain(his) || request::lost_letters(ours, his) || matches!((x(ours), x(his)), (Some(a), Some(b)) if (a - b).abs() <= 1e-9 * a.abs().max(1.0))
}

/// The request's own words outside its rows, and its rows, by the function the request is written by. None where the job has
/// no line in the scope.
fn laid_out(job: &mut Job, scope: &BidScope) -> (Words, Vec<Asked>) {
    let division = match scope {
        BidScope::Division(d) => Some(d.number().to_string()),
        _ => None,
    };
    let system = match scope {
        BidScope::System(name) => Some(name.as_str()),
        _ => None,
    };
    let Ok(laid) = export::laid_out_by_size(job, export::Lens::Subcontractor, division.as_deref(), system, true) else {
        return (Words { ours: Vec::new(), his: Vec::new(), to_verify: crate::vif::Wording::of(job, &Default::default()) }, Vec::new());
    };
    let head = laid.sheets.first().map_or(0, |s| s.head);
    let rows = export::values(&laid.sheets);
    let end = (head + 1..rows.len()).find(|i| rows[*i].is_empty()).unwrap_or(rows.len());
    let asked: Vec<Asked> = rows[head + 1..end]
        .iter()
        .zip(laid.asked)
        .map(|(r, a)| Asked { on: a.path, line: a.line, quantity: r[3].parse().ok(), worked: a.worked, unit: r[4].clone(), nothing: a.worked.is_some_and(export::comes_to_nothing), cells: r.clone(), before: a.before })
        .collect();
    // Where the request stands its words: its rows of 0 are not on it.
    let nothing = asked.iter().filter(|a| a.nothing).count() as i64;
    let at = |i: usize| i as i64 - head as i64 - if i >= end { nothing } else { 0 };
    let ours = (0..head).chain(end..rows.len()).flat_map(|i| rows[i].iter().filter(|c| !c.is_empty()).map(move |c| (at(i), c.clone(), false))).chain(laid.before.into_iter().map(|w| (rows.len() as i64, w, false))).collect();
    let on = asked.iter().map(|a| a.on.clone()).collect();
    (Words { ours, his: Vec::new(), to_verify: crate::vif::Wording::of(job, &on) }, asked)
}

/// Whether his sheet has a row at the quantity and the unit the job has for it.
fn as_asked(a: &Asked, quantity: Option<f64>, unit: &str) -> bool {
    match (a.quantity, quantity) {
        // As it is written, or to the four places a request had it to before contract 501F.
        (Some(_), Some(y)) => a.stands_at(y) && one_unit(&a.unit, unit),
        (x, y) => x.is_none() && y.is_none() && one_unit(&a.unit, unit),
    }
}

impl Asked {
    /// Whether a quantity is the one the request asks, or asked before it was written as its trade writes it.
    fn stands_at(&self, his: f64) -> bool {
        [self.quantity, self.worked].into_iter().flatten().any(|x| (x - his).abs() < 1e-4)
    }
}

/// "None" written under Excludes is nothing left out (call 450).
fn leaves_nothing_out(words: &str) -> bool {
    matches!(words.trim().trim_end_matches('.').to_lowercase().as_str(), "" | "none" | "none noted" | "nothing" | "nil" | "n/a" | "na" | "-")
}

/// The columns he numbered his rows in: none of ours, a number on every row that has a Ref, and in it nothing but whole
/// numbers, none past its row's own number, each one more than the last or each as far from its row's own number.
fn numbered_columns(rows: &[Vec<String>], numbers: &[usize], head: usize, at_ref: usize, ours: &[usize]) -> Vec<usize> {
    let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
    let filled = |r: &[String], at: usize| r.get(at).is_some_and(|c| !c.trim().is_empty());
    (0..widest)
        .filter(|at| !ours.contains(at))
        .filter(|at| rows[head + 1..].iter().all(|r| filled(r, *at) || r.get(at_ref).and_then(|c| his_ref(c)).is_none()))
        .filter(|at| {
            let cells: Vec<(i64, Option<i64>)> = rows
                .iter()
                .enumerate()
                .filter(|(i, r)| *i != head && filled(r, *at))
                .map(|(i, r)| {
                    let row = numbers.get(i).copied().unwrap_or(i + 1) as i64;
                    (row, r[*at].trim().parse().ok().filter(|n| (0..=row).contains(n)))
                })
                .collect();
            let by = |f: fn(i64, i64) -> bool| cells.windows(2).all(|w| matches!((w[0].1, w[1].1), (Some(a), Some(b)) if f(b - a, w[1].0 - w[0].0)));
            cells.len() > 1 && (by(|step, _| step == 1) || by(|step, rows| step == rows))
        })
        .collect()
}

/// Whether a heading over a column of row numbers says only that: "No.", "#", "Item", a number of its own.
fn heads_numbers(heading: &str) -> bool {
    let h = plain(heading);
    matches!(h.as_str(), "" | "#" | "no" | "nr" | "num" | "number" | "row" | "row no" | "item" | "item no" | "item #" | "line" | "line no" | "line #") || h.parse::<u32>().is_ok()
}

/// Whether his words are a date as one is commonly written: "January 30", "30-Jan-27", "1/30/2027", "2027-01-30", with the
/// day of the week before it or not. A day the calendar does not have is none (`plan_set::day`).
fn a_date(words: &str) -> bool {
    const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];
    const DAYS: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];
    let short = |w: &str, of: &[&str]| of.iter().position(|m| *m == w || (w.len() >= 3 && w.len() <= 4 && m.starts_with(w)));
    // The calendar's own rule; a date with no year is held to a leap year's.
    let on = |y: u32, m: u32, d: u32| {
        let y = if y < 100 { y + 2000 } else { y };
        crate::plan_set::day(&format!("{y:04}-{m:02}-{d:02}")).is_ok()
    };
    let t = words.trim().to_lowercase();
    let parts: Vec<&str> = t.split(|c: char| c.is_whitespace() || ",./-".contains(c)).filter(|w| !w.is_empty()).collect();
    let parts = if parts.first().is_some_and(|w| short(w, &DAYS).is_some()) { &parts[1..] } else { &parts[..] };
    let number = |w: &str| (w.len() <= 4 && w.bytes().all(|b| b.is_ascii_digit())).then(|| w.parse::<u32>().ok()).flatten();
    if let Some(at) = parts.iter().position(|w| short(w, &MONTHS).is_some()) {
        let m = short(parts[at], &MONTHS).unwrap_or(0) as u32 + 1;
        let ordinal = |w: &str| ["st", "nd", "rd", "th"].iter().find_map(|e| w.strip_suffix(e)).and_then(number).or_else(|| number(w));
        let rest: Vec<u32> = parts.iter().enumerate().filter(|(i, _)| *i != at).filter_map(|(_, w)| ordinal(w)).collect();
        return rest.len() + 1 == parts.len()
            && match rest.as_slice() {
                [d] => on(2028, m, *d),
                [d, y] if *d <= 31 => on(*y, m, *d),
                [y, d] => on(*y, m, *d),
                _ => false,
            };
    }
    // All figures: parted by one and the same mark, and by a slash where there is no year.
    let marks: Vec<char> = t.chars().filter(|c| !c.is_ascii_digit()).collect();
    let figures: Vec<u32> = parts.iter().filter_map(|w| number(w)).collect();
    if figures.len() != parts.len() || marks.len() + 1 != figures.len() || marks.windows(2).any(|w| w[0] != w[1]) {
        return false;
    }
    match (figures.as_slice(), marks.first()) {
        ([m, d], Some('/')) => on(2028, *m, *d),
        ([y, m, d], Some('/' | '-' | '.')) if *y > 31 => on(*y, *m, *d),
        ([a, b, y], Some('/' | '-' | '.')) => on(*y, *a, *b) || on(*y, *b, *a),
        _ => false,
    }
}

/// Whether his words say how long the price holds, in the usual ways (call 468): a day, "30 days", "60 days from date", "end of
/// January", a day with a time.
fn a_term(words: &str) -> bool {
    let t = words.trim().trim_end_matches('.').to_lowercase();
    let w: Vec<&str> = t.split_whitespace().collect();
    let days = |n: &str| n.parse::<u32>().is_ok_and(|n| (1..=365).contains(&n));
    let for_days = matches!(w.as_slice(), [n, "days"] | [n, "days", "from", "date"] | [n, "days", "from", "the", "date"] if days(n));
    let month_end = matches!(w.as_slice(), ["end", "of", rest @ ..] if (1..=2).contains(&rest.len()) && a_date(&format!("{} 1", rest.join(" "))));
    // A time after the day: "5:00 PM", "at 17:00", "5 PM".
    let timed = || {
        let mut w = w.clone();
        let noon = w.last().is_some_and(|l| matches!(*l, "am" | "pm"));
        if noon {
            w.pop();
        }
        let Some(time) = w.pop() else { return false };
        let bare = time.trim_end_matches("am").trim_end_matches("pm");
        let clock = bare.split_once(':').is_some_and(|(h, m)| h.parse::<u32>().is_ok_and(|h| h < 24) && m.len() == 2 && m.parse::<u32>().is_ok_and(|m| m < 60));
        let hour = (noon || bare != time) && bare.parse::<u32>().is_ok_and(|h| (1..=12).contains(&h));
        if w.last() == Some(&"at") {
            w.pop();
        }
        (clock || hour) && a_date(&w.join(" "))
    };
    a_date(words) || for_days || month_end || timed()
}

/// A company's ending, or a name's: what may stand after a name beside Bid by.
fn ends_a_name(word: &str) -> bool {
    matches!(word, "inc" | "incorporated" | "llc" | "llp" | "lp" | "pllc" | "pc" | "co" | "company" | "corp" | "corporation" | "ltd" | "limited" | "sons" | "bros" | "jr" | "sr" | "ii" | "iii")
}

/// A word that says what is in a bid and what is not, which no name holds.
fn of_scope(word: &str) -> bool {
    ["exclu", "includ", "deduct", "alternat"].iter().any(|p| word.starts_with(p))
        || matches!(word, "labor" | "labour" | "material" | "materials" | "only" | "incl" | "excl" | "tax" | "no" | "not" | "without" | "w/o" | "less" | "plus" | "add" | "extra" | "by" | "owner" | "gc" | "others" | "nic")
}

/// Whether words hold one of leaving out or limiting, or a number, whatever they stand beside.
fn limits(words: &str) -> bool {
    let lower = words.to_lowercase();
    let w: Vec<&str> = lower.split(|c: char| !(c.is_alphanumeric() || c == '/')).filter(|w| !w.is_empty()).collect();
    w.iter().any(|w| w.bytes().any(|c| c.is_ascii_digit()) || matches!(*w, "labor" | "labour" | "material" | "materials" | "plus" | "add" | "deduct" | "tax" | "extra")) || leaves_out(&lower)
}

/// Whether words hold one of leaving out.
fn leaves_out(words: &str) -> bool {
    let lower = words.to_lowercase();
    let w: Vec<&str> = lower.split(|c: char| !(c.is_alphanumeric() || c == '/')).filter(|w| !w.is_empty()).collect();
    w.iter().any(|w| ["excl", "omit", "skip"].iter().any(|p| w.starts_with(p)) || matches!(*w, "no" | "not" | "w/o" | "without" | "less" | "except" | "only" | "never" | "nic")) || w.windows(2).any(|p| p[0] == "by" && matches!(p[1], "owner" | "gc" | "others"))
}

/// Whether what stands beside Bid by is more than a name and a company's ending (call 481 point 2, as ruled again in call
/// 499): after the name nothing goes by but an ending, or a company named with its ending. A name begun with a capital runs
/// while its words do; one written all small is two words at most. What marks is everything else, not a list of words: the
/// words of leaving out and the numbers are looked for as well, for a name typed all in capitals.
fn more_than_a_name(words: &str) -> bool {
    let spaced = words.replace(" - ", ",").replace(" \u{2013} ", ",").replace(" \u{2014} ", ",").replace("--", ",").replace(" / ", ",");
    let low = |w: &str| w.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == '/').collect::<String>();
    let capital = |w: &str| w.starts_with(|c: char| c.is_uppercase());
    let particle = |w: &str| matches!(w, "van" | "von" | "de" | "der" | "den" | "da" | "di" | "la" | "le" | "du" | "and" | "of" | "the");
    let mut parts = spaced.split([',', ';', ':', '(', ')', '|']).map(|p| p.split_whitespace().collect::<Vec<_>>()).filter(|p| !p.is_empty());
    let Some(name) = parts.next() else { return false };
    let capitals = name.first().is_some_and(|w| capital(w));
    let odd = |w: &&str| {
        let l = low(w);
        of_scope(&l) || w.contains('$') || l.chars().any(|c| c.is_ascii_digit()) || (capitals && w.starts_with(|c: char| c.is_lowercase()) && !particle(&l) && !ends_a_name(&l))
    };
    let small = !capitals && name.iter().filter(|w| !low(w).is_empty() && !ends_a_name(&low(w)) && low(w) != "and").count() > 2;
    if small || limits(words) || name.iter().any(odd) {
        return true;
    }
    // After a mark: a company's ending, or a company named with its ending.
    parts.any(|p| !(p.iter().all(|w| !odd(w)) && p.last().is_some_and(|w| ends_a_name(&low(w)))))
}

/// "1100 plus tax" as the figure and the words.
fn with_tax_apart(cell: &str) -> (String, Option<String>) {
    let lower = cell.to_ascii_lowercase();
    for tax in ["plus tax", "+ tax", "+tax"] {
        if let Some(head) = lower.strip_suffix(tax).filter(|h| h.bytes().any(|c| c.is_ascii_digit())) {
            return (cell[..head.len()].trim().to_string(), Some(cell[head.len()..].trim().to_string()));
        }
    }
    (cell.to_string(), None)
}

/// A figure written under zero, "-434" or "(434)", as the figure alone.
fn under_zero(cell: &str) -> Option<String> {
    let c = cell.trim();
    let bare = c.strip_prefix('-').or_else(|| c.strip_prefix("$-")).or_else(|| c.strip_prefix('(').and_then(|c| c.strip_suffix(')')))?.trim();
    matches!(figure(bare, ""), Ok(Some(x)) if x > 0.0).then(|| bare.to_string())
}

/// A row's amount given to the whole dollar, where the Unit price comes to cents (call 468).
fn to_the_dollar(worked: f64, amount: f64) -> bool {
    amount.fract() == 0.0 && (cents(worked) - amount).abs() <= 0.5
}

/// Where a row of the request is, with its level where another row of the list would have the same name (call 499).
fn where_of(asked: &[Asked], a: &Asked) -> String {
    let (place, level) = (&a.cells[WHERE], &a.cells[LEVEL]);
    let two = asked.iter().any(|b| b.cells[WHERE] == *place && b.line == a.line && b.cells[LEVEL] != *level);
    if two && !level.is_empty() { format!("{place}, {level}") } else { place.clone() }
}

/// A line as the bids name it: "wall 1: Hang board"; by its reference where the job has it no more.
fn named(est: &Estimate, asked: &[Asked], path: &str, line: &str) -> String {
    if let Some(a) = asked.iter().find(|a| a.on == path && a.line == line) {
        return format!("{}: {}", where_of(asked, a), a.line);
    }
    est.lines.iter().find(|l| l.path == path && l.description == line).map(|l| format!("{}: {}", on(l), l.description)).unwrap_or_else(|| line_ref(path, line))
}

/// A row of a request written before call 464, which asked for a line of nothing: the job still has that line, and at
/// nothing, and the request names it under its rows now.
fn of_nothing(est: &Estimate, r: &BidRow) -> bool {
    r.quantity == Some(0.0) && est.lines.iter().any(|l| l.path == r.on && l.description == r.line && !l.off && export::of_the_work(l).value.is_some_and(|x| x.abs() < 1e-4))
}

/// A row he priced; a row at no charge.
fn is_priced(r: &BidRow) -> bool {
    r.amount.is_some() && !is_free(r)
}
fn is_free(r: &BidRow) -> bool {
    r.amount == Some(0.0) && r.unit_price.unwrap_or(0.0) == 0.0
}

/// What a bid's rows come to (call 542): those of ours he priced, and his own, more and less, an alternate in none.
/// What a bid asks on rows of the bidder's own, deducts and alternates apart, and how many rows they are (call 570).
pub(crate) fn on_rows_of_their_own(b: &Bid) -> (f64, usize) {
    Asks::of(b).more
}

struct Asks {
    ours: f64,
    priced: usize,
    more: (f64, usize),
    less: (f64, usize),
}

impl Asks {
    fn of(b: &Bid) -> Asks {
        let own = |more: bool| {
            let its: Vec<f64> = b.own.iter().filter(|o| !is_alternate(&o.words) && (o.amount > 0.0) == more).map(|o| o.amount).collect();
            (cents(its.iter().sum::<f64>().abs()), its.len())
        };
        Asks { ours: cents(b.rows.iter().filter_map(|r| r.amount).sum()), priced: b.rows.iter().filter(|r| is_priced(r)).count(), more: own(true), less: own(false) }
    }
    /// All of it: what he asked, where he gives no Total.
    fn sum(&self) -> f64 {
        cents(self.ours + self.more.0 - self.less.0)
    }
    fn rows(&self) -> usize {
        self.priced + self.more.1 + self.less.1
    }
    /// "the sum of 94 rows"; with rows of his own, "$5,405.20 on 94 rows of ours and $610.00 on 2 rows of their own".
    fn said(&self) -> String {
        if self.more.1 + self.less.1 == 0 {
            return format!("the sum of {}", so_many(self.priced, "row"));
        }
        let ours = (self.priced > 0).then(|| format!("{} on {} of ours", money(self.ours), so_many(self.priced, "row")));
        let more = (self.more.1 > 0).then(|| format!("{} on {} of their own", money(self.more.0), so_many(self.more.1, "row")));
        let less = if self.less.1 > 0 { format!(", less {} on {} of their own", money(self.less.0), so_many(self.less.1, "row")) } else { String::new() };
        format!("{}{less}", ours.into_iter().chain(more).collect::<Vec<_>>().join(" and "))
    }
}

/// How a bid's figure is made up, as its source ends where he gave one.
const THEIR_TOTAL: &str = "their Total";

/// The Unit price he wrote on a row that stands at an Amount it does not come to.
fn two_figures(r: &BidRow) -> Option<f64> {
    let said = r.said.as_ref().filter(|s| !s.contains_key("Unit"))?;
    r.amount.filter(|_| r.unit_price.is_none() && !is_free(r))?;
    figure(said.get("Unit price")?, "").ok().flatten()
}

/// A bid set against the request as the job lays it out now (call 449 point 3, call 468 point 1): one reading, for the reply
/// when a bid comes in, for the list of bids and for one bid shown.
struct Against {
    not_priced: Vec<String>,
    free: usize,
    /// Why it is not like for like. None: it is, and its whole stands against the Estimate.
    why: Vec<String>,
    /// His priced rows against the Estimate for those same rows, in words.
    rows: String,
    /// One Total for the whole request, every row of it on his sheet.
    lump: bool,
}

/// How sure the program marked a row on his sheet; None where the cell is not a mark of ours.
fn marked(his: &str) -> Option<Status> {
    [Status::Known, Status::Assumed, Status::Unknown].into_iter().find(|s| plain(his) == plain(export::sure(*s)))
}

/// Whether a cell of a row differs from the job only by what the program writes there of itself: how sure the row is, and
/// what is to verify on its thing (call 482 point 3). Neither is the scope he priced; a word of his own in either is.
fn ours_since(words: &Words, a: &Asked, head: &str, his: &str) -> bool {
    match head {
        "How sure" => marked(his).is_some(),
        // It said that we had no price on it, and we have one since.
        "Note" if his.split("; ").any(|p| p == request::NO_PRICE) && !a.cells[NOTE].contains(request::NO_PRICE) => true,
        "Note" => {
            // How its thing is joined is the job's own, and changes with it (contract 538F).
            let kept = |note: &str| note.split("; ").filter(|p| !crate::joints::is_of_the_joints(p)).collect::<Vec<_>>().join("; ");
            let (now, his) = (&kept(a.cells[NOTE].as_str()), &kept(his));
            let ((ours, to_verify), (before, said)) = (export::to_verify_in(now), export::to_verify_in(his));
            (same(ours, before) || same(export::to_verify_in(&a.before[1]).0, before)) && said.is_none_or(|said| said == request::VERIFY || to_verify.is_some_and(|now| same(now, said)) || export::to_verify_in(&a.before[1]).1.is_some_and(|was| same(was, said)) || words.to_verify.wrote(said, &a.on))
        }
        // As a request sent before contract 501F had it.
        "Where" => same(&a.before[0], his),
        "Level" => same(&a.before[2], his),
        "Size" => same(&a.before[3], his),
        _ => false,
    }
}

/// How many of his rows the job is less sure of now than his sheet says (call 482 point 3).
fn less_sure(laid: &(Words, Vec<Asked>), b: &Bid) -> usize {
    let now = |r: &BidRow| laid.1.iter().find(|a| a.on == r.on && a.line == r.line && !a.nothing).and_then(|a| marked(&a.cells[HOW_SURE]));
    b.rows.iter().filter(|r| matches!((r.said.as_ref().and_then(|s| s.get("How sure")).and_then(|c| marked(c)), now(r)), (Some(his), Some(now)) if now > his)).count()
}

/// What his sheet says in cells he was not asked to fill that the job does not say now, and the words above his headings that
/// are none of the request's.
/// Returned: the cells that differ, and what is not read, in the order of the sheet: above the headings, what the reading
/// kept, then what a row holds.
fn differing(est: &Estimate, laid: &(Words, Vec<Asked>), b: &Bid) -> (Vec<String>, Vec<String>) {
    let (words, asked) = laid;
    let (mut differs, mut unread) = (Vec::new(), Vec::new());
    let said = |c: &str| if c.is_empty() { "blank".to_string() } else { his_words(c) };
    // The words above the headings, each of ours met once.
    let above: Vec<&(i64, String, bool)> = words.ours.iter().filter(|(at, ..)| *at < 0).collect();
    let mut met = vec![false; above.len()];
    let mut others = Vec::new();
    for his in &b.words {
        let found = (0..above.len()).find(|i| !met[*i] && (same(&above[*i].1, &his.words) || (above[*i].1 == request::SAYS && same(request::SAID_BEFORE, &his.words))));
        match found {
            Some(i) => met[i] = true,
            None => others.push(his),
        }
    }
    for his in others {
        match (0..above.len()).find(|i| !met[*i] && above[*i].0 == his.at) {
            Some(i) => {
                met[i] = true;
                differs.push(format!("their sheet {}, the job {}", said(&his.words), above[i].1));
            }
            None => unread.push(said(&his.words)),
        }
    }
    if !b.words.is_empty() {
        unread.extend((0..above.len()).filter(|i| !met[*i]).map(|i| format!("{GONE}: {}", above[i].1)));
    }
    unread.extend(b.unread.iter().cloned());
    for r in &b.rows {
        let Some(sheet) = &r.said else { continue };
        match asked.iter().find(|a| a.on == r.on && a.line == r.line) {
            Some(a) => {
                for (k, head) in export::BID_HEADINGS.iter().enumerate() {
                    // His price's own words and unit, where they are kept, are said on the row (`notes`).
                    if matches!(*head, "Quantity" | "Unit" | "Unit price" | "Amount") {
                        continue;
                    }
                    let Some(his) = sheet.get(*head) else { continue };
                    if !same(&a.cells[k], his) && !ours_since(words, a, head, his) {
                        differs.push(format!("{}, {}, {head}: their sheet {}, the job {}", where_of(asked, a), a.line, said(his), said(&a.cells[k])));
                    }
                }
                if r.quantity.is_none() && a.quantity.is_none() && !one_unit(&a.unit, &r.unit) {
                    differs.push(format!("{}, {}, Unit: their sheet {}, the job {}", where_of(asked, a), a.line, said(&r.unit), said(&a.unit)));
                }
            }
            None => {
                // Named as his sheet names it, where the job no longer can.
                let cell = |r: &BidRow, head: &str| r.said.as_ref().and_then(|s| s.get(head)).cloned().unwrap_or_default();
                let two = |w: &str| asked.iter().any(|a| a.line == r.line && same(&a.cells[WHERE], w)) || b.rows.iter().any(|o| o.on != r.on && o.line == r.line && same(&cell(o, "Where"), w));
                let name = match sheet.get("Where").filter(|w| !w.is_empty()) {
                    Some(w) => match Some(cell(r, "Level")).filter(|l| !l.is_empty() && two(w)) {
                        Some(level) => format!("{w}, {level}: {}", r.line),
                        None => format!("{w}: {}", r.line),
                    },
                    None => named(est, asked, &r.on, &r.line),
                };
                if let Some(his) = sheet.get("Scope").filter(|his| !same(&r.line, his)) {
                    unread.push(format!("{name}, Scope: {}", said(his)));
                }
                if r.amount.is_none() && !r.excluded && !b.lump && r.out.is_empty() && !of_nothing(est, r) {
                    unread.push(format!("{name}: a row the job no longer asks for"));
                }
            }
        }
    }
    (differs, unread)
}

fn against(est: &Estimate, laid: &(Words, Vec<Asked>), b: &Bid, most: usize) -> Against {
    let asked = &laid.1;
    // A bid saved before keeps no row as he had it: it was compared once, when read.
    let kept = !b.words.is_empty();
    let of = |r: &BidRow| asked.iter().find(|a| a.on == r.on && a.line == r.line);
    let name = |r: &BidRow| named(est, asked, &r.on, &r.line);
    let on_sheet = |r: &BidRow| !kept || r.said.is_some();
    let priced_of = |a: &Asked| b.rows.iter().any(|r| r.on == a.on && r.line == a.line && r.amount.is_some());
    // A row the job has asked for since, or that was never on his sheet: no one Total covers it.
    let absent: Vec<&Asked> = asked.iter().filter(|a| !a.nothing && !b.rows.iter().any(|r| r.on == a.on && r.line == a.line && on_sheet(r))).collect();
    let lump = if kept { b.lump } else { b.whole };
    let not_priced: Vec<String> = if kept && b.lump { absent.clone() } else { asked.iter().filter(|a| !a.nothing && !priced_of(a)).collect() }.iter().map(|a| named(est, asked, &a.on, &a.line)).collect();
    let free = b.rows.iter().filter(|r| is_free(r)).count();
    let priced: Vec<&BidRow> = b.rows.iter().filter(|r| is_priced(r)).collect();
    let mut why: Vec<String> = Vec::new();
    // One Total for the whole request (call 451). A lump sum is said once, not as every row Not priced (call 468).
    let short = if kept && b.lump {
        absent.len()
    } else if b.whole && !kept {
        asked.iter().filter(|a| !a.nothing && !b.rows.iter().any(|r| r.on == a.on && r.line == a.line)).count()
    } else {
        not_priced.len()
    };
    if short > 0 {
        why.push(format!("{} Not priced", so_many(short, "row")));
    }
    if free > 0 {
        why.push(format!("{} at no charge", so_many(free, "row")));
    }
    let out: Vec<String> = b.rows.iter().filter(|r| !r.out.is_empty()).map(|r| format!("{} ({})", name(r), r.out)).collect();
    if !out.is_empty() {
        let how = if b.rows.iter().any(|r| r.out == "in white text") { "struck through, hidden or in white text" } else { "struck through or hidden" };
        why.push(format!("{} {how}, not counted: {}", so_many(out.len(), "row"), some(&out, most)));
    }
    // A row priced by a unit that is no measure of ours is not priced, and says so (call 481).
    let by_unit = |r: &BidRow| r.amount.is_none() && !r.excluded && r.said.as_ref().is_some_and(|s| s.contains_key("Unit") && s.contains_key("Unit price"));
    let others: Vec<String> = b
        .rows
        .iter()
        .filter(|r| by_unit(r))
        .filter_map(|r| {
            let s = r.said.as_ref()?;
            Some(format!("{}: their {} per {}, and the job has {}", name(r), as_priced(&s["Unit price"]), s["Unit"], of(r).map_or(r.unit.as_str(), |a| a.unit.as_str())))
        })
        .collect();
    if !others.is_empty() {
        why.push(format!("{} priced per another unit: {}", so_many(others.len(), "row"), some(&others, most)));
    }
    let said = |q: Option<f64>, unit: &str| q.map(|q| format!("{} {unit}", num(q)).trim_end().to_string()).unwrap_or_else(|| "no quantity".into());
    let (mut changed, mut units): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    for r in b.rows.iter().filter(|r| on_sheet(r) && !by_unit(r)) {
        let Some(a) = of(r) else { continue };
        if as_asked(a, r.quantity, &r.unit) || (kept && a.quantity.is_none() && r.quantity.is_none()) {
            continue;
        }
        if as_asked(a, r.quantity, &a.unit) {
            // The quantity is the job's, and the unit is not (call 499).
            let his = if r.unit.is_empty() { "their sheet has none".to_string() } else { format!("their sheet says {}", r.unit) };
            units.push(format!("{}: the job has {}; {his}", name(r), a.unit));
        } else {
            changed.push(format!("{}: the job has {}; their sheet says {}", name(r), said(a.quantity, &a.unit), said(r.quantity, &r.unit)));
        }
    }
    if !changed.is_empty() {
        why.push(format!("{} not at the job's quantity: {}", so_many(changed.len(), "row"), some(&changed, most)));
    }
    if !units.is_empty() {
        why.push(format!("{} not in the job's unit: {}", so_many(units.len(), "row"), some(&units, most)));
    }
    // An amount under a heading of his own that his price does not come to (call 499): the amount is his, and both are said.
    let two: Vec<String> = b
        .rows
        .iter()
        .filter_map(|r| {
            let (p, a, q) = (two_figures(r)?, r.amount?, r.quantity?);
            Some(format!("{}: {} at {} is {}, and they wrote {}", name(r), said(r.quantity, &r.unit), a_price(p), money(cents(p * q)), money(a)))
        })
        .collect();
    if !two.is_empty() {
        why.push(format!("{} at two figures: {}", so_many(two.len(), "row"), some(&two, most)));
    }
    let gone: Vec<String> = b.rows.iter().filter(|r| on_sheet(r) && (r.amount.is_some() || lump) && of(r).is_none() && !of_nothing(est, r)).map(name).collect();
    if !gone.is_empty() {
        why.push(format!("{} the job no longer asks for: {}", so_many(gone.len(), "row"), some(&gone, most)));
    }
    // His own rows are in his bid; an alternate is offered beside it (call 481).
    let mine: Vec<&BidOwn> = b.own.iter().filter(|o| !is_alternate(&o.words)).collect();
    for (more, what) in [(true, ""), (false, "deduct of ")] {
        let rows: Vec<&&BidOwn> = mine.iter().filter(|o| (o.amount > 0.0) == more).collect();
        if !rows.is_empty() {
            let words: Vec<String> = rows.iter().map(|o| o.words.clone()).collect();
            let figure = cents(rows.iter().map(|o| o.amount).sum::<f64>().abs());
            why.push(format!("{what}{} on {} of their own: {}", money(figure), so_many(rows.len(), "row"), some(&words, most)));
        }
    }
    // His Total is set against every row he priced, his own with ours; with no Total his bid is those rows (call 542).
    if let Some((t, total)) = b.total.as_ref().and_then(|t| Some((t, t.value?))) {
        let asks = Asks::of(b);
        if kept && asks.more.1 > 0 && !t.source.ends_with(THEIR_TOTAL) {
            if !adds_up(total, asks.sum(), asks.rows()) {
                why.push("read before rows of their own were in a bid's figure: bring their sheet in again".into());
            }
        } else if !priced.is_empty() && !adds_up(total, asks.sum(), asks.rows()) {
            why.push(format!("their Total is {}; their rows come to {}", money(total), money(asks.sum())));
        }
    }
    let left: Vec<String> = [b.excludes.clone()].into_iter().filter(|w| !leaves_nothing_out(w)).chain(b.rows.iter().filter(|r| r.excluded).map(name)).collect();
    if !left.is_empty() {
        why.push(format!("excludes: {}", some(&left, most.saturating_add(1))));
    }
    if kept && more_than_a_name(&b.by) {
        why.push(format!("Bid by holds more than a name: {}", b.by.split_whitespace().collect::<Vec<_>>().join(" ")));
    }
    let (differs, unread) = if kept { differing(est, laid, b) } else { (Vec::new(), b.unread.clone()) };
    if !differs.is_empty() {
        why.push(format!("differs from the job now: {}", some(&differs, most)));
    }
    if !unread.is_empty() {
        why.push(format!("{} on their sheet not read: {}", so_many(unread.len(), "thing"), some(&unread, most)));
    }
    // What he bid on that we have no figure for (call 462 A9): each row he priced, or every row under one Total.
    let figured = |r: &BidRow| est.lines.iter().find(|l| l.path == r.on && l.description == r.line && l.amount.value.is_some());
    let covered = lump && absent.is_empty();
    let nothing: Vec<String> = b.rows.iter().filter(|r| (is_priced(r) || (lump && on_sheet(r))) && of(r).is_some_and(|a| !a.nothing) && figured(r).is_none()).map(name).collect();
    if !nothing.is_empty() {
        why.push(format!("{} {} nothing of ours to compare with: {}", so_many(nothing.len(), "row"), if nothing.len() == 1 { "has" } else { "have" }, some(&nothing, most)));
    }
    // Only the rows both sides have a figure for: like with like.
    let pairs: Vec<(f64, &SheetLine)> = priced
        .iter()
        .filter(|r| of(r).is_some())
        .filter_map(|r| Some((r.amount?, figured(r)?)))
        .collect();
    // Those the job no longer asks for; one it asks for with no figure is a reason of its own above.
    let alone = priced.iter().filter(|r| of(r).is_none()).count();
    let rows = if pairs.is_empty() && lump && kept {
        "one Total for the whole, and no row priced by itself".into()
    } else if pairs.is_empty() {
        "no priced row of theirs to set against the Estimate".into()
    } else {
        let his = cents(pairs.iter().map(|(a, _)| a).sum());
        let ours = cents(pairs.iter().filter_map(|(_, l)| l.amount.value).sum());
        let status = pairs.iter().map(|(_, l)| crate::sure::sum_sure(l.sure())).max().unwrap_or(Status::Unknown);
        let one = pairs.len() == 1;
        format!(
            "their {}priced {} {} to {}, the Estimate for {} {}{}: {}{}",
            if one { String::new() } else { format!("{} ", pairs.len()) },
            if one { "row" } else { "rows" },
            if one { "comes" } else { "come" },
            money(his),
            if one { "that same row" } else { "those same rows" },
            status.flag().trim(),
            money(ours),
            apart(his, ours),
            if alone > 0 { format!(" ({} more of theirs with no figure of ours beside {})", alone, if alone == 1 { "it" } else { "them" }) } else { String::new() }
        )
    };
    Against { not_priced, free, why, rows, lump: covered && kept }
}

/// What is said on a bid's own row, like for like or not (call 468): a row priced under one twentieth of ours, an Amount
/// given to the dollar, and a Total half the Estimate or twice it.
fn notes(est: &Estimate, laid: &(Words, Vec<Asked>), b: &Bid, set: &Against, own: &Ours) -> Vec<String> {
    let mut out = Vec::new();
    if b.words.is_empty() {
        return out;
    }
    // A second total under another name: both figures, and which the bid is taken at.
    if let Some(t) = b.total.as_ref().and_then(|t| t.value) {
        for words in &b.unread {
            let lower = words.to_lowercase();
            let Some(name) = OTHER_TOTALS.iter().find(|n| lower.starts_with(**n)) else { continue };
            let Some((called, typed)) = words.split_at_checked(name.len()) else { continue };
            if let Ok(Some(x)) = figure(typed, "") {
                if (x - t).abs() > 0.001 {
                    out.push(format!("their Total says {} and their {} {}: taken at {}", money(t), called.trim_end_matches(':'), money(x), money(t)));
                }
            }
        }
    }
    for o in b.own.iter().filter(|o| is_alternate(&o.words)) {
        out.push(format!("alternate, not in their bid: {}, {}", o.words, money(o.amount)));
    }
    // A sum of his own that is not the sum of his rows (call 499): it marks nothing, and it is said.
    for s in &b.sums {
        out.push(format!("{}: their sheet says {}, and the rows above it come to {}", s.words, money(s.amount), money(s.rows)));
    }
    for (i, r) in b.rows.iter().enumerate() {
        let Some(said) = &r.said else { continue };
        let name = || named(est, &laid.1, &r.on, &r.line);
        match (said.get("Unit"), said.get("Unit price")) {
            (Some(unit), Some(price)) => match r.unit_price {
                Some(p) => out.push(format!("{}: their {} per {unit} is {} per {}", name(), as_priced(price), a_price(p), r.unit)),
                None if r.amount.is_some() => out.push(format!("{}: they wrote {unit} on the Unit; their Amount stands", name())),
                None => {}
            },
            (Some(unit), None) => out.push(format!("{}: they wrote {unit} on the Unit; their Amount stands", name())),
            (None, Some(typed)) if lump_of(typed).is_some() => out.push(format!("{}: {typed} is their Amount for the row", name())),
            (None, Some(_)) if two_figures(r).is_some() => {}
            _ => {
                if let Some(word) = ["Unit price", "Amount", "Quantity"].iter().find_map(|h| said.get(*h)) {
                    let how = if r.excluded {
                        "left out".to_string()
                    } else if is_left_open(&as_a_word(word)) {
                        if r.amount.is_some() { "their price stands" } else { "Not priced" }.to_string()
                    } else {
                        match covered_by(&b.rows, i) {
                            None => "nothing priced above it".into(),
                            Some(j) if !as_a_word(word).ends_with("above") && !(j < i && (j + 1..i).all(|k| covered_word(&b.rows[k]).is_some())) => format!("in {}", named(est, &laid.1, &b.rows[j].on, &b.rows[j].line)),
                            Some(_) => "in the row above".into(),
                        }
                    };
                    out.push(format!("{}: they wrote \"{word}\": {how}", name()));
                }
            }
        }
    }
    let (mut low, mut dollars) = (Vec::new(), Vec::new());
    for r in b.rows.iter().filter(|r| is_priced(r)) {
        let line = est.lines.iter().find(|l| l.path == r.on && l.description == r.line);
        if let (Some(a), Some(v)) = (r.amount, line.and_then(|l| l.amount.value)) {
            if a < v / 20.0 {
                let status = line.map(|l| l.amount.status.flag().trim()).unwrap_or("");
                low.push(format!("{}, {} against {status}{}", named(est, &laid.1, &r.on, &r.line), money(a), money(v)));
            }
        }
        if let (Some(p), Some(a), Some(q)) = (r.unit_price, r.amount, r.quantity) {
            if (cents(p * q) - a).abs() > 0.011 {
                dollars.push(format!("{}: their Amount {} is {} to the dollar", named(est, &laid.1, &r.on, &r.line), money(a), money(cents(p * q))));
            }
        }
    }
    out.extend(low.into_iter().map(|l| format!("next to nothing: {l}")));
    out.extend(dollars);
    if let n @ 1.. = less_sure(laid, b) {
        out.push(format!("{} {} marked less sure now than on their sheet", so_many(n, "row"), if n == 1 { "is" } else { "are" }));
    }
    // Said only of like for like (call 462 A9).
    if let (Some(t), Some(v), true) = (b.total.as_ref().and_then(|t| t.value), own.value.filter(|v| *v > 0.0), set.why.is_empty()) {
        if t >= v * 2.0 {
            out.push("their bid is twice the Estimate or more: check what it covers".into());
        } else if t * 2.0 <= v {
            out.push("their bid is half the Estimate or less: check what it covers".into());
        }
    }
    out
}

/// His price as he typed it, with its dollar sign where it is a figure.
fn as_priced(typed: &str) -> String {
    figure(typed, "").ok().flatten().map_or_else(|| typed.to_string(), a_price)
}

/// A lump sum written where a unit price is asked, "LS 400", "400 LS", "400/LS": the figure.
fn lump_of(cell: &str) -> Option<String> {
    let lower = cell.trim().to_ascii_lowercase();
    let bare = lower.strip_prefix("ls ").or_else(|| lower.strip_suffix(" ls")).or_else(|| lower.strip_suffix("/ls"))?.trim();
    matches!(figure(bare, ""), Ok(Some(_))).then(|| bare.to_string())
}

/// Whether a Total is the sum of so many rows, to a cent a row: a spreadsheet adds what it does not show (call 449 point 5).
fn adds_up(total: f64, sum: f64, rows: usize) -> bool {
    (total - sum).abs() <= 0.01 * rows as f64 + 0.001
}

/// A day typed in a workbook comes back as its day number: written as the day it is. Words are left as he wrote them.
fn his_words(cell: &str) -> String {
    let cell = cell.trim();
    // Some programs keep the day written out, with an hour after it.
    if let Some((day, _)) = cell.strip_prefix("a date or a time (").and_then(|s| s.strip_suffix(')')).and_then(|s| s.split_once('T')).filter(|(day, _)| a_date(day)) {
        return day.to_string();
    }
    let Some(n) = cell.strip_prefix("a date or a time (day ").and_then(|s| s.strip_suffix(')')).and_then(|d| d.parse::<f64>().ok()) else { return cell.to_string() };
    // A workbook counts days from the 30th of December 1899: the 1st of March 1900 is day 61.
    let (mut left, mut year, mut month) = (n.floor() as i64 - 61, 1900i64, 3usize);
    if !(0..3_000_000).contains(&left) {
        return cell.to_string();
    }
    loop {
        let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
        let long = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1];
        if left < long {
            return format!("{year:04}-{month:02}-{:02}", left + 1);
        }
        left -= long;
        (year, month) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    }
}

/// What the request was cut to, from the row above its headings that says it.
fn scope_of(above: &[Vec<String>]) -> Result<BidScope, String> {
    let said = above.iter().flatten().find_map(|c| c.trim().strip_prefix(export::BID_SCOPE)).map(str::trim).ok_or("the sheet does not say what the request was cut to (\"Scope: ...\", above the headings): write the request again (export subcontractor) and send that one")?;
    if let Some(name) = said.strip_prefix("system ") {
        return Ok(BidScope::System(name.trim().to_string()));
    }
    if let Some(class) = said.strip_prefix("cost type ") {
        return Ok(BidScope::Class(Class::parse(class)?));
    }
    if said.contains("; system ") {
        return Err("this request was cut to a division and a system, and a bid stands on one of them: write the request again for the one or the other".into());
    }
    if let Some(trade) = crate::page::a_trade(said) {
        return Ok(BidScope::System(trade.into()));
    }
    Division::parse(said.split(',').next().unwrap_or(said)).map(BidScope::Division).map_err(|why| format!("the sheet's scope, {said:?}: {why}"))
}

/// What a request was cut to, by the rows it has (call 499): of the division, the system and the cost type they all share, the
/// one with the fewest lines his sheet does not have. None where they share none.
fn scope_by_rows(job: &mut Job, est: &Estimate, on: &[(String, String)]) -> Option<BidScope> {
    let lines: Vec<&SheetLine> = est.lines.iter().filter(|l| !l.off && on.iter().any(|(path, line)| l.path == *path && straight(&l.description) == straight(line))).collect();
    let first = lines.first()?;
    // A fixture is on every system it is piped to (contract 499P): each of them could be what the request was cut to.
    let systems: Vec<BidScope> = Systems::of(job).all_on(&first.path).iter().cloned().map(BidScope::System).collect();
    let trades = [crate::page::PLUMBING, crate::page::HVAC].into_iter().filter(|t| first.division == Some(Division::Mechanical) && crate::page::is_of_trade(job, &first.path, t)).map(|t| BidScope::System(t.into())).collect::<Vec<_>>();
    let could = first.division.map(BidScope::Division).into_iter().chain(systems).chain(trades).chain((first.class == Some(Class::Subcontract)).then_some(BidScope::Class(Class::Subcontract)));
    // One that asks for every row; else, for a request sent before a fixture was priced once, one whose things they are on.
    let could: Vec<BidScope> = could.collect();
    for of in [scope_lines, lines_on] {
        let mut best: Option<(usize, BidScope)> = None;
        for scope in &could {
            let of_it = of(job, est, scope);
            let holds = lines.iter().all(|l| of_it.iter().any(|x| std::ptr::eq(*x, *l)));
            if holds && best.as_ref().is_none_or(|(n, _)| of_it.len() < *n) {
                best = Some((of_it.len(), scope.clone()));
            }
        }
        if let Some((_, scope)) = best {
            return Some(scope);
        }
    }
    None
}

/// A quantity with the row's own unit beside it, "216 SF", as the number.
fn without_its_unit(cell: &str, unit: &str) -> String {
    let c = cell.trim();
    match c.find(|c: char| c.is_ascii_alphabetic()) {
        Some(i) if c[..i].bytes().any(|b| b.is_ascii_digit()) && one_unit(c[i..].trim().trim_end_matches('.'), unit) => c[..i].trim().to_string(),
        _ => c.to_string(),
    }
}

/// A bid request come back (call 440 point 3), read and kept on the job as `from`'s bid. `rows` are the sheet's, `numbers`
/// the number each has in its file, `unsaved` the cells that hold a formula with no figure saved, `sheet` the file's name. All
/// of it or none of it: a refusal leaves the job as it was. A second bid from one name on one scope takes the first's place.
pub fn bring(job: &mut Job, rows: &[Vec<String>], numbers: &[usize], unsaved: &[(usize, usize)], from: &str, sheet: &str) -> Result<Brought, String> {
    bring_with(job, rows, numbers, unsaved, &Beside::default(), &Shown::default(), from, sheet)
}

/// What his file holds beside the sheet that was read, each in words: what is not read, and what he lists as left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Beside {
    pub unread: Vec<String>,
    pub excluded: Vec<String>,
}

/// What another tab of his workbook holds: every row with words, with its tab (call 481). On a tab, or under a heading,
/// named for exclusions, qualifications, clarifications or notes, the rows are what he leaves out.
pub fn tab_said(name: &str, rows: &[Vec<String>]) -> Beside {
    let mut out = Beside::default();
    let mut excluding = names_exclusions(name);
    let mut heading: Option<String> = None;
    for r in rows {
        let cells: Vec<String> = r.iter().filter(|c| !c.trim().is_empty()).map(|c| his_words(c)).collect();
        if cells.is_empty() {
            continue;
        }
        let said = format!("tab {name}: {}", cells.join(" "));
        if cells.len() == 1 && heads_exclusions(&cells[0]) {
            excluding = true;
            heading = Some(said);
        } else if !excluding {
            out.unread.push(said);
        } else if !leaves_nothing_out(&cells.join(" ")) {
            out.excluded.push(said);
        }
    }
    // A heading with nothing under it is still his words.
    if out.excluded.is_empty() {
        out.unread.extend(heading);
    }
    out
}

/// `bring`, with what his file holds beside the sheet, each in words (`tab_said`): none of it is read, and all of it is kept
/// unread (call 454); and with what the workbook shows of the sheet's cells (call 468).
#[allow(clippy::too_many_arguments)]
pub fn bring_with(job: &mut Job, rows: &[Vec<String>], numbers: &[usize], unsaved: &[(usize, usize)], beside_it: &Beside, shown: &Shown, from: &str, sheet: &str) -> Result<Brought, String> {
    let from = from.trim();
    if from.is_empty() {
        return Err("say whose bid it is: --from \"<name>\"".into());
    }
    let sheet = sheet.rsplit(['/', '\\']).next().unwrap_or(sheet).to_string();
    let head = head_of(rows).ok_or("this sheet has no Ref column: it is not a bid request this program wrote (export subcontractor)")?;
    let column = |name: &str| rows[head].iter().position(|c| heading(c) == name);
    let at_ref = column("ref").unwrap_or(0);
    let (at_where, at_scope, at_quantity, at_unit) = (column("where"), column("scope"), column("quantity"), column("unit"));
    let (at_price, at_amount) = renamed(&rows[head], column);
    let cell = |r: &[String], at: Option<usize>| at.and_then(|i| r.get(i)).map(|c| c.trim().to_string()).unwrap_or_default();
    let number = |i: usize| numbers.get(i).copied().unwrap_or(i + 1);
    let held = |i: usize, at: Option<usize>| at.is_some_and(|at| unsaved.contains(&(number(i), at)));
    let est = view::estimate(job);
    let things = crate::names_out::Names::of(job);
    let (mut found, mut lost) = refs_found(&est, &things, rows, numbers, head, at_ref)?;
    let rows = &found[..];
    // A sheet whose rows above the headings are gone says its scope by its rows (call 499).
    let (scope, by_rows) = match scope_of(&rows[..head]) {
        Ok(scope) => (scope, false),
        Err(why) if !rows[..head].iter().flatten().any(|c| c.trim().starts_with(export::BID_SCOPE)) => {
            let on: Vec<(String, String)> = rows[head + 1..].iter().filter_map(|r| his_ref(r.get(at_ref)?)).map(|(on, line)| (things.path(&on), line)).collect();
            (scope_by_rows(job, &est, &on).ok_or(why)?, true)
        }
        Err(why) => return Err(why),
    };

    let mut bid = Bid { from: from.to_string(), scope: scope.clone(), status: BidStatus::Submitted, decided: None, carried: false, total: None, rows: Vec::new(), own: Vec::new(), sums: Vec::new(), unread: Vec::new(), whole: false, words: Vec::new(), lump: false, includes: String::new(), excludes: String::new(), good_until: String::new(), by: String::new(), dated: String::new(), sheet };
    // What is said of a row, under the figures; and each row's name as the sheet has it.
    let mut said: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut at_row: Vec<usize> = Vec::new();
    let mut his_total: Option<f64> = None;
    let mut lump: Option<f64> = None;
    let mut under = false;
    let mut laid = laid_out(job, &scope);
    let (lines, asked) = (&mut laid.0, &laid.1);
    // The columns that are the request's: the first under each of its headings. Any other is his own (call 454).
    let columns: Vec<Option<usize>> = export::BID_HEADINGS.iter().map(|h| match *h { "Unit price" => at_price, "Amount" => at_amount, h => column(&plain(h)) }).collect();
    let our_columns: Vec<usize> = columns.iter().flatten().copied().collect();
    // The request's own cells with letters lost on the way are ours, and the reply says so (contract 501F).
    for (i, r) in found.iter_mut().enumerate().skip(head + 1) {
        let Some(a) = r.get(at_ref).and_then(|c| his_ref(c)).and_then(|(on, line)| { let on = things.path(&on); asked.iter().find(|a| a.on == on && a.line == line) }) else { continue };
        for (k, at) in columns.iter().enumerate().filter_map(|(k, c)| c.map(|c| (k, c))) {
            if let Some(cell) = r.get_mut(at).filter(|c| request::lost_letters(&a.cells[k], c)) {
                cell.clone_from(&a.cells[k]);
                if k == WHERE || k == SCOPE {
                    lost.insert(i);
                }
            }
        }
    }
    let rows = &found[..];
    // The Ref of a row of ours, its line as the job has it where only its quotes were curled.
    let ref_of = |cell: &str| -> Option<(String, String)> {
        let (on, line) = his_ref(cell)?;
        let path = things.path(&on);
        let ours = asked.iter().find(|a| a.on == path && a.line == line).or_else(|| asked.iter().find(|a| a.on == path && straight(&a.line) == straight(&line))).or_else(|| asked.iter().find(|a| a.on == path && request::same_line(&a.line, &line)));
        Some((on, ours.map_or(line, |a| a.line.clone())))
    };
    // A request written before call 464 names each thing by its place in the file.
    let written_before = rows[head + 1..].iter().filter_map(|r| his_ref(r.get(at_ref)?)).any(|(on, _)| things.path(&on) == on && things.number(&on) != on);
    // What he wrote where the reading has no place for it is kept in his words (call 451 point 2); a column he numbered his
    // rows in is not words.
    let numbered = numbered_columns(rows, numbers, head, at_ref, &our_columns);
    let has = |r: &[String], i: usize| !numbered.contains(&i) && r.get(i).is_some_and(|c| !c.trim().is_empty());
    let words = |r: &[String]| (0..r.len()).filter(|i| has(r, *i)).map(|i| his_words(&r[i])).collect::<Vec<_>>().join(" ");
    let from_head = |i: usize| number(i) as i64 - number(head) as i64;
    for (at, r) in rows[..head].iter().enumerate() {
        for i in (0..r.len()).filter(|i| has(r, *i)) {
            bid.words.push(BidWord { at: from_head(at), words: r[i].trim().to_string() });
        }
    }
    if !lost.is_empty() {
        let named: Vec<String> = lost.iter().filter_map(|i| his_ref(&rows[*i][at_ref])).map(|(on, line)| named(&est, asked, &things.path(&on), &line)).collect();
        let how = if lost.len() == 1 { "1 row's name was changed in transit, and is read as ours".to_string() } else { format!("{} rows' names were changed in transit, and are read as ours", lost.len()) };
        said.push(format!("{how}: {}", some(&named, 6)));
    }
    if by_rows {
        said.push(format!("the sheet does not say its scope: taken as {}, by its rows", scope.said()));
        // With nothing above the headings, the scope his rows say stands there, so that the bid is set against the job each time.
        if bid.words.is_empty() {
            bid.words.push(BidWord { at: -1, words: format!("{}{}", export::BID_SCOPE, scope.said()) });
        }
    }
    for (at, name) in [(at_price, "Unit price"), (at_amount, "Amount")] {
        if let Some(own) = at.map(|at| rows[head][at].trim()).filter(|h| heading(h) != plain(name)) {
            said.push(format!("their heading \"{own}\" read as {name}"));
        }
    }
    // A figure as the workbook shows it: words or another currency beside it stop, and so does a thousands mark that reads as
    // cents (call 468).
    let shows = |i: usize, at: usize, unit: &str| -> Result<(), String> {
        if let Some(what) = shown.formats.get(&(number(i), at)).and_then(|f| format_shows(f, unit)) {
            return Err(format!("its cell shows {what} beside the figure in the workbook: write the figure plainly, in dollars"));
        }
        Ok(())
    };
    let thousands = |i: usize, at: usize, cell: &str| -> Result<(), String> {
        if !shown.figures.contains(&(number(i), at)) && three_decimals(cell) {
            return Err(format!("{:?} has three decimals: write thousands as 1,100 or 1100, and cents with two", cell.trim()));
        }
        Ok(())
    };
    // How a row is shown where it is not to be counted.
    // Of a row of ours the price cells are what must be seen; of any other row, every figure.
    let unseen = |i: usize| -> bool {
        let ours = rows[i].get(at_ref).is_some_and(|c| his_ref(c).is_some());
        (0..rows[i].len()).any(|at| {
            has(&rows[i], at) && shown.white.contains(&(number(i), at)) && (Some(at) == at_price || Some(at) == at_amount || (!ours && matches!(figure(&rows[i][at], ""), Ok(Some(_)))))
        })
    };
    let out_of = |i: usize| -> &str {
        if shown.hidden.contains(&number(i)) {
            "hidden"
        } else if (0..rows[i].len()).any(|at| has(&rows[i], at) && shown.struck.contains(&(number(i), at))) {
            "struck through"
        } else if unseen(i) {
            "in white text"
        } else {
            ""
        }
    };
    // Some of a price struck through: which figure he means is not ours to pick. Some of any other words: they are said.
    let mut struck_words: Vec<String> = Vec::new();
    for ((row, at), words) in &shown.part_struck {
        let Some(i) = (0..rows.len()).find(|i| number(*i) == *row) else { continue };
        let of_ours = rows[i].get(at_ref).is_some_and(|c| his_ref(c).is_some());
        let price = Some(*at) == at_price || Some(*at) == at_amount;
        if i > head && (price || (!of_ours && matches!(plain(&cell(&rows[i], Some(at_ref))).as_str(), "total" | "lump sum" | "base bid" | "total bid") && *at != at_ref)) {
            return Err(format!("row {row}: a price is partly struck through: write the price alone"));
        }
        struck_words.push(format!("row {row} struck through: {words}"));
    }
    for (at, what) in [(at_price, "Unit price"), (at_amount, "Amount")] {
        if at.is_some_and(|at| shown.hidden_columns.contains(&at) && rows[head + 1..].iter().any(|r| has(r, at))) {
            struck_words.push(format!("the {what} column is hidden in the workbook: read as it stands"));
        }
    }
    // A heading of his own is words too, but over a column whose cells are said with it.
    let of_a_row = |r: &[String]| r.get(at_ref).is_some_and(|c| his_ref(c).is_some());
    for (i, h) in rows[head].iter().enumerate().filter(|(i, h)| !h.trim().is_empty() && !our_columns.contains(i)) {
        let said_below = rows[head + 1..].iter().any(|r| of_a_row(r) && has(r, i));
        if !(said_below || numbered.contains(&i) && heads_numbers(h)) {
            bid.unread.push(his_words(h));
        }
    }
    // Level and Size (contract 469Y) say where a row is and what size; a request sent before them has neither, and a bid on
    // it is like for like: nothing priced is read from them, so their absence is not said as a column taken out.
    for (k, _) in columns.iter().enumerate().filter(|(k, c)| c.is_none() && !matches!(export::BID_HEADINGS[*k], "Level" | "Size")) {
        // Written over: his own heading in its place is said.
        if rows[head].get(at_ref + k).is_none_or(|h| h.trim().is_empty() || our_columns.contains(&(at_ref + k))) {
            bid.unread.push(format!("{GONE}: the {} column", export::BID_HEADINGS[k]));
        }
    }
    let mut touched = false;
    let mut excluding = false;
    // Whether he answered anything at all in the price cells; the headings of his own his figures stand under; and where his
    // last sum of rows stood (call 499).
    let mut answered = false;
    let mut elsewhere: BTreeSet<usize> = BTreeSet::new();
    let mut summed = (0usize, 0usize);
    for (i, r) in rows.iter().enumerate().skip(head + 1) {
        let n = number(i);
        let first = cell(r, Some(at_ref));
        // The word a row begins with, in the Ref column or in the first cell he filled: a column may stand before ours.
        let lead = (0..r.len()).find(|i| has(r, *i)).unwrap_or(at_ref);
        let places = [at_ref, lead];
        let ours = |i: usize| our_columns.contains(&i);
        let beside_at = |at: usize| -> Vec<usize> {
            let after: Vec<usize> = (at + 1..r.len()).filter(|i| has(r, *i)).collect();
            if after.is_empty() { (0..at.min(r.len())).filter(|i| has(r, *i) && ours(*i)).collect() } else { after }
        };
        let beside = |at: usize| -> Vec<String> { beside_at(at).into_iter().map(|i| his_words(&r[i])).collect() };
        // The cells of a row but for those read, each with what it stands beside.
        let stray = |name: &str, read: &[usize]| -> Vec<String> { (0..r.len()).filter(|i| has(r, *i) && !read.contains(i)).map(|i| format!("{name}: {}", his_words(&r[i]))).collect() };
        if let Some(at) = places.into_iter().find(|at| matches!(plain(&cell(r, Some(*at))).as_str(), "lump sum" | "base bid" | "total bid")) {
            let figures: Vec<f64> = beside(at).iter().filter_map(|c| figure(c, "").ok().flatten()).collect();
            let what = cell(r, Some(at));
            if !out_of(i).is_empty() {
                bid.unread.push(format!("{what} {}, not counted: {}", out_of(i), beside(at).join(" ")));
                continue;
            }
            for j in beside_at(at) {
                if matches!(figure(&r[j], ""), Ok(Some(_))) {
                    shows(i, j, "").and_then(|_| thousands(i, j, &r[j])).map_err(|why| format!("row {n}: their {what}, {why}"))?;
                }
            }
            match figures.as_slice() {
                [] if unsaved.iter().any(|(row, _)| *row == n) => return Err(format!("row {n}: their {what} is a formula with no figure saved: open the workbook, save it, and bring it in again")),
                [] => {
                    bid.unread.push(words(r));
                    continue;
                }
                [one] if lump.is_none_or(|was| was == *one) => lump = Some(*one),
                [one] => return Err(format!("row {n}: their {what} is {}, and a row above says {}: keep one", money(*one), money(lump.unwrap_or(0.0)))),
                _ => return Err(format!("row {n}: more than one figure for their {what}: keep one")),
            }
            let mut read: Vec<usize> = beside_at(at).into_iter().filter(|i| matches!(figure(&his_words(&r[*i]), ""), Ok(Some(_)))).collect();
            read.push(at);
            bid.unread.extend(stray(&what, &read));
            continue;
        }
        let word = places.into_iter().find_map(|at| {
            let typed = plain(&cell(r, Some(at)));
            // "Total Price", "Grand Total" and "Bid Total" are his Total (call 481).
            if OTHER_TOTALS.contains(&typed.as_str()) {
                let one_figure = || beside(at).iter().filter(|c| matches!(figure(c, ""), Ok(Some(_)))).count() == 1;
                return (!TOTALS_BY_A_FIGURE.contains(&typed.as_str()) || one_figure()).then_some((at, &"Total"));
            }
            export::BID_UNDER.iter().find(|w| typed == plain(w)).map(|w| (at, w))
        });
        if let Some((at, word)) = word {
            under = true;
            excluding = false;
            lines.take(word);
            let mut read = beside_at(at);
            read.push(at);
            bid.unread.extend(stray(word, &read));
            let beside = beside(at);
            // One cell of it is kept, the first that is what was asked for; the rest is not read (call 454).
            let mut one = |kept: &mut String, asked_for: fn(&str) -> bool| {
                for c in &beside {
                    if kept.is_empty() && asked_for(c) {
                        *kept = c.clone();
                    } else {
                        bid.unread.push(format!("{word}: {c}"));
                    }
                }
            };
            let also = |was: &str| [was.to_string(), beside.join("; ")].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("; ");
            match *word {
                "Total" => {
                    if unsaved.iter().any(|(row, i)| *row == n && *i != at) && beside.is_empty() {
                        return Err(format!("row {n}: their Total is a formula with no figure saved: open the workbook, save it, and bring it in again"));
                    }
                    if !out_of(i).is_empty() && !beside.is_empty() {
                        bid.unread.push(format!("Total {}, not counted: {}", out_of(i), beside.join(" ")));
                        continue;
                    }
                    for j in beside_at(at).into_iter().filter(|j| *j != at) {
                        shows(i, j, "").and_then(|_| thousands(i, j, &r[j])).map_err(|why| format!("row {n}: their Total, {why}"))?;
                    }
                    // Words beside one figure ("plus tax") are taken and said (call 481).
                    let (figures, others): (Vec<String>, Vec<String>) = beside.iter().map(|c| with_tax_apart(c)).fold((Vec::new(), Vec::new()), |mut both, (c, tax)| {
                        let is_figure = matches!(figure(&c, ""), Ok(Some(_)));
                        if is_figure { both.0.push(c) } else { both.1.push(c) }
                        both.1.extend(tax);
                        both
                    });
                    if figures.len() > 1 {
                        return Err(format!("row {n}: more than one figure for their Total: keep one"));
                    }
                    let typed = figures.first().or_else(|| others.first());
                    let total = match typed.map(|c| (as_a_word(c), figure(c, ""))) {
                        None => None,
                        Some((w, _)) if matches!(w.as_str(), "n/a" | "na" | "-" | "$-" | "$ -") => None,
                        Some((_, read)) => read.map_err(|why| format!("row {n}: their Total, {why}: write the number alone beside Total, and their words under Includes or Excludes"))?,
                    };
                    let said_beside = if figures.is_empty() { others.len().min(1) } else { 0 };
                    bid.unread.extend(others.iter().skip(said_beside).map(|w| format!("Total: {w}")));
                    // Under another name, beside a Total that says something else, it is said and not taken.
                    let another_name = OTHER_TOTALS.contains(&plain(&cell(r, Some(at))).as_str());
                    match (his_total, total) {
                        (Some(was), Some(now)) if another_name && (was - now).abs() > 0.001 => bid.unread.push(words(r)),
                        (Some(was), Some(now)) if (was - now).abs() > 0.001 => return Err(format!("row {n}: more than one figure for their Total: keep one")),
                        (was, now) => his_total = now.or(was),
                    }
                }
                "Includes" => bid.includes = also(&bid.includes),
                "Excludes" => bid.excludes = also(&bid.excludes),
                "Date" => one(&mut bid.dated, a_date),
                "Good until" => one(&mut bid.good_until, a_term),
                _ => one(&mut bid.by, |_| true),
            }
            continue;
        }
        if !(0..r.len()).any(|i| has(r, i)) {
            continue;
        }
        // A sum of his own rows is his arithmetic, and no row of his (call 499): by its word, wherever that stands, or a figure
        // with no words that is what the rows above it come to.
        if ref_of(&first).is_none() {
            let filled: Vec<usize> = (0..r.len()).filter(|i| has(r, *i)).collect();
            let is_figure = |i: &usize| matches!(figure(&r[*i], ""), Ok(Some(_)));
            let word = filled.iter().copied().find(|i| is_subtotal(&r[*i]));
            let typed = [at_amount, at_price].into_iter().flatten().find(|i| filled.contains(i) && is_figure(i)).or_else(|| filled.iter().copied().find(|i| Some(*i) != at_quantity && is_figure(i)));
            let amount = typed.and_then(|i| figure(&r[i], "").ok().flatten());
            let of = |rows: &[BidRow], own: &[BidOwn]| -> [(f64, usize); 2] {
                let ours: Vec<f64> = rows.iter().filter_map(|r| r.amount).collect();
                let his: Vec<f64> = own.iter().filter(|o| !is_alternate(&o.words)).map(|o| o.amount).collect();
                let sum: f64 = ours.iter().sum();
                [(cents(sum), ours.len()), (cents(sum + his.iter().sum::<f64>()), ours.len() + his.len())]
            };
            let (all, since) = (of(&bid.rows, &bid.own), of(&bid.rows[summed.0..], &bid.own[summed.1..]));
            // A cent a row, as his Total has (call 449 point 5): a spreadsheet adds what it does not show.
            let adds = amount.is_some_and(|x| all.iter().chain(&since).any(|(sum, n)| *n > 0 && adds_up(x, *sum, *n)));
            if word.is_some() || (adds && filled.iter().all(is_figure)) {
                if let (false, Some(x), "") = (adds, amount, out_of(i)) {
                    let called = word.filter(|i| at_price != Some(*i)).map_or("Subtotal".to_string(), |i| his_words(&r[i]));
                    bid.sums.push(BidSum { words: called.trim_end_matches(':').to_string(), amount: cents(x), rows: if since[0].1 > 0 { since[0].0 } else { all[0].0 } });
                    answered = true;
                }
                // What it leaves out is words of his, and so is anything beside it that is neither the request's nor a figure.
                if leaves_out(&words(r)) {
                    bid.unread.push(words(r));
                } else {
                    let name = word.map_or(String::new(), |i| his_words(&r[i]));
                    bid.unread.extend(filled.iter().filter(|i| Some(**i) != word && !our_columns.contains(i) && !is_figure(i)).map(|i| format!("{name}: {}", his_words(&r[*i]))));
                }
                summed = (bid.rows.len(), bid.own.len());
                continue;
            }
        }
        // An alternate by its name at the head of a row, the foot's own among them, its figure beside it or in its words (call
        // 542). One in the Where column with its figure under a price is a row of his own, below.
        let named_so = is_alternate(&r[lead]) && ref_of(&first).is_none();
        if named_so && !(excluding && first.is_empty()) && !(first.is_empty() && [at_amount, at_price].into_iter().flatten().any(|at| has(r, at))) {
            let label = r[lead].trim().trim_end_matches(':');
            lines.take(label);
            let beside: Vec<usize> = (0..r.len()).filter(|i| *i != lead && has(r, *i)).collect();
            if plain(label) == plain(export::BID_ALTERNATE) && leaves_nothing_out(&beside.iter().map(|i| his_words(&r[*i])).collect::<Vec<_>>().join(" ")) {
                continue;
            }
            if !out_of(i).is_empty() {
                bid.unread.push(format!("{label} {}, not counted: {}", out_of(i), words(r)));
                continue;
            }
            let read = |j: usize| under_zero(&r[j]).and_then(|c| figure(&c, "").ok().flatten()).map(|x| -x).or_else(|| figure(&r[j], "").ok().flatten());
            let at = |c: Option<usize>| c.filter(|j| beside.contains(j) && read(*j).is_some());
            let figures: Vec<usize> = beside.iter().copied().filter(|j| read(*j).is_some()).collect();
            let priced = at(at_amount).or(at(at_price));
            // Under a price, his quantity and unit say what it is of; anywhere else the figure is the one number of the row.
            let of_it: Vec<usize> = priced.into_iter().chain([at_quantity, at_unit, at_price].into_iter().flatten().filter(|j| priced.is_some() && beside.contains(j))).collect();
            let the_one = match figures.iter().filter(|j| !of_it.contains(j)).copied().collect::<Vec<_>>().as_slice() {
                [] => priced,
                [j] if priced.is_none() && !(Some(*j) == at_quantity && at_unit.is_some_and(|u| beside.contains(&u))) => Some(*j),
                _ => None,
            };
            let his: Vec<String> = beside.iter().filter(|j| Some(**j) != the_one && !of_it.contains(j)).map(|j| his_words(&r[*j]).trim_end_matches([',', ':', ';']).to_string()).collect();
            let amount = match the_one {
                Some(j) => {
                    shows(i, j, "").and_then(|_| thousands(i, j, &r[j])).map_err(|why| format!("row {n}: their {label}, {why}"))?;
                    let each = if priced.is_some() && at(at_amount).is_none() { at(at_quantity).and_then(read).unwrap_or(1.0) } else { 1.0 };
                    read(j).map(|x| x * each)
                }
                None if figures.is_empty() => {
                    let mut own: Vec<&str> = label.split_whitespace().skip(1).collect();
                    if own.first().is_some_and(|w| as_a_word(w.trim_end_matches(':')).trim_start_matches('#').parse::<u32>().is_ok()) {
                        own.remove(0);
                    }
                    in_its_words(&own.into_iter().map(str::to_string).chain([his.join(", ")]).collect::<Vec<_>>().join(" "))
                }
                None => None,
            };
            let Some(x) = amount.map(cents).filter(|x| *x != 0.0) else {
                bid.unread.push(words(r));
                continue;
            };
            let said = [label.to_string(), his.join(", ")].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(if label.contains(':') { ", " } else { ": " });
            bid.own.push(BidOwn { amount: if takes_off(&said) { -x.abs() } else { x }, words: said });
            continue;
        }
        // How many rows are on things still to verify on site is ours, whatever the count the job has now (call 469).
        if export::is_to_verify_said(&words(r)) {
            under = true;
            lines.met_to_verify();
            continue;
        }
        // Our own words under the rows: how many lines are not in the list, and the lines it leaves to others, by name.
        if counts_the_rest(&r[lead]) || lines.take(&r[lead]) {
            under = true;
            bid.unread.extend((0..r.len()).filter(|i| has(r, *i) && *i != lead).map(|i| his_words(&r[i])));
            continue;
        }
        // Under a heading of his own for what he leaves out, each row is left out (call 481).
        if first.is_empty() && heads_exclusions(&cell(r, Some(lead))) {
            excluding = true;
            let rest = beside(lead).join(" ");
            if !leaves_nothing_out(&rest) {
                bid.excludes = [std::mem::take(&mut bid.excludes), rest].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("; ");
            }
            continue;
        }
        if excluding && first.is_empty() {
            let w = words(r);
            if !leaves_nothing_out(&w) {
                bid.excludes = [std::mem::take(&mut bid.excludes), w].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("; ");
            }
            continue;
        }
        excluding = false;
        // An alternate, or a figure under zero, is a row of his own wherever it stands.
        let of_his_own = first.is_empty()
            && [at_amount, at_price].into_iter().flatten().any(|at| has(r, at) && (under_zero(&cell(r, Some(at))).is_some() || ((is_alternate(&cell(r, at_scope)) || is_alternate(&cell(r, Some(lead)))) && matches!(figure(&cell(r, Some(at)), ""), Ok(Some(_))))));
        if under && !of_his_own {
            bid.unread.push(words(r));
            lines.his.push(from_head(i));
            continue;
        }
        // The unit the request asked this row by.
        let ours = ref_of(&first).and_then(|(on, line)| { let on = things.path(&on); asked.iter().find(|a| a.on == on && a.line == line) });
        let name = match (cell(r, at_where), cell(r, at_scope)) {
            (w, s) if w.is_empty() => s,
            (w, s) if s.is_empty() => w,
            // His own words, with the level the row stands on where two of the list would have one name (call 499).
            (w, s) => match ours.map(|a| where_of(asked, a)).filter(|with| ours.is_some_and(|a| *with != a.cells[WHERE] && same(&a.cells[WHERE], &w))) {
                Some(with) => format!("{with}: {s}"),
                None => format!("{w}: {s}"),
            },
        };
        let row = if name.is_empty() { format!("row {n}") } else { format!("row {n}: {name}") };
        for (at, what) in [(at_price, "Unit price"), (at_amount, "Amount")] {
            if held(i, at) && cell(r, at).is_empty() {
                return Err(format!("{row}: its {what} is a formula with no figure saved: open the workbook, save it, and bring it in again"));
            }
        }
        // A row struck through or hidden is named and not priced, whatever stands on it (call 468).
        let gone_from_view = if first.is_empty() { "" } else { out_of(i) };
        let priced_cell = |at: Option<usize>| if gone_from_view.is_empty() { cell(r, at) } else { String::new() };
        let unit = cell(r, at_unit);
        if gone_from_view.is_empty() {
            for (at, what) in [(at_price, "Unit price"), (at_amount, "Amount")] {
                if let Some(j) = at.filter(|j| has(r, *j)) {
                    shows(i, j, if what == "Unit price" { &unit } else { "" }).map_err(|why| format!("{row}: its {what}, {why}"))?;
                    if what == "Amount" {
                        thousands(i, j, &r[j]).map_err(|why| format!("{row}: its Amount, {why}"))?;
                    }
                }
            }
        }
        // A figure under zero is a deduct, which only a row of his own holds (call 481).
        let signed = |at: Option<usize>| -> (String, bool) {
            let typed = priced_cell(at);
            match under_zero(&typed).filter(|_| first.is_empty()) {
                Some(bare) => (bare, true),
                None => (typed, false),
            }
        };
        let ((mut price_typed, price_less), (mut amount_typed, amount_less)) = (signed(at_price), signed(at_amount));
        // "LS 400" for a unit price is his Amount for the row.
        if let Some(bare) = lump_of(&amount_typed) {
            amount_typed = bare;
        }
        let lump_typed = lump_of(&price_typed);
        if let Some(bare) = lump_typed.clone() {
            if !amount_typed.is_empty() && !matches!((figure(&amount_typed, ""), figure(&bare, "")), (Ok(a), Ok(b)) if a == b) {
                return Err(format!("{row}: its Unit price says {:?}, and its Amount {:?}: keep one", cell(r, at_price), cell(r, at_amount)));
            }
            amount_typed = bare;
            price_typed.clear();
        }
        let less = price_less || amount_less;
        // A price in brackets on a row of ours is a deduction, as an accountant writes one (call 499): off his bid, and the row
        // itself has no price.
        let brackets = |typed: &str| typed.trim().starts_with('(').then(|| under_zero(typed)).flatten();
        let mut taken_off = false;
        if !first.is_empty() {
            let (p, a) = (brackets(&price_typed), brackets(&amount_typed));
            if (p.is_some() || a.is_some()) && (p.is_some() || price_typed.is_empty()) && (a.is_some() || amount_typed.is_empty()) {
                (price_typed, amount_typed) = (p.unwrap_or_default(), a.unwrap_or_default());
                taken_off = true;
            }
        }
        let what_to_write = |why: String| {
            if why.contains("is not a figure") {
                format!("{why}: write the number alone, or incl, or NIC")
            } else if why.contains("under zero") {
                format!("{why}: write a deduct on a row of its own, with no Ref")
            } else {
                why
            }
        };
        // Another unit in the price's own cell is that unit on the row, and is carried as one (call 499).
        let mut in_the_cell: Option<String> = None;
        if let Some(a) = ours.filter(|a| unit.is_empty() || one_unit(&unit, &a.unit)) {
            if let Some((typed, per)) = with_its_unit(&in_dollars(&price_typed)).filter(|(_, per)| !one_unit(per, &a.unit)) {
                price_typed = typed;
                in_the_cell = Some(per);
            }
        }
        let his_unit = in_the_cell.clone().unwrap_or_else(|| unit.clone());
        let another = ours.map(|a| (a, units_in(&his_unit, &a.unit))).filter(|(a, _)| !one_unit(&his_unit, &a.unit) && !his_unit.is_empty());
        // His price per his own unit is read as it stands: "9.00/SY" beside a Unit of SY.
        let per = if his_unit.is_empty() { ours.map_or("", |a| a.unit.as_str()) } else { &his_unit };
        let price = price_cell(&price_typed, &format!("$/{per}")).map_err(|why| format!("{row}: its Unit price, {}", what_to_write(why)))?;
        let amount = price_cell(&amount_typed, "").map_err(|why| format!("{row}: its Amount, {}", what_to_write(why)))?;
        // A word in one cell and something else in the other: which he means is not ours to pick. A typed 0 is no charge too.
        let clash = || format!("{row}: its Unit price says {:?}, and its Amount {:?}: keep one", cell(r, at_price), cell(r, at_amount));
        let nothing = |c: Cell| matches!(c, Cell::NoCharge | Cell::Figure(0.0));
        // "TBD" beside a price is no price of its own: the figure in the other cell stands, and the words are said.
        let (price, amount) = match (price, amount) {
            (Cell::Open, Cell::NoCharge) | (Cell::NoCharge, Cell::Open) => return Err(clash()),
            (p, a) => (if p == Cell::Open { Cell::Empty } else { p }, if a == Cell::Open { Cell::Empty } else { a }),
        };
        let (price, amount, excluded) = match (price, amount) {
            (Cell::Excluded, Cell::Excluded | Cell::Empty) | (Cell::Empty, Cell::Excluded) => (None, None, true),
            (Cell::Excluded, _) | (_, Cell::Excluded) => return Err(clash()),
            (p, a) if (nothing(p) && (nothing(a) || a == Cell::Empty)) || (p == Cell::Empty && nothing(a)) => (None, Some(0.0), false),
            (Cell::NoCharge, _) | (_, Cell::NoCharge) => return Err(clash()),
            (p, a) => {
                let of = |c: Cell| if let Cell::Figure(x) = c { Some(x) } else { None };
                (of(p), of(a), false)
            }
        };
        let typed = cell(r, at_quantity);
        // "w/ above" for a quantity: the row is in the one above, at the quantity asked.
        let above = !typed.is_empty() && matches!(price_cell(&typed, ""), Ok(Cell::NoCharge));
        let quantity = match plain(&typed).as_str() {
            "" | "no quantity" => None,
            _ if above => ours.and_then(|a| a.quantity),
            // "216 SF", with the row's own unit beside it (call 499).
            _ => figure(&without_its_unit(&typed, ours.map_or(unit.as_str(), |a| a.unit.as_str())), "").map_err(|why| format!("{row}: its Quantity, {why}{}", if why.contains("is not a figure") { ": write the number alone" } else { "" }))?,
        };
        let (price, amount, excluded) = match (above, price, amount, excluded) {
            (true, None, None | Some(0.0), false) => (None, Some(0.0), false),
            (true, ..) => return Err(format!("{row}: its Quantity says {typed:?}, and it has a price: keep one")),
            (false, p, a, e) => (p, a, e),
        };
        let read: Vec<usize> = [Some(at_ref), at_where, at_scope, at_quantity, at_unit, at_price, at_amount].into_iter().flatten().collect();
        // A row of his own, with no Ref: it prices no line of ours, and it is part of what he asks (call 542), and that is said.
        if first.is_empty() {
            if !out_of(i).is_empty() {
                bid.unread.push(format!("{} {}, not counted: {}", if name.is_empty() { "a row" } else { &name }, out_of(i), words(r)));
                continue;
            }
            match amount.or(price.map(|p| p * quantity.unwrap_or(1.0))).map(cents) {
                Some(x) if x > 0.0 => {
                    let x = if less || (is_alternate(&name) && takes_off(&name)) { -x } else { x };
                    let name = if name.is_empty() { "a row with no words".to_string() } else { name };
                    bid.unread.extend(stray(&name, &read));
                    if !is_alternate(&name) {
                        let how = if less { "a deduct, in their bid" } else { "on no line of ours, and in their bid" };
                        said.push(format!("{row}: a row of their own, with no Ref: its {} is {how}", money(x)));
                    }
                    bid.own.push(BidOwn { words: name, amount: x });
                }
                _ => bid.unread.push(words(r)),
            }
            continue;
        }
        let (thing, line) = ref_of(&first).ok_or_else(|| format!("row {n}: its Ref, {first:?}, is not one this program wrote"))?;
        let path = things.path(&thing);
        if let Some(j) = bid.rows.iter().position(|b| b.on == path && b.line == line) {
            return Err(format!("rows {} and {n} are the same row, {name}: keep one", at_row[j]));
        }
        // Every cell of our row but his price is the request's own, or it is said with where it stands (call 454).
        let sent = asked.iter().find(|a| a.on == path && a.line == line);
        let stands = match sent {
            Some(a) => format!("{}, {}", where_of(asked, a), a.line),
            None => named(&est, asked, &path, &line),
        };
        let mut kept: BTreeMap<String, String> = BTreeMap::new();
        for (k, at) in columns.iter().enumerate().filter_map(|(k, c)| c.map(|c| (k, c))) {
            let heading = export::BID_HEADINGS[k];
            if matches!(heading, "Ref" | "Quantity" | "Unit" | "Unit price" | "Amount") || held(i, Some(at)) {
                continue;
            }
            let his = cell(r, Some(at));
            // A sheet written before call 464 names a thing by its place in the file (`wall-0117`): where that is all
            // that differs from the request, the cell is kept in the names the request has now.
            let his = match sent {
                Some(a) if !same(&a.cells[k], &his) => {
                    let named = if heading == "Note" { things.note(&his) } else { things.said(&his) };
                    if same(&a.cells[k], &named) { named } else { his }
                }
                _ => his,
            };
            kept.insert(heading.to_string(), his);
        }
        for i in (0..r.len()).filter(|i| has(r, *i) && !our_columns.contains(i)) {
            let under = cell(&rows[head], Some(i));
            bid.unread.push(format!("{stands}{}: {}", if under.is_empty() { String::new() } else { format!(", {under}") }, his_words(&r[i])));
        }
        let blank = |c: &str| matches!(as_a_word(c).as_str(), "" | "-" | "$-" | "$ -");
        answered |= above || [at_price, at_amount].into_iter().flatten().any(|at| !blank(&cell(r, Some(at))));
        elsewhere.extend((0..r.len()).filter(|i| has(r, *i) && !our_columns.contains(i) && matches!(figure(&r[*i], ""), Ok(Some(_)))));
        touched |= [at_price, at_amount].into_iter().flatten().any(|at| !priced_cell(Some(at)).is_empty());
        // What he wrote where it is not what the row is kept as, to be said on the row.
        if gone_from_view.is_empty() {
            for (head, at) in [("Unit price", at_price), ("Amount", at_amount), ("Quantity", at_quantity)] {
                if said_again(&cell(r, at)) {
                    kept.insert(head.to_string(), cell(r, at));
                    break;
                }
            }
        }
        if lump_typed.is_some() {
            kept.insert("Unit price".into(), cell(r, at_price));
        }
        let (mut unit, mut price, mut quantity) = (unit, price, quantity);
        // A unit he changed is never multiplied by our quantity (call 481): where it is the same measure by a fixed number
        // his price is said in both, and where it is not the row is priced only by an Amount of his.
        let mut his_amount_stands = false;
        let price_as_typed = if in_the_cell.is_some() { price_typed.clone() } else { priced_cell(at_price) };
        if let Some((a, times)) = another.filter(|_| price.is_some() || amount.is_some()) {
            let q = quantity.zip(a.quantity);
            let asked_for = q.is_some_and(|(his, ours)| a.stands_at(his) || times.is_some_and(|f| (his * f - ours).abs() < 1e-4));
            match times {
                // With the unit in the price's cell, his quantity is still in the row's own unit, whatever it is.
                Some(f) if asked_for || in_the_cell.is_some() => {
                    kept.insert("Unit".into(), his_unit.clone());
                    if price.is_some() {
                        kept.insert("Unit price".into(), price_as_typed.clone());
                    }
                    unit = a.unit.clone();
                    if asked_for && !quantity.is_some_and(|his| a.stands_at(his)) {
                        quantity = a.quantity;
                    }
                    price = price.map(|p| p / f);
                    his_amount_stands = amount.is_some();
                }
                Some(_) => {}
                None => {
                    kept.insert("Unit".into(), his_unit.clone());
                    if price.is_some() {
                        kept.insert("Unit price".into(), price_as_typed.clone());
                    }
                    price = None;
                    his_amount_stands = amount.is_some();
                }
            }
        }
        // His Amount stands beside a price it does not come from.
        if his_amount_stands && !matches!((price, amount, quantity), (Some(p), Some(a), Some(q)) if (cents(p * q) - a).abs() <= 0.011 || to_the_dollar(p * q, a)) {
            price = None;
        }
        // Under a heading of his own, an amount his price does not come to is his figure for the row (call 499).
        let own_amount = at_amount.is_some_and(|at| heading(&rows[head][at]) != "amount");
        if own_amount && matches!((price, amount, quantity), (Some(p), Some(a), Some(q)) if (cents(p * q) - a).abs() > 0.011 && !to_the_dollar(p * q, a)) {
            kept.insert("Unit price".into(), price_as_typed.clone());
            price = None;
        }
        let amount = match (price, amount, quantity) {
            (Some(_), None, None) => return Err(format!("{row}: a Unit price, and no quantity to work it by: write the Amount")),
            (Some(p), Some(a), Some(q)) if (cents(p * q) - a).abs() > 0.011 && !to_the_dollar(p * q, a) => return Err(format!("{row}: {} {unit} at {} is {}, and the Amount says {}: keep the one that is right", num(q), a_price(p), money(cents(p * q)), money(a))),
            (Some(p), None, Some(q)) => Some(cents(p * q)),
            (_, a, _) => a.map(cents),
        };
        let (price, amount) = match amount.filter(|a| taken_off && *a > 0.0) {
            Some(a) => {
                said.push(format!("{row}: {} is a deduction: {} off their bid, and the row has no price", [at_price, at_amount].into_iter().map(|at| cell(r, at)).find(|c| !c.is_empty()).unwrap_or_default(), money(a)));
                bid.own.push(BidOwn { words: name.clone(), amount: -a });
                kept.remove("Unit");
                kept.remove("Unit price");
                (None, None)
            }
            None => (price, amount),
        };
        bid.rows.push(BidRow { on: path, line, quantity, unit, unit_price: price, amount, excluded, said: Some(kept), out: gone_from_view.to_string() });
        names.push(name);
        at_row.push(n);
    }
    // A row he put in another is in it only where that one is priced (call 499): its own price is no price, and not nothing.
    for i in (0..bid.rows.len()).filter(|i| bid.rows[*i].amount == Some(0.0) && covered_word(&bid.rows[*i]).is_some()).collect::<Vec<_>>() {
        if covered_by(&bid.rows, i).is_none() {
            bid.rows[i].amount = None;
        }
    }
    // A request written before call 464 had a row for what the job has none of, and not the words that stand for it now.
    bid.unread.extend(lines.gone().into_iter().filter(|w| !(written_before && w.contains(export::NONE_ON_JOB))));
    // A price or a Total held by a formula with no figure saved was refused above; any other such cell is not read.
    bid.unread.extend(unsaved.iter().filter(|(_, at)| !numbered.contains(at)).map(|(row, _)| format!("row {row}: a formula with no figure saved")));
    bid.unread.extend(struck_words);
    bid.unread.extend(beside_it.unread.iter().cloned());
    if !beside_it.excluded.is_empty() {
        bid.excludes = [std::mem::take(&mut bid.excludes)].into_iter().filter(|w| !w.is_empty()).chain(beside_it.excluded.iter().cloned()).collect::<Vec<_>>().join("; ");
    }

    let his_total = match (his_total, lump) {
        (Some(t), Some(l)) if (t - l).abs() > 0.001 => return Err(format!("their Total is {}, and their lump sum {}: keep one", money(t), money(l))),
        (t, l) => t.or(l),
    };
    let priced = bid.rows.iter().filter(|r| is_priced(r)).count();
    let free = bid.rows.iter().filter(|r| is_free(r)).count();
    // What he asks is all his rows, his own with those of ours (call 542).
    let asks = Asks::of(&bid);
    let sum = asks.sum();
    // A Total of nothing beside nothing is nothing filled in (call 451 point 3).
    let his_total = his_total.filter(|t| cents(*t) > 0.0 || priced + free > 0);
    answered |= !bid.own.is_empty();
    let how = match his_total {
        Some(_) => THEIR_TOTAL.to_string(),
        None if priced > 0 || (asks.more.1 > 0 && sum > 0.0) => asks.said(),
        None if free > 0 => format!("{} at no charge", so_many(free, "row")),
        // Something is filled in, and none of it is a price we can add (call 499): kept, with no figure.
        None if answered => String::new(),
        None if !elsewhere.is_empty() => {
            let under: Vec<String> = elsewhere.iter().map(|i| his_words(&cell(&rows[head], Some(*i)))).map(|h| if h.is_empty() { "a column with no heading".to_string() } else { format!("\"{h}\"") }).collect();
            return Err(format!("their figures stand under {}, and none under Unit price or Amount: name that heading Unit price, or Amount, and bring the sheet in again", under.join(" and ")));
        }
        None => return Err(format!("nothing is filled in: no row is priced and there is no Total: write a Unit price on a row, or one figure beside Total{}", said.iter().cloned().chain(bid.unread.iter().map(|w| format!("not read: {w}"))).map(|s| format!("; {s}")).collect::<String>())),
    };
    // None: no figure to stand as his bid.
    let total = his_total.map(cents).or((!how.is_empty()).then_some(sum));

    // The sheet against the job (call 449 point 1): a bid is kept only on a scope of this job, by a sheet that is of it.
    let live = lines_on(job, &est, &scope);
    let ours_of = |r: &BidRow| est.lines.iter().find(|l| l.path == r.on && l.description == r.line);
    // A row for what is drawn with no price of ours is on no line of the job's, and is the job's all the same.
    if !bid.rows.iter().any(|r| ours_of(r).is_some() || asked.iter().any(|a| a.on == r.on && a.line == r.line)) {
        return Err("no row of it names a line of this job: it is not this job's bid request".into());
    }
    if live.is_empty() && asked.is_empty() {
        return Err(format!("the sheet says it is for {}, and the job has no line in {}", scope.said(), scope.said()));
    }
    let outside: Vec<String> = bid.rows.iter().filter(|r| ours_of(r).is_some_and(|l| !l.off && !live.iter().any(|x| std::ptr::eq(*x, l)))).map(|r| named(&est, asked, &r.on, &r.line)).collect();
    if !outside.is_empty() {
        return Err(format!("the sheet says it is for {0}, and {1} of its rows {2} not in {0}: {3}", scope.said(), outside.len(), if outside.len() == 1 { "is" } else { "are" }, some(&outside, 3)));
    }
    // As a supplier's price typed on our list is (call 389): Assumed, and sourced to him and to what he typed it on.
    bid.total = total.map(|total| Val::assumed(total, "$", &format!("{from}, typed on our bid request ({}): {how}", bid.sheet)));

    // The bid holds the whole request (call 449 point 2): a row his sheet does not have is there, with no price.
    let missing: Vec<&Asked> = asked.iter().filter(|a| !a.nothing && !bid.rows.iter().any(|r| r.on == a.on && r.line == a.line)).collect();
    let new: Vec<String> = missing.iter().map(|a| named(&est, asked, &a.on, &a.line)).collect();
    bid.rows.extend(missing.iter().map(|a| BidRow { on: a.on.clone(), line: a.line.clone(), quantity: a.quantity, unit: a.unit.clone(), unit_price: None, amount: None, excluded: false, said: None, out: String::new() }));
    bid.lump = his_total.is_some_and(|t| cents(t) > 0.01) && !touched && bid.own.iter().all(|o| is_alternate(&o.words));
    let set = against(&est, &laid, &bid, SHOWN);
    // One Total for the whole request, only where all of it was seen (call 451 point 1).
    bid.whole = bid.lump && set.lump && new.is_empty() && bid.rows.iter().all(|r| r.amount.is_none() && !r.excluded) && bid.unread.is_empty() && set.why.is_empty();
    let asked = &laid.1;

    let mut notes: Vec<String> = Vec::new();
    // A Total rounded to the dollar is said once, above (call 499).
    let rounded = |t: f64| t.fract() == 0.0 && (t - sum).abs() < 1.0;
    if let Some(total) = total.filter(|t| set.why.iter().any(|w| w.starts_with("their Total is ")) && !rounded(*t)) {
        notes.push(if total > sum { format!("{} of their Total is on no row", money(cents(total - sum))) } else { format!("their rows come to {} more than their Total", money(cents(sum - total))) });
    }
    let systems = (matches!(scope, BidScope::System(_)) && its_trade(job, &scope).is_none()).then(|| Systems::of(job));
    for (row, name) in bid.rows.iter().zip(&names).filter(|(r, _)| !of_nothing(&est, r) && !asked.iter().any(|a| a.on == r.on && a.line == r.line)) {
        let gone = match ours_of(row) {
            Some(l) if l.off => "this line is switched off now".to_string(),
            Some(l) => match systems.as_ref().and_then(|on| on.first(&l.path)).filter(|first| !matches!(&scope, BidScope::System(s) if s == first)) {
                Some(first) => format!("priced on the request for {first}"),
                None => "the job has none of it now".to_string(),
            },
            None => "the job no longer has this line".to_string(),
        };
        notes.push(format!("{name}: {gone}{}", row.amount.map(|a| format!("; {} of their bid is on it", money(a))).unwrap_or_default()));
    }
    if !new.is_empty() {
        notes.push(format!("{} of the job {} not on their sheet: {}", so_many(new.len(), "line"), if new.len() == 1 { "is" } else { "are" }, some(&new, 6)));
    }
    let own = ours(job, &est, &scope);
    notes.extend(self::notes(&est, &laid, &bid, &set, &own));

    // Kept: in the place of an earlier one of his on this scope, else as a new bid.
    check::bid("this bid", Kind::Bid, &bid)?;
    let earlier = {
        let mut q = job.world.query::<(&Node, &Bid)>();
        q.iter(&job.world).find(|(_, b)| b.scope == scope && check::same_name(&b.from, from)).map(|(n, b)| (n.path.clone(), b.from.clone(), b.total.as_ref().and_then(|t| t.value), b.decided.is_some().then(|| standing(b)), b.carried))
    };
    let in_the_price = earlier.as_ref().is_some_and(|e| e.4);
    let path = match earlier {
        Some((path, called, was, decided, _)) => {
            bid.from = called;
            if let Some(stood) = decided {
                notes.insert(0, format!("the bid it takes the place of was {stood}: this one is {:?}", bid.status));
            }
            notes.insert(0, format!("it takes the place of their bid of {}", was.map(money).unwrap_or_else(|| "no total".into())));
            path
        }
        None => {
            let root = job.world.get::<Node>(job.root()).map(|n| n.path.clone()).ok_or("the job has no root")?;
            job.add(&root, Kind::Bid, &format!("{from}, {}", scope.said()))?
        }
    };
    let mut out = vec![
        format!("{path}: {}, on {}: {:?}", bid.from, scope.said(), bid.status),
        match total {
            Some(total) => format!("  their bid: {}{} {how}; Assumed ({}, typed on our bid request ({}))", money(total), if his_total.is_none() && asks.more.1 + asks.less.1 > 0 { ":" } else { "," }, from, bid.sheet),
            None => format!("  their bid: no figure: no row is priced and there is no Total ({}, typed on our bid request ({}))", from, bid.sheet),
        },
        // One Total for the whole is said once, not as every row Not priced (call 468).
        if set.lump {
            "  one Total for the whole: no row priced by itself".to_string()
        } else {
            format!(
                "  rows priced: {priced}{}; Not priced: {}{}",
                if set.free > 0 { format!("; at no charge: {}", set.free) } else { String::new() },
                set.not_priced.len(),
                if set.not_priced.is_empty() { String::new() } else { format!(" ({})", some(&set.not_priced, SHOWN)) }
            )
        },
        format!("  the Estimate: {}, {}{}", own.figure(), own.lines_said(), own.value.zip(total).filter(|_| set.why.is_empty()).map(|(v, total)| format!("; their bid is {}", apart(total, v))).unwrap_or_default()),
    ];
    out.extend(unlike(&set, "  "));
    for (what, words) in [("includes", &bid.includes), ("bid by", &bid.by), ("dated", &bid.dated), ("good until", &bid.good_until)] {
        if !words.is_empty() {
            out.push(format!("  {what}: {words}"));
        }
    }
    out.extend(notes.into_iter().chain(said).map(|n| format!("  {n}")));
    job.put(&path, bid)?;
    // The one it takes the place of was in the price: our figures are back.
    if in_the_price {
        out.push(format!("  our figures are back in the price: {}", view::price_was_and_is_said(&est, &view::estimate(job))));
    }
    Ok(Brought { path, said: out })
}

/// A unit price in words, the one place a price is turned to them (call 499): to the cent, past it where he wrote past it, and
/// one worked from another unit to four places at most.
pub(crate) fn a_price(p: f64) -> String {
    let places = format!("{}", p.abs()).split_once('.').map_or(0, |(_, part)| part.len());
    let to_four = (p * 10000.0).round() / 10000.0;
    format!("${}", view::rate(if places > 6 && to_four != 0.0 { to_four } else { p }))
}

/// What he wrote under Includes, Excludes and Good until, a line each, for the builder to weigh (call 454). What he excludes
/// is a reason of its own (`against`), but where it says that nothing is.
fn in_his_words(b: &Bid) -> Vec<String> {
    let excludes = if leaves_nothing_out(&b.excludes) { b.excludes.as_str() } else { "" };
    // A name of more than five words marks nothing and is still said.
    let by = if !b.words.is_empty() && !more_than_a_name(&b.by) && b.by.split_whitespace().count() > 5 { b.by.as_str() } else { "" };
    [("includes", b.includes.as_str()), ("excludes", excludes), ("good until", b.good_until.as_str()), ("bid by", by)]
        .into_iter()
        .filter(|(_, w)| !w.is_empty())
        .map(|(what, w)| format!("{what}: {}", w.split_whitespace().collect::<Vec<_>>().join(" ")))
        .collect()
}

/// How many are named in the list of bids and in the reply; one bid shown names them all (call 468).
const SHOWN: usize = 6;

/// What is said of a bid kept before his rows were (call 468): it reads as it did.
fn once_compared(b: &Bid) -> Option<String> {
    b.words.is_empty().then(|| "compared once, when read".to_string())
}

/// What is said under a bid that is not like for like: why, a line each, and his priced rows against the same rows of ours.
fn unlike(set: &Against, before: &str) -> Vec<String> {
    if set.why.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!("{before}not like for like:")];
    out.extend(set.why.iter().chain([&set.rows]).map(|w| format!("{before}  {w}")));
    out
}

/// Names, so many at most, then how many more.
fn some(names: &[String], most: usize) -> String {
    let more = names.len().saturating_sub(most);
    format!("{}{}", names[..names.len() - more].join("; "), if more > 0 { format!("; and {more} more") } else { String::new() })
}

/// "$204.00 over", "$53.00 under", "the same".
fn apart(his: f64, ours: f64) -> String {
    let d = cents(his - ours);
    if d == 0.0 { "the same".into() } else { format!("{} {}", money(d.abs()), if d > 0.0 { "over" } else { "under" }) }
}

/// Where a bid stands, with how sure and where from once it is decided: "Submitted", "Awarded (signed letter)".
fn standing(b: &Bid) -> String {
    let price = if b.carried { ", in the price" } else { "" };
    match &b.decided {
        Some(d) => format!("{}{:?} ({}){price}", d.status.flag().trim(), b.status, d.source.split_whitespace().collect::<Vec<_>>().join(" ")),
        None => format!("{:?}", b.status),
    }
}

/// The bid a person names to award or decline: a company by its name, where one bid is from them (contract 538F point 8); with more,
/// the bids it could be. None where no bid is from a company of that name.
pub fn from_company(job: &mut Job, name: &str) -> Result<Option<String>, String> {
    let theirs: Vec<(String, Bid)> = all(job).into_iter().filter(|(_, b)| plain(&b.from) == plain(name)).collect();
    match theirs.as_slice() {
        [] => Ok(None),
        [(path, _)] => Ok(Some(path.clone())),
        many => Err(format!("{} has {} bids: {}: say which by its number", many[0].1.from, many.len(), many.iter().map(|(p, b)| format!("{} ({p})", b.scope.said())).collect::<Vec<_>>().join(", "))),
    }
}

/// A bid awarded or declined (call 499), with how sure that is and where it is from; what is said of it. An award is
/// carried in the price; declined, our own figures are back in it (call 538).
pub fn decide(job: &mut Job, path: &str, what: BidStatus, status: Status, source: &str) -> Result<Vec<String>, String> {
    decide_carried(job, path, what, status, source, what == BidStatus::Awarded)
}

/// `decide`, an award carried in the price or left beside it. One award to a piece of work: one on lines a carried bid already
/// stands for is refused, until that one is declined.
pub fn decide_carried(job: &mut Job, path: &str, what: BidStatus, status: Status, source: &str, carried: bool) -> Result<Vec<String>, String> {
    let Some(e) = job.find(path) else { return Err(format!("no bid {path} on this job")) };
    let Some(was) = job.world.get::<Bid>(e).cloned() else { return Err(format!("{path} is not a bid")) };
    let mut b = was.clone();
    b.status = what;
    b.decided = Some(BidDecided { status, source: source.trim().to_string() });
    b.carried = carried && what == BidStatus::Awarded;
    if b.carried && b.total.as_ref().is_none_or(|t| t.value.is_none()) {
        return Err(format!("{path}: {}'s bid has no figure to put in the price: award it with --beside", b.from));
    }
    if what == BidStatus::Awarded {
        let its = view::Covered::of(&b);
        if let Some((p, o)) = all(job).into_iter().find(|(p, o)| p != path && o.carried && view::Covered::of(o).shares(&its)) {
            return Err(format!("{} ({p}) is awarded and in the price for work this bid is on ({}): decline it first", o.from, o.scope.said()));
        }
    }
    check::bid(path, Kind::Bid, &b)?;
    let mut out = vec![format!("{path}: {}, on {}: {}", b.from, b.scope.said(), standing(&b))];
    out.push(format!("  their bid: {}", b.total.as_ref().and_then(|t| t.value).map(money).unwrap_or_else(|| "no figure".into())));
    if was.decided.is_some() {
        out.push(format!("  it was {}", standing(&was)));
    }
    let est = view::estimate(job);
    let laid = laid_out(job, &b.scope);
    out.extend(unlike(&against(&est, &laid, &b, SHOWN), "  "));
    let (is_carried, was_carried) = (b.carried, was.carried);
    let others: Vec<String> = all(job).into_iter().filter(|(p, o)| p != path && o.scope == b.scope && o.status == BidStatus::Awarded).map(|(p, o)| format!("{} ({p})", o.from)).collect();
    if what == BidStatus::Awarded && !others.is_empty() {
        out.push(format!("  also awarded on {}: {}", b.scope.said(), others.join("; ")));
    }
    job.put(path, b)?;
    let now = view::estimate(job);
    if let Some(a) = now.awards.iter().find(|a| a.path == path) {
        if a.carried {
            out.push(format!("  in the price: {} in place of our {}, {}", a.his_said(), a.ours_said(), so_many(a.lines, "line")));
        } else {
            out.push(format!("  {}", a.stands_said()));
        }
        // How much of what the award carries no line of ours answers (call 542).
        out.extend(a.own_said().map(|s| format!("  {s}")));
        out.extend(a.not_in_it_said().map(|s| format!("  {s}")));
    }
    if was_carried && !is_carried {
        out.push("  our figures are back in the price".into());
    }
    if is_carried || was_carried {
        out.push(format!("  {}", view::price_was_and_is_said(&est, &now)));
    }
    Ok(out)
}

/// The job's bids, each with its path, in the order they came in.
fn all(job: &mut Job) -> Vec<(String, Bid)> {
    job.order.iter().filter_map(|e| Some((job.world.get::<Node>(*e)?.path.clone(), job.world.get::<Bid>(*e)?.clone()))).collect()
}

/// The bids beside the Estimate (call 440 point 5): for each scope with a bid, the job's own figure and each bid under it. The
/// lowest is not marked: one that leaves rows out is not lower.
pub fn listed(job: &mut Job, division: Option<Division>) -> String {
    let all: Vec<(String, Bid)> = all(job).into_iter().filter(|(_, b)| division.is_none_or(|d| b.scope == BidScope::Division(d))).collect();
    if all.is_empty() {
        return format!("no bids on {}\n", division.map(Division::said).unwrap_or_else(|| "this job".into()));
    }
    let est = view::estimate(job);
    let mut scopes: Vec<&BidScope> = Vec::new();
    for (_, b) in &all {
        if !scopes.contains(&&b.scope) {
            scopes.push(&b.scope);
        }
    }
    let wide = all.iter().map(|(p, b)| b.from.chars().count() + p.len() + 3).max().unwrap_or(0).max(12);
    let mut out = String::new();
    for scope in scopes {
        let own = ours(job, &est, scope);
        let laid = laid_out(job, scope);
        out.push_str(&format!("{}\n  {:<wide$} {:>14}   {}\n", scope.said(), "Estimate", own.figure(), own.lines_said()));
        for (path, b) in all.iter().filter(|(_, b)| b.scope == *scope) {
            let total = b.total.as_ref().and_then(|t| t.value);
            let figure = match &b.total {
                Some(t) if total.is_some() => format!("{}{}", t.status.flag().trim(), money(total.unwrap_or(0.0))),
                _ => "no total".into(),
            };
            let set = against(&est, &laid, b, SHOWN);
            let mut said: Vec<String> = Vec::new();
            match (total, own.value) {
                _ if !set.why.is_empty() => said.push("not like for like".into()),
                (Some(t), Some(v)) => said.push(format!("{}{}", if cents(t - v) > 0.0 { "+" } else { "" }, money(cents(t - v)))),
                _ => {}
            }
            said.push(standing(b));
            out.push_str(&format!("  {:<wide$} {figure:>14}   {}\n", format!("{} ({path})", b.from), said.join("; ")));
            for w in in_his_words(b) {
                out.push_str(&format!("      {w}\n"));
            }
            for w in set.why.iter().chain(if set.why.is_empty() { None } else { Some(&set.rows) }) {
                out.push_str(&format!("      {w}\n"));
            }
            for w in notes(&est, &laid, b, &set, &own).into_iter().chain(once_compared(b)) {
                out.push_str(&format!("      {w}\n"));
            }
        }
    }
    out
}

/// One bid whole, rows and all, for `show`: nothing where the thing is not a bid.
pub fn shown(job: &mut Job, path: &str) -> Vec<String> {
    let Some(b) = job.find(path).and_then(|e| job.world.get::<Bid>(e)).cloned() else { return Vec::new() };
    let mut out = vec![format!("from {}, on {}: {}", b.from, b.scope.said(), standing(&b))];
    out.push(match &b.total {
        Some(t) => format!("total {}{} ({})", t.status.flag().trim(), t.value.map(money).unwrap_or_else(|| "not known".into()), t.source),
        None => "no total".into(),
    });
    for (what, words) in [("includes", &b.includes), ("excludes", &b.excludes), ("bid by", &b.by), ("dated", &b.dated), ("good until", &b.good_until), ("sheet", &b.sheet)] {
        if !words.is_empty() {
            out.push(format!("{what}: {}", words.split_whitespace().collect::<Vec<_>>().join(" ")));
        }
    }
    let est = view::estimate(job);
    let own = ours(job, &est, &b.scope);
    let laid = laid_out(job, &b.scope);
    let set = against(&est, &laid, &b, usize::MAX);
    out.extend(unlike(&set, ""));
    out.extend(notes(&est, &laid, &b, &set, &own).into_iter().chain(once_compared(&b)));
    for r in &b.rows {
        let name = match est.lines.iter().find(|l| l.path == r.on && l.description == r.line) {
            Some(_) => named(&est, &laid.1, &r.on, &r.line),
            None => format!("{}: the job no longer has this line", line_ref(&r.on, &r.line)),
        };
        let quantity = r.quantity.map(|q| format!("{} {}", num(q), r.unit)).unwrap_or_else(|| "no quantity".into());
        let figure = match (r.unit_price, r.amount) {
            _ if !r.out.is_empty() => format!("{}, not counted", r.out),
            (Some(p), Some(a)) => format!("at {} = {}", a_price(p), money(a)),
            _ if is_free(r) => "no charge".into(),
            (None, Some(a)) => money(a),
            _ if r.excluded => "they exclude it".into(),
            _ => "Not priced".into(),
        };
        out.push(format!("  {name}: {quantity}, {figure}"));
    }
    for o in b.own.iter().filter(|o| !is_alternate(&o.words)) {
        out.push(format!("  a row of their own: {}: {}", o.words, money(o.amount)));
    }
    out
}
