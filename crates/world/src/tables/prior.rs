use super::*;
use crate::components::Division;

pub(super) mod read;
use read::{division_read, headed, is_markup, money_cell, no_digit, one_unit, quantity_cell, total_worded, Above, Headed, Worded};

// ---------------------------------------------------------------- a prior estimate

pub const K_PRIOR: &str = "pl::prior";

/// One line of an estimate made before, as it was written: nothing here is worked out.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PriorLine {
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_cost: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub class: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub code: String,
    /// What the line is on, its division, how sure the estimate says it is, and its
    /// note: the columns this program's own estimate writes beside each line, kept so
    /// that an estimate written out and read back as a prior estimate loses nothing
    /// (J17B-25).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub element: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub division: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sure: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    /// Whether the line was in its own estimate's price, where that estimate says so of its
    /// lines, as this program's does (call 462 point 7). None: it does not say, and the line
    /// is taken to be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_price: Option<bool>,
}

/// `pl::prior`: on a Prior element under the job, an estimate made before, brought in to
/// be set against this one. It is no part of the job's price: nothing adds its lines to
/// anything. How sure it is and where it came from are whoever brought it in's to say.
#[derive(bevy_ecs::component::Component, Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prior {
    pub lines: Val<Vec<PriorLine>>,
    /// The markups of its own sheet (overhead, profit, contingency, tax), as they were written: no line, and in no sum of its
    /// lines (call 543 point 9). As sure, and from where, as its lines are.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markups: Vec<PriorLine>,
}

/// The most lines one prior estimate may hold.
pub const MOST_PRIOR_LINES: usize = 50_000;

pub fn check_prior(path: &str, kind: Kind, p: &Prior) -> Result<(), String> {
    if kind != Kind::Prior {
        return Err(format!("{path}: a {kind:?} cannot carry a prior estimate's lines; only a Prior element can"));
    }
    p.lines.check_basics(&format!("{path} lines"))?;
    let lines = p.lines.value.as_deref().unwrap_or(&[]);
    if lines.len() + p.markups.len() > MOST_PRIOR_LINES {
        return Err(format!("{path}: holds {} lines; a prior estimate is no more than {MOST_PRIOR_LINES}", lines.len() + p.markups.len()));
    }
    for (i, l) in lines.iter().chain(&p.markups).enumerate() {
        if l.description.trim().is_empty() {
            return Err(format!("{path}: its line {} has no description", i + 1));
        }
        for (what, x) in [("quantity", l.quantity), ("unit cost", l.unit_cost), ("amount", l.amount)] {
            if x.is_some_and(|x| !x.is_finite() || x.abs() > check::MAX_UNIT_COST) {
                return Err(format!("{path}: the {what} of its line {:?} is not a figure this program can hold", l.description));
            }
        }
    }
    Ok(())
}

pub(super) const PRIOR_COLUMNS: [(&str, &[&str]); 12] = [
    ("description", &["description", "line item", "scope", "work", "line", "item"]),
    ("quantity", &["quantity", "qty"]),
    ("unit", &["unit", "uom", "u/m", "um"]),
    ("unit cost", &["unit cost", "unit price", "rate", "price"]),
    ("amount", &["amount", "total", "extension", "ext", "line total", "extended"]),
    ("class", &["class", "category", "cost type"]),
    ("code", &["cost code", "code"]),
    ("element", &["element", "location", "area"]),
    ("division", &["division", "div"]),
    ("sure", &["how sure"]),
    ("note", &["note", "notes", "remarks"]),
    ("in the price", &["in the price"]),
];

/// Whether a row says its line was in its estimate's price: by the column for it, or by the
/// words this program's own workbook and its older sheets of values have beside a line that
/// is in no total. None where nothing on it says.
fn in_its_price(said: &str, class: &str, division: &str, note: &str) -> Option<bool> {
    use crate::export::{IN_NO_TOTAL, NO_TYPE_NOTE, OFF_NOTE};
    match said.trim().to_ascii_lowercase().as_str() {
        "yes" => Some(true),
        "no" => Some(false),
        _ if class.trim().ends_with(IN_NO_TOTAL) || division.trim().ends_with(IN_NO_TOTAL) || note.contains(OFF_NOTE) || note.contains(NO_TYPE_NOTE) => Some(false),
        _ => None,
    }
}

