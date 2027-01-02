//! An awarded bid in the price (call 538): the lines of ours it stands for, the amount it stands in the job cost at, and what is
//! said of each award. Nothing of ours is taken away: a line a carried bid covers is listed with what it comes to, in no total.

use super::*;
use std::collections::HashSet;

/// Whether a bid's price is for this row of it. A bid priced by the row is for the rows with an Amount, at no charge or more; one
/// Total is for every row that was on his sheet but those he excluded, struck through or hid.
fn takes(b: &Bid, r: &BidRow) -> bool {
    let by_row = b.rows.iter().any(|r| r.amount.is_some());
    // A bid saved before his rows were kept says of none whether it was on his sheet.
    let on_his_sheet = b.words.is_empty() || r.said.is_some();
    !r.excluded && r.out.is_empty() && if by_row { r.amount.is_some() } else { on_his_sheet }
}

/// Lines of the job, each by its thing and its words.
#[derive(Default)]
pub(crate) struct Covered(HashSet<(String, String)>);

impl Covered {
    /// The rows a bid prices.
    pub(crate) fn of(b: &Bid) -> Covered {
        Covered(b.rows.iter().filter(|r| takes(b, r)).map(|r| (r.on.clone(), r.line.clone())).collect())
    }
    pub(crate) fn holds(&self, path: &str, line: &str) -> bool {
        !self.0.is_empty() && self.0.contains(&(path.to_string(), line.to_string()))
    }
    pub(crate) fn shares(&self, other: &Covered) -> bool {
        !self.0.is_disjoint(&other.0)
    }
}

/// The bids of the job, each with its path and its name, in the order they came in.
fn bids(job: &Job) -> impl Iterator<Item = (&Node, &Bid)> {
    job.order.iter().filter_map(|&e| job.world.get::<Node>(e).zip(job.world.get::<Bid>(e)))
}

/// Every line a carried bid stands for.
pub(super) fn covered(job: &Job) -> Covered {
    Covered(bids(job).filter(|(_, b)| b.carried).flat_map(|(_, b)| Covered::of(b).0).collect())
}

/// What an awarded bid is called on the estimate, before whose it is.
const AWARDED: &str = "Awarded bid";

/// The amounts the carried bids stand in the job cost at: each one Subcontract line under the division of the lines it covers; and
/// for a bid priced by the row over more than one division, one under each. What his Total has beyond those rows is under the
/// division with the most of ours, so that the parts come to his Total.
pub(super) fn amounts(job: &Job, lines: &[SheetLine]) -> Vec<SheetLine> {
    let mut out = Vec::new();
    for (node, b) in bids(job).filter(|(_, b)| b.carried) {
        let (Some(total), Some(decided)) = (b.total.as_ref().and_then(|t| t.value), &b.decided) else { continue };
        let by = |d: Option<Division>| d.map_or(u8::MAX, Division::number);
        // Of each division: what of ours it covers, and what he has on those rows.
        let mut of: Vec<(Option<Division>, f64, f64)> = Vec::new();
        for r in b.rows.iter().filter(|r| takes(b, r)) {
            let Some(l) = lines.iter().find(|l| !l.off && l.path == r.on && l.description == r.line) else { continue };
            let (ours, his) = (l.amount.value.unwrap_or(0.0), r.amount.unwrap_or(0.0));
            match of.iter_mut().find(|x| x.0 == l.division) {
                Some(x) => (x.1, x.2) = (x.1 + ours, x.2 + his),
                None => of.push((l.division, ours, his)),
            }
        }
        of.sort_by_key(|x| by(x.0));
        let most = of.iter().fold(None::<(Option<Division>, f64)>, |m, x| if m.is_none_or(|m| x.1 > m.1) { Some((x.0, x.1)) } else { m }).map(|m| m.0);
        let main = match &b.scope {
            BidScope::Division(d) => Some(*d),
            BidScope::System(_) => most.unwrap_or(Some(Division::Mechanical)),
            BidScope::Class(_) => most.flatten(),
        };
        let cents = crate::lines::cents;
        let mut parts: Vec<(Option<Division>, f64)> = of.iter().map(|x| (x.0, cents(x.2))).filter(|x| x.0 != main && x.1 != 0.0).collect();
        let rest = cents(total - parts.iter().map(|p| p.1).sum::<f64>());
        if rest < 0.0 || parts.is_empty() {
            parts = vec![(main, total)];
        } else if rest > 0.0 {
            parts.push((main, rest));
        }
        parts.sort_by_key(|p| by(p.0));
        let several = parts.len() > 1;
        for (division, amount) in parts {
            let part = if several { format!(": {}", division.map_or("no division", Division::title)) } else { String::new() };
            out.push(line_of(node, b, decided, division, amount, format!("{AWARDED}, {}{part}", b.from)));
        }
    }
    out
}

