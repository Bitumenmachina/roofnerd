//! An assembly changed in the database workbook (call 461 point 3): what the tab says otherwise than the job has, said row
//! by row with before and after, and what is priced with it brought along. Where a figure was typed over in the workbook
//! and its "where from" was not, the figure is the estimator's own and says so: the words beside it were the old one's.
//!
//! What is priced with a changed assembly follows by call 199's rule for an assembly changed for another: a line that
//! still reads as the assembly wrote it takes what it writes now, and what a person entered on the thing stays and is
//! named. One field more than there: a waste, a price or an "ordered at" that is still the assembly's own follows too,
//! since it is the assembly's figure that was changed.

use super::assemblies::{self, line_out};
use super::*;
use crate::components::{Condition, Cost, CostLine, Recipe};
use crate::entered::{entered_on, Took};
use crate::{lines, view};

/// Where a figure typed in the job's own database workbook came from.
pub(crate) const WORKBOOK: &str = "the database workbook";

/// A figure that was typed in a database workbook, by the words it carries.
pub(super) fn from_the_workbook(source: &str) -> bool {
    source.trim() == WORKBOOK
}

/// A row of the Assemblies tab with what a person left out beside a figure filled in: how sure (Assumed where the row does
/// not say, or says Unknown beside a figure) and where from (the workbook). A row this program wrote has nothing to fill.
pub(super) fn blanks_filled(row: &[String], figures_at: usize) -> Vec<String> {
    let mut row = row.to_vec();
    let cell = |row: &[String], i: usize| row.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
    // Each figure's cell, its "how sure" and its "where from": stretch-out, waste, ordered at, unit cost, then the line's own.
    let mut at = vec![(10, 11, 12), (13, 14, 15), (17, 19, 20), (21, 22, 23)];
    at.extend((figures_at..row.len()).step_by(3).map(|i| (i, i + 1, i + 2)));
    for (figure, how, from) in at {
        let mut text = cell(&row, figure);
        if text.is_empty() {
            continue;
        }
        // "20%" is 20 in a column headed in percent, and Unknown is written with any capitals.
        if figure == 13 {
            text = text.trim_end_matches('%').trim().to_string();
        }
        if let (true, Some(rest)) = (figure < 21 && text.get(..7).is_some_and(|w| w.eq_ignore_ascii_case("unknown")), text.get(7..)) {
            text = format!("unknown{rest}");
        }
        row[figure] = text.clone();
        let value = text.split_once('=').map(|(_, v)| v.trim().to_string()).unwrap_or(text);
        let unknown = value.starts_with("unknown") || value.contains('?');
        if row.len() <= from {
            row.resize(from + 1, String::new());
        }
        let said = status_read(&row[how]);
        if unknown {
            row[how] = status_said(Status::Unknown).to_string();
        } else if row[how].trim().is_empty() || said == Some(Status::Unknown) {
            row[how] = status_said(Status::Assumed).to_string();
        }
        if row[from].trim().is_empty() {
            row[from] = WORKBOOK.to_string();
        }
    }
    row
}

/// A figure as the tab gives it, against the job's: typed over with the old words left beside it, it is from the
/// workbook; the figure the job has from the workbook already keeps saying so when the same workbook comes in again.
fn typed<T: PartialEq>(new: &mut Val<T>, old: Option<&Val<T>>, from: &str) {
    let Some(old) = old else { return };
    let same = new.value == old.value && new.unit == old.unit;
    if (same && old.source.trim() == from) || (!same && new.source == old.source) {
        new.source = from.to_string();
    }
}

/// The figures of an assembly as the tab writes it, each saying truly where it came from.
pub(super) fn owned(new: &mut Recipe, old: Option<&Recipe>) {
    let code = &mut new.cost.code;
    match (code.value.is_some(), code.status) {
        (true, Status::Unknown) => code.status = Status::Assumed,
        (false, _) => code.status = Status::Unknown,
        _ => {}
    }
    if let Some(old) = old {
        figures_owned(new, old, WORKBOOK);
    }
}

/// `owned`, for a file named (`from`): each figure typed over with the old one's words left beside it is from that file.
pub(super) fn figures_owned(new: &mut Recipe, old: &Recipe, from: &str) {
    typed(&mut new.cost.code, Some(&old.cost.code), from);
    for l in &mut new.cost.lines {
        let Some(o) = old.cost.lines.iter().find(|o| check::same_name(&o.description, &l.description)) else { continue };
        if let Some(v) = &mut l.stretch_out {
            typed(v, o.stretch_out.as_ref(), from);
        }
        if let Some(v) = &mut l.waste {
            typed(v, o.waste.as_ref(), from);
        }
        if let Some(v) = &mut l.order {
            typed(&mut v.factor, o.order.as_ref().map(|o| &o.factor), from);
        }
        if !CostLine::is_no_price_of_its_own(&l.unit_cost) {
            typed(&mut l.unit_cost, Some(&o.unit_cost), from);
        }
        for (name, v) in &mut l.inputs {
            typed(v, o.inputs.get(name), from);
        }
    }
}

