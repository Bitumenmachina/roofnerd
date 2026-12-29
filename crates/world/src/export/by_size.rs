//! What a yard and a sub quote from (contract 469Y): the yard's rows parted by the size a thing is bought in, and the size, the
//! level and the feet of each size on a sub's. Every count is the model's own: a joist's and a rafter's length is the frame's that
//! is counted and drawn, a header's the wall's frame's, a stud's its wall's height, a plate's the length it is ordered in. Nothing is
//! guessed: a size the job does not hold reads "size not said", and what is held as a length alone stays in feet and says so. The
//! rows of what is bought add up to its lines as they were.
//!
//! Ours. BIMCraft writes out no sheet of its takeoff.

use std::collections::HashMap;

use crate::building::{framing, frames, placements, Opening, Placed, Segment, SegmentType, Shape};
use crate::components::{Condition, Cost, MadeOf, Node, Order, Supply};
use crate::export::trade_words;
use crate::export::yard_size::{self, Of, Says};
use crate::names_out::{yard_rows_by_size, YardRow};
use crate::units::{self, feet_as_ft_in};
use crate::value::Status;
use crate::view::{self, Estimate, SheetLine};
use crate::{Class, Job, Kind, Len, Measure};

const SIZE_NOT_SAID: &str = "size not said";
const LENGTH_NOT_SAID: &str = "length not said";
const WASTE_LENGTH: &str = "length not said: the waste";
const THICKNESS_NOT_SAID: &str = "thickness not said";
const SHEET_NOT_SAID: &str = "sheet size not said";
const NOT_SAID: &str = "not said";
const OVER_LONGEST: &str = "over 20 ft: ask the yard";
const BY_THE_FOOT: &str = "by the foot: the job has its length, not its pieces";
const TO_VERIFY: &str = " to verify on site";
/// The longest a yard is asked for without a word: past it the row says to ask.
const LONGEST_FT: f64 = 20.0;
/// Two lengths are one within this, in feet: a joist worked at 12.0000001 ft is cut from a 12.
const NEAR_FT: f64 = 1.0e-4;

/// One row to go to the yard: the lines it is of, each holding this row's part of its quantity.
pub(super) struct Row {
    pub what: String,
    pub unit: String,
    pub size: Option<(String, Status)>,
    pub lines: Vec<SheetLine>,
    /// What its Note says of the size: how many are to verify, how many pieces, that it is by the foot.
    pub said: Vec<String>,
    /// A window or a door: a door's hand is in its size.
    pub opening: bool,
}

/// Whether a part of the yard's Note is one of a row's own words on its size: what a page for the yard keeps.
pub(crate) fn is_of_the_size(part: &str) -> bool {
    let pieces = part.split_once(' ').is_some_and(|(n, w)| n.parse::<usize>().is_ok() && (matches!(w, "piece" | "pieces") || w.starts_with("cut from ") || w.starts_with("cuts from ")));
    pieces || part == BY_THE_FOOT || part.ends_with(TO_VERIFY) || part.starts_with("longest ") || yard_size::is_a_package(part)
}

/// Feet and inches as a schedule writes them: `3'-0"`.
pub(crate) fn as_scheduled(feet: f64) -> String {
    feet_as_ft_in(feet, 8).replacen("' ", "'-", 1)
}

/// The rows of the yard's sheet, each at one size, as they go out of the builder's hands. What a quantity rests on is the
/// builder's working note, and the yard's sheet does not have it (call 482 point 6), but that a floor is on its last outline:
/// that quantity can change before the order (call 543). A door whose hand is not said is a
/// question still, and its row does not read Known.
pub(super) fn rows(job: &mut Job, est: &Estimate) -> Vec<Row> {
    let hands = crate::building::hand::said(job);
    let mut out = sized_rows(job, est, true);
    // One word for a counted thing: what the job buys by the piece is asked for by the EA, as the rows beside it are (call 533).
    for r in out.iter_mut().filter(|r| units::unit_word(&r.unit) == Some("piece")) {
        r.unit = "EA".to_string();
    }
    for l in out.iter_mut().flat_map(|r| &mut r.lines) {
        l.quantity.note = l.quantity.note.split("; ").find(|p| p.starts_with(crate::building::LAST_OUTLINE)).unwrap_or_default().to_string();
        if super::hand_of(l, &hands).is_some_and(|h| h.starts_with(crate::building::hand::NOT_SAID)) {
            l.priced.status = l.priced.status.max(Status::Assumed);
        }
    }
    out
}

/// A line of joists longer than a yard is asked for without a word, in the words its row on the yard's sheet has (contract 543K).
pub struct OverLongest {
    /// The floor, by path, and the line, by its description.
    pub path: String,
    pub line: String,
    /// "over 20 ft: ask the yard; longest 36'-0"".
    pub said: String,
}

/// Every line of joists of the estimate that has one over 20 ft long, in the estimate's order.
pub fn joists_over_longest(job: &mut Job, est: &Estimate) -> Vec<OverLongest> {
    let held = Held::of(job, est);
    est.lines
        .iter()
        .filter(|l| !l.off && l.class == Some(Class::Material))
        .filter_map(|l| {
            let what = l.material.clone().filter(|m| !m.is_empty()).unwrap_or_else(|| l.description.clone());
            Member::of(&what, &[l]).filter(|m| *m == Member::Joist)?;
            let longest = held.pieces(Member::Joist, &l.priced.unit, l)?.0.iter().copied().fold(0.0, f64::max);
            (longest > LONGEST_FT + NEAR_FT).then(|| OverLongest { path: l.path.clone(), line: l.description.clone(), said: format!("{OVER_LONGEST}; longest {}", as_scheduled(longest)) })
        })
        .collect()
}

