//! Crew rates (call 464 part B): what one hour of one worker of a trade costs, one rate a trade, the estimator's own. The
//! job holds the table on its root (`pl::crew_rates`). A labor line in hours is of its division's trade unless it names
//! another (`CostLine::crew`), and one with no rate of its own is priced at its trade's; a rate on the line stands over it.

use std::collections::BTreeMap;

use bevy_ecs::prelude::Component;
use serde::{Deserialize, Serialize};

use crate::check;
use crate::components::{Class, CostLine, Division, Kind};
use crate::job::Job;
use crate::units;
use crate::value::{Status, Val};
use crate::view::{self, MoneyTotal};

pub const K_CREW_RATES: &str = "pl::crew_rates";

/// Dollars an hour: what a crew's rate is in.
pub const PER_HOUR: &str = "$/hr";

/// What a trade's row says that has no rate entered.
pub const NO_RATE: &str = "no rate entered";

/// `pl::crew_rates`: on the job, each trade's rate by the trade's name. A division's own trade is named as the division is
/// ("6 Wood and Plastics"); any other as the estimator names it ("Painter").
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CrewRates(pub BTreeMap<String, Val<f64>>);

/// A division's own trade, by its name: "6 Wood and Plastics".
pub fn of_division(d: Division) -> String {
    format!("{} {}", d.number(), d.title())
}

/// The division a trade's name is ("6", "Division 6", "Wood and Plastics", "6 Wood and Plastics"), if it is one's.
pub fn division_named(text: &str) -> Option<Division> {
    let t = text.trim();
    Division::parse(t).ok().or_else(|| Division::ALL.into_iter().find(|d| check::same_name(&of_division(*d), t)))
}

/// A trade as the job names it: its division's name where it is a division's own, else the words as they were typed.
pub fn trade_name(text: &str) -> Result<String, String> {
    let t = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.is_empty() || check::plain_name(&t).is_empty() {
        return Err("a trade has a name: a division's (6, or Wood and Plastics) or your own (Painter)".into());
    }
    if t.parse::<u64>().is_ok() && division_named(&t).is_none() {
        return Err(format!("{t} is not a trade: the divisions are 1 to 16"));
    }
    Ok(division_named(&t).map(of_division).unwrap_or(t))
}

/// Whether a line is one a crew's rate prices: a Labor line in hours.
pub fn is_crews(line: &CostLine) -> bool {
    line.class == Some(Class::Labor) && line.in_hours()
}

/// The trade a labor line is: the one it names, else its division's. None for a line no crew prices, and for a labor line
/// with neither.
pub fn trade_of(line: &CostLine) -> Option<String> {
    if !is_crews(line) {
        return None;
    }
    line.crew.clone().or_else(|| line.division.map(of_division))
}

impl CrewRates {
    /// A trade's rate, by its name as names are compared: the name as the table has it, and the rate.
    pub fn of(&self, trade: &str) -> Option<(&String, &Val<f64>)> {
        self.0.get_key_value(trade).or_else(|| self.0.iter().find(|(k, _)| check::same_name(k, trade)))
    }

    /// The rate that would price this line, where its crew has one entered: the trade, and the rate.
    fn entered_for(&self, line: &CostLine) -> Option<(&String, &Val<f64>)> {
        trade_of(line).and_then(|t| self.of(&t)).filter(|(_, v)| v.value.is_some())
    }

    /// The price of a labor line that has none of its own and whose crew has a rate: that rate, saying whose it is and where
    /// it came from. None for every other line.
    pub fn price_for(&self, line: &CostLine) -> Option<Val<f64>> {
        if line.unit_cost.value.is_some() {
            return None;
        }
        self.entered_for(line).map(|(trade, v)| Val { source: format!("{trade}{CREWS_RATE}{}", v.source), ..v.clone() })
    }

    /// What a labor line with a rate of its own says where its crew has one too.
    pub fn stands_over(&self, line: &CostLine) -> Option<String> {
        line.unit_cost.value?;
        self.entered_for(line).map(|(trade, v)| format!("its own rate stands over the {trade} crew's {}", said(v)))
    }
}

/// What the source of a price says that is a crew's rate and not the line's own (`CrewRates::price_for`).
pub const CREWS_RATE: &str = " crew's rate: ";

/// A rate as it is said: "$55.00/hr"; "no rate" where none is entered.
pub fn said(v: &Val<f64>) -> String {
    v.value.map(|x| format!("${}/hr", view::rate(x))).unwrap_or_else(|| "no rate".into())
}