/// What changing an assembly came to: how it is said, and how many of its rows are as they were.
pub(super) struct Done {
    pub said: String,
    pub same: usize,
}

fn or_nothing(cell: &str) -> &str {
    if cell.is_empty() { "nothing" } else { cell }
}

/// What a row says now that it did not, by the tab's own headings: "Waste % 10 becomes 20; where from now ...".
fn row_changes(old: &CostLine, new: &CostLine) -> Vec<String> {
    let (a, b) = (line_out(old, None), line_out(new, None));
    let mut out = Vec::new();
    // Each run of columns that is one figure: its value's columns, then how sure and where from. (0 is the first heading
    // after the assembly's own seven.)
    let groups: [(&[usize], Option<(usize, usize)>); 7] =
        [(&[0, 1, 2], None), (&[3], Some((4, 5))), (&[6], Some((7, 8))), (&[9, 10, 11], Some((12, 13))), (&[14], Some((15, 16))), (&[17, 18, 19], None), (&[20], None)];
    let said_how = |out: &mut Vec<String>, what: &str, was: (&str, &str), now: (&str, &str), moved: bool| {
        if now.0.is_empty() || was.0.is_empty() {
            return;
        }
        let named = if moved { String::new() } else { format!("{what}: ") };
        if was.0 != now.0 {
            out.push(format!("{named}how sure {} becomes {}", was.0, now.0));
        }
        if was.1 != now.1 {
            out.push(format!("{named}where from now {}", now.1));
        }
    };
    for (values, how) in groups {
        let before = out.len();
        for &i in values.iter().filter(|&&i| a[i] != b[i]) {
            out.push(format!("{} {} becomes {}", ASSEMBLY_HEADINGS[7 + i], or_nothing(&a[i]), or_nothing(&b[i])));
        }
        if let Some((sure, from)) = how {
            let moved = out.len() > before;
            said_how(&mut out, ASSEMBLY_HEADINGS[7 + values[0]], (&a[sure], &a[from]), (&b[sure], &b[from]), moved);
        }
    }
    let names: std::collections::BTreeSet<&String> = old.inputs.keys().chain(new.inputs.keys()).collect();
    for name in names {
        let said = |v: Option<&Val<units::Len>>| v.map(assemblies::length_out).unwrap_or_else(|| "nothing".to_string());
        let (was, now) = (old.inputs.get(name), new.inputs.get(name));
        let word = name.replace('_', " ");
        let moved = said(was) != said(now);
        if moved {
            out.push(format!("{word} {} becomes {}", said(was), said(now)));
        }
        if let (Some(w), Some(n)) = (was, now) {
            said_how(&mut out, &word, (status_said(w.status), &w.source), (status_said(n.status), &n.source), moved);
        }
    }
    out
}

/// What an assembly says now that it did not: each said, with the place among the new lines of the line it is of, and how
/// many lines are changed, added, taken out and the same.
#[derive(Default)]
pub(super) struct Differs {
    pub rows: Vec<(Option<usize>, String)>,
    changed: usize,
    added: usize,
    taken: usize,
    same: usize,
}

pub(super) fn differs(old: Option<&Recipe>, new: &Recipe) -> Differs {
    let empty = Recipe { applies_to: Vec::new(), cost: Cost { code: new.cost.code.clone(), lines: Vec::new() } };
    let old = old.unwrap_or(&empty);
    let of = |r: &Recipe, d: &str| r.cost.lines.iter().find(|l| check::same_name(&l.description, d)).cloned();
    let mut out = Differs::default();
    let on = |r: &Recipe| r.applies_to.iter().map(|k| assemblies::kind_said(*k)).collect::<Vec<_>>().join(", ");
    if on(old) != on(new) {
        out.rows.push((None, format!("Goes on {} becomes {}", or_nothing(&on(old)), on(new))));
    }
    if old.cost.code != new.cost.code {
        let code = |r: &Recipe| r.cost.code.value.as_ref().map(|c| format!("{} {}", c.code, c.title).trim().to_string()).unwrap_or_else(|| "nothing".to_string());
        out.rows.push((None, if code(old) != code(new) { format!("Cost code {} becomes {}", code(old), code(new)) } else { format!("Cost code {}: now {} ({})", code(new), status_said(new.cost.code.status), new.cost.code.source) }));
    }
    for (i, l) in new.cost.lines.iter().enumerate() {
        match of(old, &l.description) {
            None => {
                out.added += 1;
                out.rows.push((Some(i), format!("{}: added", l.description)));
            }
            Some(o) if o == *l => out.same += 1,
            Some(o) => {
                out.changed += 1;
                out.rows.push((Some(i), format!("{}: {}", l.description, row_changes(&o, l).join("; "))));
            }
        }
    }
    for o in old.cost.lines.iter().filter(|o| of(new, &o.description).is_none()) {
        out.taken += 1;
        out.rows.push((None, format!("{}: taken out", o.description)));
    }
    if out.rows.is_empty() {
        out.rows.push((None, "its rows are in another order".to_string()));
    }
    out
}

