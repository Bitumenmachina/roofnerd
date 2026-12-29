use super::*;
use crate::components::BySize;
use crate::export::by_size::{self, Asked};
use crate::export::yard_size::{self, Of};
use crate::pricelist::{at_size, Parts};

#[path = "quoted.rs"]
mod quoted;

/// The number a row has in its file: what the reader of the file gave, or its place in
/// the rows counted from 1.
pub(super) fn row_number(numbers: Option<&[usize]>, i: usize) -> usize {
    numbers.and_then(|n| n.get(i).copied()).unwrap_or(i + 1)
}

/// A figure as a list writes it: `4.25`, `1,204.50`, `$450`. A comma is read only where
/// it parts thousands, by the rule a typed price is read by. Anywhere else it may be the
/// decimal mark of a list written in another country, where `9,05` is nine and a bit and
/// `1.204,50` is twelve hundred: the figure is refused, not guessed at.
pub(super) fn list_figure(text: &str) -> Result<f64, String> {
    let t = text.trim().trim_start_matches('$').trim();
    // The same rule a price typed at the keyboard is read by (`units::parse_price`).
    if t.contains(',') && !units::commas_part_thousands(t) {
        return Err(super::prior::read::comma_said(text));
    }
    // A price is dollars and cents, as written: 1e3 is a way of writing a figure that nobody writes a price in (call 213 point 10).
    let x: f64 = if t.contains(['e', 'E']) { None } else { t.replace(',', "").parse().ok() }.ok_or_else(|| format!("\"{}\" is not a figure", text.trim()))?;
    if !x.is_finite() {
        return Err(format!("\"{}\" is not a figure", text.trim()));
    }
    Ok(x)
}

const SIZE_PRICED: &str = "Size priced";
const HELD: &str = "Held";

/// The job's price list as rows: its headings, then for each material its own price and
/// how it is ordered, then each supplier's price for it.
pub fn prices_out(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = vec![PRICE_HEADINGS.iter().map(|h| h.to_string()).collect()];
    // A price by size and a held quote each have a column, on a job that has one (call 533).
    let (sized, held) = {
        let mut q = job.world.query::<&Supply>();
        q.iter(&job.world).fold((false, false), |(s, h), x| (s || x.is_by_size(), h || !x.held.is_empty()))
    };
    let last = PRICE_HEADINGS.len();
    let size_at = sized.then_some(last);
    let held_at = held.then_some(last + usize::from(sized));
    rows[0].extend([(sized, SIZE_PRICED), (held, HELD)].into_iter().filter(|x| x.0).map(|x| x.1.to_string()));
    let with = |mut row: Vec<String>, at: Option<usize>, to: &str| {
        if let Some(at) = at.filter(|_| !to.is_empty()) {
            row.resize(row.len().max(at + 1), String::new());
            row[at] = to.to_string();
        }
        row
    };
    for e in job.order.clone() {
        let (Some(node), Some(supply)) = (job.world.get::<Node>(e), job.world.get::<Supply>(e)) else { continue };
        let by = supply.price.unit.trim_start_matches("$/").to_string();
        let priced = |v: &Val<f64>, supplier: &str| -> Vec<String> { vec![node.name.clone(), by.clone(), v.value.map(exact).unwrap_or_default(), supplier.to_string(), status_said(v.status).to_string(), v.source.clone()] };
        let size = crate::pricelist::size_said;
        let mut its = supply.sizes(None).map(crate::pricelist::in_order).unwrap_or_default().into_iter();
        let first = its.next();
        let mut own = priced(first.map(|f| f.1).unwrap_or(&supply.price), "");
        if let Some(o) = &supply.order {
            own.push(format!("{} {}", o.factor.value.map(exact).unwrap_or_else(|| "unknown".to_string()), o.factor.unit));
            own.push(if o.round_up { "yes" } else { "no" }.to_string());
            own.push(status_said(o.factor.status).to_string());
            own.push(o.factor.source.clone());
        }
        rows.push(with(own, size_at, first.map(|f| size(f.0)).unwrap_or_default()));
        rows.extend(its.map(|(s, v)| with(priced(v, ""), size_at, size(s))));
        for (supplier, quote) in &supply.quotes {
            let held = supply.held.get(supplier).map(|against| format!("held against {against}")).unwrap_or_default();
            match supply.sizes(Some(supplier)) {
                None => rows.push(with(priced(quote, supplier), held_at, &held)),
                Some(sizes) => rows.extend(crate::pricelist::in_order(sizes).into_iter().map(|(s, v)| with(with(priced(v, supplier), size_at, size(s)), held_at, &held))),
            }
        }
    }
    rows
}

/// A price as a list writes it: `4.25`, `$4.25`, `4.25/lb`, `$1,204.50 / sheet`. The
/// figure, and the unit after the stroke if there is one.
pub(super) fn price_cell(text: &str) -> Result<(f64, Option<String>), String> {
    price_cell_by(text, "", true)
}

/// `price_cell`, for a row that says what it is bought by (`by`, as the row writes it; empty where it does not): a price
/// that is not a figure is given its example in that unit, $4.25/gal for a thing bought by the gallon (call 410, Y5).
/// `bare`: a unit with neither a stroke nor "per" before it is read ("13.90 ea"), as a list's cell is, where it is the
/// row's own or another size of its measure ("$0.27 SF" on a row by the gallon is no figure, as before: call 410, Y5); a
/// price typed by a person is not (call 213 point 10 refuses "1850 each" there).
pub(super) fn price_cell_by(text: &str, by: &str, bare: bool) -> Result<(f64, Option<String>), String> {
    let t = text.trim();
    let like = if by.trim().is_empty() { "$4.25/SF or $180/EA".to_string() } else { format!("$4.25/{}", by.trim()) };
    let (figure, unit) = match t.split_once('/').or_else(|| split_per(t, |unit| bare && (by.trim().is_empty() || list_unit(unit) == list_unit(by) || units::price_by(1.0, unit, by).is_some()))) {
        Some((f, u)) => (f.trim(), Some(u.trim().to_string()).filter(|u| !u.is_empty())),
        None => (t, None),
    };
    let x = list_figure(figure).map_err(|why| if why.contains("comma") { format!("its price: {why}") } else { format!("its price, \"{}\", is not a figure; write a price as dollars, like {like}", text.trim()) })?;
    if x < 0.0 {
        return Err(format!("its price, \"{}\", is less than nothing", text.trim()));
    }
    Ok((x, unit))
}

/// A price written with a word for its stroke, or with none: "13.90 per sheet", "13.90 ea" (contract 461S point 3). With no
/// "per", only a unit the table of them has (`units::unit_word`), and that `bare` takes, is taken for one.
fn split_per(t: &str, bare: impl Fn(&str) -> bool) -> Option<(&str, &str)> {
    let at = t.find(|c: char| c.is_alphabetic())?;
    let (figure, words) = (&t[..at], &t[at..]);
    if !figure.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    match words.get(..4) {
        Some(per) if per.eq_ignore_ascii_case("per ") => Some((figure, &words[4..])),
        _ => units::unit_word(words).filter(|_| bare(words)).map(|_| (figure, words)),
    }
}

/// A unit as a list writes it, by the program's word for it (`units::unit_meant`).
pub(super) fn unit_as_written(unit: &str) -> String {
    units::unit_meant(unit)
}

/// A unit as a price list's row writes it: as `unit_as_written`, and a count as a counter man writes it ("each", "ea",
/// "pc", "pcs", "piece", "pieces", any case, a full stop after it) is EA (call 390, Y6).
pub(crate) fn list_unit(unit: &str) -> String {
    if units::counted_by(unit) {
        "EA".to_string()
    } else {
        units::unit_meant(unit)
    }
}

/// Whether a row's unit is the one a thing is bought by: the same unit by the table of unit words, or a counter man's count
/// where it is bought by the EA. A thing bought by the piece (a 16 ft plate) stays the piece: "each" is not taken for it.
pub(super) fn same_unit(row: &str, by: &str) -> bool {
    units::same_unit_word(row, by) || (units::unit_word(by) == Some("EA") && units::counted_by(row))
}

/// A price by another size of the same measure, as it is said: "$450.00/SQ taken as $4.50/SF" (contract 461S point 2).
fn taken_as(x: f64, unit: &str, at: f64, by: &str) -> String {
    // To the places it needs: $4.55 by the M is $0.00455, and not $0.0046.
    let places = (2..=7).find(|p| ((at * 10f64.powi(*p)).round() / 10f64.powi(*p) - at).abs() < 1e-9).unwrap_or(7);
    format!("{} taken as ${}/{by}", dollars(x, unit), crate::view::figure(at, places as usize))
}

/// What stands after where a price is from, when it was typed by the square or another unit of area (`units::price_of_the_square`): the price as it
/// was typed, and the step it was worked by.
pub(crate) fn typed_by_the_square(x: f64, unit: &str, order: &crate::components::Order) -> String {
    format!(" (typed as {}, {} {})", dollars(x, unit), crate::view::num(order.factor.value.unwrap_or_default()), order.factor.unit)
}

/// A price as it is held: to the cent, or to the three or four places a supplier's list
/// gives it to when it has them ($12.345/sheet is not said as $12.35, which would not
/// multiply to the amount: J17A-11).
pub(super) fn dollars(x: f64, by: &str) -> String {
    let places = (2..=4).find(|p| ((x * 10f64.powi(*p)).round() / 10f64.powi(*p) - x).abs() < 1e-9).unwrap_or(4);
    format!("${}/{by}", crate::view::figure(x, places as usize))
}

/// How sure a row's price is and where it came from, by the row's own "How sure" and "Where from" (call 538): its own where it
/// has them. `how`, whoever brings the list in saying so, is for a row that has none. A row that says one of the two and not
/// the other takes the other from `how`, and is no surer than either. One that says Unknown, or a word that is none of the
/// three (a yard's "In stock"), says nothing of a price. The last is whether both are the row's own.
fn own_word(cols: &Columns, row: &[String], how: &Entered) -> (Status, String, bool) {
    let source = cols.cell(row, "source");
    match status_read(cols.cell(row, "status")) {
        Some(s) if s != Status::Unknown && cols.has("source") => match source {
            "" => (s.max(how.status), how.source.to_string(), false),
            source => (s, source.to_string(), true),
        },
        None if cols.cell(row, "status").is_empty() && cols.has("status") && !source.is_empty() => (how.status, source.to_string(), false),
        _ => (how.status, how.source.to_string(), false),
    }
}

/// Whether a row's price is typed over one the job holds with the job's own words left beside it (call 538): the words are the
/// old price's, and not the new one's.
fn over_our_words(held: Option<&Val<f64>>, price: Option<f64>, status: Status, source: &str) -> bool {
    held.is_some_and(|v| v.status == status && v.source == source && v.value.zip(price).is_some_and(|(a, b)| (a - b).abs() > 1e-9))
}

/// Bring a price list in. `supplier` says whose prices these are when the table has no
/// column for it (none: the job's own). `how` is whoever brings the list in saying how
/// sure its prices are and where they came from: it is for the rows that do not say so
/// themselves (`own_word`, call 538), and the result says how many do. With no `how`, the
/// list's own columns are read; a list that has neither is refused. With `add`, a row for a material the job does not
/// have adds the material. `numbers` gives each row's number in its file.
pub fn prices_in(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, supplier: Option<&str>, add: bool, how: Option<Entered>) -> Result<Brought, String> {
    prices_in_as(job, rows, numbers, supplier, add, how, false)
}

/// `prices_in_book`, saying whether a price far from what it is compared with is taken (`take_far`: the estimator said so,
/// `--take-far`) or held, not set, and said (contract 410Y4 point 1). `prices_in` and `prices_in_book` hold it.
#[allow(clippy::too_many_arguments)]
pub fn prices_in_taking(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, unsaved: &[(usize, usize)], supplier: Option<&str>, add: bool, how: Option<Entered>, take_far: bool) -> Result<Brought, String> {
    prices_in_read(job, rows, numbers, supplier, add, how, false, unsaved, take_far, &Default::default())
}

/// `prices_in`, for a list read from a file whose reader says which cells hold a formula with no figure saved
/// (`unsaved`: each cell's row number in the file and its place in its row, counted from 0; contract 410Y2 point 4).
pub fn prices_in_book(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, unsaved: &[(usize, usize)], supplier: Option<&str>, add: bool, how: Option<Entered>) -> Result<Brought, String> {
    prices_in_read(job, rows, numbers, supplier, add, how, false, unsaved, false, &Default::default())
}

/// `prices_in`, for a price typed by a person (`by_hand`: `pricelist::set_price`'s one row), whose $0.00 is a price set
/// on purpose (call 206 point 13), or for a list brought in, whose $0.00 is a price only where the row itself says how
/// sure it is and where it came from (call 389 point 4).
pub(crate) fn prices_in_as(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, supplier: Option<&str>, add: bool, how: Option<Entered>, by_hand: bool) -> Result<Brought, String> {
    // A price typed by a person is taken whatever it is far from: it is the estimator saying so (contract 410Y4).
    prices_in_read(job, rows, numbers, supplier, add, how, by_hand, &[], by_hand, &Default::default())
}