/// The table as the file holds it, or as it is about to be put: the job's, each trade named once, dollars an hour.
pub fn check_rates(path: &str, kind: Kind, rates: &CrewRates) -> Result<(), String> {
    if kind != Kind::Job {
        return Err(format!("{path}: crew rates are the job's; {kind:#} cannot carry them"));
    }
    let mut seen: Vec<&String> = Vec::new();
    for (trade, v) in &rates.0 {
        if trade_name(trade)? != *trade {
            return Err(format!("the crew rates name {trade:?}, which is {:?}", trade_name(trade)?));
        }
        if let Some(other) = seen.iter().find(|s| check::same_name(s, trade)) {
            return Err(format!("the crew rates name one trade twice: {other:?} and {trade:?}"));
        }
        seen.push(trade);
        let what = format!("the {trade} crew's rate");
        v.check(&what, PER_HOUR)?;
        if v.value.is_some_and(|x| !x.is_finite() || x < 0.0) {
            return Err(format!("{what}: must be zero or more"));
        }
        if v.value.is_some_and(|x| x > check::MAX_UNIT_COST) {
            return Err(format!("{what}: is more than $1,000,000,000 an hour, which is not a rate"));
        }
    }
    Ok(())
}

/// One trade of the job: its rate, and what of the estimate it prices.
#[derive(Clone, Debug)]
pub struct Trade {
    pub name: String,
    /// None where the job holds nothing for it.
    pub rate: Option<Val<f64>>,
    /// Labor lines of the trade that are in the totals.
    pub lines: usize,
    /// How many of them stand at a rate of their own.
    pub own: usize,
    /// How many have no production rate, or no quantity: no hours to price.
    pub no_hours: usize,
    /// Labor lines of the trade in no total: switched off, or under an allowance that stands.
    pub in_no_total: usize,
    pub hours: f64,
    /// What they come to, those with a figure; `total.members` says how many of them there are.
    pub total: MoneyTotal,
}

impl Trade {
    /// How many of its lines are priced by the crew's rate.
    pub fn by_crew(&self) -> usize {
        self.lines - self.own
    }
}

/// The names of the job's trades: the sixteen divisions' own in order, then any other the table holds or a line or an
/// assembly names, by name.
pub fn names(job: &mut Job) -> Vec<String> {
    let mut names: Vec<String> = Division::ALL.into_iter().map(of_division).collect();
    let mut others: Vec<String> = job.crew_rates().0.into_keys().chain(named(job)).collect();
    others.sort_by_key(|n| (n.to_lowercase(), n.clone()));
    for n in others {
        if !names.iter().any(|h| check::same_name(h, &n)) {
            names.push(n);
        }
    }
    names
}

/// Every trade of the job (`names`), its rate and what it prices. And how many labor lines have neither a division nor a trade, and so no crew.
pub fn trades(job: &mut Job) -> (Vec<Trade>, usize) {
    let est = view::estimate(job);
    let rates = job.crew_rates();
    let none = est.lines.iter().filter(|l| l.class == Some(Class::Labor) && l.rate.is_some() && l.trade.is_none()).count();
    let out = names(job)
        .into_iter()
        .map(|name| {
            let its: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.trade.as_deref().is_some_and(|t| check::same_name(t, &name))).collect();
            let on: Vec<&view::SheetLine> = its.iter().copied().filter(|l| l.counts()).collect();
            Trade {
                rate: rates.of(&name).map(|(_, v)| v.clone()),
                lines: on.len(),
                own: on.iter().filter(|l| l.own_rate).count(),
                no_hours: on.iter().filter(|l| l.priced.value.is_none()).count(),
                in_no_total: its.len() - on.len(),
                hours: on.iter().filter_map(|l| l.priced.value).sum(),
                total: view::total_of(&on.iter().map(|l| (format!("{}: {:?}", l.path, l.description), &l.amount)).collect::<Vec<_>>()),
                name,
            }
        })
        .collect();
    (out, none)
}

/// The trades named by a line of the job or of an assembly, each as it is first written.
pub fn named(job: &mut Job) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let order = job.order.clone();
    for e in order {
        let on = job.world.get::<crate::components::Cost>(e).map(|c| &c.lines);
        let in_assembly = job.world.get::<crate::components::Recipe>(e).map(|r| &r.cost.lines);
        for l in on.into_iter().chain(in_assembly).flatten() {
            if let Some(t) = &l.crew {
                if !out.iter().any(|h| check::same_name(h, t)) {
                    out.push(t.clone());
                }
            }
        }
    }
    out
}

