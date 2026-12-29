//! What a row of an estimate made before says (contract 543Q): a figure as an estimator's sheet writes it, a quantity with its unit
//! in the cell, a total by the sum it comes to, a markup by its words, a division by its number or its name.

use crate::check;
use crate::components::Division;
use crate::tables::heading;
use crate::units;

/// Whether a cell has something written in it and no figure at all ("TBD", "by owner").
pub(super) fn no_digit(text: &str) -> bool {
    text.chars().any(char::is_alphanumeric) && !text.chars().any(|c| c.is_ascii_digit())
}

/// A figure less its sign and its dollar mark, and whether it is a credit: `-$500`, `($500.00)` and `$ (500.00)`, as a
/// spreadsheet's currency and accounting formats write one.
fn signed(text: &str) -> (bool, String) {
    let plain = text.trim().replace('\u{2212}', "-");
    let (mut t, mut minus, mut brackets, mut dollar) = (plain.as_str(), false, false, false);
    loop {
        t = t.trim();
        if let Some(rest) = t.strip_prefix('$').filter(|_| !dollar) {
            (t, dollar) = (rest, true);
        } else if let Some(rest) = t.strip_prefix('-').filter(|_| !minus) {
            (t, minus) = (rest, true);
        } else if let Some(rest) = t.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|_| !brackets) {
            (t, brackets) = (rest, true);
        } else {
            return (minus || brackets, t.to_string());
        }
    }
}

/// A figure at the head of a cell, and what stands after it.
fn figure_and_rest(body: &str) -> (&str, &str) {
    let end = body.find(|c: char| !(c.is_ascii_digit() || c == ',' || c == '.')).unwrap_or(body.len());
    (&body[..end], body[end..].trim())
}

/// What is wrong with a figure whose comma parts no thousands: the cell as it was typed, and that same figure with a point.
pub(in crate::tables) fn comma_said(text: &str) -> String {
    let body = signed(text).1;
    let (figure, _) = figure_and_rest(&body);
    let with_a_point = match figure.split_once(',') {
        Some((whole, part)) if !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()) => {
            let whole = whole.replace('.', "");
            format!("; if it is the decimal mark, write a point ({}.{part})", if whole.is_empty() { "0" } else { whole.as_str() })
        }
        _ => "; write it without its commas".to_string(),
    };
    format!("\"{}\" has a comma that does not part thousands{with_a_point}", text.trim())
}

/// What is wrong with a cell that is no figure.
fn not_a_figure(text: &str) -> String {
    let body = signed(text).1;
    let (figure, rest) = figure_and_rest(&body);
    if figure.contains(',') && !units::commas_part_thousands(figure) {
        comma_said(text)
    } else if figure.chars().any(|c| c.is_ascii_digit()) && !rest.is_empty() {
        format!("\"{}\" has \"{rest}\" after its figure; write the figure alone", text.trim())
    } else {
        format!("\"{}\" is not a figure", text.trim())
    }
}

/// A figure of money or of quantity as an estimate writes it: `1,204.50`, `$450`, `($500.00)`. None for an empty cell, and for a
/// dash alone; `$ -` is how an accounting format writes zero.
pub(super) fn money_cell(text: &str) -> Result<Option<f64>, String> {
    let typed = text.trim();
    if typed.is_empty() || typed == "$" || matches!(typed, "-" | "\u{2013}" | "\u{2014}") {
        return Ok(None);
    }
    let (credit, body) = signed(typed);
    if body.is_empty() && credit && typed.contains('$') {
        return Ok(Some(0.0));
    }
    let (figure, rest) = figure_and_rest(body.trim_start_matches('+'));
    if !rest.is_empty() || (figure.contains(',') && !units::commas_part_thousands(figure)) {
        return Err(not_a_figure(text));
    }
    match figure.replace(',', "").parse::<f64>() {
        Ok(x) if x.is_finite() => Ok(Some(if credit { 0.0 - x } else { x })),
        _ => Err(not_a_figure(text)),
    }
}

