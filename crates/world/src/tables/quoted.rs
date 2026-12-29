//! A yard's own sheet come back with a price on what the job has no material for (call 542, contract 542S): the sheet asks a
//! price on every row, so every row of it is taken. Where the lines of a row are priced each on its own and the price list has
//! nothing of that name, the yard's price goes on the price list as that yard's quote, for those lines: ours stays as it is,
//! and a line that had no price takes the yard's, as it did (call 464 part D).
//!
//! Ours. BIMCraft reads no price list.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::super::*;
use super::*;
use crate::export::by_size::AskedLine;

/// Where the price of a material that is on the price list for a yard's quote of it alone is from.
const ON_ITS_LINES: &str = "each of its lines has its own price";

/// Whether a material is on the price list for the yards' quotes of it alone.
pub(super) fn quotes_alone(supply: &Supply) -> bool {
    supply.price.value.is_none() && supply.price.source == ON_ITS_LINES
}

/// What was read: each row dealt with and what became of it, and the prices that had none before them.
#[derive(Default)]
pub(super) struct Quoted {
    pub came_to: Vec<(usize, Fate)>,
    pub had_none: Vec<String>,
    /// How many of a yard's own earlier quotes are changed.
    pub changed: usize,
}

/// A row's price for one or more of the rows the job asks.
struct Priced {
    row: usize,
    /// The places of what it prices among the rows the job asks of its name.
    of: Vec<usize>,
    price: f64,
    status: Status,
    source: String,
    said: String,
}