/// What a tradesman is called whose work is one division whole, so that a price list's "Carpenter" is division 6's crew. A
/// trade that works in more than one division, or whose division holds more than one trade, is not here: which is meant is
/// the estimator's to say.
const CALLED: [(&str, Division); 7] = [
    ("mason", Division::Masonry),
    ("bricklayer", Division::Masonry),
    ("ironworker", Division::Metals),
    ("carpenter", Division::WoodAndPlastics),
    ("rough carpenter", Division::WoodAndPlastics),
    ("framer", Division::WoodAndPlastics),
    ("electrician", Division::Electrical),
];

/// The trade a price list's row names, if it names one: one of the job's own (`known`), a division's, or what a tradesman of
/// one division is called. "Carpenters", "Carpenter crew" and "Carpenter labor" are "Carpenter".
pub fn read_trade(known: &[String], text: &str) -> Option<String> {
    let find = |t: &str| -> Option<String> {
        known.iter().find(|k| check::same_name(k, t)).cloned().or_else(|| division_named(t).map(of_division)).or_else(|| {
            let plain = check::plain_name(t);
            CALLED.iter().find(|(w, _)| plain == *w || plain == format!("{w}s")).map(|(_, d)| of_division(*d))
        })
    };
    let mut words: Vec<&str> = text.split_whitespace().collect();
    if let Some(found) = find(&words.join(" ")) {
        return Some(found);
    }
    while words.len() > 1 && words.last().is_some_and(|w| ["crew", "labor", "rate"].contains(&w.to_lowercase().trim_matches(|c: char| !c.is_alphanumeric()))) {
        words.pop();
        if let Some(found) = find(words.join(" ").trim_end_matches([',', ':'])) {
            return Some(found);
        }
    }
    None
}

/// Whether a price list's unit is the hour one worker works. A day, or a crew's hour, is not a rate this table holds.
pub fn by_the_hour(unit: &str) -> bool {
    let plain: String = unit.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    matches!(plain.as_str(), "hr" | "hrs" | "h" | "hour" | "hours" | "mh" | "mhr" | "mhrs" | "manhour" | "manhours" | "manhr" | "lh" | "lhr" | "laborhour" | "laborhours" | "workhour" | "workhours")
}

impl Job {
    /// The job's crew rates; empty where it has none.
    pub fn crew_rates(&mut self) -> CrewRates {
        let root = self.root();
        self.world.get::<CrewRates>(root).cloned().unwrap_or_default()
    }

    /// Put the whole table in place of the one the job has. An empty one leaves the job saying nothing of crews.
    pub(crate) fn put_crew_rates(&mut self, rates: CrewRates) -> Result<(), String> {
        let root = self.root();
        check_rates("the job", Kind::Job, &rates)?;
        if rates.0.is_empty() {
            self.world.entity_mut(root).remove::<CrewRates>();
        } else {
            self.world.entity_mut(root).insert(rates);
        }
        Ok(())
    }

    /// Set a trade's rate: `value` as a price an hour is typed ("$55/hr", "55"), None for not known. Returns the trade as the
    /// job names it.
    pub fn set_crew_rate(&mut self, trade: &str, value: Option<&str>, status: Status, source: &str) -> Result<String, String> {
        let typed = trade_name(trade)?;
        let mut rates = self.crew_rates();
        // Named as the job names it already: in the table, or on a line.
        let name = rates.of(&typed).map(|(k, _)| k.clone()).or_else(|| named(self).into_iter().find(|n| check::same_name(n, &typed))).unwrap_or(typed);
        let rate = Val { value: value.map(|t| units::parse_price(t, "hr")).transpose()?, unit: PER_HOUR.into(), status, source: source.into() };
        rates.0.insert(name.clone(), rate);
        self.put_crew_rates(rates)?;
        Ok(name)
    }

    /// Say which trade a labor line is. Its own division's trade is not written on the line: that is what it is with nothing
    /// said. Returns the trade as the job names it.
    pub fn set_trade(&mut self, path: &str, line: Option<&str>, trade: &str) -> Result<String, String> {
        let typed = trade_name(trade)?;
        let name = self.crew_rates().of(&typed).map(|(k, _)| k.clone()).or_else(|| named(self).into_iter().find(|n| check::same_name(n, &typed))).unwrap_or(typed);
        self.edit_line(path, line, "trade", |l| l.crew = if l.division.is_some_and(|d| of_division(d) == name) { None } else { Some(name.clone()) })?;
        Ok(name)
    }
}