/// `prices_in_as`, with the cells the file's reader says hold a formula with no figure saved (`prices_in_book`), and the
/// materials the list's own rows say have no price (`no_price`, by plain name; `prices_in_database`): a supplier's quote
/// does not become the job's price for one of them.
#[allow(clippy::too_many_arguments)]
fn prices_in_read(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, supplier: Option<&str>, add: bool, how: Option<Entered>, by_hand: bool, unsaved: &[(usize, usize)], take_far: bool, no_price: &std::collections::HashSet<String>) -> Result<Brought, String> {
    // A sheet whose only price column prices by more than one ("Price/M") is refused: a price for one is wanted (contract
    // 410Y4 point 4). Looked for before the sheet to quote's own refusal, which would say it has no price column at all.
    if columns(rows, &PRICE_COLUMNS, &PRICE_NEEDED).is_none() {
        let materials = PRICE_COLUMNS.iter().find(|(w, _)| *w == "material").map(|(_, words)| *words).unwrap_or(&[]);
        for row in rows.iter().take(HEADINGS_WITHIN) {
            if row.iter().any(|c| materials.contains(&heading(c).as_str())) {
                if let Some(h) = row.iter().find(|c| by_more_than_one(c)) {
                    return Err(format!("the column {:?}: priced by more than one; a price for one is wanted", h.trim()));
                }
            }
        }
    }
    // A sheet to quote written before it had a Price column (call 390, Y8).
    if columns(rows, &PRICE_COLUMNS, &PRICE_NEEDED).is_none() && rows.iter().take(HEADINGS_WITHIN).any(|r| ["what to quote", "quantity", "unit"].iter().all(|h| r.iter().any(|c| heading(c) == *h))) {
        return Err("this sheet to quote has no Unit price column: write the sheet again (export supplier) and send that one".into());
    }
    let mut cols = columns(rows, &PRICE_COLUMNS, &PRICE_NEEDED).ok_or_else(|| {
        "this is not a price list this program can read: within its first rows it has no row of headings with a column for what is priced (Material, Item or Description) and one for the price (Price, Unit price or Cost)".to_string()
    })?;
    // Two columns that could each be the price (contract 410Y4 point 5): a yard's cost ("Unit cost", "Cost") beside its
    // "Price", and no heading that says per one by a price word. Which is the yard's price to the builder is not the
    // program's to guess.
    {
        let words = PRICE_COLUMNS.iter().find(|(w, _)| *w == "price").map(|(_, words)| *words).unwrap_or(&[]);
        let of = |cell: &str| -> Option<&str> {
            let h = heading(cell);
            let at = words.iter().position(|w| *w == h).map(|at| 2 * at).or_else(|| price_heading(cell, words))?;
            Some(match words.get(at / 2).copied() {
                _ if at % 2 == 1 => "per one",
                Some("unit cost") | Some("cost each") | Some("your cost") | Some("cost") => "cost",
                Some("price") => "price",
                _ => "per one",
            })
        };
        let head = &rows[cols.row];
        let cost = head.iter().find(|c| of(c) == Some("cost"));
        let price = head.iter().find(|c| of(c) == Some("price"));
        let per_one = head.iter().any(|c| of(c) == Some("per one"));
        if let (Some(cost), Some(price), false) = (cost, price, per_one) {
            return Err(format!("two columns could be the price: {:?} and {:?}: keep one", cost.trim(), price.trim()));
        }
        // A cost beside a price by more than one ("Unit cost" and "Price (C)"), and no price for one: the yard's price
        // is the one that cannot be read, and its cost is not taken in its place (call 438).
        if let (Some(_), None, false, Some(more)) = (cost, price, per_one, head.iter().find(|c| by_more_than_one(c) && heading(c).contains("price"))) {
            return Err(format!("the column {:?}: priced by more than one; a price for one is wanted", more.trim()));
        }
    }
    // What each price is for, by a column of its own beside the unit's (call 533): "Per" is the unit where there is no other.
    let mut per_at = rows[cols.row].iter().enumerate().position(|(i, c)| cols.at.get("unit") != Some(&i) && PER_HEADINGS.contains(&heading(c).as_str()));
    let unit_is_per = cols.at.get("unit").copied().filter(|u| heading(&rows[cols.row][*u]) == "per");
    if let (Some(per), Some(other)) = (unit_is_per, cols.overruled.get("unit").and_then(|v| v.iter().copied().find(|i| !PER_HEADINGS.contains(&heading(&rows[cols.row][*i]).as_str())))) {
        cols.at.insert("unit", other);
        let named = rows[cols.row][other].trim().to_string();
        cols.not_used.retain(|c| *c != named);
        per_at = Some(per);
    }
    if let Some(per) = per_at {
        cols.not_used.retain(|c| c.trim() != rows[cols.row][per].trim());
    }
    // The columns that price by more than one are named as such, not among the columns not read for no use (point 4).
    let by_more: Vec<String> = cols.not_used.iter().filter(|c| by_more_than_one(c)).cloned().collect();
    cols.not_used.retain(|c| !by_more_than_one(c));
    // The unit the price's heading names ("Price/LF"): each row's price is for it, as a unit after the stroke in its cell is.
    let head_unit = cols.at.get("price").and_then(|at| rows[cols.row].get(*at)).and_then(|h| heading_unit(h));
    // The sheet to quote come back (call 389 point 2): its "How sure" is the quantity's, and is never read as a price's.
    let quote_sheet = is_quote_sheet(rows, &cols);
    if quote_sheet {
        if let Some(i) = cols.at.remove("status") {
            cols.not_used.push(rows[cols.row][i].trim().to_string());
        }
        // Its quantities are read, and one the yard changed is said (call 533).
        cols.not_used.retain(|c| heading(c) != "quantity");
    }
    if !cols.has("unit") {
        return Err("the price list has no column for what each thing is bought by (Unit, UOM or Bought by): a price is for a unit, and this cannot tell a pound from a sheet".into());
    }
    let own_words = how.is_none() && cols.has("status") && cols.has("source");
    if !own_words && how.is_none() {
        return Err("say how sure these prices are and where they came from (--status, --source): the list has no columns for it".into());
    }
    if let Some(s) = supplier {
        if s.trim().is_empty() {
            return Err("a supplier has a name".into());
        }
    }
    all_or_nothing(job, |job| {
        // A sheet to quote ends where it says what is not in it: those rows are not rows to quote, and are not read
        // (call 389, ruled at the first hand-back); nor are the empty rows above them.
        let end = if quote_sheet {
            let mut end = rows.iter().enumerate().skip(cols.row + 1).find(|(_, r)| r.first().is_some_and(|c| c.trim().starts_with("Not in this list"))).map(|(i, _)| i).unwrap_or(rows.len());
            while end > cols.row + 1 && rows[end - 1].iter().all(|c| c.trim().is_empty()) {
                end -= 1;
            }
            end
        } else {
            rows.len()
        };
        let rows = &rows[..end];
        // The rows above the headings as the file has them: an empty row the reader left out is one of them (call 410, Y5).
        let above = row_number(numbers, cols.row).saturating_sub(1).max(cols.row);
        let mut out = Brought { rows: rows.len().saturating_sub(cols.row + 1), columns_not_used: cols.not_used.clone(), columns_by_more: by_more.clone(), above, ..Brought::default() };
        // The row's quantity, where the list carries one (the yard's sheet does): a price is set against it, never taken
        // from it (call 410 point 4).
        let quantity_at = rows.get(cols.row).and_then(|r| r.iter().position(|c| heading(c) == "quantity"));
        // The quantity the yard's sheet of the job as it stands writes for each material and unit (calls 413 point 6, 417):
        // a row of the sheet come back whose quantity is not it is said. Only for the sheet to quote, whose quantities are
        // the job's.
        // What the job's own sheet to quote asks, once: a price brought in moves no quantity.
        let sent = if quote_sheet { by_size::asked(job) } else { Vec::new() };
        let mut asked_of_job = sent.clone();
        let job_quantity: std::collections::HashMap<(String, String), (String, String)> = if quote_sheet && quantity_at.is_some() {
            yard_quantities(&sent)
        } else {
            Default::default()
        };
        // The quantity the job's yard's sheet writes, for the held line's "it reads like the row's total" (contract 410Y4
        // point 1): the same as `job_quantity`, worked for any list, once, where a held row needs it.
        let mut yard_quantity: Option<std::collections::HashMap<(String, String), (String, String)>> = if job_quantity.is_empty() { None } else { Some(job_quantity.clone()) };
        // A size's row of the sheet to quote is set against its own quantity: the name has a row for each size (call 464 part D).
        let sized_row = |row: &[String]| quantity_at.filter(|_| quote_sheet).and_then(|at| row.get(at)).filter(|q| list_figure(q).is_ok()).map(|q| (q.clone(), cols.cell(row, "unit").to_string()));
        // A money column not read beside the price read ("Price" beside "Unit price"): a row with no price and a figure
        // there is said, once for all of them (call 416 point 3).
        let other_price: Option<usize> = cols.overruled.get("price").and_then(|v| v.first().copied());
        let mut under_other = 0usize;
        // The lines made of no material that the yard's sheet quotes by their own words ("Base and trim" on a job priced
        // from the starter: call 419, N3), each by its thing, its words and its unit; worked once, where a row needs it.
        let mut made_of_none: Option<Vec<(String, String, String)>> = None;
        // Prices set where the job had none to check them against (call 416 point 4).
        let mut had_none: Vec<String> = Vec::new();
        // The materials a price of this list was said of (call 410 point 4): one note a material.
        let mut said_of: Vec<String> = Vec::new();
        // The materials the job has, and the suppliers, as the job names them.
        // Each by its name as two names are compared (`check::plain_name`), worked once:
        // a row finds its material in one look, not by going through every material
        // (M21-9: a list of 4,000 rows took a minute and a half).
        let mut by_plain: std::collections::HashMap<String, String> = {
            let mut q = job.world.query::<(&Node, &Kind)>();
            let mut found = std::collections::HashMap::new();
            for (n, _) in q.iter(&job.world).filter(|(_, k)| **k == Kind::Material) {
                found.entry(check::plain_name(&n.name)).or_insert_with(|| n.path.clone());
            }
            // An item is its own entry in the price list (call 196).
            let mut items = job.world.query::<(&Node, &crate::Item)>();
            for (n, _) in items.iter(&job.world) {
                found.entry(check::plain_name(&n.name)).or_insert_with(|| n.path.clone());
            }
            found
        };
        let mut suppliers: Vec<String> = {
            let mut q = job.world.query::<&Supply>();
            let mut all: Vec<String> = q.iter(&job.world).flat_map(|s| s.quotes.keys().cloned()).collect();
            all.sort();
            all.dedup();
            all
        };
        // The supplier named for the list, as the job holds the name where it has that supplier (call 390, Y9).
        let supplier: Option<String> = supplier.map(|w| suppliers.iter().find(|known| check::same_name(known, w)).cloned().unwrap_or_else(|| w.to_string()));
        let supplier = supplier.as_deref();
        // How many prices the job held of that supplier before this list, and how many of them it changes (call 390, Y2).
        let held_before = supplier.map(|s| {
            let mut q = job.world.query::<&Supply>();
            q.iter(&job.world).filter(|sup| sup.quoted(s)).count()
        }).unwrap_or(0);
        // What it had quoted before this list, by the material: a row left empty beside one just priced has no earlier price.
        let quoted_before: std::collections::HashMap<String, Supply> = match supplier {
            Some(s) => by_plain.iter().filter_map(|(name, path)| Some((name.clone(), job.find(path).and_then(|e| job.world.get::<Supply>(e)).filter(|sup| sup.quoted(s))?.clone()))).collect(),
            None => Default::default(),
        };
        // The rows in the yard's own words, put in the job's (call 533): each row's size first (call 538).
        let mut in_words = rows.to_vec();
        let sizes = if by_hand { Default::default() } else { sizes_in_our_words(job, &mut in_words, &cols, &sent, quote_sheet, how.is_none() && supplier.is_none(), &by_plain) };
        out.columns_not_used.retain(|c| !sizes.read.contains(c));
        if !sizes.unchecked.is_empty() {
            out.notes.push(format!("the job has no size to set these against, and theirs is not checked: {}", first_ten(&sizes.unchecked)));
        }
        let (in_theirs, per_refused) = if by_hand { Default::default() } else { in_our_words(job, &mut in_words, &cols, per_at, quote_sheet, &by_plain) };
        let rows = &in_words[..];
        if !sent.is_empty() {
            let gone = not_on_it(&sent, rows, &cols);
            if !gone.is_empty() {
                out.notes.push(format!("{} of the sheet to quote {} not on it: {}", crate::view::so_many(gone.len(), "row"), if gone.len() == 1 { "is" } else { "are" }, first_ten(&gone)));
            }
        }
        let mut changed_quotes = 0usize;
        // Materials not quoted, on however many rows, that already hold that supplier's price (call 390, Y3).
        let mut earlier_stands: std::collections::HashSet<String> = std::collections::HashSet::new();
        // The rows typed over with the job's old words left beside them (call 538).
        let mut old_words: std::collections::HashSet<usize> = std::collections::HashSet::new();
        // The materials the list itself says the job has no price of its own for: a quote beside one stays a quote (call 538),
        // but for one new to a material the job holds with no price, which prices it as a supplier's own list does (call 108).
        let mut new_to_it = |r: &Vec<String>| {
            let (who, name) = (cols.cell(r, "supplier"), cols.cell(r, "material"));
            let Ok((x, _)) = price_cell(cols.cell(r, "price")) else { return false };
            let Some(s) = by_plain.get(&check::plain_name(name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)) else { return false };
            let held = s.quotes.iter().find(|(k, _)| check::same_name(k, who));
            let is = |v: &Val<f64>| v.value.is_some_and(|v| (v - x).abs() < 1e-9);
            !who.is_empty() && s.price.value.is_none() && !held.is_some_and(|(k, v)| is(v) || s.sizes(Some(k)).is_some_and(|m| m.values().any(is)))
        };
        let says_none: std::collections::HashSet<String> = if supplier.is_none() && cols.has("status") && cols.has("source") {
            rows.iter().skip(cols.row + 1).filter(|r| cols.cell(r, "supplier").is_empty() && cols.cell(r, "price").is_empty() && status_read(cols.cell(r, "status")) == Some(Status::Unknown)).map(|r| check::plain_name(cols.cell(r, "material"))).collect()
        } else {
            Default::default()
        };
        let new_quotes: std::collections::HashSet<usize> = if says_none.is_empty() { Default::default() } else { (cols.row + 1..rows.len()).filter(|i| new_to_it(&rows[*i])).collect() };
        // What each row of this list has priced so far: a thing priced twice at two
        // prices is not taken a second time.
        let mut priced: Vec<(String, Option<String>, usize, Option<f64>)> = Vec::new();
        // Windows and doors priced by their size on the sheet to quote: read apart, and no row below (call 464 part D). Then
        // framing lumber and sheets, whose sizes come to one price a material (contract 469Y2).
        let list = List { cols: &cols, numbers, theirs: &in_theirs, head_unit: head_unit.as_deref(), supplier };
        // First what a yard has priced on the job's own sheet that no material of the price list stands for (call 542).
        let quoted = quoted::read(job, &sent, rows, &list, &by_plain, how.as_ref(), &sizes.refused, &per_refused, take_far, &mut out)?;
        had_none.extend(quoted.had_none);
        changed_quotes += quoted.changed;
        let quoted_rows: std::collections::HashSet<usize> = quoted.came_to.iter().map(|c| c.0).collect();
        let mut rows = rows.to_vec();
        for i in &quoted_rows {
            rows[*i][cols.at["price"]].clear();
        }
        let rows = &rows[..];
        // Those the job has a price for already are a named yard's quote, one a material, and are read with the lumber.
        let as_quotes = if quote_sheet { openings_as_quotes(job, rows, &list, &by_plain) } else { Default::default() };
        let sized = match how.as_ref().filter(|_| quote_sheet) {
            Some(how) if as_quotes.is_empty() => openings_by_size(job, rows, &list, how, take_far, &mut out),
            Some(how) => {
                // Their prices taken off, for these rows are not the lines'.
                let mut others = rows.to_vec();
                for r in others.iter_mut().skip(cols.row + 1).filter(|r| as_quotes.contains(&check::plain_name(cols.cell(r, "material")))) {
                    if let Some(c) = cols.at.get("price").and_then(|at| r.get_mut(*at)) {
                        c.clear();
                    }
                }
                openings_by_size(job, &others, &list, how, take_far, &mut out)
            }
            None => Default::default(),
        };
        had_none.extend(sized.had_none.iter().cloned());
        let mut rows = rows.to_vec();
        let by_size = if quote_sheet {
            materials_by_size(job, &sent, &mut rows, &list, &by_plain, &sized.rows, &as_quotes, how.as_ref(), &sizes.refused, &mut out)
        } else if let (false, Some(asked)) = (cols.has("size priced"), &sizes.asked) {
            materials_by_size(job, asked, &mut rows, &list, &by_plain, &Default::default(), &sizes.openings, how.as_ref(), &sizes.refused, &mut out)
        } else {
            sizes_listed(job, &mut rows, &list, how.as_ref(), &by_plain, &mut out)
        };
        let rows = &rows[..];
        let read_apart = |i: usize| quoted_rows.contains(&i) || sized.rows.contains(&i) || by_size.taken.contains(&i);
        // Rows of the sheet to quote that the yard left empty: not quoted, and nothing is set for them (call 389 point 2).
        let mut not_quoted = 0usize;
        let mut no_price_rows: Vec<usize> = Vec::new();
        // Rows that are the job's own price come back under a supplier's name, unchanged (call 389 point 3).
        let mut ours = by_size.ours.len();
        // What a row is called: its name, and its size where the sheet to quote says one.
        let note_at = rows[cols.row].iter().position(|c| heading(c) == "note");
        let row_called = |i: usize| -> String {
            let name = cols.cell(&rows[i], "material");
            let size = match cols.cell(&rows[i], "size priced") {
                "" => {
                    let on = note_at.and_then(|n| rows[i].get(n)).map(String::as_str).unwrap_or_default();
                    let is_opening = sent.iter().any(|a| a.opening && check::plain_name(&a.what) == check::plain_name(name));
                    by_size::size_on(on).or_else(|| on.split(';').next().map(str::trim).filter(|_| is_opening)).unwrap_or_default()
                }
                size => size,
            };
            if size.is_empty() { name.to_string() } else { format!("{name}, {size}") }
        };
        let mut came_to: Vec<(usize, Fate)> = quoted.came_to.into_iter().chain(sized.came_to.iter().copied()).collect();
        // One material priced for one party at two prices by two rows of this list (call 389 point 5): the rows that
        // price it, each by its number and price, by the material's name, whose price it is and the unit it is priced
        // by, as names are compared (a row in another unit is not a second price of it, and is said for its unit).
        // Each row's key and its price, the price by the unit the job buys the material by (for one the job has not, the unit
        // of its first row here), so that one by the SQ and one by the SF are set against each other (contract 461S).
        type Key = (String, Option<String>, String);
        let mut first_unit: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let mut keyed: Vec<(Key, Option<f64>)> = Vec::with_capacity(rows.len());
        for (i, row) in rows.iter().enumerate() {
            if i <= cols.row {
                keyed.push(Default::default());
                continue;
            }
            let whose = match cols.cell(row, "supplier") {
                "" => supplier.map(check::plain_name),
                named => Some(check::plain_name(named)),
            };
            let name = check::plain_name(cols.cell(row, "material"));
            let (price, unit_in_price) = price_cell_by(cols.cell(row, "price"), cols.cell(row, "unit"), true).map(|(x, u)| (Some(x), u)).unwrap_or_default();
            let mut unit = list_unit(cols.cell(row, "unit"));
            let priced_by = unit_in_price.or_else(|| head_unit.clone()).map(|u| list_unit(&u)).unwrap_or_else(|| unit.clone());
            if unit.is_empty() {
                unit = priced_by.clone();
            }
            let supply = by_plain.get(&name).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e));
            let order = supply.and_then(|s| s.order.clone());
            let held = supply.map(|s| s.price.unit.trim_start_matches("$/").to_string());
            let by = held.unwrap_or_else(|| first_unit.entry(name.clone()).or_insert_with(|| unit.clone()).clone());
            let at = price.map(|x| if same_unit(&priced_by, &by) { x } else { units::price_by(x, &priced_by, &by).or_else(|| units::price_of_the_square(x, &priced_by, &by, order.as_ref())).unwrap_or(x) });
            if units::price_by(1.0, &unit, &by).is_some() || units::price_of_the_square(1.0, &unit, &by, order.as_ref()).is_some() {
                unit = list_unit(&by);
            }
            keyed.push(((name, whose, unit.to_lowercase()), at));
        }
        // Each row set against the job's own price for its material, where it could be our own row come back: brought
        // in for a named supplier, naming none of its own, on a list with the program's own columns for how sure and
        // where from. Worked for every row before any is taken, so the order of the rows does not matter.
        #[derive(Clone, Copy, PartialEq)]
        enum AsOurs {
            /// It says of a material what the job says: price, unit, how sure, where from.
            Unchanged,
            /// Its price is typed over; its unit, how sure and where from read as ours.
            TypedOver,
            /// A price typed on a row that says, in the job's own words, that the material has no price (call 390, Y4).
            FilledIn,
            Not,
        }
        let as_ours: Vec<AsOurs> = rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                if per_refused.contains_key(&i) || !cols.cell(row, "size priced").is_empty() || supplier.is_none() || !cols.has("status") || !cols.has("source") || !cols.cell(row, "supplier").is_empty() {
                    return AsOurs::Not;
                }
                let Some(own) = by_plain.get(&check::plain_name(cols.cell(row, "material"))).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).map(|s| s.price.clone()) else { return AsOurs::Not };
                let by = own.unit.trim_start_matches("$/").to_string();
                let words_ours = status_read(cols.cell(row, "status")) == Some(own.status) && cols.cell(row, "source") == own.source;
                let unit_ours = same_unit(cols.cell(row, "unit"), &by);
                let typed = cols.cell(row, "price");
                let price_ours = if typed.is_empty() { Some(own.value.is_none()) } else { price_cell(typed).ok().map(|(x, u)| u.is_none_or(|u| same_unit(&u, &by)) && own.value.is_some_and(|v| (v - x).abs() < 1e-9)) };
                match price_ours {
                    _ if !(words_ours && unit_ours) => AsOurs::Not,
                    Some(true) => AsOurs::Unchanged,
                    Some(false) if own.value.is_none() && own.status == Status::Unknown => AsOurs::FilledIn,
                    Some(false) => AsOurs::TypedOver,
                    None => AsOurs::Not,
                }
            })
            .collect();
        // Ours come back: at least one row of it is our own, unchanged. Only then does a row typed over carry our words.
        // Or a row of it says, in the job's own words, that a material has no price, and has a price typed on it: no
        // supplier's own list says that (call 390, Y4).
        let ours_back = as_ours.contains(&AsOurs::Unchanged) || as_ours.contains(&AsOurs::FilledIn);
        let mut typed_over = 0usize;
        // The rows of the list, each counted once by what became of it (contract 490E): `out.done` holds a reply for a material added
        // and for each line named as one, besides one for a price set. (`sized` is read above, since contract 469Y2.)
        let (mut taken, mut new_here) = (0usize, 0usize);
        let mut two_prices: std::collections::HashMap<(String, Option<String>, String), Vec<(usize, Option<f64>)>> = std::collections::HashMap::new();
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
            let typed = cols.cell(row, "price");
            if cols.cell(row, "material").is_empty() || (quote_sheet && typed.is_empty()) || read_apart(i) {
                continue;
            }
            if !typed.is_empty() && keyed[i].1.is_none() || by_size.refused.contains(&i) || per_refused.contains_key(&i) || sizes.refused.contains_key(&i) {
                continue;
            }
            two_prices.entry(keyed[i].0.clone()).or_default().push((row_number(numbers, i), keyed[i].1));
        }
        // The rows by the hour that name a trade are that crew's rate and no material (call 464 part B): each by its trade,
        // and the rates its rows give, so that two that differ set neither.
        let trades: Vec<String> = crate::crews::names(job);
        let crew_of = |row: &[String]| -> Option<String> {
            let mut unit = cols.cell(row, "unit").to_string();
            if unit.is_empty() {
                unit = price_cell(cols.cell(row, "price")).ok().and_then(|(_, u)| u).or_else(|| head_unit.clone()).unwrap_or_default();
            }
            let name = cols.cell(row, "material");
            (crate::crews::by_the_hour(&unit) && !by_plain.contains_key(&check::plain_name(name))).then(|| crate::crews::read_trade(&trades, name)).flatten()
        };
        let mut crew_rows: std::collections::HashMap<String, Vec<(usize, Option<f64>)>> = std::collections::HashMap::new();
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
            if let Some(trade) = crew_of(row) {
                let price = price_cell(cols.cell(row, "price")).ok().map(|(x, _)| x);
                crew_rows.entry(trade).or_default().push((row_number(numbers, i), price));
            }
        }
        let by_row: std::collections::HashMap<usize, String> = rows.iter().enumerate().skip(cols.row + 1).filter_map(|(i, row)| crew_of(row).map(|t| (i, t))).collect();
        two_prices.retain(|_, priced| priced.iter().any(|(_, p)| *p != priced[0].1));
        // What each row comes to is told from what it left behind it: refused, held, set, the same, or no price to take.
        let mut at_row: Option<(usize, [usize; 5])> = None;
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1).filter(|(i, _)| !read_apart(*i)) {
            let now = [out.not_used.len(), out.held.len(), taken, out.same, ours + not_quoted + under_other];
            came_to.extend(at_row.replace((i, now)).and_then(|(i, then)| fate(then, now).map(|f| (i, f))));
            let number = row_number(numbers, i);
            let mut skip = |why: String| out.not_used.push((number, why));
            let name = cols.cell(row, "material");
            if let Some(why) = per_refused.get(&i) {
                skip(why.clone());
                continue;
            }
            if name.is_empty() {
                skip("it names no material".into());
                continue;
            }
            // A price cell that holds a formula the file saved no figure for was read as empty: it is not a row left
            // empty, and it is named (contract 410Y2 point 4). Nothing is set from it, as before.
            if cols.cell(row, "price").is_empty() && cols.at.get("price").is_some_and(|at| unsaved.contains(&(number, *at))) {
                skip(format!("{name}: its price is a formula with no figure saved: open the workbook, save it, and bring it in again"));
                continue;
            }
            let figure_beside = cols.cell(row, "price").is_empty() && other_price.and_then(|at| row.get(at)).is_some_and(|c| !c.trim().is_empty() && price_cell(c).is_ok());
            if figure_beside {
                under_other += 1;
            }
            if quote_sheet && figure_beside {
                continue;
            }
            if quote_sheet && cols.cell(row, "price").is_empty() {
                not_quoted += 1;
                no_price_rows.push(i);
                if let Some(s) = supplier {
                    let size = note_at.and_then(|n| row.get(n)).and_then(|n| by_size::size_on(n));
                    if quoted_before.get(&check::plain_name(name)).is_some_and(|had| had.sizes(Some(s)).is_none_or(|sizes| size.is_none_or(|size| at_size(sizes, size).is_some()))) {
                        earlier_stands.insert(check::plain_name(name));
                    }
                }
                continue;
            }
            // Our own row come back unchanged is not a quote: counted, not taken. A row of ours come back typed over is the
            // supplier's quote, and our words on it are not its (call 389 point 3, as ruled at the first hand-back).
            let retyped = ours_back && matches!(as_ours[i], AsOurs::TypedOver | AsOurs::FilledIn);
            if ours_back && as_ours[i] == AsOurs::Unchanged {
                ours += 1;
                continue;
            }
            // How sure, and where from: the row's own words, or whoever brought the list.
            let mut row_says = own_words && !retyped;
            let (status, mut source) = if retyped {
                match how.as_ref() {
                    Some(how) => (how.status, how.source.to_string()),
                    None => (Status::Assumed, format!("{}, typed on our price list", supplier.unwrap_or_default())),
                }
            } else if own_words {
                match (status_read(cols.cell(row, "status")), cols.cell(row, "source")) {
                    (Some(status), source) if !source.is_empty() => (status, source.to_string()),
                    (None, _) => {
                        skip(format!("{name}: how sure it is reads {:?}, which is not Known, Assumed or Unknown", cols.cell(row, "status")));
                        continue;
                    }
                    (Some(_), _) => {
                        skip(format!("{name}: it does not say where its price came from"));
                        continue;
                    }
                }
            } else {
                let how = how.as_ref().expect("checked above");
                let (s, from, own) = own_word(&cols, row, how);
                // The job's own row under a supplier's name says what our price is, and not what theirs is.
                let ours = matches!(as_ours[i], AsOurs::TypedOver | AsOurs::FilledIn);
                let held = by_plain.get(&check::plain_name(name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).and_then(|s| match cols.cell(row, "supplier") {
                    "" => supplier.map_or(Some(&s.price), |w| s.quotes.get(w)),
                    named => s.quotes.iter().find(|(k, _)| check::same_name(k, named)).map(|(_, v)| v),
                });
                let now = price_cell_by(cols.cell(row, "price"), &unit_as_written(cols.cell(row, "unit")), !by_hand).ok().map(|(x, _)| x);
                let over = !by_size.carried.contains_key(&i) && (ours || over_our_words(held, now, s, &from));
                if own && over {
                    old_words.insert(i);
                    (how.status, how.source.to_string())
                } else {
                    row_says = own;
                    (s, from)
                }
            };
            let typed = cols.cell(row, "price");
            let (mut price, unit_in_price) = if typed.is_empty() {
                if status != Status::Unknown {
                    skip(format!("{name}: it has no price"));
                    continue;
                }
                (None, None)
            } else {
                match price_cell_by(typed, &unit_as_written(cols.cell(row, "unit")), !by_hand) {
                    Ok((x, unit)) => (Some(x), unit),
                    Err(why) => {
                        skip(format!("{name}: {why}"));
                        continue;
                    }
                }
            };
            // A zero nobody stood behind is not a price (call 389 point 4): it is one only where the row itself says how
            // sure it is and where it came from, or a person typed it.
            if price == Some(0.0) && !row_says && !by_hand {
                skip(format!("{name}: $0.00 is not taken from a list as a price; a price of nothing is set by its name, on purpose"));
                continue;
            }
            if price.is_some() && status == Status::Unknown {
                skip(format!("{name}: it has a price and says the price is Unknown"));
                continue;
            }
            // A unit the price's heading names stands as the cell's own would (contract 410Y4 point 4).
            let unit_in_price = unit_in_price.or_else(|| head_unit.clone()).map(|u| unit_as_written(&u));
            let unit_cell = unit_as_written(cols.cell(row, "unit"));
            // What the row is bought by, and what its price is for: one unit, or two sizes of one measure ("$380/SQ" on a row
            // by the SF: contract 461S point 2).
            let (mut row_unit, mut unit) = match (unit_cell.as_str(), unit_in_price) {
                ("", Some(u)) => (u.clone(), u),
                ("", None) => {
                    skip(format!("{name}: it does not say what it is bought by"));
                    continue;
                }
                (u, Some(other)) if !u.eq_ignore_ascii_case(&other) && list_unit(u) != list_unit(&other) && !(crate::crews::by_the_hour(u) && crate::crews::by_the_hour(&other)) => {
                    // A count by the piece is the each here: $45/M on a row of pcs.
                    let ordered = by_plain.get(&check::plain_name(name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).and_then(|s| s.order.as_ref());
                    if units::price_by(1.0, &other, &list_unit(u)).is_none() && units::price_of_the_square(1.0, &other, u, ordered).is_none() {
                        skip(format!("{name}: it is bought by the {u} and priced by the {other}{}", units::takes_by_the_square(u, ordered)));
                        continue;
                    }
                    (u.to_string(), other)
                }
                (u, _) => (u.to_string(), u.to_string()),
            };
            // The price by the unit it is held in, where the row gives it by another size of the same measure: said in the
            // reply, and the yard's own figure kept in where it is from. None where the two need a size the row does not give.
            let mut converted: Option<String> = None;
            // A price by the square or another unit of area on what is bought by the bundle, so many to the square, goes by the row's own figure for it
            // (contract 452B2, ruling 8), and is no surer than that figure is.
            let mut status = status;
            // Read in the yard's own words: what its "Per" says, or its word for a unit (call 533).
            if let Some(w) = in_theirs.get(&i).filter(|_| !by_size.carried.contains_key(&i)) {
                converted = Some(w.said.clone());
                source.push_str(&w.source);
                status = status.max(w.status);
            }
            // Prices by size: the one the job carries says so, and names each (contract 469Y2).
            let carried = by_size.carried.get(&i);
            if carried.is_some() {
                converted = Some("its prices by size, together".to_string());
            }
            let ordered: Option<crate::components::Order> = by_plain.get(&check::plain_name(name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).filter(|s| same_unit(&row_unit, s.price.unit.trim_start_matches("$/")) || units::price_by(1.0, &row_unit, "SQ").is_some()).and_then(|s| s.order.clone());
            if let (Some(x), Some(o)) = (price, &ordered) {
                if let Some(at) = units::price_of_the_square(x, &unit, &o.unit, Some(o)) {
                    converted = Some(taken_as(x, &unit, at, &o.unit));
                    source.push_str(&typed_by_the_square(x, &unit, o));
                    status = status.max(o.factor.status);
                    price = Some(at);
                    unit = o.unit.clone();
                    row_unit = o.unit.clone();
                }
            }
            let mut to_unit = |by: &str, unit: &mut String, price: &mut Option<f64>, source: &mut String| -> bool {
                if same_unit(unit, by) && same_unit(&row_unit, by) {
                    return true;
                }
                if units::price_by(1.0, unit, by).is_none() || !(same_unit(&row_unit, by) || units::price_by(1.0, &row_unit, by).is_some()) {
                    return false;
                }
                if let (Some(x), false) = (*price, same_unit(unit, by)) {
                    let at = units::price_by(x, unit, by).expect("asked above");
                    converted = Some(taken_as(x, unit, at, by));
                    source.push_str(&format!(" ({})", dollars(x, unit)));
                    *price = Some(at);
                }
                *unit = by.to_string();
                true
            };
            // Whose price: the row's supplier, or the one named for the whole list.
            let whose = match (cols.cell(row, "supplier"), supplier) {
                ("", given) => given.map(str::to_string),
                (named, _) => Some(named.to_string()),
            };
            let whose = whose.map(|w| suppliers.iter().find(|known| check::same_name(known, &w)).cloned().unwrap_or(w));
            // The material, by its name however it is typed.
            let plain = check::plain_name(name);
            // A row by the hour is no material's: it is the rate of the crew it names (call 464 part B), and one that names
            // no trade is refused.
            if let Some(trade) = by_row.get(&i) {
                if whose.is_some() {
                    skip(format!("{name}: a crew's rate is the job's own, not a supplier's quote: bring it in without a supplier's name"));
                    continue;
                }
                let all = &crew_rows[trade];
                if all.iter().any(|(_, p)| *p != all[0].1) {
                    let numbers: Vec<String> = all.iter().map(|(n, _)| n.to_string()).collect();
                    let mut at: Vec<String> = Vec::new();
                    for (_, p) in all {
                        let said = p.map(|x| dollars(x, "hr")).unwrap_or_else(|| "no rate".into());
                        if !at.contains(&said) {
                            at.push(said);
                        }
                    }
                    let many = match at.len() { 2 => "two".to_string(), 3 => "three".to_string(), n => n.to_string() };
                    skip(format!("{name}: rows {} of this list give the {trade} crew {many} rates, {}; {} was used", numbers.join(" and "), at.join(" and "), if all.len() == 2 { "neither" } else { "none" }));
                    continue;
                }
                match crew_priced(job, CrewRow { trade, price, status, source: &source, take_far: take_far || by_hand }) {
                    Ok(CrewSet::Same) => out.same += 1,
                    Ok(CrewSet::Held(why)) => out.held.push(why),
                    Ok(CrewSet::Set { done, note, had_none: none }) => {
                        out.done.push(done);
                        taken += 1;
                        out.notes.extend(note);
                        had_none.extend(none.then(|| name.to_string()));
                    }
                    Err(why) => skip(format!("{name}: {why}")),
                }
                continue;
            }
            if crate::crews::by_the_hour(&unit) && !by_plain.contains_key(&plain) {
                skip(format!("{name}: a material is not bought by the hour, and it names no trade: a crew's rate is a row by its trade (Carpenter, or 9 Finishes)"));
                continue;
            }
            // A row that names no material and is the lines the yard's sheet quoted by their own words: its price is set
            // on each of them as the line's own (call 419, N3), where the list is the job's own prices. A yard's list
            // brought in under its name has nowhere to hold a quote of a line, and such a row is refused, as before (call
            // 389 holds it so). A list brought in to add what the job has not (`add`, as the window brings one) adds the
            // material, and the lines named as it take its price, as before (call 104). Neither: refused below, as before.
            let alone = by_plain.get(&plain).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).is_some_and(quoted::quotes_alone);
            if let (true, Some(x), None) = (alone || !add && !by_plain.contains_key(&plain), price, &whose) {
                if made_of_none.is_none() {
                    let est = crate::view::estimate(job);
                    made_of_none = Some(est.lines.iter().filter(|l| l.class == Some(crate::Class::Material) && l.material.is_none() && !l.off).map(|l| (l.path.clone(), l.description.clone(), l.priced.unit.clone())).collect());
                }
                let mut x = x;
                if let Some((_, _, by)) = made_of_none.iter().flatten().find(|(_, d, _)| check::plain_name(d) == plain) {
                    if to_unit(by, &mut unit, &mut price, &mut source) {
                        x = price.unwrap_or(x);
                    }
                }
                let theirs: Vec<(String, String, String)> = made_of_none.iter().flatten().filter(|(_, d, u)| check::plain_name(d) == plain && same_unit(&unit, u)).cloned().collect();
                if !theirs.is_empty() {
                    // What the lines hold (contract 410Y4 point 3): one price, which the row is compared with as a price of
                    // a material is; more than one, and the row is not set, for which is the one is not the list's to say.
                    let mut held_at: Vec<(f64, String)> = Vec::new();
                    let mut lines_of = 0usize;
                    let mut looked: Vec<String> = Vec::new();
                    for (path, words, _) in &theirs {
                        if looked.contains(&format!("{path}\u{1f}{words}")) {
                            continue;
                        }
                        looked.push(format!("{path}\u{1f}{words}"));
                        let Some(cost) = job.find(path).and_then(|e| job.world.get::<crate::Cost>(e)) else { continue };
                        for l in cost.lines.iter().filter(|l| l.description == *words && !l.priced_by_material() && l.class == Some(crate::Class::Material)) {
                            lines_of += 1;
                            if let Some(v) = l.unit_cost.value {
                                if !held_at.iter().any(|(x, _)| (x - v).abs() < 1e-9) {
                                    held_at.push((v, l.unit_cost.unit.trim_start_matches("$/").to_string()));
                                }
                            }
                        }
                    }
                    if held_at.len() > 1 {
                        held_at.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
                        let at: Vec<String> = held_at.iter().map(|(x, by)| dollars(*x, if by.is_empty() { &unit } else { by })).collect();
                        skip(format!("{name}: its {lines_of} lines hold {} prices ({}): not set; price each line", held_at.len(), at.join(", ")));
                        continue;
                    }
                    if let (Some((c, by)), Some(x)) = (held_at.first().cloned(), price) {
                        let by = if by.is_empty() { unit.clone() } else { by };
                        if let Some(far) = far_from(x, c) {
                            let q = quantity_for(job, &mut yard_quantity, name, &unit).or_else(|| sized_row(row));
                            let words = with(held_said(name, x, c, &by, "the job's", far, q.as_ref()), &converted);
                            if !take_far {
                                out.held.push(words);
                                continue;
                            }
                            out.notes.push(far_note(name, x, c, &by, far));
                        }
                    }
                    let (mut set, mut none_before, mut same) = (0usize, true, 0usize);
                    let mut done_on: Vec<String> = Vec::new();
                    for (path, words, by) in &theirs {
                        if done_on.contains(&format!("{path}\u{1f}{words}")) {
                            continue;
                        }
                        done_on.push(format!("{path}\u{1f}{words}"));
                        let Some(e) = job.find(path) else { continue };
                        let Some(mut cost) = job.world.get_mut::<crate::Cost>(e) else { continue };
                        for l in cost.lines.iter_mut().filter(|l| l.description == *words && !l.priced_by_material() && l.class == Some(crate::Class::Material)) {
                            let unit = if l.unit_cost.unit.is_empty() { format!("$/{by}") } else { l.unit_cost.unit.clone() };
                            let new = Val { value: Some(x), unit, status, source: source.clone() };
                            none_before &= l.unit_cost.value.is_none();
                            if l.unit_cost == new {
                                same += 1;
                            } else {
                                l.unit_cost = new;
                                set += 1;
                            }
                        }
                    }
                    let lines = |n: usize| if n == 1 { "its line".to_string() } else { format!("its {n} lines") };
                    if set == 0 {
                        out.same += 1;
                    } else {
                        out.done.push(with(format!("{name}: no material of that name; set on {}", lines(set + same)), &converted));
                        out.notes.extend(by_size.changed.get(&i).into_iter().flatten().map(|q| q.clone() + PRICE_TAKEN));
                        taken += 1;
                        had_none.extend(none_before.then(|| name.to_string()));
                    }
                    continue;
                }
            }
            let path = match by_plain.get(&plain) {
                Some(path) => path.clone(),
                None if add => match job.add_material_not_there(name, &row_unit) {
                    Ok(path) => {
                        out.done.push(format!("{name}: added, bought by the {row_unit}"));
                        new_here += 1;
                        by_plain.insert(plain, path.clone());
                        path
                    }
                    Err(why) => {
                        skip(format!("{name}: {why}"));
                        continue;
                    }
                },
                None => {
                    skip(format!("the job has no material called {name:?}: use the job's name for it, or --add it"));
                    continue;
                }
            };
            let e = job.find(&path).ok_or_else(|| format!("no element {path}"))?;
            let known = job.world.get::<Node>(e).map(|n| n.name.clone()).unwrap_or_default();
            // An item with no price yet takes its first: it is its own entry in the price list (call 196).
            if job.world.get::<Supply>(e).is_none() && job.world.get::<crate::Item>(e).is_some() {
                job.world.entity_mut(e).insert(Supply::new(None, Val::unknown(&format!("$/{row_unit}"), "no price entered")));
            }
            let mut supply = job.world.get::<Supply>(e).cloned().ok_or_else(|| format!("{path} has no price to set"))?;
            let by = supply.price.unit.trim_start_matches("$/").to_string();
            if !to_unit(&by, &mut unit, &mut price, &mut source) {
                skip(format!("{name}: priced by the {unit}; the job buys {known} by the {by}{}", units::takes_by_the_square(&by, supply.order.as_ref())));
                continue;
            }
            // Of another size than the job's, or of none where the job asks by size (call 538).
            if let Some(why) = sizes.refused.get(&i) {
                skip(why.clone());
                continue;
            }
            // Two rows at two prices: which is right is not the program's to guess, and neither is taken (call 389 point 5).
            if let Some(all) = two_prices.get(&keyed[i].0) {
                let said = |x: &Option<f64>| x.map(|x| dollars(x, &by)).unwrap_or_else(|| "no price".to_string());
                let mut at: Vec<String> = Vec::new();
                for (_, p) in all {
                    if !at.contains(&said(p)) {
                        at.push(said(p));
                    }
                }
                let numbers: Vec<String> = all.iter().map(|(n, _)| n.to_string()).collect();
                let and = |words: &[String]| match words {
                    [one] => one.clone(),
                    [init @ .., last] => format!("{} and {last}", init.join(", ")),
                    [] => String::new(),
                };
                let many = match at.len() {
                    2 => "two".to_string(),
                    3 => "three".to_string(),
                    n => n.to_string(),
                };
                skip(format!("{name}: rows {} of this list give it {many} prices, {}; {} was used", and(&numbers), and(&at), if all.len() == 2 { "neither" } else { "none" }));
                continue;
            }
            if !priced.iter().any(|(p, w, _, _)| *p == path && *w == whose) {
                priced.push((path.clone(), whose.clone(), number, price));
            }
            let new = Val { value: price, unit: supply.price.unit.clone(), status, source: source.clone() };
            // A price of $0.00 is taken, and named (call 206 point 13).
            if price == Some(0.0) {
                let note = format!("{name}{}: priced at $0.00, as the list says: nothing is charged for it, and the estimate marks each line made of it", whose.as_ref().map(|s| format!(" from {s}")).unwrap_or_default());
                if !out.notes.contains(&note) {
                    out.notes.push(note);
                }
            }
            let was = match &whose {
                None => Some(supply.price.clone()),
                Some(s) => supply.quotes.get(s).cloned(),
            };
            let before = supply.clone();
            // A price far from the one it replaces is held, not set (contract 410Y4 point 1), unless the estimator said to take
            // it (`take_far`); taken, it is said (call 410 point 4). It is compared with the supplier's own earlier quote, else
            // the job's price; where neither is there, the middle of the other yards' quotes (point 2). A row's total typed
            // as its price (within $1.00 of its quantity times that price, and not within $1.00 of that price) is said as
            // that; a price twice it or more, or half of it or less, as that (contract 410Y2 points 1 and 2).
            // Where either goes by size, over the sizes both have (call 533); and a quote that is held is nothing to compare with.
            let parts: Parts = match (carried, supply.is_by_size()) {
                (Some(c), _) => c.parts.clone(),
                (None, true) => {
                    if asked_of_job.is_empty() {
                        asked_of_job = by_size::asked(job);
                    }
                    parts_of(job, &asked_of_job, &path)
                }
                (None, false) => Parts::new(),
            };
            let of = |who: Option<&String>| -> Option<f64> {
                let who = who.map(String::as_str);
                match who {
                    None => one_price(supply.sizes(None), supply.price.value, carried, price, &parts),
                    Some(s) => one_price(supply.sizes(Some(s)), supply.quotes.get(s).and_then(|v| v.value), carried, price, &parts),
                }
            };
            let stands = whose.as_ref().filter(|s| !supply.held.contains_key(*s)).and_then(|s| of(Some(s)));
            let replaced = stands.or_else(|| of(None));
            let compared: Option<(f64, String)> = match replaced {
                Some(r) if stands.is_some() => Some((r, "its earlier".to_string())),
                Some(r) => Some((r, crate::components::HELD_JOBS.to_string())),
                None => {
                    let theirs: Vec<f64> = supply.quotes.keys().filter(|k| Some(*k) != whose.as_ref() && !supply.held.contains_key(*k)).filter_map(|k| of(Some(k))).collect();
                    middle(theirs).map(|m| (m, crate::components::HELD_YARDS.to_string()))
                }
            };
            // A quote the job's own list says is held comes back held, and is no news.
            let was_held = whose.as_ref().and_then(|_| [crate::components::HELD_JOBS, crate::components::HELD_YARDS].into_iter().find(|a| cols.cell(row, "held") == format!("held against {a}")));
            let far_by = match (compared.as_ref(), price) {
                _ if was_held.is_some() => None,
                (Some((c, _)), Some(x)) if !by_hand => far_from(x, *c),
                _ => None,
            };
            // The quantity the yard changed: the job's stands (call 417); of a material of more than one size, each row's against
            // its own size's (contract 469Y2).
            let mut quantity_changed: Vec<String> = by_size.changed.get(&i).cloned().unwrap_or_default();
            if let (Some(at), Some((ours, our_unit)), false) = (quantity_at, job_quantity.get(&(check::plain_name(name), list_unit(&unit).to_lowercase())), by_size.changed.contains_key(&i)) {
                let theirs = row.get(at).map(|c| c.trim()).unwrap_or("");
                if let (Ok(a), Ok(b)) = (list_figure(theirs), list_figure(ours)) {
                    if !crate::export::by_size::as_sent(a, b) {
                        quantity_changed.push(quantity_said(&known, theirs, cols.cell(row, "unit"), ours, our_unit));
                    }
                }
            }
            if let (Some(far), Some((c, label)), Some(x), false) = (far_by, compared.as_ref(), price, take_far) {
                let q = match by_size.changed.contains_key(&i) {
                    _ if carried.is_some() || by_size.quantities_differ.contains(&i) => None,
                    true => sized_row(row),
                    false => quantity_for(job, &mut yard_quantity, name, &unit).or_else(|| sized_row(row)),
                };
                let whom = whose.as_ref().map(|s| format!("{known} from {s}")).unwrap_or_else(|| known.clone());
                out.held.push(with(held_said(&whom, x, *c, &by, label, far, q.as_ref()), &converted));
                out.notes.extend(quantity_changed);
                // It is still that yard's quote (call 533): kept under its name and marked held, and the job's price is as it was.
                // One far from the yard's own earlier quote leaves that quote standing.
                if let (Some(s), None) = (&whose, stands) {
                    put_price(&mut supply, Some(s), &new, carried);
                    supply.held.insert(s.clone(), label.clone());
                    if !suppliers.contains(s) {
                        suppliers.push(s.clone());
                    }
                    if supply != before && check::supply(&path, Kind::Material, &supply).is_ok() {
                        job.put(&path, supply)?;
                    }
                }
                continue;
            }
            let far = match (replaced, price) {
                (Some(old), Some(x)) if old > 0.0 && x > 0.0 => {
                    let quantity = quantity_at.and_then(|at| row.get(at)).and_then(|c| list_figure(c).ok()).filter(|q| (q - 1.0).abs() > 1e-9 && same_unit(&row_unit, &by) && !by_size.quantities_differ.contains(&i));
                    let bare = |x: f64| dollars(x, &by).trim_end_matches(&format!("/{by}")).to_string();
                    match quantity {
                        Some(q) if (x - q * old).abs() <= 1.0 + 1e-9 && (x - old).abs() > 1.0 + 1e-9 => {
                            // To the cent it "is" the total; within the dollar it "is about" it (the lead's words: 389 x $6.85 is $2,664.65, not $2,664.00).
                            let about = if (x - (q * old * 100.0).round() / 100.0).abs() < 0.005 { "" } else { "about " };
                            Some(format!("{known}: {} is {about}{q} times {}: it reads like the row's total; a unit price was wanted", dollars(x, &by), bare(old)))
                        }
                        _ => far_by.map(|f| far_note(&known, x, old, &by, f)),
                    }
                }
                // Taken where only the yards' quotes were there to compare it with, as the estimator said (point 2).
                _ => match (far_by, compared.as_ref(), price) {
                    (Some(f), Some((c, label)), Some(x)) => Some(format!("{}; check the unit", held_said(&known, x, *c, &by, label, f, None))),
                    _ => None,
                },
            };
            // What it was, where that went by size.
            let was_sizes = before.sizes(whose.as_deref()).map(|m| crate::view::so_many(m.len(), "price") + " by size");
            let said = |v: &Val<f64>| match &was_sizes {
                Some(sizes) if Some(v) == was.as_ref() => sizes.clone(),
                _ => v.value.map(|x| dollars(x, &by)).unwrap_or_else(|| "no price".to_string()),
            };
            let mut what = match (&whose, &was) {
                (None, Some(old)) if old.value.is_none() => format!("{known}: {}", said(&new)),
                (None, Some(old)) => format!("{known}: {} becomes {}", said(old), said(&new)),
                (Some(s), Some(old)) => format!("{known} from {s}: {} becomes {}", said(old), said(&new)),
                (Some(s), None) => format!("{known} from {s}: {}, a new quote", said(&new)),
                (None, None) => format!("{known}: {}", said(&new)),
            };
            if was.as_ref().is_some_and(|old| old.value == new.value && old != &new) && was_sizes.is_none() {
                let from = whose.as_ref().map(|s| format!(" from {s}")).unwrap_or_default();
                // Where how sure is as it was, only where it came from changed, and that alone is said (call 390, Y5).
                what = if was.as_ref().is_some_and(|old| old.status == new.status) { format!("{known}{from}: {} still, where from now {source}", said(&new)) } else { format!("{known}{from}: {} still, now {} ({})", said(&new), status_said(status), source) };
            }
            // Held before and taken now: it is a quote like another.
            let taken_now = whose.as_ref().is_some_and(|s| supply.held.remove(s).is_some()) && was_held.is_none();
            if let (Some(s), Some(against)) = (&whose, was_held) {
                supply.held.insert(s.clone(), against.to_string());
            }
            let (kept, without) = put_price(&mut supply, whose.as_ref(), &new, carried);
            what = match carried {
                Some(c) => {
                    let mut said = format!("{known}{}: {} by size: {}", whose.as_ref().map(|s| format!(" from {s}")).unwrap_or_default(), crate::view::so_many(c.sizes.len(), "price"), crate::pricelist::sizes_said(&c.sizes));
                    said.extend(c.said.iter().map(|x| format!("; {x}")));
                    if !kept.is_empty() {
                        said.push_str(&format!("; {} as before", kept.join(", ")));
                    }
                    if !without.is_empty() {
                        said.push_str(&format!("; no price for {}", crate::view::listed(&without)));
                    }
                    said
                }
                None => with(what, &converted),
            };
            if taken_now {
                what.push_str("; it was held, and is taken");
            }
            // A price of the named supplier's that the job held, changed by this list (call 390, Y2).
            let figures = |s: &Supply, who: &str| (s.quotes.get(who).and_then(|v| v.value), s.sizes(Some(who)).map(|m| m.iter().map(|(k, v)| (k.clone(), v.value)).collect::<Vec<_>>()));
            let quote_changed = whose.is_some() && whose.as_deref() == supplier && supplier.is_some_and(|s| before.quoted(s) && figures(&before, s) != figures(&supply, s));
            let mut changed = supply != before;
            match &whose {
                None => {}
                Some(s) => {
                    // Call 108: a supplier's price is the job's too where the job has
                    // none: an estimator who brings in one supplier's list is pricing
                    // the job with it (J25A-12: a list named as Supplier A's priced
                    // nothing, since only a list with no supplier's name set the price
                    // a line is priced by). A price the job has is not written over;
                    // the quote stands beside it. One whose lines are priced each on its own has a price (call 542).
                    if new.value.is_some() && !quoted::quotes_alone(&supply) && !no_price.contains(&check::plain_name(name)) && (new_quotes.contains(&i) || !says_none.contains(&check::plain_name(name))) {
                        let from = |v: &Val<f64>| Val { source: format!("{s}'s price list: {}", v.source), ..v.clone() };
                        if supply.price.value.is_none() {
                            let theirs = carried.map(|c| Carried { sizes: c.sizes.iter().map(|(k, v)| (k.clone(), from(v))).collect(), ..c.clone() });
                            put_price(&mut supply, None, &from(&new), theirs.as_ref());
                            what.push_str(&format!("; the job had no price for it and takes {s}'s"));
                            changed = true;
                        } else if let (Some(c), Some(ours)) = (carried, supply.sizes(None)) {
                            // By size, a size the job has no price for takes the yard's, as a material with none does.
                            let more: Vec<(String, Val<f64>)> = c.sizes.iter().filter(|(k, _)| crate::pricelist::at_size(ours, k).is_none()).map(|(k, v)| (k.clone(), from(v))).collect();
                            if !more.is_empty() {
                                what.push_str(&format!("; the job had no price for {} and takes {s}'s", crate::view::listed(&more.iter().map(|m| crate::pricelist::size_said(&m.0).to_string()).collect::<Vec<_>>())));
                                supply.price_by_size.extend(more);
                                by_size_words(&mut supply);
                                changed = true;
                            }
                        }
                    }
                    if !suppliers.contains(s) {
                        suppliers.push(s.clone());
                    }
                }
            }
            // How it is ordered, where the row says: on the job's own row only.
            let order = cols.cell(row, "order");
            if !order.is_empty() && whose.is_some() {
                out.notes.push(format!("row {number}: {name}: how it is ordered ({order}) was not read: that is the job's to say of the material, not one supplier's row's"));
            }
            if !order.is_empty() && whose.is_none() {
                let (figure, per) = match order.split_once(' ') {
                    Some(parts) => parts,
                    None => {
                        skip(format!("{name}: it is ordered at {order:?}, which is not a figure and what per what (1.1 lb/SF)"));
                        continue;
                    }
                };
                let (order_status, order_source) = match (status_read(cols.cell(row, "order status")), cols.cell(row, "order source")) {
                    (Some(s), src) if !src.is_empty() => (s, src.to_string()),
                    _ if !own_words => (status, source.clone()),
                    _ => {
                        skip(format!("{name}: how it is ordered does not say how sure it is and where it came from"));
                        continue;
                    }
                };
                let value = if figure == "unknown" {
                    None
                } else {
                    match units::parse_number(figure) {
                        Ok(x) => Some(x),
                        Err(why) => {
                            skip(format!("{name}: it is ordered at {order:?}: {why}"));
                            continue;
                        }
                    }
                };
                // Whole ones where the list says so; where it does not say, by the rule a
                // typed factor goes by: a package is bought whole (so many SF to the
                // sheet), a weight is not (so many lb to the SF). Call 84.
                // "SF/sht" on a material bought by the sheet is "SF/sheet" (contract 461S), in the word the job buys it by.
                let per = per.trim().split('/').map(|u| if units::same_unit_word(u, &by) { by.clone() } else { units::unit_meant(u) }).collect::<Vec<_>>().join("/");
                let whole = match cols.cell(row, "whole").trim().to_lowercase().as_str() {
                    "yes" | "y" | "true" | "whole" => true,
                    "no" | "n" | "false" | "exact" => false,
                    _ => per.trim().split_once('/').is_some_and(|(_, bottom)| bottom.trim().eq_ignore_ascii_case(by.trim())),
                };
                let new = Order { unit: by.clone(), factor: Val { value, unit: per.clone(), status: order_status, source: order_source }, round_up: whole };
                if supply.order.as_ref() != Some(&new) {
                    changed = true;
                    what.push_str(&format!("; ordered at {order}{}", if whole { ", whole ones only" } else { ", to the exact amount" }));
                }
                supply.order = Some(new);
            }
            if !changed {
                out.same += 1;
                out.notes.extend(quantity_changed);
                continue;
            }
            if let Err(why) = check::supply(&path, Kind::Material, &supply) {
                skip(format!("{name}: {why}"));
                continue;
            }
            job.put(&path, supply)?;
            out.done.push(what);
            taken += 1;
            if compared.is_none() && price.is_some() {
                had_none.push(whose.as_ref().filter(|_| supplier.is_none()).map_or(name.to_string(), |s| format!("{name} from {s}")));
            }
            out.notes.extend(quantity_changed.into_iter().map(|q| q + PRICE_TAKEN));
            if let Some(far) = far {
                if !said_of.contains(&path) {
                    said_of.push(path.clone());
                    out.notes.push(far);
                }
            }
            if quote_changed {
                changed_quotes += 1;
            }
            if retyped {
                typed_over += 1;
            }
        }
        came_to.extend(at_row.and_then(|(i, then)| fate(then, [out.not_used.len(), out.held.len(), taken, out.same, ours + not_quoted + under_other]).map(|f| (i, f))));
        // A material's rows read together come to one thing, and are each a row; one read apart and not said yet was refused.
        for (first, all) in &by_size.rows {
            if let Some(f) = came_to.iter().find(|c| c.0 == *first).map(|c| c.1) {
                came_to.extend(all.iter().filter(|i| *i != first).map(|i| (*i, f)));
            }
        }
        came_to.extend(by_size.ours.iter().map(|i| (*i, Fate::NoPrice)));
        for i in cols.row + 1..rows.len() {
            if read_apart(i) && !came_to.iter().any(|c| c.0 == i) {
                came_to.push((i, Fate::NotUsed));
            }
        }
        came_to.sort_by_key(|c| c.0);
        let rows_that = |f: Fate| -> Vec<String> { came_to.iter().filter(|c| c.1 == f).map(|c| row_called(c.0)).collect() };
        out.same_named = rows_that(Fate::Same);
        out.same = out.same_named.len();
        let read: Vec<usize> = came_to.iter().filter(|c| matches!(c.1, Fate::Set | Fate::Same | Fate::Held)).map(|c| c.0).collect();
        let own_kept = how.as_ref().map_or(0, |how| read.iter().filter(|i| !old_words.contains(i) && own_word(&cols, &rows[**i], how).2).count());
        let old_words = read.iter().filter(|i| old_words.contains(i)).count();
        if own_kept > 0 {
            out.notes.push(if own_kept == 1 { "1 row keeps its own how sure and where from".to_string() } else { format!("{own_kept} rows keep their own how sure and where from") });
        }
        if let (Some(how), 1..) = (how.as_ref(), old_words) {
            let rows = if old_words == 1 { "1 row has a new price beside our old words: it is".to_string() } else { format!("{old_words} rows have a new price beside our old words: they are") };
            out.notes.push(format!("{rows} {}, {}", status_said(how.status), how.source));
        }
        if changed_quotes >= 2 {
            out.notes.push(format!("{changed_quotes} of {}'s {held_before} prices changed", supplier.unwrap_or_default()));
        }
        if typed_over > 0 {
            let s = supplier.unwrap_or_default();
            let words = if how.is_none() { format!(", Assumed, where from \"{s}, typed on our price list\"") } else { String::new() };
            out.notes.push(if typed_over == 1 { format!("1 row typed over on our price list is taken as {s}'s quote{words}") } else { format!("{typed_over} rows typed over on our price list are taken as {s}'s quotes{words}") });
        }
        if ours > 0 {
            let s = supplier.unwrap_or_default();
            out.notes.push(if ours == 1 { format!("1 row is the job's own price, unchanged: not taken as {s}'s") } else { format!("{ours} rows are the job's own prices, unchanged: not taken as {s}'s") });
        }
        if under_other > 0 {
            let (read, other) = (rows[cols.row][cols.at["price"]].trim(), rows[cols.row][other_price.expect("counted only with one")].trim());
            out.notes.push(format!("{} {} a figure under {other:?} and none under {read:?}: not read; a unit price was wanted", crate::view::so_many(under_other, "row"), if under_other == 1 { "has" } else { "have" }));
        }
        if !had_none.is_empty() && !by_hand {
            let named = first_ten(&had_none);
            out.notes.push(if had_none.len() == 1 { format!("1 price had none before it: nothing to check it against: {named}") } else { format!("{} prices had none before them: nothing to check them against: {named}", had_none.len()) });
        }
        if not_quoted > 0 {
            let them = if not_quoted == 1 { "it" } else { "them" };
            let names: Vec<String> = no_price_rows.iter().map(|i| row_called(*i)).collect();
            out.notes.push(match supplier {
                Some(s) => format!("{} {s} did not quote: nothing is set for {them}: {}", crate::view::so_many(not_quoted, "row"), first_ten(&names)),
                None => format!("{} {} no price: nothing is set for {them}: {}", crate::view::so_many(not_quoted, "row"), if not_quoted == 1 { "has" } else { "have" }, first_ten(&names)),
            });
            if let (Some(s), earlier_stands @ 1..) = (supplier, earlier_stands.len()) {
                out.notes.push(if earlier_stands == 1 { format!("1 of them has {s}'s earlier price; it stands") } else { format!("{earlier_stands} materials among them have {s}'s earlier price; it stands") });
            }
        }
        // A list prices the job's materials. A cost line that is only named as one of
        // them, and is not made of it, does not take its price: an estimator who
        // brings in a supplier's list expects the lines of the same name priced, and
        // is told which are not and what makes them so (J22A-15: "16 set", on what was
        // not said, and every line still read "no price").
        // Call 104: such a line, where it has no price and is priced by the unit the
        // material is, takes the material's own price (not one supplier's quote), with
        // the list's status and source. One that has a price keeps it, and is named
        // with both figures: a price a person typed is not written over by a file.
        let mut took: Vec<String> = Vec::new();
        let mut kept: Vec<String> = Vec::new();
        let mut other_unit: Vec<String> = Vec::new();
        let mut took_none: Vec<String> = Vec::new();
        // Only what this list names: the job's price for it as it now stands (what a
        // line with no price takes), and what this list says (what a line that has a
        // price is set against). A list brought in said nothing of, and did nothing
        // to, the lines named as some other list's items.
        // Where the job's price for it goes by size, what the line comes to at its own sizes (call 533); a line of more than one
        // size has no one price to hold.
        let line_parts = by_size::line_parts(job);
        let prices: std::collections::HashMap<String, (Supply, Option<f64>)> = by_plain
            .iter()
            .filter_map(|(plain, path)| {
                let listed = priced.iter().find(|(p, _, _, _)| p == path)?.3;
                job.find(path).and_then(|e| job.world.get::<Supply>(e)).map(|s| (plain.clone(), (s.clone(), listed)))
            })
            .collect();
        // A line whose assembly's line is made of a material it is named as left that material (a price or an "ordered
        // at" typed on it, call 385): it is told how it follows the price list again, not to type the price (call 386, M5).
        let mut left: Vec<String> = Vec::new();
        let made_in_assembly: std::collections::HashMap<String, Vec<(String, String)>> = {
            let mut q = job.world.query::<(&Node, &crate::components::Recipe)>();
            q.iter(&job.world).map(|(n, r)| (check::plain_name(&n.name), r.cost.lines.iter().filter_map(|l| l.made_of.as_deref().map(|m| (l.description.clone(), check::plain_name(m)))).collect())).collect()
        };
        for e in job.order.clone() {
            let Some(on) = job.world.get::<Node>(e).map(|n| if n.name.is_empty() { n.path.clone() } else { n.name.clone() }) else { continue };
            let path = job.world.get::<Node>(e).map(|n| n.path.clone()).unwrap_or_default();
            let its_assembly: Vec<(String, String)> = job.world.get::<crate::Condition>(e).and_then(|c| c.0.value.as_deref()).and_then(|a| made_in_assembly.get(&check::plain_name(a))).cloned().unwrap_or_default();
            let Some(mut cost) = job.world.get_mut::<crate::Cost>(e) else { continue };
            for l in cost.lines.iter_mut().filter(|l| !l.priced_by_material()) {
                let Some((supply, listed)) = prices.get(&check::plain_name(&l.description)) else { continue };
                let goes_by_size = supply.is_by_size();
                let price = &if goes_by_size { crate::pricelist::at_sizes(supply, line_parts.0.get(&(path.clone(), l.description.clone())).map(Vec::as_slice).unwrap_or_default()).price } else { supply.price.clone() };
                if goes_by_size && l.unit_cost.value.is_none() && (price.value.is_none() || crate::pricelist::average_said(price).is_some()) {
                    took_none.push(format!("{:?} on {on}", l.description));
                    continue;
                }
                let listed = &if goes_by_size { None } else { *listed };
                let Some(at) = price.value else { continue };
                let by = price.unit.trim_start_matches("$/");
                let said = format!("{:?} on {on}", l.description);
                if !l.unit_cost.unit.is_empty() && !units::same_unit_word(l.unit_cost.unit.trim_start_matches("$/"), by) {
                    other_unit.push(format!("{said} (priced by the {}, the list's by the {by})", l.unit_cost.unit.trim_start_matches("$/")));
                    continue;
                }
                let lists = listed.unwrap_or(at);
                match l.unit_cost.value {
                    None => {
                        l.unit_cost = Val { value: Some(at), unit: price.unit.clone(), status: price.status, source: price.source.clone() };
                        // The job's price for it is the list's, unless the job had one
                        // already: then the line takes the job's, and both are said.
                        took.push(if (lists - at).abs() > 1.0e-9 { format!("{said}: priced at {}, the job's price (this list says {})", dollars(at, by), dollars(lists, by)) } else { format!("{said}: priced at {}, the list's", dollars(at, by)) });
                    }
                    Some(has) if (has - lists).abs() > 1.0e-9 => {
                        let plain = check::plain_name(&l.description);
                        match its_assembly.iter().find(|(d, m)| *d == l.description && *m == plain) {
                            Some(_) => left.push(format!("{said} keeps its own {} (the list says {}); to follow the price list again: set <job> {path} made_of {:?} --line {:?}", dollars(has, by), dollars(lists, by), l.description, l.description)),
                            None => kept.push(format!("{said} keeps {} (the list says {})", dollars(has, by), dollars(lists, by))),
                        }
                    }
                    Some(_) => {}
                }
            }
        }
        // An item placed with no line that buys it has one now, at the item's price (contract 543P point 7).
        let mut items: Vec<String> = Vec::new();
        for (path, ..) in &priced {
            if !items.contains(path) && job.find(path).is_some_and(|e| job.world.get::<crate::Item>(e).is_some()) {
                items.push(path.clone());
            }
        }
        for path in items {
            let put = crate::editing::buy_each_placed(job, &path)?;
            if let Some(name) = job.find(&path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).filter(|_| !put.is_empty()) {
                out.notes.push(format!("{name}: {}", crate::editing::bought_said(&put)));
            }
        }
        // What the list names that prices nothing: an item no cost line is named as and
        // nothing is made of. An estimator needs it said: a name spelled another way
        // on the list looks like any other row "added" (J25A-12: a renamed batt
        // insulation was added and not said to match nothing).
        let idle: Vec<String> = {
            let mut named: std::collections::HashSet<String> = std::collections::HashSet::new();
            let mut q = job.world.query::<&crate::Cost>();
            for cost in q.iter(&job.world) {
                named.extend(cost.lines.iter().map(|l| check::plain_name(&l.description)));
            }
            let mut q = job.world.query::<&crate::MadeOf>();
            let mut made: std::collections::HashSet<String> = q.iter(&job.world).filter_map(|m| m.0.value.as_deref().map(check::plain_name)).collect();
            // What a line says it is made of (call 384).
            let mut q = job.world.query::<&crate::Cost>();
            made.extend(q.iter(&job.world).flat_map(|c| c.lines.iter().filter_map(|l| l.made_of.as_deref().map(check::plain_name))));
            // What things set down from an item are priced from, by its line made of the item (call 196).
            let mut things = job.world.query::<(&crate::Placed, &crate::Cost)>();
            let made_of_item: Vec<String> = things.iter(&job.world).filter(|(_, c)| c.lines.iter().any(|l| l.of_material)).filter_map(|(p, _)| p.item.clone()).collect();
            for item in made_of_item {
                if let Some(name) = job.find(&item).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()) {
                    made.insert(check::plain_name(&crate::editing::item_material_name(&name)));
                }
            }
            let mut idle: Vec<(usize, String)> = by_plain
                .iter()
                .filter(|(plain, _)| !named.contains(*plain) && !made.contains(*plain))
                .filter_map(|(_, path)| {
                    let row = priced.iter().find(|(p, _, _, _)| p == path)?.2;
                    job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| (row, n.name.clone()))
                })
                .collect();
            idle.sort();
            idle.into_iter().map(|(_, name)| name).collect()
        };
        // The lines priced are said first: they are what the list did to the estimate
        // (J25A-12: they were last, behind "and 16 more").
        out.counts = Some(super::RowCounts { one: "row", many: "rows", done: "set", taken: rows_that(Fate::Set).len(), held: rows_that(Fate::Held).len(), no_price: rows_that(Fate::NoPrice).len(), new: new_here, named: took.len() });
        out.done.splice(0..0, took);
        let shown = |all: &[String]| if all.len() > 4 { format!("{}, and {} more", all[..4].join("; "), all.len() - 4) } else { all.join("; ") };
        if !left.is_empty() {
            out.notes.push(shown(&left));
        }
        if !kept.is_empty() {
            out.notes.push(format!("{} named as an item on the list had a price and {}: {}. To take the list's, type it on the line", crate::view::so_many(kept.len(), "cost line"), if kept.len() == 1 { "keeps it" } else { "keep it" }, shown(&kept)));
        }
        if !idle.is_empty() {
            out.notes.push(format!(
                "{} of this list's items {} nothing on the job yet (no cost line is named as {}, and nothing is made of {}): {}",
                idle.len(),
                if idle.len() == 1 { "prices" } else { "price" },
                if idle.len() == 1 { "it" } else { "one" },
                if idle.len() == 1 { "it" } else { "one" },
                shown(&idle)
            ));
        }
        if !took_none.is_empty() {
            out.notes.push(format!("{} named as an item priced by size {} no one price for its sizes, and is not priced: {}", crate::view::so_many(took_none.len(), "cost line"), if took_none.len() == 1 { "has" } else { "have" }, shown(&took_none)));
        }
        if !other_unit.is_empty() {
            out.notes.push(format!("{} named as an item on the list {} priced by another unit and {} not touched: {}", crate::view::so_many(other_unit.len(), "cost line"), if other_unit.len() == 1 { "is" } else { "are" }, if other_unit.len() == 1 { "was" } else { "were" }, shown(&other_unit)));
        }
        Ok(out)
    })
}