fn line_of(node: &Node, b: &Bid, decided: &BidDecided, division: Option<Division>, amount: f64, description: String) -> SheetLine {
    let inputs = [format!("{}#{K_BID}", node.path)];
    let one = Derived::new(Some(1.0), "LS", &[Status::Known], "1", &inputs);
    SheetLine {
        path: node.path.clone(),
        element: node.name.clone(),
        kind: Kind::Bid,
        description,
        class: Some(Class::Subcontract),
        division,
        off: false,
        under_allowance: false,
        under_bid: false,
        for_allowance: false,
        material: None,
        made_of: None,
        quantity: one.clone(),
        priced: one,
        unit_cost: Some(Val { value: Some(amount), unit: "$/LS".into(), status: decided.status, source: format!("{}, {}", b.from, decided.source) }),
        trade: None,
        names_trade: false,
        own_rate: false,
        amount: crate::lines::dollars(Some(amount), &[decided.status], "their bid, as awarded", &inputs),
        thing: Status::Known,
        quotes: BTreeMap::new(),
        stretch_out: None,
        rate: None,
        waste: None,
    }
}

/// An awarded bid, in the price or beside it.
#[derive(Clone, Debug, PartialEq)]
pub struct Award {
    pub path: String,
    pub from: String,
    pub scope: BidScope,
    /// Its Total stands in the price for our own figures.
    pub carried: bool,
    /// His Total, as sure as the award.
    pub total: Option<f64>,
    pub status: Status,
    /// Our own figures for the lines it prices, and how many they are.
    pub ours: Option<f64>,
    pub ours_status: Status,
    pub lines: usize,
    /// The lines of its scope it does not price: ours stands for each.
    pub not_in_it: Vec<String>,
    /// What of its Total is on rows of the bidder's own, which no line of ours answers, and how many rows.
    pub own: (f64, usize),
}

impl Award {
    pub fn his_said(&self) -> String {
        self.total.map_or_else(|| "no figure".into(), |x| marked(x, self.status))
    }
    pub fn ours_said(&self) -> String {
        self.ours.map_or_else(|| "no figure".into(), |x| marked(x, self.ours_status))
    }
    /// "ours in the price, not in the bid: water heater: Set and connected". None where it prices every line.
    pub fn not_in_it_said(&self) -> Option<String> {
        const MOST: usize = 6;
        let n = self.not_in_it.len();
        let more = if n > MOST { format!("; and {} more", n - MOST) } else { String::new() };
        let what = if self.carried { "ours in the price, not in the bid" } else { "not in the bid" };
        (n > 0).then(|| format!("{what}: {}{more}", self.not_in_it[..n.min(MOST)].join("; ")))
    }
    /// "awarded, in the price: $18,500.00; our estimate ~$9,453.94", or "awarded, not in the price: $18,500.00 against our ~$9,453.94".
    pub fn stands_said(&self) -> String {
        let (his, ours) = (self.his_said(), self.ours_said());
        if self.carried { format!("awarded, in the price: {his}; our estimate {ours}") } else { format!("awarded, not in the price: {his} against our {ours}") }
    }
    /// "$210.00 of it is on 2 rows of their own, on no line of ours" (calls 542, 570). None where every row is one of ours.
    pub fn own_said(&self) -> Option<String> {
        let (more, n) = self.own;
        (n > 0).then(|| format!("{} of it is on {} of their own, on no line of ours", money(more), so_many(n, "row")))
    }
    /// The same with whose it is and on what, what is on rows of their own and what it leaves out: the one sentence every view says
    /// of it.
    pub fn said(&self) -> String {
        let own = self.own_said().map(|s| format!("; {s}")).unwrap_or_default();
        let left = self.not_in_it_said().map(|s| format!("; {s}")).unwrap_or_default();
        format!("{}, {}: {}{own}{left}", self.from, self.scope.said(), self.stands_said())
    }
}