/// `verify`: with what is still to verify on site said of each window and door. What a yard bills needs none of it, and the list
/// to verify reads the estimate that asks.
fn sized_rows(job: &mut Job, est: &Estimate, verify: bool) -> Vec<Row> {
    let groups = yard_rows_by_size(job, est);
    let list = groups.iter().any(|g| verify && g.size.is_some()).then(|| crate::vif::vif(job));
    let held = Held::of(job, est);
    let orders = orders(job);
    let mut out = Vec::new();
    for YardRow { what, unit, size, lines } in groups {
        if size.is_some() {
            let mut paths: Vec<&str> = lines.iter().map(|l| l.path.as_str()).collect();
            paths.sort_unstable();
            paths.dedup();
            // One is to verify where it is asked of itself, or of the type its size is.
            let asked = |job: &mut Job, path: &str| {
                let its = job.find(path).and_then(|e| job.world.get::<Opening>(e)).and_then(|o| o.type_name.value.clone());
                list.as_ref().is_some_and(|v| [Some(path), its.as_deref()].into_iter().flatten().any(|p| v.to_verify_on(p).is_some()))
            };
            let n = paths.iter().filter(|p| asked(job, p)).count();
            let said = if n > 0 { vec![format!("{n} of {}{TO_VERIFY}", paths.len())] } else { Vec::new() };
            // What is still to verify is not Known.
            let size = size.map(|(s, sure)| (s, if n > 0 { sure.max(Status::Assumed) } else { sure }));
            out.push(Row { what, unit, size, lines: lines.into_iter().cloned().collect(), said, opening: true });
            continue;
        }
        let total: f64 = lines.iter().filter_map(|l| l.priced.value).sum();
        let member = Member::of(&what, &lines).filter(|_| ["EA", "LF", "piece"].iter().any(|u| one_unit(&unit, u)));
        let sheet = one_unit(&unit, "sheet") && lines.iter().all(|l| l.division.is_none_or(|d| matches!(d.number(), 6 | 7 | 9)));
        if super::comes_to_nothing(total) || (member.is_none() && !sheet) {
            // How much is in one of what it is bought by, where the job has it (call 542).
            let lines: Vec<SheetLine> = lines.into_iter().cloned().collect();
            let said = if units::same_unit_word(&unit, "sheet") { None } else { pack_of(&unit, &lines, &orders) };
            out.push(Row { what, unit, size: None, lines, said: said.map(|p| p.1).into_iter().collect(), opening: false });
            continue;
        }
        let mut parts: Vec<Part> = Vec::new();
        let mut missing = Vec::new();
        for l in lines {
            match l.priced.value {
                None => missing.push(l.clone()),
                Some(x) if super::comes_to_nothing(x) => {}
                Some(x) => match member {
                    Some(m) => held.lumber(m, &what, &unit, l, x).into_iter().for_each(|p| join(&mut parts, p)),
                    None => join(&mut parts, held.sheet(&what, l)),
                },
            }
        }
        parts.sort_by(|a, b| a.rank.total_cmp(&b.rank));
        // What has no quantity is said once, on the first row.
        if let Some(first) = parts.first_mut() {
            first.lines.extend(missing);
        }
        let mut foot_said = false;
        for p in parts {
            let mut said = Vec::new();
            if p.pieces > 0 {
                // Where two can come out of one stick they are cuts, and no count of sticks; the job has their lengths and no
                // cutting list. A cut over half its stick takes one, and the pieces are the sticks to send.
                let stick = stock(p.longest);
                if p.longest <= LONGEST_FT + NEAR_FT && p.shortest <= stick / 2.0 + NEAR_FT {
                    let longest = if p.pieces > 1 { format!(", the longest {}", as_scheduled(p.longest)) } else { format!(", {}", as_scheduled(p.longest)) };
                    said.push(format!("{} from {} ft{longest}", view::so_many(p.pieces, "cut"), view::num(stick)));
                } else {
                    said.push(view::so_many(p.pieces, "piece"));
                }
            }
            if p.longest > LONGEST_FT + NEAR_FT {
                said.push(format!("longest {}", as_scheduled(p.longest)));
            }
            if p.by_the_foot && !std::mem::replace(&mut foot_said, true) {
                said.push(BY_THE_FOOT.to_string());
            }
            out.push(Row { what: what.clone(), unit: unit.clone(), size: (!p.size.is_empty()).then_some((p.size, p.sure)), lines: p.lines, said, opening: false });
        }
    }
    out
}

/// What a yard's row is written as, and the figure it was rounded up from where it is sold whole (`super::bought_whole`): so
/// many whole, or feet, square feet and pounds to two places, as a counter writes them. The job's own figure stays as it is,
/// and a row stands within half a hundredth of its lines. What would be written as nothing keeps its four places.
pub(super) fn at_the_counter(total: f64, unit: &str) -> (f64, Option<f64>) {
    let (held, worked) = super::bought_whole(total, unit);
    let two = (held * 100.0).round() / 100.0;
    (if two == 0.0 { held } else { two }, worked)
}

/// Whether a quantity on a sheet come back is the one the job's sheet writes: a sheet sent before contract 469Y2 has it to
/// four places.
pub(crate) fn as_sent(theirs: f64, ours: f64) -> bool {
    (theirs - ours).abs() <= 0.005 + 1e-9
}

/// A row of the yard's sheet as the job has it now, for reading one back (contract 469Y2).
#[derive(Clone)]
pub(crate) struct Asked {
    pub what: String,
    pub unit: String,
    /// The size as the sheet writes it; empty where its row says none.
    pub size: String,
    /// What the row's lines come to, before a whole number is taken: what a price is multiplied by.
    pub quantity: f64,
    pub opening: bool,
    /// What a yard's size for it is set against (call 538): what sort of size it is, what the job's says, and how that is said.
    /// None where the job has none for it.
    pub sized: Option<(Of, Says, String)>,
    pub lines: Vec<AskedLine>,
}

/// A cost line of a row the sheet asks: its thing, its words, and its own price where it has one.
#[derive(Clone)]
pub(crate) struct AskedLine {
    pub path: String,
    pub description: String,
    pub price: Option<f64>,
    /// Made of a material of the price list, whose price it takes; or priced as what its thing is made of, which is none yet.
    pub of_a_material: bool,
    pub of_the_thing: bool,
}

impl AskedLine {
    fn of(l: &SheetLine) -> AskedLine {
        AskedLine { path: l.path.clone(), description: l.description.clone(), price: l.unit_cost.as_ref().and_then(|v| v.value), of_a_material: !by_its_words(l), of_the_thing: l.material.is_some() }
    }

    pub fn is(&self, other: &AskedLine) -> bool {
        self.path == other.path && self.description == other.description
    }
}

/// Whether a line is asked for by its own words, no material of the price list being named on it.
fn by_its_words(l: &SheetLine) -> bool {
    l.material.as_deref().is_none_or(str::is_empty)
}

impl Asked {
    /// Whether the row says how large the thing is: not the row of what waste adds, or of what is not said.
    pub fn says_a_size(&self) -> bool {
        !self.size.is_empty() && !self.size.split(", ").any(|p| [SIZE_NOT_SAID, LENGTH_NOT_SAID, WASTE_LENGTH, SHEET_NOT_SAID].contains(&p))
    }

    /// The quantity the sheet writes for it.
    pub fn as_written(&self) -> String {
        view::num(at_the_counter(self.quantity, &self.unit).0)
    }
}