/// The Prices tab of the job's own database come back (call 461 point 3). It is `prices_in_taking`, with each row first
/// read for what a person changed on it:
///
/// * a price typed over, with the old "where from" left beside it, is the estimator's own: from the workbook, and never a
///   supplier's list that says another figure. It is as sure as the row says, and Assumed where the row does not say, or
///   still says Unknown;
/// * a supplier's own row stays the supplier's;
/// * a price left empty refuses that row and no other. No price is written Unknown.
///
/// `had` is the materials the job had a price row for before any tab of the workbook was brought in, by plain name.
/// Gives what was brought, and the rows refused alone (which are in its `not_used` too).
pub(crate) fn prices_in_database(job: &mut Job, rows: &[Vec<String>], numbers: Option<&[usize]>, had: &std::collections::HashSet<String>) -> Result<(Brought, Vec<usize>), String> {
    use super::changed::{from_the_workbook, WORKBOOK};
    let cols = columns(rows, &PRICE_COLUMNS, &PRICE_NEEDED).filter(|c| c.has("status") && c.has("source"));
    let Some(cols) = cols else { return prices_in_taking(job, rows, numbers, &[], None, true, None, true).map(|b| (b, Vec::new())) };
    let supplies: std::collections::HashMap<String, Supply> = {
        let mut q = job.world.query::<(&Node, &Supply)>();
        q.iter(&job.world).map(|(n, s)| (check::plain_name(&n.name), s.clone())).collect()
    };
    let quote = |s: &Supply, who: &str| s.quotes.iter().find(|(k, _)| check::same_name(k, who)).map(|(_, v)| v.clone());
    // What each supplier's row of the tab itself says, for a price that says it is that supplier's.
    let theirs: std::collections::HashMap<(String, String), f64> = rows.iter().skip(cols.row + 1).filter(|r| !cols.cell(r, "supplier").is_empty()).filter_map(|r| price_cell(cols.cell(r, "price")).ok().map(|(x, _)| ((check::plain_name(cols.cell(r, "material")), check::plain_name(cols.cell(r, "supplier"))), x))).collect();
    let (mut kept_rows, mut kept_numbers): (Vec<Vec<String>>, Vec<usize>) = (Vec::new(), Vec::new());
    let mut refused: Vec<(usize, String)> = Vec::new();
    // Materials whose own row says no price, and those a supplier quotes now and did not before.
    let (mut no_price, mut quoted): (std::collections::HashSet<String>, Vec<String>) = Default::default();
    let (mut notes, mut stays): (Vec<String>, usize) = (Vec::new(), 0);
    for (i, row) in rows.iter().enumerate() {
        let number = row_number(numbers, i);
        let mut row = row.clone();
        let (name, who) = (cols.cell(&row, "material").to_string(), cols.cell(&row, "supplier").to_string());
        if i <= cols.row || name.is_empty() {
            kept_rows.push(row);
            kept_numbers.push(number);
            continue;
        }
        let set = |row: &mut Vec<String>, what: &str, to: &str| {
            if let Some(&at) = cols.at.get(what) {
                if row.len() <= at {
                    row.resize(at + 1, String::new());
                }
                row[at] = to.to_string();
            }
        };
        let plain = check::plain_name(&name);
        let supply = supplies.get(&plain);
        let mut says_unknown = status_read(cols.cell(&row, "status")) == Some(Status::Unknown);
        if cols.cell(&row, "price").eq_ignore_ascii_case("unknown") {
            set(&mut row, "price", "");
            set(&mut row, "status", status_said(Status::Unknown));
            says_unknown = true;
        }
        let typed = cols.cell(&row, "price").to_string();
        if who.is_empty() && typed.is_empty() {
            no_price.insert(plain.clone());
        }
        if typed.is_empty() && !says_unknown {
            let whom = if who.is_empty() { name.clone() } else { format!("{name} from {who}") };
            refused.push((number, format!("{whom}: its price is empty; for no price, write Unknown")));
            continue;
        }
        let figure = if typed.is_empty() { Some(None) } else { price_cell(&typed).ok().map(|(x, _)| Some(x)) };
        // (A price that is not a figure is refused by the list's own reader, with the whole.)
        if let Some(figure) = figure {
            let first_price = figure.is_some() && says_unknown;
            if figure.is_some() && (says_unknown || cols.cell(&row, "status").is_empty()) {
                set(&mut row, "status", status_said(Status::Assumed));
            }
            let source = cols.cell(&row, "source").to_string();
            // A row by size is set against that size's own price (call 533).
            let size = Some(cols.cell(&row, "size priced").to_string()).filter(|s| !s.is_empty()).map(|s| if s == crate::pricelist::NO_SIZE { String::new() } else { s });
            let was = supply.and_then(|s| match &size {
                Some(size) => {
                    let party = s.quotes.keys().find(|k| check::same_name(k, &who));
                    if who.is_empty() { s.sizes(None) } else { party.and_then(|p| s.sizes(Some(p))) }.and_then(|m| at_size(m, size)).cloned()
                }
                None if who.is_empty() => Some(s.price.clone()),
                None => quote(s, &who),
            });
            let same = |a: Option<f64>, b: Option<f64>| match (a, b) {
                (Some(a), Some(b)) => (a - b).abs() < 1e-9,
                (a, b) => a == b,
            };
            // "Supplier A's price list: ...", where Supplier A says another figure.
            let list_says = |source: &str| -> Option<(String, f64)> {
                let (s, _) = source.split_once("'s price list: ")?;
                let says = supply.and_then(|x| quote(x, s)).and_then(|v| v.value).or_else(|| theirs.get(&(plain.clone(), check::plain_name(s))).copied())?;
                figure.filter(|x| (says - x).abs() > 1e-9).map(|_| (s.to_string(), says))
            };
            let known = had.contains(&plain);
            let from = match &was {
                Some(w) if same(w.value, figure) => {
                    // The same workbook, or one written before, come in again: the price is still the one typed there.
                    if from_the_workbook(&w.source) && source != w.source && !(first_price || source.is_empty()) {
                        stays += 1;
                    }
                    if source.is_empty() || from_the_workbook(&w.source) { w.source.clone() } else { source.clone() }
                }
                Some(w) if source.is_empty() || source == w.source || first_price || (known && list_says(&source).is_some()) => WORKBOOK.to_string(),
                None if source.is_empty() || first_price => WORKBOOK.to_string(),
                _ => source.clone(),
            };
            if !known && from == source {
                if let (Some((s, says)), Some(x)) = (list_says(&source), figure) {
                    let by = unit_as_written(cols.cell(&row, "unit"));
                    notes.push(format!("{name}: {} where from {s}'s price list, and {s}'s row says {}", dollars(x, &by), dollars(says, &by)));
                }
            }
            set(&mut row, "source", &from);
            // A quote new to a material the job had with no price prices it, as a supplier's list does (call 108).
            if !who.is_empty() && known && figure.is_some() && supply.is_some_and(|s| s.price.value.is_none()) && !was.as_ref().is_some_and(|w| same(w.value, figure)) {
                quoted.push(plain.clone());
            }
        }
        if who.is_empty() {
            let order = cols.cell(&row, "order").to_string();
            let has = supply.and_then(|s| s.order.as_ref());
            if order.is_empty() {
                if let (Some(o), true) = (has, cols.has("order")) {
                    notes.push(format!("{name}: its \"ordered at\" is empty; the job's stands, {} {}", o.factor.value.map(exact).unwrap_or_else(|| "unknown".to_string()), o.factor.unit));
                }
            } else if let Some((figure, per)) = order.split_once(' ') {
                let unknown = figure.eq_ignore_ascii_case("unknown");
                if unknown {
                    set(&mut row, "order", &format!("unknown {per}"));
                    set(&mut row, "order status", status_said(Status::Unknown));
                } else if matches!(status_read(cols.cell(&row, "order status")), Some(Status::Unknown)) || cols.cell(&row, "order status").is_empty() {
                    set(&mut row, "order status", status_said(Status::Assumed));
                }
                let figure = if unknown { None } else { units::parse_number(figure).ok() };
                let source = cols.cell(&row, "order source").to_string();
                let from = match has {
                    Some(o) if o.factor.value == figure && o.factor.unit == per.trim() => if source.is_empty() || from_the_workbook(&o.factor.source) { o.factor.source.clone() } else { source },
                    Some(o) if source.is_empty() || source == o.factor.source => WORKBOOK.to_string(),
                    None if source.is_empty() => WORKBOOK.to_string(),
                    _ => source,
                };
                set(&mut row, "order source", &from);
            }
        }
        kept_rows.push(row);
        kept_numbers.push(number);
    }
    no_price.retain(|p| !quoted.contains(p));
    let mut out = prices_in_read(job, &kept_rows, Some(&kept_numbers), None, true, None, false, &[], true, &no_price)?;
    out.rows += refused.len();
    if stays > 0 {
        notes.push(format!("{} typed in the database workbook before: where from stays the workbook", if stays == 1 { "1 price was".to_string() } else { format!("{stays} prices were") }));
    }
    out.notes.splice(0..0, notes);
    let alone = refused.iter().map(|(n, _)| *n).collect();
    out.not_used.extend(refused);
    out.not_used.sort_by_key(|(n, _)| *n);
    Ok((out, alone))
}

