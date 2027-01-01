//! The homeowner's page: one page with the Price, the work by part, what is theirs to decide (each allowance, each
//! thing drawn and not priced), what is still to be checked on site and how long the price is good (contract 461H;
//! `record/research/survey-homeowner-page-1225.md`; calls 463 and 469). **It is one content**: the printed page
//! (`text`), the PDF (`pdf`) and the web page (`page::page`) are all made from `rows` and say the same, word for word.
//!
//! It is a reading of the one estimate, as the three lenses of `export` are, and works out nothing of the
//! estimate again: the price, the divisions, the allowances and what is left out are `view::estimate`'s, what
//! nothing is priced on is `view::pricing`'s, and what is to check is `vif::vif`'s. The one thing worked here is
//! how the overhead and the profit are folded into the parts (`share_out`). No quantity, unit cost,
//! overhead or profit figure is on the page, and no cost but what is set against an allowance, at cost as it is (contract 542H point 4).

use crate::components::{Allowance, Carry, Class, Division, Markup};
use crate::finish::bought::{bought, Bought};
use crate::paper::{typed, Drawing, FAINT, INK};
use crate::value::{Derived, Status};
use crate::{file, view, vif, Job, JobInfo, Kind};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};

mod apart;
pub use apart::names_apart;

/// What stands where the estimate can give no figure. Never $0.00.
const NO_PRICE: &str = "no price yet";
/// Not "Contract price": there is no contract yet (call 469 point 3).
const PRICE: &str = "Price";
/// A copy sent without it: the builder has a price, and it is his to send (contract 538I point 4).
pub const NOT_SENT: &str = "The price was not sent with this copy";
/// An allowance on a copy sent without the price: it has a rate, and the copy does not (contract 542H point 3).
const RATE_NOT_SENT: &str = "an allowance; its rate was not sent with this copy";
const NOT_FIRM: &str = "Not firm yet: some figures in it are assumed";
/// AIA A201-2017, section 3.8.2.2: unless the contract documents say otherwise, the contractor's overhead and profit
/// are in the Contract Sum and not in the allowances. The labor an allowance holds is the builder's to say, so the page
/// says nothing of it. It is true of this arithmetic: no share of either is folded into an allowance (`share_out`).
const ALLOWANCE_TERMS: &str = "Overhead and profit are in the price, not in the allowances";
/// The same where there is other work in the price to carry them: why each other part moves when an allowance is set (contract 538H).
const ALLOWANCE_TERMS_SHARED: &str = "Overhead and profit are in the price, not in the allowances: they are shared over the other parts";

/// The mark on a thing bought, and what is said once under the list where one has it.
const ASSUMED: &str = "Assumed";
const NOT_MEASURED: &str = "Assumed: not yet measured";

/// One part of the work. No amount: none of it is priced, or the job has no price yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Part {
    pub name: &'static str,
    pub amount: Option<f64>,
}

/// A part as a file has it.
#[derive(Deserialize)]
struct PartRead {
    name: String,
    amount: Option<f64>,
}

impl<'de> Deserialize<'de> for Part {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Part, D::Error> {
        PartRead::deserialize(d).map(|p| Part { name: one_of_the_parts(&p.name), amount: p.amount })
    }
}

/// A part's name out of a file: one of the page's own.
fn one_of_the_parts(name: &str) -> &'static str {
    Division::ALL.into_iter().map(part_name).chain([ALLOWANCES, ALL_THE_WORK]).find(|p| *p == name).unwrap_or(OTHER_WORK)
}

/// An allowance set against what was chosen (contract 533E point 4): what it is for, and how far what was chosen is over it or
/// under it as that reaches the price, with the overhead and profit on it and no cost said.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Against {
    pub name: String,
    /// "for its floor, base and ceiling, $8.00/SF on 614.72 SF".
    pub terms: String,
    pub allowance: Option<f64>,
    /// What stands on it, by the lines' own names: "Hardwood flooring, Base and trim".
    pub chosen: String,
    /// More than nothing is over the allowance. None where either has no figure, or the job no markup.
    pub over: Option<f64>,
    /// The lines carry it: the allowance is out of the price, and these are in it.
    pub settled: bool,
    /// What was chosen comes to, at cost as the allowance is (contract 542H point 4). In no file: a copy has none of the builder's costs.
    #[serde(skip)]
    pub cost: Option<f64>,
    /// A copy sent with the price and without that cost, which is said.
    #[serde(skip)]
    pub cost_not_sent: bool,
    /// The same as `chosen`, each by itself.
    #[serde(skip)]
    pub each: Vec<String>,
    /// On a copy: what is on it now, where that is not what was priced: "now Tile flooring, Thinset mortar" (point 5).
    #[serde(skip)]
    pub since: Option<String>,
}

impl Against {
    /// The allowance, what was chosen and the difference, all at cost; then what that does to the price. One place, for the page and for the
    /// builder's replies (contract 542H point 4). Nothing where the difference is not known.
    pub fn said(&self) -> Vec<String> {
        let Some(over) = self.over else { return Vec::new() };
        let sum = view::money(over.abs());
        let stays = if self.since.is_some() { "what was priced stays" } else { "what is chosen stays" };
        let what = if self.since.is_some() { "What was chosen" } else { "What is chosen" };
        if over == 0.0 {
            return vec![if self.settled { format!("{what} is in the price; it comes to its allowance") } else { format!("It comes to the allowance: the price is the same if {stays}") }];
        }
        let mut out = Vec::new();
        if let Some((a, c)) = self.allowance.zip(self.cost) {
            out.push(format!("Allowance {}; chosen {}; {} {}", view::money(a), view::money(c), view::money(crate::lines::cents(c - a).abs()), if c > a { "over" } else { "under" }));
        } else if let Some(a) = self.allowance.filter(|_| self.cost_not_sent) {
            out.push(format!("Allowance {}; the cost of what is chosen was not sent with this copy", view::money(a)));
        }
        let way = if over > 0.0 { "more" } else { "less" };
        out.push(if self.settled { format!("{what} is in the price: with overhead and profit, {sum} {way} than its allowance") } else { format!("With overhead and profit, {sum} {way} than the price, if {stays}") });
        out
    }

    /// The same allowance on the copy as it stands: where what is on it now is not what was priced, what is.
    fn as_it_is(&mut self, now: &[Against]) {
        let first = |name: &str| name.split(", ").next().unwrap_or(name).to_string();
        let same: Vec<&Against> = now.iter().filter(|a| a.name == self.name).collect();
        let alike: Vec<&Against> = now.iter().filter(|a| first(&a.name) == first(&self.name)).collect();
        let is = match (same.as_slice(), alike.as_slice()) {
            ([one], _) | ([], [one]) => Some(*one),
            _ => None,
        };
        let within = |all: &str, one: &str| format!(", {all}, ").contains(&format!(", {one}, "));
        self.since = match is {
            Some(is) if is.chosen == self.chosen => None,
            Some(is) => {
                let new: Vec<&str> = is.each.iter().map(String::as_str).filter(|x| !within(&self.chosen, x)).collect();
                Some(if new.is_empty() { format!("now {}", is.chosen) } else { format!("now {}", new.join(", ")) })
            }
            None if self.chosen.is_empty() => None,
            None => Some("now nothing chosen".into()),
        };
        // Its cost is the copy's own where it was sent with the costs and they still come to what was priced.
        self.cost = is.filter(|is| self.since.is_none() && is.allowance == self.allowance && is.over == self.over).and_then(|is| is.cost);
        self.cost_not_sent = is.is_none_or(|is| is.cost.is_none());
    }
}