/// Every awarded bid of the job, set against the estimate as it is.
pub(super) fn awards(job: &mut Job, est: &Estimate) -> Vec<Award> {
    let awarded: Vec<(String, Bid)> = bids(job).filter(|(_, b)| b.status == BidStatus::Awarded).map(|(n, b)| (n.path.clone(), b.clone())).collect();
    awarded.into_iter().map(|(path, b)| award_of(job, est, path, &b)).collect()
}

fn award_of(job: &mut Job, est: &Estimate, path: String, b: &Bid) -> Award {
    let covers = Covered::of(b);
    let its: Vec<&SheetLine> = est.lines.iter().filter(|l| !l.off && covers.holds(&l.path, &l.description)).collect();
    let priced: Vec<&&SheetLine> = its.iter().filter(|l| l.amount.value.is_some()).collect();
    let mut not_in_it: Vec<(String, usize)> = Vec::new();
    for l in crate::bids::scope_lines(job, est, &b.scope).into_iter().filter(|l| !covers.holds(&l.path, &l.description) && !crate::lines::waits_for_none(&l.amount)) {
        let name = format!("{}: {}", crate::export::on(l), l.description);
        match not_in_it.iter_mut().find(|x| x.0 == name) {
            Some(x) => x.1 += 1,
            None => not_in_it.push((name, 1)),
        }
    }
    Award {
        path,
        from: b.from.clone(),
        scope: b.scope.clone(),
        carried: b.carried,
        total: b.total.as_ref().and_then(|t| t.value),
        status: b.decided.as_ref().map_or(Status::Unknown, |d| d.status),
        ours: (!priced.is_empty()).then(|| crate::lines::cents(priced.iter().filter_map(|l| l.amount.value).sum())),
        ours_status: priced.iter().map(|l| crate::sure::sum_sure(l.sure())).max().unwrap_or(Status::Unknown),
        lines: its.len(),
        not_in_it: not_in_it.into_iter().map(|(name, n)| if n > 1 { format!("{name} ({n} lines)") } else { name }).collect(),
        own: crate::bids::on_rows_of_their_own(b),
    }
}

impl PricedElement {
    /// A thing with an allowance, some of whose lines an awarded bid carries: neither its allowance nor those lines are in the price
    /// beside the bid. "water heater's allowance of ~$3,000.00 is in no total: an awarded bid carries its line". None for any other.
    pub(super) fn by_bid_said(&self) -> Option<String> {
        self.carry.filter(|_| self.by_bid > 0)?;
        let of = self.allowance_said().map(|x| format!(" of {x}")).unwrap_or_default();
        let what = match self.live.saturating_sub(self.by_bid) {
            0 if self.live == 1 => "its line".to_string(),
            0 => "its lines".to_string(),
            1 => format!("{} of its {} lines, and the other is in the price at its own figure", self.by_bid, self.live),
            left => format!("{} of its {} lines, and the other {left} are in the price at their own figures", self.by_bid, self.live),
        };
        Some(format!("{}'s allowance{of} is in no total: an awarded bid carries {what}{}", self.name, self.and_beside()))
    }
}

impl Estimate {
    /// Of a cost type, or of a division: the lines an awarded bid carries. "96 lines under an awarded bid, in no total".
    pub(super) fn under_bid_said(&self, of: impl Fn(&SheetLine) -> bool) -> Option<String> {
        let n = self.lines.iter().filter(|l| l.under_bid && of(l)).count();
        (n > 0).then(|| format!("{} under an awarded bid, in no total", so_many(n, "line")))
    }
}

/// What a change did to the price: "the price was ~$468,909.98 and is ~$479,656.70"; the job cost where the price has no figure.
pub fn price_was_and_is_said(was: &Estimate, is: &Estimate) -> String {
    let said = |x: (Option<f64>, Status)| x.0.map_or_else(|| "no figure".into(), |v| marked(v, x.1));
    let price = |e: &Estimate| (e.price.value, e.price.status);
    let cost = |e: &Estimate| (e.job_cost.value, e.job_cost.status);
    let priced = was.price.value.is_some() && is.price.value.is_some();
    let (what, a, b) = if priced { ("price", price(was), price(is)) } else { ("job cost", cost(was), cost(is)) };
    format!("the {what} was {} and is {}", said(a), said(b))
}