/// What is said of a row, and after it the price as the yard gave it where it was by another size (contract 461S point 2).
fn with(said: String, converted: &Option<String>) -> String {
    match converted {
        Some(c) => format!("{said}; {c}"),
        None => said,
    }
}

/// Which way a price lies far from the one it is compared with: twice it or more, or half of it or less (contract 410Y2
/// point 2; the two bounds unchanged by contract 410Y4).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Far {
    Up,
    Down,
}

pub(super) fn far_from(x: f64, c: f64) -> Option<Far> {
    if !(c > 0.0 && x > 0.0) {
        return None;
    }
    if x >= c * 2.0 - 1e-9 {
        Some(Far::Up)
    } else if x * 2.0 <= c + 1e-9 {
        Some(Far::Down)
    } else {
        None
    }
}

/// The note a far price taken carries (call 410 point 4, contract 410Y2 point 2): what it was, and which way.
pub(super) fn far_note(name: &str, x: f64, was: f64, by: &str, far: Far) -> String {
    let way = if far == Far::Up { "twice it or more" } else { "half of it or less" };
    format!("{name}: {} was {}: {way}; check the unit", dollars(x, by), dollars(was, by))
}

/// How many times: to the nearest whole number, or to one place under 10, as a figure is written (2.5, 9.9, 12).
fn times_said(r: f64) -> String {
    if r >= 9.95 {
        crate::view::figure(r.round(), 0)
    } else {
        crate::view::figure((r * 10.0).round() / 10.0, 1).trim_end_matches(".0").to_string()
    }
}

