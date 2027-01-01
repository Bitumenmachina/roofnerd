//! The estimate written out for other people: as a workbook whose figures are formulas,
//! as rows of values, and as three lenses on the one estimate.
//!
//! Everything here is laid out from `view::estimate` and `vif::vif`. A lens is the
//! estimate with what its reader is not shown left out, and it says at its head what
//! that is (QUESTIONS.md Q17):
//!
//! * **supplier**: the materials to quote, by what is bought and the unit it is bought
//!   by, with quantities and none of our prices;
//! * **subcontractor**: a bid request (call 440): the scope and quantities of the lines
//!   classed Subcontract, or of one division or system whatever the cost type, with a
//!   place for his price and none of our prices or hours;
//! * **PM**: every line with its hours, what is ordered, its class and its code; the
//!   budget by class; what is to verify in the field. Cost only: no overhead, no profit.
//!
//! In the workbook an amount is a formula (the quantity times the price, to the cent),
//! each class of the recap is a formula over the amounts, and overhead, profit and the
//! price are formulas on those: change a price in the workbook and the price follows.
//! Each formula is written only where it comes to the figure the job has; where it
//! would not, the job's figure is written as a figure and the row says so.

use crate::lines::cents;
use crate::names_out::{in_names, places_said, Names, Place};
use crate::value::Status;
use crate::view::{self, SheetLine};
use crate::{Class, Job, Kind, WorkCode};

pub(crate) mod by_size;
pub(crate) mod not_carried;
pub use by_size::{joists_over_longest, named_rows, Bill, NamedRow, OverLongest};
pub(crate) mod on_systems;
pub(crate) mod request;
mod roof_words;
pub(crate) mod trade_words;
pub(crate) mod yard_size;

pub(crate) use not_carried::with_no_price;
pub use not_carried::{division_asked, receptacles_said};

/// One cell of what is written out.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    None,
    Text(String),
    /// A quantity, a rate or a count: to every place the job holds.
    Number(f64),
    /// A quantity that is a whole number, shown as one (34, not 34.00): the yard's sheet (call 418 point 6).
    Whole(f64),
    Dollars(f64),
    /// A formula as a workbook writes it, and what it comes to in the job (dollars).
    Formula { text: String, value: Option<f64> },
    /// A formula that counts (so many lines), and the count in the job: shown as a
    /// whole number, never as dollars (M21-5: "$1.00" lines).
    FormulaCount { text: String, value: usize },
    /// A formula that comes to a quantity (a cost type's hours), and the quantity in the job; to nothing where there is none.
    FormulaNumber { text: String, value: Option<f64> },
    /// A formula that, in the job as it stands, comes to a word or to nothing: "none"
    /// for a cost type with no priced line yet, nothing for an amount with no price
    /// yet. It turns to a figure when what it rests on is filled in on the sheet.
    FormulaText { text: String, shown: String },
}

impl Out {
    /// The cell as a file of values writes it: a formula is what it comes to.
    pub fn said(&self) -> String {
        match self {
            Out::None => String::new(),
            Out::Text(s) => s.clone(),
            Out::Number(x) | Out::Whole(x) | Out::FormulaNumber { value: Some(x), .. } => format!("{}", x + 0.0),
            Out::Dollars(x) | Out::Formula { value: Some(x), .. } => format!("{:.2}", x + 0.0),
            Out::Formula { value: None, .. } | Out::FormulaNumber { value: None, .. } => String::new(),
            Out::FormulaCount { value, .. } => value.to_string(),
            Out::FormulaText { shown, .. } => shown.clone(),
        }
    }
}

/// What is drawn and has nothing priced on it, said at the price in the owner's words: "Leaves out: 2 pipes, not priced" (contract
/// 538F point 7).
fn leaves_out_said(job: &mut Job) -> Option<String> {
    let bare = view::pricing(job).not_priced;
    (!bare.is_empty()).then(|| format!("Leaves out: {}, not priced", bare.iter().map(|(k, n)| k.so_many(*n)).collect::<Vec<_>>().join(", ")))
}

fn text(s: impl Into<String>) -> Out {
    Out::Text(s.into())
}

/// One sheet of what is written out. `head` is the row of headings, counted from 0.
#[derive(Clone, Debug, PartialEq)]
pub struct OutSheet {
    pub name: String,
    pub rows: Vec<Vec<Out>>,
    pub head: usize,
    /// How wide each column is best shown, in characters.
    pub widths: Vec<f64>,
    /// The columns whose words wrap in a workbook, so that none is cut at the column's edge (the yard's Note, call 419
    /// point 7).
    pub wrap: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lens {
    Supplier,
    Subcontractor,
    Pm,
}

impl Lens {
    pub fn parse(word: &str) -> Option<Lens> {
        match word {
            "supplier" => Some(Lens::Supplier),
            "subcontractor" | "sub" => Some(Lens::Subcontractor),
            "pm" => Some(Lens::Pm),
            _ => None,
        }
    }
}

/// The units a material is sold whole by, on the yard's sheet (call 411 point 3): a counter pulls a whole roll, a whole
/// gallon, a whole sheet. Their plurals too, whatever the capitals, and the ways a counter writes them (call 418 point 5:
/// gallon, bx, ctn and carton, bdl, rl, sht; each, ea, pc and pcs are EA, read as a price list's row reads them, call
/// 390). Ready-mix is ordered by the whole yard (call 423 point 3, contract 411D): CY is here. Another unit of measure (LF,
/// SF, SY, BF, lb, SQ) is not: a counter cuts it, and a yard sells a roof by the bundle, not the square; nor is a unit not
/// named, which is left as worked out.
pub const SOLD_WHOLE: [&str; 20] = ["EA", "piece", "sheet", "sht", "roll", "rl", "gal", "gallon", "qt", "box", "bx", "carton", "ctn", "bag", "bundle", "bdl", "pail", "tube", "case", "CY"];

/// Whether a material bought by this unit is sold whole (call 411 point 3), the unit read through the words a price
/// list's row takes for a counter's count (`tables::list_unit`).
pub fn sold_whole(unit: &str) -> bool {
    let unit = crate::tables::list_unit(unit).to_lowercase();
    SOLD_WHOLE.iter().map(|w| w.to_lowercase()).any(|w| unit == w || unit == format!("{w}s") || unit == format!("{w}es"))
}

/// What the yard's sheet quotes of a job's total in a unit (call 411 point 2): the total to the four places the sheet
/// holds; where the unit is sold whole and that is not a whole number, the whole number to buy, rounded up once, and
/// beside it the figure it was rounded from. A total within a ten-thousandth of a whole number is that number.
pub fn bought_whole(total: f64, unit: &str) -> (f64, Option<f64>) {
    let held = (total * 10000.0).round() / 10000.0;
    if sold_whole(unit) && (held - held.round()).abs() > 1e-9 {
        (held.ceil(), Some(held))
    } else {
        (held, None)
    }
}

/// What the lines of a row rest on, as the yard's Note says it (call 419 point 7): each place's note taken part by part
/// (`; ` parts them), a part many places share said once after its places (`wall 1, wall 2, wall 5: a count is whole`),
/// parts held by the same places said together, a part one place holds said as it was. A count's rounding is the same
/// part on every place (`a count is whole`); on one place alone it keeps its figures (`7.3333 rounded up to 8: a count is
/// whole`). In the order each part is first met.
pub fn said_once(notes: &[(String, String)]) -> String {
    said_once_by(notes, |places| places.join(", "))
}

/// `said_once`, with how the places that share a part are said: the yard's Note counts walls (call 464 part D).
fn said_once_by<P: Clone + PartialEq>(notes: &[(P, String)], say: impl Fn(&[P]) -> String) -> String {
    const COUNT: &str = ": a count is whole";
    // Each part: what it is said as when shared, the places that hold it, and what each said.
    let mut parts: Vec<(String, Vec<P>, Vec<String>)> = Vec::new();
    for (place, note) in notes {
        for part in note.split("; ").filter(|p| !p.is_empty()) {
            let key = if part.ends_with(COUNT) && part.contains(" rounded up to ") { COUNT[2..].to_string() } else { part.to_string() };
            match parts.iter_mut().find(|p| p.0 == key) {
                Some(p) => {
                    if !p.1.contains(place) {
                        p.1.push(place.clone());
                    }
                    if !p.2.iter().any(|s| s == part) {
                        p.2.push(part.to_string());
                    }
                }
                None => parts.push((key, vec![place.clone()], vec![part.to_string()])),
            }
        }
    }
    // Parts held by the same places go under them together.
    let mut groups: Vec<(Vec<P>, Vec<String>)> = Vec::new();
    for (key, places, said) in parts {
        let texts = if places.len() == 1 { said } else { vec![key] };
        match groups.iter_mut().find(|g| g.0 == places) {
            Some(g) => g.1.extend(texts),
            None => groups.push((places, texts)),
        }
    }
    groups.iter().map(|(places, texts)| format!("{}: {}", say(places), texts.join("; "))).collect::<Vec<_>>().join("; ")
}

/// The rows of the yard's sheet (call 389, M5b): the estimate's Material lines that are on, by what is bought and the
/// unit it is bought by, in the order the estimate first names each. What is bought is the line's material, or its
/// description where it names none. The yard's sheet and what buying whole adds (`whole_adds`) are both laid out from
/// these rows, so the two are one rule.
pub fn yard_rows(est: &view::Estimate) -> Vec<(String, String, Vec<&SheetLine>)> {
    let mut groups: Vec<(String, String, Vec<&SheetLine>)> = Vec::new();
    for l in est.lines.iter().filter(|l| !l.off && l.class == Some(Class::Material)) {
        let what = l.material.clone().filter(|m| !m.is_empty()).unwrap_or_else(|| l.description.clone());
        match groups.iter_mut().find(|g| g.0 == what && g.1 == l.priced.unit) {
            Some(g) => g.2.push(l),
            None => groups.push((what, l.priced.unit.clone(), vec![l])),
        }
    }
    groups
}

/// One row of the yard's sheet bought whole above what was worked out, and what that adds (call 411 point 5).
#[derive(Clone, Debug, PartialEq)]
pub struct WholeRow {
    pub what: String,
    pub unit: String,
    /// What the row's lines come to, to the four places the sheet holds, and the whole number the sheet quotes.
    pub worked: f64,
    pub whole: f64,
    /// What the estimate's lines of the row come to; None where one of them has no price.
    pub dollars: Option<f64>,
    /// `dollars` times (the whole number over the figure worked out, less one), to the cent; None where `dollars` is.
    pub adds: Option<f64>,
    pub status: Status,
}

impl WholeRow {
    /// The row as the recap lists it under its sum: "Vapor barrier: 1 roll, 0.381 worked out".
    pub fn said(&self) -> String {
        format!("{}: {}", self.what, self.bought())
    }
    /// What is bought of it, and what was worked out: "1 roll, 0.381 worked out", "31 sheets, 30.375 worked out".
    pub fn bought(&self) -> String {
        format!("{}, {} worked out", crate::units::counted(self.whole, &self.unit), self.worked + 0.0)
    }
}

/// What heads the dollars of what is bought whole, on both windows' and the command line's recap: they are the cost of rounding up, and not what the sheets
/// cost (contract 490E, call 490 point 7).
pub const ROUNDING_UP: &str = "Rounding up";

/// What buying whole adds to the estimate's Material, which the estimate does not carry (call 411 point 5): the rows of
/// the yard's sheet rounded up, each with its dollars; their sum and how many; and what the figure leaves out, so that
/// it says so: rows a line of which has no price, and materials sold whole a line of which has no quantity (call 424
/// point 1).
#[derive(Clone, Debug, PartialEq)]
pub struct WholeAdds {
    pub rows: Vec<WholeRow>,
    /// The sum of the rows that could be worked; None where none could.
    pub dollars: Option<f64>,
    pub status: Status,
    /// Rows worked, and rows not worked for a line with no price.
    pub materials: usize,
    pub not_worked: usize,
    /// Materials sold whole one of whose lines has no quantity: what they will come to is not known, and is not in this.
    pub no_quantity: usize,
}

impl WholeAdds {
    /// The words beside the figure on the recap: "4 materials sold whole; not in the price", and what it leaves out.
    /// None where nothing is bought above what was worked out and nothing is left out.
    pub fn said(&self) -> Option<String> {
        let has = |n: usize| if n == 1 { "has" } else { "have" };
        let mut said = Vec::new();
        if self.materials > 0 {
            said.push(format!("{} sold whole; not in the price", view::so_many(self.materials, "material")));
        }
        match (self.materials, self.not_worked) {
            (_, 0) => {}
            (0, n) => said.push(format!("{} sold whole {} a line with no price", view::so_many(n, "material"), has(n))),
            (_, n) => said.push(format!("{n} more {} a line with no price", has(n))),
        }
        match (said.is_empty(), self.no_quantity) {
            (_, 0) => {}
            (true, n) => said.push(format!("{} sold whole {} a line with no quantity", view::so_many(n, "material"), has(n))),
            (false, n) => said.push(format!("{n} {} a line with no quantity, not in this", has(n))),
        }
        (!said.is_empty()).then(|| said.join("; "))
    }

