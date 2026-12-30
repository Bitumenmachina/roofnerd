//! Tables brought in and written out: a price list, as rows of cells.
//!
//! Ours. BIMCraft has no price, and reads no table (DECISIONS.md call 45). The rows come
//! from `buildos-sheets` (a CSV file, or a sheet of a workbook) and go back to it; what
//! they mean is decided here, and nothing here reads a disk.
//!
//! **A table this program wrote comes back as it went.** Every entered value has a
//! column for how sure it is and one for where it came from, and a figure is written in
//! full (4.1, not 4.10; 0.30000000000000004 if that is what is held).
//!
//! **Somebody else's table is read by its headings.** A heading is matched to what it
//! means from the short list of words a supplier or an estimator heads such a column
//! with. A column that is not used is named. A row that is not used is listed with why.
//! Nothing in the file is dropped without being said. A table with no column for what a
//! price list has to have (what, by what unit, how much) is refused whole.
//!
//! All of one table is brought in or none of it: the rows that can be used are, in one
//! step, and the job is checked whole after; if that fails the job is as it was.

use std::collections::BTreeMap;

use crate::check;
use crate::components::{Kind, Node, Order, Supply};
use crate::editing::{all_or_nothing, Entered};
use crate::job::Job;
use crate::units;
use crate::building::shape::Shape;
use crate::value::{Status, Val};

mod assemblies;
mod cabinet_rules;
mod changed;
mod connections;
mod crew_rates;
mod items;
mod mounting;
mod prices;
mod prior;
mod shapes;
mod sizes;

pub use assemblies::*;
pub use cabinet_rules::*;
pub(crate) use changed::rows_named;
pub(crate) use prices::typed_by_the_square;
pub use connections::*;
pub use crew_rates::*;
pub use items::*;
pub use mounting::*;
pub use prices::*;
pub use prior::*;
pub use shapes::*;

/// The headings of a price list as this program writes it.
pub const PRICE_HEADINGS: [&str; 10] = ["Material", "Bought by", "Price", "Supplier", "How sure", "Source", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: source"];

/// What each column of a price list may be headed, by what it means. Where two columns could both be one thing, the
/// one whose heading stands earlier here is read: a list with both "Unit price" and "Price" reads "Unit price", the
/// yard's own "Price" beside it being as likely the row's total (contract 410Y2 point 3). A price's heading is also read
/// by rule (`price_heading`, call 416 point 2): the headings that say per one come before "price" and "cost". A price
/// word that says per one ("Your price", "Each") comes before a cost word ("Unit cost", "Cost each"): beside the
/// yard's price to the builder, a cost is the yard's own (call 437).
const PRICE_COLUMNS: [(&str, &[&str]); 12] = [
    // A list with a part number and a description heads the number "Item": the words
    // that say what the thing is come first, and "item" last.
    ("material", &["material", "material description", "item description", "description", "product", "name", "item", "what to quote"]),
    ("unit", &["bought by", "unit", "uom", "u/m", "um", "per", "unit of measure", "sold by"]),
    ("price", &["unit price", "price each", "each", "net price", "your price", "unit cost", "cost each", "your cost", "price", "cost"]),
    ("supplier", &["supplier", "vendor", "quoted by"]),
    ("status", &["how sure", "status"]),
    ("source", &["where from", "source"]),
    ("order", &["ordered at", "order factor", "coverage"]),
    ("whole", &["whole ones only"]),
    ("order status", &["ordered at: how sure"]),
    ("order source", &["ordered at: source", "ordered at: where from"]),
    // As this program writes them, on a job that has a price by size or a held quote (call 533).
    ("size priced", &["size priced"]),
    ("held", &["held"]),
];

/// How many rows down a table's headings are looked for: a supplier's list often has
/// its name and a date above them.
const HEADINGS_WITHIN: usize = 25;

/// A figure in full: reading it back gives the same number.
fn exact(x: f64) -> String {
    format!("{}", x + 0.0)
}

fn status_said(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

fn status_read(text: &str) -> Option<Status> {
    match text.trim().to_lowercase().as_str() {
        "known" => Some(Status::Known),
        "assumed" => Some(Status::Assumed),
        "unknown" => Some(Status::Unknown),
        _ => None,
    }
}

/// A heading as it is compared: small letters, one space where there is any, no full
/// stop or colon at its end.
fn heading(text: &str) -> String {
    text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(['.', ':']).trim().to_string()
}

/// The headings of a price that say it is for one, as yards head their quotes (call 416 point 2): looked for before a
/// bare "price" or "cost". A heading that begins "price/", "price per" or "$/" says it too, and is ranked with the
/// price words that say per one: before the first cost word, whose place among the words this is (call 437).
const PER_ONE: usize = 5;

/// What a heading of a price list's price column says, by rule (call 416 point 2): compared in small letters, with
/// what stands in brackets dropped, and a "$" and the spaces round it ("Unit price ($)" is "unit price", "Price/EA"
/// a price per one). Its place among the words for a price, counted as `columns` ranks them, or None.
fn price_heading(text: &str, words: &[&str]) -> Option<usize> {
    // A heading that prices by more than one ("Price/M", "$/MBF", "Price per 100") is not a price for one (contract 410Y4
    // point 4).
    if by_more_than_one(text) {
        return None;
    }
    let mut kept = String::new();
    let mut inside = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' => inside += 1,
            ')' | ']' => inside = inside.saturating_sub(1),
            _ if inside == 0 => kept.push(c),
            _ => {}
        }
    }
    let h = heading(&kept).replace(" /", "/").replace("/ ", "/");
    if h.starts_with("$/") {
        return Some(2 * PER_ONE - 1);
    }
    // "Price per" and no more heads what the price is for, not the price (call 533).
    if PER_HEADINGS.contains(&h.as_str()) {
        return None;
    }
    let h = heading(&h.replace('$', " ")).replace(" /", "/").replace("/ ", "/");
    match words.iter().position(|w| *w == h) {
        Some(at) => Some(2 * at),
        None if h.starts_with("price/") || h.starts_with("price per") => Some(2 * PER_ONE - 1),
        None => None,
    }
}