/// A part of a whole, as a builder reads it at a glance (the lead's ruling on contract 410Y4): `half of` for 2, `1/3 of`,
/// `1/8 of`, `1/12 of` where one over the part is a whole number (to one place under 10, to the whole above, as `times_said`
/// rounds); where it is not whole, the part as a percent rounded to the whole: `40% of`.
fn part_said(r: f64) -> String {
    let t = times_said(r);
    match t.replace(',', "").parse::<u64>() {
        Ok(2) => "half of".to_string(),
        Ok(_) => format!("1/{t} of"),
        Err(_) => format!("{}% of", (100.0 / r).round() as i64),
    }
}

/// "2.9 times the job's $14.00/sheet", "half of the yards' $80.00/sheet".
fn far_words(x: f64, c: f64, by: &str, label: &str, far: Far) -> String {
    let how = if far == Far::Up { format!("{} times", times_said(x / c)) } else { part_said(c / x) };
    format!("{how} {label} {}", dollars(c, by))
}

/// How far a price lies from another, as `held_said` says it; None where it is not far.
pub(crate) fn how_far(x: f64, c: f64, label: &str, by: &str) -> Option<String> {
    far_from(x, c).map(|far| far_words(x, c, by, label, far))
}

/// A held row, as it is said (contract 410Y4 point 1): `Stud, 2x6: $6,500.00/EA is 949 times the job's $6.85/EA`, or `1/12
/// of`, `40% of`; and where the price over the row's quantity on the job's yard's sheet is within a tenth of the price it is
/// compared with, `; it reads like the row's total (389 x $7.54)`.
pub(super) fn held_said(whom: &str, x: f64, c: f64, by: &str, label: &str, far: Far, quantity: Option<&(String, String)>) -> String {
    let mut said = format!("{whom}: {} is {}", dollars(x, by), far_words(x, c, by, label, far));
    if let Some((q, _)) = quantity {
        if let Ok(n) = list_figure(q) {
            // Within a tenth, to the cent: the yard's price for one is to the cent ($6.85 and a tenth is $7.535, written $7.54).
            let each = (x / n * 100.0).round() / 100.0;
            if n > 0.0 && (n - 1.0).abs() > 1e-9 && (each - c).abs() <= c * 0.1 + 0.01 + 1e-9 {
                said.push_str(&format!("; it reads like the row's total ({q} x {})", dollars(each, by).trim_end_matches(&format!("/{by}"))));
            }
        }
    }
    said
}