/// The builder's price as it went with a copy (contract 533E point 1), and what the page says of money with it: figures, and none
/// they are made of. One optional field of the copy's `copiedFrom`; a job that is no copy never has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceSent {
    pub price: f64,
    /// Whose it is, where the job says, and the day it went.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    pub on: String,
    /// How sure the builder's file had it.
    pub sure: Status,
    pub parts: Vec<Part>,
    /// How many items of work, and how many allowances, it leaves out with no price.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<Waits>,
    /// How many items of work have a priced line that is in no part of the price, a line with no cost type (call 537): the
    /// builder's own page says them, so the page of a copy sent with the price does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub untyped: Vec<Waits>,
    /// What has no price, as the page names it, each with how many items of work it is; and what is in the price at the price of what it
    /// replaced (contract 538I points 5 and 1). The copy holds no price of its own to tell either by.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub no_price: Vec<Waits>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub at_old_price: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub allowances: Vec<AllowanceSent>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub against: Vec<Against>,
    /// Whether any figure in it was assumed.
    pub assumed: bool,
    pub to_check: usize,
    pub to_check_no_dollars: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub riding: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waits {
    pub part: String,
    pub items: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AllowanceSent {
    pub what: String,
    pub amount: Option<f64>,
    /// The thing it is on, by path.
    pub at: String,
}

impl PriceSent {
    /// The job's price as it stands, to go with a copy; a copy's own, as it was sent. None where the job has none.
    pub fn of(job: &mut Job) -> Option<PriceSent> {
        if let Some(sent) = crate::copyback::price_sent(job) {
            return Some(sent);
        }
        let sure = view::estimate(job).price.status;
        let day = crate::job::now();
        let p = proposal(job, &day);
        Some(PriceSent {
            price: p.price?,
            by: p.builder,
            on: day.split('T').next().unwrap_or(&day).to_string(),
            sure,
            parts: p.parts,
            waiting: p.waiting.into_iter().map(|(part, items)| Waits { part: part.into(), items }).collect(),
            untyped: p.untyped.into_iter().map(|(part, items)| Waits { part: part.into(), items }).collect(),
            no_price: p.no_price.into_iter().map(|(part, items)| Waits { part, items }).collect(),
            at_old_price: p.at_old_price,
            allowances: p.allowances.into_iter().zip(p.allowance_at).map(|((what, amount), at)| AllowanceSent { what, amount, at }).collect(),
            against: p.against,
            assumed: p.assumed,
            to_check: p.to_check,
            to_check_no_dollars: p.to_check_no_dollars,
            riding: p.riding,
        })
    }

    /// "as sent by Example Homes, December 28, 2026".
    pub fn said(&self) -> String {
        match &self.by {
            Some(by) => format!("as sent by {by}, {}", day_said(&self.on)),
            None => format!("as sent, {}", day_said(&self.on)),
        }
    }

    /// It as the estimate's price: a figure, worked from nothing in the copy.
    pub(crate) fn stands(&self) -> Derived {
        let mut price = Derived::new(Some(self.price), "$", &[self.sure], &self.said(), &[]);
        price.note = format!("{}; this copy does not work it out again", self.said());
        price
    }

    /// The page of a copy says the builder's figures, and what is drawn as the copy has it.
    fn put_on(mut self, page: &mut Proposal, since: &[(String, usize)]) {
        const NAMED: usize = 5;
        let changed: usize = since.iter().map(|x| x.1).sum();
        let mut sent = vec![format!("{}{}", self.said()[..1].to_uppercase(), &self.said()[1..])];
        if changed > 0 {
            let more: usize = since.iter().skip(NAMED).map(|x| x.1).sum();
            let named = since.iter().take(NAMED).map(|x| x.0.as_str()).collect::<Vec<_>>().join(if since.iter().any(|x| x.0.contains(", ")) { "; " } else { ", " });
            sent.push(format!("{} changed since: not in this price: {named}{}", view::so_many(changed, "thing"), if more > 0 { format!(", and {more} more") } else { String::new() }));
        }
        page.sent = sent;
        page.changed = changed;
        page.no_price = self.no_price.into_iter().map(|w| (w.part, w.items)).collect();
        page.at_old_price = self.at_old_price;
        page.price = Some(self.price);
        page.assumed = self.assumed;
        page.parts = self.parts;
        page.waiting = self.waiting.into_iter().map(|w| (one_of_the_parts(&w.part), w.items)).collect();
        page.untyped = self.untyped.into_iter().map(|w| (one_of_the_parts(&w.part), w.items)).collect();
        page.allowance_at = self.allowances.iter().map(|a| a.at.clone()).collect();
        page.allowances = self.allowances.into_iter().map(|a| (a.what, a.amount)).collect();
        self.against.iter_mut().for_each(|a| a.as_it_is(&page.against));
        page.against = self.against;
        page.to_check = self.to_check;
        page.to_check_no_dollars = self.to_check_no_dollars;
        page.riding = self.riding;
    }
}

/// The page, as figures and counts. `text`, `drawing` and the web page are the same rows.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub title: String,
    /// Whose price it is: the builder, where the job says one (call 505). None, no line.
    pub builder: Option<String>,
    /// The day it is made, as it is read: "December 25, 2026".
    pub day: String,
    pub price: Option<f64>,
    /// On a copy sent with the builder's price: whose and of what day it is, and what was changed since and is not in it.
    pub sent: Vec<String>,
    /// How many things were changed since, which is what `sent` says.
    pub changed: usize,
    /// On a copy sent without the price: that it was not sent, and not that there is none.
    pub not_sent: bool,
    /// What is in the price at the price of what it replaced, by name.
    pub at_old_price: Vec<String>,
    /// What has no price yet, by name and on what ("Brick veneer on 4 walls"), each with how many items of work it is.
    pub no_price: Vec<(String, usize)>,
    /// Whether the price rests on something Assumed.
    pub assumed: bool,
    /// What is bought, by name: the roofing, the outside walls, the windows, the exterior doors, the floors by room.
    pub buying: Vec<Bought>,
    /// The items of work with no price yet, by the part each is in.
    pub waiting: Vec<(&'static str, usize)>,
    /// The items of work that are priced and are in no price until the builder says what they cost it as, by part.
    pub untyped: Vec<(&'static str, usize)>,
    /// The parts, in the sixteen's order, then what is in none of them, then the allowances. They add up to the price.
    pub parts: Vec<Part>,
    /// Each allowance that stands, by what it buys, at the figure the estimate carries.
    pub allowances: Vec<(String, Option<f64>)>,
    /// The thing each of those is on, by path, in the same order.
    pub allowance_at: Vec<String>,
    /// Those with something chosen on them, and those taken off for what was chosen.
    pub against: Vec<Against>,
    /// What is drawn and has nothing priced on it, and what is drawn with every line of it switched off, in words.
    pub not_priced: Vec<String>,
    pub switched_off: Vec<String>,
    /// What has nothing priced on it and nothing to choose: framing, footings and what runs in the walls.
    pub not_priced_yet: Vec<String>,
    /// How many things with dollars on them are still to be checked on site, and what of the price rests on them; and how
    /// many more have no dollars yet (call 482 point 8).
    pub to_check: usize,
    pub to_check_no_dollars: usize,
    pub riding: Option<f64>,
    /// Whether it could be worked out that what is drawn fits together.
    pub fit_checked: bool,
    /// How long the price is good, as it is read, when a date was given (`good_until`). No date, no line.
    pub good_until: Option<String>,
    /// Whether that day was past when the page was made, which was `made` (2026-12-25).
    pub past: bool,
    pub made: String,
}

/// A division as a homeowner reads it.
pub fn part_name(division: Division) -> &'static str {
    match division {
        Division::GeneralRequirements => "Running the job",
        Division::SiteConstruction => "Site work",
        Division::Concrete => "Concrete",
        Division::Masonry => "Masonry",
        Division::Metals => "Steel and metalwork",
        Division::WoodAndPlastics => "Framing and carpentry",
        Division::ThermalAndMoistureProtection => "Roofing, siding and insulation",
        Division::DoorsAndWindows => "Doors and windows",
        Division::Finishes => "Finishes",
        Division::Specialties => "Shelving and accessories",
        Division::Equipment => "Appliances and equipment",
        Division::Furnishings => "Cabinets and furnishings",
        Division::SpecialConstruction => "Saunas, pools and the like",
        Division::ConveyingSystems => "Elevators and lifts",
        Division::Mechanical => "Plumbing, heating and cooling",
        Division::Electrical => "Electrical",
    }
}
const OTHER_WORK: &str = "Other work";
const ALLOWANCES: &str = "Allowances";
/// The one row of a price no part has a cost to share by.
const ALL_THE_WORK: &str = "All of the work";

/// So many of a kind of thing, as a homeowner says it, where the trade's word is not one they know.
fn so_many_drawn(kind: Kind, n: usize) -> String {
    let (one, many) = match kind {
        Kind::RoofPlane => ("roof slope", "roof slopes"),
        Kind::LowSlopeArea => ("flat roof", "flat roofs"),
        Kind::Eave | Kind::Rake => ("roof edge", "roof edges"),
        Kind::Hip | Kind::Ridge | Kind::PitchBreak => ("roof ridge", "roof ridges"),
        Kind::Valley => ("roof valley", "roof valleys"),
        Kind::Headwall => ("place where a roof meets a wall", "places where a roof meets a wall"),
        Kind::Parapet => ("low wall at the roof", "low walls at the roof"),
        Kind::Footing | Kind::PadFooting => ("footing", "footings"),
        Kind::Fixture => ("plumbing or light fixture", "plumbing or light fixtures"),
        Kind::Furnishing => ("cabinet or piece of furniture", "cabinets or pieces of furniture"),
        Kind::Conduit | Kind::Cable => ("run of wiring", "runs of wiring"),
        Kind::Fitting => ("pipe or duct fitting", "pipe or duct fittings"),
        Kind::RoomLine => ("length of trim", "lengths of trim"),
        other => return other.so_many(n),
    };
    format!("{n} {}", if n == 1 { one } else { many })
}

/// What a homeowner has nothing to choose in.
fn nothing_to_choose(kind: Kind) -> bool {
    matches!(kind, Kind::Opening | Kind::Footing | Kind::PadFooting | Kind::Beam | Kind::Post | Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable | Kind::Fitting)
}

/// What a homeowner calls the roof: its planes and edges are not counted to them (call 469 point 3).
fn of_the_roof(kind: Kind) -> bool {
    matches!(kind, Kind::Roof | Kind::RoofPlane | Kind::LowSlopeArea | Kind::Eave | Kind::Rake | Kind::Hip | Kind::Ridge | Kind::PitchBreak | Kind::Valley | Kind::Headwall)
}

/// Counts by kind, in words; two kinds a homeowner calls by one name are one count, and the roof is the roof, or
/// part of it where some of it is priced.
fn drawn_said(counts: &[(Kind, usize)], part_of_roof: bool) -> Vec<String> {
    let mut by_word: Vec<(String, Kind, usize)> = Vec::new();
    for &(kind, n) in counts {
        let word = if of_the_roof(kind) { "roof".to_string() } else { so_many_drawn(kind, 1) };
        match by_word.iter_mut().find(|w| w.0 == word) {
            Some(w) => w.2 += n,
            None => by_word.push((word, kind, n)),
        }
    }
    let roof = if part_of_roof { "Part of the roof" } else { "The roof" };
    by_word.into_iter().map(|(_, kind, n)| if of_the_roof(kind) { roof.to_string() } else { so_many_drawn(kind, n) }).collect()
}

/// What each allowance buys, in words: its thing's type where the type's name says what it is ("Wood floor"), with
/// the kind before it where it does not ("Floor, Tile"); a thing with no type, by the name it was given, or its kind.
/// Things set down that read alike are one allowance with how many of them it is for (call 480 point 10: "Pendant light
/// (3)"); two others that read alike are told apart by their things' names. Each with what it comes to and the first
/// thing it is on, by path.
fn what_each_buys(job: &mut Job, on: &[(String, String, Derived)], names: &HashMap<String, String>) -> Vec<(String, Option<f64>, String)> {
    let elements = view::elements(job);
    let said: Vec<String> = on
        .iter()
        .map(|(path, name, _)| {
            let Some(e) = elements.iter().find(|e| &e.path == path) else { return capital(name) };
            let kind = e.kind.said();
            let of_type = e.rows.iter().find(|r| r.label == "type" && r.text != "unknown").map(|r| r.text.rsplit_once(" (").map_or(r.text.clone(), |(t, _)| t.to_string()));
            match of_type {
                Some(t) if t.to_lowercase().contains(kind) => capital(&t),
                Some(t) => format!("{}, {t}", capital(kind)),
                None if name.strip_prefix(kind).is_some_and(|n| n.trim().parse::<usize>().is_ok()) => capital(kind),
                None => capital(name),
            }
        })
        .collect();
    let set_down = |e: &view::ElementRows| e.kind.allowance_by().is_some_and(|(figure, _)| figure.is_none());
    // The second of one thing set down goes by the first's name and a number: "Pendant light 2".
    let without_number = |what: String| -> String {
        let Some((first, n)) = what.rsplit_once(' ').and_then(|(first, n)| Some((first.to_string(), n.parse::<usize>().ok()?))) else { return what };
        let named = |name: &str| name.eq_ignore_ascii_case(&first);
        let of_it = elements.iter().filter(|e| set_down(e) && (named(&e.name) || e.name.rsplit_once(' ').is_some_and(|(f, n)| named(f) && n.parse::<usize>().is_ok()))).count();
        if (2..=of_it).contains(&n) && elements.iter().any(|e| set_down(e) && named(&e.name)) { first } else { what }
    };
    // Each with how many it is for: 1, and for things set down those that read alike and have a figure.
    let mut each: Vec<(String, Option<f64>, String, String, usize, bool)> = Vec::new();
    for (what, (path, name, d)) in said.into_iter().zip(on) {
        let set_down = elements.iter().any(|e| &e.path == path && set_down(e));
        let what = if set_down { without_number(what) } else { what };
        match each.iter_mut().find(|x| set_down && x.5 && x.0 == what && x.1.is_some() == d.value.is_some()) {
            Some(x) => {
                x.1 = x.1.zip(d.value).map(|(a, b)| crate::lines::cents(a + b));
                x.4 += 1;
            }
            None => each.push((what, d.value, path.clone(), name.clone(), 1, set_down)),
        }
    }
    let alike: Vec<bool> = each.iter().map(|x| each.iter().filter(|y| y.0 == x.0).count() > 1).collect();
    each.into_iter()
        .zip(alike)
        .map(|((what, sum, path, name, n, _), alike)| match (n, alike) {
            (1, false) => (what, sum, path),
            // Two that go by the thing's own name already are told apart by where they are.
            (1, true) => match names.get(&path) {
                Some(apart) if apart.to_lowercase().starts_with(&format!("{}, ", what.to_lowercase())) => (capital(apart), sum, path),
                apart => (format!("{what} ({})", apart.unwrap_or(&name)), sum, path),
            },
            (n, _) => (format!("{what} ({n})"), sum, path),
        })
        .collect()
}

/// What has no price yet, by the line's own name and what it is on, in the order of the estimate: "Brick veneer on 4 walls", "Hang the door on
/// front door", and of the job itself "Final cleaning". Each with how many items of work it is.
fn no_price_by_name(est: &view::Estimate, names: &HashMap<String, String>) -> Vec<(String, usize)> {
    let mut each: Vec<(&str, Kind, Vec<&view::SheetLine>)> = Vec::new();
    for (l, _) in est.lines_left_out().filter(|(l, _)| l.class.is_some()) {
        match each.iter_mut().find(|x| x.0 == l.description && x.1 == l.kind) {
            Some(x) => x.2.push(l),
            None => each.push((&l.description, l.kind, vec![l])),
        }
    }
    each.into_iter()
        .map(|(what, kind, lines)| {
            let on: std::collections::BTreeSet<&str> = lines.iter().map(|l| l.path.as_str()).collect();
            let said = match (kind, on.len()) {
                (Kind::Job, _) => what.to_string(),
                (kind, _) if of_the_roof(kind) => format!("{what} on the roof"),
                (_, 1) => format!("{what} on {}", names.get(&lines[0].path).unwrap_or(&lines[0].element)),
                (kind, n) => format!("{what} on {}", so_many_drawn(kind, n)),
            };
            (capital(&said), lines.len())
        })
        .collect()
}

/// "has" of one thing and "have" of several, by the first of its name: "Brick veneer", "Studs, 2x6", "Brick ties and flashing".
fn has_or_have(named: &str) -> &'static str {
    let first = named.split(" on ").next().unwrap_or(named).split(',').next().unwrap_or(named);
    if first.contains(" and ") || first.ends_with('s') && !first.ends_with("ss") { "have" } else { "has" }
}

