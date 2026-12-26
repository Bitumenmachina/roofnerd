use super::*;
use crate::export::by_size::{self, Asked};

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
        return Err(format!("\"{}\" has a comma that does not part thousands; if it is the decimal mark, write a point (9.05)", text.trim()));
    }
    // A price is dollars and cents, as written: 1e3 is a way of writing a figure that nobody writes a price in (call 213 point 10).
    let x: f64 = if t.contains(['e', 'E']) { None } else { t.replace(',', "").parse().ok() }.ok_or_else(|| format!("\"{}\" is not a figure", text.trim()))?;
    if !x.is_finite() {
        return Err(format!("\"{}\" is not a figure", text.trim()));
    }
    Ok(x)
}

/// The job's price list as rows: its headings, then for each material its own price and
/// how it is ordered, then each supplier's price for it.
pub fn prices_out(job: &mut Job) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = vec![PRICE_HEADINGS.iter().map(|h| h.to_string()).collect()];
    for e in job.order.clone() {
        let (Some(node), Some(supply)) = (job.world.get::<Node>(e), job.world.get::<Supply>(e)) else { continue };
        let by = supply.price.unit.trim_start_matches("$/").to_string();
        let priced = |v: &Val<f64>, supplier: &str| -> Vec<String> { vec![node.name.clone(), by.clone(), v.value.map(exact).unwrap_or_default(), supplier.to_string(), status_said(v.status).to_string(), v.source.clone()] };
        let mut own = priced(&supply.price, "");
        if let Some(o) = &supply.order {
            own.push(format!("{} {}", o.factor.value.map(exact).unwrap_or_else(|| "unknown".to_string()), o.factor.unit));
            own.push(if o.round_up { "yes" } else { "no" }.to_string());
            own.push(status_said(o.factor.status).to_string());
            own.push(o.factor.source.clone());
        }
        rows.push(own);
        for (supplier, quote) in &supply.quotes {
            rows.push(priced(quote, supplier));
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

/// Bring a price list in. `supplier` says whose prices these are when the table has no
/// column for it (none: the job's own). `how` is whoever brings the list in saying how
/// sure its prices are and where they came from: it stands over the list's own columns
/// for that, and the result says so. With no `how`, the list's own columns are read; a
/// list that has neither is refused. With `add`, a row for a material the job does not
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
    }
    if !cols.has("unit") {
        return Err("the price list has no column for what each thing is bought by (Unit, UOM or Bought by): a price is for a unit, and this cannot tell a pound from a sheet".into());
    }
    // What the person bringing the list in says of it stands over what the list says of
    // itself: a supplier's flyer that calls its own prices Known does not make them so.
    let overruled = how.is_some() && cols.has("status") && cols.has("source");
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
        let job_quantity: std::collections::HashMap<(String, String), (String, String)> = if quote_sheet && quantity_at.is_some() {
            yard_quantities(job)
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
        let mut had_none = 0usize;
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
            q.iter(&job.world).filter(|sup| sup.quotes.get(s).is_some_and(|v| v.value.is_some())).count()
        }).unwrap_or(0);
        let mut changed_quotes = 0usize;
        // Materials not quoted, on however many rows, that already hold that supplier's price (call 390, Y3).
        let mut earlier_stands: std::collections::HashSet<String> = std::collections::HashSet::new();
        if overruled {
            let how = how.as_ref().expect("overruled only with a how");
            out.notes.push(format!("the list's own columns for how sure each price is and where it came from were not read: every price is {}, {}, as you said", status_said(how.status), how.source));
        }
        // What each row of this list has priced so far: a thing priced twice at two
        // prices is not taken a second time.
        let mut priced: Vec<(String, Option<String>, usize, Option<f64>)> = Vec::new();
        // Windows and doors priced by their size on the sheet to quote: read apart, and no row below (call 464 part D). Then
        // framing lumber and sheets, whose sizes come to one price a material (contract 469Y2).
        let list = List { cols: &cols, numbers, unsaved, head_unit: head_unit.as_deref(), supplier };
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
        had_none += sized.had_none;
        let mut rows = rows.to_vec();
        let by_size = if quote_sheet { materials_by_size(job, &mut rows, &list, &by_plain, &sized.rows, &as_quotes, how.as_ref().map(|h| h.source).unwrap_or_default(), &mut out) } else { Default::default() };
        let rows = &rows[..];
        let read_apart = |i: usize| sized.rows.contains(&i) || by_size.taken.contains(&i);
        // Rows of the sheet to quote that the yard left empty: not quoted, and nothing is set for them (call 389 point 2).
        let mut not_quoted = 0usize;
        // Rows that are the job's own price come back under a supplier's name, unchanged (call 389 point 3).
        let mut ours = 0usize;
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
            .map(|row| {
                if supplier.is_none() || !cols.has("status") || !cols.has("source") || !cols.cell(row, "supplier").is_empty() {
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
        let (mut taken, mut new_here) = (sized.set, 0usize);
        let mut two_prices: std::collections::HashMap<(String, Option<String>, String), Vec<(usize, Option<f64>)>> = std::collections::HashMap::new();
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1) {
            let typed = cols.cell(row, "price");
            if cols.cell(row, "material").is_empty() || (quote_sheet && typed.is_empty()) || read_apart(i) {
                continue;
            }
            if !typed.is_empty() && keyed[i].1.is_none() {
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
        for (i, row) in rows.iter().enumerate().skip(cols.row + 1).filter(|(i, _)| !read_apart(*i)) {
            let number = row_number(numbers, i);
            let mut skip = |why: String| out.not_used.push((number, why));
            let name = cols.cell(row, "material");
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
                if let Some(s) = supplier {
                    if by_plain.get(&check::plain_name(name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).is_some_and(|sup| sup.quotes.get(s).is_some_and(|v| v.value.is_some())) {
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
                (how.status, how.source.to_string())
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
            if price == Some(0.0) && (!own_words || retyped) && !by_hand {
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
            // Prices by size: the one the job carries says so, and names each (contract 469Y2).
            let carried = by_size.carried.get(&i);
            if let Some(c) = carried {
                source = c.source.clone();
                converted = Some(format!("{} by size, carried by quantity", crate::view::so_many(c.prices, "price")));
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
                        had_none += usize::from(none);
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
            if let (None, Some(x), None, false) = (by_plain.get(&plain), price, &whose, add) {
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
                        out.notes.extend(by_size.changed.get(&i).into_iter().flatten().cloned());
                        taken += 1;
                        had_none += usize::from(none_before);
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
                    skip(format!("the job has no material called {name:?}"));
                    continue;
                }
            };
            let e = job.find(&path).ok_or_else(|| format!("no element {path}"))?;
            let known = job.world.get::<Node>(e).map(|n| n.name.clone()).unwrap_or_default();
            // An item with no price yet takes its first: it is its own entry in the price list (call 196).
            if job.world.get::<Supply>(e).is_none() && job.world.get::<crate::Item>(e).is_some() {
                job.world.entity_mut(e).insert(Supply { order: None, price: Val::unknown(&format!("$/{row_unit}"), "no price entered"), quotes: Default::default() });
            }
            let mut supply = job.world.get::<Supply>(e).cloned().ok_or_else(|| format!("{path} has no price to set"))?;
            let by = supply.price.unit.trim_start_matches("$/").to_string();
            if !to_unit(&by, &mut unit, &mut price, &mut source) {
                skip(format!("{name}: priced by the {unit}; the job buys {known} by the {by}{}", units::takes_by_the_square(&by, supply.order.as_ref())));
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
            let mut changed = was.as_ref() != Some(&new);
            // A price far from the one it replaces is held, not set (contract 410Y4 point 1), unless the estimator said to take
            // it (`take_far`); taken, it is said (call 410 point 4). It is compared with the supplier's own earlier quote, else
            // the job's price; where neither is there, the middle of the other yards' quotes (point 2). A row's total typed
            // as its price (within $1.00 of its quantity times that price, and not within $1.00 of that price) is said as
            // that; a price twice it or more, or half of it or less, as that (contract 410Y2 points 1 and 2).
            let replaced = match &whose {
                None => supply.price.value,
                Some(s) => supply.quotes.get(s).and_then(|v| v.value).or(supply.price.value),
            };
            let compared: Option<(f64, String)> = match (&whose, replaced) {
                (Some(s), Some(r)) if supply.quotes.get(s).and_then(|v| v.value).is_some() => Some((r, "its earlier".to_string())),
                (_, Some(r)) => Some((r, "the job's".to_string())),
                (_, None) => {
                    let mut theirs: Vec<f64> = supply.quotes.iter().filter(|(k, _)| Some(*k) != whose.as_ref()).filter_map(|(_, v)| v.value).collect();
                    theirs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                    let n = theirs.len();
                    (n > 0).then(|| (if n % 2 == 1 { theirs[n / 2] } else { (theirs[n / 2 - 1] + theirs[n / 2]) / 2.0 }, "the yards'".to_string()))
                }
            };
            let far_by = match (compared.as_ref(), price) {
                (Some((c, _)), Some(x)) if !by_hand => far_from(x, *c),
                _ => None,
            };
            if let (Some(far), Some((c, label)), Some(x), false) = (far_by, compared.as_ref(), price, take_far) {
                let q = match by_size.changed.contains_key(&i) {
                    _ if carried.is_some() || by_size.quantities_differ.contains(&i) => None,
                    true => sized_row(row),
                    false => quantity_for(job, &mut yard_quantity, name, &unit).or_else(|| sized_row(row)),
                };
                let whom = whose.as_ref().map(|s| format!("{known} from {s}")).unwrap_or_else(|| known.clone());
                out.held.push(with(held_said(&whom, x, *c, &by, label, far, q.as_ref()), &converted));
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
            let said = |v: &Val<f64>| v.value.map(|x| dollars(x, &by)).unwrap_or_else(|| "no price".to_string());
            let mut what = match (&whose, &was) {
                (None, Some(old)) if old.value.is_none() => format!("{known}: {}", said(&new)),
                (None, Some(old)) => format!("{known}: {} becomes {}", said(old), said(&new)),
                (Some(s), Some(old)) => format!("{known} from {s}: {} becomes {}", said(old), said(&new)),
                (Some(s), None) => format!("{known} from {s}: {}, which {s} had not quoted", said(&new)),
                (None, None) => format!("{known}: {}", said(&new)),
            };
            if was.as_ref().is_some_and(|old| old.value == new.value && old != &new) {
                let from = whose.as_ref().map(|s| format!(" from {s}")).unwrap_or_default();
                // Where how sure is as it was, only where it came from changed, and that alone is said (call 390, Y5).
                what = if was.as_ref().is_some_and(|old| old.status == new.status) { format!("{known}{from}: {} still, where from now {source}", said(&new)) } else { format!("{known}{from}: {} still, now {} ({})", said(&new), status_said(status), source) };
            }
            what = match (carried, price) {
                (Some(c), Some(x)) => format!("{known}{}: {} by size; {} carried", whose.as_ref().map(|s| format!(" from {s}")).unwrap_or_default(), crate::view::so_many(c.prices, "price"), dollars(x, &by)),
                _ => with(what, &converted),
            };
            // A price of the named supplier's that the job held, changed by this list (call 390, Y2).
            let quote_changed = whose.is_some() && whose.as_deref() == supplier && was.as_ref().is_some_and(|old| old.value.is_some() && old.value != new.value);
            match &whose {
                None => supply.price = new,
                Some(s) => {
                    // Call 108: a supplier's price is the job's too where the job has
                    // none: an estimator who brings in one supplier's list is pricing
                    // the job with it (J25A-12: a list named as Supplier A's priced
                    // nothing, since only a list with no supplier's name set the price
                    // a line is priced by). A price the job has is not written over;
                    // the quote stands beside it.
                    if supply.price.value.is_none() && new.value.is_some() && !no_price.contains(&check::plain_name(name)) {
                        supply.price = Val { value: new.value, unit: new.unit.clone(), status: new.status, source: format!("{s}'s price list: {}", new.source.strip_prefix(&format!("{s}: ")).unwrap_or(&new.source)) };
                        what.push_str(&format!("; the job had no price for it and takes {s}'s"));
                        changed = true;
                    }
                    supply.quotes.insert(s.clone(), new);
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
                had_none += 1;
            }
            // The quantity the yard changed: the job's stands, and the price is taken (call 417); of a material of more than one
            // size, each row's against its own size's (contract 469Y2).
            out.notes.extend(by_size.changed.get(&i).into_iter().flatten().cloned());
            if let (Some(at), Some((ours, our_unit)), false) = (quantity_at, job_quantity.get(&(check::plain_name(name), list_unit(&unit).to_lowercase())), by_size.changed.contains_key(&i)) {
                let theirs = row.get(at).map(|c| c.trim()).unwrap_or("");
                if let (Ok(a), Ok(b)) = (list_figure(theirs), list_figure(ours)) {
                    if !crate::export::by_size::as_sent(a, b) {
                        let as_written = cols.cell(row, "unit");
                        out.notes.push(quantity_said(&known, theirs, as_written, ours, our_unit));
                    }
                }
            }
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
        if had_none > 0 && !by_hand {
            out.notes.push(if had_none == 1 { "1 price had none before it: nothing to check it against".to_string() } else { format!("{had_none} prices had none before them: nothing to check them against") });
        }
        if not_quoted > 0 {
            let them = if not_quoted == 1 { "it" } else { "them" };
            out.notes.push(match supplier {
                Some(s) => format!("{} {s} did not quote: nothing is set for {them}", crate::view::so_many(not_quoted, "row")),
                None => format!("{} {} no price: nothing is set for {them}", crate::view::so_many(not_quoted, "row"), if not_quoted == 1 { "has" } else { "have" }),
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
        // Only what this list names: the job's price for it as it now stands (what a
        // line with no price takes), and what this list says (what a line that has a
        // price is set against). A list brought in said nothing of, and did nothing
        // to, the lines named as some other list's items.
        let prices: std::collections::HashMap<String, (Val<f64>, Option<f64>)> = by_plain
            .iter()
            .filter_map(|(plain, path)| {
                let listed = priced.iter().find(|(p, _, _, _)| p == path)?.3;
                job.find(path).and_then(|e| job.world.get::<Supply>(e)).map(|s| (plain.clone(), (s.price.clone(), listed)))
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
                let Some((price, listed)) = prices.get(&check::plain_name(&l.description)) else { continue };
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
        out.counts = Some(super::RowCounts { one: "price", many: "prices", done: "set", taken, no_price: not_quoted + ours + if quote_sheet { under_other } else { 0 }, new: new_here, named: took.len() });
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
            let was = supply.and_then(|s| if who.is_empty() { Some(s.price.clone()) } else { quote(s, &who) });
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

/// A held row, as it is said (contract 410Y4 point 1): `Stud, 2x6: $6,500.00/EA is 949 times the job's $6.85/EA`, or `1/12
/// of`, `40% of`; and where the price over the row's quantity on the job's yard's sheet is within a tenth of the price it is
/// compared with, `; it reads like the row's total (389 x $7.54)`.
pub(super) fn held_said(whom: &str, x: f64, c: f64, by: &str, label: &str, far: Far, quantity: Option<&(String, String)>) -> String {
    let how = if far == Far::Up { format!("{} times", times_said(x / c)) } else { part_said(c / x) };
    let mut said = format!("{whom}: {} is {how} {label} {}", dollars(x, by), dollars(c, by));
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
fn yard_quantities(job: &mut Job) -> std::collections::HashMap<(String, String), (String, String)> {
    let mut of: std::collections::HashMap<(String, String), Option<Asked>> = std::collections::HashMap::new();
    for a in by_size::asked(job) {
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
    unsaved: &'a [(usize, usize)],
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
            changed.push((i, quantity_said(&format!("{}, {}", cols.cell(row, "material"), old.unwrap_or_default()), theirs.trim(), cols.cell(row, "unit"), &crate::view::num(all), &its[0].unit)));
        }
    }
    let (held, not_used) = (out.held.len(), out.not_used.len());
    let mut done = read(job, &as_now, Some(&number), out);
    done.rows = done.rows.into_iter().map(|i| place[i]).collect();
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

/// A quantity the yard changed, as it is said (call 417).
fn quantity_said(called: &str, theirs: &str, their_unit: &str, ours: &str, our_unit: &str) -> String {
    format!("{called}: the sheet says {theirs} {}; the job has {ours} {our_unit}: the quantity is the job's; the price is taken", if their_unit.is_empty() { our_unit } else { their_unit })
}

/// Prices by size that the job carries as one.
struct Carried {
    /// How many prices they are.
    prices: usize,
    /// Whose, and each size's.
    source: String,
}

/// The rows of materials the sheet asks for by size, read (contract 469Y2): each by its place in the list.
#[derive(Default)]
struct BySize {
    /// Dealt with, and no row of the list's reader's.
    taken: std::collections::HashSet<usize>,
    /// The one row a material's prices by size are read from, their average on it.
    carried: std::collections::HashMap<usize, Carried>,
    /// The one row a material of more than one size is read from: the quantities the yard changed on any of its rows.
    changed: std::collections::HashMap<usize, Vec<String>>,
    /// Of those rows, the ones whose sizes are not all of one quantity: one price on them all is no row's total.
    quantities_differ: std::collections::HashSet<usize>,
}

/// Framing lumber and sheets on a row for each size, as the job holds them: one price a material (the lead's rule, call 495
/// ruling 7). One price on every size is that price. More than one come in as their average by the job's own quantity of each
/// size, to four places, and only where every size is quoted: nothing is filled in. A material whose rows say no size, as on a
/// sheet written before they did, is left to the list's reader, by its name.
fn materials_by_size(job: &mut Job, rows: &mut [Vec<String>], list: &List, by_plain: &std::collections::HashMap<String, String>, dealt_with: &std::collections::HashSet<usize>, as_quotes: &std::collections::HashSet<String>, source: &str, out: &mut Brought) -> BySize {
    let cols = list.cols;
    let mut read = BySize::default();
    let head = &rows[cols.row];
    let (Some(note), Some(&price_at)) = (head.iter().position(|c| heading(c) == "note"), cols.at.get("price")) else { return read };
    let quantity_at = head.iter().position(|c| heading(c) == "quantity");
    // The materials with a price on a row, in the list's order.
    let mut names: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(cols.row + 1).filter(|(_, r)| !cols.cell(r, "material").is_empty()) {
        let name = check::plain_name(cols.cell(row, "material"));
        match names.iter_mut().find(|n| n.0 == name) {
            Some(n) => n.1.push(i),
            None => names.push((name, vec![i])),
        }
    }
    names.retain(|(_, its)| its.iter().any(|i| !cols.cell(&rows[*i], "price").is_empty()) && its.iter().all(|i| cols.cell(&rows[*i], "supplier").is_empty()));
    if names.is_empty() {
        return read;
    }
    let asked = by_size::asked(job);
    let bare = |x: f64| dollars(x, "").trim_end_matches('/').to_string();
    for (name, its) in names {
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
        let quoted = |i: usize| !cols.cell(&rows[i], "price").is_empty();
        let what = cols.cell(&rows[its[0]], "material").to_string();
        let number = |i: usize| row_number(list.numbers, i);
        // What the yard changed of the quantities, each on its own row.
        let changed = |its: &[usize]| -> Vec<String> {
            let of = |i: usize| {
                let (its, theirs) = (ours_of(i), rows[i].get(quantity_at?)?.trim());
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
        let Some(&first) = priced.first() else { continue };
        if ours.len() == 1 {
            continue;
        }
        // Each row's price by the unit the job buys the material by; None where the reader will refuse it, and say why.
        let by = by_plain.get(&name).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).map(|s| s.price.unit.trim_start_matches("$/").to_string()).unwrap_or_else(|| ours[0].unit.clone());
        let at = |i: usize| -> Option<f64> {
            let (typed, unit) = (cols.cell(&rows[i], "price"), cols.cell(&rows[i], "unit"));
            let (x, on_it) = price_cell_by(typed, &unit_as_written(unit), true).ok()?;
            let row_unit = if unit.is_empty() { by.clone() } else { unit_as_written(unit) };
            let priced_by = on_it.or_else(|| list.head_unit.map(str::to_string)).map(|u| unit_as_written(&u)).unwrap_or_else(|| row_unit.clone());
            let to = |x: f64, unit: &str| if same_unit(unit, &by) { Some(x) } else { units::price_by(x, unit, &by) };
            to(1.0, &row_unit)?;
            to(x, &priced_by).filter(|x| *x > 0.0)
        };
        // No row of it can be read: the reader says why, once for the rows that are typed alike.
        if priced.iter().all(|i| at(*i).is_none()) {
            let typed = |i: usize| (cols.cell(&rows[i], "price"), cols.cell(&rows[i], "unit"));
            read.taken.extend(priced.iter().enumerate().filter(|(n, i)| priced[..*n].iter().any(|j| typed(*j) == typed(**i))).map(|(_, i)| *i));
            continue;
        }
        let mut prices: Vec<Option<f64>> = Vec::new();
        let mut without: Vec<String> = Vec::new();
        for (k, a) in ours.iter().enumerate() {
            let theirs: Vec<usize> = priced.iter().copied().filter(|i| ours_of(*i).contains(&k)).collect();
            let each: Vec<Option<f64>> = theirs.iter().map(|i| at(*i)).collect();
            let size = if a.size.is_empty() { "the row with no size" } else { &a.size };
            let one = each.first().copied().flatten().filter(|x| each.iter().all(|y| y.is_some_and(|y| (y - x).abs() < 1e-9)));
            if one.is_none() {
                let unsaved = its.iter().any(|i| ours_of(*i).contains(&k) && list.unsaved.contains(&(number(*i), price_at)));
                without.push(format!("{size} not {}", if theirs.is_empty() && !unsaved { "quoted" } else { "read" }));
                if each.len() > 1 && each.iter().all(Option::is_some) {
                    out.not_used.push((number(theirs[0]), format!("{what}, {size}: this list gives that size two prices; neither was used")));
                }
            }
            prices.push(one);
        }
        if !without.is_empty() {
            let blank = its.iter().copied().find(|i| !quoted(*i) && !ours_of(*i).is_empty()).unwrap_or(first);
            // "9'-0" wall and 10'-0" wall not quoted", the two reasons apart.
            let of = |why: &str| {
                let sizes: Vec<&str> = without.iter().filter_map(|w| w.strip_suffix(why)).collect();
                let (last, before) = sizes.split_last()?;
                Some(if before.is_empty() { format!("{last}{why}") } else { format!("{} and {last}{why}", before.join(", ")) })
            };
            let said: Vec<String> = [" not quoted", " not read"].into_iter().filter_map(of).collect();
            // What a named yard did price is kept as its quote, each size's in where it is from, with no one price of it: no
            // line is worked at it. A whole quote of that yard's from before stands.
            let theirs: Vec<String> = ours.iter().zip(&prices).filter_map(|(a, x)| x.map(|x| format!("{} {}", if a.size.is_empty() { "size not said" } else { &a.size }, bare(x)))).collect();
            let mut kept = String::new();
            let e = by_plain.get(&name).and_then(|p| job.find(p));
            if let (Some(yard), Some(e), false) = (list.supplier, e, theirs.is_empty()) {
                if let Some(mut supply) = job.world.get_mut::<Supply>(e) {
                    if supply.quotes.get(yard).is_none_or(|q| q.value.is_none()) {
                        let unit = supply.price.unit.clone();
                        supply.quotes.insert(yard.to_string(), Val::unknown(&unit, &format!("{yard}: {}; {}; {source}", theirs.join(", "), said.join("; "))));
                        kept = format!("; {yard}'s {} is kept as its quote", theirs.join(", "));
                    }
                }
            }
            out.not_used.push((number(blank), format!("{what}: {}: nothing is set for it{kept}", said.join("; "))));
            read.taken.extend(priced.iter().copied().filter(|i| at(*i).is_some()));
            continue;
        }
        let prices: Vec<f64> = prices.into_iter().flatten().collect();
        read.changed.insert(first, changed(&priced));
        read.taken.extend(priced.iter().copied().filter(|i| *i != first));
        let mut apart: Vec<f64> = Vec::new();
        for x in &prices {
            if !apart.iter().any(|y| (x - y).abs() < 1e-9) {
                apart.push(*x);
            }
        }
        if apart.len() == 1 {
            if ours.iter().any(|a| (a.quantity - ours[0].quantity).abs() > 1e-9) {
                read.quantities_differ.insert(first);
            }
            continue;
        }
        // One size at more than three times another's: taken as it is typed, and asked about (the lead's ruling on 469Y2).
        let low = (0..prices.len()).min_by(|a, b| prices[*a].total_cmp(&prices[*b])).unwrap_or(0);
        let far: Vec<usize> = (0..prices.len()).filter(|k| prices[*k] > 3.0 * prices[low] + 1e-9).collect();
        if !far.is_empty() {
            let of = |k: usize| format!("{} at {}", ours[k].size, dollars(prices[k], &by));
            let at: Vec<String> = far.iter().map(|k| format!("row {}: {what}, {}", priced.iter().copied().find(|i| ours_of(*i).contains(k)).map(number).unwrap_or_default(), of(*k))).collect();
            out.notes.push(format!("{} is over 3 times {}: was a row's total typed?", at.join("; "), of(low)));
        }
        let (dollars_in_all, quantity) = ours.iter().zip(&prices).fold((0.0, 0.0), |(d, q), (a, x)| (d + a.quantity * x, q + a.quantity));
        // To four places, the most a price is held to: the yard's rows are the money (the lead's ruling on 469Y2).
        let average = (dollars_in_all / quantity * 10000.0 + 1e-7).round() / 10000.0;
        let each: Vec<String> = ours.iter().zip(&prices).map(|(a, x)| format!("{} {}", if a.size.is_empty() { "size not said" } else { &a.size }, bare(*x))).collect();
        let each = format!("{}; the average of {} sizes, carried by quantity", each.join(", "), ours.len());
        let source = match list.supplier {
            Some(yard) => format!("{yard}: {each}; {source}"),
            None => format!("{source}: {each}"),
        };
        let row = &mut rows[first];
        let mut set = |at: Option<usize>, to: String| {
            if let Some(c) = at.and_then(|at| row.get_mut(at)) {
                *c = to;
            }
        };
        set(Some(price_at), format!("{average:.4}/{by}"));
        set(cols.at.get("unit").copied(), by.clone());
        // The quantity of one size is not the average's.
        set(quantity_at, String::new());
        read.carried.insert(first, Carried { prices: apart.len(), source });
    }
    read
}

/// The quantity the job's yard's sheet writes for a material in a unit, and that unit as it writes it: worked once for a
/// list, where a held row asks (`cache`), from the same sheet `export supplier` writes.
fn quantity_for(job: &mut Job, cache: &mut Option<std::collections::HashMap<(String, String), (String, String)>>, name: &str, unit: &str) -> Option<(String, String)> {
    if cache.is_none() {
        *cache = Some(yard_quantities(job));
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
