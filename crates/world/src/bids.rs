//! A subcontractor's bid (call 440): the bid request come back, read and kept on the job, and the bids set beside the
//! Estimate. A bid moves no number: nothing here is in any total, and the Estimate beside it is the job's own figure.
//!
//! Ours. The pattern is the yard's sheet come back (`tables::prices_in`) and the field sheet's reference
//! (`fieldsheet`).

use crate::components::*;
use crate::export::{self, line_ref, on, read_ref, system_said};
use crate::lines::cents;
use crate::value::{Status, Val};
use crate::view::{self, money, num, so_many, Estimate, SheetLine};
use crate::{check, units, Job};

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

/// The lines of a scope that are on, as the bid request cut to it lists them.
fn scope_lines<'a>(job: &mut Job, est: &'a Estimate, scope: &BidScope) -> Vec<&'a SheetLine> {
    est.lines
        .iter()
        .filter(|l| !l.off)
        .filter(|l| match scope {
            BidScope::Division(d) => l.division == Some(*d),
            BidScope::System(s) => system_said(job, &l.path) == *s,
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
        status: priced.iter().map(|l| l.amount.status).max().unwrap_or(Status::Unknown),
        lines: lines.len(),
        left_out: lines.len() - priced.len(),
    }
}

/// A heading or a word under the rows, as it is compared.
fn plain(cell: &str) -> String {
    cell.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches([':', '.']).to_lowercase()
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
}

fn price_cell(cell: &str, per: &str) -> Result<Cell, String> {
    let word = cell.replace('.', "").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    Ok(match word.as_str() {
        "incl" | "included" | "inc" | "nc" | "n/c" | "no charge" => Cell::NoCharge,
        "nic" | "not included" | "excluded" | "by others" => Cell::Excluded,
        "n/a" | "na" | "-" | "$-" | "$ -" => Cell::Empty,
        _ => figure(cell, per)?.map_or(Cell::Empty, Cell::Figure),
    })
}

/// A row of the bid request as it is laid out from the job now: the thing, the line, its quantity and unit, and its cells
/// under the headings (`export::BID_HEADINGS`).
struct Asked {
    on: String,
    line: String,
    quantity: Option<f64>,
    unit: String,
    cells: Vec<String>,
}

/// The request's own words above its headings and under its rows, each with how many rows it stands from the headings. His
/// sheet's are set against them (call 454): each is his once.
struct Words {
    ours: Vec<(i64, String, bool)>,
    /// Where his sheet has words that are none of ours.
    his: Vec<i64>,
}

impl Words {
    /// Whether these words are the request's, and not met before.
    fn take(&mut self, words: &str) -> bool {
        let one = self.ours.iter_mut().find(|(_, w, met)| !met && same(w, words));
        one.map(|w| w.2 = true).is_some()
    }
    /// The words his sheet no longer has, but for those he wrote his own over.
    fn gone(&self) -> Vec<String> {
        self.ours.iter().filter(|(at, w, met)| !met && !self.his.contains(at) && !export::is_to_verify_said(w)).map(|(_, w, _)| format!("{GONE}: {w}")).collect()
    }
}

/// What is said of a cell of the request that is empty on his sheet.
const GONE: &str = "taken out";

/// Whether his cell is ours: figures as figures, words without regard to capitals or the spaces round them.
fn same(ours: &str, his: &str) -> bool {
    let x = |c: &str| c.trim().parse::<f64>().ok().filter(|x| x.is_finite());
    plain(ours) == plain(his) || matches!((x(ours), x(his)), (Some(a), Some(b)) if (a - b).abs() <= 1e-9 * a.abs().max(1.0))
}

/// The rows of the request for a scope, by the function the request is written by. None where the job has no line in it.
fn request(job: &mut Job, scope: &BidScope) -> Vec<Asked> {
    laid_out(job, scope).1
}

/// The request's own words outside its rows, and its rows.
fn laid_out(job: &mut Job, scope: &BidScope) -> (Words, Vec<Asked>) {
    let none = || (Words { ours: Vec::new(), his: Vec::new() }, Vec::new());
    let division = match scope {
        BidScope::Division(d) => Some(d.number().to_string()),
        _ => None,
    };
    let system = match scope {
        BidScope::System(name) => Some(name.as_str()),
        _ => None,
    };
    let Ok(sheets) = export::lens_out_for(job, export::Lens::Subcontractor, division.as_deref(), system) else { return none() };
    let head = sheets.first().map_or(0, |s| s.head);
    let rows = export::values(&sheets);
    let end = (head + 1..rows.len()).find(|i| rows[*i].is_empty()).unwrap_or(rows.len());
    let ours = (0..head).chain(end..rows.len()).flat_map(|i| rows[i].iter().filter(|c| !c.is_empty()).map(move |c| (i as i64 - head as i64, c.clone(), false))).collect();
    let asked = rows[head + 1..end]
        .iter()
        .filter_map(|r| read_ref(r.first()?).map(|(on, line)| Asked { on, line, quantity: r[3].parse().ok(), unit: r[4].clone(), cells: r.clone() }))
        .collect();
    (Words { ours, his: Vec::new() }, asked)
}