/// A quantity, and the unit written with it in the cell: `12 CY`, `1,450 SF`, by the reader of a measure typed on a line. A unit
/// that reader does not take (`40 SY`, `2 lots`) is kept as it is written, as a unit column's is.
pub(super) fn quantity_cell(text: &str) -> Result<(Option<f64>, Option<String>), String> {
    let why = match money_cell(text) {
        Ok(x) => return Ok((x, None)),
        Err(why) => why,
    };
    let (credit, body) = signed(text);
    let as_signed = |x: f64| Some(if credit { 0.0 - x } else { x });
    match units::read_measure(&body, true) {
        Some(Ok((x, unit))) => Ok((as_signed(x), Some(unit.to_string()))),
        Some(Err(_)) => Err(why),
        None => {
            let (figure, words) = figure_and_rest(&body);
            let a_unit = words.split_whitespace().count() <= 2 && words.chars().all(|c| c.is_ascii_alphabetic() || c == '.' || c == ' ') && (units::unit_word(words).is_some() || words.chars().filter(|c| c.is_ascii_alphabetic()).count() > 1) && words != "m";
            match money_cell(figure) {
                Ok(Some(x)) if a_unit => Ok((as_signed(x), Some(units::unit_meant(words)))),
                _ => Err(why),
            }
        }
    }
}

/// The words of a row's name, in small letters, less its punctuation, its figures and its percentages.
fn words_of(name: &str) -> Vec<String> {
    heading(name).replace('\u{2019}', "'").split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '&')).filter(|w| w.chars().any(|c| c.is_alphabetic() || c == '&')).map(str::to_string).collect()
}

/// How a row's name says it is a total.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Worded {
    /// It names no work: "TOTAL", "Subtotal", "Total of the above", "Division 3 total", "Total with overhead". Never a line.
    Bare,
    /// It names what it may be a total of, or may be work itself: "Concrete Total", "Total demolition".
    Named,
}

/// The words a total is written with that name no work.
const OF_A_TOTAL: &[&str] = &[
    "total", "totals", "subtotal", "subtotals", "sub", "grand", "sum", "cost", "costs", "price", "job", "estimate", "estimated", "bid", "project", "contract", "construction", "building", "direct", "indirect", "amount", "of", "the", "above", "all", "this", "page",
    "section", "division", "div", "net", "gross", "line", "lines", "item", "items", "and", "&", "for", "to", "in", "on", "with", "without", "including", "incl", "excluding", "before", "after", "plus", "carried",
];

/// The words that join a total to the markups in it or out of it: "Total with overhead and profit" is the estimate's, where "Total
/// overhead and profit" is the markups'.
const WITH: &[&str] = &["with", "without", "including", "incl", "excluding", "before", "after", "plus"];

pub(super) fn total_worded(name: &str) -> Option<Worded> {
    let words = words_of(name);
    let is_total = |w: &String| matches!(w.as_str(), "total" | "totals" | "subtotal" | "subtotals");
    let begins = words.first().is_some_and(is_total) || (words.len() > 1 && matches!(words[0].as_str(), "sub" | "grand") && is_total(&words[1]));
    let all_of_a_total = |markups_too: bool| words.iter().all(|w| OF_A_TOTAL.contains(&w.as_str()) || (markups_too && of_a_markup(w)));
    let says_total = words.iter().any(|w| is_total(w) || w == "sum");
    let joined = words.iter().any(|w| WITH.contains(&w.as_str()));
    if says_total && all_of_a_total(joined) {
        return Some(Worded::Bare);
    }
    // "Total Division 3 - Concrete" names a division and no work.
    if (begins || words.last().is_some_and(is_total)) && words.iter().any(|w| w == "division") {
        return Some(Worded::Bare);
    }
    (begins || words.last().is_some_and(is_total)).then_some(Worded::Named)
}

/// The words of a markup on an estimate. Overhead, profit, markup, fee, margin, contingency, tax, bond and insurance are call 543's;
/// "Markup", "Margin", "Tax", contingency and commission are an estimating program's own, and "O&P" and "Addons" others'
/// (`record/research/survey-words-estimating-1208.md`, CoConstruct's markup page and Sage's feature list).
const MARKUPS: &[&str] = &[
    "overhead", "overheads", "profit", "profits", "markup", "markups", "fee", "fees", "margin", "margins", "contingency", "contingencies", "tax", "taxes", "bond", "bonds", "insurance", "commission", "o&p", "addon", "addons",
];