/// A few words joined as they are said: "its unit cost and its amount".
fn joined(of: &[&str]) -> String {
    match of {
        [] => String::new(),
        [one] => (*one).to_string(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// The words a row goes by: its description, or, where it has none, the first of its cells with a word in it that is no figure,
/// unit or note (a sheet writes its headings and its totals in whatever column it likes).
fn name_of<'a>(row: &'a [String], cols: &Columns) -> &'a str {
    let not_a_name: Vec<usize> = ["quantity", "unit", "unit cost", "amount", "note"].iter().filter_map(|w| cols.at.get(w).copied()).collect();
    row.iter().enumerate().filter(|(i, _)| !not_a_name.contains(i)).map(|(_, c)| c.trim()).find(|c| c.chars().any(char::is_alphabetic)).unwrap_or("")
}

/// What a row of figures says beside its name: each figure read, the unit its quantity is written with, and what was not read of it.
struct Figures {
    quantity: Option<f64>,
    unit: Option<String>,
    unit_cost: Option<f64>,
    amount: Option<f64>,
    /// The cells with a word in place of a figure ("TBD"): which, and the word.
    words: Vec<(&'static str, String)>,
    /// What is said of a cell that was not read beside an amount that was.
    left: Vec<String>,
}

impl Figures {
    fn none(&self) -> bool {
        self.quantity.is_none() && self.unit_cost.is_none() && self.amount.is_none() && self.words.is_empty() && self.left.is_empty()
    }
}

/// The figures of a row. An amount that can not be read refuses the row, as does any other figure of a row with no amount; beside an
/// amount that was read, a quantity or a unit cost that was not is said, and the row's money is kept.
fn figures(row: &[String], cols: &Columns) -> Result<Figures, String> {
    let mut f = Figures { quantity: None, unit: None, unit_cost: None, amount: None, words: Vec::new(), left: Vec::new() };
    let mut cell = |what: &'static str| -> &str {
        let text = cols.cell(row, what);
        if no_digit(text) {
            f.words.push((what, text.to_string()));
            return "";
        }
        text
    };
    let (quantity, unit_cost, amount) = (cell("quantity"), cell("unit cost"), cell("amount"));
    f.amount = money_cell(amount)?;
    let mut left = |what: &str, text: &str, why: String| if f.amount.is_some() { f.left.push(format!("its {what}, \"{}\", was not read; kept at its amount", text.trim())); Ok(()) } else { Err(why) };
    match quantity_cell(quantity) {
        Ok((x, unit)) => (f.quantity, f.unit) = (x, unit),
        Err(why) => left("quantity", quantity, why)?,
    }
    match money_cell(unit_cost) {
        Ok(x) => f.unit_cost = x,
        Err(why) => left("unit cost", unit_cost, why)?,
    }
    Ok(f)
}

/// A markup's name with its percentage, where the sheet writes that in a column of its own: "Overhead", 10% is "Overhead 10%".
fn markup_name(name: &str, row: &[String]) -> String {
    match row.iter().map(|c| c.trim()).find(|c| c.ends_with('%')) {
        Some(percent) if !name.contains('%') => format!("{name} {percent}"),
        _ => name.to_string(),
    }
}

/// What a division a line gives reads as, for whoever sets the estimate beside the job: "Division 3, Concrete"; what was
/// written, where it is none of the sixteen; nothing where the line gives none.
pub fn prior_division_said(l: &PriorLine) -> String {
    match l.division.trim() {
        "" => String::new(),
        written => division_read(written).map_or_else(|_| format!("division \"{written}\""), Division::said),
    }
}

/// Bring an estimate made before into the job, as an element called `name`, to be set
/// against the job's own lines by `compare`. Returns its path and what was read.
pub fn prior_in(job: &mut Job, name: &str, rows: &[Vec<String>], numbers: Option<&[usize]>, how: Entered) -> Result<(String, Brought), String> {
    let cols = columns(rows, &PRIOR_COLUMNS, &PRIOR_NEEDED).ok_or_else(|| "this is not an estimate this program can read: within its first rows it has no row of headings with a column for what each line is (Description or Item)".to_string())?;
    if !comes_to_something(&cols) {
        return Err("the estimate has no column for what each line comes to (Amount or Total), nor both a quantity and a unit cost".into());
    }
    if name.trim().is_empty() {
        return Err("a prior estimate has a name".into());
    }
    all_or_nothing(job, |job| {
        let mut out = Brought { rows: rows.len().saturating_sub(cols.row + 1), columns_not_used: cols.not_used.clone(), above: cols.row, ..Brought::default() };
        let (mut lines, mut markups): (Vec<PriorLine>, Vec<PriorLine>) = (Vec::new(), Vec::new());
        // What the rows come to as they go down the sheet: a total is told by it.
        let mut above = Above::new();
        // The sheet's last total that names no work: its row, its words, what it says, and whether it is a part's.
        let mut last_total: Option<(usize, String, f64, bool)> = None;
        let mut refused: Vec<String> = Vec::new();
        let mut division: Option<(Division, bool)> = None;
        // An estimate this program wrote says of every row what it is.
        let ours = cols.has("in the price") || cols.has("sure");
        let dollars = |x: f64| crate::view::money(x);
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
            let number = row_number(numbers, i);
            let description = cols.cell(row, "description");
            let name = if description.is_empty() { name_of(row, &cols) } else { description };
            if row.iter().map(|c| heading(c)).eq(rows[cols.row].iter().map(|c| heading(c))) {
                out.not_used.push((number, format!("{name}: the headings again")));
                continue;
            }
            let markup = !ours && is_markup(name);
            let read = if markup {
                // Its amount is all that is asked of a markup: "10%" stands in any column.
                let amount = cols.cell(row, "amount");
                let percent = |what: &str| cols.cell(row, what).contains('%');
                let (quantity, unit_cost) = if percent("quantity") || percent("unit cost") { (None, None) } else { (quantity_cell(cols.cell(row, "quantity")).ok().and_then(|q| q.0), money_cell(cols.cell(row, "unit cost")).ok().flatten()) };
                if amount.contains('%') || no_digit(amount) { Ok(None) } else { money_cell(amount) }.map(|amount| Figures { quantity, unit: None, unit_cost, amount, words: Vec::new(), left: Vec::new() })
            } else {
                figures(row, &cols)
            };
            let f = match read {
                Err(why) => {
                    above.unread();
                    refused.push(format!("row {number}: {name}: {why}"));
                    out.not_used.push((number, format!("{name}: {why}")));
                    continue;
                }
                Ok(f) => f,
            };
            if f.none() && !markup {
                // A heading. One that is a division gives it to the lines under it, until the next (call 543 point 9).
                above.close();
                let all = row.iter().map(|c| c.trim()).filter(|c| !c.is_empty()).collect::<Vec<_>>().join(" ");
                let its = [headed(name), headed(&all)].into_iter().find(|h| *h != Headed::Other).unwrap_or(Headed::Other);
                let why = match its {
                    Headed::In { division: d, by_title } => {
                        division = Some((d, by_title));
                        format!("{all}: a heading; the lines under it are in {}", d.said())
                    }
                    Headed::NoneOfThem => {
                        division = None;
                        format!("{all}: a heading, and none of the sixteen divisions; the lines under it have none")
                    }
                    Headed::Other => {
                        // Where the divisions go by their titles alone, a heading that is none of them is not under one.
                        division = division.filter(|(_, by_title)| !by_title);
                        if description.is_empty() { "it says nothing of what the line is".into() } else { format!("{description}: it has no figure at all (a heading or a note)") }
                    }
                };
                out.not_used.push((number, why));
                continue;
            }
            let both = f.quantity.is_some() && f.unit_cost.is_some();
            let amount = f.amount;
            let worded = if name.is_empty() { None } else { total_worded(name) };
            // A total is told by its sum: the rows above it, back to a heading or a total (call 543 point 9).
            let summed = amount.filter(|_| worded.is_some() || name.is_empty()).and_then(|a| above.total(a));
            let bare = worded == Some(Worded::Bare);
            if summed.is_some() || bare || (worded.is_some() && amount.is_none() && !both) {
                let called = if name.is_empty() { "with no name" } else { name };
                let (adds, unread) = above.block();
                let but = if unread == 0 { String::new() } else { format!(", {} of them not read", crate::view::so_many(unread, "row")) };
                out.not_used.push((number, format!("{called}: it is a total of rows above it, not a line{}", match amount {
                    None => String::new(),
                    Some(a) if summed.is_some() => format!(" (it says {})", dollars(a)),
                    Some(a) => format!(" (it says {}; the rows above it add to {}{but})", dollars(a), dollars(crate::lines::cents(adds))),
                })));
                if let (true, Some(a)) = (bare, amount) {
                    last_total = Some((number, name.to_string(), a, summed.is_some() && heading(name).starts_with("sub")));
                }
                above.close();
                continue;
            }
            if description.is_empty() && !markup {
                out.not_used.push((number, format!("it says nothing of what the line is{}", amount.map(|a| format!("; its {} is left out", dollars(a))).unwrap_or_default())));
                continue;
            }
            let unit = cols.cell(row, "unit");
            let mut line = PriorLine {
                description: name.to_string(),
                quantity: f.quantity,
                unit: unit.to_string(),
                unit_cost: f.unit_cost,
                amount,
                class: cols.cell(row, "class").to_string(),
                code: cols.cell(row, "code").to_string(),
                element: cols.cell(row, "element").to_string(),
                division: cols.cell(row, "division").to_string(),
                sure: cols.cell(row, "sure").to_string(),
                note: cols.cell(row, "note").to_string(),
                in_price: in_its_price(cols.cell(row, "in the price"), cols.cell(row, "class"), cols.cell(row, "division"), cols.cell(row, "note")),
            };
            if markup {
                line.description = markup_name(name, row);
                let its = comes_to(&line).0;
                let Some(said) = its.map(|a| if a < 0.0 { format!("a credit of {}", dollars(-a)) } else { format!("a markup of {}", dollars(a)) }) else {
                    out.not_used.push((number, format!("{}: a markup with no amount, kept apart from the lines", line.description)));
                    above.markup(None);
                    markups.push(line);
                    continue;
                };
                out.not_used.push((number, format!("{}: {said}, kept apart from the lines", line.description)));
                above.markup(its);
                markups.push(line);
                continue;
            }
            // The unit written in the quantity's own cell is the quantity's.
            if let Some(its) = &f.unit {
                if !unit.is_empty() && !one_unit(its, unit) {
                    out.notes.push(format!("row {number}: {description}: its quantity is \"{}\" and its unit column says {unit}; {its} was kept", cols.cell(row, "quantity")));
                }
                if unit.is_empty() || !one_unit(its, unit) {
                    line.unit.clone_from(its);
                }
            }
            let (its, _) = comes_to(&line);
            // Worded as a line, and what two rows or more above it come to: their total, and not counted twice. One that says how
            // its own money is made is a line all the same.
            if let (false, Some((a, of))) = (ours, its.and_then(|a| above.total_unsaid(a).map(|of| (a, of)))) {
                if !both {
                    out.not_used.push((number, format!("{description}: its {} is the sum of the {of} rows above it: taken as their total, not counted twice", dollars(a))));
                    above.close();
                    continue;
                }
                out.notes.push(format!("row {number}: {description}: its {} is also the sum of the {of} rows above it; it has a quantity and a unit cost of its own and was kept as a line", dollars(a)));
            }
            if let (Some(a), false) = (amount.filter(|_| worded.is_some()), both) {
                let unread = above.block().1;
                let but = if unread == 0 { String::new() } else { format!(", {} of them not read", crate::view::so_many(unread, "row")) };
                out.notes.push(format!("row {number}: {description}: named like a total, kept as a line: its {} is not the sum of the rows above it{but}", dollars(a)));
            }
            for (at, (_, word)) in f.words.iter().enumerate() {
                if f.words[..at].iter().any(|(_, w)| w == word) {
                    continue;
                }
                let cells: Vec<String> = f.words.iter().filter(|(_, w)| w == word).map(|(what, _)| format!("its {what}")).collect();
                let cells: Vec<&str> = cells.iter().map(String::as_str).collect();
                out.notes.push(format!("row {number}: {description}: {} {} \"{word}\"; kept with no figure for {}", joined(&cells), if cells.len() == 1 { "is" } else { "are" }, if cells.len() == 1 { "it" } else { "them" }));
            }
            out.notes.extend(f.left.iter().map(|left| format!("row {number}: {description}: {left}")));
            // The row's own word for its division, against the sixteen; else its heading's.
            if line.division.is_empty() {
                line.division = division.map(|(d, _)| crate::crews::of_division(d)).unwrap_or_default();
            } else if !ours {
                match division_read(&line.division) {
                    Ok(d) => line.division = crate::crews::of_division(d),
                    Err(why) => out.notes.push(format!("row {number}: {description}: its division, \"{}\", {why}; kept as written", line.division)),
                }
            }
            // An amount that is not its quantity times its unit cost is kept as
            // written, and said: one of the three was written wrong.
            if let (Some(q), Some(c), Some(a)) = (line.quantity, line.unit_cost, amount) {
                let worked = crate::lines::cents(q * c);
                if (worked - a).abs() > 0.011 {
                    out.notes.push(format!(
                        "row {number}: {description}: its amount, ${}, is not its quantity times its unit cost ({} × ${} = ${}); the amount was kept as written",
                        crate::view::figure(a, 2),
                        crate::view::figure(q, 2),
                        crate::view::figure(c, 2),
                        crate::view::figure(worked, 2)
                    ));
                }
            }
            above.line(its);
            lines.push(line);
        }
        if lines.is_empty() {
            // Why, for the first three rows tried: those with a figure that was not read, or whatever there is.
            let mut why = if refused.is_empty() { out.not_used.iter().map(|(n, why)| format!("row {n}: {why}")).collect() } else { refused };
            let more = why.len().saturating_sub(3);
            why.truncate(3);
            if more > 0 {
                why.push(format!("and {more} more"));
            }
            return Err(format!("no row of the estimate could be read as a line{}{}", if why.is_empty() { "" } else { ": " }, why.join("; ")));
        }
        // The estimate's last total against what its lines, and its markups, add to: an estimate that does not add up to its own
        // total is said to (J17B-23). Only a total that names no work, which is the whole estimate's.
        if let Some((number, what, said, _)) = last_total.filter(|t| !t.3) {
            let add: f64 = crate::lines::cents(lines.iter().filter_map(|l| comes_to(l).0).sum());
            let with = crate::lines::cents(add + markups_come_to(&markups));
            let is = |x: f64| (x - said).abs() <= 0.011;
            let so_many = crate::view::so_many;
            let none = lines.iter().filter(|l| figure_of(l).0.is_none()).count();
            let none = if none == 0 { String::new() } else { format!(" ({none} with no figure)") };
            if !markups.is_empty() && is(with) {
                out.notes.push(format!("row {number}: {what} says {}, what the {}{none} and the {} come to", dollars(said), so_many(lines.len(), "line"), so_many(markups.len(), "markup")));
            } else if !is(add) {
                let of = if markups.is_empty() { format!("{}{none}", so_many(lines.len(), "line")) } else { format!("{}{none} and {}", so_many(lines.len(), "line"), so_many(markups.len(), "markup")) };
                out.notes.push(format!("row {number}: {what} says {}, and the {of} read add to {}: {} apart. Neither was changed; the lines are what is set against this job", dollars(said), dollars(with), dollars((with - said).abs())));
            }
        }
        if let Some(said) = not_in_price_said(&lines) {
            out.notes.push(said);
        }
        let root = job.world.get::<Node>(job.root()).map(|n| n.path.clone()).ok_or("the job has no root")?;
        let count = lines.len();
        out.counts = Some(super::RowCounts { one: "line", many: "lines", done: "kept to compare", taken: count, held: 0, no_price: 0, new: 0, named: 0 });
        let prior = Prior { lines: Val { value: Some(lines), unit: String::new(), status: how.status, source: how.source.to_string() }, markups };
        let path = job.add(&root, Kind::Prior, name.trim())?;
        check_prior(&path, Kind::Prior, &prior)?;
        job.put(&path, prior)?;
        out.done.push(format!("{}: a prior estimate of {count} line{}, kept to be set against this job; it is no part of this job's price", name.trim(), if count == 1 { "" } else { "s" }));
        Ok((path, out))
    })
}