    /// The recap's rows for it, on the sheet written out and on the screen (call 464 part D): the sum with its words, then
    /// each material it is made of; what each is called, its dollars where they are known, how sure, and what is said beside them.
    /// None where nothing is bought above what was worked out and nothing is left out.
    pub fn recap(&self) -> Vec<(String, Option<f64>, Status, String)> {
        let Some(said) = self.said() else { return Vec::new() };
        let mut out = vec![("Bought whole".to_string(), self.dollars, self.status, said)];
        out.extend(self.rows.iter().map(|r| (r.what.clone(), r.adds, r.status, r.bought())));
        out
    }
}

/// What buying whole adds (call 411 point 5, call 418 point 2): over the rows of the yard's sheet (`yard_rows`) that
/// `bought_whole` rounds up, each row's lines' dollars times (the whole number over the figure worked out, less one), to
/// the cent. A row one of whose counted lines has no price is counted, not worked. A material sold whole one of whose
/// lines has no quantity is counted too, whatever its other lines come to: the figure does not hold what that line
/// will add, and is Assumed at best (call 424 point 1). Nothing here is in any total.
pub fn whole_adds(est: &view::Estimate) -> WholeAdds {
    let mut rows = Vec::new();
    let mut no_quantity = 0;
    for (what, unit, mut lines) in yard_rows(est) {
        // A line under an allowance that stands is asked for at the yard and is not in the
        // estimate's Material: buying it whole adds nothing to that (call 452, W1).
        lines.retain(|l| l.counts());
        // The lines the sheet quotes: those with a quantity (call 418 point 4).
        if sold_whole(&unit) && lines.iter().any(|l| l.priced.value.is_none()) {
            no_quantity += 1;
        }
        let counted: Vec<&SheetLine> = lines.into_iter().filter(|l| l.priced.value.is_some()).collect();
        if counted.is_empty() {
            continue;
        }
        let (whole, worked) = bought_whole(counted.iter().filter_map(|l| l.priced.value).sum::<f64>(), &unit);
        let Some(worked) = worked else { continue };
        let dollars = counted.iter().map(|l| l.amount.value).sum::<Option<f64>>().map(cents);
        let adds = dollars.map(|d| cents(d * (whole / worked - 1.0)));
        let status = counted.iter().map(|l| crate::sure::sum_sure(l.sure())).max().unwrap_or(Status::Known);
        rows.push(WholeRow { what, unit, worked, whole, dollars, adds, status });
    }
    let worked: Vec<&WholeRow> = rows.iter().filter(|r| r.adds.is_some()).collect();
    let status = worked.iter().map(|r| r.status).max().unwrap_or(Status::Known);
    WholeAdds {
        dollars: (!worked.is_empty()).then(|| cents(worked.iter().filter_map(|r| r.adds).sum())),
        status: if no_quantity > 0 { status.max(Status::Assumed) } else { status },
        materials: worked.len(),
        not_worked: rows.len() - worked.len(),
        no_quantity,
        rows,
    }
}

/// What of a row of the yard's sheet is on work that is not new (call 418 point 3), from the row's lines: each kind's
/// own sum in the row's unit, to the four places the sheet holds, in the order the program lists kinds of work
/// (`includes 3 EA on work existing to remain, 2 EA on work to demolish`); `all of it on work existing to remain` where
/// every line is on one such kind; nothing where all of it is new work. Where a kind's lines have no quantity (a row that
/// reads "no quantity"), the kind is named without a sum; a kind whose sum is nothing is not named.
fn work_not_new(lines: &[&SheetLine], unit: &str, work: &std::collections::HashMap<String, &'static str>) -> String {
    const NOT_NEW: [(&str, &str); 3] = [("existing to remain", "work existing to remain"), ("to demolish", "work to demolish"), ("temporary", "temporary work")];
    let of = |l: &SheetLine| work.get(&l.path).copied().unwrap_or("new work");
    if let Some((_, said)) = NOT_NEW.iter().find(|(kind, _)| !lines.is_empty() && lines.iter().all(|l| of(l) == *kind)) {
        return format!("all of it on {said}");
    }
    let each: Vec<String> = NOT_NEW
        .iter()
        .filter(|(kind, _)| lines.iter().any(|l| of(l) == *kind))
        .filter_map(|(kind, said)| match lines.iter().filter(|l| of(l) == *kind).map(|l| l.priced.value).sum::<Option<f64>>() {
            // A part of nothing is not written (call 419 point 3).
            Some(x) if (x * 10000.0).round() == 0.0 => None,
            Some(x) => Some(format!("{} {unit} on {said}", (x * 10000.0).round() / 10000.0 + 0.0)),
            None => Some(said.to_string()),
        })
        .collect();
    if each.is_empty() { String::new() } else { format!("includes {}", each.join(", ")) }
}

/// How many rows of the yard's sheet are to quote (call 418 point 6): the rows under its headings, before what is not in
/// it.
pub fn rows_to_quote(sheet: &OutSheet) -> usize {
    sheet.rows.iter().skip(sheet.head + 1).take_while(|r| !r.is_empty()).count()
}

pub(crate) fn sure(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

/// The job's name, as what is written out of it is headed and as the foot of each page printed says it.
pub fn title(job: &Job) -> String {
    job.world.get::<crate::JobInfo>(job.root()).map(|j| j.title.clone()).unwrap_or_default()
}

/// Whose request or price a sheet is, after its heading: ", from Example Homes", or nothing where the job says no builder
/// (call 505).
fn from_builder(job: &Job) -> String {
    job.builder().map(|b| format!(", {}", crate::owner::from(b))).unwrap_or_default()
}

/// A column's letters as a workbook writes them: A, B, ... Z, AA, AB, ... (M21-11: past
/// Z it wrote "[", and a job with more than twenty-four suppliers a workbook that would
/// not open.)
fn col(mut i: usize) -> String {
    let mut letters = Vec::new();
    loop {
        letters.push((b'A' + (i % 26) as u8) as char);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    letters.iter().rev().collect()
}

/// What a line is on, as a reader outside the job is told: the job itself has no name
/// but its place in the file, and is "the job".
pub(crate) fn on(l: &SheetLine) -> String {
    if l.kind == Kind::Job && l.element == l.path {
        "the job".to_string()
    } else {
        l.element.clone()
    }
}

/// How a row's note says a line is switched off, how it says one has no cost type, and how
/// its cost type or its division ends where the line is in no total. An estimate written out
/// and brought back as a prior estimate is read by the same words (call 462 point 7).
pub(crate) const OFF_NOTE: &str = "switched off: in no total";
pub(crate) const NO_TYPE_NOTE: &str = "no cost type: in no row of the recap";
pub(crate) const IN_NO_TOTAL: &str = "(in no total)";

/// What a line's row says of it beside its figures.
fn note_of(l: &SheetLine) -> String {
    let mut said = Vec::new();
    if l.off {
        said.push(OFF_NOTE.to_string());
    }
    // What it comes to is said here and not in the Amount column, which is what adds up.
    if let Some(why) = l.under_allowance_said() {
        said.push(match l.amount.value {
            Some(x) => format!("{why}; comes to {}", view::money(x)),
            None => why.to_string(),
        });
    }
    if let Some(m) = &l.material {
        said.push(format!("made of {m:?}"));
    }
    if let Some(average) = l.average_said() {
        said.push(format!("unit cost is {average}"));
    }
    // Whose crew does it, where the line names another trade than its division's, and that a rate on the line stands over its
    // crew's (call 464 part B).
    if let (true, Some(trade)) = (l.names_trade, &l.trade) {
        said.push(format!("{trade} crew"));
    }
    if l.own_rate && l.amount.value.is_some() && !l.amount.note.is_empty() && l.amount.note != crate::lines::ZERO_PRICE && l.amount.note != crate::lines::ZERO_QUANTITY {
        said.push(l.amount.note.clone());
    }
    // A quantity that holds waste says how much (call 421 point 4).
    if let Some(waste) = l.waste_said() {
        said.push(waste);
    }
    if l.amount.value.is_none() && !l.amount.note.is_empty() {
        said.push(l.amount.note.clone());
    }
    // A line at $0.00 as entered carries the words the screen has (call 389 point 6).
    // And a line whose quantity is 0, as the screen says it (call 390, Y1).
    if l.amount.value.is_some() && (l.amount.note == crate::lines::ZERO_PRICE || l.amount.note == crate::lines::ZERO_QUANTITY) {
        said.push(l.amount.note.clone());
    }
    // What the quantity rests on, where its figure says (call 142).
    if l.quantity.value.is_some() && !l.quantity.note.is_empty() {
        said.push(format!("its quantity: {}", l.quantity.note));
    }
    if l.class.is_none() {
        said.push(NO_TYPE_NOTE.to_string());
    }
    said.join("; ")
}

/// The note of a line on a sheet of values: with what a line with no cost type comes to,
/// since its amount is not in the Amount column, which adds up to the job cost.
fn note_of_values(l: &SheetLine) -> String {
    match l.amount.value {
        Some(x) if l.class.is_none() && l.counts() => format!("{}; comes to {}", note_of(l), view::money(x)),
        _ => note_of(l),
    }
}

/// Every awarded bid in one line, for over a sheet's headings.
fn awards_said(est: &view::Estimate) -> String {
    est.awards.iter().map(view::Award::said).collect::<Vec<_>>().join(". ")
}

/// What the row of an allowance is called on a written estimate, and what a prior estimate reads one back by.
pub(crate) const ALLOWANCE: &str = "Allowance";

/// The estimate: its sheet, its recap and its suppliers side by side. With `formulas`
/// an amount, a total, overhead, profit and the price are formulas; without, figures.
pub fn estimate_out(job: &mut Job, formulas: bool) -> Vec<OutSheet> {
    let est = view::estimate(job);
    let pricing = view::pricing(job);
    // What is in the price twice, or may be, is said wherever the price goes out (call 480 point 6).
    let twice = pricing.counted_twice_said();
    let title = title(job);
    const HEAD: usize = 3;
    let first = HEAD + 2; // the first line's row, as a workbook counts rows (from 1)
    let last = (first + est.lines.len()).saturating_sub(1).max(first);

    let mut rows: Vec<Vec<Out>> = vec![
        vec![text(format!("{title}: the estimate"))],
        vec![text(if formulas { "Each amount is a formula: change a quantity or a price here and the amounts, the recap and the price follow." } else { "Each line of the estimate, as figures." })],
        vec![],
        ["Element", "Line", "Cost type", "Quantity", "Unit", "Unit cost", "Amount", "How sure", "Note", "Division"].iter().map(|h| text(*h)).collect(),
    ];
    // Its quantity at its price; with either cell emptied on the sheet it is empty, and never $0.00 (call 543).
    let times = |n: usize| format!("=IF(OR(D{n}=\"\",F{n}=\"\"),\"\",ROUND(D{n}*F{n},2))");
    // A division as a row of the sheet names it: "7 Thermal and Moisture Protection".
    let named = |d: crate::components::Division| format!("{} {}", d.number(), d.title());
    // What the field found to be another thing and is at the price of what it was (contract 542E).
    let still_priced = crate::found_other::still_priced(job, &est);
    for (i, l) in est.lines.iter().enumerate() {
        let n = first + i;
        let price = l.unit_cost.as_ref().and_then(|v| v.value);
        // The formula only where it is the job's own arithmetic to the cent.
        // The formula only where it is the job's own arithmetic to the cent. A line
        // that lacks a cost type, a quantity or a price has its formula all the same,
        // and it comes to nothing until all three are on the sheet (J17A-6, J17C-3):
        // a line with no cost type is in no total, so its amount stays out of every sum
        // until the cost type is typed in, and then it is in its cost type's and its
        // division's together.
        let waits = format!("=IF(OR(C{n}=\"\",D{n}=\"\",F{n}=\"\"),\"\",ROUND(D{n}*F{n},2))");
        let lacks = l.class.is_none() || l.priced.value.is_none() || price.is_none();
        let amount = match (!l.counts(), l.amount.value, l.priced.value, price) {
            (true, _, _, _) => Out::None,
            (_, _, _, _) if !formulas && !l.in_the_price() => Out::None,
            (_, _, _, _) if formulas && lacks => Out::FormulaText { text: waits, shown: String::new() },
            (_, None, _, _) => Out::None,
            (_, Some(a), Some(q), Some(p)) if formulas && (cents(q * p) - a).abs() < 0.005 => Out::Formula { text: times(n), value: Some(a) },
            (_, Some(a), _, _) => Out::Dollars(a),
        };
        let mut note = if formulas { note_of(l) } else { note_of_values(l) };
        // In-house work: what its hours are worked from, so they can be traced (J23-6:
        // neither the workbook nor the CSV said the rate or what it was a rate over).
        if let (Some(rate), Some(q)) = (l.rate_said(), l.quantity.value) {
            note = [format!("its hours are {} {} at {rate}", view::figure(q, 2), l.quantity.unit), note].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
        }
        if let Some(said) = crate::found_other::on_line(&still_priced, l) {
            note = [note, said].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
        }
        if formulas && matches!(amount, Out::Dollars(_)) {
            note = [note, "this amount is the job's figure, not a formula: it is not this quantity times this price".to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
        }
        rows.push(vec![
            text(on(l)),
            text(l.description.clone()),
            // (In the workbook the cost type of a line that is switched off or under an
            // allowance says it is in no total, as its division does, so that no row of
            // the recap counts it.)
            text(l.class.map(|c| if formulas && !l.counts() { format!("{} {IN_NO_TOTAL}", c.title()) } else { c.title().to_string() }).unwrap_or_default()),
            l.priced.value.map(Out::Number).unwrap_or(Out::None),
            text(l.priced.unit.clone()),
            price.map(Out::Number).unwrap_or(Out::None),
            amount,
            text(if l.off { "" } else { sure(l.sure()) }),
            text(note),
            // Its division. A line that is in no total (switched off, or with no cost
            // type) says so beside it, so no sum by division takes it up.
            // (In the workbook a line with no cost type has no amount until it has one,
            // so its division is written plainly and takes it up when it does.)
            text(match (l.division, !l.counts() || (l.class.is_none() && !formulas)) {
                (None, _) => String::new(),
                (Some(d), false) => named(d),
                (Some(d), true) => format!("{} {IN_NO_TOTAL}", named(d)),
            }),
        ]);
        // As rows of values, whether what the line comes to is in the price (call 462 point 7).
        if !formulas {
            if let Some(row) = rows.last_mut() {
                row.push(text(if l.in_the_price() { "yes" } else { "no" }));
            }
        }
    }
    // The allowances are rows of their own, so that the Amount column comes to the job cost (call 456). In the workbook
    // each is its quantity at its rate, the recap adds these rows, and a prior estimate made from it has them (call 480
    // point 7).
    let allowance_rows = (rows.len() + 1, rows.len() + est.allowance_on.len());
    for (path, name, d) in &est.allowance_on {
        let note = if d.value.is_none() { d.note.clone() } else { "carried in the job cost as an allowance".to_string() };
        if formulas {
            let n = rows.len() + 1;
            let el = pricing.elements.iter().find(|e| &e.path == path);
            let rate = el.and_then(|e| e.rate.as_ref()).and_then(|r| r.value);
            let by = el.and_then(|e| match &e.figure {
                Some((_, unit, figure)) => figure.value.map(|x| (x, unit.clone())),
                None => Some((1.0, "EA".to_string())),
            });
            let amount = match (d.value, &by, rate) {
                (Some(a), Some((q, _)), Some(r)) if (cents(q * r) - a).abs() < 0.005 => Out::Formula { text: times(n), value: Some(a) },
                (a, _, _) => a.map(Out::Dollars).unwrap_or(Out::None),
            };
            rows.push(vec![text(name.clone()), text(ALLOWANCE), Out::None, by.as_ref().map(|b| Out::Number(b.0)).unwrap_or(Out::None), by.map(|b| text(b.1)).unwrap_or(Out::None), rate.map(Out::Number).unwrap_or(Out::None), amount, text(sure(d.status)), text(note), Out::None]);
        } else {
            rows.push(vec![text(name.clone()), text(ALLOWANCE), Out::None, Out::None, Out::None, Out::None, d.value.map(Out::Dollars).unwrap_or(Out::None), text(sure(d.status)), text(note), Out::None, text(if d.value.is_some() { "yes" } else { "no" })]);
        }
    }
    // The awarded bids, in the price or beside it, over the headings (call 538).
    if !est.awards.is_empty() {
        rows[HEAD - 1] = vec![text(awards_said(&est))];
    }
    if !formulas {
        // The allowances in no total, and what is there twice, each in its sentence under the rows.
        let under: Vec<&String> = est.allowances_out.iter().map(|out| &out.2).chain(&twice).collect();
        if !under.is_empty() {
            rows.push(vec![]);
            rows.extend(under.into_iter().map(|said| vec![text(said.clone())]));
        }
        rows[HEAD].push(text("In the price"));
    }
    let sheet = OutSheet { name: "Estimate".into(), rows, head: HEAD, widths: vec![22.0, 44.0, 18.0, 12.0, 7.0, 11.0, 13.0, 10.0, 60.0, 34.0], wrap: vec![] };
    let names = Names::of(job);
    if !formulas {
        return in_names(&names, vec![sheet]);
    }

    // The recap: each class over the sheet's amounts, then the job cost and what is taken on it.
    let mut recap: Vec<Vec<Out>> = vec![vec![text(format!("{title}: the recap"))], vec![], ["", "Amount", "Lines", "Hours", "Note"].iter().map(|h| text(*h)).collect()];
    let class_first = recap.len() + 1;
    // The lines with no price, beside each total: put in once the rows are written.
    let mut no_price: Vec<(usize, Out)> = Vec::new();
    for c in &est.classes {
        // Each cost type is a formula over the sheet's lines of that type, whether or not
        // it has any yet (J17A-6): "none" while it has no line, "no figure" while it has
        // lines and none of them an amount (J17C-7), and a figure as soon as one does.
        let (types, amounts) = (format!("Estimate!$C${first}:$C${last}"), format!("Estimate!$G${first}:$G${last}"));
        let name = c.class.title();
        let rule = format!("=IF(COUNTIFS({types},\"{name}\",{amounts},\">=0\")=0,IF(COUNTIF({types},\"{name}\")=0,\"none\",\"no figure\"),SUMIF({types},\"{name}\",{amounts}))");
        let amount = match c.total.value {
            Some(v) => Out::Formula { text: rule, value: Some(v) },
            None => Out::FormulaText { text: rule, shown: c.total.no_figure().into() },
        };
        // What was so when this was written, and says it is that: a count beside it is live.
        let note = match (c.total.value, c.total.status, c.total.left_out.len()) {
            (_, _, n) if n > 0 => format!("as written: leaves out {n} with no figure"),
            (None, _, _) | (_, Status::Known, _) => String::new(),
            (_, s, _) if c.total.assumed == 0.0 && c.total.unknown == 0.0 => format!("as written: {}", sure(s)),
            // Assumed and Unknown apart (call 565).
            (_, s, _) => {
                let of_it = |x: f64, what: &str| (x != 0.0).then(|| format!("${x:.2} of it rests on something {what}"));
                format!("as written: {}, {}", sure(s), [of_it(c.total.assumed, "assumed"), of_it(c.total.unknown, "unknown")].into_iter().flatten().collect::<Vec<_>>().join(", "))
            }
        };
        let lines = Out::FormulaCount { text: format!("=COUNTIFS({types},\"{name}\",{amounts},\">=0\")"), value: c.total.members };
        let note = match (c.hours_unpriced_said(), note.is_empty()) {
            (Some(more), true) => more,
            (Some(more), false) => format!("{note}; {more}"),
            (None, _) => note,
        };
        let note = match (est.under_allowance_said(|l| l.class == Some(c.class)), note.is_empty()) {
            (Some(more), true) => format!("as written: {more}"),
            (Some(more), false) => format!("{note}; {more}"),
            (None, _) => note,
        };
        // Its hours, over the lines that have an amount, as the job adds them.
        let hours = if c.class.in_hours() {
            let (quantities, units) = (format!("Estimate!$D${first}:$D${last}"), format!("Estimate!$E${first}:$E${last}"));
            let its = format!("{types},\"{name}\",{units},\"{}\",{amounts},\">=0\"", crate::components::HOURS);
            Out::FormulaNumber { text: format!("=IF(COUNTIFS({its})=0,\"\",ROUND(SUMIFS({quantities},{its}),4))"), value: c.hours.filter(|_| c.total.members > 0).map(|h| h.0 + 0.0) }
        } else {
            Out::None
        };
        // Its lines with no amount, because a price or a quantity is not on the sheet. A line of 0 with no price wants none (call 543).
        let quantities = format!("Estimate!$D${first}:$D${last}");
        let unpriced = format!("=COUNTIF({types},\"{name}\")-COUNTIFS({types},\"{name}\",{amounts},\">=0\")-COUNTIFS({types},\"{name}\",{quantities},0)+COUNTIFS({types},\"{name}\",{quantities},0,{amounts},\">=0\")");
        no_price.push((recap.len(), Out::FormulaCount { text: unpriced, value: c.total.left_out.len() }));
        recap.push(vec![text(name), amount, lines, hours, text(note)]);
    }
    // Allowances carried in the price (call 114), on a row of their own: the sum of their rows of the sheet, which
    // the job cost below adds with the rest.
    let mut allowance_row: Option<usize> = None;
    if !est.allowance_on.is_empty() {
        let said = format!("as written: {}, carried in the price as allowances: {}", est.allowances_over_said(), est.allowance_on.iter().filter(|a| a.2.value.is_some()).map(|(_, name, _)| name.as_str()).collect::<Vec<_>>().join(", "));
        allowance_row = Some(recap.len() + 1);
        let its = format!("Estimate!$G${}:$G${}", allowance_rows.0, allowance_rows.1);
        let rule = format!("=IF(COUNT({its})=0,\"no figure\",SUM({its}))");
        let sum = match est.allowances.value {
            Some(v) => Out::Formula { text: rule, value: Some(v) },
            None => Out::FormulaText { text: rule, shown: "no figure".into() },
        };
        no_price.push((recap.len(), Out::FormulaCount { text: format!("=ROWS({its})-COUNT({its})"), value: est.allowance_on.len() - est.allowances.members }));
        recap.push(vec![text("Allowances"), sum, Out::Number(est.allowances.members as f64), Out::None, text(said)]);
    }
    let class_last = recap.len();
    let cost_row = recap.len() + 1;
    // The job cost: "none" until some cost type has a figure; nothing is not $0.00 (J17C-4).
    let cost_rule = format!("=IF(COUNT(B{class_first}:B{class_last})=0,\"none\",SUM(B{class_first}:B{class_last}))");
    let cost = match est.job_cost.value {
        Some(v) => Out::Formula { text: cost_rule, value: Some(v) },
        None => Out::FormulaText { text: cost_rule, shown: "none".into() },
    };
    no_price.push((recap.len(), Out::FormulaCount { text: format!("=SUM(F{class_first}:F{class_last})"), value: no_price.iter().map(|(_, n)| if let Out::FormulaCount { value, .. } = n { *value } else { 0 }).sum() }));
    recap.push(vec![text("Job cost"), cost, Out::FormulaCount { text: format!("=SUM(C{class_first}:C{class_last})"), value: est.job_cost.members }, Out::None, text(if est.job_cost.status == Status::Known || est.job_cost.value.is_none() { String::new() } else { format!("as written: {}", sure(est.job_cost.status)) })]);
    let pct = |v: Option<&crate::Val<f64>>| v.and_then(|v| v.value);
    let (overhead_pct, profit_pct) = (pct(est.markup.as_ref().map(|m| &m.overhead)), pct(est.markup.as_ref().map(|m| &m.profit)));
    match (overhead_pct, profit_pct) {
        // Both percentages entered: overhead, profit and price are formulas on the job
        // cost whether or not it has a figure yet, and follow it when it does.
        (Some(o), Some(p)) => {
            let (o_pct, o_row, p_pct, p_row) = (cost_row + 1, cost_row + 2, cost_row + 3, cost_row + 4);
            let waits = |rule: String, value: Option<f64>| match value {
                Some(v) => Out::Formula { text: rule, value: Some(v) },
                None => Out::FormulaText { text: rule, shown: "no figure".into() },
            };
            recap.push(vec![text("Overhead, percent of the job cost"), Out::Number(o)]);
            recap.push(vec![text("Overhead"), waits(format!("=IF(COUNT(B{cost_row})=0,\"no figure\",ROUND(B{cost_row}*B{o_pct}/100,2))"), est.overhead.value)]);
            recap.push(vec![text("Profit, percent of cost and overhead"), Out::Number(p)]);
            recap.push(vec![text("Profit"), waits(format!("=IF(COUNT(B{cost_row})=0,\"no figure\",ROUND((B{cost_row}+B{o_row})*B{p_pct}/100,2))"), est.profit.value)]);
            // A copy sent with the builder's price states it: a rule here would work out another (call 533).
            let sent = crate::copyback::price_sent(job).is_some();
            recap.push(if sent { vec![text("Price"), est.price.value.map(Out::Dollars).unwrap_or(Out::None), Out::None, Out::None, text(est.price.note.clone())] } else { vec![text("Price"), waits(format!("=IF(COUNT(B{cost_row})=0,\"no figure\",B{cost_row}+B{o_row}+B{p_row})"), est.price.value), Out::None, Out::None, text(if est.price.status == Status::Known || est.price.value.is_none() { String::new() } else { format!("as written: {}", sure(est.price.status)) })] });
        }
        _ => {
            // No figure is made up for what was not entered or could not be worked out.
            for (what, d) in [("Overhead", &est.overhead), ("Profit", &est.profit), ("Price", &est.price)] {
                recap.push(vec![text(what), d.value.map(Out::Dollars).unwrap_or_else(|| text("no figure")), Out::None, Out::None, text(d.note.clone())]);
            }
        }
    }
    // What is drawn and not priced, at the price it is not in (contract 538F point 7).
    recap.extend(leaves_out_said(job).map(|said| vec![text(said)]));
    // What buying whole adds (call 411 point 5): a figure and its words, after the price and under no total, as no
    // formula above reaches a row below the price. The estimate stays exact; this is what the yard is asked for above it.
    let whole = whole_adds(&est);
    for (i, (what, dollars, _, said)) in whole.recap().into_iter().enumerate() {
        // Each material it is made of, under it (call 424 point 2).
        let (what, how) = match i {
            0 if whole.status == Status::Known || dollars.is_none() => (what, String::new()),
            0 => (what, format!("; as written: {}", sure(whole.status))),
            _ => (format!("  {what}"), String::new()),
        };
        if i == 0 {
            recap.push(vec![]);
        }
        recap.push(vec![text(what), dollars.map(Out::Dollars).unwrap_or_else(|| text("no figure")), Out::None, Out::None, text(format!("{said}{how}"))]);
    }
    // Each awarded bid, in the price or beside it (call 538).
    if !est.awards.is_empty() {
        recap.push(vec![]);
        recap.extend(est.awards.iter().map(|a| vec![text(a.said())]));
    }
    // Each allowance that stands over lines, and each thing its lines carry, by name.
    if !est.allowances_standing.is_empty() || !est.carried_by_lines.is_empty() {
        recap.push(vec![]);
        recap.extend(est.allowances_standing.iter().chain(est.carried_rows()).map(|said| vec![text(said.clone())]));
    }
    // What is in the price twice, or may be; and the allowances in no total.
    if !twice.is_empty() {
        recap.push(vec![]);
        recap.extend(twice.iter().map(|said| vec![text(said.clone())]));
    }
    if !est.allowances_out.is_empty() {
        recap.push(vec![]);
        recap.push(vec![text(est.allowances_out_said())]);
        recap.extend(est.allowances_out.iter().map(|out| vec![text(out.2.clone())]));
    }
    // What the price leaves out is said under it, by name.
    // (The job cost's own list holds every line it leaves out: those with no figure and
    // those with no class.)
    let left: Vec<(String, String)> = est.job_cost.left_out.clone();
    if !left.is_empty() {
        recap.push(vec![]);
        recap.push(vec![text(format!("Left out of the job cost, and of everything taken on it: {}", est.left_out_said()))]);
        if let Some(said) = est.no_type_left_out_said() {
            recap.push(vec![text(format!("The price {said}"))]);
        }
        for (who, why) in &left {
            recap.push(vec![text(who.clone()), Out::None, Out::None, Out::None, text(why.clone())]);
        }
    }
    // Beside each total, in a column of its own after the note so that no column moves: how many of its lines have no price (call 543).
    recap[2].push(text("Lines with no price"));
    for (at, count) in no_price {
        recap[at].push(count);
    }
    // The job cost again, division by division: each a formula over the sheet's amounts.
    let mut by_division: Vec<Vec<Out>> = vec![vec![text(format!("{title}: the job cost by division"))], vec![], ["Division", "Amount", "Lines", "Note"].iter().map(|h| text(*h)).collect()];
    let division_first = by_division.len() + 1;
    for d in &est.divisions {
        let (divisions, amounts) = (format!("Estimate!$J${first}:$J${last}"), format!("Estimate!$G${first}:$G${last}"));
        let name = named(d.division);
        let rule = format!("=IF(COUNTIFS({divisions},\"{name}\",{amounts},\">=0\")=0,IF(COUNTIF({divisions},\"{name}\")=0,\"none\",\"no figure\"),SUMIF({divisions},\"{name}\",{amounts}))");
        // A line switched off is written "(in no total)" beside its division and is not
        // counted; one with no cost type has no amount, and the division waits for it.
        let amount = match d.total.value {
            Some(v) => Out::Formula { text: rule, value: Some(v) },
            None => Out::FormulaText { text: rule, shown: d.total.no_figure().into() },
        };
        let note = match (d.total.left_out.len(), d.total.status) {
            (n, _) if n > 0 => format!("as written: leaves out {n} ({})", d.total.left_out.iter().map(|(who, why)| format!("{who}: {}", if why.contains("no cost type") { "no cost type" } else { "no figure" })).collect::<Vec<_>>().join("; ")),
            (_, Status::Known) => String::new(),
            (_, s) => format!("as written: {}", sure(s)),
        };
        let note = if d.total.members == 0 && d.total.left_out.is_empty() { String::new() } else { note };
        let note = match (est.under_allowance_said(|l| l.division == Some(d.division)), note.is_empty()) {
            (Some(more), true) => format!("as written: {more}"),
            (Some(more), false) => format!("{note}; {more}"),
            (None, _) => note,
        };
        let lines = Out::FormulaCount { text: format!("=COUNTIFS({divisions},\"{name}\",{amounts},\">=0\")"), value: d.total.members };
        by_division.push(vec![text(name), amount, lines, text(note)]);
    }
    let division_last = by_division.len();
    // The sixteen together are the model's figure (`Estimate::sixteen`).
    let (in_all, worst, out_of_them) = est.sixteen();
    let sum_note = [if worst == Status::Known { String::new() } else { format!("as written: {}", sure(worst)) }, if out_of_them == 0 { String::new() } else { format!("as written: leaves out {out_of_them}, named above") }].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
    let sum_rule = format!("=IF(COUNT(B{division_first}:B{division_last})=0,\"none\",SUM(B{division_first}:B{division_last}))");
    by_division.push(vec![text("The sixteen divisions"), match in_all {
        Some(x) => Out::Formula { text: sum_rule, value: Some(x) },
        None => Out::FormulaText { text: sum_rule, shown: "none".into() },
    }, Out::None, text(sum_note)]);
    // What is in the job cost and in none of the sixteen: the job cost less the sixteen,
    // so the two still come to the job cost after any change on the sheet (J17A-4).
    {
        let none = &est.no_division;
        // Less what is carried as allowances, which has a row of its own below.
        let allowed = allowance_row.map(|r| format!("-IF(COUNT(Recap!B{r})=0,0,Recap!B{r})")).unwrap_or_default();
        let less = format!("ROUND(Recap!B{cost_row}-SUM(B{division_first}:B{division_last}){allowed},2)");
        let rule = format!("=IF(COUNT(Recap!B{cost_row})=0,\"none\",IF({less}=0,\"none\",{less}))");
        let amount = match none.value {
            Some(v) if v.abs() >= 0.005 => Out::Formula { text: rule, value: Some(v) },
            _ => Out::FormulaText { text: rule, shown: "none".into() },
        };
        let mut note = if none.members > 0 || !none.left_out.is_empty() { "in the job cost, and in none of the sixteen: each such line has no division on the Estimate sheet".to_string() } else { String::new() };
        if none.value.is_some() && none.status != Status::Known {
            note = format!("as written: {}; {note}", sure(none.status));
        }
        if !none.left_out.is_empty() {
            note = format!("{note}; as written: leaves out {} with no figure ({})", none.left_out.len(), none.left_out.iter().map(|(who, _)| who.as_str()).collect::<Vec<_>>().join("; "));
        }
        by_division.push(vec![text("In no division"), amount, Out::Number(none.members as f64), text(note)]);
        if let Some(r) = allowance_row {
            let rule = format!("=IF(COUNT(Recap!B{r})=0,\"no figure\",Recap!B{r})");
            let amount = match est.allowances.value {
                Some(v) => Out::Formula { text: rule, value: Some(v) },
                None => Out::FormulaText { text: rule, shown: "no figure".into() },
            };
            by_division.push(vec![text("Allowances"), amount, Out::Number(est.allowances.members as f64), text("carried in the job cost as allowances, as the recap has them; the sixteen, what is in no division and these come to the job cost")]);
        }
    }
    let mut out = vec![
        sheet,
        OutSheet { name: "Recap".into(), rows: recap, head: 2, widths: vec![46.0, 14.0, 8.0, 10.0, 60.0, 10.0], wrap: vec![] },
        OutSheet { name: "Divisions".into(), rows: by_division, head: 2, widths: vec![40.0, 14.0, 8.0, 60.0], wrap: vec![] },
    ];

    // The suppliers side by side: each line made of a material at each one's price.
    if !est.suppliers.is_empty() {
        let mut rows: Vec<Vec<Out>> = vec![vec![text(format!("{title}: suppliers, side by side{}", if named_rows(&est, false).is_empty() { " (the lines made of a material)" } else { "" }))], vec![]];
        let mut head = vec![text("Line"), text("Ours")];
        head.extend(est.suppliers.iter().map(|s| text(s.clone())));
        rows.push(head);
        // The lines in the totals; and under a heading of their own those under an allowance, which are in none (call 480
        // point 8).
        for (under, generic, each) in [(false, &est.at_generic, &est.at_supplier), (true, &est.under_generic, &est.under_supplier)] {
            let its: Vec<&SheetLine> = est.lines.iter().filter(|l| l.material.is_some() && if under { l.under_allowance } else { l.counts() }).collect();
            let named = named_rows(&est, under);
            if under {
                if its.is_empty() && named.is_empty() {
                    continue;
                }
                rows.push(vec![]);
                rows.push(vec![text("Not in the price: the lines under an allowance")]);
            }
            let from = rows.len() + 1;
            for l in its {
                let mut row = vec![text(format!("{}: {}", on(l), l.description)), l.amount.value.map(Out::Dollars).unwrap_or_else(|| text("no figure"))];
                for s in &est.suppliers {
                    row.push(match l.quotes.get(s) {
                        // A held quote is in no sum: the word, and not its figure (call 538).
                        Some(d) if view::held(d) => text("held"),
                        d => d.and_then(|d| d.value).map(Out::Dollars).unwrap_or_else(|| text("no quote")),
                    });
                }
                rows.push(row);
            }
            // What a yard quoted by its own words on the sheet, ours beside it (call 542).
            for n in &named {
                let mut row = vec![text(n.called.clone()), n.ours.map(Out::Dollars).unwrap_or_else(|| text("no figure"))];
                row.extend(n.at.iter().map(|x| x.map(|x| Out::Dollars(x.0)).unwrap_or_else(|| text("no quote"))));
                rows.push(row);
            }
            // A yard bills whole sheets and rolls: what takes its lines to the quantities its sheet asks (call 538). Ours stands on
            // the estimate's.
            let whole: Vec<Option<f64>> = est.suppliers.iter().enumerate().map(|(k, s)| less_named(view::to_whole(&est, s, under), &named, k)).collect();
            if whole.iter().any(|w| w.is_some()) {
                let mut row = vec![text(TO_WHOLE), text("")];
                row.extend(whole.into_iter().map(|w| w.map(Out::Dollars).unwrap_or(text(""))));
                rows.push(row);
            }
            let to = rows.len();
            if to >= from {
                // A column's total counts its figures before it sums them: the sum of a column of
                // words is 0, and a yard that quoted nothing would read as the lowest.
                let sum = |c: String, value: Option<f64>, none: &str| {
                    let rule = format!("=IF(COUNT({c}{from}:{c}{to})=0,\"{none}\",SUM({c}{from}:{c}{to}))");
                    match value {
                        Some(v) => Out::Formula { text: rule, value: Some(v) },
                        None => Out::FormulaText { text: rule, shown: none.into() },
                    }
                };
                let mut total = vec![text("Total of what each has quoted"), sum(col(1), with_named(generic.value, &named), "no figure")];
                total.extend(each.iter().enumerate().map(|(i, (_, t))| sum(col(i + 2), t.value, "no quote")));
                rows.push(total);
            }
        }
        rows.push(vec![]);
        rows.push(vec![text(TOTALS_ARE)]);
        // A quote that is held is said, and why (call 533).
        let held = crate::pricelist::held_on(&est);
        if !held.is_empty() {
            rows.push(vec![]);
            rows.extend(held.into_iter().map(|h| vec![text(h)]));
        }
        let mut widths = vec![52.0, 14.0];
        widths.extend(est.suppliers.iter().map(|_| 16.0));
        out.push(OutSheet { name: "Suppliers".into(), rows, head: 2, widths, wrap: vec![] });
    }
    in_names(&names, out)
}

/// A total of ours over the lines made of a material, with what ours come to on the rows a yard quoted by their own words.
pub fn with_named(total: Option<f64>, named: &[NamedRow]) -> Option<f64> {
    let ours: Vec<f64> = named.iter().filter_map(|n| n.ours).collect();
    if ours.is_empty() { total } else { Some(crate::lines::cents(total.unwrap_or_default() + ours.iter().sum::<f64>())) }
}

/// What takes a yard's lines to its whole quantities (`view::to_whole`), less what is on those rows, which are whole already.
pub fn less_named(whole: Option<f64>, named: &[NamedRow], yard: usize) -> Option<f64> {
    let on_rows: f64 = named.iter().filter_map(|n| n.at[yard]).map(|x| x.0).sum();
    whole.map(|w| crate::lines::cents(w - on_rows)).filter(|w| *w != 0.0)
}

/// The row of the side by side that takes each yard's lines to what its sheet asks.
pub const TO_WHOLE: &str = "To the sheet's whole quantities";
/// What each yard's total is, said under the side by side (call 538).
pub const TOTALS_ARE: &str = "Each yard's total is its prices on the whole quantities its sheet asks; ours is on the estimate's";

/// What a line's thing is to the work, said as the Work column says it (call 158): a
/// thing with no mark is new work.
fn work_said(job: &mut Job, path: &str) -> &'static str {
    match job.find(path).and_then(|e| job.world.get::<crate::components::Work>(e)).and_then(|w| w.status.value) {
        None | Some(crate::components::WorkStatus::New) => "new work",
        Some(w) => w.said(),
    }
}

/// The system a line's thing is on, by the system's name; blank where it is on none, or
/// where which one is not known.
pub(crate) fn system_said(job: &mut Job, path: &str) -> String {
    let Some(e) = job.find(path) else { return String::new() };
    let Some(s) = job.world.get::<crate::building::InSystem>(e) else { return String::new() };
    if s.0.status == Status::Unknown {
        return String::new();
    }
    let Some(sys) = s.0.value.clone() else { return String::new() };
    job.find(&sys).and_then(|e| job.world.get::<crate::components::Node>(e)).map(|n| n.name.clone()).unwrap_or_default()
}

/// The headings of the bid request (call 440), in the order they are written; it is read back by them. The level a row is on and the
/// size of a run stand last, in columns of their own (contract 469Y): a bid held from before says nothing under them and is set
/// against the job as it was.
pub const BID_HEADINGS: [&str; 14] = ["Ref", "Where", "Scope", "Quantity", "Unit", "How sure", "Note", "Unit price", "Amount", "Work", "Division", "System", "Level", "Size"];

/// The rows under the lines of the bid request, each with an empty cell after it.
pub const BID_UNDER: [&str; 6] = ["Total", "Includes", "Excludes", "Bid by", "Date", "Good until"];

/// The row after them, for an alternate he offers beside his bid (call 542). A request sent before has none, and says nothing by it.
pub const BID_ALTERNATE: &str = "Alternate";

/// What stands before the scope on the bid request's third row, so that the sheet come back says what it was cut to.
pub const BID_SCOPE: &str = "Scope: ";

/// What the yard's sheet says, under its rows, of what the job has none of (call 464 part D); a bid request said it so until
/// contract 501F, and one that does reads back.
pub(crate) const NONE_ON_JOB: &str = "Not in this list: none on the job: ";

/// The reference of one line of one thing: the thing's number, which it keeps for good (`Names::number`; its path on a
/// request written before call 464, which still reads back), and the line's own words, which no other line of that thing has. A line added to the thing, or a thing added to the job, moves neither.
/// So a request had it until contract 501F, and so a line the job has no more is named; a request has it now as `request::reference` writes it.
pub fn line_ref(path: &str, line: &str) -> String {
    format!("{path} \"{line}\"")
}

/// The thing and the line a reference names, as a request writes it now or as one did before. A line comes back in the letters
/// the reference has it in: `request::same_line` sets it beside the job's.
pub fn read_ref(text: &str) -> Option<(String, String)> {
    if let Some(read) = request::read(text) {
        return Some(read);
    }
    let (path, rest) = text.trim().split_once(' ')?;
    let line = rest.trim().strip_prefix('"')?.strip_suffix('"')?;
    (!path.is_empty() && !line.is_empty()).then(|| (path.to_string(), line.to_string()))
}

/// The quantity of the work a line is on, as a subcontractor is shown it (call 440 point 2): what the line is priced in; for
/// a line of hours, the quantity its hours are worked from, never the hours. A figure in hours is no quantity of work.
pub(crate) fn of_the_work(l: &SheetLine) -> crate::Derived {
    let hours = l.rate.is_some() || l.priced.unit == crate::components::HOURS;
    let mut d = if hours { l.quantity.clone() } else { l.priced.clone() };
    if d.unit == crate::components::HOURS {
        d = crate::Derived::refused("", "", &[], "");
    }
    d
}

pub(crate) use crate::sure::things_sure;

/// Whether a quantity is nothing at the four places a sheet holds it to.
pub(crate) fn comes_to_nothing(quantity: f64) -> bool {
    (quantity * 10000.0).round() == 0.0
}

/// The hand a door's row is sent with (call 485), so that nobody quotes or hangs it from a guess: a line on a door counted by the
/// each, the door itself and what is ordered with it. Its casing by the foot has none. `hands`: `building::hand::said`.
fn hand_of<'a>(l: &SheetLine, hands: &'a std::collections::HashMap<String, String>) -> Option<&'a String> {
    hands.get(&l.path).filter(|_| of_the_work(l).unit == "EA")
}

/// How many rows of a bid request are on things in the list to verify, as it says it under them.
fn to_verify_said(rows: usize, clashes_looked_for: bool) -> String {
    let on = if rows == 1 { "1 row is on a thing".to_string() } else { format!("{rows} rows are on things") };
    format!("{on}{TO_VERIFY}{}", if clashes_looked_for { "" } else { NO_CLASHES })
}
const TO_VERIFY: &str = " still to verify on site";

/// What opens the part of a request's Note that says what is still to verify on the row's thing.
const HAS_TO_VERIFY: &str = "to verify on site: ";

/// How many rows of a bid request are of what is drawn with nothing of ours priced on it (contract 533E point 7).
pub fn drawn_with_no_price(sheet: &OutSheet) -> usize {
    sheet.rows.iter().filter(|r| r.len() == BID_HEADINGS.len() && r.get(6).is_some_and(|c| c.said().split("; ").any(|p| p == request::NO_PRICE))).count()
}

/// Whether a request's row, by its Note, carries something to verify: what a page's head counts, and not how sure the row is.
pub(crate) fn carries_to_verify(note: &str) -> bool {
    to_verify_in(note).1.is_some()
}

/// A request's Note in two: what comes before what is to verify, and what is to verify, where it says any: that there is
/// something, or on a request sent before contract 501F, what.
pub(crate) fn to_verify_in(note: &str) -> (&str, Option<&str>) {
    if let Some(before) = note.strip_suffix(request::VERIFY).filter(|b| b.is_empty() || b.ends_with("; ")) {
        return (before.trim_end_matches("; "), Some(request::VERIFY));
    }
    match note.strip_prefix(HAS_TO_VERIFY) {
        Some(said) => ("", Some(said)),
        None => note.split_once(&format!("; {HAS_TO_VERIFY}")).map_or((note, None), |(before, said)| (before, Some(said))),
    }
}
const NO_CLASHES: &str = "; clashes were not looked for";

/// Whether a line under a returned request's rows is that one of ours.
pub(crate) fn is_to_verify_said(line: &str) -> bool {
    let line = line.strip_suffix(NO_CLASHES).unwrap_or(line);
    let Some((n, on)) = line.strip_suffix(TO_VERIFY).and_then(|l| l.split_once(' ')) else { return false };
    n.parse::<usize>().is_ok() && (on == "row is on a thing" || on == "rows are on things")
}

/// One lens on the estimate.
pub fn lens_out(job: &mut Job, lens: Lens) -> Vec<OutSheet> {
    lens_out_for(job, lens, None, None).expect("a list with no filter is always written")
}

/// One lens on the estimate; for the subcontractor's list, one trade's or one system's
/// scope alone (call 158). A division outside 1 to 16, or a system the job does not
/// have, is refused in words. What the filter left out is counted in the list's last line.
pub fn lens_out_for(job: &mut Job, lens: Lens, division: Option<&str>, system: Option<&str>) -> Result<Vec<OutSheet>, String> {
    laid_out_for(job, lens, division, system, false)
}

/// The same; with `with_nothing`, a request's rows of 0 are in it, for a bid priced on a request that had them (call 482 point 3).
pub(crate) fn laid_out_for(job: &mut Job, lens: Lens, division: Option<&str>, system: Option<&str>, with_nothing: bool) -> Result<Vec<OutSheet>, String> {
    laid_out_by_size(job, lens, division, system, with_nothing).map(|l| l.sheets)
}

/// A lens laid out, and what its rows are by size, for the page that sets them under it (contract 469Y).
pub(crate) struct LaidOut {
    pub sheets: Vec<OutSheet>,
    /// The yard's rows in their order: the size of each, where it has one.
    pub sizes: Vec<Option<String>>,
    /// The subs': the feet of each size of a run, level by level.
    pub feet: Vec<by_size::Feet>,
    /// The subs' rows in their order (contract 501F).
    pub asked: Vec<AskedFor>,
    /// Words under the rows as a request had them before, which are ours on one that comes back.
    pub before: Vec<String>,
}

/// What a row of a bid request is of, beside its cells: what a request that comes back is read by.
pub(crate) struct AskedFor {
    pub path: String,
    pub line: String,
    /// What the job works out, before it is written as its trade writes it.
    pub worked: Option<f64>,
    /// Where, Note, Level and Size as a request sent before contract 501F has them.
    pub before: [String; 4],
}

pub(crate) fn laid_out_by_size(job: &mut Job, lens: Lens, division: Option<&str>, system: Option<&str>, with_nothing: bool) -> Result<LaidOut, String> {
    laid_out_as(job, lens, division, system, with_nothing, None, true)
}

/// The things a sub's page is cut to within its division (contract 499P), and what is the lines that leaves out are called: "electrical", "other".
pub(crate) struct Trade {
    pub of: std::collections::HashSet<String>,
    pub others: &'static str,
    /// The trade itself, where the page is one trade's (contract 538F).
    pub named: Option<&'static str>,
}

/// The same for a page, cut to one trade's things as well: a fixture is on the page of every system it is piped to (call 501).
pub(crate) fn laid_out_cut(job: &mut Job, lens: Lens, division: Option<&str>, system: Option<&str>, with_nothing: bool, trade: Option<&Trade>) -> Result<LaidOut, String> {
    laid_out_as(job, lens, division, system, with_nothing, trade, false)
}

/// `priced_once`: a sheet to price, on which a thing on two systems has its row on the first of them alone, and is named on the
/// other's under a head that says where it is priced (contract 501F).
fn laid_out_as(job: &mut Job, lens: Lens, division: Option<&str>, system: Option<&str>, with_nothing: bool, trade: Option<&Trade>, priced_once: bool) -> Result<LaidOut, String> {
    let (mut sizes, mut by_feet, mut asked, mut before) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut division = match division {
        None => None,
        Some(d) if lens == Lens::Subcontractor => Some(crate::components::Division::parse(d)?),
        Some(_) => return Err("only the subcontractor's list is cut to one division".into()),
    };
    // A trade's own word for its half of division 15, as the page takes it (contract 533E point 8).
    let mut its_trade: Option<&'static str> = None;
    let system = match system {
        None => None,
        Some(name) if lens == Lens::Subcontractor => {
            let mut have: Vec<(String, String)> = Vec::new();
            let mut q = job.world.query::<(&crate::components::Node, &crate::building::SystemInfo)>();
            for (n, _) in q.iter(&job.world) {
                have.push((n.path.clone(), n.name.clone()));
            }
            match have.iter().find(|(p, n)| n == name || p == name) {
                Some((_, n)) => Some(n.clone()),
                None if crate::page::a_trade(name).is_some() => {
                    its_trade = crate::page::a_trade(name);
                    if let Some(t) = its_trade.filter(|_| division.is_some_and(|d| d != crate::components::Division::Mechanical)) {
                        return Err(format!("{t} is division 15, Mechanical: leave --division off, or give 15"));
                    }
                    division = Some(crate::components::Division::Mechanical);
                    None
                }
                None if have.is_empty() => return Err(format!("no system called {name:?}: this job has no systems; Plumbing and HVAC are taken too")),
                None => return Err(format!("no system called {name:?}: this job has {}; Plumbing and HVAC are taken too", have.iter().map(|(_, n)| format!("{n:?}")).collect::<Vec<_>>().join(", "))),
            }
        }
        Some(_) => return Err("only the subcontractor's list is cut to one system".into()),
    };
    let est = view::estimate(job);
    let of_its = its_trade.map(|t| Trade { of: est.lines.iter().map(|l| l.path.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().filter(|p| crate::page::is_of_trade(job, p, t)).collect(), others: "other", named: its_trade });
    let trade = of_its.as_ref().or(trade);
    let (title, from) = (title(job), from_builder(job));
    let names = Names::of(job);
    // An awarded bid's own amount is no line of the work: what it covers is asked for as it was.
    let live: Vec<&SheetLine> = est.lines.iter().filter(|l| !l.off && l.kind != Kind::Bid).collect();
    // What each line's thing is to the work, and for the subcontractor's list the system
    // it is on (call 158).
    let work: std::collections::HashMap<String, &'static str> = est.lines.iter().map(|l| (l.path.clone(), work_said(job, &l.path))).collect();
    let systems = (lens == Lens::Subcontractor).then(|| on_systems::Systems::of(job));
    let hands = crate::building::hand::said(job);
    // Whether the filter, if there is one, lets a line through.
    let in_scope = |l: &SheetLine| division.is_none_or(|d| l.division == Some(d)) && system.as_ref().is_none_or(|s| systems.as_ref().is_some_and(|on| on.on(&l.path, s)));
    let wanted = |l: &SheetLine| in_scope(l) && trade.is_none_or(|t| t.of.contains(&l.path));
    let unclassed_all: Vec<&&SheetLine> = live.iter().filter(|l| l.class.is_none()).collect();
    let unclassed: Vec<&&SheetLine> = unclassed_all.iter().copied().filter(|l| wanted(l)).collect();
    // What the job has none of, named on one row under a list (call 464 part D).
    let none_of = |rows: &mut Vec<Vec<Out>>, what: &[String]| {
        if !what.is_empty() {
            rows.push(vec![]);
            rows.push(vec![text(format!("{NONE_ON_JOB}{}", what.join("; ")))]);
        }
    };
    let left_out = |rows: &mut Vec<Vec<Out>>| {
        if !unclassed.is_empty() {
            rows.push(vec![]);
            rows.push(vec![text(format!("Not in this list: {} with no cost type, so the estimate does not say whose it is", if unclassed.len() == 1 { "1 line".to_string() } else { format!("{} lines", unclassed.len()) }))]);
            for l in &unclassed {
                rows.push(vec![text(format!("{}: {}", on(l), l.description))]);
            }
        }
    };
    let sheets = match lens {
        Lens::Supplier => {
            let mut rows: Vec<Vec<Out>> = vec![
                vec![text(format!("{title}: materials to quote{from}"))],
                vec![text("Quantities only, by what is bought and the unit it is bought by. Quote every row. A quantity marked Assumed can change before the order. None of our prices are in this list.")],
                vec![],
                // The yard's price goes in the last column, empty here (call 389 point 1). It says per what (call 410 point
                // 4): a row's total typed in a column headed "Price" was taken as a unit price. A yard's columns (call 411
                // point 4): no count of our lines, and the work said in the Note where it is not new work.
                ["What to quote", "Quantity", "Unit", "How sure", "Note", "Unit price"].iter().map(|h| text(*h)).collect(),
            ];
            // By what is bought and its unit, in the order the estimate first names each: the one rule `whole_adds` reads.
            // A window, a door, framing lumber and sheets are a row for each size they come in, the size first in its Note
            // (call 464 part D; contract 469Y).
            let groups = by_size::rows(job, &est);
            let mut none_on_the_job: Vec<String> = Vec::new();
            for by_size::Row { what, unit, size, lines, said, opening } in &groups {
                let lines: Vec<&SheetLine> = lines.iter().collect();
                let counted: Vec<&SheetLine> = lines.iter().copied().filter(|l| l.priced.value.is_some()).collect();
                let missing: Vec<&SheetLine> = lines.iter().copied().filter(|l| l.priced.value.is_none()).collect();
                // A row quotes the lines that have a quantity and names the rest (call 418 point 4); a row none of whose
                // lines has one reads "no quantity". To the four places a quantity is shown to, as the recap's hours are.
                // A material sold whole is quoted as the whole number to buy, rounded up once on the job's total (call 411
                // point 2); the Note says what it was rounded from. A whole number is written as one (call 418 point 6).
                // Nothing is asked for on a row of nothing: it is named under the list. Where a line of it has no quantity
                // the row is asked for as one with none.
                let comes_to_nothing = !counted.is_empty() && bought_whole(counted.iter().filter_map(|l| l.priced.value).sum::<f64>(), unit).0 == 0.0;
                if comes_to_nothing && missing.is_empty() {
                    none_on_the_job.push(what.clone());
                    continue;
                }
                let (quantity, worked) = if counted.is_empty() || comes_to_nothing {
                    (text("no quantity"), None)
                } else {
                    let (q, worked) = by_size::at_the_counter(counted.iter().filter_map(|l| l.priced.value).sum::<f64>(), unit);
                    (if q == q.round() { Out::Whole(q) } else { Out::Number(q) }, worked)
                };
                // The places left out are parted by ", ": "; " parts the Note's parts and nothing inside one (call 419 point 2).
                // Those with one reason are said together, walls by how many.
                let mut why: Vec<(&str, Vec<Place>)> = Vec::new();
                for l in &missing {
                    match why.iter_mut().find(|w| w.0 == l.priced.note) {
                        Some(w) => w.1.push(Place::of(l)),
                        None => why.push((&l.priced.note, vec![Place::of(l)])),
                    }
                }
                let named = why.iter().map(|(note, places)| if note.is_empty() { places_said(places) } else { format!("{} ({})", places_said(places), names.note(note)) }).collect::<Vec<_>>().join(", ");
                let has = |n: usize| if n == 1 { "has" } else { "have" };
                let left = match missing.len() {
                    0 => String::new(),
                    n if counted.is_empty() || comes_to_nothing => format!("{n} of its lines {} no quantity: {named}", has(n)),
                    n => format!("{n} of its lines {} no quantity and {} not in this: {named}", has(n), if n == 1 { "is" } else { "are" }),
                };
                // What a quantity rests on, said where it is quoted (call 142); a note many lines share once, with its
                // places (call 419 point 7).
                let held = said_once_by(&lines.iter().filter(|l| l.quantity.value.is_some() && !l.quantity.note.is_empty()).map(|l| (Place::of(l), names.note(&l.quantity.note))).collect::<Vec<_>>(), places_said);
                // The Note's parts, `; ` between them (call 418 point 4): what is not in it, the work that is not new, what a
                // rounded row was rounded from, then what a quantity rests on. The work and the How sure are the counted
                // lines'; of a row with none, every line's.
                let basis: &[&SheetLine] = if counted.is_empty() { &lines } else { &counted };
                // A row that leaves a line out is never Known: its quantity can change before the order (call 419 point 1).
                let how_sure = basis.iter().map(|l| l.sure_of(&l.priced)).max().unwrap_or(Status::Known);
                let how_sure = if !missing.is_empty() && !counted.is_empty() { how_sure.max(Status::Assumed) } else { how_sure };
                let how_sure = size.as_ref().map_or(how_sure, |s| s.1.max(how_sure));
                // A waste every counted line holds alike is said after the work, before what it was rounded from (call 421
                // point 4); lines that hold different wastes, or some none, are not said here: each line says its own.
                let waste = match basis.split_first() {
                    Some((one, rest)) if !counted.is_empty() && one.waste.is_some() && rest.iter().all(|l| l.waste == one.waste) => one.waste_said().unwrap_or_default(),
                    _ => String::new(),
                };
                // A door's hand is in its own row's size; what goes on it says whose hand it is for.
                let hung = if *opening { String::new() } else { said_once(&lines.iter().filter_map(|l| Some((on(l), hand_of(l, &hands)?.clone()))).collect::<Vec<_>>()) };
                sizes.push(size.as_ref().map(|s| s.0.clone()));
                let note = [size.as_ref().map(|s| s.0.clone()).unwrap_or_default(), said.join("; "), left, work_not_new(basis, unit, &work), waste, worked.map(|x| format!("{} {unit} worked out", x + 0.0)).unwrap_or_default(), held, hung]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join("; ");
                rows.push(vec![text(what.clone()), quantity, text(unit.clone()), text(sure(how_sure)), text(note), Out::None]);
            }
            none_of(&mut rows, &none_on_the_job);
            left_out(&mut rows);
            vec![OutSheet { name: "To quote".into(), rows, head: 3, widths: vec![40.0, 14.0, 8.0, 10.0, 60.0, 12.0], wrap: vec![4] }]
        }
        Lens::Subcontractor => {
            let mut rows: Vec<Vec<Out>> = vec![
                vec![text(format!("{title}: bid request{from}"))],
                vec![text(request::SAYS)],
                vec![text(format!("{BID_SCOPE}{}", match (division, &system) {
                    _ if its_trade.is_some() => its_trade.unwrap_or_default().to_string(),
                    (Some(d), Some(s)) => format!("{}; {}", crate::BidScope::Division(d).said(), crate::BidScope::System(s.clone()).said()),
                    (Some(d), None) => crate::BidScope::Division(d).said(),
                    (None, Some(s)) => crate::BidScope::System(s.clone()).said(),
                    (None, None) => crate::BidScope::Class(Class::Subcontract).said(),
                }))],
                BID_HEADINGS.iter().map(|h| text(*h)).collect(),
            ];
            // Cut to a division or a system, every line of that scope: a sub prices a scope, not our cost types.
            let cut = division.is_some() || system.is_some() || trade.is_some();
            let (mut left_in_none, mut left) = (false, 0usize);
            let of_others = live.iter().filter(|l| in_scope(l) && !wanted(l)).count();
            let mut none_on_the_job: Vec<(String, String)> = Vec::new();
            // What is on this system and priced on another's request, by that system, in the order first met.
            let mut elsewhere: Vec<(String, Vec<String>)> = Vec::new();
            let mut leave = |l: &SheetLine| {
                left += 1;
                left_in_none |= division.is_some_and(|d| l.division != Some(d)) && l.division.is_none();
            };
            // A row is no surer than the thing it is on (call 469 point 1), marked as the estimate marks it; one on a thing in the list to verify
            // says in its Note what is to verify, and how many there are is said under them (call 482 point 2).
            let list = crate::vif::vif(job);
            let elements = view::elements(job);
            let things = things_sure(job, &elements);
            let mut on_the_list = 0;
            // Each row says its level, and a run its size; what each size comes to is said under the rows (contract 469Y).
            let at = by_size::Places::of(job);
            let roof = roof_words::of(job);
            // A fitting that does not fit its run, and a fixture's connections that meet nothing (contract 538F).
            let joints = crate::joints::Joined::of(job);
            // What came in from a party's copy with a line that has no price says so on its row, as what has no line does (contract
            // 542F). Not every subcontractor's line without one: his price for it is what is asked.
            let unpriced: std::collections::HashSet<String> = with_no_price(job, &est).into_iter().filter(|p| crate::copyback::came_in_a_copy(job, p)).collect();
            let no_price = |l: &SheetLine| if unpriced.contains(&l.path) && not_carried::has_no_price(l) { request::NO_PRICE } else { "" };
            let joints_said = |path: &str| if joints.is_off(path) { crate::joints::KEEPS.to_string() } else { joints.open(path).unwrap_or_default() };
            for l in live.iter().filter(|l| cut || l.class == Some(Class::Subcontract)) {
                if !wanted(l) {
                    // One of another trade in the same scope is counted by itself.
                    if !in_scope(l) {
                        leave(l);
                    }
                    continue;
                }
                let q = of_the_work(l);
                let nothing = q.value.is_some_and(comes_to_nothing);
                if nothing {
                    none_on_the_job.push((l.description.clone(), roof.get(&l.path).map_or_else(|| on(l), |r| r.place.clone())));
                    before.push(format!("{}: {}", on(l), l.description));
                    if !with_nothing {
                        continue;
                    }
                }
                let level = at.level(&l.path).unwrap_or_default();
                if let (true, Some(cut_to), Some(first)) = (priced_once && !nothing, &system, systems.as_ref().and_then(|on| on.first(&l.path))) {
                    if first != cut_to {
                        let place = [on(l), level.to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
                        let said = format!("{place}: {}, {}", l.description, q.value.map(|x| format!("{} {}", view::num(request::quantity(x, &q.unit)), q.unit)).unwrap_or_else(|| "no quantity".into()));
                        match elsewhere.iter_mut().find(|e| e.0 == first) {
                            Some(e) => e.1.push(said),
                            None => elsewhere.push((first.to_string(), vec![said])),
                        }
                        continue;
                    }
                }
                let run = at.runs.get(&l.path).filter(|_| q.unit == "LF");
                if let (Some((size, _)), false) = (run, nothing) {
                    by_size::Feet::add(&mut by_feet, &l.description, size, "LF", at.level(&l.path).unwrap_or_default(), q.value);
                }
                if let (Kind::Fitting, "EA", Some(size), false) = (l.kind, q.unit.as_str(), at.placed.get(&l.path), nothing) {
                    by_size::Feet::add(&mut by_feet, &l.description, size, "EA", at.level(&l.path).unwrap_or_default(), q.value);
                }
                let to_verify = list.to_verify_on(&l.path);
                on_the_list += usize::from(to_verify.is_some() && !nothing);
                // The waste is in what is priced, not in the work a line of hours is on.
                let waste = if l.rate.is_some() { None } else { l.waste_said() };
                // What the sub prices the row by. Why a quantity is Assumed and what there is to verify are the builder's (call
                // 482 point 6); a request sent before this had them, and is read back beside them.
                let hand = hand_of(l, &hands).cloned().unwrap_or_default();
                let waste = waste.unwrap_or_default();
                let joined = |parts: &[&str]| parts.iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join("; ");
                let rests = if q.value.is_none() { q.note.clone() } else if l.quantity.value.is_some() && !l.quantity.note.is_empty() { format!("its quantity: {}", names.note(&l.quantity.note)) } else { String::new() };
                let was = names.said(&joined(&[&rests, &waste, &hand, &to_verify.as_ref().map(|said| format!("{HAS_TO_VERIFY}{said}")).unwrap_or_default()]));
                let up = at.up.get(&l.path).cloned().unwrap_or_default();
                let note = joined(&[no_price(l), &waste, &hand, &up, &joints_said(&l.path), if to_verify.is_some() { request::VERIFY } else { "" }]);
                let size = run.map(|r| &r.0).or_else(|| at.placed.get(&l.path)).cloned().unwrap_or_default();
                let its = roof.get(&l.path);
                asked.push(AskedFor { path: l.path.clone(), line: l.description.clone(), worked: q.value, before: [on(l), was, level.to_string(), size.clone()] });
                rows.push(vec![
                    text(request::reference(&names.number(&l.path), &l.description)),
                    text(its.map_or_else(|| on(l), |r| r.place.clone())),
                    text(l.description.clone()),
                    q.value.map(|x| request::quantity(x, &q.unit)).map(|x| if x == x.round() { Out::Whole(x) } else { Out::Number(x) }).unwrap_or_else(|| text("no quantity")),
                    text(q.unit.clone()),
                    text(sure(run.map_or(l.sure_of(&q), |r| r.1.max(l.sure_of(&q))))),
                    // A quantity that holds waste says how much (call 421 point 4); then a door's hand, how high a thing is set,
                    // and whether anything of it is to verify.
                    text(note),
                    Out::None,
                    Out::None,
                    text(work[&l.path]),
                    text(l.division.map(|d| format!("{} {}", d.number(), d.title())).unwrap_or_default()),
                    text(systems.as_ref().map(|on| on.said(&l.path)).unwrap_or_default()),
                    text(its.map_or_else(|| level.to_string(), |r| r.level.clone())),
                    text(its.map_or(size, |r| r.size.clone())),
                ]);
            }
            // What is drawn of the trade with nothing priced on it is work to price too, and a request that left it out would come back
            // without it: a row each, in the words the lines of its kind go by (contract 533E point 7), on the plain request, on one
            // cut to a trade and on the page alike (contract 538F point 1). On a sheet to price, a thing on two systems is a row of the
            // first's request, and is named on the other's.
            let its_trade = its_trade.or(trade.and_then(|t| t.named));
            for path in crate::page::drawn_no_price(job, division, system.as_deref(), its_trade) {
                let Some((kind, name)) = job.find(&path).and_then(|e| Some((*job.world.get::<Kind>(e)?, job.world.get::<crate::components::Node>(e)?.name.clone()))) else { continue };
                let mut called: Vec<(&str, usize)> = Vec::new();
                let as_its_kind = kind.is_segment() || kind == Kind::Fitting;
                for l in live.iter().filter(|l| as_its_kind && l.kind == kind && matches!(l.class, Some(Class::Material | Class::Subcontract))) {
                    match called.iter_mut().find(|c| c.0 == l.description) {
                        Some(c) => c.1 += 1,
                        None => called.push((&l.description, 1)),
                    }
                }
                let kind_said = kind.said();
                let scope = called.iter().rev().max_by_key(|c| c.1).map_or_else(|| format!("{}{}", kind_said[..1].to_uppercase(), &kind_said[1..]), |c| c.0.to_string());
                if let (true, Some(cut_to), Some(first)) = (priced_once, &system, systems.as_ref().and_then(|on| on.first(&path))) {
                    if first != cut_to && !at.runs.contains_key(&path) {
                        let said = format!("{}: {scope}, 1 EA", [name.as_str(), at.level(&path).unwrap_or_default()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "));
                        match elsewhere.iter_mut().find(|e| e.0 == first) {
                            Some(e) => e.1.push(said),
                            None => elsewhere.push((first.to_string(), vec![said])),
                        }
                        continue;
                    }
                }
                let run = at.runs.get(&path);
                let long = run.and_then(|_| job.find(&path)).and_then(|e| job.world.get::<crate::components::Measure>(e)?.0.get("true_length").cloned());
                let (worked, unit, known) = match (&run, long) {
                    (None, _) => (Some(1.0), "EA", Status::Known),
                    (_, Some(d)) => (d.value, "LF", d.status),
                    _ => (None, "LF", Status::Unknown),
                };
                let level = at.level(&path).unwrap_or_default().to_string();
                let size = run.map(|r| &r.0).or_else(|| at.placed.get(&path)).cloned().unwrap_or_default();
                if let Some((size, _)) = run {
                    by_size::Feet::add(&mut by_feet, &scope, size, "LF", &level, worked);
                } else if kind == Kind::Fitting {
                    by_size::Feet::add(&mut by_feet, &scope, &size, "EA", &level, worked);
                }
                let to_verify = list.to_verify_on(&path).is_some();
                on_the_list += usize::from(to_verify);
                let up = at.up.get(&path).cloned().unwrap_or_default();
                let note = [request::NO_PRICE, &up, &joints_said(&path), if to_verify { request::VERIFY } else { "" }].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join("; ");
                let thing = things.get(&path).copied().unwrap_or(Status::Unknown);
                asked.push(AskedFor { path: path.clone(), line: scope.clone(), worked, before: [name.clone(), note.clone(), level.clone(), size.clone()] });
                rows.push(vec![
                    text(request::reference(&names.number(&path), &scope)),
                    text(name),
                    text(scope),
                    worked.map(|x| request::quantity(x, unit)).map(|x| if x == x.round() { Out::Whole(x) } else { Out::Number(x) }).unwrap_or_else(|| text("no quantity")),
                    text(unit),
                    text(sure(known.max(thing).max(run.map_or(Status::Known, |r| r.1)))),
                    text(note),
                    Out::None,
                    Out::None,
                    text(work_said(job, &path)),
                    text(division.or_else(|| crate::page::division_of(job, &path)).map(|d| format!("{} {}", d.number(), d.title())).unwrap_or_default()),
                    text(systems.as_ref().map(|on| on.said(&path)).unwrap_or_default()),
                    text(level),
                    text(size),
                ]);
            }
            // A request cut to what has no line asks for nothing (call 449 point 6).
            if cut && rows.len() == 4 && !none_on_the_job.is_empty() {
                return Err(format!("every line in it comes to nothing ({}): there is nothing to send, and nothing was written", before.join("; ")));
            }
            if cut && rows.len() == 4 && !elsewhere.is_empty() {
                return Err(format!("everything on it is priced on the request for {}: there is nothing to send, and nothing was written", elsewhere.iter().map(|e| e.0.as_str()).collect::<Vec<_>>().join(" and ")));
            }
            if cut && rows.len() == 4 {
                if of_others > 0 {
                    return Err("the job has no line of that trade: there is nothing to send, and nothing was written".into());
                }
                let of = [division.map(|d| crate::BidScope::Division(d).said()), system.clone().map(|s| crate::BidScope::System(s).said())];
                let of = of.into_iter().flatten().collect::<Vec<_>>().join(" on ");
                return Err(format!("the job has no line in {of}: there is nothing to send, and nothing was written"));
            }
            if !cut {
                for l in unclassed_all.iter().filter(|l| !wanted(l)) {
                    leave(l);
                }
            }
            rows.push(vec![]);
            rows.extend(BID_UNDER.iter().chain([&BID_ALTERNATE]).map(|w| vec![text(*w), Out::None]));
            if !by_feet.is_empty() {
                // The runs, and then what joins them.
                by_feet.sort_by_key(|f| f.unit != "LF");
                rows.push(vec![]);
                rows.extend(by_feet.iter().map(|f: &by_size::Feet| vec![text(f.said())]));
            }
            if let Some(on) = &systems {
                let place = |job: &mut Job, path: &str| {
                    let name = job.find(path).and_then(|e| job.world.get::<crate::components::Node>(e)).map(|n| n.name.clone()).unwrap_or_default();
                    [name.as_str(), at.level(path).unwrap_or_default()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
                };
                rows.extend(not_carried::under(job, not_carried::Cut { division, system: system.as_deref(), trade: its_trade }, on, &place));
            }
            for (first, things) in elsewhere {
                rows.push(vec![]);
                rows.push(vec![text(request::priced_on(&first))]);
                rows.extend(things.into_iter().map(|t| vec![text(t)]));
            }
            if !none_on_the_job.is_empty() {
                rows.push(vec![]);
                rows.push(vec![text(request::none_of(&none_on_the_job))]);
                before = vec![names.said(&format!("{NONE_ON_JOB}{}", before.join("; ")))];
            }
            if !cut {
                left_out(&mut rows);
            }
            if on_the_list > 0 {
                rows.push(vec![]);
                rows.push(vec![text(to_verify_said(on_the_list, list.clashes_not_tested.is_none()))]);
            }
            if let (Some(t), 1..) = (trade, of_others) {
                let within = division.map(|d| format!(" under {} {}", d.number(), d.title())).unwrap_or_default();
                rows.push(vec![]);
                rows.push(vec![text(format!("{of_others} {} {}{within} {} not in this list", t.others, if of_others == 1 { "line" } else { "lines" }, if of_others == 1 { "is" } else { "are" }))]);
            }
            if left > 0 {
                let whose = match (division.is_some(), system.is_some()) {
                    (true, true) => "in other divisions or on other systems",
                    (true, false) if left_in_none => "in other divisions or in none",
                    (true, false) => "in other divisions",
                    _ => "on other systems or on none",
                };
                rows.push(vec![]);
                rows.push(vec![text(format!("{left} other {}, {whose}, {} not in this list", if left == 1 { "line" } else { "lines" }, if left == 1 { "is" } else { "are" }))]);
            }
            vec![OutSheet { name: "Scope".into(), rows, head: 3, widths: vec![24.0, 22.0, 48.0, 14.0, 8.0, 10.0, 60.0, 12.0, 14.0, 20.0, 30.0, 24.0, 16.0, 30.0], wrap: vec![] }]
        }
        Lens::Pm => {
            let mut code = |path: &str| job.find(path).and_then(|e| job.world.get::<WorkCode>(e)).and_then(|c| c.wbs.value.clone()).unwrap_or_default();
            let mut lines: Vec<Vec<Out>> = vec![
                vec![text(format!("{title}: for the project manager{from}"))],
                vec![text("Every line of the estimate with its hours, what is ordered, its cost type, its division and its code. Cost only: no overhead, no profit.")],
                if est.awards.is_empty() { vec![] } else { vec![text(awards_said(&est))] },
                ["Element", "Line", "Cost type", "Code", "Quantity", "Unit", "Hours", "Amount", "How sure", "Note", "Division", "Work"].iter().map(|h| text(*h)).collect(),
            ];
            for l in &est.lines {
                let hours = l.class.filter(|c| c.in_hours() && l.counts()).and(l.priced.value);
                lines.push(vec![
                    text(on(l)),
                    text(l.description.clone()),
                    text(l.class.map(Class::title).unwrap_or("")),
                    text(code(&l.path)),
                    l.priced.value.map(Out::Number).unwrap_or(Out::None),
                    text(l.priced.unit.clone()),
                    hours.map(Out::Number).unwrap_or(Out::None),
                    if l.in_the_price() { l.amount.value.map(Out::Dollars).unwrap_or(Out::None) } else { Out::None },
                    text(if l.off { "" } else { sure(l.sure()) }),
                    text(note_of_values(l)),
                    // A line that is in no total says so beside its division, as on the
                    // estimate, so the lines here add to the budget below them (J17C-8).
                    text(l.division.map(|d| format!("{} {}{}", d.number(), d.title(), if !l.counts() || l.class.is_none() { " (in no total)" } else { "" })).unwrap_or_default()),
                    text(work[&l.path]),
                ]);
            }
            // A row for each allowance carried in the job cost, so that his lines add to it (call 462 point 8).
            let codes: Vec<String> = est.allowance_on.iter().map(|(path, _, _)| code(path)).collect();
            for ((path, name, d), code) in est.allowance_on.iter().zip(codes) {
                let note = if d.value.is_none() { d.note.clone() } else { "carried in the job cost as an allowance".to_string() };
                lines.push(vec![text(name.clone()), text(ALLOWANCE), Out::None, text(code), Out::None, Out::None, Out::None, d.value.map(Out::Dollars).unwrap_or(Out::None), text(sure(d.status)), text(note), Out::None, text(work_said(job, path))]);
            }
            let under = |of: &dyn Fn(&SheetLine) -> bool, said: String| [said, est.under_allowance_said(of).unwrap_or_default()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
            let mut budget: Vec<Vec<Out>> = vec![vec![text(format!("{title}: the budget by cost type"))], vec![], ["Cost type", "Amount", "Hours", "Lines", "How sure"].iter().map(|h| text(*h)).collect()];
            for c in &est.classes {
                budget.push(vec![text(c.class.title()), c.total.value.map(Out::Dollars).unwrap_or_else(|| text(c.total.no_figure_said())), c.hours.filter(|_| c.total.members > 0).map(|h| Out::Number(h.0)).unwrap_or(Out::None), Out::Number(c.total.members as f64), text(under(&|l| l.class == Some(c.class), match (c.total.members, c.hours_unpriced_said()) {
                    (0, None) => String::new(),
                    (0, Some(more)) => more,
                    (_, None) => sure(c.total.status).to_string(),
                    (_, Some(more)) => format!("{}; {more}", sure(c.total.status)),
                }))]);
            }
            // What is carried as allowances, among the cost types: they and it add to the job cost, and an allowance is not counted as a line.
            if !est.allowance_on.is_empty() {
                budget.push(vec![text("Allowances"), est.allowances.value.map(Out::Dollars).unwrap_or_else(|| text("no figure")), Out::None, text(view::so_many(est.allowances.members, "allowance")), text(sure(est.allowances.status))]);
            }
            let over = if est.allowances.members == 0 { Out::Number(est.job_cost.members as f64) } else { text(est.job_cost_over_said()) };
            budget.push(vec![text("Job cost"), est.job_cost.value.map(Out::Dollars).unwrap_or_else(|| text(est.job_cost.no_figure())), Out::None, over, text(sure(est.job_cost.status))]);
            if !est.job_cost.left_out.is_empty() {
                budget.push(vec![text(format!("The job cost leaves out: {}; each said on its line", est.left_out_said()))]);
            }
            budget.extend(leaves_out_said(job).map(|said| vec![text(said)]));
            // The same budget, division by division.
            budget.push(vec![]);
            budget.push(["Division", "Amount", "", "Lines", "How sure"].iter().map(|h| text(*h)).collect());
            // A division says what it leaves out, by name, as the job cost does (J17A-10):
            // one whose only work has no figure does not read as a division with no work.
            let left = |t: &view::MoneyTotal| if t.left_out.is_empty() { String::new() } else { format!("leaves out {} with no figure: {}", t.left_out.len(), t.left_out.iter().map(|(who, why)| format!("{who} ({why})")).collect::<Vec<_>>().join("; ")) };
            let how = |t: &view::MoneyTotal| [if t.members == 0 { String::new() } else { sure(t.status).to_string() }, left(t)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("; ");
            for d in &est.divisions {
                let amount = d.total.value.map(Out::Dollars).unwrap_or_else(|| text(d.total.no_figure()));
                budget.push(vec![text(format!("{} {}", d.division.number(), d.division.title())), amount, Out::None, Out::Number(d.total.members as f64), text(under(&|l| l.division == Some(d.division), how(&d.total)))]);
            }
            if est.no_division.members > 0 || !est.no_division.left_out.is_empty() {
                budget.push(vec![text("In no division"), est.no_division.value.map(Out::Dollars).unwrap_or_else(|| text("no figure")), Out::None, Out::Number(est.no_division.members as f64), text(how(&est.no_division))]);
            }
            if !est.allowance_on.is_empty() {
                budget.push(vec![text("Allowances"), est.allowances.value.map(Out::Dollars).unwrap_or_else(|| text("no figure")), Out::None, Out::Number(est.allowances.members as f64), text(format!("{}; carried in the job cost as allowances", sure(est.allowances.status)))]);
                budget.extend(est.allowances_standing.iter().map(|said| vec![text(said.clone())]));
            }
            budget.extend(est.awards.iter().map(|a| vec![text(a.said())]));
            if !est.carried_by_lines.is_empty() {
                budget.extend(est.carried_rows().map(|said| vec![text(said.clone())]));
            }
            budget.extend(est.allowances_out.iter().map(|out| vec![text(out.2.clone())]));
            budget.extend(view::pricing(job).counted_twice_said().into_iter().map(|said| vec![text(said)]));
            // What is to verify in the field, by the dollars riding on each.
            let list = crate::vif::vif(job);
            let mut verify: Vec<Vec<Out>> = vec![vec![text(format!("{title}: to verify in the field"))], vec![], ["Cost impact", "Item", "Level", "To do", "Lines"].iter().map(|h| text(*h)).collect()];
            if !list.questions.is_empty() {
                verify[1] = vec![text(list.once_said())];
            }
            for q in &list.questions {
                let (what, to_do) = match &q.clash {
                    Some(crate::vif::Between { joists: Some(said), other_name, .. }) => (format!("{} and {other_name}", q.name), format!("through the floor's joists, {said}: which way the joists run, and where it is, are still to verify")),
                    Some(crate::vif::Between { door_way: Some(said), other_name, .. }) => (format!("{} and {other_name}", q.name), format!("in the door's way, {said}: measure either one")),
                    Some(c) if c.through => (format!("{} and {}", q.name, c.other_name), "one passes through the other: a hole to cut, and where is still to verify".to_string()),
                    Some(c) => (format!("{} and {}", q.name, c.other_name), format!("{}: measure either one", c.meets_said(|by| format!(", overlap {:.2} in", by * 12.0 + 0.0)))),
                    None => {
                        let named = |length: bool| q.values.iter().filter(|v| v.2 == length).map(|v| crate::vif::shown_as(&v.0).to_string()).collect::<Vec<_>>().join(", ");
                        let (measure, check) = (named(true), named(false));
                        let mut to_do = Vec::new();
                        if !measure.is_empty() {
                            to_do.push(format!("measure: {measure}"));
                        }
                        if !check.is_empty() {
                            to_do.push(format!("check: {check}"));
                        }
                        (format!("{} ({})", q.name, if q.kind == Kind::Storey { "level".to_string() } else { format!("{:?}", q.kind).to_lowercase() }), to_do.join("; "))
                    }
                };
                verify.push(vec![q.dollars.map(Out::Dollars).unwrap_or_else(|| text("no dollars")), text(what), text(q.storey.clone()), text(to_do), Out::Number(q.lines as f64)]);
            }
            if list.questions.is_empty() {
                verify.push(vec![text("Nothing: every value that can be measured is Known, and no clash is a question.")]);
            }
            // The clashes that are findings stay in front of him, with what sits on them (call 462).
            if let Some(said) = list.findings_said(false) {
                verify.push(vec![]);
                verify.push(vec![text(said)]);
                for q in &list.findings {
                    let met = q.clash.as_ref().map(|c| c.meets_said(|by| format!(", overlap {:.2} in", by * 12.0 + 0.0))).unwrap_or_default();
                    let other = q.clash.as_ref().map(|c| c.other_name.as_str()).unwrap_or_default();
                    verify.push(vec![q.dollars.map(Out::Dollars).unwrap_or_else(|| text("no dollars")), text(format!("{} and {other}", q.name)), text(q.storey.clone()), text(format!("clash confirmed, {met}: one has to move")), Out::Number(q.lines as f64)]);
                }
            }
            vec![
                OutSheet { name: "Lines".into(), rows: lines, head: 3, widths: vec![22.0, 44.0, 18.0, 12.0, 12.0, 7.0, 10.0, 13.0, 10.0, 60.0, 30.0, 20.0], wrap: vec![] },
                OutSheet { name: "Budget".into(), rows: budget, head: 2, widths: vec![26.0, 14.0, 10.0, 8.0, 10.0], wrap: vec![] },
                OutSheet { name: "Verify in field".into(), rows: verify, head: 2, widths: vec![14.0, 44.0, 14.0, 60.0, 8.0], wrap: vec![] },
            ]
        }
    };
    Ok(LaidOut { sheets: in_names(&names, sheets), sizes, feet: by_feet, asked, before })
}

/// What is written out as rows of values, for a CSV file: each sheet after the last,
/// a blank row between, and from the second on its name on a row of its own.
pub fn values(sheets: &[OutSheet]) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for (i, sheet) in sheets.iter().enumerate() {
        if i > 0 {
            rows.push(Vec::new());
        }
        rows.extend(sheet.rows.iter().map(|r| r.iter().map(Out::said).collect()));
    }
    rows
}

#[cfg(test)]
mod column_letters {
    use super::col;

    #[test]
    fn a_column_past_z_is_two_letters() {
        assert_eq!([col(0), col(1), col(25), col(26), col(27), col(51), col(52), col(701), col(702)], ["A", "B", "Z", "AA", "AB", "AZ", "BA", "ZZ", "AAA"]);
    }
}