/// Put what the file says (`says`: a "tab" of the database, or a "file") in place of what the job has at `path`, say what
/// changed, and have what is priced with it follow.
pub(super) fn change(job: &mut Job, path: &str, old: Option<&Recipe>, new: &Recipe, says: &str) -> Result<Done, String> {
    let name = job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_default();
    let Differs { rows, changed, added, taken, same } = differs(old, new);
    let mut rows: Vec<String> = rows.into_iter().map(|(_, said)| said).collect();
    let empty = Recipe { applies_to: Vec::new(), cost: Cost { code: new.cost.code.clone(), lines: Vec::new() } };
    let old = old.unwrap_or(&empty);
    let mut parts: Vec<String> = [(changed, "changed"), (added, "added"), (taken, "taken out")].iter().filter(|(n, _)| *n > 0).map(|(n, what)| format!("{} {what}", view::so_many(*n, "row"))).collect();
    if same > 0 {
        parts.push(if parts.is_empty() { format!("{} as {} {}", view::so_many(same, "row"), if same == 1 { "it" } else { "they" }, if same == 1 { "was" } else { "were" }) } else { format!("{same} as {}", if same == 1 { "it was" } else { "they were" }) });
    }
    // What a line that comes off a thing came to, for the reply to say it (call 206 point 1).
    let before = (taken > 0).then(|| view::estimate(job));
    job.put(path, new.clone())?;
    rows.extend(follow(job, &name, path, old, new, before.as_ref(), says)?);
    let said = std::iter::once(format!("{name}: {}", parts.join(", "))).chain(rows).collect::<Vec<_>>().join("\n      ");
    Ok(Done { said, same })
}

/// An assembly's lines as they stand on one thing: on a thing set down from an item, the one line made of the item is
/// called by the item's name, and each is in the item's trade (call 196).
fn on_thing(recipe: &Recipe, has: &Cost, item: Option<&(String, Option<crate::components::Division>)>) -> Vec<CostLine> {
    let mut out = recipe.cost.lines.clone();
    let Some((item, trade)) = item else { return out };
    if out.iter().filter(|l| l.of_material).count() == 1 {
        for l in out.iter_mut().filter(|l| l.of_material) {
            if !has.lines.iter().any(|h| h.description == l.description) {
                l.description = item.clone();
            }
        }
    }
    if trade.is_some() {
        out.iter_mut().for_each(|l| l.division = *trade);
    }
    out
}