/// Read the rows of the job's own sheet that a yard has priced and that no material of the price list stands for.
#[allow(clippy::too_many_arguments)]
pub(super) fn read(job: &mut Job, sent: &[Asked], rows: &[Vec<String>], list: &List, by_plain: &HashMap<String, String>, how: Option<&Entered>, refused: &HashMap<usize, String>, off: &HashMap<usize, String>, take_far: bool, out: &mut Brought) -> Result<Quoted, String> {
    let cols = list.cols;
    let mut done = Quoted::default();
    let Some(how) = how else { return Ok(done) };
    let note = rows[cols.row].iter().position(|c| heading(c) == "note");
    let quantity_at = rows[cols.row].iter().position(|c| heading(c) == "quantity");
    let number = |i: usize| row_number(list.numbers, i);
    // The names no material stands for, in the sheet's order, each with whose price a row is.
    let mut names: Vec<((String, String), Vec<usize>)> = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(cols.row + 1).filter(|(i, r)| !off.contains_key(i) && !cols.cell(r, "price").is_empty()) {
        let name = check::plain_name(cols.cell(row, "material"));
        let who = Some(cols.cell(row, "supplier")).filter(|w| !w.is_empty()).or(list.supplier).unwrap_or_default().to_string();
        let stands = by_plain.get(&name).is_some_and(|p| !job.find(p).and_then(|e| job.world.get::<Supply>(e)).is_some_and(quotes_alone));
        if who.is_empty() || stands || !sent.iter().any(|a| check::plain_name(&a.what) == name && a.lines.iter().all(|l| !l.of_a_material)) {
            continue;
        }
        match names.iter_mut().find(|n| n.0 == (name.clone(), who.clone())) {
            Some(n) => n.1.push(i),
            None => names.push(((name, who), vec![i])),
        }
    }
    let mut far_from_ours: Vec<String> = Vec::new();
    let mut put_on: HashMap<String, String> = HashMap::new();
    for ((name, who), its) in names {
        let all: Vec<&Asked> = sent.iter().filter(|a| check::plain_name(&a.what) == name).collect();
        let what = all[0].what.clone();
        let ours: Vec<&Asked> = all.iter().copied().filter(|a| same_unit(&a.unit, &all[0].unit)).collect();
        let by = ours[0].unit.clone();
        let called = |k: usize| if ours[k].size.is_empty() { what.clone() } else { format!("{what}, {}", ours[k].size) };
        let mut refuse = |i: usize, why: String, out: &mut Brought| {
            out.not_used.push((number(i), why));
            done.came_to.push((i, Fate::NotUsed));
        };
        let mut priced: Vec<Priced> = Vec::new();
        for i in its {
            let row = &rows[i];
            let unit = unit_as_written(cols.cell(row, "unit"));
            // A cell with no figure, or $0.00, is the list's reader's to refuse.
            let Ok((x, on_it)) = price_cell_by(cols.cell(row, "price"), &unit, true) else { continue };
            if x <= 0.0 {
                continue;
            }
            if let Some(why) = refused.get(&i) {
                refuse(i, why.clone(), out);
                continue;
            }
            let row_unit = if unit.is_empty() { by.clone() } else { unit };
            let priced_by = on_it.or_else(|| list.head_unit.map(str::to_string)).map(|u| unit_as_written(&u)).unwrap_or_else(|| row_unit.clone());
            let to = |x: f64, unit: &str| if same_unit(unit, &by) || units::counted_by(unit) && units::counted_by(&by) { Some(x) } else { units::price_by(x, unit, &by) };
            let (Some(_), Some(price)) = (to(1.0, &row_unit), to(x, &priced_by)) else {
                refuse(i, format!("{what}: priced by the {}; the job buys it by the {by}", if to(1.0, &row_unit).is_none() { &row_unit } else { &priced_by }), out);
                continue;
            };
            let on = note.and_then(|n| row.get(n)).and_then(|n| n.split(';').next()).map(str::trim).unwrap_or_default();
            let of = match its_rows(&ours, on) {
                Ok(of) => of,
                Err(why) => {
                    refuse(i, format!("{what}{why}"), out);
                    continue;
                }
            };
            let mut p = Priced { row: i, of, price, status: how.status, source: how.source.to_string(), said: String::new() };
            if !(same_unit(&priced_by, &by) || units::counted_by(&priced_by)) {
                p.said = format!("; {}", taken_as(x, &priced_by, price, &by));
                p.source.push_str(&format!(" ({})", dollars(x, &priced_by)));
            }
            if let Some(w) = list.theirs.get(&i) {
                p.said.push_str(&format!("; {}", w.said));
                p.source.push_str(&w.source);
                p.status = p.status.max(w.status);
            }
            priced.push(p);
        }
        // One row of the sheet at two prices: neither is taken (call 389 point 5).
        let twice: Vec<usize> = priced.iter().filter(|p| priced.iter().any(|q| q.of.iter().any(|k| p.of.contains(k)) && (q.price - p.price).abs() > 1e-9)).map(|p| p.row).collect();
        for p in priced.iter().filter(|p| twice.contains(&p.row)) {
            refuse(p.row, format!("{}: this list gives it two prices; neither was used", called(p.of[0])), out);
        }
        priced.retain(|p| !twice.contains(&p.row));
        // What that yard had for each, and what any yard had: a price far from its own is held (contract 410Y4 point 1).
        let held = by_plain.get(&name).or(put_on.get(&name)).and_then(|p| job.find(p)).and_then(|e| job.world.get::<Supply>(e)).cloned();
        let had = |who: &str, k: usize| -> Option<Val<f64>> {
            let s = held.as_ref()?;
            match s.sizes(Some(who)) {
                Some(sizes) => at_size(sizes, &ours[k].size).cloned(),
                None => s.quotes.get(who).cloned(),
            }
            .filter(|v| v.value.is_some())
        };
        priced.retain(|p| {
            let k = p.of[0];
            let Some((was, far)) = had(&who, k).and_then(|v| v.value).and_then(|was| Some((was, far_from(p.price, was)?))) else { return true };
            if take_far {
                out.notes.push(far_note(&called(k), p.price, was, &by, far));
                return true;
            }
            out.held.push(held_said(&called(k), p.price, was, &by, &format!("{who}'s"), far, Some(&(ours[k].as_written(), by.clone()))));
            done.came_to.push((p.row, Fate::Held));
            false
        });
        if priced.is_empty() {
            continue;
        }
        let at = |k: usize| priced.iter().find(|p| p.of.contains(&k));
        // The lines of a row that have no price take the yard's; one that is on two rows at two prices has no one price to take.
        let one_price = |l: &AskedLine| {
            let mut its = (0..ours.len()).filter(|k| ours[*k].lines.iter().any(|m| m.is(l))).map(|k| at(k).map(|p| p.price));
            let first = its.next().flatten();
            first.is_some() && its.all(|x| x == first)
        };
        let mut set_on: HashSet<(String, String)> = HashSet::new();
        for p in &priced {
            let lines: Vec<&AskedLine> = p.of.iter().flat_map(|k| &ours[*k].lines).collect();
            let prices: Vec<f64> = lines.iter().filter_map(|l| l.price).collect();
            let with_none: Vec<&&AskedLine> = lines.iter().filter(|l| l.price.is_none() && !l.of_the_thing && one_price(l)).collect();
            let new = Val { value: Some(p.price), unit: format!("$/{by}"), status: p.status, source: p.source.clone() };
            let same = with_none.is_empty() && p.of.iter().all(|k| had(&who, *k).is_some_and(|v| v == new));
            done.came_to.push((p.row, if same { Fate::Same } else { Fate::Set }));
            let its_name = if p.of.len() == 1 { called(p.of[0]) } else { format!("{what}, {}", ours[p.of[0]].size.split(", ").next().unwrap_or_default()) };
            let taken = if same { "" } else { PRICE_TAKEN };
            if let Some(theirs) = quantity_at.and_then(|at| rows[p.row].get(at)).map(|c| c.trim()) {
                let written = if p.of.len() == 1 { ours[p.of[0]].as_written() } else { crate::view::num(p.of.iter().map(|k| ours[*k].quantity).sum()) };
                if list_figure(theirs).ok().zip(list_figure(&written).ok()).is_some_and(|(a, b)| !by_size::as_sent(a, b)) {
                    out.notes.push(quantity_said(&its_name, theirs, cols.cell(&rows[p.row], "unit"), &written, &by) + taken);
                }
            }
            if same {
                continue;
            }
            done.changed += usize::from(had(&who, p.of[0]).is_some_and(|v| v.value != new.value));
            for l in &with_none {
                if set_on.insert((l.path.clone(), l.description.clone())) {
                    job.set_line_price(&l.path, &l.description, p.price, p.status, &format!("{who}'s price list: {}", p.source)).unwrap_or_else(|why| out.notes.push(format!("{its_name}: {why}")));
                }
            }
            let on = if lines.len() == 1 { "its line".to_string() } else { format!("its {} lines", lines.len()) };
            let dollars_at = dollars(p.price, &by);
            out.done.push(match with_none.len() {
                n if n == lines.len() => format!("{its_name}: {dollars_at}, set on {on}{}", p.said),
                0 => format!("{its_name}: {dollars_at}, {who}'s quote, set on {on}{}{}", if prices.is_empty() { "" } else { "; ours stays" }, p.said),
                n => format!("{its_name}: {dollars_at}, {who}'s quote, set on {on}; ours stays where it has one, and {n} with none {} it{}", if n == 1 { "takes" } else { "take" }, p.said),
            });
            if !prices.is_empty() && prices.iter().all(|x| far_from(p.price, *x).is_some()) {
                far_from_ours.push(format!("{its_name} {} (ours {})", dollars_at, dollars(prices[0], &by)));
            }
            let quoted_by_none = held.as_ref().is_none_or(|s| !s.quotes.keys().any(|q| s.quoted(q)));
            if prices.is_empty() && quoted_by_none {
                done.had_none.push(its_name);
            }
        }
        // On the price list as that yard's: one price where every row of the name is at one, and by size where they are not.
        let one = at(0).filter(|p| (0..ours.len()).all(|k| at(k).is_some_and(|q| (q.price - p.price).abs() < 1e-9)));
        let val = |p: &Priced| Val { value: Some(p.price), unit: format!("$/{by}"), status: p.status, source: p.source.clone() };
        let carried = one.is_none().then(|| Carried {
            sizes: (0..ours.len()).filter_map(|k| Some((ours[k].size.clone(), val(at(k)?)))).collect::<BTreeMap<_, _>>(),
            parts: ours.iter().map(|a| (a.size.clone(), a.quantity)).collect(),
            said: Vec::new(),
        });
        let mut put = |job: &mut Job| -> Result<(), String> {
            let path = match by_plain.get(&name).or(put_on.get(&name)).cloned() {
                Some(path) => path,
                None => {
                    let path = job.add_material_not_there(&what, &by)?;
                    job.put(&path, Supply::new(None, Val::unknown(&format!("$/{by}"), ON_ITS_LINES)))?;
                    put_on.insert(name.clone(), path.clone());
                    path
                }
            };
            let mut supply = job.find(&path).and_then(|e| job.world.get::<Supply>(e)).cloned().ok_or_else(|| format!("{path} has no price to set"))?;
            put_price(&mut supply, Some(&who), &val(one.unwrap_or(&priced[0])), carried.as_ref());
            check::supply(&path, Kind::Material, &supply)?;
            job.put(&path, supply)
        };
        put(job)?;
    }
    if !far_from_ours.is_empty() {
        let n = far_from_ours.len();
        out.notes.push(format!("{} {} twice our price or more, or half of it or less; check the unit: {}", crate::view::so_many(n, "quote"), if n == 1 { "is" } else { "are" }, first_ten(&far_from_ours)));
    }
    Ok(done)
}