/// The rows the yard's sheet of the job asks a price on: those with a quantity.
pub(crate) fn asked(job: &mut Job) -> Vec<Asked> {
    let est = view::estimate_of_lines(job);
    let quantity = |r: &Row| r.lines.iter().filter_map(|l| l.priced.value).sum::<f64>();
    let rows = rows(job, &est);
    let orders = orders(job);
    rows.into_iter()
        .map(|r| {
            let quantity = quantity(&r);
            let size = r.size.map(|s| s.0).unwrap_or_default();
            let sized = if r.opening { None } else { sized(&r.what, &r.unit, &size, &r.lines, &orders) };
            Asked { quantity, lines: r.lines.iter().map(AskedLine::of).collect(), what: r.what, unit: r.unit, size, opening: r.opening, sized }
        })
        .filter(|a| super::bought_whole(a.quantity, &a.unit).0 != 0.0)
        .collect()
}

/// What a yard would bill for a row of its sheet (call 538): its price on the quantity the sheet asks.
#[derive(Clone, Debug, PartialEq)]
pub struct Bill {
    pub supplier: String,
    pub what: String,
    /// The size its row is of; empty where the row says none.
    pub size: String,
    /// The row's part that is on lines in the totals, and the part on lines under an allowance: together, the sheet's quantity
    /// at its price, to the cent.
    pub on: f64,
    pub under: f64,
    pub status: Status,
    /// The lines it is of, each by its thing and its words.
    pub lines: Vec<(String, String)>,
}

/// What each yard would bill, row by row of the sheet it is asked on: its prices, less any that is held, on the quantities as
/// the sheet writes them, whole where a thing is sold whole. The one arithmetic for a yard's total (call 538).
pub(crate) fn bills(job: &mut Job, est: &Estimate) -> Vec<Bill> {
    use crate::check::plain_name;
    let supplies: HashMap<String, Supply> = {
        let mut q = job.world.query::<(&Node, Option<&crate::Item>, &Supply)>();
        let mut all = HashMap::new();
        for (n, item, s) in q.iter(&job.world).filter(|(_, _, s)| !s.quotes.is_empty()) {
            all.entry(plain_name(&if item.is_some() { crate::editing::item_material_name(&n.name) } else { n.name.clone() })).or_insert_with(|| s.clone());
        }
        all
    };
    if supplies.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for r in sized_rows(job, est, false) {
        // The lines priced as a material: one only named as it is not with them. A row none of whose lines is made of one is the
        // yard's own quote of those lines (call 542).
        let named = r.lines.iter().all(by_its_words);
        let lines: Vec<&SheetLine> = r.lines.iter().filter(|l| (named || l.material.is_some()) && l.priced.value.is_some()).collect();
        let Some(supply) = lines.first().and_then(|l| supplies.get(&plain_name(if named { &r.what } else { l.material.as_ref()? }))) else { continue };
        let by = supply.price.unit.trim_start_matches("$/");
        if named && !(units::same_unit_word(by, &r.unit) || units::counted_by(by) && units::counted_by(&r.unit)) {
            continue;
        }
        let of = |under: bool| lines.iter().filter(|l| l.under_allowance == under).filter_map(|l| l.priced.value).sum::<f64>();
        let (on, under) = (of(false), of(true));
        let asked = at_the_counter(on + under, &r.unit).0;
        if on + under <= 0.0 || asked == 0.0 {
            continue;
        }
        let size = r.size.as_ref().map(|s| s.0.as_str()).unwrap_or_default();
        for (who, quote) in supply.quotes.iter().filter(|(who, _)| !supply.held.contains_key(*who)) {
            let price = match supply.sizes(Some(who)) {
                Some(sizes) => crate::pricelist::at_size(sizes, size),
                None => Some(quote),
            };
            let Some((x, v)) = price.and_then(|v| Some((v.value?, v))) else { continue };
            let all = crate::lines::cents(asked * x);
            let of_on = if under == 0.0 { all } else { crate::lines::cents(all * on / (on + under)) };
            let status = lines.iter().map(|l| l.priced.status).max().unwrap_or(v.status).max(v.status);
            out.push(Bill { supplier: who.clone(), what: r.what.clone(), size: size.to_string(), on: of_on, under: crate::lines::cents(all - of_on), status, lines: lines.iter().map(|l| (l.path.clone(), l.description.clone())).collect() });
        }
    }
    out
}

/// A row of the sheet whose lines are made of no material and that a yard has quoted (call 542): what ours come to on them,
/// and each yard's bill for it, in the order of the estimate's suppliers.
pub struct NamedRow {
    pub called: String,
    pub lines: usize,
    /// None where one of its lines has no figure.
    pub ours: Option<f64>,
    pub status: Status,
    pub at: Vec<Option<(f64, Status)>>,
}

/// Those rows for the side by side: of the lines in the totals, or of those under an allowance.
pub fn named_rows(est: &Estimate, under: bool) -> Vec<NamedRow> {
    let by_words: HashMap<(&str, &str), &SheetLine> = est.lines.iter().filter(|l| by_its_words(l) && if under { l.under_allowance } else { l.counts() }).map(|l| ((l.path.as_str(), l.description.as_str()), l)).collect();
    // Each with its name, the lines it is of, and each yard's bill. A name whose lines are on more than one size is one row.
    let mut out: Vec<(String, Vec<&SheetLine>, NamedRow)> = Vec::new();
    for b in &est.bills {
        let its = b.lines.iter().filter_map(|(path, words)| by_words.get(&(path.as_str(), words.as_str())).copied()).collect::<Vec<_>>();
        let Some(k) = est.suppliers.iter().position(|s| *s == b.supplier).filter(|_| !its.is_empty()) else { continue };
        let parted = est.bills.iter().any(|c| c.what == b.what && c.size != b.size && c.lines.iter().any(|l| b.lines.contains(l)));
        let called = if b.size.is_empty() || parted { b.what.clone() } else { format!("{}, {}", b.what, b.size) };
        let at = match out.iter().position(|r| r.0 == called) {
            Some(at) => at,
            None => {
                out.push((called.clone(), Vec::new(), NamedRow { called, lines: 0, ours: None, status: Status::Known, at: vec![None; est.suppliers.len()] }));
                out.len() - 1
            }
        };
        let (_, lines, row) = &mut out[at];
        lines.extend(its.into_iter().filter(|l| !lines.iter().any(|m| std::ptr::eq(*m, *l))).collect::<Vec<_>>());
        let bill = if under { b.under } else { b.on };
        row.at[k] = Some(row.at[k].map_or((bill, b.status), |(x, sure)| (crate::lines::cents(x + bill), sure.max(b.status))));
    }
    out.into_iter()
        .map(|(_, lines, row)| NamedRow { lines: lines.len(), ours: lines.iter().map(|l| l.amount.value).sum::<Option<f64>>().map(crate::lines::cents), status: lines.iter().map(|l| crate::sure::sum_sure(l.sure())).max().unwrap_or(Status::Known), ..row })
        .collect()
}