/// What a column is headed that says what the price beside it is for ("M", "MSF"), where another column has the unit the
/// quantity is in (call 533). Alone, "Per" is the unit, as it was.
const PER_HEADINGS: [&str; 8] = ["per", "priced per", "price per", "cost per", "price uom", "pricing uom", "price unit", "pricing unit"];

/// The words of a heading after "per" or a stroke, in small letters, the brackets' words kept ("Unit price (per M)" is
/// "unit price per m"): what a price is said to be for.
fn per_what(text: &str) -> Option<String> {
    let h = heading(&text.replace(['(', ')', '[', ']'], " ")).replace(" /", "/").replace("/ ", "/");
    let at = [h.rfind("per ").map(|i| i + 4), h.rfind('/').map(|i| i + 1)].into_iter().flatten().max()?;
    let tail = h[at..].trim().trim_end_matches('.').trim().to_string();
    (!tail.is_empty()).then_some(tail)
}

/// Whether a heading says a price by more than one: per thousand (M, MBF, MSF), per hundred (C, CWT), or per a count
/// written as a figure over one ("per 100", "per 1000"), as yards head lumber and fastener prices (contract 410Y4 point 4).
/// Only a heading that is a price's ("price", "cost", "$") or that begins "per".
pub(crate) fn by_more_than_one(text: &str) -> bool {
    let h = heading(&text.replace(['(', ')', '[', ']'], " "));
    if !(h.contains("price") || h.contains("cost") || h.starts_with('$') || h.starts_with("per ")) {
        return false;
    }
    let more = |words: &str| {
        let first = words.split_whitespace().next().unwrap_or("").trim_end_matches('.');
        // A count over one; a year in brackets ("Price (2026)") is not one (call 438).
        let figure = first.replace(',', "").parse::<f64>().ok().filter(|x| !(1900.0..=2100.0).contains(x) || x.fract() != 0.0);
        ["m", "c", "cwt", "mbf", "msf", "mlf", "mfbm", "thousand", "hundred"].contains(&first) || figure.is_some_and(|x| x > 1.0)
    };
    // What stands alone in brackets says it too: "Price (M)", "Price (C)", "Price (100)" (call 437).
    let mut inside = String::new();
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => {
                depth = depth.saturating_sub(1);
                inside.push(' ');
            }
            _ if depth > 0 => inside.push(c),
            _ => {}
        }
    }
    if more(&heading(&inside)) {
        return true;
    }
    per_what(text).is_some_and(|tail| more(&tail))
}