/// The quantity the job's yard's sheet writes for each material and unit, and that unit as it writes it: of a material of more
/// than one size, all of them, as a sheet written before contract 469Y has it on one row. A window or a door on a row for
/// each size has no one row to be set against, and is not in it (call 464 part D).
fn yard_quantities(asked: &[Asked]) -> std::collections::HashMap<(String, String), (String, String)> {
    let mut of: std::collections::HashMap<(String, String), Option<Asked>> = std::collections::HashMap::new();
    for a in asked.iter().cloned() {
        let key = (check::plain_name(&a.what), list_unit(&a.unit).to_lowercase());
        match of.get_mut(&key) {
            None => {
                of.insert(key, Some(a));
            }
            Some(Some(held)) if !a.opening && !held.opening => held.quantity += a.quantity,
            Some(held) => *held = None,
        }
    }
    of.into_iter().filter_map(|(k, a)| a.map(|a| (k, (a.as_written(), a.unit)))).collect()
}

/// What a list's rows are read with.
struct List<'a> {
    cols: &'a Columns,
    numbers: Option<&'a [usize]>,
    /// What was read in the yard's own words, by the row (`in_our_words`).
    theirs: &'a std::collections::HashMap<usize, InTheirWords>,
    head_unit: Option<&'a str>,
    supplier: Option<&'a str>,
}

/// The windows' and the doors' rows, read by size (`sizes::by_size`). One written before contract 469Y has its size in other
/// words (`3' 0" × 4' 0"`, with no type and no hand): it is read as each row the job now has of that size.
fn openings_by_size(job: &mut Job, rows: &[Vec<String>], list: &List, how: &Entered, take_far: bool, out: &mut Brought) -> super::sizes::Read {
    let List { cols, numbers, supplier, .. } = *list;
    let read = |job: &mut Job, rows: &[Vec<String>], numbers, out: &mut Brought| super::sizes::by_size(job, &super::sizes::Sheet { rows, cols, numbers, supplier, how, take_far }, out);
    let head = &rows[cols.row];
    let Some(note) = head.iter().position(|c| heading(c) == "note") else { return read(job, rows, numbers, out) };
    let quantity = head.iter().position(|c| heading(c) == "quantity");
    let of_old = |row: &[String]| row.get(note).and_then(|n| n.split(';').next()).map(str::trim).filter(|s| s.contains('×')).map(str::to_string);
    if !rows.iter().skip(cols.row + 1).any(|r| of_old(r).is_some()) {
        return read(job, rows, numbers, out);
    }
    let ours: Vec<Asked> = by_size::asked(job).into_iter().filter(|a| a.opening).collect();
    // The rows as they are read, each with its place in the list and its number there.
    let (mut as_now, mut place, mut number) = (Vec::new(), Vec::new(), Vec::new());
    // The old rows whose quantity is not the job's: the place, and what is said of it.
    let mut changed: Vec<(usize, String)> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut add = |r: Vec<String>| {
            as_now.push(r);
            place.push(i);
            number.push(row_number(numbers, i));
        };
        let old = of_old(row).filter(|_| i > cols.row);
        let name = check::plain_name(cols.cell(row, "material"));
        let its: Vec<&Asked> = old.iter().flat_map(|old| ours.iter().filter(|a| check::plain_name(&a.what) == name && by_size::plain_size(a.size.split(", ").next().unwrap_or_default()) == by_size::plain_size(&old.replace('×', "x")))).collect();
        // One row of that size and no more said of it is found as it is.
        let as_it_is = its.len() == 1 && !its[0].size.contains(", ");
        if its.is_empty() || as_it_is {
            add(row.clone());
            continue;
        }
        for a in &its {
            let mut r = row.clone();
            r[note] = a.size.clone();
            if let Some(q) = quantity.and_then(|q| r.get_mut(q)) {
                *q = a.as_written();
            }
            add(r);
        }
        let all: f64 = its.iter().map(|a| a.quantity).sum();
        if let Some(theirs) = quantity.and_then(|q| row.get(q)).filter(|q| list_figure(q).is_ok_and(|q| (q - all).abs() > 1e-9)) {
            changed.push((i, quantity_said(&format!("{}, {}", cols.cell(row, "material"), old.unwrap_or_default()), theirs.trim(), cols.cell(row, "unit"), &crate::view::num(all), &its[0].unit) + PRICE_TAKEN));
        }
    }
    let (held, not_used) = (out.held.len(), out.not_used.len());
    let mut done = read(job, &as_now, Some(&number), out);
    done.rows = done.rows.into_iter().map(|i| place[i]).collect();
    // A row in the old words is read as each of the job's rows of its size, and is one row: refused for any of them, or held.
    let mut came_to: Vec<(usize, Fate)> = Vec::new();
    for (i, f) in done.came_to.drain(..).map(|(i, f)| (place[i], f)) {
        let rank = |f: Fate| [Fate::Same, Fate::Set, Fate::Held, Fate::NotUsed].iter().position(|x| *x == f);
        match came_to.iter_mut().find(|c| c.0 == i) {
            Some(c) if rank(f) > rank(c.1) => c.1 = f,
            Some(_) => {}
            None => came_to.push((i, f)),
        }
    }
    done.came_to = came_to;
    // Said only of a row whose price was taken.
    if out.held.len() == held {
        out.notes.extend(changed.into_iter().filter(|(i, _)| done.rows.contains(i) && !out.not_used[not_used..].iter().any(|(n, _)| *n == row_number(numbers, *i))).map(|(_, said)| said));
    }
    done
}

/// The size a sheet written before contract 469Y gives a window or a door (`3' 0" × 4' 0"`), as the sheet writes it now.
fn old_size(size: &str) -> Option<String> {
    size.contains('×').then(|| by_size::plain_size(&size.replace('×', "x")))
}

/// The windows and doors, by plain name, whose prices by size on a named yard's sheet are kept as that yard's quote: every
/// line of them has a price, so none is set on a line, and a price on the sheet is not its lines'. The job holds one quote
/// a yard for a material, so its sizes come to one as the lumber's do.
fn openings_as_quotes(job: &mut Job, rows: &[Vec<String>], list: &List, by_plain: &std::collections::HashMap<String, String>) -> std::collections::HashSet<String> {
    let cols = list.cols;
    let mut quotes = std::collections::HashSet::new();
    let Some(note) = rows[cols.row].iter().position(|c| heading(c) == "note").filter(|_| list.supplier.is_some()) else { return quotes };
    let est = crate::view::estimate(job);
    // Each size of what is bought, with what its lines are priced at.
    let mut sizes: std::collections::HashMap<String, Vec<(String, Vec<Option<f64>>)>> = std::collections::HashMap::new();
    for r in crate::names_out::yard_rows_by_size(job, &est) {
        if let Some((size, _)) = r.size {
            sizes.entry(check::plain_name(&r.what)).or_default().push((size, r.lines.iter().map(|l| l.unit_cost.as_ref().and_then(|v| v.value)).collect()));
        }
    }
    sizes.retain(|name, its| by_plain.contains_key(name) && its.iter().all(|s| s.1.iter().all(Option::is_some)));
    for row in rows.iter().skip(cols.row + 1) {
        let name = check::plain_name(cols.cell(row, "material"));
        let (Some(its), Ok((x, _))) = (sizes.get(&name), price_cell(cols.cell(row, "price"))) else { continue };
        let on = row.get(note).and_then(|n| n.split(';').next()).unwrap_or_default();
        let is = |size: &str| old_size(on).map_or_else(|| by_size::plain_size(size) == by_size::plain_size(on), |old| by_size::plain_size(size.split(", ").next().unwrap_or_default()) == old);
        if its.iter().filter(|s| is(&s.0)).flat_map(|s| &s.1).flatten().any(|held| (held - x).abs() > 1e-9) {
            quotes.insert(name);
        }
    }
    quotes
}

/// A quantity the yard changed, as it is said (calls 417, 533): "Gypsum board: asked 27, quoted on 30 sheet: the quantity is the
/// job's", and where its price is set `PRICE_TAKEN` after it.
pub(super) fn quantity_said(called: &str, theirs: &str, their_unit: &str, ours: &str, our_unit: &str) -> String {
    let asked = if their_unit.is_empty() || units::same_unit_word(their_unit, our_unit) { ours.to_string() } else { format!("{ours} {our_unit}") };
    format!("{called}: asked {asked}, quoted on {theirs} {}: the quantity is the job's", if their_unit.is_empty() { our_unit } else { their_unit })
}
pub(super) const PRICE_TAKEN: &str = "; the price is taken";

/// What became of a row of a list: one thing of each (call 533).
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Fate {
    Set,
    Held,
    Same,
    NoPrice,
    NotUsed,
}

/// A row read in the yard's own words for a unit, or by its "Per": what is said of it, what goes after where its price is
/// from, and how sure the figure it was worked by is.
struct InTheirWords {
    said: String,
    source: String,
    status: Status,
}

/// How many a "Per" is of, where it is a count: C and hundred, M and thousand, or a figure.
fn per_count(per: &str) -> Option<f64> {
    match units::unit_word(per) {
        Some("C") => Some(100.0),
        Some("M") => Some(1000.0),
        Some(_) => None,
        None => per.replace(',', "").parse::<f64>().ok().filter(|x| *x > 0.0 && x.is_finite()),
    }
}

/// The price of one of what a thing is bought by, from a price for what a "Per" says (call 533): $6,900.00 per M of studs is
/// $6.90; $440.00 per MSF of sheets ordered at 32 SF/sheet is $14.08; $800.00 per MBF of a 16 ft 2x6, 16 BF, is $12.80. With it,
/// how sure the figure it was worked by is. Why not, where it is not to be worked.
fn price_of_one(x: f64, per: &str, by: &str, supply: Option<&Supply>, name: &str, size: &str) -> Result<(f64, Status), String> {
    let tidy = |x: f64| (x * 1.0e10).round() / 1.0e10;
    if same_unit(per, by) || (units::counted_by(per) && units::counted_by(by)) {
        return Ok((x, Status::Known));
    }
    if let Some(at) = units::price_by(x, per, by) {
        return Ok((at, Status::Known));
    }
    let count = per_count(per);
    let hundredweight = per.eq_ignore_ascii_case("cwt");
    if hundredweight && units::unit_word(by) == Some("lb") {
        return Ok((tidy(x / 100.0), Status::Known));
    }
    if let Some(n) = count {
        // So many of one thing, or of a measure. "M" on a sheet or a roll may be a thousand of them or a thousand square feet.
        if units::unit_word(per).is_none() || units::counted_by(by) || matches!(units::unit_word(by), Some("SF" | "LF" | "BF" | "lb")) {
            return Ok((tidy(x / n), Status::Known));
        }
    }
    let order = supply.and_then(|s| s.order.as_ref());
    // Ordered at so much of a measure to the one bought: 32 SF/sheet, 16 LF/piece.
    let of_order = order.and_then(|o| {
        let (measure, one) = o.factor.unit.split_once('/')?;
        let each = o.factor.value.filter(|f| *f > 0.0 && (same_unit(one, by) || (units::counted_by(one) && units::counted_by(by))))?;
        Some((measure.trim().to_string(), each, o.factor.status))
    });
    if let Some((measure, each, status)) = &of_order {
        if let Some(at) = units::price_by(x, per, measure) {
            return Ok((tidy(at * each), *status));
        }
    }
    if let (Some(at), Some(o)) = (units::price_of_the_square(x, per, by, order), order) {
        return Ok((at, o.factor.status));
    }
    // By the board foot: its section and its length, thickness x width / 12 to the foot.
    if let Some(of_a_foot) = units::price_by(x, per, "BF") {
        if let Some(((a, b), feet)) = by_size::section_and_feet(name, size) {
            let to_the_foot = f64::from(a) * f64::from(b) / 12.0;
            let long = match &of_order {
                _ if units::unit_word(by) == Some("LF") => Some((1.0, Status::Known)),
                Some((measure, each, status)) if units::unit_word(measure) == Some("LF") => Some((*each, *status)),
                _ => feet.map(|f| (f, Status::Known)),
            };
            if let Some((long, status)) = long {
                return Ok((tidy(of_a_foot * to_the_foot * long), status));
            }
        }
    }
    let known = units::unit_word(per).is_some() || count.is_some() || hundredweight || per.eq_ignore_ascii_case("ton");
    Err(if known { format!("its Per, {per:?}, cannot be worked to the {by}: the price is not taken; write it by the {by}") } else { format!("its Per, {per:?}, is not a unit this program knows: the price is not taken") })
}