/// The words that say whose or which markup it is, or what it is on, and name no work.
const ON_A_MARKUP: &[&str] = &[
    "general", "contractor", "contractors", "contractor's", "contractors'", "gc", "gc's", "builder", "builders", "builder's", "builders'", "company", "home", "office", "our", "management", "construction", "design", "estimating", "owner's", "sales", "use", "state", "local", "county",
    "city", "gross", "receipts", "performance", "payment", "bid", "liability", "risk", "workers", "workers'", "worker's", "comp", "compensation", "job", "project", "contract", "total", "totals", "subtotal", "on", "of", "the", "for", "at", "and", "&", "plus", "material", "materials", "labor", "subs", "subcontracts", "cost",
    "costs", "net", "percent",
];

fn of_a_markup(word: &str) -> bool {
    MARKUPS.contains(&word) || ON_A_MARKUP.contains(&word)
}

/// Whether a row's words are a markup on the job and nothing else: "Overhead 10%", "General contractor's fee", "Bond". "Overhead
/// door", "Permit fee" and "Bond beam" are not.
pub(super) fn is_markup(name: &str) -> bool {
    let mut words = words_of(name);
    // "Mark-up" and "mark up", "add-on": one word.
    while let Some(i) = words.windows(2).position(|w| (w[0] == "mark" && w[1] == "up") || (w[0] == "add" && matches!(w[1].as_str(), "on" | "ons"))) {
        let last = words.remove(i + 1);
        words[i].push_str(&last);
    }
    let has = |word: &str| words.iter().any(|w| w == word);
    // A designer's fee is a cost of the job; a contingency for the design is not.
    let designers = has("design") && (has("fee") || has("fees"));
    words.iter().any(|w| MARKUPS.contains(&w.as_str())) && words.iter().all(|w| of_a_markup(w)) && !designers
}

/// What the rows above a row come to, back to each heading and each total: how a total is told (call 543 point 9).
pub(super) struct Above {
    /// Running sums from the first row, one longer than the rows: the lines', the markups', how many have a figure, and how many
    /// could not be read.
    sums: Vec<(f64, f64, usize, usize)>,
    /// The rows a heading or a total stands before.
    starts: Vec<usize>,
}

impl Above {
    pub(super) fn new() -> Above {
        Above { sums: vec![(0.0, 0.0, 0, 0)], starts: vec![0] }
    }
    fn push(&mut self, line: f64, markup: f64, figures: usize, unread: usize) {
        let l = self.sums[self.sums.len() - 1];
        self.sums.push((l.0 + line, l.1 + markup, l.2 + figures, l.3 + unread));
    }
    pub(super) fn line(&mut self, amount: Option<f64>) {
        self.push(amount.unwrap_or(0.0), 0.0, usize::from(amount.is_some()), 0);
    }
    pub(super) fn markup(&mut self, amount: Option<f64>) {
        self.push(0.0, amount.unwrap_or(0.0), usize::from(amount.is_some()), 0);
    }
    pub(super) fn unread(&mut self) {
        self.push(0.0, 0.0, 0, 1);
    }
    /// A heading or a total stands here.
    pub(super) fn close(&mut self) {
        let here = self.sums.len() - 1;
        if self.starts.last() != Some(&here) {
            self.starts.push(here);
        }
    }
    /// The sums back to a start: the lines, the markups, the rows with a figure, the rows not read.
    fn since(&self, start: usize) -> (f64, f64, usize, usize) {
        let (a, b) = (self.sums[start], self.sums[self.sums.len() - 1]);
        (b.0 - a.0, b.1 - a.1, b.2 - a.2, b.3 - a.3)
    }
    fn comes_to(&self, start: usize, amount: f64) -> Option<usize> {
        let (lines, markups, rows, _) = self.since(start);
        // To the dollar: a sheet rounds its totals.
        let is = |sum: f64| (sum - amount).abs() < 1.0;
        (rows > 0 && (is(lines) || (markups != 0.0 && (is(lines + markups) || is(markups))))).then_some(rows)
    }
    /// How many rows above an amount is the sum of, back to the last heading or total, or to one before it.
    pub(super) fn total(&self, amount: f64) -> Option<usize> {
        self.starts.iter().rev().find_map(|s| self.comes_to(*s, amount))
    }
    /// The same for a row that is not worded as a total: two rows or more, back to the last heading or total, or all of them.
    pub(super) fn total_unsaid(&self, amount: f64) -> Option<usize> {
        let last = self.starts.last().copied().unwrap_or(0);
        [last, 0].into_iter().filter(|_| amount.abs() >= 1.0).find_map(|s| self.comes_to(s, amount).filter(|rows| *rows > 1))
    }
    /// What the rows add to back to the last heading or total that has any under it, and how many of them were not read.
    pub(super) fn block(&self) -> (f64, usize) {
        let here = self.sums.len() - 1;
        let (lines, markups, _, unread) = self.since(self.starts.iter().rev().copied().find(|s| *s < here).unwrap_or(0));
        (lines + markups, unread)
    }
}

