//! The homeowner's page: one page with the Contract price, the work by part, the allowances, what is not
//! included, what is still to be checked on site and how long the price is good (contract 461H; the words and
//! what published practice puts on such a page: `record/research/survey-homeowner-page-1225.md`).
//!
//! It is a reading of the one estimate, as the three lenses of `export` are, and works out nothing of the
//! estimate again: the price, the divisions, the allowances and what is left out are `view::estimate`'s, what
//! nothing is priced on is `view::pricing`'s, and what is to check is `vif::vif`'s. The one thing worked here is
//! how the overhead and the profit are folded into the parts (`share_out`). No cost, quantity, unit cost,
//! overhead or profit is on the page.

use crate::components::{Allowance, Division, Markup};
use crate::paper::{font, letters, pdf, Drawing, FAINT, INK};
use crate::value::Status;
use crate::{file, view, vif, Job, JobInfo, Kind};

/// What stands where the estimate can give no figure. Never $0.00.
const NO_PRICE: &str = "no price yet";
const CONTRACT_PRICE: &str = "Contract price";

/// One part of the work. No amount: none of it is priced, or the job has no price yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub name: &'static str,
    pub amount: Option<f64>,
}

/// The page, as figures and counts. `text` and `drawing` are the same rows, printed and lettered.
#[derive(Clone, Debug, PartialEq)]
pub struct Proposal {
    pub title: String,
    /// The day it is made, as it is read: "December 25, 2026".
    pub day: String,
    pub price: Option<f64>,
    /// Whether the price rests on something Assumed.
    pub assumed: bool,
    /// The items of work with no price yet, by the part each is in.
    pub waiting: Vec<(&'static str, usize)>,
    /// The parts, in the sixteen's order, then what is in none of them, then the allowances. They add up to the price.
    pub parts: Vec<Part>,
    /// Each allowance that stands, by its thing's name, at the figure the estimate carries.
    pub allowances: Vec<(String, Option<f64>)>,
    /// What is drawn and has nothing priced on it, and what is drawn with every line of it switched off, in words.
    pub not_priced: Vec<String>,
    pub switched_off: Vec<String>,
    /// How many things are still to be checked on site, and what of the price rests on them.
    pub to_check: usize,
    pub riding: Option<f64>,
    /// Whether it could be worked out that what is drawn fits together.
    pub fit_checked: bool,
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

/// Counts by kind, in words; two kinds a homeowner calls by one name are one count.
fn drawn_said(counts: &[(Kind, usize)]) -> Vec<String> {
    let mut by_word: Vec<(String, Kind, usize)> = Vec::new();
    for &(kind, n) in counts {
        let word = so_many_drawn(kind, 1);
        match by_word.iter_mut().find(|w| w.0 == word) {
            Some(w) => w.2 += n,
            None => by_word.push((word, kind, n)),
        }
    }
    by_word.into_iter().map(|(_, kind, n)| so_many_drawn(kind, n)).collect()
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

    let mut waiting: Vec<(&'static str, usize)> = costs.iter().map(|c| (c.0, c.2)).collect();
    waiting.push((ALLOWANCES, waits(&est.allowances)));
    waiting.retain(|w| w.1 > 0);

    let mut off: Vec<(Kind, usize)> = Vec::new();
    for e in pricing.elements.iter().filter(|e| e.all_off && e.allowance.is_none()) {
        match off.iter_mut().find(|k| k.0 == e.kind) {
            Some(k) => k.1 += 1,
            None => off.push((e.kind, 1)),
        }
    }

    // A total that leaves something out reads Assumed for that alone, and the page says that apart.
    let markup_assumed = est.markup.as_ref().is_some_and(|m: &Markup| m.overhead.status != Status::Known || m.profit.status != Status::Known);
    let assumed = est.price.status != Status::Known && (est.job_cost.left_out.is_empty() || est.job_cost.assumed != 0.0 || markup_assumed);

    // No more of the price can rest on the checks than there is of it.
    let riding = match (price, carried, checks.riding) {
        (Some(p), Some(c), Some(r)) => Some(riding_in_the_price(job, r, &est, c, priced.iter().sum()).min(p)),
        _ => None,
    };
    Proposal {
        title: job.world.get::<JobInfo>(job.root()).map(|j| j.title.clone()).unwrap_or_default(),
        day: day_said(day),
        price,
        assumed,
        waiting,
        parts,
        allowances: est.allowance_on.iter().map(|(_, name, d)| (capital(name), d.value)).collect(),
        not_priced: drawn_said(&pricing.not_priced),
        switched_off: drawn_said(&off),
        to_check: checks.questions.len(),
        riding,
        fit_checked: checks.clashes_not_tested.is_none(),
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

/// One row of the page.
enum Row {
    Title(String),
    /// Under the title or a figure: small.
    Small(String),
    /// The Contract price at the head of the page.
    Price(String),
    Heading(&'static str),
    /// A name with its amount at the right.
    Amount(String, String),
    /// The last of a list of amounts, under a rule.
    Total(&'static str, String),
    Line(String),
    /// A name with a blank to write in.
    Blank(&'static str),
}

impl Proposal {
    /// What says the price is not firm, where it is not: it rests on something assumed, or dollars ride on the list to
    /// verify (call 469 point 2). A price that is not there says so itself.
    pub fn not_firm(&self) -> Option<&'static str> {
        self.price?;
        if self.assumed {
            return Some("Not firm yet: some figures in it are assumed");
        }
        self.riding.is_some_and(|x| x > 0.0).then_some("Not firm yet: part of it is still to be checked on site")
    }

    /// The page, row by row: the one place its words are put together.
    fn rows(&self) -> Vec<Row> {
        let money = |x: Option<f64>| x.map_or_else(|| NO_PRICE.to_string(), view::money);
        let of_these = |n: usize| if n == 1 { "is" } else { "are" };
        let mut rows = vec![Row::Title(self.title.clone()), Row::Small(self.day.clone()), Row::Price(money(self.price))];
        if let Some(said) = self.not_firm() {
            rows.push(Row::Small(said.into()));
        }
        let n: usize = self.waiting.iter().map(|w| w.1).sum();
        if n > 0 {
            let whose = match self.waiting.as_slice() {
                [(name, _)] => name.to_string(),
                many => many.iter().map(|(name, n)| format!("{name} {n}")).collect::<Vec<_>>().join("; "),
            };
            rows.push(Row::Small(match self.price {
                Some(_) => format!("It leaves out {} of work with no price yet: {whose}", if n == 1 { "1 item".to_string() } else { format!("{n} items") }),
                None => format!("{} of work {} no price yet: {whose}", if n == 1 { "1 item".to_string() } else { format!("{n} items") }, if n == 1 { "has" } else { "have" }),
            }));
        }
        if !self.parts.is_empty() {
            rows.push(Row::Heading("The work, by part"));
            rows.extend(self.parts.iter().map(|p| Row::Amount(p.name.to_string(), money(p.amount))));
            rows.push(Row::Total(CONTRACT_PRICE, money(self.price)));
        }
        if !self.allowances.is_empty() {
            rows.push(Row::Heading("Allowances in this price"));
            rows.extend(self.allowances.iter().map(|(name, x)| Row::Amount(name.clone(), money(*x))));
        }
        let mut left: Vec<String> = Vec::new();
        for (list, why) in [(&self.not_priced, "drawn and not priced"), (&self.switched_off, "drawn and left out of this price")] {
            left.extend(list.iter().map(|said| format!("{said} {} {why}", of_these(if said.starts_with("1 ") { 1 } else { 2 }))));
        }
        // That it covers everything is said only of a price that is there and leaves nothing out.
        if left.is_empty() && n == 0 && self.price.is_some() {
            rows.push(Row::Heading("Included"));
            rows.push(Row::Line("The price covers everything drawn".into()));
        }
        if !left.is_empty() {
            rows.push(Row::Heading("Not included"));
            rows.extend(left.into_iter().map(Row::Line));
        }
        if self.to_check > 0 || !self.fit_checked {
            rows.push(Row::Heading("Still to be checked on site"));
            let things = view::so_many(self.to_check, "thing");
            match self.riding {
                Some(x) => rows.push(Row::Line(format!("{} of this price rests on {things}", view::money(x)))),
                None if self.to_check > 0 => rows.push(Row::Line(things)),
                None => {}
            }
            if !self.fit_checked {
                rows.push(Row::Line("Whether everything drawn fits together".into()));
            }
        }
        rows.push(Row::Blank("Price good until"));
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
                Row::Small(t) | Row::Line(t) => format!("  {t}"),
                Row::Price(x) => format!("\n{}", beside(CONTRACT_PRICE, &x)),
                Row::Heading(t) => format!("\n{t}"),
                Row::Amount(name, x) => beside(&format!("  {name}"), &x),
                Row::Total(name, x) => format!("  {}\n{}", "-".repeat(WIDE - 2), beside(&format!("  {name}"), &x)),
                Row::Blank(name) => format!("\n{name}  {}", "_".repeat(24)),
            };
            out.push_str(line.trim_end());
            out.push('\n');
        }
        out
    }

    /// The page lettered: a letter sheet, its lettering as tall as lets everything on it; where the least that reads on
    /// a phone is still too tall, the sheet is made longer, so that it is one page and nothing is dropped.
    pub fn drawing(&self) -> Drawing {
        const SHEET: f32 = 792.0;
        const SMALLEST: f32 = 9.0;
        let rows = self.rows();
        let mut height = 12.0;
        while height > SMALLEST && laid(&rows, height, SHEET).1 > SHEET {
            height -= 0.5;
        }
        let needs = laid(&rows, height, SHEET).1;
        laid(&rows, height, needs.max(SHEET)).0
    }

    /// The page as a PDF file.
    pub fn pdf(&self) -> Vec<u8> {
        pdf::pdf_titled(&[self.drawing()], &self.title, &format!("Proposal, {}", self.day))
    }
}

/// The rows lettered `h` points tall from the top of a sheet `sheet` points long, and how long a sheet they need.
fn laid(rows: &[Row], h: f32, sheet: f32) -> (Drawing, f32) {
    const WIDTH: f32 = 612.0;
    const MARGIN: f32 = 45.0;
    let (left, right) = (MARGIN, WIDTH - MARGIN);
    let mut d = Drawing::new(WIDTH, sheet);
    // Where the feet of the last line of lettering are, from the top of the sheet.
    let mut down = MARGIN;
    // Lettering down the page from `x`, broken at words to `wide`: each line `tall`, with `over` above the first.
    let write = |d: &mut Drawing, down: &mut f32, text: &str, x: f32, tall: f32, wide: f32, over: f32, faint: bool| {
        for (i, line) in letters::lines_of(text, tall, wide, usize::MAX).iter().enumerate() {
            *down += tall + if i == 0 { over } else { tall * 0.6 };
            d.text_left(line, (x, sheet - *down), tall, if faint { FAINT } else { INK });
        }
    };
    let at_right = |d: &mut Drawing, down: f32, text: &str, tall: f32| d.text_left(text, (right - font::width(text, tall), sheet - down), tall, INK);
    let rule = |d: &mut Drawing, y: f32, from: f32, width: f32| d.line(vec![(from, sheet - y), (right, sheet - y)], width, INK, None, false);
    for row in rows {
        match row {
            Row::Title(t) => write(&mut d, &mut down, t, left, h * 1.3, right - left, 0.0, false),
            Row::Small(t) => write(&mut d, &mut down, t, left, h.min(9.5), right - left, h * 0.7, true),
            Row::Price(x) => {
                write(&mut d, &mut down, CONTRACT_PRICE, left, h * 1.5, right - left, h * 2.0, false);
                at_right(&mut d, down, x, h * 1.5);
            }
            Row::Heading(t) => {
                write(&mut d, &mut down, t, left, h, right - left, h * 2.0, false);
                down += h * 0.5;
                rule(&mut d, down, left, 1.0);
            }
            Row::Amount(name, x) => {
                write(&mut d, &mut down, name, left, h, right - left - font::width(x, h) - 2.0 * h, h * 0.7, false);
                at_right(&mut d, down, x, h);
            }
            Row::Total(name, x) => {
                down += h * 0.6;
                rule(&mut d, down, left, 0.5);
                write(&mut d, &mut down, name, left, h, right - left, h * 0.6, false);
                at_right(&mut d, down, x, h);
            }
            Row::Line(t) => write(&mut d, &mut down, t, left, h, right - left, h * 0.7, false),
            Row::Blank(name) => {
                write(&mut d, &mut down, name, left, h, right - left, h * 2.4, false);
                let from = left + font::width(name, h) + h;
                d.line(vec![(from, sheet - down), (from + 200.0, sheet - down)], 0.75, INK, None, false);
            }
        }
    }
    (d, down + MARGIN)
}