/// The rows of a list in the yard's own words, put in the job's before any is read (call 533): a price by what its "Per" says,
/// `per` the column; and a unit as a counter writes it (the EA for a piece, "yard" for the CY of what is bought by it, a
/// price "ea" on a sheet). Gives what is said of each, and the rows whose "Per" cannot be read, each with why.
fn in_our_words(job: &mut Job, rows: &mut [Vec<String>], cols: &Columns, per: Option<usize>, quote_sheet: bool, by_plain: &std::collections::HashMap<String, String>) -> (std::collections::HashMap<usize, InTheirWords>, std::collections::HashMap<usize, String>) {
    let (mut read, mut refused) = (std::collections::HashMap::new(), std::collections::HashMap::new());
    let (Some(&unit_at), Some(&price_at)) = (cols.at.get("unit"), cols.at.get("price")) else { return (read, refused) };
    let note = rows[cols.row].iter().position(|c| heading(c) == "note");
    let bare = |u: &str| {
        let u = u.trim().trim_start_matches('/').trim();
        u.get(..4).filter(|p| p.eq_ignore_ascii_case("per ")).map_or(u, |_| &u[4..]).trim().to_string()
    };
    for (i, row) in rows.iter_mut().enumerate().skip(cols.row + 1) {
        let name = cols.cell(row, "material").to_string();
        let typed = cols.cell(row, "price").to_string();
        if name.is_empty() || typed.is_empty() {
            continue;
        }
        let supply = by_plain.get(&check::plain_name(&name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).cloned();
        let buys = supply.as_ref().map(|s| s.price.unit.trim_start_matches("$/").to_string());
        let mut said: Vec<String> = Vec::new();
        let mut say = |theirs: &str, ours: &str| {
            let words = format!("{theirs} read as {ours}");
            if !said.contains(&words) {
                said.push(words);
            }
        };
        // Its unit.
        let raw = cols.cell(row, "unit").to_string();
        let yard = |u: &str| ["yard", "yards", "yd", "yds"].contains(&u.trim_end_matches('.').to_lowercase().as_str());
        let ours = |u: &str| -> Option<String> {
            let by = buys.as_ref()?;
            let is = (yard(u) && units::unit_word(by) == Some("CY")) || (units::counted_by(u) && units::counted_by(by) && !units::same_unit_word(u, by) && units::unit_word(by) != Some("EA"));
            is.then(|| by.clone())
        };
        let mut unit = bare(&raw);
        if let Some(by) = ours(&unit) {
            // The sheet to quote says EA of a piece itself: its own word back is not news.
            if !(quote_sheet && raw == "EA") {
                say(&raw, &by);
            }
            unit = by;
        } else if unit != raw {
            say(&raw, &unit);
        }
        if unit != raw {
            row[unit_at] = unit.clone();
        }
        let by = if unit.is_empty() { buys.clone().unwrap_or_default() } else { unit_as_written(&unit) };
        // The unit written with its price: "14.00 ea" on a sheet is a price for one of them.
        let mut price = typed.clone();
        if let Some(at) = typed.find(|c: char| c == '/' || c.is_alphabetic()).filter(|at| typed[..*at].contains(|c: char| c.is_ascii_digit())) {
            let on_it = bare(&typed[at..]);
            let one_of_them = units::counted_by(&on_it) && !by.is_empty() && !units::counted_by(&by) && !units::is_measure_unit(&by) && units::unit_word(&by).is_none_or(|u| units::price_by(1.0, u, u).is_none() && u != "lb" && u != "gal" && u != "hr");
            if let Some(to) = ours(&on_it).or_else(|| one_of_them.then(|| by.clone())) {
                say(&on_it, &to);
                price = format!("{}/{to}", typed[..at].trim());
            }
        }
        if price != typed {
            row[price_at] = price.clone();
        }
        // What the price is for, by its own column. A price that has its unit with it says so itself.
        let theirs = per.and_then(|at| row.get(at)).map(|c| bare(c).trim_end_matches('.').to_string()).unwrap_or_default();
        let (mut from, mut status) = (String::new(), Status::Known);
        if let (false, Ok((x, None))) = (theirs.is_empty(), price_cell_by(&price, &by, true)) {
            let size = note.and_then(|n| row.get(n)).and_then(|n| by_size::size_on(n)).unwrap_or_default().to_string();
            match price_of_one(x, &theirs, &by, supply.as_ref(), &name, &size) {
                Ok((at, sure)) => {
                    if !(units::same_unit_word(&theirs, &by) || (units::counted_by(&theirs) && units::counted_by(&by)) || theirs == "1") {
                        let places = (2..=7).find(|p| ((at * 10f64.powi(*p)).round() / 10f64.powi(*p) - at).abs() < 1e-9).unwrap_or(7);
                        let x = dollars(x, "").trim_end_matches('/').to_string();
                        said.push(format!("{x} per {theirs} is ${}/{by}", crate::view::figure(at, places as usize)));
                        from = format!(" ({x} per {theirs})");
                    }
                    status = sure;
                    row[price_at] = format!("{}/{by}", exact(at));
                }
                Err(why) => {
                    refused.insert(i, format!("{name}: {why}"));
                    row[price_at].clear();
                    continue;
                }
            }
        }
        if !said.is_empty() {
            read.insert(i, InTheirWords { said: said.join("; "), source: from, status });
        }
    }
    (read, refused)
}

/// The sizes of a list's rows, put in the job's words (call 538).
#[derive(Default)]
struct SizesRead {
    /// What the job's sheet asks, where it was looked at for a list that is not that sheet and has a size of the job's on it.
    asked: Option<Vec<Asked>>,
    /// The columns read for a size, by their headings.
    read: Vec<String>,
    /// The rows whose price is not used for their size, or for having none, each with why.
    refused: std::collections::HashMap<usize, String>,
    /// The rows that say a size where the job has none to set it against, each by its name and its size.
    unchecked: Vec<String>,
    /// The windows and doors read by size on a list that is not the sheet to quote, by plain name.
    openings: std::collections::HashSet<String>,
}

/// What a yard heads its sizes. "Size" and "Size of Tile" are on a published retail price book (Schell Lumber, 2023); the
/// others are contract 542S's and trade usage, for no published sheet with them was found.
const SIZE_HEADS: [&str; 16] = ["size", "nominal size", "sizes", "size of tile", "dimensions", "dimension", "dim", "dims", "pack size", "package size", "pkg size", "roll size", "sheet size", "product size", "unit size", "item size"];
/// Heads that a size may stand under, or a grade or a maker's number: read for one where the cell has a size in it.
const MAY_BE_SIZE_HEADS: [&str; 6] = ["spec", "specs", "specification", "specifications", "packaging", "pack"];

/// Each row's size, from its column headed as one or Length, or from its Note, set against what the job's sheet asks: where it is
/// one of the job's, however it is written, the row's Note is given the job's own words for it, by which it is read below.
/// `own`: the job's own price list, in its own words, whose one price is for every size.
fn sizes_in_our_words(job: &mut Job, rows: &mut [Vec<String>], cols: &Columns, sent: &[Asked], quote_sheet: bool, own: bool, by_plain: &std::collections::HashMap<String, String>) -> SizesRead {
    let mut out = SizesRead::default();
    let head = rows[cols.row].clone();
    let at = |words: &[&str]| head.iter().position(|c| words.contains(&heading(c).as_str()));
    let (length_at, note_at) = (at(&["length", "len"]), at(&["note", "notes"]));
    // Every column headed as a size, those that always are one first; and the ones no reader has a use for (call 542).
    let headed = |words: &[&str]| -> Vec<usize> { words.iter().flat_map(|w| head.iter().enumerate().filter(move |(_, c)| heading(c) == *w).map(|(i, _)| i)).collect() };
    let (size_heads, may_be) = (headed(&SIZE_HEADS), headed(&MAY_BE_SIZE_HEADS));
    let not_a_size = |i: usize| cols.at.values().any(|at| *at == i) || Some(i) == length_at || Some(i) == note_at || price_heading(&head[i], &[]).is_some() || by_more_than_one(&head[i]) || PER_HEADINGS.contains(&heading(&head[i]).as_str()) || ["quantity", "qty"].contains(&heading(&head[i]).as_str());
    if own && size_heads.is_empty() && length_at.is_none() {
        return out;
    }
    let asked = if quote_sheet { sent.to_vec() } else { by_size::asked(job) };
    // Where the job's words for a size are put: the Note, or a column of its own after the last.
    let note_to = head.iter().position(|c| heading(c) == "note").unwrap_or(head.len());
    let mut in_ours: Vec<(usize, String)> = Vec::new();
    let mut note_read = false;
    for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
        let what = cols.cell(row, "material");
        let name = check::plain_name(what);
        let known = by_plain.get(&name);
        let on_the_sheet = quote_sheet && asked.iter().any(|a| check::plain_name(&a.what) == name);
        if known.is_none() && !on_the_sheet || cols.cell(row, "price").is_empty() || !cols.cell(row, "size priced").is_empty() {
            continue;
        }
        let by = known.and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).map(|s| s.price.unit.trim_start_matches("$/").to_string());
        let alike = |a: &Asked| by.as_ref().is_none_or(|by| same_unit(&a.unit, by) || units::counted_by(&a.unit) && units::counted_by(by));
        let ours: Vec<&Asked> = asked.iter().filter(|a| check::plain_name(&a.what) == name && alike(a)).collect();
        let cell = |at: Option<usize>| at.and_then(|at| row.get(at)).map(|c| c.trim()).unwrap_or_default();
        let size_at = size_heads.iter().copied().find(|i| !cell(Some(*i)).is_empty()).or_else(|| may_be.iter().copied().find(|i| yard_size::marked(cell(Some(*i)))));
        let (size, length) = (cell(size_at), cell(length_at));
        // A size under a head no size is read from: the job's own is not taken in its place.
        let elsewhere = |is: &dyn Fn(&str) -> bool| (0..head.len()).filter(|i| Some(*i) != size_at && !not_a_size(*i)).map(|i| (i, cell(Some(i)))).find(|(_, c)| !c.is_empty() && is(c)).map(|(i, c)| format!("{what}: its size, {c}, is under {:?}, which is not read: head that column Size", head[i].trim()));
        let note = cell(note_at).split(';').next().unwrap_or_default().trim();
        for (at, text) in [(size_at, size), (length_at, length)] {
            if let (Some(at), false) = (at, text.is_empty()) {
                let named = head[at].trim().to_string();
                if !out.read.contains(&named) {
                    out.read.push(named);
                }
            }
        }
        let their_words = [size, length].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ");
        // Windows and doors are by the sheet to quote's own rows (call 464 part D); on a list of a yard's own, by their width and height.
        if ours.iter().any(|a| a.opening) {
            note_read |= quote_sheet;
            if quote_sheet || own {
                continue;
            }
            let by_two = |c: &str| yard_size::marked(c) && !yard_size::read(c, Of::Sheet).other_words && c.to_lowercase().contains(['x', '×']) && yard_size::width_and_height(c).is_some();
            if let Some(why) = elsewhere(&by_two).filter(|_| their_words.is_empty()) {
                out.refused.insert(i, why);
                continue;
            }
            let first = |a: &Asked| a.size.split(", ").next().unwrap_or_default().to_string();
            let mut asks: Vec<String> = Vec::new();
            for a in ours.iter().filter(|a| !a.size.is_empty()) {
                if !asks.contains(&first(a)) {
                    asks.push(first(a));
                }
            }
            let on_note = yard_size::width_and_height(note);
            note_read |= on_note.is_some();
            let theirs = yard_size::width_and_height(&format!("{size} {length}")).map(|s| (s, their_words.clone())).or(on_note.map(|s| (s, note.to_string())));
            match theirs {
                Some(((w, h), words)) => {
                    let is = |size: &String| yard_size::width_and_height(size).is_some_and(|(x, y)| (x - w).abs() < 0.01 && (y - h).abs() < 0.01);
                    match asks.iter().find(|s| is(s)) {
                        // In the words that stand for a size whichever hand it is (`old_size`).
                        Some(its) if ours.len() > 1 => {
                            in_ours.push((i, its.replace(" x ", " × ")));
                            out.openings.insert(name.clone());
                        }
                        Some(_) => {}
                        None if asks.is_empty() => out.unchecked.push(format!("{what}, {words}")),
                        None => drop(out.refused.insert(i, format!("{what}, {words}: the job has none of that size; it asks {}", crate::view::listed(&asks)))),
                    }
                }
                None if !their_words.is_empty() => drop(out.refused.insert(i, format!("{what}, {their_words}: its size is not read; the job asks {}", crate::view::listed(&asks)))),
                None if asks.len() > 1 => drop(out.refused.insert(i, format!("{what}: its row says no size; the job asks {}", crate::view::listed(&asks)))),
                None => {}
            }
            continue;
        }
        let is_ours = |text: &str| ours.iter().any(|a| !a.size.is_empty() && by_size::plain_size(&a.size) == by_size::plain_size(text));
        let exact = by_size::size_on(note).is_some() && is_ours(note);
        note_read |= by_size::size_on(note).is_some();
        let of = ours.iter().find_map(|a| a.sized.as_ref()).map(|s| s.0);
        // Read already, a size under another head is only set against it.
        let read_too = |c: &str| {
            let Some(of) = of else { return false };
            let theirs = yard_size::read(c, of);
            let its = yard_size::read(if size.is_empty() { if exact { note } else { length } } else { size }, of);
            yard_size::is_a_size(c, of) && theirs.any(of) && ours.iter().filter_map(|a| a.sized.as_ref()).any(|s| theirs.against(&s.1)) && !(its.any(of) && its.can_be(&theirs))
        };
        if let Some(why) = elsewhere(&read_too) {
            out.refused.insert(i, why);
            continue;
        }
        if exact && their_words.is_empty() {
            continue;
        }
        let Some(of) = of else {
            if !their_words.is_empty() {
                out.unchecked.push(format!("{what}, {their_words}"));
            }
            continue;
        };
        let length_said = if of != Of::Lumber && list_figure(length).is_ok() { format!("{length} ft") } else { length.to_string() };
        let mut says = yard_size::read(size, of).or(yard_size::read(&length_said, of));
        let mut their_words = their_words;
        let on_note = yard_size::read(note, of);
        if on_note.any(of) && !on_note.other_words {
            note_read = true;
            if !says.any(of) {
                their_words = if their_words.is_empty() { note.to_string() } else { format!("{their_words}, {note}") };
            }
            says = says.or(on_note);
        }
        let mut asks: Vec<String> = Vec::new();
        for a in ours.iter().filter(|a| a.sized.is_some() || a.says_a_size()) {
            let said = a.sized.as_ref().map(|s| s.2.clone()).unwrap_or_else(|| a.size.clone());
            if !asks.contains(&said) {
                asks.push(said);
            }
        }
        let could: Vec<&&Asked> = ours.iter().filter(|a| a.sized.as_ref().is_some_and(|s| says.can_be(&s.1))).collect();
        let to_set = ours.iter().any(|a| a.sized.as_ref().is_some_and(|s| says.against(&s.1)));
        if to_set && could.is_empty() {
            out.refused.insert(i, format!("{what}, {their_words}: the job has none of that size; it asks {}", crate::view::listed(&asks)));
        } else if says.any(of) && to_set {
            match could.as_slice() {
                // The job's words for it are no size of its own: how much is in one of them.
                [one] if one.size.is_empty() && by_size::size_on(note).is_none() => {}
                [one] if ours.len() > 1 || quote_sheet => in_ours.push((i, one.size.clone())),
                [_] | [] => {}
                many => {
                    let said: Vec<String> = many.iter().filter_map(|a| a.sized.as_ref()).map(|s| s.2.clone()).collect();
                    if said.iter().any(|s| *s != said[0]) {
                        out.refused.insert(i, format!("{what}, {their_words}: the job asks {}: its row does not say which", crate::view::listed(&said)));
                    }
                }
            }
        } else if !their_words.is_empty() && !to_set {
            out.unchecked.push(format!("{what}, {their_words}"));
        }
        // No size said, where the job asks more than one.
        let on_a_plain_row = quote_sheet && ours.iter().any(|a| a.size.is_empty());
        if !says.any(of) && asks.len() > 1 && !own && !on_a_plain_row && !out.refused.contains_key(&i) {
            out.refused.insert(i, format!("{what}: its row says no size; the job asks {}", crate::view::listed(&asks)));
        }
    }
    if note_read {
        if let Some(at) = note_at {
            out.read.push(head[at].trim().to_string());
        }
    }
    if !quote_sheet && !in_ours.is_empty() {
        if note_to == head.len() {
            for r in rows.iter_mut().skip(cols.row) {
                r.resize(note_to.max(r.len()), String::new());
                r.insert(note_to, String::new());
            }
            rows[cols.row][note_to] = "Note".to_string();
        }
        out.asked = Some(asked);
    }
    for (i, size) in in_ours {
        let row = &mut rows[i];
        if row.len() <= note_to {
            row.resize(note_to + 1, String::new());
        }
        // The size takes the place of the yard's own words for it, and stands before any other note.
        let (first, rest) = row[note_to].split_once(';').map(|(a, b)| (a.trim().to_string(), b.trim().to_string())).unwrap_or((row[note_to].trim().to_string(), String::new()));
        let was_a_size = by_size::size_on(&first).is_some() || !yard_size::read(&first, Of::Lumber).other_words;
        let kept = [if was_a_size { String::new() } else { first }, rest].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("; ");
        row[note_to] = if kept.is_empty() { size } else { format!("{size}; {kept}") };
    }
    out
}

/// What a row of a list came to, by the counts before it and after it: rows not used, held, set, the same, with no price.
fn fate(then: [usize; 5], now: [usize; 5]) -> Option<Fate> {
    [Fate::NotUsed, Fate::Held, Fate::Set, Fate::Same, Fate::NoPrice].into_iter().zip(then.iter().zip(now)).find(|(_, (then, now))| now > *then).map(|x| x.0)
}

/// So many names, the first ten said: "Paint; Primer; and 7 more" (call 533).
fn first_ten(names: &[String]) -> String {
    let shown = names.iter().take(10).cloned().collect::<Vec<_>>().join("; ");
    if names.len() > 10 { format!("{shown}; and {} more", names.len() - 10) } else { shown }
}

/// The rows the job's yard's sheet has that a sheet come back does not, each by its name, and its size where the name has more
/// than one row (call 533). A sheet written before its rows were by size has a name on one row, and that is all of its sizes.
fn not_on_it(sent: &[Asked], rows: &[Vec<String>], cols: &Columns) -> Vec<String> {
    let note = rows[cols.row].iter().position(|c| heading(c) == "note");
    let mut back: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for r in rows.iter().skip(cols.row + 1) {
        let on = note.and_then(|n| r.get(n)).and_then(|n| n.split(';').next()).unwrap_or_default().trim().to_string();
        back.entry(check::plain_name(cols.cell(r, "material"))).or_default().push(on);
    }
    sent.iter()
        .filter(|a| {
            let Some(theirs) = back.get(&check::plain_name(&a.what)) else { return true };
            let of_it = sent.iter().filter(|b| b.what == a.what).count();
            let is = |on: &str| {
                let old = old_size(on).is_some_and(|old| by_size::plain_size(a.size.split(", ").next().unwrap_or_default()) == old);
                old || by_size::plain_size(on) == by_size::plain_size(&a.size)
            };
            let says_a_size = |on: &String| by_size::size_on(on).is_some() || on.starts_with(|c: char| c.is_ascii_digit()) && on.contains(['x', '×']);
            of_it > 1 && theirs.iter().any(says_a_size) && !a.size.is_empty() && !theirs.iter().any(|on| is(on))
        })
        .map(|a| if a.size.is_empty() || sent.iter().filter(|b| b.what == a.what).count() == 1 { a.what.clone() } else { format!("{}, {}", a.what, a.size) })
        .collect()
}

/// One party's prices of a material by size, as a list gives them (call 533): read from one row, the list's rows of the other
/// sizes with it.
#[derive(Clone, Default)]
struct Carried {
    sizes: BySize,
    /// The sizes the job's sheet asks for, and how much of each.
    parts: Parts,
    /// What is said of a price read from another unit.
    said: Vec<String>,
}

/// What one party has a material at now, to set a price against: its one price, or where it goes by size what the sizes both
/// have come to, on the scale of the price it is set against.
fn one_price(theirs: Option<&BySize>, plain: Option<f64>, carried: Option<&Carried>, price: Option<f64>, parts: &Parts) -> Option<f64> {
    let Some(theirs) = theirs else { return plain };
    let has = |m: &BySize, size: &str| at_size(m, size).is_some_and(|v| v.value.is_some());
    let common: Parts = parts.iter().filter(|(s, _)| has(theirs, s) && carried.is_none_or(|c| has(&c.sizes, s))).cloned().collect();
    let come_to = |m: &BySize| crate::pricelist::over_sizes(m, &common, "").value;
    if common.is_empty() && carried.is_some() {
        return None;
    }
    let its = come_to(theirs)?;
    match (carried.and_then(|c| come_to(&c.sizes)).filter(|x| *x > 0.0), price) {
        (Some(mine), Some(price)) => Some(its * price / mine),
        _ => Some(its),
    }
}

/// The middle of some prices; None of none.
pub(crate) fn middle(mut of: Vec<f64>) -> Option<f64> {
    of.sort_by(f64::total_cmp);
    let n = of.len();
    (n > 0).then(|| if n % 2 == 1 { of[n / 2] } else { (of[n / 2 - 1] + of[n / 2]) / 2.0 })
}

/// How much of a material the job's sheet asks for at each size.
fn parts_of(job: &mut Job, asked: &[Asked], path: &str) -> Parts {
    let Some(name) = job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| check::plain_name(&n.name)) else { return Parts::new() };
    asked.iter().filter(|a| check::plain_name(&a.what) == name).map(|a| (a.size.clone(), a.quantity)).collect()
}

/// A price that is an average a job was saved with before call 533: no size's own.
pub(crate) const WAS_AVERAGED: &str = "sizes averaged before call 533";

/// The words of the job's price where it goes by size, and its first size's figure, which prices nothing.
fn by_size_words(supply: &mut Supply) {
    if let Some(v) = words_of(supply.sizes(None), &supply.price.unit) {
        supply.price = v;
    }
}

fn words_of(sizes: Option<&BySize>, unit: &str) -> Option<Val<f64>> {
    let sizes = sizes?;
    let its = crate::pricelist::in_order(sizes);
    let mut from: Vec<&str> = Vec::new();
    for (_, v) in &its {
        if !from.contains(&v.source.as_str()) {
            from.push(&v.source);
        }
    }
    let first = its.iter().find(|(_, v)| v.value.is_some())?;
    Some(Val { value: first.1.value, unit: unit.to_string(), status: its.iter().map(|(_, v)| v.status).max()?, source: format!("by size: {}; {}", crate::pricelist::sizes_said(sizes), from.join("; ")) })
}

/// A price put on a material: the job's own (`whose` None) or a supplier's, one price or by size. Of prices by size, gives
/// the sizes the job asks for that the list has no price for: those that keep the party's price from before, each with it,
/// and those it has none for.
fn put_price(supply: &mut Supply, whose: Option<&String>, new: &Val<f64>, carried: Option<&Carried>) -> (Vec<String>, Vec<String>) {
    let (mut kept, mut without) = (Vec::new(), Vec::new());
    let Some(c) = carried else {
        match whose {
            None => supply.set_price(new.clone()),
            Some(s) => {
                supply.quotes_by_size.remove(s);
                supply.quotes.insert(s.clone(), new.clone());
            }
        }
        return (kept, without);
    };
    let held = supply.sizes(whose.map(String::as_str)).cloned();
    let one = match whose {
        None => Some(&supply.price),
        Some(s) => supply.quotes.get(s),
    }.filter(|v| held.is_none() && v.value.is_some() && !v.source.contains(WAS_AVERAGED)).cloned();
    let mut sizes = held.unwrap_or_default();
    sizes.retain(|s, _| at_size(&c.sizes, s).is_none());
    for (size, _) in c.parts.iter().filter(|(s, _)| at_size(&c.sizes, s).is_none()) {
        match at_size(&sizes, size).cloned().or_else(|| one.clone()) {
            Some(v) => {
                kept.push(format!("{} ${}", crate::pricelist::size_said(size), crate::view::rate(v.value.unwrap_or_default())));
                sizes.entry(size.clone()).or_insert(v);
            }
            None => without.push(crate::pricelist::size_said(size).to_string()),
        }
    }
    sizes.extend(c.sizes.clone());
    let unit = supply.price.unit.clone();
    let words = words_of(Some(&sizes), &unit).unwrap_or_else(|| new.clone());
    match whose {
        None => {
            supply.price_by_size = sizes;
            supply.price = words;
        }
        Some(s) => {
            supply.quotes_by_size.insert(s.clone(), sizes);
            supply.quotes.insert(s.clone(), Val::unknown(&unit, &words.source));
        }
    }
    (kept, without)
}