/// One line on a thing, `t`, that the assembly wrote as `old` and writes now as `new`. What still reads as `old` becomes
/// `new`; what a person entered stays, and is named.
fn follow_line(kind: Kind, t: &mut CostLine, old: &CostLine, new: &CostLine) -> Vec<String> {
    if t == old {
        *t = new.clone();
        return Vec::new();
    }
    let mut kept = Vec::new();
    let unit = |l: &CostLine| lines::read(&lines::On { kind, measure: None, height: None }, l).ok().map(|r| r.unit.to_string());
    // What it is bought as: made of what, at what price, ordered how. One with the other where what it is made of changes,
    // or the unit it comes out in does (a price does not carry from one unit to another).
    let bought = |l: &CostLine| (l.made_of.clone(), l.of_material, l.unit_cost.clone(), l.order.clone());
    let figured = |l: &CostLine| (l.quantity.clone(), l.inputs.clone(), l.stretch_out.clone());
    let price = |l: &CostLine| match (&l.made_of, l.of_material, l.unit_cost.value) {
        (Some(m), ..) => format!("made of {m}"),
        (None, true, _) => "made of the element's material".to_string(),
        (None, false, Some(x)) => format!("${}/{}", view::rate(x), l.unit_cost.unit.trim_start_matches("$/")),
        (None, false, None) => "not known".to_string(),
    };
    let another_unit = unit(old) != unit(new);
    let whole = another_unit || old.made_of != new.made_of || old.of_material != new.of_material;
    let its_quantity = figured(t) == figured(old);
    let its_price = bought(t) == bought(old);
    if figured(old) != figured(new) && figured(t) != figured(new) {
        if its_quantity && (!another_unit || its_price) {
            (t.quantity, t.inputs, t.stretch_out) = figured(new);
        } else {
            kept.push(format!("quantity, {}", crate::job::written(t)));
        }
    }
    if whole {
        if bought(old) != bought(new) && bought(t) != bought(new) {
            if its_price && (!another_unit || its_quantity) {
                (t.made_of, t.of_material, t.unit_cost, t.order) = bought(new);
            } else {
                kept.push(format!("price, {}", price(t)));
            }
        }
    } else {
        if old.unit_cost != new.unit_cost && t.unit_cost != new.unit_cost {
            if t.unit_cost == old.unit_cost && t.made_of == old.made_of {
                t.unit_cost = new.unit_cost.clone();
            } else {
                kept.push(format!("price, {}", price(t)));
            }
        }
        if old.order != new.order && t.order != new.order {
            if t.order == old.order && t.made_of == old.made_of {
                t.order = new.order.clone();
            } else {
                kept.push(format!("\"ordered at\", {}", t.order.as_ref().map(|o| assemblies::figure_out(&o.factor)).unwrap_or_else(|| "none".to_string())));
            }
        }
    }
    if old.waste != new.waste && t.waste != new.waste {
        if t.waste == old.waste {
            t.waste = new.waste.clone();
        } else {
            kept.push(format!("waste, {}", t.waste.as_ref().and_then(|w| w.value).map(|x| format!("{} %", view::num(x))).unwrap_or_else(|| "none".to_string())));
        }
    }
    if old.class != new.class && t.class != new.class {
        if t.class == old.class {
            t.class = new.class;
        } else {
            kept.push(format!("cost type, {}", t.class.map(|c| c.title()).unwrap_or("none")));
        }
    }
    if old.division != new.division && t.division != new.division {
        if t.division == old.division {
            t.division = new.division;
        } else {
            kept.push(format!("division, {}", t.division.map(|d| d.title()).unwrap_or("none")));
        }
    }
    // Whose crew does a labor line (call 464 part B) follows as its division does.
    if old.crew != new.crew && t.crew != new.crew {
        if t.crew == old.crew {
            t.crew = new.crew.clone();
        } else {
            kept.push(format!("trade, {}", t.crew.as_deref().unwrap_or("its division's")));
        }
    }
    // (Of two ways, on or off: what the assembly turned and the thing does not have so is as the assembly had it.)
    if old.off != new.off {
        t.off = new.off;
    }
    if check::same_name(&t.description, &new.description) {
        t.description = new.description.clone();
    }
    kept
}

