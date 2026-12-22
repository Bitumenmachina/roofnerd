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
    /// The lines of the scope that are on, and how many of them have no figure in it.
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

/// The Estimate for a scope. A division's and a cost type's are the estimate's own totals, as its recap prints them; the
/// estimate has no total by system, so a system's is its lines' amounts added the same way: a line with no cost type is in
/// no total, and is counted with those left out.
fn ours(job: &mut Job, est: &Estimate, scope: &BidScope) -> Ours {
    let total = match scope {
        BidScope::Division(d) => est.divisions.iter().find(|t| t.division == *d).map(|t| &t.total),
        BidScope::Class(c) => est.classes.iter().find(|t| t.class == *c).map(|t| &t.total),
        BidScope::System(_) => None,
    };
    if let Some(t) = total {
        return Ours { value: t.value, status: t.status, lines: t.members + t.left_out.len(), left_out: t.left_out.len() };
    }
    let lines = scope_lines(job, est, scope);
    let priced: Vec<&&SheetLine> = lines.iter().filter(|l| l.class.is_some() && l.amount.value.is_some()).collect();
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

/// A row of the bid request as it is laid out from the job now: the thing, the line, its quantity and unit.
struct Asked {
    on: String,
    line: String,
    quantity: Option<f64>,
    unit: String,
}

/// The rows of the request for a scope, by the function the request is written by. None where the job has no line in it.
fn request(job: &mut Job, scope: &BidScope) -> Vec<Asked> {
    let division = match scope {
        BidScope::Division(d) => Some(d.number().to_string()),
        _ => None,
    };
    let system = match scope {
        BidScope::System(name) => Some(name.as_str()),
        _ => None,
    };
    let Ok(sheets) = export::lens_out_for(job, export::Lens::Subcontractor, division.as_deref(), system) else { return Vec::new() };
    let head = sheets.first().map_or(0, |s| s.head);
    export::values(&sheets)
        .into_iter()
        .skip(head + 1)
        .take_while(|r| !r.is_empty())
        .filter_map(|r| read_ref(r.first()?).map(|(on, line)| Asked { on, line, quantity: r[3].parse().ok(), unit: r[4].clone() }))
        .collect()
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
    // One Total and nothing on any row is a lump sum for the whole request (call 450): it stands whole against the Estimate.
    let lump = b.total.as_ref().and_then(|t| t.value).is_some() && b.own.is_empty() && b.rows.iter().all(|r| r.amount.is_none() && !r.excluded);
    if !not_priced.is_empty() && !lump {
        why.push(format!("{} Not priced", so_many(not_priced.len(), "row")));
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
            let same = match (a.quantity, r.quantity) {
                (Some(x), Some(y)) => (x - y).abs() < 1e-4 && plain(&a.unit) == plain(&r.unit),
                (x, y) => x.is_none() && y.is_none(),
            };
            (!same).then(|| format!("{}: the job has {}; his sheet says {}", name(r), said(a.quantity, &a.unit), said(r.quantity, &r.unit)))
        })
        .collect();
    if !changed.is_empty() {
        why.push(format!("{} not at the job's quantity: {}", so_many(changed.len(), "row"), some(&changed, 6)));
    }
    let gone: Vec<String> = b.rows.iter().filter(|r| r.amount.is_some() && of(r).is_none()).map(name).collect();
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
    // "None" written under Excludes is nothing left out (call 450).
    let nothing = |w: &str| matches!(w.trim().trim_end_matches('.').to_lowercase().as_str(), "" | "none" | "nothing" | "nil" | "n/a" | "na" | "-");
    let left: Vec<String> = [b.excludes.clone()].into_iter().filter(|w| !nothing(w)).chain(b.rows.iter().filter(|r| r.excluded).map(name)).collect();
    if !left.is_empty() {
        why.push(format!("excludes: {}", some(&left, 7)));
    }
    // Only the rows both sides have a figure for: like with like.
    let pairs: Vec<(f64, &SheetLine)> = priced
        .iter()
        .filter(|r| of(r).is_some())
        .filter_map(|r| Some((r.amount?, est.lines.iter().find(|l| l.path == r.on && l.description == r.line && l.class.is_some() && l.amount.value.is_some())?)))
        .collect();
    let alone = priced.len() - pairs.len();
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

    let mut bid = Bid { from: from.to_string(), scope: scope.clone(), status: BidStatus::Submitted, total: None, rows: Vec::new(), own: Vec::new(), includes: String::new(), excludes: String::new(), good_until: String::new(), dated: String::new(), sheet };
    // What is said of a row, under the figures; and each row's name as the sheet has it.
    let mut said: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut at_row: Vec<usize> = Vec::new();
    let mut his_total: Option<f64> = None;
    let mut lump: Option<f64> = None;
    let (mut under, mut left_out) = (false, false);
    for (i, r) in rows.iter().enumerate().skip(head + 1) {
        let n = number(i);
        let first = cell(r, Some(at_ref));
        // The word a row begins with, in the Ref column or in the first cell he filled: a column may stand before ours.
        let lead = r.iter().position(|c| !c.trim().is_empty()).unwrap_or(at_ref);
        let places = [at_ref, lead];
        let ours = |i: usize| rows[head].get(i).is_some_and(|h| export::BID_HEADINGS.iter().any(|w| plain(w) == plain(h)));
        let beside = |at: usize| -> Vec<String> {
            let filled = |after: bool| r.iter().enumerate().filter(|(i, c)| (*i > at) == after && *i != at && !c.trim().is_empty() && (after || ours(*i))).map(|(_, c)| his_words(c)).collect::<Vec<_>>();
            Some(filled(true)).filter(|b| !b.is_empty()).unwrap_or_else(|| filled(false))
        };
        if let Some(at) = places.into_iter().find(|at| matches!(plain(&cell(r, Some(*at))).as_str(), "lump sum" | "base bid" | "total bid")) {
            let figures: Vec<f64> = beside(at).iter().filter_map(|c| figure(c, "").ok().flatten()).collect();
            let what = cell(r, Some(at));
            match figures.as_slice() {
                [] if unsaved.iter().any(|(row, _)| *row == n) => return Err(format!("row {n}: his {what} is a formula with no figure saved: open the workbook, save it, and bring it in again")),
                [] => said.push(format!("not read: row {n}: {what}, with no figure")),
                [one] if lump.is_none_or(|was| was == *one) => lump = Some(*one),
                [one] => return Err(format!("row {n}: his {what} is {}, and a row above says {}: keep one", money(*one), money(lump.unwrap_or(0.0)))),
                _ => return Err(format!("row {n}: more than one figure for his {what}: keep one")),
            }
            continue;
        }
        let word = places.into_iter().find_map(|at| export::BID_UNDER.iter().find(|w| plain(&cell(r, Some(at))) == plain(w)).map(|w| (at, w)));
        if let Some((at, word)) = word {
            under = true;
            let beside = beside(at);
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
                "Includes" => bid.includes = beside.join("; "),
                "Excludes" => bid.excludes = beside.join("; "),
                "Date" => bid.dated = beside.join("; "),
                "Good until" => bid.good_until = beside.join("; "),
                _ if !beside.is_empty() => said.push(format!("the sheet says Bid by {:?}", beside.join("; "))),
                _ => {}
            }
            continue;
        }
        if r.iter().all(|c| c.trim().is_empty()) {
            continue;
        }
        // Our own words under the rows: what is not in the list, and what it leaves to others.
        let lead = cell(r, Some(lead));
        left_out |= lead.starts_with("Not in this list") || first.starts_with("Not in this list");
        if under && (left_out || lead.ends_with("not in this list") || first.ends_with("not in this list")) {
            continue;
        }
        let words = || r.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ");
        if under {
            said.push(format!("not read: row {n}: {}", words()));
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
        // A row of his own, with no Ref: it prices no line of ours, so it is in no sum of our rows, and that is said.
        if first.is_empty() {
            match amount.or(price.map(|p| p * quantity.unwrap_or(1.0))).map(cents) {
                Some(x) if x > 0.0 => {
                    let words = if name.is_empty() { "a row with no words".to_string() } else { name };
                    said.push(format!("row {n}: {words}: a row of his own, with no Ref: its {} is on no line of ours, and not in his bid by the row", money(x)));
                    bid.own.push(BidOwn { words, amount: x });
                }
                _ => said.push(format!("not read: row {n}: {}", words())),
            }
            continue;
        }
        let (path, line) = read_ref(&first).ok_or_else(|| format!("row {n}: its Ref, {first:?}, is not one this program wrote"))?;
        if let Some(j) = bid.rows.iter().position(|b| b.on == path && b.line == line) {
            return Err(format!("rows {} and {n} are the same row, {name}: keep one", at_row[j]));
        }
        let amount = match (price, amount, quantity) {
            (Some(_), None, None) => return Err(format!("row {n}: {name}: a Unit price, and no quantity to work it by: write the Amount")),
            (Some(p), Some(a), Some(q)) if (cents(p * q) - a).abs() > 0.011 => return Err(format!("row {n}: {name}: {} {unit} at {} is {}, and the Amount says {}: keep the one that is right", num(q), a_price(p), money(cents(p * q)), money(a))),
            (Some(p), None, Some(q)) => Some(cents(p * q)),
            (_, a, _) => a.map(cents),
        };
        bid.rows.push(BidRow { on: path, line, quantity, unit, unit_price: price, amount, excluded });
        names.push(name);
        at_row.push(n);
    }

    let his_total = match (his_total, lump) {
        (Some(t), Some(l)) if (t - l).abs() > 0.001 => return Err(format!("his Total is {}, and his lump sum {}: keep one", money(t), money(l))),
        (t, l) => t.or(l),
    };
    let priced = bid.rows.iter().filter(|r| is_priced(r)).count();
    let free = bid.rows.iter().filter(|r| is_free(r)).count();
    let sum = cents(bid.rows.iter().filter_map(|r| r.amount).sum());
    let how = match his_total {
        Some(_) => "his Total".to_string(),
        None if priced > 0 => format!("the sum of {}", so_many(priced, "row")),
        None if free > 0 => format!("{} at no charge", so_many(free, "row")),
        None => return Err(format!("nothing is filled in: no row is priced and there is no Total{}", said.iter().map(|s| format!("; {s}")).collect::<String>())),
    };
    let total = his_total.map(cents).unwrap_or(sum);

    // The sheet against the job (call 449 point 1): a bid is kept only on a scope of this job, by a sheet that is of it.
    let est = view::estimate(job);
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
    let asked = request(job, &scope);
    let missing: Vec<&Asked> = asked.iter().filter(|a| !bid.rows.iter().any(|r| r.on == a.on && r.line == a.line)).collect();
    let new: Vec<String> = missing.iter().map(|a| named(&est, &a.on, &a.line)).collect();
    bid.rows.extend(missing.iter().map(|a| BidRow { on: a.on.clone(), line: a.line.clone(), quantity: a.quantity, unit: a.unit.clone(), unit_price: None, amount: None, excluded: false }));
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
    if let Some(v) = own.value.filter(|v| *v > 0.0) {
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
    for (what, words) in [("includes", &bid.includes), ("dated", &bid.dated), ("good until", &bid.good_until)] {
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
    for (what, words) in [("includes", &b.includes), ("excludes", &b.excludes), ("dated", &b.dated), ("good until", &b.good_until), ("sheet", &b.sheet)] {
        if !words.is_empty() {
            out.push(format!("{what}: {words}"));
        }
    }
    let est = view::estimate(job);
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