/// Which of the rows the job asks of one name a row of the sheet is, by the size first in its Note; or why it is none.
fn its_rows(ours: &[&Asked], on: &str) -> Result<Vec<usize>, String> {
    let is = |a: &Asked| match old_size(on).filter(|_| a.opening) {
        Some(old) => by_size::plain_size(a.size.split(", ").next().unwrap_or_default()) == old,
        None => by_size::plain_size(&a.size) == by_size::plain_size(on),
    };
    let its: Vec<usize> = (0..ours.len()).filter(|k| is(ours[*k])).collect();
    if !its.is_empty() {
        return Ok(its);
    }
    // A window or a door by its width and height, however they are written, with nothing more said of it.
    if let Some((w, h)) = yard_size::width_and_height(on).filter(|_| ours[0].opening && !on.contains(',')) {
        let its: Vec<usize> = (0..ours.len()).filter(|k| yard_size::width_and_height(&ours[*k].size).is_some_and(|(x, y)| (x - w).abs() < 0.01 && (y - h).abs() < 0.01)).collect();
        if !its.is_empty() {
            return Ok(its);
        }
    }
    let a_size = by_size::size_on(on).is_some() || ours[0].opening && yard_size::width_and_height(on).is_some();
    match (ours.len(), a_size && !ours[0].size.is_empty()) {
        (_, true) => Err(format!(", {on}: the job has none of that size")),
        (1, false) => Ok(vec![0]),
        _ => Err(": its row does not say which size it is".to_string()),
    }
}