/// What each line is ordered by, by the thing and its words; and each material, by its name.
type Orders = (HashMap<(String, String), Order>, HashMap<String, Order>);

fn orders(job: &mut Job) -> Orders {
    let mut q = job.world.query::<(&Node, Option<&Cost>, Option<&Supply>)>();
    let (mut of_line, mut of_material) = (HashMap::new(), HashMap::new());
    for (n, cost, supply) in q.iter(&job.world) {
        if let Some(o) = supply.and_then(|s| s.order.as_ref()) {
            of_material.insert(n.name.clone(), o.clone());
        }
        for l in cost.iter().flat_map(|c| &c.lines) {
            if let Some(o) = &l.order {
                of_line.insert((n.path.clone(), l.description.clone()), o.clone());
            }
        }
    }
    (of_line, of_material)
}

/// How much is in one of what a row is bought by, and how it is said; None where the job has it for none of its lines, or its
/// lines do not have the same.
fn pack_of(unit: &str, lines: &[SheetLine], orders: &Orders) -> Option<(Says, String)> {
    let mut its = lines.iter().filter_map(|l| orders.0.get(&(l.path.clone(), l.description.clone())).or_else(|| orders.1.get(l.material.as_ref()?))).filter_map(|o| yard_size::package(unit, o));
    let first = its.next()?;
    its.all(|p| p.1 == first.1).then_some(first)
}

/// What the size of a row of the yard's sheet is, to set a yard's own against (call 538).
fn sized(what: &str, unit: &str, size: &str, lines: &[SheetLine], orders: &Orders) -> Option<(Of, Says, String)> {
    let pack = || pack_of(unit, lines, orders);
    if one_unit(unit, "sheet") {
        let says = yard_size::read(size, Of::Sheet).or(yard_size::read(what, Of::Sheet));
        if says.any(Of::Sheet) {
            // The words of the row, less what of its size is not said.
            let known: Vec<&str> = size.split(", ").filter(|p| !p.is_empty() && !p.ends_with(NOT_SAID)).collect();
            if !known.is_empty() {
                return Some((Of::Sheet, says, known.join(", ")));
            }
        }
        return pack().map(|(p, said)| (Of::Sheet, says.or(p), format!("a {said}")));
    }
    if size.is_empty() {
        return pack().map(|(says, said)| (if units::counted_by(unit) { Of::Lumber } else { Of::Package }, says, format!("a {said}")));
    }
    let long = !size.split(", ").any(|p| [OVER_LONGEST, LENGTH_NOT_SAID, WASTE_LENGTH].contains(&p));
    let says = yard_size::read(size, Of::Lumber).or(yard_size::read(what, Of::Lumber));
    (long && says.any(Of::Lumber)).then(|| (Of::Lumber, says, size.to_string()))
}

/// What of each line made of a material whose price goes by size is of each size: by the rows the yard's sheet writes, and for
/// a line the sheet leaves out (switched off, or of another cost type) by the same rule. Nothing in it is a price (call 533).
pub(crate) fn line_parts(job: &mut Job) -> crate::pricelist::SizeParts {
    use crate::check::plain_name;
    let by_size: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(&Node, Option<&crate::Item>, &Supply)>();
        q.iter(&job.world).filter(|(_, _, s)| s.is_by_size()).map(|(n, item, _)| plain_name(&if item.is_some() { crate::editing::item_material_name(&n.name) } else { n.name.clone() })).collect()
    };
    let mut out = crate::pricelist::SizeParts::default();
    if by_size.is_empty() {
        return out;
    }
    let est = view::estimate_of_lines(job);
    let held = Held::of(job, &est);
    let hands = crate::building::hand::said(job);
    let its = |l: &SheetLine| by_size.contains(&plain_name(l.material.as_deref().unwrap_or(&l.description)));
    let mut groups: Vec<(String, String, Vec<&SheetLine>, usize)> = super::yard_rows(&est).into_iter().filter(|g| its(g.2[0])).map(|(what, unit, lines)| { let n = lines.len(); (what, unit, lines, n) }).collect();
    for l in est.lines.iter().filter(|l| its(l) && (l.off || l.class != Some(crate::Class::Material))) {
        let what = l.material.clone().unwrap_or_else(|| l.description.clone());
        match groups.iter_mut().find(|g| g.0 == what && g.1 == l.priced.unit) {
            Some(g) => g.2.push(l),
            None => groups.push((what, l.priced.unit.clone(), vec![l], 1)),
        }
    }
    for (what, unit, lines, on_sheet) in groups {
        let member = Member::of(&what, &lines[..on_sheet]).filter(|_| ["EA", "LF", "piece"].iter().any(|u| one_unit(&unit, u)));
        let sheet = one_unit(&unit, "sheet") && lines[..on_sheet].iter().all(|l| l.division.is_none_or(|d| matches!(d.number(), 6 | 7 | 9)));
        for l in lines {
            let Some(x) = l.priced.value.filter(|x| !super::comes_to_nothing(*x)) else { continue };
            let parts: Vec<(String, f64)> = match (member, sheet) {
                _ if crate::names_out::is_sized(l) => vec![(crate::names_out::sized_as(job, l, &hands).map(|s| s.0).unwrap_or_default(), x)],
                (Some(m), _) => held.lumber(m, &what, &unit, l, x).into_iter().map(|p| (p.size, p.lines.iter().filter_map(|l| l.priced.value).sum())).collect(),
                (None, true) => vec![(held.sheet(&what, l).size, x)],
                (None, false) => vec![(String::new(), x)],
            };
            out.0.insert((l.path.clone(), l.description.clone()), parts);
        }
    }
    out
}