/// What a line of a prior estimate comes to: its amount as written, or, where none is
/// written, its quantity times its unit cost (and that it was worked here). Nothing, for a
/// line its estimate says was not in its price. The one place this is worked: what a prior
/// adds to is this, wherever it is said.
pub(super) fn comes_to(l: &PriorLine) -> (Option<f64>, bool) {
    if l.in_price == Some(false) { (None, false) } else { figure_of(l) }
}

/// What a line would come to, whether or not it was in its estimate's price.
fn figure_of(l: &PriorLine) -> (Option<f64>, bool) {
    match (l.amount, l.quantity, l.unit_cost) {
        (Some(a), _, _) => (Some(a), false),
        (None, Some(q), Some(c)) => (Some(crate::lines::cents(q * c)), true),
        _ => (None, false),
    }
}

/// What a markup of a prior estimate comes to, as a line of it does.
pub fn markup_comes_to(m: &PriorLine) -> Option<f64> {
    comes_to(m).0
}

/// What a prior estimate's own markups come to.
pub fn markups_come_to(markups: &[PriorLine]) -> f64 {
    crate::lines::cents(markups.iter().filter_map(|m| comes_to(m).0).sum())
}

/// How many lines have a figure and were not in their estimate's price: they are in nothing
/// the prior estimate adds to, and are counted apart from those with no figure.
fn not_in_price(lines: &[PriorLine]) -> usize {
    lines.iter().filter(|l| l.in_price == Some(false) && figure_of(l).0.is_some()).count()
}