/// Whether his sheet has a row at the quantity and the unit the job has for it.
fn as_asked(a: &Asked, quantity: Option<f64>, unit: &str) -> bool {
    match (a.quantity, quantity) {
        (Some(x), Some(y)) => (x - y).abs() < 1e-4 && plain(&a.unit) == plain(unit),
        (x, y) => x.is_none() && y.is_none(),
    }
}

/// "None" written under Excludes is nothing left out (call 450).
fn leaves_nothing_out(words: &str) -> bool {
    matches!(words.trim().trim_end_matches('.').to_lowercase().as_str(), "" | "none" | "nothing" | "nil" | "n/a" | "na" | "-")
}

/// The columns he numbered his rows in: none of ours, a number on every row that has a Ref, and in it nothing but whole
/// numbers, none past its row's own number, each one more than the last or each as far from its row's own number.
fn numbered_columns(rows: &[Vec<String>], numbers: &[usize], head: usize, at_ref: usize, ours: &[usize]) -> Vec<usize> {
    let widest = rows.iter().map(Vec::len).max().unwrap_or(0);
    let filled = |r: &[String], at: usize| r.get(at).is_some_and(|c| !c.trim().is_empty());
    (0..widest)
        .filter(|at| !ours.contains(at))
        .filter(|at| rows[head + 1..].iter().all(|r| filled(r, *at) || r.get(at_ref).and_then(|c| read_ref(c)).is_none()))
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

/// A line as the bids name it: "wall 1: Hang board"; by its reference where the job has it no more.
fn named(est: &Estimate, path: &str, line: &str) -> String {
    est.lines.iter().find(|l| l.path == path && l.description == line).map(|l| format!("{}: {}", on(l), l.description)).unwrap_or_else(|| line_ref(path, line))
}

/// A row he priced; a row at no charge.
fn is_priced(r: &BidRow) -> bool {
    r.amount.is_some() && !is_free(r)
}
fn is_free(r: &BidRow) -> bool {
    r.amount == Some(0.0) && r.unit_price.unwrap_or(0.0) == 0.0
}

/// A bid set against the request as the job lays it out now (call 449 point 3): one reading, for the reply when a bid comes in
/// and for the list of bids.
struct Against {
    not_priced: Vec<String>,
    free: usize,
    /// Why it is not like for like. None: it is, and its whole stands against the Estimate.
    why: Vec<String>,
    /// His priced rows against the Estimate for those same rows, in words.
    rows: String,
}

fn against(est: &Estimate, asked: &[Asked], b: &Bid) -> Against {
    let of = |r: &BidRow| asked.iter().find(|a| a.on == r.on && a.line == r.line);
    let name = |r: &BidRow| named(est, &r.on, &r.line);
    let not_priced: Vec<String> = asked.iter().filter(|a| !b.rows.iter().any(|r| r.on == a.on && r.line == a.line && r.amount.is_some())).map(|a| named(est, &a.on, &a.line)).collect();
    let free = b.rows.iter().filter(|r| is_free(r)).count();
    let priced: Vec<&BidRow> = b.rows.iter().filter(|r| is_priced(r)).collect();
    let mut why: Vec<String> = Vec::new();
    // One Total for the whole request (call 451): decided at the reading. A row the job has asked for since is not in it.
    let since = asked.iter().filter(|a| !b.rows.iter().any(|r| r.on == a.on && r.line == a.line)).count();
    let short = if b.whole { since } else { not_priced.len() };
    if short > 0 {
        why.push(format!("{} Not priced", so_many(short, "row")));
    }
    if free > 0 {
        why.push(format!("{} at no charge", so_many(free, "row")));
    }
    let said = |q: Option<f64>, unit: &str| q.map(|q| format!("{} {unit}", num(q))).unwrap_or_else(|| "no quantity".into());
    let changed: Vec<String> = b
        .rows
        .iter()
        .filter_map(|r| {
            let a = of(r)?;
            (!as_asked(a, r.quantity, &r.unit)).then(|| format!("{}: the job has {}; his sheet says {}", name(r), said(a.quantity, &a.unit), said(r.quantity, &r.unit)))
        })
        .collect();
    if !changed.is_empty() {
        why.push(format!("{} not at the job's quantity: {}", so_many(changed.len(), "row"), some(&changed, 6)));
    }
    let gone: Vec<String> = b.rows.iter().filter(|r| (r.amount.is_some() || b.whole) && of(r).is_none()).map(name).collect();
    if !gone.is_empty() {
        why.push(format!("{} the job no longer asks for: {}", so_many(gone.len(), "row"), some(&gone, 6)));
    }
    let own = cents(b.own.iter().map(|o| o.amount).sum());
    if !b.own.is_empty() {
        let words: Vec<String> = b.own.iter().map(|o| o.words.clone()).collect();
        why.push(format!("{} on {} of his own: {}", money(own), so_many(b.own.len(), "row"), some(&words, 6)));
    }
    let sum = cents(priced.iter().filter_map(|r| r.amount).sum());
    if let Some(total) = b.total.as_ref().and_then(|t| t.value) {
        if !priced.is_empty() && !adds_up(total, sum, priced.len()) && !adds_up(total, cents(sum + own), priced.len() + b.own.len()) {
            why.push(format!("his Total is {}; his rows come to {}", money(total), money(sum)));
        }
    }
    let left: Vec<String> = [b.excludes.clone()].into_iter().filter(|w| !leaves_nothing_out(w)).chain(b.rows.iter().filter(|r| r.excluded).map(name)).collect();
    if !left.is_empty() {
        why.push(format!("excludes: {}", some(&left, 7)));
    }
    why.extend(unread_said(b));
    // What he bid on that we have no figure for (call 462 A9): each row he priced, or every row under one Total.
    let figured = |r: &BidRow| est.lines.iter().find(|l| l.path == r.on && l.description == r.line && l.amount.value.is_some());
    let nothing: Vec<String> = b.rows.iter().filter(|r| (is_priced(r) || b.whole) && of(r).is_some() && figured(r).is_none()).map(name).collect();
    if !nothing.is_empty() {
        why.push(format!("{} {} nothing of ours to compare with: {}", so_many(nothing.len(), "row"), if nothing.len() == 1 { "has" } else { "have" }, some(&nothing, 6)));
    }
    // Only the rows both sides have a figure for: like with like.
    let pairs: Vec<(f64, &SheetLine)> = priced
        .iter()
        .filter(|r| of(r).is_some())
        .filter_map(|r| Some((r.amount?, figured(r)?)))
        .collect();
    // Those the job no longer asks for; one it asks for with no figure is a reason of its own above.
    let alone = priced.iter().filter(|r| of(r).is_none()).count();
    let rows = if pairs.is_empty() {
        "no priced row of his to set against the Estimate".into()
    } else {
        let his = cents(pairs.iter().map(|(a, _)| a).sum());
        let ours = cents(pairs.iter().filter_map(|(_, l)| l.amount.value).sum());
        let status = pairs.iter().map(|(_, l)| l.amount.status).max().unwrap_or(Status::Unknown);
        let one = pairs.len() == 1;
        format!(
            "his {}priced {} {} to {}, the Estimate for {} {}{}: {}{}",
            if one { String::new() } else { format!("{} ", pairs.len()) },
            if one { "row" } else { "rows" },
            if one { "comes" } else { "come" },
            money(his),
            if one { "that same row" } else { "those same rows" },
            status.flag().trim(),
            money(ours),
            apart(his, ours),
            if alone > 0 { format!(" ({} more of his with no figure of ours beside {})", alone, if alone == 1 { "it" } else { "them" }) } else { String::new() }
        )
    };
    Against { not_priced, free, why, rows }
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
    Division::parse(said.split(',').next().unwrap_or(said)).map(BidScope::Division).map_err(|why| format!("the sheet's scope, {said:?}: {why}"))
}

/// A bid request come back (call 440 point 3), read and kept on the job as `from`'s bid. `rows` are the sheet's, `numbers`
/// the number each has in its file, `unsaved` the cells that hold a formula with no figure saved, `sheet` the file's name. All
/// of it or none of it: a refusal leaves the job as it was. A second bid from one name on one scope takes the first's place.
pub fn bring(job: &mut Job, rows: &[Vec<String>], numbers: &[usize], unsaved: &[(usize, usize)], from: &str, sheet: &str) -> Result<Brought, String> {
    bring_with(job, rows, numbers, unsaved, &[], from, sheet)
}

/// What another tab of his workbook holds, as it is kept unread: the tab, its first words, and how many rows more. None where
/// it holds nothing.
pub fn tab_said(name: &str, rows: &[Vec<String>]) -> Option<String> {
    let mut filled = rows.iter().filter(|r| r.iter().any(|c| !c.trim().is_empty()));
    let first = filled.next()?.iter().filter(|c| !c.trim().is_empty()).map(|c| his_words(c)).collect::<Vec<_>>().join(" ");
    let more = filled.count();
    Some(format!("tab {name}: {first}{}", if more > 0 { format!(" (and {more} more {})", if more == 1 { "row" } else { "rows" }) } else { String::new() }))
}

/// `bring`, with what his file holds beside the sheet, each in words (`tab_said`): none of it is read, and all of it is kept
/// unread (call 454).
pub fn bring_with(job: &mut Job, rows: &[Vec<String>], numbers: &[usize], unsaved: &[(usize, usize)], beside_it: &[String], from: &str, sheet: &str) -> Result<Brought, String> {
    let from = from.trim();
    if from.is_empty() {
        return Err("say whose bid it is: --from \"<name>\"".into());
    }
    let sheet = sheet.rsplit(['/', '\\']).next().unwrap_or(sheet).to_string();
    let head = rows.iter().take(25).position(|r| r.iter().any(|c| plain(c) == "ref")).ok_or("this sheet has no Ref column: it is not a bid request this program wrote (export subcontractor)")?;
    let column = |name: &str| rows[head].iter().position(|c| plain(c) == name);
    let at_ref = column("ref").unwrap_or(0);
    let (at_where, at_scope, at_quantity, at_unit, at_price, at_amount) = (column("where"), column("scope"), column("quantity"), column("unit"), column("unit price"), column("amount"));
    let cell = |r: &[String], at: Option<usize>| at.and_then(|i| r.get(i)).map(|c| c.trim().to_string()).unwrap_or_default();
    let number = |i: usize| numbers.get(i).copied().unwrap_or(i + 1);
    let held = |i: usize, at: Option<usize>| at.is_some_and(|at| unsaved.contains(&(number(i), at)));
    let scope = scope_of(&rows[..head])?;

    let mut bid = Bid { from: from.to_string(), scope: scope.clone(), status: BidStatus::Submitted, total: None, rows: Vec::new(), own: Vec::new(), unread: Vec::new(), whole: false, includes: String::new(), excludes: String::new(), good_until: String::new(), by: String::new(), dated: String::new(), sheet };
    // What is said of a row, under the figures; and each row's name as the sheet has it.
    let mut said: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut at_row: Vec<usize> = Vec::new();
    let mut his_total: Option<f64> = None;
    let mut lump: Option<f64> = None;
    let mut under = false;
    let est = view::estimate(job);
    let (mut lines, asked) = laid_out(job, &scope);
    // The columns that are the request's: the first under each of its headings. Any other is his own (call 454).
    let columns: Vec<Option<usize>> = export::BID_HEADINGS.iter().map(|h| column(&plain(h))).collect();
    let our_columns: Vec<usize> = columns.iter().flatten().copied().collect();
    // What he wrote where the reading has no place for it is kept in his words (call 451 point 2); a column he numbered his
    // rows in is not words.
    let numbered = numbered_columns(rows, numbers, head, at_ref, &our_columns);
    let has = |r: &[String], i: usize| !numbered.contains(&i) && r.get(i).is_some_and(|c| !c.trim().is_empty());
    let words = |r: &[String]| (0..r.len()).filter(|i| has(r, *i)).map(|i| his_words(&r[i])).collect::<Vec<_>>().join(" ");
    let from_head = |i: usize| number(i) as i64 - number(head) as i64;
    for (at, r) in rows[..head].iter().enumerate() {
        for i in (0..r.len()).filter(|i| has(r, *i)) {
            if !lines.take(&r[i]) {
                bid.unread.push(his_words(&r[i]));
                lines.his.push(from_head(at));
            }
        }
    }
    // A heading of his own is words too, but over a column whose cells are said with it.
    let of_a_row = |r: &[String]| r.get(at_ref).is_some_and(|c| read_ref(c).is_some());
    for (i, h) in rows[head].iter().enumerate().filter(|(i, h)| !h.trim().is_empty() && !our_columns.contains(i)) {
        let said_below = rows[head + 1..].iter().any(|r| of_a_row(r) && has(r, i));
        if !(said_below || numbered.contains(&i) && heads_numbers(h)) {
            bid.unread.push(his_words(h));
        }
    }
    for (k, _) in columns.iter().enumerate().filter(|(_, c)| c.is_none()) {
        // Written over: his own heading in its place is said.
        if rows[head].get(at_ref + k).is_none_or(|h| h.trim().is_empty() || our_columns.contains(&(at_ref + k))) {
            bid.unread.push(format!("{GONE}: the {} column", export::BID_HEADINGS[k]));
        }
    }
    let mut touched = false;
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
            match figures.as_slice() {
                [] if unsaved.iter().any(|(row, _)| *row == n) => return Err(format!("row {n}: his {what} is a formula with no figure saved: open the workbook, save it, and bring it in again")),
                [] => {
                    bid.unread.push(words(r));
                    continue;
                }
                [one] if lump.is_none_or(|was| was == *one) => lump = Some(*one),
                [one] => return Err(format!("row {n}: his {what} is {}, and a row above says {}: keep one", money(*one), money(lump.unwrap_or(0.0)))),
                _ => return Err(format!("row {n}: more than one figure for his {what}: keep one")),
            }
            let mut read: Vec<usize> = beside_at(at).into_iter().filter(|i| matches!(figure(&his_words(&r[*i]), ""), Ok(Some(_)))).collect();
            read.push(at);
            bid.unread.extend(stray(&what, &read));
            continue;
        }
        let word = places.into_iter().find_map(|at| export::BID_UNDER.iter().find(|w| plain(&cell(r, Some(at))) == plain(w)).map(|w| (at, w)));
        if let Some((at, word)) = word {
            under = true;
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
                        return Err(format!("row {n}: his Total is a formula with no figure saved: open the workbook, save it, and bring it in again"));
                    }
                    if his_total.is_some() || beside.len() > 1 {
                        return Err(format!("row {n}: more than one figure for his Total: keep one"));
                    }
                    his_total = match beside.first().map(|c| (price_cell(c, ""), figure(c, ""))) {
                        None | Some((Ok(Cell::Empty), _)) => None,
                        Some((_, read)) => read.map_err(|why| format!("row {n}: his Total, {why}"))?,
                    };
                }
                "Includes" => bid.includes = also(&bid.includes),
                "Excludes" => bid.excludes = also(&bid.excludes),
                "Date" => one(&mut bid.dated, a_date),
                "Good until" => one(&mut bid.good_until, a_date),
                _ => one(&mut bid.by, |_| true),
            }
            continue;
        }
        if !(0..r.len()).any(|i| has(r, i)) {
            continue;
        }
        // How many rows are on things still to verify on site is ours, whatever the count the job has now (call 469).
        if export::is_to_verify_said(&words(r)) {
            under = true;
            lines.take(&r[lead]);
            continue;
        }
        // Our own words under the rows: how many lines are not in the list, and the lines it leaves to others, by name.
        if lines.take(&r[lead]) {
            under = true;
            bid.unread.extend((0..r.len()).filter(|i| has(r, *i) && *i != lead).map(|i| his_words(&r[i])));
            continue;
        }
        if under {
            bid.unread.push(words(r));
            lines.his.push(from_head(i));
            continue;
        }
        let name = match (cell(r, at_where), cell(r, at_scope)) {
            (w, s) if w.is_empty() => s,
            (w, s) => format!("{w}: {s}"),
        };
        for (at, what) in [(at_price, "Unit price"), (at_amount, "Amount")] {
            if held(i, at) && cell(r, at).is_empty() {
                return Err(format!("row {n}: {name}: its {what} is a formula with no figure saved: open the workbook, save it, and bring it in again"));
            }
        }
        let unit = cell(r, at_unit);
        let price = price_cell(&cell(r, at_price), &format!("$/{unit}")).map_err(|why| format!("row {n}: {name}: its Unit price, {why}"))?;
        let amount = price_cell(&cell(r, at_amount), "").map_err(|why| format!("row {n}: {name}: its Amount, {why}"))?;
        // A word in one cell and something else in the other: which he means is not ours to pick. A typed 0 is no charge too.
        let clash = || format!("row {n}: {name}: its Unit price says {:?}, and its Amount {:?}: keep one", cell(r, at_price), cell(r, at_amount));
        let nothing = |c: Cell| matches!(c, Cell::NoCharge | Cell::Figure(0.0));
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
        let quantity = match plain(&typed).as_str() {
            "" | "no quantity" => None,
            _ => figure(&typed, "").map_err(|why| format!("row {n}: {name}: its Quantity, {why}"))?,
        };
        let read: Vec<usize> = [Some(at_ref), at_where, at_scope, at_quantity, at_unit, at_price, at_amount].into_iter().flatten().collect();
        // A row of his own, with no Ref: it prices no line of ours, so it is in no sum of our rows, and that is said.
        if first.is_empty() {
            match amount.or(price.map(|p| p * quantity.unwrap_or(1.0))).map(cents) {
                Some(x) if x > 0.0 => {
                    let name = if name.is_empty() { "a row with no words".to_string() } else { name };
                    bid.unread.extend(stray(&name, &read));
                    said.push(format!("row {n}: {name}: a row of his own, with no Ref: its {} is on no line of ours, and not in his bid by the row", money(x)));
                    bid.own.push(BidOwn { words: name, amount: x });
                }
                _ => bid.unread.push(words(r)),
            }
            continue;
        }
        let (path, line) = read_ref(&first).ok_or_else(|| format!("row {n}: its Ref, {first:?}, is not one this program wrote"))?;
        if let Some(j) = bid.rows.iter().position(|b| b.on == path && b.line == line) {
            return Err(format!("rows {} and {n} are the same row, {name}: keep one", at_row[j]));
        }
        // Every cell of our row but his price is the request's own, or it is said with where it stands (call 454).
        let sent = asked.iter().find(|a| a.on == path && a.line == line);
        let stands = match sent {
            Some(a) => format!("{}, {}", a.cells[1], a.line),
            None => named(&est, &path, &line),
        };
        for (k, at) in columns.iter().enumerate().filter_map(|(k, c)| c.map(|c| (k, c))) {
            let heading = export::BID_HEADINGS[k];
            if matches!(heading, "Ref" | "Unit price" | "Amount") || held(i, Some(at)) {
                continue;
            }
            let his = cell(r, Some(at));
            let ours_too = match (sent, heading) {
                // A quantity or a unit that is not the job's is said as that.
                (Some(a), "Quantity" | "Unit") if a.quantity.is_some() || quantity.is_some() || !as_asked(a, quantity, &unit) => true,
                (Some(a), _) => same(&a.cells[k], &his),
                (None, "Scope") => same(&line, &his),
                (None, _) => true,
            };
            if !ours_too {
                bid.unread.push(format!("{stands}, {heading}: {}", if his.is_empty() { GONE.to_string() } else { his_words(&his) }));
            }
        }
        for i in (0..r.len()).filter(|i| has(r, *i) && !our_columns.contains(i)) {
            let under = cell(&rows[head], Some(i));
            bid.unread.push(format!("{stands}{}: {}", if under.is_empty() { String::new() } else { format!(", {under}") }, his_words(&r[i])));
        }
        touched |= [at_price, at_amount].into_iter().flatten().any(|at| !cell(r, Some(at)).is_empty());
        let amount = match (price, amount, quantity) {
            (Some(_), None, None) => return Err(format!("row {n}: {name}: a Unit price, and no quantity to work it by: write the Amount")),
            (Some(p), Some(a), Some(q)) if (cents(p * q) - a).abs() > 0.011 => return Err(format!("row {n}: {name}: {} {unit} at {} is {}, and the Amount says {}: keep the one that is right", num(q), a_price(p), money(cents(p * q)), money(a))),
            (Some(p), None, Some(q)) => Some(cents(p * q)),
            (_, a, _) => a.map(cents),
        };
        // A row the job no longer asks for is said where he priced it (`against`), and here where he did not.
        if sent.is_none() && amount.is_none() && !excluded {
            bid.unread.push(format!("{name}: a row the job no longer asks for"));
        }
        bid.rows.push(BidRow { on: path, line, quantity, unit, unit_price: price, amount, excluded });
        names.push(name);
        at_row.push(n);
    }
    bid.unread.extend(lines.gone());
    // A price or a Total held by a formula with no figure saved was refused above; any other such cell is not read.
    bid.unread.extend(unsaved.iter().filter(|(_, at)| !numbered.contains(at)).map(|(row, _)| format!("row {row}: a formula with no figure saved")));
    bid.unread.extend(beside_it.iter().cloned());

    let his_total = match (his_total, lump) {
        (Some(t), Some(l)) if (t - l).abs() > 0.001 => return Err(format!("his Total is {}, and his lump sum {}: keep one", money(t), money(l))),
        (t, l) => t.or(l),
    };
    let priced = bid.rows.iter().filter(|r| is_priced(r)).count();
    let free = bid.rows.iter().filter(|r| is_free(r)).count();
    let sum = cents(bid.rows.iter().filter_map(|r| r.amount).sum());
    // A Total of nothing beside nothing is nothing filled in (call 451 point 3).
    let his_total = his_total.filter(|t| cents(*t) > 0.0 || priced + free > 0);
    let how = match his_total {
        Some(_) => "his Total".to_string(),
        None if priced > 0 => format!("the sum of {}", so_many(priced, "row")),
        None if free > 0 => format!("{} at no charge", so_many(free, "row")),
        None => return Err(format!("nothing is filled in: no row is priced and there is no Total{}", said.iter().cloned().chain(bid.unread.iter().map(|w| format!("not read: {w}"))).map(|s| format!("; {s}")).collect::<String>())),
    };
    let total = his_total.map(cents).unwrap_or(sum);

    // The sheet against the job (call 449 point 1): a bid is kept only on a scope of this job, by a sheet that is of it.
    let live = scope_lines(job, &est, &scope);
    let ours_of = |r: &BidRow| est.lines.iter().find(|l| l.path == r.on && l.description == r.line);
    if !bid.rows.iter().any(|r| ours_of(r).is_some()) {
        return Err("no row of it names a line of this job: it is not this job's bid request".into());
    }
    if live.is_empty() {
        return Err(format!("the sheet says it is for {}, and the job has no line in {}", scope.said(), scope.said()));
    }
    let outside: Vec<String> = bid.rows.iter().filter(|r| ours_of(r).is_some_and(|l| !l.off && !live.iter().any(|x| std::ptr::eq(*x, l)))).map(|r| named(&est, &r.on, &r.line)).collect();
    if !outside.is_empty() {
        return Err(format!("the sheet says it is for {0}, and {1} of its rows {2} not in {0}: {3}", scope.said(), outside.len(), if outside.len() == 1 { "is" } else { "are" }, some(&outside, 3)));
    }
    // As a supplier's price typed on our list is (call 389): Assumed, and sourced to him and to what he typed it on.
    bid.total = Some(Val::assumed(total, "$", &format!("{from}, typed on our bid request ({}): {how}", bid.sheet)));

    // The bid holds the whole request (call 449 point 2): a row his sheet does not have is there, with no price.
    let missing: Vec<&Asked> = asked.iter().filter(|a| !bid.rows.iter().any(|r| r.on == a.on && r.line == a.line)).collect();
    let new: Vec<String> = missing.iter().map(|a| named(&est, &a.on, &a.line)).collect();
    bid.rows.extend(missing.iter().map(|a| BidRow { on: a.on.clone(), line: a.line.clone(), quantity: a.quantity, unit: a.unit.clone(), unit_price: None, amount: None, excluded: false }));
    // One Total for the whole request, only where all of it was seen (call 451 point 1).
    bid.whole = his_total.is_some_and(|t| cents(t) > 0.01)
        && new.is_empty()
        && !touched
        && bid.rows.iter().all(|r| asked.iter().any(|a| a.on == r.on && a.line == r.line && as_asked(a, r.quantity, &r.unit)))
        && bid.own.is_empty()
        && bid.unread.is_empty()
        && leaves_nothing_out(&bid.excludes);
    let set = against(&est, &asked, &bid);

    let mut notes: Vec<String> = Vec::new();
    if set.why.iter().any(|w| w.starts_with("his Total is ")) {
        notes.push(if total > sum { format!("{} of his Total is on no row", money(cents(total - sum))) } else { format!("his rows come to {} more than his Total", money(cents(sum - total))) });
    }
    for (row, name) in bid.rows.iter().zip(&names).filter(|(r, _)| !asked.iter().any(|a| a.on == r.on && a.line == r.line)) {
        let gone = if ours_of(row).is_some() { "this line is switched off now" } else { "the job no longer has this line" };
        notes.push(format!("{name}: {gone}{}", row.amount.map(|a| format!("; {} of his bid is on it", money(a))).unwrap_or_default()));
    }
    if !new.is_empty() {
        notes.push(format!("{} of the job {} not on his sheet: {}", so_many(new.len(), "line"), if new.len() == 1 { "is" } else { "are" }, some(&new, 6)));
    }
    let own = ours(job, &est, &scope);
    // Said only of like for like (call 462 A9).
    if let Some(v) = own.value.filter(|v| *v > 0.0 && set.why.is_empty()) {
        if total >= v * 2.0 {
            notes.push("his bid is twice the Estimate or more: check what it covers".into());
        } else if total * 2.0 <= v {
            notes.push("his bid is half the Estimate or less: check what it covers".into());
        }
    }

    // Kept: in the place of an earlier one of his on this scope, else as a new bid.
    check::bid("this bid", Kind::Bid, &bid)?;
    let earlier = {
        let mut q = job.world.query::<(&Node, &Bid)>();
        q.iter(&job.world).find(|(_, b)| b.scope == scope && check::same_name(&b.from, from)).map(|(n, b)| (n.path.clone(), b.from.clone(), b.total.as_ref().and_then(|t| t.value)))
    };
    let path = match earlier {
        Some((path, called, was)) => {
            bid.from = called;
            notes.insert(0, format!("it takes the place of his bid of {}", was.map(money).unwrap_or_else(|| "no total".into())));
            path
        }
        None => {
            let root = job.world.get::<Node>(job.root()).map(|n| n.path.clone()).ok_or("the job has no root")?;
            job.add(&root, Kind::Bid, &format!("{from}, {}", scope.said()))?
        }
    };
    let mut out = vec![
        format!("{path}: {}, on {}: {:?}", bid.from, scope.said(), bid.status),
        format!("  his bid: {}, {how}; Assumed ({}, typed on our bid request ({}))", money(total), from, bid.sheet),
        format!(
            "  rows priced: {priced}{}; Not priced: {}{}",
            if set.free > 0 { format!("; at no charge: {}", set.free) } else { String::new() },
            set.not_priced.len(),
            if set.not_priced.is_empty() { String::new() } else { format!(" ({})", some(&set.not_priced, 6)) }
        ),
        format!("  the Estimate: {}, {}{}", own.figure(), own.lines_said(), own.value.filter(|_| set.why.is_empty()).map(|v| format!("; his bid is {}", apart(total, v))).unwrap_or_default()),
    ];
    out.extend(unlike(&set, "  "));
    for (what, words) in [("includes", &bid.includes), ("bid by", &bid.by), ("dated", &bid.dated), ("good until", &bid.good_until)] {
        if !words.is_empty() {
            out.push(format!("  {what}: {words}"));
        }
    }
    out.extend(notes.into_iter().chain(said).map(|n| format!("  {n}")));
    job.put(&path, bid)?;
    Ok(Brought { path, said: out })
}