/// A division's name as it is compared: "&" is "and", and commas are no part of it.
fn title_of(text: &str) -> String {
    text.to_lowercase().replace('&', " and ").split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

fn titled(text: &str) -> Option<Division> {
    let t = title_of(text);
    Division::ALL.into_iter().find(|d| title_of(d.title()) == t)
}

/// What an estimate writes for a division: whether it says the word, its number and the name after it. A number of five or six
/// figures ("03300", "09 29 00") is a section's, and its first two are its division's.
fn parted(text: &str) -> (bool, Option<u32>, String) {
    let t = text.trim();
    let lower = t.to_ascii_lowercase();
    let rest = ["divisions", "division", "div."].iter().find_map(|w| lower.strip_prefix(w)).or_else(|| lower.strip_prefix("div").filter(|r| !r.starts_with(|c: char| c.is_ascii_alphabetic())));
    let worded = rest.is_some();
    let rest = rest.unwrap_or(&lower).trim_start_matches(|c: char| !c.is_alphanumeric());
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == ' ' || c == '.')).unwrap_or(rest.len());
    let (figures, name) = rest.split_at(end);
    let first: String = figures.trim().chars().take_while(char::is_ascii_digit).collect();
    let number = match first.len() {
        1 | 2 => first.parse().ok(),
        5 | 6 => first[..2].parse().ok(),
        _ => None,
    };
    (worded, number, name.trim_matches(|c: char| !c.is_alphanumeric()).to_string())
}

/// A division as a Division column writes it, by number or by name, against the sixteen; and why one is not read.
pub(super) fn division_read(text: &str) -> Result<Division, String> {
    let (_, number, name) = parted(text);
    let by_number = number.and_then(|n| u8::try_from(n).ok()).and_then(Division::of_number);
    match (by_number, titled(&name).or_else(|| titled(text))) {
        (Some(d), Some(other)) if d != other => Err(format!("has the number of {} and the name of {}", d.title(), other.title())),
        (Some(d), _) | (None, Some(d)) => Ok(d),
        (None, None) => Err("is none of the sixteen".into()),
    }
}

/// What a heading says of the lines under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Headed {
    /// A division. `by_title`: by its title alone, so that the next heading that is none ends it.
    In { division: Division, by_title: bool },
    /// It says it is a division, and is none of the sixteen.
    NoneOfThem,
    /// Another heading: a part of the division it stands in, or none.
    Other,
}

/// What a row with no figure is a heading of. "3. Framing" is an estimator's own number: a number with no word "division" is read
/// only where the name after it begins as that division's title does.
pub(super) fn headed(text: &str) -> Headed {
    if !text.chars().any(char::is_alphabetic) {
        return Headed::Other;
    }
    let (worded, number, name) = parted(text);
    if worded && (number.is_some() || !name.is_empty()) {
        return division_read(text).map_or(if number.is_some() { Headed::NoneOfThem } else { Headed::Other }, |division| Headed::In { division, by_title: false });
    }
    if let Some(division) = titled(text) {
        return Headed::In { division, by_title: true };
    }
    let first = |t: &str| title_of(t).split(' ').next().map(str::to_string);
    match (number, division_read(text)) {
        (Some(n), Ok(division)) if n == u32::from(division.number()) && first(&name) == first(division.title()) => Headed::In { division, by_title: false },
        _ => Headed::Other,
    }
}

/// Whether two units are one, a count being a count.
pub(super) fn one_unit(a: &str, b: &str) -> bool {
    check::same_name(a, b) || units::same_unit_word(a, b) || (units::counted_by(a) && units::counted_by(b))
}