/// A size as two are compared, however its marks were typed: `8' 0" wall` is `8'-0" wall`.
pub(crate) fn plain_size(size: &str) -> String {
    let spaced: String = size.to_lowercase().chars().map(|c| if c.is_alphanumeric() || matches!(c, '/' | '.') { c } else { ' ' }).collect();
    spaced.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A piece's section in inches ("2x10") as its name or its size has it, and the feet it is bought in where its size says.
pub(crate) fn section_and_feet(name: &str, size: &str) -> Option<((u32, u32), Option<f64>)> {
    let its = section(name).or_else(|| section(size)).and_then(|s| by(&s))?;
    let feet = size.split(", ").find_map(|p| p.strip_suffix(" ft")).and_then(|f| f.trim().parse().ok());
    Some((its, feet))
}

/// The size a row of the yard's sheet says it is of, first in its Note, in the words `lumber` and `sheet` write; None where
/// the Note begins with something else, as on every sheet written before the rows were by size.
pub(crate) fn size_on(note: &str) -> Option<&str> {
    let first = note.split(';').next()?.trim();
    let figure = |s: &str| s.parse::<f64>().is_ok();
    let is_one = |part: &str| {
        [SIZE_NOT_SAID, LENGTH_NOT_SAID, WASTE_LENGTH, OVER_LONGEST, THICKNESS_NOT_SAID, SHEET_NOT_SAID, "treated"].contains(&part)
            || by(part).is_some()
            || part.strip_suffix(" ft").is_some_and(figure)
            || part.strip_suffix(" wall").is_some_and(|h| h.contains('\'') && h.starts_with(|c: char| c.is_ascii_digit()))
            || thickness(part).is_some_and(|t| t == part)
    };
    (!first.is_empty() && first.split(", ").all(is_one)).then_some(first)
}

fn one_unit(a: &str, b: &str) -> bool {
    a.trim().trim_end_matches(['s', 'S']).eq_ignore_ascii_case(b)
}

/// One size of what is bought, as it is gathered over the lines.
struct Part {
    size: String,
    sure: Status,
    /// Where it stands among the sizes: the shortest first, what is not said last.
    rank: f64,
    lines: Vec<SheetLine>,
    pieces: usize,
    longest: f64,
    shortest: f64,
    by_the_foot: bool,
}

fn join(parts: &mut Vec<Part>, p: Part) {
    match parts.iter_mut().find(|q| q.size == p.size) {
        Some(q) => {
            q.sure = q.sure.max(p.sure);
            q.lines.extend(p.lines);
            q.pieces += p.pieces;
            q.longest = q.longest.max(p.longest);
            q.shortest = q.shortest.min(p.shortest);
            q.by_the_foot |= p.by_the_foot;
        }
        None => parts.push(p),
    }
}

/// A line with a part of its quantity.
fn with(l: &SheetLine, quantity: f64) -> SheetLine {
    let mut l = l.clone();
    l.priced.value = Some(quantity);
    l
}

/// The framing lumber a yard quotes by its length.
#[derive(Clone, Copy, PartialEq)]
enum Member {
    Stud,
    Plate,
    Joist,
    Rafter,
    Header,
    /// A rough sill, a sill plate, a rim, a ridge board: whatever else is bought by the foot.
    Other,
}

impl Member {
    /// What a material is, by the last word before its first comma ("Joist, 2x10", "Rim joist"), in Wood and Plastics or in no division.
    fn of(what: &str, lines: &[&SheetLine]) -> Option<Member> {
        if !lines.iter().all(|l| l.division.is_none_or(|d| d.number() == 6)) {
            return None;
        }
        let words = what.split(',').next()?.to_lowercase();
        if words.contains("window") || words.contains("door") {
            return None;
        }
        let last = words.split_whitespace().last()?.trim_end_matches('s').to_string();
        Some(match last.as_str() {
            "stud" => Member::Stud,
            "plate" => Member::Plate,
            "joist" => Member::Joist,
            "rafter" => Member::Rafter,
            "header" => Member::Header,
            "sill" => Member::Other,
            "board" if words.starts_with("ridge") => Member::Other,
            _ => return None,
        })
    }
}

/// The length a piece is bought in: the next even foot at or over it, from 8 ft.
fn stock(feet: f64) -> f64 {
    (((feet - NEAR_FT) / 2.0).ceil() * 2.0).max(8.0)
}

/// What the job holds that a size is read from.
struct Held {
    /// The length each line's pieces are ordered in, or the sheet they are: by the thing and the line, and by the material.
    of_line: HashMap<(String, String), Order>,
    of_material: HashMap<String, Order>,
    /// Each wall's height, and its headers, jack to jack.
    height: HashMap<String, (f64, Status)>,
    headers: HashMap<String, Vec<f64>>,
    /// The lengths of a floor's joists and of a roof's or a plane's rafters, up the slope.
    joists: HashMap<String, Vec<f64>>,
    rafters: HashMap<String, Vec<f64>>,
    /// The length of a hip, a valley or a ridge: one piece.
    edge: HashMap<String, f64>,
}

impl Held {
    fn of(job: &mut Job, est: &Estimate) -> Held {
        let on = |job: &mut Job, path: &str, name: &str| job.find(path).and_then(|e| job.world.get::<Measure>(e)).and_then(|m| m.0.get(name)).and_then(|d| Some((d.exact.or(d.value)?, d.status)));
        let mut of_material = HashMap::new();
        let mut q = job.world.query::<(&Node, &Supply)>();
        for (n, s) in q.iter(&job.world) {
            if let Some(o) = &s.order {
                of_material.insert(n.name.clone(), o.clone());
            }
        }
        let mut of_line = HashMap::new();
        let mut spacing = HashMap::new();
        let mut parent = HashMap::new();
        let mut q = job.world.query::<(&Node, &Kind, Option<&Cost>, Option<&MadeOf>, Option<&Condition>)>();
        for (n, kind, cost, made_of, condition) in q.iter(&job.world) {
            for l in cost.iter().flat_map(|c| &c.lines) {
                if let Some(o) = &l.order {
                    of_line.insert((n.path.clone(), l.description.clone()), o.clone());
                }
            }
            if *kind == Kind::Wall {
                if let Some((_, s)) = crate::finish::framing_of(crate::finish::wall_texts(cost, made_of, condition).iter().map(String::as_str)) {
                    spacing.insert(n.path.clone(), s);
                } else if crate::trim::names(cost, "header_length") {
                    // The headers are as long with the stud line taken off (call 543): any spacing gives them the same.
                    spacing.insert(n.path.clone(), 16.0 / 12.0);
                }
            }
            if let (Kind::RoofPlane, Some(p)) = (kind, &n.parent) {
                parent.insert(n.path.clone(), p.clone());
            }
        }
        let (mut height, mut edge) = (HashMap::new(), HashMap::new());
        for l in &est.lines {
            match l.kind {
                Kind::Wall => height.extend(on(job, &l.path, "height").map(|h| (l.path.clone(), h))),
                Kind::Hip | Kind::Valley | Kind::Ridge => edge.extend(on(job, &l.path, "true_length").map(|d| (l.path.clone(), d.0))),
                _ => {}
            }
        }
        let headers = placements(job)
            .0
            .into_iter()
            .filter_map(|p| match (&p.shape, spacing.get(&p.path)) {
                (Shape::Wall { a, b, height, holes, .. }, Some(s)) => {
                    let spans: Vec<[f64; 4]> = holes.iter().map(|h| h.2).collect();
                    let its = framing::frame(crate::geom::dist(*a, *b), *height, &spans, *s).iter().filter(|m| m.piece == framing::Piece::Header).map(framing::Member::length).collect();
                    Some((p.path, its))
                }
                _ => None,
            })
            .collect();
        let long = |[a, b]: &[crate::P2; 2]| crate::geom::dist(*a, *b);
        let joists = frames::floor_joists(job).into_iter().map(|(path, f)| (path, f.members.iter().map(long).collect())).collect();
        let mut rafters: HashMap<String, Vec<f64>> = HashMap::new();
        for f in frames::frames(job).into_iter().filter(|f| f.kind == Kind::RoofPlane) {
            let Some((slope, _)) = on(job, &f.path, "slope_factor") else { continue };
            let its: Vec<f64> = f.members.iter().map(|m| long(m) * slope).collect();
            if let Some(roof) = parent.get(&f.path) {
                rafters.entry(roof.clone()).or_default().extend(&its);
            }
            rafters.insert(f.path, its);
        }
        Held { of_line, of_material, height, headers, joists, rafters, edge }
    }

    fn order(&self, l: &SheetLine) -> Option<&Order> {
        self.of_line.get(&(l.path.clone(), l.description.clone())).or_else(|| self.of_material.get(l.material.as_ref()?))
    }

    /// The pieces a line's quantity is of, and how many of each: only where they come to what the line has.
    fn pieces(&self, m: Member, unit: &str, l: &SheetLine) -> Option<(&[f64], usize)> {
        let quantity = l.quantity.value?;
        let its: &[f64] = match m {
            Member::Joist => self.joists.get(&l.path)?,
            Member::Rafter if matches!(l.kind, Kind::Roof | Kind::RoofPlane) => self.rafters.get(&l.path)?,
            Member::Rafter | Member::Other => std::slice::from_ref(self.edge.get(&l.path)?),
            Member::Header => self.headers.get(&l.path)?,
            _ => return None,
        };
        let all = if one_unit(unit, "LF") { its.iter().sum::<f64>() } else { its.len() as f64 };
        let times = (quantity / all).round();
        (all > 0.0 && times >= 1.0 && (quantity - times * all).abs() < 0.001).then_some((its, times as usize))
    }

    /// One line of framing lumber, by the length its pieces are bought in.
    fn lumber(&self, m: Member, what: &str, unit: &str, l: &SheetLine, quantity: f64) -> Vec<Part> {
        // Its section, where its name does not have it.
        let (mut lead, mut sure) = (Vec::new(), Status::Known);
        if !what.contains(|c: char| c.is_ascii_digit()) {
            match section(&l.description) {
                Some(s) => {
                    lead.push(s);
                    // The starter's own words are a size to start from, and nobody's yet.
                    if the_starters(&l.description) {
                        sure = Status::Assumed;
                    }
                }
                None => {
                    lead.push(SIZE_NOT_SAID.to_string());
                    sure = Status::Unknown;
                }
            }
        }
        if treated(&l.description) && !treated(what) {
            lead.push("treated".into());
        }
        let part = |length: &str, sure: Status, rank: f64, line: SheetLine| {
            let size = lead.iter().map(String::as_str).chain([length]).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            Part { size, sure, rank, lines: vec![line], pieces: 0, longest: 0.0, shortest: f64::MAX, by_the_foot: false }
        };
        let by_foot = one_unit(unit, "LF");
        if m == Member::Stud && !by_foot {
            return vec![match self.height.get(&l.path) {
                Some((h, s)) => part(&format!("{} wall", as_scheduled(*h)), sure.max(*s), *h, l.clone()),
                None => part(LENGTH_NOT_SAID, Status::Unknown, f64::MAX, l.clone()),
            }];
        }
        // Ordered by the piece of so many feet.
        if let Some(o) = self.order(l).filter(|o| !by_foot && o.factor.unit.to_uppercase().starts_with("LF/")) {
            if let Some(feet) = o.factor.value {
                return vec![part(&format!("{} ft", view::num(feet)), sure.max(o.factor.status), feet, l.clone())];
            }
        }
        let Some((its, times)) = self.pieces(m, unit, l) else {
            return vec![if by_foot { Part { by_the_foot: true, ..part("", sure, f64::MAX, l.clone()) } } else { part(LENGTH_NOT_SAID, Status::Unknown, f64::MAX, l.clone()) }];
        };
        let all: f64 = its.iter().sum();
        let mut out: Vec<Part> = Vec::new();
        for feet in its {
            let bought = stock(*feet);
            let over = *feet > LONGEST_FT + NEAR_FT;
            let size = if over { OVER_LONGEST.to_string() } else { format!("{} ft", view::num(bought)) };
            let its_part = if by_foot { quantity * feet / all } else { times as f64 };
            let rank = if over { LONGEST_FT + 1.0 } else { bought };
            let mut line = with(l, its_part);
            if !by_foot {
                line.waste = None;
            }
            let mut p = part(&size, sure, rank, line);
            (p.longest, p.shortest) = (*feet, *feet);
            p.pieces = if by_foot { times } else { 0 };
            // One line in one row is there once, with its pieces added.
            match out.iter_mut().find(|q| q.size == p.size) {
                Some(q) => {
                    if let Some(x) = &mut q.lines[0].priced.value {
                        *x += its_part;
                    }
                    q.pieces += p.pieces;
                    q.longest = q.longest.max(p.longest);
                    q.shortest = q.shortest.min(p.shortest);
                }
                None => out.push(p),
            }
        }
        // What waste adds is of no one length.
        let counted = its.len() as f64 * times as f64;
        if !by_foot && quantity - counted > 1.0e-6 {
            out.push(part(WASTE_LENGTH, Status::Unknown, f64::MAX, with(l, quantity - counted)));
        }
        out
    }

    /// One line of sheets: how thick and how large, where the row's name does not say.
    fn sheet(&self, what: &str, l: &SheetLine) -> Part {
        let mut said = Vec::new();
        let mut sure = Status::Known;
        if thickness(what).is_none() {
            // What the sheet it is ordered by was taken to be says it too: Assumed, for no line of the job has it.
            let ordered = || thickness(&self.order(l)?.factor.source);
            said.push(thickness(&l.description).or_else(|| ordered().inspect(|_| sure = Status::Assumed)).unwrap_or_else(|| {
                sure = Status::Unknown;
                THICKNESS_NOT_SAID.into()
            }));
        }
        if sheet_size(what).is_none() {
            let order = self.order(l);
            said.push(sheet_size(&l.description).or_else(|| {
                let o = order?;
                sure = sure.max(o.factor.status);
                sheet_size(&o.factor.source)
            }).unwrap_or_else(|| {
                sure = Status::Unknown;
                SHEET_NOT_SAID.into()
            }));
        }
        // The sheet, then how thick: "4x8, 7/16 in".
        said.reverse();
        Part { size: said.join(", "), sure, rank: 0.0, lines: vec![l.clone()], pieces: 0, longest: 0.0, shortest: f64::MAX, by_the_foot: false }
    }
}

/// Whether the starter wrote these words: a material line of its assemblies has them whole.
fn the_starters(description: &str) -> bool {
    static LINES: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    LINES
        .get_or_init(|| {
            let rows = crate::building::shape::csv_rows(crate::tables::STARTER_LIBRARY);
            let column = |name: &str| rows.first().and_then(|head| head.iter().position(|c| c == name));
            let (Some(line), Some(class)) = (column("Line"), column("Cost type")) else { return Default::default() };
            rows.iter().skip(1).filter(|r| r.get(class).is_some_and(|c| c == "Material")).filter_map(|r| r.get(line).cloned()).collect()
        })
        .contains(description)
}

/// Two figures with an x between them, as lumber and sheets are named: 2x10, 4x8.
fn by(word: &str) -> Option<(u32, u32)> {
    let (a, b) = word.split_once(['x', '×'])?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split([' ', ',', ';', '(', ')']).filter(|w| !w.is_empty())
}

/// The lumber a line's words name: "Headers, two 2x10".
fn section(text: &str) -> Option<String> {
    words(text).find(|w| by(w).is_some()).map(str::to_string)
}

fn treated(text: &str) -> bool {
    words(text).any(|w| w.eq_ignore_ascii_case("treated") || w.eq_ignore_ascii_case("pressure-treated") || w == "PT")
}

/// How thick a sheet is, in its words: "23/32 in", "1 1/2 in".
fn thickness(text: &str) -> Option<String> {
    let w: Vec<&str> = words(text).collect();
    let figure = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let fraction = |s: &str| s.split_once('/').is_some_and(|(a, b)| figure(a) && figure(b));
    (0..w.len()).find_map(|i| match w[i] {
        s if fraction(s) => Some(if i > 0 && figure(w[i - 1]) { format!("{} {s} in", w[i - 1]) } else { format!("{s} in") }),
        s if figure(s) && w.get(i + 1) == Some(&"in") => Some(format!("{s} in")),
        _ => None,
    })
}

/// How large a sheet is, in its words: "4x8", or "4 ft by 8 ft".
fn sheet_size(text: &str) -> Option<String> {
    let w: Vec<&str> = words(text).collect();
    if let Some((a, b)) = w.iter().find_map(|w| by(w)) {
        return Some(format!("{a}x{b}"));
    }
    w.windows(5).find(|p| p[1] == "ft" && p[2] == "by" && p[4].starts_with("ft") && p[0].parse::<u32>().is_ok() && p[3].parse::<u32>().is_ok()).map(|p| format!("{}x{}", p[0], p[3]))
}

// ---- The subs' ----

/// Where a sub's work is and what size it is: each thing's level, and each run's size.
pub(crate) struct Places {
    level: HashMap<String, String>,
    /// A run as its trade writes it (`3/4" pipe, copper, type L`), and how sure its size is.
    pub(super) runs: HashMap<String, (String, Status)>,
    /// The same as a drawing has it, which does not say that its material is not said.
    drawn: HashMap<String, String>,
    /// What a fitting, a fixture or a device is, with its size or its amperage.
    pub(super) placed: HashMap<String, String>,
    /// How high a fixture or a device is set, where it does not stand on its floor: `bottom 48 in AFF` (contract 501F).
    pub(super) up: HashMap<String, String>,
}

impl Places {
    pub(crate) fn of(job: &mut Job) -> Places {
        let storeys = crate::building::storeys_of(job);
        let mut q = job.world.query::<(&Node, &Kind)>();
        let names: HashMap<String, String> = q.iter(&job.world).filter(|(_, k)| **k == Kind::Storey).map(|(n, _)| (n.path.clone(), n.name.clone())).collect();
        let level = storeys.into_iter().filter_map(|(path, s)| Some((path, names.get(&s)?.clone()))).collect();
        let mut q = job.world.query::<(&Node, &Kind, &Segment, Option<&MadeOf>, Option<&Cost>)>();
        let on: Vec<_> = q
            .iter(&job.world)
            .filter(|(_, k, ..)| k.is_segment())
            .map(|(n, k, s, made_of, cost)| {
                // What else says what it is of: what it is made of, then its lines.
                let lines = cost.iter().flat_map(|c| &c.lines).filter(|l| !l.off).flat_map(|l| l.made_of.iter().chain([&l.description]));
                let also: Vec<String> = made_of.and_then(|m| m.0.value.as_ref()).into_iter().chain(lines).cloned().collect();
                (n.path.clone(), *k, s.type_name.value.clone(), s.type_name.status, also)
            })
            .collect();
        let (mut runs, mut drawn) = (HashMap::new(), HashMap::new());
        for (path, kind, of, status, also) in on {
            let its = of.as_deref().and_then(|t| job.find(t)).and_then(|e| Some((job.world.get::<Node>(e)?.name.clone(), job.world.get::<SegmentType>(e)?.clone())));
            let sure = its.as_ref().filter(|t| run_size(&t.1).is_some()).map_or(Status::Unknown, |t| status.max(t.1.status()));
            let words = trade_words::run(kind, its.as_ref().map(|t| (t.0.as_str(), &t.1)), &also);
            runs.insert(path.clone(), (words.said.replace(';', ","), sure));
            drawn.insert(path, words.drawn);
        }
        let mut q = job.world.query::<(&Node, &Kind, &Placed)>();
        let quarters = |feet: f64| (feet * 48.0).round() / 4.0;
        let up = q.iter(&job.world).filter(|(_, k, _)| **k != Kind::Fitting).filter_map(|(n, _, p)| Some((n.path.clone(), quarters(p.offset.feet()?)))).filter(|(_, inches)| *inches > 0.0);
        let up = up.map(|(path, inches)| (path, format!("bottom {} AFF", units::show_length(&Len::One(inches), units::IN)))).collect();
        let items: HashMap<String, String> = {
            let mut q = job.world.query::<(&Node, &crate::Item)>();
            q.iter(&job.world).map(|(n, _)| (n.path.clone(), n.name.clone())).collect()
        };
        let placed = q.iter(&job.world).filter_map(|(n, k, p)| Some((n.path.clone(), trade_words::placed(*k, &n.name, p.what.value.as_deref(), p.item.as_ref().and_then(|i| items.get(i)).map(String::as_str))?))).collect();
        Places { level, runs, drawn, placed, up }
    }

    /// A run, or a fitting, a fixture or a device, as a drawing has it.
    pub(crate) fn drawn(&self, path: &str) -> Option<&str> {
        self.drawn.get(path).or_else(|| self.placed.get(path)).map(String::as_str)
    }

    pub(crate) fn level(&self, path: &str) -> Option<&str> {
        self.level.get(path).map(String::as_str)
    }
}

/// Whether a type's name says its size already: "Duct 16 in × 8 in" has 16 x 8 in, and "Pipe 1 3/4 in" has not 3/4 in.
pub(super) fn says(name: &str, size: &str) -> bool {
    let plain = |t: &str| t.to_lowercase().replace('×', "x").split_whitespace().filter(|w| *w != "in").collect::<String>().replace(',', "");
    let (name, size) = (plain(name), plain(size));
    let part = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit() || c == '/');
    name.match_indices(&size).any(|(at, _)| !part(name[..at].chars().last()) && !part(name[at + size.len()..].chars().next()))
}