/// `total` shared out in proportion to `costs`, to the cent: each share is `total` x its cost / the costs together,
/// cut to the cent below, and the cents left over go one each to the largest remainders (the earlier of two alike).
/// The shares add up to `total` exactly. None where the costs come to nothing to share by.
pub fn share_out(total: f64, costs: &[f64]) -> Option<Vec<f64>> {
    let cents = |x: f64| (crate::lines::cents(x) * 100.0).round() as i128;
    let costs: Vec<i128> = costs.iter().map(|c| cents(*c)).collect();
    let (total, sum) = (cents(total), costs.iter().sum::<i128>());
    if sum <= 0 {
        return None;
    }
    let mut shares: Vec<i128> = costs.iter().map(|c| (total * c).div_euclid(sum)).collect();
    let mut order: Vec<usize> = (0..costs.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((total * costs[i]).rem_euclid(sum)));
    // The remainders add up to a whole number of cents, fewer than there are shares.
    let left = (total - shares.iter().sum::<i128>()) as usize;
    for &i in order.iter().take(left) {
        shares[i] += 1;
    }
    Some(shares.into_iter().map(|c| c as f64 / 100.0).collect())
}

/// What of the price rests on what is still to be checked: the verify list's own total, which is in cost, with the
/// share of overhead and profit the parts carry (`carried` over `cost`). An allowance carries none, so what of the
/// total is allowances is read off the list itself, made again with every allowance at nothing.
fn riding_in_the_price(job: &mut Job, riding: f64, est: &view::Estimate, carried: f64, cost: f64) -> f64 {
    let cents = crate::lines::cents;
    let of_the_parts = if est.allowance_on.is_empty() {
        riding
    } else {
        let without = file::load(&file::save(job)).ok().and_then(|(mut copy, _)| {
            for (path, _, _) in &est.allowance_on {
                let e = copy.find(path)?;
                copy.world.get_mut::<Allowance>(e)?.rate.value = Some(0.0);
            }
            copy.derive();
            vif::vif(&mut copy).riding
        });
        without.unwrap_or(riding)
    };
    let share = if cost > 0.0 { of_the_parts * carried / cost } else { of_the_parts };
    cents(share + (riding - of_the_parts))
}