/// A unit price as he typed it, with its dollar sign: to the cent, and past it where he wrote past it.
fn a_price(p: f64) -> String {
    format!("${}", view::rate(p))
}

/// What he wrote under Includes, Excludes and Good until, a line each, for the builder to weigh (call 454). What he excludes
/// is a reason of its own (`against`), but where it says that nothing is.
fn in_his_words(b: &Bid) -> Vec<String> {
    let excludes = if leaves_nothing_out(&b.excludes) { b.excludes.as_str() } else { "" };
    [("includes", b.includes.as_str()), ("excludes", excludes), ("good until", b.good_until.as_str())]
        .into_iter()
        .filter(|(_, w)| !w.is_empty())
        .map(|(what, w)| format!("{what}: {}", w.split_whitespace().collect::<Vec<_>>().join(" ")))
        .collect()
}

/// "2 things on his sheet not read: Sales tax 82.50; ...", six named at most.
fn unread_said(b: &Bid) -> Option<String> {
    (!b.unread.is_empty()).then(|| format!("{} on his sheet not read: {}", so_many(b.unread.len(), "thing"), some(&b.unread, 6)))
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
        let asked = request(job, scope);
        out.push_str(&format!("{}\n  {:<wide$} {:>14}   {}\n", scope.said(), "Estimate", own.figure(), own.lines_said()));
        for (path, b) in all.iter().filter(|(_, b)| b.scope == *scope) {
            let total = b.total.as_ref().and_then(|t| t.value);
            let figure = match &b.total {
                Some(t) if total.is_some() => format!("{}{}", t.status.flag().trim(), money(total.unwrap_or(0.0))),
                _ => "no total".into(),
            };
            let set = against(&est, &asked, b);
            let mut said: Vec<String> = Vec::new();
            match (total, own.value) {
                _ if !set.why.is_empty() => said.push("not like for like".into()),
                (Some(t), Some(v)) => said.push(format!("{}{}", if cents(t - v) > 0.0 { "+" } else { "" }, money(cents(t - v)))),
                _ => {}
            }
            said.push(format!("{:?}", b.status));
            out.push_str(&format!("  {:<wide$} {figure:>14}   {}\n", format!("{} ({path})", b.from), said.join("; ")));
            for w in in_his_words(b) {
                out.push_str(&format!("      {w}\n"));
            }
            for w in set.why.iter().chain(if set.why.is_empty() { None } else { Some(&set.rows) }) {
                out.push_str(&format!("      {w}\n"));
            }
        }
    }
    out
}

