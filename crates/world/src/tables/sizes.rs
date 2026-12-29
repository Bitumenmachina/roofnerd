//! The yard's sheet come back with windows and doors by their size (DECISIONS.md call 464 part D): the sheet asks for a
//! window unit on a row for each size it comes in, and a yard writes a price on each. One price on every size is the one
//! price of what is bought, and is read as it was before; two are each their own size's, and go on that size's lines as
//! the lines' own, for what is bought holds one price and not one a size.
//!
//! Ours. BIMCraft reads no price list.

use std::collections::HashSet;

use super::prices::{dollars, far_from, far_note, held_said, list_figure, price_cell, quantity_said, row_number, same_unit, Fate, PRICE_TAKEN};
use super::*;
use crate::names_out::{yard_rows_by_size, YardRow};

/// Whose prices a sheet brings, and how they are held.
pub(super) struct Sheet<'a> {
    pub rows: &'a [Vec<String>],
    pub cols: &'a Columns,
    pub numbers: Option<&'a [usize]>,
    pub supplier: Option<&'a str>,
    pub how: &'a Entered<'a>,
    pub take_far: bool,
}

/// What was read by size: the rows (by their place in the table) that are dealt with, and the prices that had none before.
/// `came_to` is what became of each of the rows.
#[derive(Default)]
pub(super) struct Read {
    pub rows: HashSet<usize>,
    pub had_none: Vec<String>,
    pub came_to: Vec<(usize, Fate)>,
}

