//! The homeowner's page: one page with the Price, the work by part, what is theirs to decide (each allowance, each
//! thing drawn and not priced), what is still to be checked on site and how long the price is good (contract 461H;
//! `record/research/survey-homeowner-page-1225.md`; calls 463 and 469). **It is one content**: the printed page
//! (`text`), the PDF (`pdf`) and the web page (`page::page`) are all made from `rows` and say the same, word for word.
//!
//! It is a reading of the one estimate, as the three lenses of `export` are, and works out nothing of the
//! estimate again: the price, the divisions, the allowances and what is left out are `view::estimate`'s, what
//! nothing is priced on is `view::pricing`'s, and what is to check is `vif::vif`'s. The one thing worked here is
//! how the overhead and the profit are folded into the parts (`share_out`). No cost, quantity, unit cost,
//! overhead or profit figure is on the page.

use crate::components::{Allowance, Division, Markup};
use crate::finish::bought::{bought, Bought};
use crate::paper::{typed, Drawing, FAINT, INK};
use crate::value::{Derived, Status};
use crate::{file, view, vif, Job, JobInfo, Kind};

/// What stands where the estimate can give no figure. Never $0.00.
const NO_PRICE: &str = "no price yet";
/// Not "Contract price": there is no contract yet (call 469 point 3).
const PRICE: &str = "Price";
const NOT_FIRM: &str = "Not firm yet: some figures in it are assumed";
/// AIA A201-2017, section 3.8.2.2: unless the contract documents say otherwise, the contractor's overhead and profit
/// are in the Contract Sum and not in the allowances. The labor an allowance holds is the builder's to say, so the page
/// says nothing of it. It is true of this arithmetic: no share of either is folded into an allowance (`share_out`).
const ALLOWANCE_TERMS: &str = "Overhead and profit are in the price, not in the allowances";

/// The mark on a thing bought, and what is said once under the list where one has it.
const ASSUMED: &str = "Assumed";
const NOT_MEASURED: &str = "Assumed: not yet measured";

/// One part of the work. No amount: none of it is priced, or the job has no price yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub amount: Option<f64>,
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
fn what_each_buys(job: &mut Job, on: &[(String, String, Derived)]) -> Vec<(String, Option<f64>, String)> {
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
            (1, true) => (format!("{what} ({name})"), sum, path),
            (n, _) => (format!("{what} ({n})"), sum, path),
        })
        .collect()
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
    let assumed = est.price.status != Status::Known && (est.job_cost.left_out.is_empty() || est.job_cost.assumed != 0.0 || markup_assumed);

    // Some of the roof is priced where a thing of it carries an allowance or a line that is on, or where some of it
    // is unpriced and some switched off: then neither is "the roof" whole.
    let roof_in = |list: &[(Kind, usize)]| list.iter().any(|k| of_the_roof(k.0));
    let part_of_roof = pricing.elements.iter().any(|e| of_the_roof(e.kind) && (e.allowance.is_some() || !e.all_off)) || (roof_in(&pricing.not_priced) && roof_in(&off));
    let buys = what_each_buys(job, &est.allowance_on);

    // No more of the price can rest on the checks than there is of it.
    let riding = match (price, carried, checks.riding) {
        (Some(p), Some(c), Some(r)) => Some(riding_in_the_price(job, r, &est, c, priced.iter().sum()).min(p)),
        _ => None,
    };
    Proposal {
        builder: job.builder().map(str::to_string),
        title: job.world.get::<JobInfo>(job.root()).map(|j| j.title.clone()).unwrap_or_default(),
        day: day_said(day),
        price,
        assumed,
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
    }
}

fn capital(name: &str) -> String {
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
        Ok(())
    }

    /// The page, row by row: the one place its words are put together.
    pub(crate) fn rows(&self) -> Vec<Row> {
        let money = |x: Option<f64>| x.map_or_else(|| NO_PRICE.to_string(), view::money);
        let mut rows = vec![Row::Title(self.title.clone())];
        rows.extend(self.builder.as_deref().map(|b| Row::From(from(b))));
        rows.extend([Row::Day(self.day.clone()), Row::Price(money(self.price))]);
        if let Some(said) = self.not_firm() {
            rows.push(Row::NotFirm(said));
        }
        let n: usize = self.waiting.iter().map(|w| w.1).sum();
        if n > 0 {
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
        if untyped > 0 {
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
            rows.extend(self.parts.iter().map(|p| Row::Amount(p.name.to_string(), money(p.amount), None)));
            rows.push(Row::Total(PRICE, money(self.price)));
        }
        let said = |list: &[String], why: &str| -> Vec<Row> { list.iter().map(|s| Row::Line(format!("{s} {} {why}", if s.starts_with("1 ") || s.ends_with("the roof") || s == "The roof" { "is" } else { "are" }))).collect() };
        if !self.allowances.is_empty() || !self.not_priced.is_empty() {
            rows.push(Row::Heading("Yours to decide"));
            let at = self.allowance_at.iter().map(Some).chain(std::iter::repeat(None));
            rows.extend(self.allowances.iter().zip(at).map(|((what, x), at)| Row::Amount(format!("Allowance: {what}"), money(*x), at.cloned())));
            if !self.allowances.is_empty() && self.price.is_some() {
                rows.push(Row::Line(ALLOWANCE_TERMS.into()));
            }
            rows.extend(said(&self.not_priced, "drawn and not priced"));
        }
        if !self.not_priced_yet.is_empty() {
            rows.push(Row::Heading("Not priced yet"));
            rows.extend(said(&self.not_priced_yet, "drawn and not priced"));
        }
        // That it covers everything is said only of a price that is there and leaves nothing out.
        if self.not_priced.is_empty() && self.not_priced_yet.is_empty() && self.switched_off.is_empty() && n == 0 && untyped == 0 && self.price.is_some() {
            rows.push(Row::Heading("Included"));
            rows.push(Row::Line("The price covers everything drawn".into()));
        }
        if !self.switched_off.is_empty() {
            rows.push(Row::Heading("Not included"));
            rows.extend(said(&self.switched_off, "drawn and left out of this price"));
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
                rows.push(Row::Line(format!("{rest}{} to check; no cost is tied to {}", if self.to_check > 0 { " more" } else { "" }, if rest == 1 { "it" } else { "them" })));
            }
            if !self.fit_checked {
                rows.push(Row::Line("Whether everything drawn fits together".into()));
            }
        }
        if let Some(day) = &self.good_until {
            rows.push(Row::GoodUntil(format!("Price good until {day}")));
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
        const CLOSEST: f32 = 0.6;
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
            *down += if i == 0 { over * room + size } else { size * 1.25 };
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
                let (at, gap) = (left + (right - left) * 0.36, h);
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