/// A run's size: `3/4 in`, `12 x 8 in`.
pub(super) fn run_size(t: &SegmentType) -> Option<String> {
    let inches = |feet: f64| units::show_length(&Len::One((feet * 12.0 * 1.0e6).round() / 1.0e6), units::IN);
    match (t.round_ft(), t.rect_ft()) {
        (Some(d), _) => Some(inches(d)),
        (None, Some((w, d))) => Some(format!("{} x {}", inches(w).trim_end_matches(" in"), inches(d))),
        _ => None,
    }
}

/// The feet of one size of one scope, level by level; and how many fittings of one size (contract 538F).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Feet {
    pub scope: String,
    pub size: String,
    /// LF, or EA for a fitting.
    pub unit: &'static str,
    pub levels: Vec<(String, f64)>,
    /// Runs of it with no length yet.
    pub without: usize,
}

impl Feet {
    /// Under the rows: "By size: Piping, installed: 3/4" pipe, copper, type L: First floor 18 LF, Second floor 12 LF; 30 LF in all".
    pub(super) fn said(&self) -> String {
        let each: Vec<String> = self.levels.iter().map(|(level, x)| format!("{} {} {}", if level.is_empty() { "on no level" } else { level }, feet(*x), self.unit)).collect();
        let without = if self.without > 0 { format!("; {} more with no length yet", self.without) } else { String::new() };
        format!("By size: {}: {}: {}; {} {} in all{without}", self.scope, self.size, if each.is_empty() { "no length yet".to_string() } else { each.join(", ") }, feet(self.levels.iter().map(|l| l.1).sum()), self.unit)
    }