/// The rows of materials the sheet asks for by size, read (contract 469Y2): each by its place in the list.
#[derive(Default)]
struct BySizeRead {
    /// Dealt with, and no row of the list's reader's.
    taken: std::collections::HashSet<usize>,
    /// The one row a material's prices by size are read from, what they come to together on it.
    carried: std::collections::HashMap<usize, Carried>,
    /// Every row that is read with a row, itself among them.
    rows: std::collections::HashMap<usize, Vec<usize>>,
    /// The one row a material of more than one size is read from: the quantities the yard changed on any of its rows.
    changed: std::collections::HashMap<usize, Vec<String>>,
    /// Of those rows, the ones whose sizes are not all of one quantity: one price on them all is no row's total.
    quantities_differ: std::collections::HashSet<usize>,
    /// Rows of such a material the list's reader refuses by themselves: no second price of it.
    refused: std::collections::HashSet<usize>,
    /// Rows that are the job's own prices by size come back under a supplier's name, unchanged.
    ours: std::collections::HashSet<usize>,
}

/// The price list's own rows by size ("Size priced", as `prices_out` writes them), each party's read together from the first of
/// them (call 533).
fn sizes_listed(job: &mut Job, rows: &mut [Vec<String>], list: &List, how: Option<&Entered>, by_plain: &std::collections::HashMap<String, String>, out: &mut Brought) -> BySizeRead {
    let cols = list.cols;
    let mut read = BySizeRead::default();
    if !cols.has("size priced") {
        return read;
    }
    // Each material's, by whose price it is: the rows, each with its size and price.
    type Its = (usize, String, Val<f64>);
    let mut groups: Vec<((String, String), Vec<Its>)> = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(cols.row + 1).filter(|(_, r)| !cols.cell(r, "size priced").is_empty() && !cols.cell(r, "material").is_empty()) {
        let name = check::plain_name(cols.cell(row, "material"));
        let supply = by_plain.get(&name).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e));
        let size = Some(cols.cell(row, "size priced")).filter(|s| *s != crate::pricelist::NO_SIZE).unwrap_or_default().to_string();
        read.taken.insert(i);
        let one = || -> Result<Val<f64>, String> {
            let called = format!("{}, {}", cols.cell(row, "material"), crate::pricelist::size_said(&size));
            let unit = unit_as_written(cols.cell(row, "unit"));
            let (x, on_it) = price_cell_by(cols.cell(row, "price"), &unit, true).map_err(|why| format!("{called}: {why}"))?;
            let by = supply.map(|s| s.price.unit.trim_start_matches("$/").to_string()).unwrap_or_else(|| unit.clone());
            let priced_by = on_it.map(|u| unit_as_written(&u)).unwrap_or_else(|| unit.clone());
            let x = if same_unit(&priced_by, &by) { x } else { units::price_by(x, &priced_by, &by).ok_or_else(|| format!("{called}: priced by the {priced_by}; the job buys it by the {by}"))? };
            let (status, source) = match how {
                Some(how) => {
                    let (s, from, _) = own_word(cols, row, how);
                    let whose = cols.cell(row, "supplier");
                    let held = supply.and_then(|s| s.sizes(Some(whose).filter(|w| !w.is_empty()).and_then(|w| s.quotes.keys().find(|k| check::same_name(k, w))).map(String::as_str).or(list.supplier))).and_then(|m| at_size(m, &size));
                    if over_our_words(held, Some(x), s, &from) { (how.status, how.source.to_string()) } else { (s, from) }
                }
                None => match (status_read(cols.cell(row, "status")), cols.cell(row, "source")) {
                    (Some(s), from) if !from.is_empty() && s != Status::Unknown => (s, from.to_string()),
                    _ => return Err(format!("{called}: it does not say how sure its price is, or where it came from")),
                },
            };
            Ok(Val { value: Some(x), unit: format!("$/{by}"), status, source })
        };
        let mut v = match one() {
            Ok(v) => v,
            Err(why) => {
                out.not_used.push((row_number(list.numbers, i), why));
                continue;
            }
        };
        // The job's own row come back under a supplier's name: unchanged it is not a quote, and typed over it is, in the
        // supplier's name and not in our words (call 389 point 3).
        if let (Some(yard), "", Some(own)) = (list.supplier, cols.cell(row, "supplier"), supply.and_then(|s| s.sizes(None)).and_then(|m| at_size(m, &size))) {
            if status_read(cols.cell(row, "status")) == Some(own.status) && cols.cell(row, "source") == own.source {
                if own.value == v.value {
                    read.ours.insert(i);
                    continue;
                }
                (v.status, v.source) = match how {
                    Some(how) => (how.status, how.source.to_string()),
                    None => (Status::Assumed, format!("{yard}, typed on our price list")),
                };
            }
        }
        let key = (name, check::plain_name(cols.cell(row, "supplier")));
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push((i, size, v)),
            None => groups.push((key, vec![(i, size, v)])),
        }
    }
    let asked = if groups.is_empty() { Vec::new() } else { by_size::asked(job) };
    for ((name, _), mut its) in groups {
        let twice: Vec<usize> = its.iter().filter(|(_, s, v)| its.iter().any(|(_, t, w)| by_size::plain_size(s) == by_size::plain_size(t) && v.value != w.value)).map(|x| x.0).collect();
        for i in &twice {
            out.not_used.push((row_number(list.numbers, *i), format!("{}, {}: this list gives that size two prices; neither was used", cols.cell(&rows[*i], "material"), cols.cell(&rows[*i], "size priced"))));
        }
        its.retain(|x| !twice.contains(&x.0));
        let Some(first) = its.first().map(|x| x.0) else { continue };
        let parts = by_plain.get(&name).cloned().map(|p| parts_of(job, &asked, &p)).unwrap_or_default();
        let sizes: BySize = its.iter().map(|(_, s, v)| (s.clone(), v.clone())).collect();
        let priced: Parts = parts.iter().filter(|(s, _)| at_size(&sizes, s).is_some()).cloned().collect();
        let together = crate::pricelist::over_sizes(&sizes, &priced, &its[0].2.unit);
        let by = its[0].2.unit.trim_start_matches("$/").to_string();
        for (what, to) in [("price", exact(together.value.unwrap_or_default())), ("unit", by), ("status", status_said(its.iter().map(|x| x.2.status).max().unwrap_or(Status::Assumed)).to_string()), ("source", its[0].2.source.clone())] {
            if let Some(c) = cols.at.get(what).and_then(|at| rows[first].get_mut(*at)) {
                *c = to;
            }
        }
        read.taken.remove(&first);
        read.rows.insert(first, its.iter().map(|x| x.0).collect());
        read.carried.insert(first, Carried { sizes, parts, said: Vec::new() });
    }
    read
}

/// Framing lumber and sheets on a row for each size, as the job holds them (call 533): one price on every size is one price of
/// the material; more than one, or not all of them, are each its own size's, and nothing is filled in. A material whose rows say
/// no size, as on a sheet written before they did, is left to the list's reader, by its name.
fn materials_by_size(job: &mut Job, asked: &[Asked], rows: &mut [Vec<String>], list: &List, by_plain: &std::collections::HashMap<String, String>, dealt_with: &std::collections::HashSet<usize>, as_quotes: &std::collections::HashSet<String>, how: Option<&Entered>, off: &std::collections::HashMap<usize, String>, out: &mut Brought) -> BySizeRead {
    let cols = list.cols;
    let mut read = BySizeRead::default();
    // The quantities are the job's on the sheet to quote alone.
    let quote_sheet = is_quote_sheet(rows, cols);
    let head = &rows[cols.row];
    let (Some(note), Some(&price_at)) = (head.iter().position(|c| heading(c) == "note"), cols.at.get("price")) else { return read };
    let quantity_at = head.iter().position(|c| heading(c) == "quantity");
    // The materials with a price on a row, in the list's order; of a list that names its suppliers, each one's apart.
    let mut names: Vec<((String, String), Vec<usize>)> = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(cols.row + 1).filter(|(_, r)| !cols.cell(r, "material").is_empty()) {
        let name = (check::plain_name(cols.cell(row, "material")), check::plain_name(cols.cell(row, "supplier")));
        match names.iter_mut().find(|n| n.0 == name) {
            Some(n) => n.1.push(i),
            None => names.push((name, vec![i])),
        }
    }
    names.retain(|(_, its)| its.iter().any(|i| !cols.cell(&rows[*i], "price").is_empty() && !off.contains_key(i)));
    if names.is_empty() {
        return read;
    }
    for ((name, _), its) in names {
        let ours: Vec<&Asked> = asked.iter().filter(|a| check::plain_name(&a.what) == name).collect();
        let opening = ours.iter().any(|a| a.opening);
        let size_of = |i: usize| -> Option<String> {
            let on = rows[i].get(note)?;
            if opening { on.split(';').next().map(|s| s.trim().to_string()) } else { by_size::size_on(on).map(str::to_string) }
        };
        if !its.iter().any(|i| size_of(*i).is_some()) || (ours.is_empty() && !by_plain.contains_key(&name)) {
            continue;
        }
        // One material asked for by two units is the reader's, row by row.
        if ours.iter().any(|a| !same_unit(&a.unit, &ours[0].unit)) {
            continue;
        }
        // The sizes a row is of: one, but for a window's or a door's in the old words, which had no type and no hand.
        let ours_of = |i: usize| -> Vec<usize> {
            let size = size_of(i).unwrap_or_default();
            let old = old_size(&size).filter(|_| opening);
            let is = |a: &Asked| match &old {
                Some(old) => by_size::plain_size(a.size.split(", ").next().unwrap_or_default()) == *old,
                None => by_size::plain_size(&a.size) == by_size::plain_size(&size),
            };
            (0..ours.len()).filter(|k| is(ours[*k])).collect()
        };
        let quoted = |i: usize| !cols.cell(&rows[i], "price").is_empty() && !off.contains_key(&i);
        let what = cols.cell(&rows[its[0]], "material").to_string();
        let number = |i: usize| row_number(list.numbers, i);
        // What the yard changed of the quantities, each on its own row.
        let changed = |its: &[usize]| -> Vec<String> {
            let of = |i: usize| {
                let (its, theirs) = (ours_of(i), rows[i].get(quantity_at.filter(|_| quote_sheet)?)?.trim());
                let a = ours[*its.first()?];
                let written = if its.len() == 1 { a.as_written() } else { crate::view::num(its.iter().map(|k| ours[*k].quantity).sum()) };
                let differs = !by_size::as_sent(list_figure(theirs).ok()?, list_figure(&written).ok()?);
                let called = if a.size.is_empty() { what.clone() } else { format!("{what}, {}", if its.len() == 1 { a.size.clone() } else { size_of(i)? }) };
                differs.then(|| quantity_said(&called, theirs, cols.cell(&rows[i], "unit"), &written, &a.unit))
            };
            its.iter().filter_map(|i| of(*i)).collect()
        };
        if opening && !as_quotes.contains(&name) {
            // Windows and doors at one price are the reader's; their quantities are set against their own sizes' here.
            let theirs: Vec<usize> = its.iter().copied().filter(|i| quoted(*i) && !dealt_with.contains(i)).collect();
            if let (Some(first), true) = (theirs.first(), ours.len() > 1) {
                read.changed.insert(*first, changed(&theirs));
            }
            continue;
        }
        // A size the job has none of, and a row that says none on a sheet that says them.
        for i in its.iter().copied().filter(|i| quoted(*i) && ours_of(*i).is_empty()) {
            out.not_used.push((number(i), match size_of(i) {
                Some(size) => format!("{what}, {size}: the job has none of that size"),
                None => format!("{what}: its row does not say which size it is"),
            }));
            read.taken.insert(i);
        }
        let priced: Vec<usize> = its.iter().copied().filter(|i| quoted(*i) && !ours_of(*i).is_empty()).collect();
        if priced.is_empty() {
            continue;
        }
        if ours.len() == 1 {
            continue;
        }
        // Each row's price by the unit the job buys the material by; None where the reader will refuse it, and say why.
        let by = by_plain.get(&name).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).map(|s| s.price.unit.trim_start_matches("$/").to_string()).unwrap_or_else(|| ours[0].unit.clone());
        let at_said = |i: usize| -> Option<(f64, Option<(f64, String)>)> {
            let (typed, unit) = (cols.cell(&rows[i], "price"), cols.cell(&rows[i], "unit"));
            let (x, on_it) = price_cell_by(typed, &unit_as_written(unit), true).ok()?;
            let row_unit = if unit.is_empty() { by.clone() } else { unit_as_written(unit) };
            let priced_by = on_it.or_else(|| list.head_unit.map(str::to_string)).map(|u| unit_as_written(&u)).unwrap_or_else(|| row_unit.clone());
            let to = |x: f64, unit: &str| if same_unit(unit, &by) { Some(x) } else { units::price_by(x, unit, &by) };
            to(1.0, &row_unit)?;
            let is = to(x, &priced_by).filter(|x| *x > 0.0)?;
            Some((is, (!same_unit(&priced_by, &by)).then_some((x, priced_by))))
        };
        let at = |i: usize| at_said(i).map(|x| x.0);
        // No row of it can be read: the reader says why of each.
        if priced.iter().all(|i| at(*i).is_none()) {
            read.refused.extend(&priced);
            continue;
        }
        // Of those that can be read, the first is the row they are all read from; the reader refuses each of the others itself.
        read.refused.extend(priced.iter().copied().filter(|i| at(*i).is_none()));
        let priced: Vec<usize> = priced.into_iter().filter(|i| at(*i).is_some()).collect();
        let Some(&first) = priced.first() else { continue };
        // Each size the job asks for, its place among them, its price, and the row that has it.
        let mut prices: Vec<(usize, f64, usize)> = Vec::new();
        let mut twice: Vec<usize> = Vec::new();
        for (k, a) in ours.iter().enumerate() {
            let theirs: Vec<(usize, f64)> = priced.iter().copied().filter(|i| ours_of(*i).contains(&k)).filter_map(|i| at(i).map(|x| (i, x))).collect();
            let Some((i, x)) = theirs.first().copied() else { continue };
            if theirs.iter().all(|(_, y)| (y - x).abs() < 1e-9) {
                prices.push((k, x, i));
            } else {
                for (i, _) in theirs.iter().filter(|t| !twice.contains(&t.0)) {
                    out.not_used.push((number(*i), format!("{what}, {}: this list gives that size two prices; neither was used", crate::pricelist::size_said(&a.size))));
                }
                twice.extend(theirs.iter().map(|t| t.0));
            }
        }
        read.taken.extend(priced.iter().copied().filter(|i| *i != first));
        let priced: Vec<usize> = priced.into_iter().filter(|i| !twice.contains(i)).collect();
        if prices.is_empty() {
            read.taken.insert(first);
            continue;
        }
        read.changed.insert(first, changed(&priced));
        read.rows.insert(first, priced.clone());
        let one = prices[0].1;
        if prices.len() == ours.len() && prices.iter().all(|p| (p.1 - one).abs() < 1e-9) {
            if ours.iter().any(|a| (a.quantity - ours[0].quantity).abs() > 1e-9) {
                read.quantities_differ.insert(first);
            }
            continue;
        }
        // One size at more than three times another's: taken as it is typed, and asked about (the lead's ruling on 469Y2).
        let low = *prices.iter().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or(&prices[0]);
        let far: Vec<&(usize, f64, usize)> = prices.iter().filter(|p| p.1 > 3.0 * low.1 + 1e-9).collect();
        if !far.is_empty() {
            let of = |p: &(usize, f64, usize)| format!("{} at {}", crate::pricelist::size_said(&ours[p.0].size), dollars(p.1, &by));
            let at: Vec<String> = far.iter().map(|p| format!("row {}: {what}, {}", number(p.2), of(p))).collect();
            out.notes.push(format!("{} is over 3 times {}: was a row's total typed?", at.join("; "), of(&low)));
        }
        // Each size's own, kept as it is; what they come to together is for setting against what the job has, and is not kept.
        // On a list in its own words, the first row's.
        let own = |what: &str| cols.cell(&rows[first], what).to_string();
        let (mut status, source) = how.map(|h| (h.status, h.source.to_string())).unwrap_or_else(|| (status_read(&own("status")).unwrap_or(Status::Assumed), if own("source").is_empty() { "the sheet to quote".to_string() } else { own("source") }));
        for w in prices.iter().filter_map(|p| list.theirs.get(&p.2)) {
            status = status.max(w.status);
        }
        let mut carried = Carried { parts: ours.iter().map(|a| (a.size.clone(), a.quantity)).collect(), ..Carried::default() };
        for (k, x, i) in &prices {
            let read_from = at_said(*i).and_then(|a| a.1);
            let from = read_from.as_ref().map(|(typed, unit)| format!(" ({})", dollars(*typed, unit))).unwrap_or_default();
            if let Some(said) = read_from.map(|(typed, unit)| taken_as(typed, &unit, *x, &by)).filter(|t| !carried.said.contains(t)) {
                carried.said.push(said);
            }
            let theirs = list.theirs.get(i);
            if let Some(w) = theirs.filter(|w| !carried.said.contains(&w.said)) {
                carried.said.push(w.said.clone());
            }
            let typed = theirs.map(|w| w.source.as_str()).unwrap_or_default();
            carried.sizes.insert(ours[*k].size.clone(), Val { value: Some(*x), unit: format!("$/{by}"), status, source: format!("{source}{from}{typed}") });
        }
        let of_these: Parts = prices.iter().map(|p| (ours[p.0].size.clone(), ours[p.0].quantity)).collect();
        let together = crate::pricelist::over_sizes(&carried.sizes, &of_these, "").value.unwrap_or(one);
        let row = &mut rows[first];
        let mut set = |at: Option<usize>, to: String| {
            if let Some(c) = at.and_then(|at| row.get_mut(at)) {
                *c = to;
            }
        };
        set(Some(price_at), format!("{}/{by}", exact(together)));
        set(cols.at.get("unit").copied(), by.clone());
        // The quantity of one size is not theirs together.
        set(quantity_at, String::new());
        read.carried.insert(first, carried);
    }
    read
}

/// The quantity the job's yard's sheet writes for a material in a unit, and that unit as it writes it: worked once for a
/// list, where a held row asks (`cache`), from the same sheet `export supplier` writes.
fn quantity_for(job: &mut Job, cache: &mut Option<std::collections::HashMap<(String, String), (String, String)>>, name: &str, unit: &str) -> Option<(String, String)> {
    if cache.is_none() {
        *cache = Some(yard_quantities(&by_size::asked(job)));
    }
    cache.as_ref().and_then(|m| m.get(&(check::plain_name(name), list_unit(unit).to_lowercase()))).cloned()
}

/// Whether the table is the sheet to quote this program writes for a supplier (`export supplier`), come back: what is
/// priced is headed "What to quote".
fn is_quote_sheet(rows: &[Vec<String>], cols: &Columns) -> bool {
    cols.at.get("material").and_then(|i| rows.get(cols.row).and_then(|r| r.get(*i))).is_some_and(|h| heading(h) == "what to quote")
}

/// Whether a table's rows are the sheet to quote come back, with its Price column (call 389): a price list before it is
/// a prior estimate, though its Quantity and Work columns are a prior estimate's headings too.
pub fn quote_sheet_headings(rows: &[Vec<String>]) -> bool {
    columns(rows, &PRICE_COLUMNS, &PRICE_NEEDED).is_some_and(|c| is_quote_sheet(rows, &c))
}

/// The headings this table's reader needs, whole: a table is read as this kind when a row among its first has them all.
pub(super) const PRICE_NEEDED: [&str; 2] = ["material", "price"];

/// Whether a table's rows have the headings a price list's reader needs. The reader's own test, run without reading the rows in.
pub fn prices_headings(rows: &[Vec<String>]) -> bool {
    columns(rows, &PRICE_COLUMNS, &PRICE_NEEDED).is_some()
}