/// The unit a price's heading names ("Price/LF", "$/EA", "Price per sheet"), as written; None where it names none, or
/// names only one of whatever the row is ("$/unit", "Price per unit"). A row in another unit is refused (contract 410Y4
/// point 4), as a row whose price cell names another unit is.
pub(crate) fn heading_unit(text: &str) -> Option<String> {
    if by_more_than_one(text) {
        return None;
    }
    // Only what follows the price's own words: "Price/LF", "Price per LF", "$/LF", "Unit price/LF".
    let h = heading(&text.replace(['(', ')', '[', ']'], " ")).replace(" /", "/").replace("/ ", "/");
    if !(h.starts_with("price/") || h.starts_with("price per ") || h.starts_with("$/") || h.starts_with("unit price/") || h.starts_with("unit price per ")) {
        return None;
    }
    per_what(text)?;
    // The unit as the heading writes it ("LF", not "lf"): the word after the last stroke or "per".
    let t = text.replace(['(', ')', '[', ']'], " ");
    let lower = t.to_ascii_lowercase();
    let at = [lower.rfind("per ").map(|i| i + 4), lower.rfind('/').map(|i| i + 1)].into_iter().flatten().max()?;
    let words: Vec<&str> = t.get(at..)?.split_whitespace().collect();
    let first = words.first()?.trim_end_matches('.');
    // "Price/Sq. Ft." is by the SF: a unit of two words is read whole, and "Sq" with a word after it that makes no unit with
    // it is not the square (contract 461S).
    let unit = match words.get(..2).map(|two| two.join(" ")) {
        Some(two) if units::unit_word(&two).is_some() || first.eq_ignore_ascii_case("sq") => two,
        _ => first.to_string(),
    };
    (!["unit", "one", "item", "1"].contains(&unit.to_ascii_lowercase().as_str())).then_some(unit)
}

/// Which column of a table holds what.
struct Columns {
    at: BTreeMap<&'static str, usize>,
    /// Columns that could have been one thing and were not read for it, by what: a "Price" beside a "Unit price".
    overruled: BTreeMap<&'static str, Vec<usize>>,
    not_used: Vec<String>,
    /// The row the headings are in, counted from 0.
    row: usize,
}

impl Columns {
    fn cell<'a>(&self, row: &'a [String], what: &str) -> &'a str {
        self.at.get(what).and_then(|i| row.get(*i)).map(|s| s.trim()).unwrap_or("")
    }
    fn has(&self, what: &str) -> bool {
        self.at.contains_key(what)
    }
}