fn not_in_price_said(lines: &[PriorLine]) -> Option<String> {
    let n = not_in_price(lines);
    let figures: f64 = crate::lines::cents(lines.iter().filter(|l| l.in_price == Some(false)).filter_map(|l| figure_of(l).0).sum());
    (n > 0).then(|| format!("{} not in its price: {} of figures left out of what it adds to", if n == 1 { "1 line was".to_string() } else { format!("{n} lines were") }, crate::view::money(figures)))
}

/// The rows a flat reading of the job shows for a prior estimate.
pub fn rows(w: &bevy_ecs::world::World, e: bevy_ecs::entity::Entity, path: &str) -> Vec<crate::view::Row> {
    let Some(p) = w.get::<Prior>(e) else { return Vec::new() };
    let markups = (!p.markups.is_empty()).then(|| {
        let its = Val { value: Some(p.markups.clone()), unit: String::new(), status: p.lines.status, source: p.lines.source.clone() };
        crate::view::entered(path, "markups of a prior estimate", &its, |m| format!("{}, coming to {}, in no sum of its lines", m.len(), crate::view::money(markups_come_to(m))))
    });
    let lines = crate::view::entered(path, "lines of a prior estimate", &p.lines, |l| {
        // What each line comes to is worked in one place (`comes_to`): a line with a
        // quantity and a unit cost and no amount written comes to their product here
        // as it does where the prior is set against the job (M21-7: the two added to
        // different totals). A line that comes to nothing is said, not dropped.
        let total = crate::lines::cents(l.iter().filter_map(|x| comes_to(x).0).sum());
        let none = l.iter().filter(|x| figure_of(x).0.is_none()).count();
        let left = if none == 0 { String::new() } else { format!(" ({} with no figure, not in it)", crate::view::so_many(none, "line")) };
        let left = match not_in_price_said(l) {
            Some(said) => format!("{left} ({said})"),
            None => left,
        };
        format!("{}, adding to ${}{left}", l.len(), crate::view::figure(total, 2))
    });
    std::iter::once(lines).chain(markups).collect()
}

