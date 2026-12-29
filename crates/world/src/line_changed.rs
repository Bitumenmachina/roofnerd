//! What a change typed on a cost line did, and what is asked of one that reads two ways (call 543, contract 543L): hours typed on
//! a line shown in hours, a formula put in an outside wall's own figures, a price far from the one it replaces, and an allowance
//! typed by the foot of a wall.

use crate::components::{CostLine, Order, HOURS};
use crate::formula;
use crate::units::{self, Len};
use crate::value::{Status, Val};
use crate::{building, view, Job};
use bevy_ecs::prelude::{Entity, World};

/// The value a line holds its hours in where they were typed on it: `hours`, a plain number, one hour to each.
pub(crate) const HOURS_TYPED: &str = "hours";
const ONE_EACH: &str = "hr/EA";
/// The source of the one hour to each such a line is held at, by which a sheet tells it from a production rate.
pub(crate) const TYPED_SAID: &str = "the hours were typed on the line";

/// Whether a line's hours are a figure typed on it, and no production rate works them. (It is held as any line in hours is: so
/// many, at 1 hr each, as a superintendent's 60 days are at 8.)
pub fn hours_typed(line: &CostLine) -> bool {
    line.quantity.trim() == HOURS_TYPED && line.inputs.contains_key(HOURS_TYPED) && line.order.as_ref().is_some_and(|o| o.unit == HOURS && o.factor.unit == ONE_EACH && o.factor.value == Some(1.0))
}

/// What a quantity typed on a line in hours is: Some(hours) where hours were typed. A plain number is refused with both things it
/// can be on a line a production rate works, and is hours on one whose hours were typed.
pub(crate) fn hours_in(line: &CostLine, own: Option<&str>, typed: &str) -> Result<Option<f64>, String> {
    if !line.in_hours() {
        return Ok(None);
    }
    if let Some(read) = units::read_measure(typed, true) {
        return Ok(match read? {
            (x, HOURS) => Some(x),
            _ => None,
        });
    }
    let plain = if units::commas_part_thousands(typed.trim()) { typed.trim().replace(',', "") } else { typed.trim().to_string() };
    let Ok(expr) = formula::parse(&plain) else { return Ok(None) };
    if !formula::names(&expr).is_empty() {
        return Ok(None);
    }
    let Ok(formula::Worked { value: Some(x), dim: 0, .. }) = formula::work(&expr, &|_: &str| Err(String::new())) else { return Ok(None) };
    if hours_typed(line) {
        return Ok(Some(x));
    }
    let n = view::num(x);
    let rate = line.order.as_ref().and_then(|o| o.factor.value.map(|v| format!(", worked at {} {}", view::num(v), o.factor.unit))).unwrap_or_default();
    Err(format!("{n} is {n} {} of work, or {n} {HOURS}? The line is in hours{rate}: type {n} with its unit", own.unwrap_or("EA")))
}

/// Put typed hours on a line in place of what worked them. What came off with it is named.
pub(crate) fn hold_hours(line: &mut CostLine, x: f64, status: Status, source: &str) -> Vec<String> {
    let mut off: Vec<String> = line.inputs.keys().filter(|k| *k != HOURS_TYPED).cloned().collect();
    if line.stretch_out.take().is_some() {
        off.push(crate::lines::STRETCH_OUT.to_string());
    }
    // Hours typed are the hours: nothing is added to them.
    if line.waste.take().is_some_and(|w| w.value != Some(0.0)) {
        off.push("waste".to_string());
    }
    line.quantity = HOURS_TYPED.to_string();
    line.inputs = [(HOURS_TYPED.to_string(), Val { value: Some(Len::One(x)), unit: String::new(), status, source: source.to_string() })].into();
    line.order = Some(Order { unit: HOURS.to_string(), factor: Val { value: Some(1.0), unit: ONE_EACH.to_string(), status: Status::Known, source: TYPED_SAID.to_string() }, round_up: false });
    off
}

/// A line whose hours were typed is given a quantity of work again: it waits for the rate that works it.
pub(crate) fn hours_let_go(line: &mut CostLine, unit: &str) {
    if let Some(o) = line.order.as_mut().filter(|_| unit != "EA") {
        o.factor = Val::unknown(&format!("{unit}/{HOURS}"), "no production rate entered");
    }
}