/// Find a table's headings: the first row, among the first few, in which every one of
/// `needed` is found. None when no row has them all.
fn columns(rows: &[Vec<String>], known: &[(&'static str, &[&str])], needed: &[&str]) -> Option<Columns> {
    // What a heading means and its place among the words for it (each counted twice over, so that a price's heading read
    // by rule can stand between two): the words as written first, then, for a price, by rule (call 416 point 2).
    let meaning = |cell: &str| -> Option<(&'static str, usize)> {
        let h = heading(cell);
        if let Some((what, words)) = known.iter().find(|(_, words)| words.contains(&h.as_str())) {
            return words.iter().position(|w| *w == h).map(|at| (*what, 2 * at));
        }
        let (what, words) = known.iter().find(|(what, _)| *what == "price")?;
        price_heading(cell, words).map(|at| (*what, at))
    };
    for (r, row) in rows.iter().take(HEADINGS_WITHIN).enumerate() {
        let mut at: BTreeMap<&'static str, usize> = BTreeMap::new();
        let mut ranks: BTreeMap<&'static str, usize> = BTreeMap::new();
        let mut overruled: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
        let mut not_used = Vec::new();
        for (i, cell) in row.iter().enumerate() {
            let h = heading(cell);
            if h.is_empty() {
                continue;
            }
            // Where two columns could both be the same thing ("Item" and "Description"),
            // the one whose heading stands earlier among the words for it is taken, and
            // the other is said not to be used.
            match meaning(cell) {
                Some((what, rank)) => match at.get(what).copied() {
                    None => {
                        at.insert(what, i);
                        ranks.insert(what, rank);
                    }
                    Some(held) if rank < ranks[what] => {
                        not_used.push(row[held].trim().to_string());
                        overruled.entry(what).or_default().push(held);
                        at.insert(what, i);
                        ranks.insert(what, rank);
                    }
                    Some(_) => {
                        not_used.push(cell.trim().to_string());
                        overruled.entry(what).or_default().push(i);
                    }
                },
                None => not_used.push(cell.trim().to_string()),
            }
        }
        if needed.iter().all(|n| at.contains_key(n)) {
            return Some(Columns { at, overruled, not_used, row: r });
        }
    }
    None
}

/// What bringing a table in did, for whoever brought it to read. Nothing in the file is
/// left out of this: a row is counted in `done`, in `same` or in `not_used`, but for two
/// kinds of row of a price list that are counted in one line of `notes`: a row of the sheet
/// to quote left empty (not quoted), and our own row come back unchanged (call 389).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Brought {
    /// Rows under the headings.
    pub rows: usize,
    /// What was set, each said in full.
    pub done: Vec<String>,
    /// Rows that say what the job already holds.
    pub same: usize,
    /// Rows that were not used: the row's number in the file, counted from 1, and why.
    pub not_used: Vec<(usize, String)>,
    /// Columns whose heading is not one this table has a use for.
    pub columns_not_used: Vec<String>,
    /// Rows above the headings, which were not read.
    pub above: usize,
    /// Prices far from what they are compared with, not set (contract 410Y4 point 1): each row's in full.
    pub held: Vec<String>,
    /// Columns headed as a price by more than one ("Price/M"): not read (contract 410Y4 point 4).
    pub columns_by_more: Vec<String>,
    /// What whoever brought it in has to know that is not one row's fate: a column of
    /// the list that was overruled, a row read whose figures do not agree with each
    /// other, part of a row that was not read.
    pub notes: Vec<String>,
    /// The rows counted, for a price list and for a prior estimate.
    pub counts: Option<RowCounts>,
    /// The rows of a price list in `same`, each by its name (call 533).
    pub same_named: Vec<String>,
}

/// What a list's rows came to, each row counted once, for a list whose rows are each one of a thing: prices, or the lines of an
/// estimate (contract 490E, call 490 point 6).
#[derive(Clone, Debug, PartialEq)]
pub struct RowCounts {
    /// What a row is, one and many.
    pub one: &'static str,
    pub many: &'static str,
    /// What is done with it: "set", "kept to compare".
    pub done: &'static str,
    /// How many rows it was done with.
    pub taken: usize,
    /// Rows held: a material's rows by size are one reply and each a row (call 533).
    pub held: usize,
    /// Rows that hold no price for the job to take: left empty by a yard, or the job's own come back.
    pub no_price: usize,
    /// Materials the job did not have, added for a row.
    pub new: usize,
    /// Line items that are only named as a row is, and took its price.
    pub named: usize,
}

impl Brought {
    /// The count of a list brought in, in one unit, with the reason where its figures differ and what the list did besides: "128
    /// rows read, 128 set; 2 materials new to the job", "5 rows read, 3 set: 2 not used". It was the rows read beside the number
    /// of replies ("128 prices read, 130 set"). None for a table whose rows are not each one of a thing.
    pub fn count_said(&self) -> Option<String> {
        let c = self.counts.as_ref()?;
        let mut said = format!("{} {} read, {} {}", self.rows, if self.rows == 1 { c.one } else { c.many }, c.taken, c.done);
        let why: Vec<String> = [(self.same, "already in the job"), (c.held, "held"), (c.no_price, "with no price"), (self.not_used.len(), "not used")].iter().filter(|(n, _)| *n > 0).map(|(n, what)| format!("{n} {what}")).collect();
        if !why.is_empty() {
            said.push_str(&format!(": {}", why.join(", ")));
        }
        if c.new > 0 {
            said.push_str(&format!("; {} new to the job", crate::view::so_many(c.new, "material")));
        }
        if c.named > 0 {
            said.push_str(&format!("; {} of the same name priced by it", crate::view::so_many(c.named, "line item")));
        }
        Some(said)
    }
}

/// The item library the program ships with: a few things of each trade that has any,
/// at typical sizes, every size Assumed and saying so, no maker and no model.
pub const STARTER_ITEMS: &str = include_str!("../../../library/items.csv");

// ---------------------------------------------------------------- an assembly library

/// The headings of an assembly library as this program writes it: one row for each line
/// an assembly puts on what it goes on. After them come three columns for each further
/// figure a line's quantity names (`Figure 1`, `Figure 1: how sure`, `Figure 1: where
/// from`), as many as the line with the most has.
/// The starter library of assemblies the program ships with (`library/sixteen-divisions.csv`):
/// whole assemblies for a house's walls, floors, rooms, roof, openings and runs, with a
/// line in every one of the sixteen divisions and no price in it. It is the file as it
/// stands in the repository, read by the same reader as any other library.
pub const STARTER_LIBRARY: &str = include_str!("../../../library/sixteen-divisions.csv");

/// The shapes the program ships with (`library/shapes.csv`): the forms it draws a vanity, a
/// water closet or a table as, one row a block.
pub const STARTER_SHAPES: &str = include_str!("../../../library/shapes.csv");

// ---------------------------------------------------------------- how a cabinet's code is read

/// The cabinet rules the program ships with (`library/cabinet-rules.csv`): how the letters of a code (B, SB, W, T, F) and the
/// number after them make a box, as a table a person can open, change and bring back (call 215). Every row Assumed.
pub const STARTER_CABINET_RULES: &str = include_str!("../../../library/cabinet-rules.csv");

/// The connections the program ships with (`library/connections.csv`): for the starter items a published rough-in gives a
/// place for, one row a connection, every place and size Assumed, "a typical rough-in; the product is not chosen". The other
/// starter items have none, and `items` counts them.
pub const STARTER_CONNECTIONS: &str = include_str!("../../../library/connections.csv");