/// The job's side of one line of a prior estimate: every line of the job by that name.
#[derive(Clone, Debug, PartialEq)]
pub struct JobSide {
    /// How many of the job's lines have the name, and on what.
    pub on: Vec<String>,
    /// What they add to, where they are all in one unit.
    pub quantity: Option<f64>,
    pub unit: String,
    /// What they come to; none when any of them has no figure, and `why` says which.
    pub amount: Option<f64>,
    pub why: String,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ComparedLine {
    pub prior: PriorLine,
    /// What the prior line comes to: its amount, or its quantity times its unit cost
    /// where it gives no amount (`worked` is then true).
    pub prior_amount: Option<f64>,
    pub worked: bool,
    /// How many lines of the prior estimate go by this name and are added together
    /// here: one, unless the prior estimate names a line more than once.
    pub of: usize,
    /// How many of those were not in its price beside one that was, and are not added.
    pub not_added: usize,
    pub job: Option<JobSide>,
}

/// A prior estimate set against the job.
#[derive(Clone, Debug, PartialEq)]
pub struct Compared {
    pub path: String,
    pub name: String,
    pub status: Status,
    pub source: String,
    pub lines: Vec<ComparedLine>,
    /// Lines of the job no line of the prior estimate is called: description, where, and
    /// what they come to.
    pub only_in_job: Vec<(String, Vec<String>, Option<f64>, Status)>,
    pub prior_total: f64,
    /// How many prior lines have no amount and are not in that total.
    pub prior_left_out: usize,
    /// What is said of the lines that have a figure and were not in the prior estimate's own
    /// price, which are not in that total either.
    pub prior_not_in_price: Option<String>,
    /// The markups of the prior estimate's own sheet, which are none of its lines and in none of its sums.
    pub markups: Vec<PriorLine>,
}

/// Each prior estimate in the job set against the job's own lines, by what each line is
/// called (capitals and spacing aside). Lines that are switched off are not the job's.
pub fn compare(job: &mut Job) -> Vec<Compared> {
    let est = crate::view::estimate(job);
    let live: Vec<&crate::view::SheetLine> = est.lines.iter().filter(|l| !l.off).collect();
    let mut out = Vec::new();
    for e in job.order.clone() {
        let (Some(node), Some(prior)) = (job.world.get::<Node>(e), job.world.get::<Prior>(e)) else { continue };
        let lines = prior.lines.value.clone().unwrap_or_default();
        let side = |description: &str| -> Option<JobSide> {
            let mut its: Vec<&&crate::view::SheetLine> = live.iter().filter(|l| check::same_name(&l.description, description)).collect();
            if its.is_empty() {
                return None;
            }
            // Those in the price, where any is, as the prior estimate's are taken: one in no total is not added to them.
            if its.iter().any(|l| l.in_the_price()) {
                its.retain(|l| l.in_the_price() || (l.counts() && l.amount.value.is_none()));
            }
            let unit = its[0].priced.unit.clone();
            let one_unit = its.iter().all(|l| l.priced.unit == unit);
            let quantity = if one_unit { its.iter().map(|l| l.priced.value).sum::<Option<f64>>() } else { None };
            let missing: Vec<String> = its.iter().filter(|l| l.amount.value.is_none()).map(|l| format!("{} has no figure ({})", l.element, l.amount.note)).collect();
            let amount = if missing.is_empty() { Some(crate::lines::cents(its.iter().filter_map(|l| l.amount.value).sum())) } else { None };
            Some(JobSide {
                on: its.iter().map(|l| l.element.clone()).collect(),
                quantity,
                unit: if one_unit { unit } else { String::new() },
                status: its.iter().map(|l| l.sure()).max().map(|s| if amount.is_some() { crate::sure::sum_sure(s) } else { s }).unwrap_or(Status::Unknown),
                amount,
                why: missing.join("; "),
            })
        };
        // An allowance is set against the allowance of the thing by that name, each on its own (call 480 point 7).
        let allowances = |of: &str| -> Option<JobSide> {
            let its: Vec<&(String, String, crate::value::Derived)> = est.allowance_on.iter().filter(|a| check::same_name(&a.1, of)).collect();
            let missing: Vec<String> = its.iter().filter(|a| a.2.value.is_none()).map(|a| format!("{} has no figure ({})", a.1, a.2.note)).collect();
            (!its.is_empty()).then(|| JobSide {
                on: its.iter().map(|a| a.1.clone()).collect(),
                quantity: None,
                unit: String::new(),
                amount: missing.is_empty().then(|| crate::lines::cents(its.iter().filter_map(|a| a.2.value).sum())),
                why: missing.join("; "),
                status: its.iter().map(|a| a.2.status).max().unwrap_or(Status::Unknown),
            })
        };
        let of_allowance = |l: &PriorLine| check::same_name(&l.description, crate::export::ALLOWANCE) && l.class.trim().is_empty() && !l.element.trim().is_empty();
        let named = |name: &str| format!("{}, {name}", crate::export::ALLOWANCE);
        // Lines of the prior estimate that go by one name are one line here, added
        // together: the job's lines of that name are set against all of them at once,
        // not against each in turn.
        let mut compared: Vec<ComparedLine> = Vec::new();
        for l in &lines {
            let (amount, worked) = comes_to(l);
            let allowance = of_allowance(l);
            let called = if allowance { named(&l.element) } else { l.description.clone() };
            let l = &PriorLine { description: called.clone(), ..l.clone() };
            match compared.iter_mut().find(|c| check::same_name(&c.prior.description, &called)) {
                None => compared.push(ComparedLine { prior: l.clone(), prior_amount: amount, worked, of: 1, not_added: 0, job: if allowance { allowances(&l.element) } else { side(&called) } }),
                // A line that was not in its estimate's price adds nothing to one that was.
                Some(c) if l.in_price == Some(false) && c.prior.in_price != Some(false) => {
                    c.of += 1;
                    c.not_added += 1;
                }
                Some(c) if l.in_price != Some(false) && c.prior.in_price == Some(false) => *c = ComparedLine { prior: l.clone(), prior_amount: amount, worked, of: c.of + 1, not_added: c.of, job: c.job.take() },
                Some(c) => {
                    c.prior.quantity = match (c.prior.quantity, l.quantity) {
                        (Some(a), Some(b)) if c.prior.unit.eq_ignore_ascii_case(&l.unit) => Some(a + b),
                        _ => None,
                    };
                    if c.prior.unit_cost != l.unit_cost {
                        c.prior.unit_cost = None;
                    }
                    if c.prior.division != l.division {
                        c.prior.division.clear();
                    }
                    c.prior.amount = c.prior.amount.zip(l.amount).map(|(a, b)| crate::lines::cents(a + b));
                    c.prior_amount = c.prior_amount.zip(amount).map(|(a, b)| crate::lines::cents(a + b));
                    c.worked |= worked;
                    c.of += 1;
                }
            }
        }
        let mut only: Vec<(String, Vec<String>, Option<f64>, Status)> = Vec::new();
        for l in &live {
            if lines.iter().any(|p| check::same_name(&p.description, &l.description)) || only.iter().any(|(d, ..)| check::same_name(d, &l.description)) {
                continue;
            }
            if let Some(s) = side(&l.description) {
                only.push((l.description.clone(), s.on, s.amount, s.status));
            }
        }
        for (_, name, _) in &est.allowance_on {
            let called = named(name);
            if compared.iter().any(|c| check::same_name(&c.prior.description, &called)) || only.iter().any(|(d, ..)| check::same_name(d, &called)) {
                continue;
            }
            if let Some(s) = allowances(name) {
                only.push((called, s.on, s.amount, s.status));
            }
        }
        out.push(Compared {
            path: node.path.clone(),
            name: node.name.clone(),
            status: prior.lines.status,
            source: prior.lines.source.clone(),
            prior_total: crate::lines::cents(lines.iter().filter_map(|l| comes_to(l).0).sum()),
            prior_left_out: lines.iter().filter(|l| figure_of(l).0.is_none()).count(),
            prior_not_in_price: not_in_price_said(&lines),
            markups: prior.markups.clone(),
            lines: compared,
            only_in_job: only,
        });
    }
    out
}

/// The headings this table's reader needs, whole: a table is read as this kind when a row among its first has them all.
pub(super) const PRIOR_NEEDED: [&str; 1] = ["description"];

/// Whether a table's rows have the headings a prior estimate's reader needs. The reader's own test, run without reading the rows in.
pub fn prior_headings(rows: &[Vec<String>]) -> bool {
    columns(rows, &PRIOR_COLUMNS, &PRIOR_NEEDED).is_some()
}

/// Whether a table's rows are an estimate the reader takes: what each line is, and what it comes to or the two it is worked from.
/// The test a sheet of a workbook is found by (call 543 point 9).
pub fn prior_reads(rows: &[Vec<String>]) -> bool {
    columns(rows, &PRIOR_COLUMNS, &PRIOR_NEEDED).is_some_and(|c| comes_to_something(&c))
}

fn comes_to_something(cols: &Columns) -> bool {
    cols.has("amount") || (cols.has("quantity") && cols.has("unit cost"))
}

/// Whether a table that a prior estimate's reader reads has a column for a quantity or for an amount: a table that has one is an
/// estimate made before, and is said so before it is said to be a price list (call 242 point 1).
pub fn prior_has_quantity_or_amount(rows: &[Vec<String>]) -> bool {
    columns(rows, &PRIOR_COLUMNS, &PRIOR_NEEDED).is_some_and(|c| c.has("quantity") || c.has("amount"))
}
