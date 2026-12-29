//! What a bid request says under its rows of the work it has no row for (contract 538F): what is drawn in no trade, the places where
//! a run meets another with no fitting drawn, the open ends, and what the rooms' rule counts beside the receptacles that are drawn.
//!
//! Ours.

use std::collections::HashSet;

use crate::building::{forms, takeoff, Discipline, InSystem, Placed, SystemTakeoff};
use crate::components::{Cost, Division, Measure};
use crate::export::on_systems::Systems;
use crate::export::{text, Out};
use crate::page::{discipline_of, division_of, is_of_trade, HVAC, PLUMBING};
use crate::{joints, lines, view, Job, Kind, Node, Room};

/// What a request is cut to.
#[derive(Clone, Copy)]
pub(super) struct Cut<'a> {
    pub division: Option<Division>,
    pub system: Option<&'a str>,
    pub trade: Option<&'a str>,
}

impl Cut<'_> {
    fn whole(&self) -> bool {
        self.division.is_none() && self.system.is_none() && self.trade.is_none()
    }

    /// Whether a system's runs are in it.
    fn has(&self, t: &SystemTakeoff) -> bool {
        let of_trade = |d: Discipline| match self.trade {
            Some(PLUMBING) => d == Discipline::Plumbing,
            Some(HVAC) => d == Discipline::Mechanical,
            _ => match self.division {
                None => true,
                Some(Division::Mechanical) => matches!(d, Discipline::Plumbing | Discipline::Mechanical),
                Some(Division::Electrical) => d == Discipline::Electrical,
                Some(_) => false,
            },
        };
        !t.path.is_empty() && self.system.is_none_or(|s| s == t.name) && of_trade(t.discipline)
    }
}

/// What is drawn with no price of ours and is on no system, by path, and is not in the cut.
fn in_no_system(job: &mut Job, cut: Cut, systems: &Systems) -> Vec<String> {
    let bare: Vec<String> = view::not_priced_things(job).into_iter().filter(|(_, k)| k.is_segment() || matches!(k, Kind::Fitting | Kind::Fixture | Kind::Equipment)).filter_map(|(e, _)| Some(job.world.get::<Node>(e)?.path.clone())).collect();
    let mut out = Vec::new();
    for p in bare {
        let on_one = !systems.all_on(&p).is_empty() || job.find(&p).and_then(|e| job.world.get::<InSystem>(e)).is_some_and(|s| s.0.value.is_some());
        let left = match (cut.system, cut.trade, division_of(job, &p)) {
            (Some(_), ..) | (_, _, None) => true,
            (_, Some(_), Some(d)) => d == Division::Mechanical && ![PLUMBING, HVAC].iter().any(|t| is_of_trade(job, &p, t)),
            _ => false,
        };
        if !on_one && left {
            out.push(p);
        }
    }
    out
}

/// The line a cut request counts what it does not carry with.
fn not_in_this_list(n: usize) -> String {
    format!("{} placed in no system {} not in this list", view::so_many(n, "thing"), if n == 1 { "is" } else { "are" })
}

/// Whether words under a request's rows are that line, at whatever count the job has now.
pub(crate) fn counts_no_system(words: &str) -> bool {
    words.split(' ').next().and_then(|n| n.parse().ok()).is_some_and(|n: usize| words == not_in_this_list(n))
}

/// The rows under a request's own, a blank one before each part.
pub(super) fn under(job: &mut Job, cut: Cut, systems: &Systems, place: &dyn Fn(&mut Job, &str) -> String) -> Vec<Vec<Out>> {
    let mut parts: Vec<Vec<String>> = Vec::new();
    let of_ours: Vec<SystemTakeoff> = takeoff(job).into_iter().filter(|t| cut.has(t)).collect();
    let mut no_fitting = Vec::new();
    for t in of_ours.iter().filter(|t| !t.joined.no_fitting.is_empty()) {
        let sizes = joints::sizes_at(job, &t.joined.no_fitting);
        let n = t.joined.no_fitting.len();
        no_fitting.push(format!("{}: {} where a run meets another with no fitting drawn, Assumed: {sizes}", t.name, view::so_many(n, "place")));
    }
    parts.push(no_fitting);
    parts.push(of_ours.iter().filter(|t| !t.joined.open.is_empty()).map(|t| format!("{}: {}: {}", t.name, view::so_many(t.joined.open.len(), "open end"), t.joined.open.iter().map(|o| o.said.as_str()).collect::<Vec<_>>().join("; "))).collect());
    let electrical = cut.whole() || cut.division == Some(Division::Electrical) || cut.system.is_some_and(|s| receptacles(job).0.iter().any(|(p, _)| systems.on(p, s)));
    parts.push(if electrical { receptacles_said(job).into_iter().collect() } else { Vec::new() });
    let none = in_no_system(job, cut, systems);
    parts.push(match none.len() {
        0 => Vec::new(),
        n if cut.whole() => std::iter::once(format!("In no trade: {} drawn in no system, with no price of ours:", view::so_many(n, "thing"))).chain(none.iter().map(|p| place(job, p))).collect(),
        n => vec![not_in_this_list(n)],
    });
    parts.into_iter().filter(|p| !p.is_empty()).flat_map(|p| std::iter::once(vec![]).chain(p.into_iter().map(|w| vec![text(w)]))).collect()
}