/// Every thing priced with the assembly takes what changed in it, by the rule at the head of this file, and each thing that
/// keeps something of its own is named.
fn follow(job: &mut Job, name: &str, path: &str, old: &Recipe, new: &Recipe, before: Option<&view::Estimate>, says: &str) -> Result<Vec<String>, String> {
    let mut things: Vec<(u64, String, String, Kind)> = {
        let mut q = job.world.query::<(&Node, &Kind, &Condition)>();
        q.iter(&job.world)
            .filter(|(_, _, c)| c.0.value.as_deref().is_some_and(|a| a == name || a == path))
            .map(|(n, k, _)| (n.path.rsplit('-').next().and_then(|x| x.parse().ok()).unwrap_or(u64::MAX), n.path.clone(), n.name.clone(), *k))
            .collect()
    };
    things.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    if things.is_empty() {
        return Ok(vec!["nothing is priced with it".to_string()]);
    }
    let mut out: Vec<String> = Vec::new();
    let mut followed: Vec<Kind> = Vec::new();
    for (_, thing, called, kind) in things {
        let who = if called.is_empty() || called == thing { thing.clone() } else { format!("{called} ({thing})") };
        if !new.applies_to.contains(&kind) {
            return Err(format!("{who} is priced with it, and the {says} says it does not go on {}", kind.a()));
        }
        if let Some(mark) = crate::editing::marked_work(job, &thing) {
            out.push(format!("{who} is left as it was: it is {mark}"));
            continue;
        }
        let Some(e) = job.find(&thing) else { continue };
        let Some(was) = job.world.get::<Cost>(e).cloned() else { continue };
        let item = job.world.get::<crate::Placed>(e).and_then(|p| p.item.clone()).and_then(|i| job.find(&i)).and_then(|ie| Some((job.world.get::<Node>(ie)?.name.clone(), job.world.get::<crate::Item>(ie)?.division)));
        let (mut theirs, plain) = (on_thing(old, &was, item.as_ref()), on_thing(new, &was, item.as_ref()));
        // On an outside wall a line is written in its outside figures (call 511, ruling 1): what the assembly wrote is read so, and
        // what it writes now goes on so; a line whose formula the tab did not change keeps the figure it names.
        let mut now = crate::building::written_on(job, &thing, &plain);
        for o in &mut theirs {
            let Some(has) = was.lines.iter().find(|l| check::same_name(&l.description, &o.description)) else { continue };
            let as_written = o.quantity.clone();
            *o = crate::building::as_it_has(o, has);
            let same = plain.iter().position(|n| check::same_name(&n.description, &o.description)).filter(|&i| plain[i].quantity == as_written);
            if let Some(i) = same {
                now[i].quantity = o.quantity.clone();
            }
        }
        let mut cost = was.clone();
        let mut off: Vec<Took> = Vec::new();
        for o in &theirs {
            let Some(at) = cost.lines.iter().position(|l| check::same_name(&l.description, &o.description)) else { continue };
            match now.iter().find(|n| check::same_name(&n.description, &o.description)) {
                Some(n) if n == o => {}
                Some(n) => {
                    let line = cost.lines[at].description.clone();
                    for kept in follow_line(kind, &mut cost.lines[at], o, n) {
                        out.push(format!("{who}: {line} keeps its own {kept}"));
                    }
                }
                None => {
                    let line = cost.lines.remove(at);
                    let figure = job.line_figure(&thing, &line);
                    let mut took = Took { line: line.description.clone(), entered: entered_on(&line, Some(o), figure.as_deref()), ..Took::default() };
                    took.came_to(before.and_then(|b| b.lines.iter().find(|l| l.path == thing && l.description == line.description && !l.off)));
                    off.push(took);
                }
            }
        }
        for n in now.iter().filter(|n| !theirs.iter().any(|o| check::same_name(&o.description, &n.description))) {
            if cost.lines.iter().any(|l| check::same_name(&l.description, &n.description)) {
                out.push(format!("{who} keeps its own line {:?}", n.description));
            } else {
                cost.lines.push(n.clone());
            }
        }
        // The code the assembly brought gives way to the one it has now.
        if cost.code == old.cost.code {
            cost.code = new.cost.code.clone();
        }
        // A line that came off with nothing of a person's on it is said by the assembly's own row above.
        out.extend(off.iter().filter(|t| !t.entered.is_empty()).map(|t| format!("{:?} came off {who}{}", t.line, t.tail())));
        if cost != was {
            check::cost(&thing, kind, &cost)?;
            job.world.entity_mut(e).insert(cost);
            followed.push(kind);
        }
    }
    if let Some(first) = followed.first() {
        let n = followed.len();
        let what = if followed.iter().all(|k| k == first) { first.so_many(n) } else { view::so_many(n, "thing") };
        out.insert(0, format!("{what} priced with it follow{}", if n == 1 { "s" } else { "" }));
        job.derive();
    }
    Ok(out)
}

/// The rows of a table by the name each is for: its name, whose price it is (`prices` only; empty for the job's own) and
/// what it is bought by. The names are under the table's own first heading (`named`), wherever its headings stand.
pub(crate) fn rows_named(rows: &[Vec<String>], named: &str, prices: bool) -> Vec<(String, String, String)> {
    let (at, name, whose, by) = if prices {
        let Some(c) = columns(rows, &PRICE_COLUMNS, &["material", "price"]) else { return Vec::new() };
        (c.row, c.at["material"], c.at.get("supplier").copied(), c.at.get("unit").copied())
    } else {
        let Some((r, i)) = rows.iter().take(HEADINGS_WITHIN).enumerate().find_map(|(r, row)| row.iter().position(|c| heading(c) == heading(named)).map(|i| (r, i))) else { return Vec::new() };
        (r, i, None, None)
    };
    let cell = |row: &[String], i: Option<usize>| i.and_then(|i| row.get(i)).map(|s| s.trim().to_string()).unwrap_or_default();
    rows.iter().skip(at + 1).map(|r| (cell(r, Some(name)), cell(r, whose), cell(r, by))).filter(|r| !r.0.is_empty()).collect()
}