/// The page for this job, made on `day` (`2026-12-25`, or a moment of it as `job::now` writes one).
pub fn proposal(job: &mut Job, day: &str) -> Proposal {
    let est = view::estimate(job);
    let pricing = view::pricing(job);
    let checks = vif::vif(job);
    let price = est.price.value;

    // The parts with anything in them, each with its cost, and how many items of each wait for a price. A line with
    // neither a part nor a cost type is in no division's total: the job cost alone leaves it out, and it is other work.
    let waits = |t: &view::MoneyTotal| t.left_out.len();
    let mut costs: Vec<(&'static str, Option<f64>, usize)> = est.divisions.iter().map(|d| (part_name(d.division), d.total.value, waits(&d.total))).collect();
    let placed: usize = costs.iter().map(|c| c.2).sum::<usize>() + waits(&est.allowances);
    costs.push((OTHER_WORK, est.no_division.value, waits(&est.job_cost).saturating_sub(placed)));
    costs.retain(|c| c.1.is_some() || c.2 > 0);

    // What the parts carry is the price less the allowances, which stay at the figure the estimate carries.
    let allowances = est.allowances.value.unwrap_or(0.0);
    let priced: Vec<f64> = costs.iter().filter_map(|c| c.1).collect();
    let carried = price.map(|p| crate::lines::cents(p - allowances));
    let shares = carried.and_then(|c| share_out(c, &priced));
    let mut parts: Vec<Part> = Vec::new();
    if price.is_some() && shares.is_none() {
        parts.push(Part { name: ALL_THE_WORK, amount: price });
        parts.extend(costs.iter().filter(|c| c.1.is_none()).map(|c| Part { name: c.0, amount: None }));
    } else {
        let mut shares = shares.unwrap_or_default().into_iter();
        parts.extend(costs.iter().map(|c| Part { name: c.0, amount: c.1.and_then(|_| shares.next()) }));
        if !est.allowance_on.is_empty() {
            parts.push(Part { name: ALLOWANCES, amount: est.allowances.value });
        }
    }

    // Of those, the ones that have a price and want a cost type (contract 533A point 1).
    let mut untyped: Vec<(&'static str, usize)> = Vec::new();
    for l in est.no_type_lines() {
        let part = l.division.map_or(OTHER_WORK, part_name);
        match untyped.iter_mut().find(|u| u.0 == part) {
            Some(u) => u.1 += 1,
            None => untyped.push((part, 1)),
        }
    }
    let of_untyped = |part: &str| untyped.iter().find(|u| u.0 == part).map_or(0, |u| u.1);
    let mut waiting: Vec<(&'static str, usize)> = costs.iter().map(|c| (c.0, c.2.saturating_sub(of_untyped(c.0)))).collect();
    waiting.push((ALLOWANCES, waits(&est.allowances)));
    waiting.retain(|w| w.1 > 0);

    let mut off: Vec<(Kind, usize)> = Vec::new();
    for e in pricing.elements.iter().filter(|e| e.all_off && e.allowance.is_none()) {
        match off.iter_mut().find(|k| k.0 == e.kind) {
            Some(k) => k.1 += 1,
            None => off.push((e.kind, 1)),
        }
    }

    let (to_decide, yet): (Vec<(Kind, usize)>, Vec<(Kind, usize)>) = pricing.not_priced.iter().copied().partition(|k| !nothing_to_choose(k.0));
    let with_dollars = checks.questions.iter().filter(|q| q.dollars.is_some()).count();

    // A total that leaves something out reads Assumed for that alone, and the page says that apart.
    let markup_assumed = est.markup.as_ref().is_some_and(|m: &Markup| m.overhead.status != Status::Known || m.profit.status != Status::Known);
    let at_old_price = view::at_the_old_price(job, &est);
    let assumed = !at_old_price.is_empty() || est.price.status != Status::Known && (est.job_cost.left_out.is_empty() || est.job_cost.assumed != 0.0 || est.job_cost.unknown != 0.0 || markup_assumed);

    // Some of the roof is priced where a thing of it carries an allowance or a line that is on, or where some of it
    // is unpriced and some switched off: then neither is "the roof" whole.
    let roof_in = |list: &[(Kind, usize)]| list.iter().any(|k| of_the_roof(k.0));
    let part_of_roof = pricing.elements.iter().any(|e| of_the_roof(e.kind) && (e.allowance.is_some() || !e.all_off)) || (roof_in(&pricing.not_priced) && roof_in(&off));
    let names = names_apart(job);
    let buys = what_each_buys(job, &est.allowance_on, &names);

    // No more of the price can rest on the checks than there is of it.
    let riding = match (price, carried, checks.riding) {
        (Some(p), Some(c), Some(r)) => Some(riding_in_the_price(job, r, &est, c, priced.iter().sum()).min(p)),
        _ => None,
    };
    let against = against(&est, &pricing, &names);
    let mut page = Proposal {
        builder: job.builder().map(str::to_string),
        title: job.world.get::<JobInfo>(job.root()).map(|j| j.title.clone()).unwrap_or_default(),
        day: day_said(day),
        price,
        sent: Vec::new(),
        changed: 0,
        not_sent: price.is_none() && crate::copyback::price_not_sent(job),
        at_old_price,
        no_price: no_price_by_name(&est, &names),
        assumed,
        against,
        buying: bought(job, &est),
        waiting,
        untyped,
        parts,
        allowance_at: buys.iter().map(|b| b.2.clone()).collect(),
        allowances: buys.into_iter().map(|(what, sum, _)| (what, sum)).collect(),
        not_priced: drawn_said(&to_decide, part_of_roof),
        not_priced_yet: drawn_said(&yet, part_of_roof),
        switched_off: drawn_said(&off, part_of_roof),
        to_check: with_dollars,
        to_check_no_dollars: checks.questions.len() - with_dollars,
        riding,
        fit_checked: checks.clashes_not_tested.is_none(),
        good_until: None,
        past: false,
        made: day.to_string(),
    };
    if let Some(sent) = crate::copyback::price_sent(job) {
        let since = crate::copyback::what_changed_since(job).unwrap_or_default();
        sent.put_on(&mut page, &since);
    }
    page
}

/// Words one after another: "floor, base and ceiling".
pub(crate) fn listed(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [many @ .., last] => format!("{} and {last}", many.join(", ")),
    }
}

/// Each allowance something is chosen on, set against it. What was chosen is over it by the difference of the two and the overhead
/// and profit on that difference, as the price has them; the difference itself is at cost, as the allowance is (contract 542H point 4).
fn against(est: &view::Estimate, pricing: &view::Pricing, names: &HashMap<String, String>) -> Vec<Against> {
    let cents = crate::lines::cents;
    let rate = |of: fn(&Markup) -> &crate::Val<f64>| est.markup.as_ref().and_then(|m| of(m).value);
    let (overhead, profit) = (rate(|m| &m.overhead), rate(|m| &m.profit));
    let mut out = Vec::new();
    for e in pricing.elements.iter().filter(|e| e.not_new.is_none() && e.allowance.is_some()) {
        let Some(at) = &e.rate else { continue };
        // The lines on it that it stands in for (`lines::under_allowance`), and what of the work each is, in the order they stand.
        let on: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.path == e.path && !l.off && l.for_allowance).collect();
        let settled = e.carry == Some(Carry::Lines);
        let of_room = |l: &view::SheetLine| {
            // By the word, not by its letters: "Drywall screws" on a ceiling is not the walls (call 558).
            let (d, by) = (l.description.to_lowercase(), &l.quantity.formula);
            if d.contains("ceiling") {
                Some("ceiling")
            } else if by.contains("base_run") || d.contains("base") {
                Some("base")
            } else if by.contains("wall_area") || d.split(|c: char| !c.is_alphanumeric()).any(|w| w == "wall" || w == "walls") {
                Some("walls")
            } else {
                by.contains("floor_area").then_some("floor")
            }
        };
        let mut what: Vec<&str> = Vec::new();
        if e.kind == Kind::Room {
            for w in ["floor", "base", "walls", "ceiling"] {
                if on.iter().any(|l| of_room(l) == Some(w)) {
                    what.push(w);
                }
            }
        }
        let figure = e.figure.as_ref().and_then(|(_, unit, d)| Some(format!(" on {} {unit}", view::figure(d.value?, 2))));
        let priced_at = at.value.map(|x| format!("{}{}", view::money(x), at.unit.trim_start_matches('$'))).unwrap_or_else(|| "no rate yet".into());
        // On a copy sent without it there is a rate, and it is the builder's to send (contract 542H point 3).
        let not_sent = at.value.is_none() && at.source == crate::copyback::KEPT;
        let whose = if what.is_empty() { String::new() } else { format!("for its {}, ", listed(&what)) };
        // What was chosen is the thing bought, and not the setting of it.
        let mut chosen: Vec<String> = Vec::new();
        for l in on.iter().filter(|l| matches!(l.class, None | Some(Class::Material | Class::Subcontract))) {
            let said = l.made_of.as_ref().map_or(l.description.as_str(), |m| m.as_str()).to_string();
            if !chosen.contains(&said) {
                chosen.push(said);
            }
        }
        if chosen.is_empty() && !settled {
            continue;
        }
        let allowance = e.allowance.as_ref().and_then(|d| d.value);
        // Only a detail that is whole is set against it: the rest is not known yet.
        let cost = e.against.as_ref().and_then(|d| d.value);
        let over = allowance.zip(cost).zip(overhead.zip(profit)).map(|((a, d), (o, p))| {
            let cost = cents(d - a);
            let with_overhead = cost + cents(cost * o / 100.0);
            cents(with_overhead + cents(with_overhead * p / 100.0))
        });
        let terms = if not_sent { format!("{whose}{RATE_NOT_SENT}") } else { format!("{whose}{priced_at}{}", figure.unwrap_or_default()) };
        out.push(Against { name: capital(names.get(&e.path).unwrap_or(&e.name)), terms, allowance, chosen: chosen.join(", "), over, settled, cost, cost_not_sent: false, each: chosen, since: None });
    }
    out
}

/// The allowance on this thing set against what is chosen on it, for a reply to the builder: `Against::said` has its words.
pub fn against_on(job: &mut Job, path: &str) -> Option<Against> {
    let (est, mut pricing) = (view::estimate(job), view::pricing(job));
    pricing.elements.retain(|e| e.path == path);
    against(&est, &pricing, &HashMap::new()).pop()
}

pub(crate) fn capital(name: &str) -> String {
    let mut c = name.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// A day as it is read in the States: "December 25, 2026". What is no such day is left as it was written.
fn day_said(day: &str) -> String {
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let date = day.split('T').next().unwrap_or(day);
    let mut n = date.split('-').map(|p| p.parse::<usize>().ok());
    match (n.next().flatten(), n.next().flatten().and_then(|m| MONTHS.get(m.wrapping_sub(1))), n.next().flatten()) {
        (Some(y), Some(month), Some(d)) => format!("{month} {d}, {y}"),
        _ => day.to_string(),
    }
}

/// A day given as 2027-01-31 that is one: the month has that many days.
fn a_day(date: &str) -> bool {
    let n: Vec<&str> = date.split('-').collect();
    let [y, m, d] = n.as_slice() else { return false };
    if y.len() != 4 || m.len() > 2 || d.len() > 2 || !n.iter().all(|p| p.bytes().all(|b| b.is_ascii_digit())) {
        return false;
    }
    let (Ok(y), Ok(m), Ok(d)) = (y.parse::<u32>(), m.parse::<u32>(), d.parse::<u32>()) else { return false };
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(leap),
        _ => 0,
    };
    d >= 1 && d <= days
}

/// Whose price or request it is, as every page that says so says it (call 505): "from Example Homes".
pub(crate) fn from(builder: &str) -> String {
    format!("from {builder}")
}

/// One row of the page.
pub(crate) enum Row {
    Title(String),
    /// Whose price it is.
    From(String),
    /// The day it is made.
    Day(String),
    /// The Price at the head of the page.
    Price(String),
    /// What the price is short of, or that it was not sent: beside the price, in its size of type (contract 538I points 4 and 5).
    Short(String),
    /// That the price is not firm: set as plainly as the price.
    NotFirm(&'static str),
    Heading(&'static str),
    /// A name with its amount at the right, and the thing it is on where it is on one.
    Amount(String, String, Option<String>),
    /// A thing that is bought, what it is, and whether that is still assumed.
    Bought(String, String, bool),
    /// The last of a list of amounts, under a rule.
    Total(&'static str, String),
    Line(String),
    /// How long the price is good, apart from what stands above it.
    GoodUntil(String),
}

impl Proposal {
    /// What says the price is not firm, where it is not: it rests on something assumed, or dollars ride on the list to
    /// verify (call 469 point 2). A price that is not there says so itself.
    pub fn not_firm(&self) -> Option<&'static str> {
        self.price?;
        if self.assumed {
            return Some(NOT_FIRM);
        }
        self.riding.is_some_and(|x| x > 0.0).then_some("Not firm yet: part of it is still to be checked on site")
    }

    /// Say how long the price is good: a day written 2027-01-31.
    pub fn good_until(&mut self, date: &str) -> Result<(), String> {
        if !a_day(date) {
            return Err(format!("{date:?} is no date: write it as 2027-01-31"));
        }
        self.good_until = Some(day_said(date));
        let ymd = |d: &str| d.split('T').next().unwrap_or(d).split('-').map(|p| p.parse::<u32>().ok()).collect::<Option<Vec<u32>>>();
        self.past = ymd(date).zip(ymd(&self.made)).is_some_and(|(until, made)| until < made);
        Ok(())
    }

    /// What is chosen over its allowance and not in the price, for beside the price: "$5,234.08 more than the price for what is over an
    /// allowance: see below" (contracts 538H and 542H). What is under one takes nothing from what is over another. None where nothing is over.
    fn over_said(&self) -> Option<String> {
        self.price?;
        let over: Vec<f64> = self.against.iter().filter(|a| !a.settled).filter_map(|a| a.over).filter(|x| *x > 0.0).collect();
        let on = if over.len() == 1 { "an allowance".to_string() } else { view::so_many(over.len(), "allowance") };
        (!over.is_empty()).then(|| format!("{} more than the price for what is over {on}: see below", view::money(crate::lines::cents(over.iter().sum()))))
    }

    /// What the builder is told of a day that is past; the page says it too (contract 538I point 6).
    pub fn past_said(&self) -> Option<String> {
        self.good_until.as_ref().filter(|_| self.past).map(|day| format!("the price was good until {day}: that day is past"))
    }

    /// What the price does not cover, by count (contract 538I point 2): what it leaves out, what is at an old price, what is over an
    /// allowance that is carried, and what was changed since it was sent. Empty where it covers everything drawn.
    fn not_covered(&self) -> Vec<String> {
        let so_many = view::so_many;
        let of_allowances = self.waiting.iter().filter(|w| w.0 == ALLOWANCES).map(|w| w.1).sum::<usize>();
        let items = self.waiting.iter().chain(&self.untyped).map(|w| w.1).sum::<usize>() - of_allowances;
        let over = self.against.iter().filter(|a| !a.settled && a.over.is_some_and(|x| x > 0.0)).count();
        let mut out = Vec::new();
        let mut put = |n: usize, said: String| if n > 0 { out.push(said) };
        put(items, format!("{} of work", so_many(items, "item")));
        put(of_allowances, format!("{} with no price", so_many(of_allowances, "allowance")));
        for bare in self.not_priced.iter().chain(&self.not_priced_yet).chain(&self.switched_off) {
            put(1, bare.replace("The roof", "the roof").replace("Part of", "part of"));
        }
        put(self.at_old_price.len(), format!("{} at the price of what {} replaced", so_many(self.at_old_price.len(), "thing"), if self.at_old_price.len() == 1 { "it" } else { "they" }));
        put(over, format!("{} over {} allowance", so_many(over, "thing"), if over == 1 { "its" } else { "their" }));
        put(self.changed, format!("{} changed since it was sent", so_many(self.changed, "thing")));
        out
    }

    /// The page, row by row: the one place its words are put together.
    pub(crate) fn rows(&self) -> Vec<Row> {
        let money = |x: Option<f64>| x.map_or_else(|| if self.not_sent { "not sent" } else { NO_PRICE }.to_string(), view::money);
        let mut rows = vec![Row::Title(self.title.clone())];
        rows.extend(self.builder.as_deref().map(|b| Row::From(from(b))));
        rows.extend([Row::Day(self.day.clone()), if self.not_sent { Row::Short(NOT_SENT.into()) } else { Row::Price(money(self.price)) }]);
        rows.extend(self.sent.iter().cloned().map(Row::Line));
        rows.extend(self.over_said().map(Row::Line));
        if let Some(said) = self.not_firm() {
            rows.push(Row::NotFirm(said));
        }
        rows.extend(view::at_the_old_price_said(&self.at_old_price).filter(|_| self.price.is_some()).map(Row::Line));
        let bare: Vec<&str> = self.not_priced.iter().chain(&self.not_priced_yet).map(String::as_str).collect();
        // What has no price is named with the price it is not in, the first few of it (contract 538I point 5).
        if self.price.is_some() && !(self.no_price.is_empty() && bare.is_empty()) {
            const NAMED: usize = 3;
            rows.extend(self.no_price.iter().take(NAMED).map(|(what, _)| Row::Short(format!("{what} {} no price yet", has_or_have(what)))));
            let more: usize = self.no_price.iter().skip(NAMED).map(|x| x.1).sum();
            if more > 0 {
                rows.push(Row::Short(format!("{} of work {} no price yet", view::so_many(more, "more item"), if more == 1 { "has" } else { "have" })));
            }
            if !bare.is_empty() {
                rows.push(Row::Short(format!("Leaves out: {}, not priced", bare.join(", ").replace("The roof", "the roof"))));
            }
            let one = match (self.no_price.as_slice(), bare.as_slice()) {
                ([(what, _)], []) => has_or_have(what) == "has",
                ([], [bare]) => bare.starts_with("1 ") || bare.ends_with("the roof") || *bare == "The roof",
                _ => false,
            };
            rows.push(Row::Short(format!("The price will go up when {}", if one { "it has one" } else { "they have one" })));
        }
        let n: usize = self.waiting.iter().map(|w| w.1).sum();
        if n > 0 && !self.not_sent {
            // An allowance with no price yet is an allowance, by its own name, and not an item of work.
            let (of_allowances, items): (Vec<_>, Vec<_>) = self.waiting.iter().copied().partition(|w| w.0 == ALLOWANCES);
            let (of_allowances, of_items) = (of_allowances.iter().map(|w| w.1).sum::<usize>(), items.iter().map(|w| w.1).sum::<usize>());
            let named: Vec<&str> = self.allowances.iter().filter(|a| a.1.is_none()).map(|a| a.0.as_str()).collect();
            let mut whose: Vec<String> = match items.as_slice() {
                [(name, _)] if of_allowances == 0 => vec![name.to_string()],
                many => many.iter().map(|(name, n)| format!("{name} {n}")).collect(),
            };
            whose.extend((of_allowances > 0).then(|| format!("{}{}", if of_items > 0 { "Allowances: " } else { "" }, named.join(", "))));
            let whose = whose.join("; ");
            let work = (of_items > 0).then(|| format!("{} of work", view::so_many(of_items, "item")));
            let what = work.into_iter().chain((of_allowances > 0).then(|| view::so_many(of_allowances, "allowance"))).collect::<Vec<_>>().join(" and ");
            rows.push(Row::Line(match self.price {
                Some(_) => format!("It leaves out {what} with no price yet: {whose}"),
                None => format!("{what} {} no price yet: {whose}", if n == 1 { "has" } else { "have" }),
            }));
        }
        let untyped: usize = self.untyped.iter().map(|u| u.1).sum();
        if untyped > 0 && !self.not_sent {
            let whose = match self.untyped.as_slice() {
                [(name, _)] => name.to_string(),
                many => many.iter().map(|(name, n)| format!("{name} {n}")).collect::<Vec<_>>().join("; "),
            };
            let what = format!("{} of work", view::so_many(untyped, "item"));
            let are = if untyped == 1 { "is" } else { "are" };
            rows.push(Row::Line(match self.price {
                Some(_) => format!("It leaves out {what} that {are} priced and not yet in this price: {whose}"),
                None => format!("{what} {are} priced and not yet in a price: {whose}"),
            }));
        }
        // What is drawn and not priced is said with the price it is not in, and is not a thing to choose (contract 533E point 5).
        if !bare.is_empty() && self.price.is_none() {
            rows.push(Row::Line(format!("Drawn, not priced: {}", bare.join(", ").replace("The roof", "the roof"))));
        }
        if !self.buying.is_empty() {
            rows.push(Row::Heading("What you are buying"));
            let assumed = |b: &Bought| b.status != Status::Known;
            rows.extend(self.buying.iter().map(|b| Row::Bought(b.what.clone(), b.said.clone(), assumed(b))));
            if self.buying.iter().any(assumed) {
                rows.push(Row::Line(NOT_MEASURED.into()));
            }
        }
        if !self.parts.is_empty() {
            rows.push(Row::Heading("The work, by part"));
            if self.not_sent {
                // What the work is, and no column of money that is not there.
                rows.extend(self.parts.iter().map(|p| Row::Line(p.name.to_string())));
            } else {
                rows.extend(self.parts.iter().map(|p| Row::Amount(p.name.to_string(), money(p.amount), None)));
                rows.push(Row::Total(PRICE, money(self.price)));
            }
        }
        let said = |list: &[String], why: &str| -> Vec<Row> { list.iter().map(|s| Row::Line(format!("{s} {} {why}", if s.starts_with("1 ") || s.ends_with("the roof") || s == "The roof" { "is" } else { "are" }))).collect() };
        // How far what was chosen is over its allowance or under it, said the way the money goes (contract 538H).
        let set_against = |rows: &mut Vec<Row>, a: &Against| {
            rows.extend(a.said().into_iter().map(|said| Row::Line(format!("  {said}"))));
        };
        // What is on it now is not what the price has: that is said, and what was priced as that (contract 542H point 5).
        let chosen = |rows: &mut Vec<Row>, a: &Against, word: &str| {
            let was = if a.chosen.is_empty() { "nothing yet" } else { &a.chosen };
            match &a.since {
                Some(now) => rows.extend([format!("  Changed since: {now}; not in this price"), format!("  As priced: {was}")].map(Row::Line)),
                None => rows.push(Row::Line(format!("  {word}: {was}"))),
            }
        };
        if !self.allowances.is_empty() {
            rows.push(Row::Heading("Yours to decide"));
            let at = self.allowance_at.iter().map(Some).chain(std::iter::repeat(None));
            rows.extend(self.allowances.iter().zip(at).map(|((what, x), at)| Row::Amount(format!("Allowance: {what}"), money(*x), at.cloned())));
            for a in self.against.iter().filter(|a| !a.settled) {
                rows.push(Row::Line(format!("{}: {}", a.name, a.terms)));
                chosen(&mut rows, a, "Chosen");
                set_against(&mut rows, a);
            }
            if self.price.is_some() {
                let others = self.parts.iter().any(|p| p.name != ALLOWANCES && p.name != ALL_THE_WORK && p.amount.is_some());
                rows.push(Row::Line(if others { ALLOWANCE_TERMS_SHARED } else { ALLOWANCE_TERMS }.into()));
            }
        }
        // An allowance taken off for what was chosen is not gone without a word.
        if self.against.iter().any(|a| a.settled) {
            rows.push(Row::Heading("Settled"));
            for a in self.against.iter().filter(|a| a.settled) {
                rows.push(Row::Line(if self.not_sent && a.terms.ends_with(RATE_NOT_SENT) { format!("{}: {}", a.name, a.terms) } else { format!("{}: the allowance was {}, {}", a.name, money(a.allowance), a.terms) }));
                chosen(&mut rows, a, "In its place");
                set_against(&mut rows, a);
            }
        }
        // That it covers everything is said only of a price that is there and does.
        let short = self.not_covered();
        if short.is_empty() && self.price.is_some() {
            rows.push(Row::Heading("Included"));
            rows.push(Row::Line("The price covers everything drawn".into()));
        }
        if !self.switched_off.is_empty() {
            rows.push(Row::Heading("Not included"));
            rows.extend(said(&self.switched_off, "drawn and left out of this price"));
        }
        if !short.is_empty() && self.price.is_some() {
            rows.push(Row::Heading("Not covered"));
            rows.push(Row::Line(format!("The price does not cover: {}; see above", short.join(", "))));
        }
        let rest = self.to_check_no_dollars;
        if self.to_check + rest > 0 || !self.fit_checked {
            rows.push(Row::Heading("Still to be checked on site"));
            let things = view::so_many(self.to_check, "thing");
            match self.riding {
                Some(x) if self.to_check > 0 => rows.push(Row::Line(format!("{} of this price rests on {things}", view::money(x)))),
                None if self.to_check > 0 => rows.push(Row::Line(things)),
                _ => {}
            }
            if rest > 0 {
                // They are nothing to pay for: they are to be looked at on site (call 499).
                rows.push(Row::Line(if self.not_sent { format!("{rest} to check") } else { format!("{rest}{} to check; no cost is tied to {}", if self.to_check > 0 { " more" } else { "" }, if rest == 1 { "it" } else { "them" }) }));
            }
            if !self.fit_checked {
                rows.push(Row::Line("Whether everything drawn fits together".into()));
            }
        }
        if let Some(day) = &self.good_until {
            rows.push(Row::GoodUntil(format!("Price {} until {day}", if self.past { "was good" } else { "good" })));
        }
        rows
    }

    /// The page printed.
    pub fn text(&self) -> String {
        const WIDE: usize = 60;
        let beside = |name: &str, amount: &str| format!("{name}{}{amount}", " ".repeat(WIDE.saturating_sub(name.chars().count() + amount.chars().count()).max(2)));
        let mut out = String::new();
        for row in self.rows() {
            let line = match row {
                Row::Title(t) => t,
                Row::From(t) | Row::Day(t) | Row::Line(t) => format!("  {t}"),
                Row::NotFirm(t) => format!("  {t}"),
                Row::Short(t) if self.not_sent => format!("\n{t}"),
                Row::Short(t) => format!("  {t}"),
                Row::GoodUntil(t) => format!("\n{t}"),
                Row::Price(x) => format!("\n{}", beside(PRICE, &x)),
                Row::Heading(t) => format!("\n{t}"),
                Row::Amount(name, x, _) => beside(&format!("  {name}"), &x),
                Row::Bought(what, said, assumed) => two_columns(&what, &said, assumed, WIDE),
                Row::Total(name, x) => format!("  {}\n{}", "-".repeat(WIDE - 2), beside(&format!("  {name}"), &x)),
            };
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out
    }

    /// The page lettered: a letter sheet, its lettering as large as lets everything on it; where the least that reads on
    /// a phone is still too tall, its lines are set closer, and only then is the sheet made longer, so that it is one page
    /// and nothing is dropped.
    fn lettered(&self) -> typed::Typed {
        const SHEET: f32 = 792.0;
        const SMALLEST: f32 = 12.6;
        let rows = self.rows();
        let mut size = 14.0;
        while size > SMALLEST && laid(&rows, size, 1.0, SHEET).1 > SHEET {
            size = (size - 0.35_f32).max(SMALLEST);
        }
        // How much of the room between its lines is kept.
        const CLOSEST: f32 = 0.4;
        let mut room = 1.0;
        while room > CLOSEST && laid(&rows, size, room, SHEET).1 > SHEET {
            room = (room - 0.05_f32).max(CLOSEST);
        }
        let needs = laid(&rows, size, room, SHEET).1;
        laid(&rows, size, room, needs.max(SHEET)).0
    }

    /// The page's rules, and the box of each run of its lettering.
    pub fn drawing(&self) -> Drawing {
        self.lettered().drawing
    }

    /// The page as a PDF file, its lettering text in Helvetica.
    pub fn pdf(&self) -> Vec<u8> {
        self.lettered().pdf(&self.title, &format!("Proposal, {}", self.day))
    }
}

/// A name and what it is, in two columns: what does not fit in `wide` goes on under itself, and its mark stands on a line
/// of its own.
fn two_columns(what: &str, said: &str, assumed: bool, wide: usize) -> String {
    const COLUMN: usize = 24;
    let broken = |text: &str, wide: usize| -> Vec<String> {
        let mut out = vec![String::new()];
        for word in text.split_whitespace() {
            let line = out.last_mut().expect("one line at the least");
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > wide {
                out.push(word.to_string());
            } else {
                line.push_str(if line.is_empty() { "" } else { " " });
                line.push_str(word);
            }
        }
        out
    };
    let mut names = broken(what, COLUMN - 4);
    let mut each = broken(said, wide - COLUMN);
    each.extend(assumed.then(|| ASSUMED.to_string()));
    // A long name is whole before what it is begins, so the page is read in order.
    let from = names.len() - 1;
    each.splice(0..0, vec![String::new(); from]);
    names.resize(each.len(), String::new());
    names.iter().zip(&each).map(|(n, s)| format!("{:<COLUMN$}{s}", format!("  {n}")).trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

/// The rows lettered `h` points from the top of a sheet `sheet` points long, `room` of the usual space between them, and
/// how long a sheet they need.
fn laid(rows: &[Row], h: f32, room: f32, sheet: f32) -> (typed::Typed, f32) {
    const WIDTH: f32 = 612.0;
    const MARGIN: f32 = 45.0;
    let (left, right) = (MARGIN, WIDTH - MARGIN);
    let mut d = typed::Typed::new(WIDTH, sheet);
    // Where the baseline of the last line of lettering is, from the top of the sheet.
    let mut down = MARGIN;
    // Lettering down the page from `x`, broken at words to `wide`: each line `size`, with `over` above the first.
    let write = |d: &mut typed::Typed, down: &mut f32, text: &str, x: f32, size: f32, bold: bool, wide: f32, over: f32, faint: bool| {
        for (i, line) in typed::lines_of(text, size, bold, wide).iter().enumerate() {
            *down += if i == 0 { over * room + size } else { size * (1.05 + 0.2 * room) };
            d.text(line, (x, sheet - *down), size, bold, if faint { FAINT } else { INK });
        }
    };
    let at_right = |d: &mut typed::Typed, down: f32, text: &str, size: f32, bold: bool| d.text(text, (right - typed::width(text, size, bold), sheet - down), size, bold, INK);
    let rule = |d: &mut typed::Typed, y: f32, width: f32| d.drawing.line(vec![(left, sheet - y), (right, sheet - y)], width, INK, None, false);
    for row in rows {
        match row {
            Row::Title(t) => write(&mut d, &mut down, t, left, h * 1.3, true, right - left, 0.0, false),
            Row::From(t) => write(&mut d, &mut down, t, left, h, false, right - left, h * 0.4, false),
            Row::Day(t) => write(&mut d, &mut down, t, left, h, false, right - left, h * 0.4, true),
            Row::Price(x) => {
                write(&mut d, &mut down, PRICE, left, h * 1.6, true, right - left, h * 1.2, false);
                at_right(&mut d, down, x, h * 1.6, true);
            }
            Row::NotFirm(t) => write(&mut d, &mut down, t, left, h * 1.15, true, right - left, h * 0.6, false),
            Row::Short(t) => write(&mut d, &mut down, t, left, h * 1.6, true, right - left, h * 0.6, false),
            Row::Heading(t) => {
                write(&mut d, &mut down, t, left, h, true, right - left, h * 1.2, false);
                down += h * 0.45 * room;
                rule(&mut d, down, 1.0);
            }
            Row::Amount(name, x, _) => {
                write(&mut d, &mut down, name, left, h, false, right - left - typed::width(x, h, false) - 2.0 * h, h * 0.4, false);
                at_right(&mut d, down, x, h, false);
            }
            // The name to the left, and what it is in a column of its own beside it.
            Row::Bought(what, said, assumed) => {
                let (at, gap) = (left + (right - left) * 0.3, h);
                let mut under = down;
                write(&mut d, &mut under, what, left, h, false, at - left - gap, h * 0.4, false);
                write(&mut d, &mut down, said, at, h, false, right - at, h * 0.4, false);
                if *assumed {
                    write(&mut d, &mut down, ASSUMED, at, h, false, right - at, h * 0.2, true);
                }
                down = down.max(under);
            }
            Row::Total(name, x) => {
                down += h * 0.5 * room;
                rule(&mut d, down, 0.5);
                write(&mut d, &mut down, name, left, h, true, right - left, h * 0.4, false);
                at_right(&mut d, down, x, h, true);
            }
            Row::Line(t) => write(&mut d, &mut down, t, left, h, false, right - left, h * 0.45, false),
            Row::GoodUntil(t) => write(&mut d, &mut down, t, left, h, true, right - left, h * 2.0, false),
        }
    }
    (d, down + MARGIN)
}