/// One bid whole, rows and all, for `show`: nothing where the thing is not a bid.
pub fn shown(job: &mut Job, path: &str) -> Vec<String> {
    let Some(b) = job.find(path).and_then(|e| job.world.get::<Bid>(e)).cloned() else { return Vec::new() };
    let mut out = vec![format!("from {}, on {}: {:?}", b.from, b.scope.said(), b.status)];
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
    let asked = request(job, &b.scope);
    out.extend(unlike(&against(&est, &asked, &b), ""));
    for r in &b.rows {
        let name = match est.lines.iter().find(|l| l.path == r.on && l.description == r.line) {
            Some(l) => format!("{}: {}", on(l), l.description),
            None => format!("{}: the job no longer has this line", line_ref(&r.on, &r.line)),
        };
        let quantity = r.quantity.map(|q| format!("{} {}", num(q), r.unit)).unwrap_or_else(|| "no quantity".into());
        let figure = match (r.unit_price, r.amount) {
            (Some(p), Some(a)) => format!("at {} = {}", a_price(p), money(a)),
            _ if is_free(r) => "no charge".into(),
            (None, Some(a)) => money(a),
            _ if r.excluded => "he excludes it".into(),
            _ => "Not priced".into(),
        };
        out.push(format!("  {name}: {quantity}, {figure}"));
    }
    for o in &b.own {
        out.push(format!("  a row of his own: {}: {}", o.words, money(o.amount)));
    }
    out
}