/// Whether a line is in the work and nobody has put a price on it (contract 542F): not one of nothing, which wants none.
pub(super) fn has_no_price(l: &view::SheetLine) -> bool {
    l.counts() && l.amount.value.is_none() && !lines::waits_for_none(&l.amount) && l.unit_cost.as_ref().is_none_or(|p| p.value.is_none())
}

/// The things with a line that has no price, by path. None in a copy sent without the builder's price: it was kept back, and is not
/// missing (contract 538I).
pub(crate) fn with_no_price(job: &Job, est: &view::Estimate) -> HashSet<String> {
    if crate::copyback::price_not_sent(job) {
        return HashSet::new();
    }
    est.lines.iter().filter(|l| has_no_price(l)).map(|l| l.path.clone()).collect()
}

/// The receptacles drawn, each with whether it is priced; and what the rooms' rule counts in the rooms whose own lines do not price
/// it, with how many of those it could not count.
fn receptacles(job: &mut Job) -> (Vec<(String, bool)>, Option<f64>, usize) {
    let mut q = job.world.query::<(bevy_ecs::entity::Entity, &Node, &Kind, &Placed)>();
    let is = |t: &str| forms::form_of(t) == Some(forms::Form::Receptacle) || t.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| matches!(w, "receptacle" | "receptacles"));
    let drawn = q.iter(&job.world).filter(|(_, n, k, p)| matches!(k, Kind::Fixture | Kind::Equipment) && is(p.what.value.as_deref().unwrap_or(&n.name))).map(|(e, n, ..)| (n.path.clone(), !view::nothing_priced_on(&job.world, e))).collect();
    let mut q = job.world.query::<(&Room, &Measure, Option<&Cost>)>();
    let (mut counted, mut not) = (None, 0);
    for (_, m, cost) in q.iter(&job.world) {
        let Some(by_rule) = m.0.get("receptacles") else { continue };
        if cost.is_some_and(|c| c.lines.iter().any(|l| !l.off && l.quantity.contains("receptacles"))) {
            continue;
        }
        match by_rule.value {
            Some(x) => counted = Some(counted.unwrap_or(0.0) + x),
            None => not += 1,
        }
    }
    (drawn, counted, not)
}

/// "Receptacles: 2 drawn and priced; the rooms' rule counts 50". None where the two agree, where no room has a count, and where the job
/// has no electrical work yet.
pub fn receptacles_said(job: &mut Job) -> Option<String> {
    let (drawn, counted, not) = receptacles(job);
    let counted = counted?;
    // One with a line that has no price is not priced (contract 542F).
    let est = (!drawn.is_empty()).then(|| view::estimate(job));
    let bare = est.map(|est| with_no_price(job, &est)).unwrap_or_default();
    let priced = drawn.iter().filter(|d| d.1 && !bare.contains(&d.0)).count();
    if priced == drawn.len() && counted == drawn.len() as f64 {
        return None;
    }
    let mut paths: Vec<(String, Option<Division>)> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, Option<&Cost>)>();
    for (n, k, cost) in q.iter(&job.world) {
        let on = cost.and_then(|c| c.lines.iter().find(|l| !l.off && l.division == Some(Division::Electrical))).and_then(|l| l.division);
        if on.is_some() || k.is_segment() || matches!(k, Kind::Fixture | Kind::Equipment) {
            paths.push((n.path.clone(), on));
        }
    }
    if !paths.into_iter().any(|(p, on)| on.is_some() || discipline_of(job, &p) == Some(Discipline::Electrical)) {
        return None;
    }
    let drawn = match (drawn.len(), priced) {
        (0, _) => "none drawn".to_string(),
        (n, p) if n == p => format!("{n} drawn and priced"),
        (n, 0) => format!("{n} drawn, not priced"),
        (n, p) => format!("{n} drawn, {p} priced"),
    };
    let not = if not > 0 { format!(", and {} not counted", view::so_many(not, "room")) } else { String::new() };
    Some(format!("Receptacles: {drawn}; the rooms' rule counts {}{not}", view::num(counted)))
}

/// The division whose request a thing in no system is on: that of a line of its own, else that of what it is; None where neither says.
pub fn division_asked(job: &mut Job, path: &str) -> Option<Division> {
    let line = job.find(path).and_then(|e| job.world.get::<Cost>(e)).and_then(|c| c.lines.iter().filter(|l| !l.off).find_map(|l| l.division));
    line.or_else(|| division_of(job, path))
}