/// "335 SF", "97.5 SF": a figure as it is said in a sentence.
fn figure_said(x: f64, unit: &str) -> String {
    let two = view::figure(x, 2);
    format!("{} {unit}", if two.contains('.') { two.trim_end_matches('0').trim_end_matches('.') } else { &two })
}

/// What is said of a formula typed on an outside wall that was put in its outside face's figures (call 511): "net_area on an
/// outside wall is its outside face: outside_net_area, 335 SF". None where it is as it was typed.
pub fn outside_said(job: &mut Job, path: &str, line: Option<&str>, typed: &str) -> Option<String> {
    let held = job.shown(path, "quantity", line)?;
    if building::on_the_outside(typed)?.trim() != held.trim() {
        return None;
    }
    let was = formula::names(&formula::parse(typed).ok()?);
    let now = formula::names(&formula::parse(&held).ok()?);
    let mut changed: Vec<String> = was.into_iter().filter(|n| !now.contains(n)).collect();
    changed.dedup();
    let e = job.find(path)?;
    let held = held.trim();
    let of = match line {
        Some(l) => l.to_string(),
        None => job.world.get::<crate::components::Cost>(e)?.lines.first()?.description.clone(),
    };
    let comes_to = job.world.get::<crate::components::LineQuantities>(e).and_then(|q| q.0.get(&of)).and_then(|f| f.quantity.value.map(|x| figure_said(x, &f.quantity.unit))).unwrap_or_else(|| "Unknown".into());
    let (verb, its) = if changed.len() == 1 { ("is", "its outside face") } else { ("are", "its outside face's") };
    Some(format!("{} on an outside wall {verb} {its}: {held}, {comes_to}", view::listed(&changed)))
}

/// Why a price typed on a line is held (contract 410Y4's test and its words, as a price list's row gets them): twice the one it
/// replaces or more, or half of it or less. None where it is not far, or there is none to set it against.
pub fn far_said(line: &str, price: Option<(f64, &str)>, was: Option<(f64, &str)>) -> Option<String> {
    let ((x, unit), (c, by)) = (price?, was?);
    if unit != by {
        return None;
    }
    let by = by.trim_start_matches("$/");
    crate::tables::how_far(x, c, "the job's", by).map(|how| format!("{line}: ${}/{by} is {how}", view::rate(x)))
}

/// What a line's hours were and how they were worked, where typed ones now stand for them; None where the line's hours are not
/// typed. `was`: the line before.
pub fn hours_said(was: Option<&view::SheetLine>, now: &view::SheetLine) -> Option<String> {
    let x = now.priced.value.filter(|_| now.hours_typed())?;
    let hours = |x: f64| units::counted(x, HOURS);
    let mut said = format!("the line's hours are {}, as typed", hours(x));
    let Some(was) = was else { return Some(said) };
    said.push_str(&was.priced.value.map(|w| format!("; they were {}", hours(w))).unwrap_or_else(|| "; they were Unknown".into()));
    if let Some(rate) = was.rate_said() {
        said.push_str(&format!(", worked at {rate}, and that production rate no longer works them"));
    } else if !was.hours_typed() {
        said.push_str(", with no production rate entered; none is needed now");
    }
    Some(said)
}

/// A line's unit price as the estimate has it, with its unit, whoever's it is (its own, its material's, its crew's).
pub fn price_on(est: &view::Estimate, path: &str, line: Option<&str>) -> Option<(f64, String)> {
    let l = est.lines.iter().find(|l| l.path == path && line.is_none_or(|d| l.description == d))?;
    let v = l.unit_cost.as_ref()?;
    v.value.map(|x| (x, v.unit.clone()))
}

/// A wall's allowance typed by the foot (`$100/LF`) said by the SF it is carried on. None for anything else.
pub(crate) fn allowance_by_the_foot(world: &World, e: Entity, typed: &str) -> Option<String> {
    let rate = units::parse_price(typed, "$/LF").ok().filter(|_| typed.contains('/'))?;
    let read = building::wall_read(world, e)?;
    let (long, net) = (read.length.value?, read.net.value.filter(|n| *n > 0.0)?);
    let dollars = crate::lines::cents(rate * long);
    Some(format!("an allowance on a wall is by the SF: ${}/LF on {} is {}, and on its {} that is ${:.2}/SF: type that", view::rate(rate), figure_said(long, "LF"), view::money(dollars), figure_said(net, "SF"), dollars / net))
}