    pub(super) fn add(all: &mut Vec<Feet>, scope: &str, size: &str, unit: &'static str, level: &str, quantity: Option<f64>) {
        let at = all.iter().position(|f| f.scope == scope && f.size == size && f.unit == unit).unwrap_or_else(|| {
            all.push(Feet { scope: scope.into(), size: size.into(), unit, levels: Vec::new(), without: 0 });
            all.len() - 1
        });
        let f = &mut all[at];
        match (quantity, f.levels.iter_mut().find(|l| l.0 == level)) {
            (None, _) => f.without += 1,
            (Some(x), Some(l)) => l.1 += x,
            (Some(x), None) => f.levels.push((level.into(), x)),
        }
    }
}

/// Feet as they are read under a list: to the hundredth.
pub(crate) fn feet(x: f64) -> String {
    view::num((x * 100.0).round() / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_is_bought_at_the_next_even_foot_from_eight() {
        for (feet, bought) in [(2.0, 8.0), (8.0, 8.0), (8.01, 10.0), (11.9, 12.0), (12.0000001, 12.0), (18.5, 20.0), (20.0, 20.0)] {
            assert_eq!(stock(feet), bought, "{feet} ft");
        }
    }

    #[test]
    fn a_size_is_read_back_from_the_note_and_nothing_else_is_taken_for_one() {
        for size in ["8'-0\" wall", "8'-1 1/2\" wall", "16 ft", "over 20 ft: ask the yard", "size not said, 8 ft", "2x10, 12 ft", "4x8, 7/16 in", "4x8, thickness not said", "treated", "length not said: the waste"] {
            assert_eq!(size_on(&format!("{size}; includes 10 % waste")), Some(size));
        }
        for note in ["", "includes 10 % waste", "12 pieces", "3.4 roll worked out", "by the foot: the job has its length, not its pieces", "4 walls: a count is whole", "in stock"] {
            assert_eq!(size_on(note), None, "{note}");
        }
        assert_eq!(plain_size("8' 0\" Wall"), plain_size("8'-0\" wall"));
        assert_ne!(plain_size("8.5 ft"), plain_size("85 ft"));
    }

    #[test]
    fn a_size_is_read_as_it_is_written_and_never_guessed() {
        assert_eq!(section("Headers, two 2x10").as_deref(), Some("2x10"));
        assert_eq!(section("Headers, two plies"), None);
        assert_eq!(thickness("Plywood, 23/32 in").as_deref(), Some("23/32 in"));
        assert_eq!(thickness("Foam board, 1 1/2 in").as_deref(), Some("1 1/2 in"));
        assert_eq!(thickness("Subfloor"), None);
        assert_eq!(sheet_size("a 4 ft by 8 ft sheet").as_deref(), Some("4x8"));
        assert_eq!(sheet_size("OSB, 7/16 in, 4x9").as_deref(), Some("4x9"));
        assert_eq!(sheet_size("a sheet"), None);
        assert!(treated("Sill plate, treated, 2x6") && !treated("Sill, 2x6"));
        assert!(says("Duct 16 in × 8 in, assumed", "16 x 8 in") && says("Round duct, 6 in", "6 in") && says("Pipe 3/4 in round", "3/4 in"));
        assert!(!says("Pipe 1 3/4 in", "3/4 in") && !says("Trunk", "12 x 8 in") && !says("Duct 16 in", "6 in"));
        assert_eq!(as_scheduled(2.0 + 8.0 / 12.0), "2'-8\"");
    }
}