/// A size as two are compared, however its marks were typed: `3' 0" × 4' 0"` is 3 0 x 4 0.
fn plain_size(text: &str) -> String {
    let spaced: String = text.to_lowercase().replace('×', " x ").chars().map(|c| if c.is_alphanumeric() || c == '/' { c } else { ' ' }).collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A cost line of a window or a door: its thing, its own words and the price it has.
struct Line {
    path: String,
    description: String,
    price: Option<f64>,
    status: Option<Status>,
}

/// One size of what is bought: its quantity and its lines.
struct Size {
    what: String,
    unit: String,
    size: String,
    quantity: f64,
    lines: Vec<Line>,
}

/// Read the rows of a sheet to quote that give the sizes of one thing prices of their own.
pub(super) fn by_size(job: &mut Job, sheet: &Sheet, out: &mut Brought) -> Read {
    let Sheet { rows, cols, numbers, .. } = *sheet;
    let mut read = Read::default();
    let Some(note) = rows[cols.row].iter().position(|c| heading(c) == "note") else { return read };
    // The size a row says it is of: the first part of its Note.
    let said = |row: &[String]| row.get(note).and_then(|n| n.split(';').next()).map(plain_size).unwrap_or_default();
    let is_size = |s: &str| s == "size not known" || s.split(' ').any(|w| w == "x") && s.starts_with(|c: char| c.is_ascii_digit());
    if !rows.iter().skip(cols.row + 1).any(|r| is_size(&said(r))) {
        return read;
    }
    let sizes: Vec<Size> = {
        let est = crate::view::estimate(job);
        yard_rows_by_size(job, &est)
            .into_iter()
            .filter_map(|YardRow { what, unit, size, lines }| {
                let quantity = lines.iter().filter_map(|l| l.priced.value).sum();
                Some(Size { what: check::plain_name(&what), unit, size: plain_size(&size?.0), quantity, lines: lines.iter().map(|l| Line { path: l.path.clone(), description: l.description.clone(), price: l.unit_cost.as_ref().and_then(|v| v.value), status: l.unit_cost.as_ref().map(|v| v.status) }).collect() })
            })
            .collect()
    };
    let mut names: Vec<String> = sizes.iter().map(|s| s.what.clone()).collect();
    names.dedup();
    for name in names {
        let ours: Vec<&Size> = sizes.iter().filter(|s| s.what == name).collect();
        // Its rows with a price that can be read, in the unit it is bought by; any other is the list's reader's to name.
        let priced: Vec<(usize, f64, String)> = rows
            .iter()
            .enumerate()
            .skip(cols.row + 1)
            .filter(|(_, r)| check::plain_name(cols.cell(r, "material")) == name && same_unit(cols.cell(r, "unit"), &ours[0].unit) && is_size(&said(r)))
            .filter_map(|(i, r)| {
                let (x, unit) = price_cell(cols.cell(r, "price")).ok()?;
                (x > 0.0 && unit.is_none_or(|u| same_unit(&u, &ours[0].unit))).then(|| (i, x, said(r)))
            })
            .collect();
        let Some(first) = priced.first().map(|p| p.1) else { continue };
        let known = |size: &str| ours.iter().any(|s| s.size == size);
        // Lines that already hold a price for each size are priced by size again, at one price or not.
        let mut held = ours.iter().flat_map(|s| &s.lines).filter_map(|l| l.price);
        let held_apart = held.next().is_some_and(|x| held.any(|y| (x - y).abs() > 1e-9));
        let one_price = !held_apart && priced.iter().all(|p| (p.1 - first).abs() < 1e-9 && known(&p.2)) && ours.iter().all(|s| priced.iter().any(|p| p.2 == s.size));
        if one_price {
            continue;
        }
        for (i, price, size) in &priced {
            read.rows.insert(*i);
            let row = &rows[*i];
            let number = row_number(numbers, *i);
            let written = row.get(note).and_then(|n| n.split(';').next()).unwrap_or_default().trim();
            let called = format!("{}, {written}", cols.cell(row, "material"));
            let Some(ours) = ours.iter().find(|s| s.size == *size) else {
                out.not_used.push((number, format!("{called}: the job has none of that size")));
                read.came_to.push((*i, Fate::NotUsed));
                continue;
            };
            if priced.iter().any(|p| p.2 == *size && (p.1 - price).abs() > 1e-9) {
                out.not_used.push((number, format!("{called}: this list gives that size two prices; neither was used")));
                read.came_to.push((*i, Fate::NotUsed));
                continue;
            }
            let (held, same) = (out.held.len(), out.same);
            match set(job, ours, *price, &called, row, sheet, out) {
                Ok(none_before) => {
                    read.had_none.extend(none_before.then(|| called.clone()));
                    read.came_to.push((*i, if out.held.len() > held { Fate::Held } else if out.same > same { Fate::Same } else { Fate::Set }));
                }
                Err(why) => {
                    out.not_used.push((number, why));
                    read.came_to.push((*i, Fate::NotUsed));
                }
            }
        }
    }
    read
}

/// One size's price put on its lines, as a price typed on each is (call 385: a line made of a material holds its own from
/// then on). A yard's price, where the sheet is said to be one's, is taken only where the lines have none: a line has no
/// place for a second yard's.
fn set(job: &mut Job, size: &Size, price: f64, called: &str, row: &[String], sheet: &Sheet, out: &mut Brought) -> Result<bool, String> {
    let mut held: Vec<f64> = Vec::new();
    for x in size.lines.iter().filter_map(|l| l.price) {
        if !held.iter().any(|h| (h - x).abs() < 1e-9) {
            held.push(x);
        }
    }
    let at = dollars(price, &size.unit);
    if let (Some(yard), Some(x)) = (sheet.supplier, held.first()) {
        if held.len() > 1 || (x - price).abs() > 1e-9 {
            return Err(format!("{called}: its lines have a price ({}); {yard}'s {at} is not set over it", dollars(*x, &size.unit)));
        }
    }
    match held.as_slice() {
        [] => {}
        [x] => {
            if let Some(far) = far_from(price, *x) {
                if !sheet.take_far {
                    out.held.push(held_said(called, price, *x, &size.unit, "the job's", far, Some(&(crate::view::num(size.quantity), size.unit.clone()))));
                    return Ok(false);
                }
                out.notes.push(far_note(called, price, *x, &size.unit, far));
            }
        }
        _ => return Err(format!("{called}: its {} lines hold {} prices: not set; price each line", size.lines.len(), held.len())),
    }
    // The same sheet twice: a size that has its own price already, at this one and as sure, is as it was.
    let all_priced = size.lines.iter().all(|l| l.price.is_some_and(|x| (x - price).abs() < 1e-9) && l.status == Some(sheet.how.status));
    if all_priced && size.lines.iter().all(|l| job.line_made_of(&l.path, Some(&l.description)).is_none()) {
        out.same += 1;
        return Ok(false);
    }
    let source = match sheet.supplier {
        Some(yard) => format!("{yard}'s price list: {}", sheet.how.source),
        None => sheet.how.source.to_string(),
    };
    let of_the_thing = |job: &mut Job, l: &Line| job.find(&l.path).and_then(|e| job.world.get::<crate::Cost>(e)).is_some_and(|c| c.lines.iter().any(|x| x.description == l.description && x.of_material));
    if size.lines.iter().any(|l| of_the_thing(job, l)) {
        return Err(format!("{called}: a line of it is priced as what the thing is made of, which has one price: not set by size"));
    }
    let mut own: Vec<String> = Vec::new();
    for l in &size.lines {
        if let Some(m) = job.line_made_of(&l.path, Some(&l.description)).filter(|m| !own.contains(m)) {
            own.push(m);
        }
        job.set_line_price(&l.path, &l.description, price, sheet.how.status, &source)?;
    }
    let lines = if size.lines.len() == 1 { "its line".to_string() } else { format!("its {} lines", size.lines.len()) };
    let own = if own.is_empty() { String::new() } else { format!("; priced by its size, no longer as {}", own.join(", ")) };
    out.done.push(format!("{called}: {at}, set on {lines}{own}"));
    // The quantity the yard changed: the job's stands, and the price is taken (call 417).
    let theirs = sheet.rows[sheet.cols.row].iter().position(|c| heading(c) == "quantity").and_then(|at| row.get(at)).and_then(|c| list_figure(c).ok());
    if let Some(theirs) = theirs.filter(|q| (q - size.quantity).abs() > 1e-9) {
        out.notes.push(quantity_said(called, &crate::view::num(theirs), &size.unit, &crate::view::num(size.quantity), &size.unit) + PRICE_TAKEN);
    }
    Ok(held.is_empty())
}
