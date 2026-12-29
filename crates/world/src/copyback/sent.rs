//! What a copy carries (contract 499Y, call 499; contract 533E, call 533): the takeoff, and none of the builder's costs, hours,
//! overhead, profit or price unless the builder says so, and never another party's prices or bids. What is kept back is Unknown in the
//! copy, its source saying the builder kept it. **One job has one price**: a copy sent with it states it as a figure, as it was sent
//! (`owner::PriceSent`), and works out no other. `Kept::from` is the one place that says what stays: the copy is made by it, and when
//! the copy comes back the job is read through it again, so that what was kept back is no change on either side.

use super::*;
use crate::check::{plain_name, same_name};
use crate::crews::{CrewRates, K_CREW_RATES};
use crate::owner::PriceSent;
use crate::tables::K_PRIOR;

/// What of the builder's goes with a copy. No choice sends another party's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The takeoff, with no hours, no costs and no markup.
    Unpriced,
    /// The takeoff with the builder's hours and production rates. Every unpriced copy made before contract 533E is this.
    Hours,
    /// The price, and each part's as the homeowner's page has them, and not one figure they are made of.
    Price,
    /// Unit costs, labor rates, allowances, hours, overhead and profit, and so the price.
    Costs,
    /// Those with no overhead, profit or price: what `--with costs` sent before contract 533E. Read in a copy that comes back;
    /// none is made now.
    CostsAlone,
}

impl Sent {
    const ALL: [Sent; 5] = [Sent::Unpriced, Sent::Hours, Sent::Price, Sent::Costs, Sent::CostsAlone];
    /// The mark a copy says it by. The last three words are of copies already sent and stay what they meant.
    fn mark(self) -> &'static str {
        match self {
            Sent::Unpriced => "no hours",
            Sent::Price => "price alone",
            Sent::Hours => "unpriced",
            Sent::CostsAlone => "costs",
            Sent::Costs => "price",
        }
    }
    pub(super) fn costs(self) -> bool {
        matches!(self, Sent::Costs | Sent::CostsAlone)
    }
    fn hours(self) -> bool {
        self == Sent::Hours || self.costs()
    }
}

/// Where a figure is from in a copy that does not carry it.
pub const KEPT: &str = "kept by the builder";
/// Where an allowance is from in a copy sent with the price (contract 544T point 8): the homeowner's page says it, and so does the copy.
pub const SENT: &str = "sent by the builder";
/// The figure entered on a line whose quantity is the builder's own time (a superintendent's days on site), where the time is kept.
const TIME: &str = "time";
/// Where a figure is from that the job never had: what a kept one is on a thing the copy added, once in the job.
const NO_PRICE: &str = "no price entered";
/// What stands in a source for the name of another party.
const ANOTHER: &str = "another party";
/// Which value of the job's the mark is that says what the copy was sent with: one mark more on the job itself.
const SENT_WITH: &str = "(sent with)";

/// A copy made for a party, and what is said of what went with it.
#[derive(Clone, Debug)]
pub struct Copied {
    pub text: String,
    pub said: Vec<String>,
}

/// What a copy for one party leaves out.
pub(super) struct Kept {
    party: String,
    sent: Sent,
    /// Every other supplier with a price in the job and every other bidder, the longest name first.
    others: Vec<String>,
    rates: CrewRates,
    /// The things whose allowance goes with the price: what the price sent says of money names them.
    allowances: BTreeSet<String>,
}

/// Every source in a value said without the folder of a drawing's file.
fn no_folder(v: &mut Value) {
    match v {
        Value::Object(m) => m.iter_mut().for_each(|(k, x)| match x {
            Value::String(s) if k == "source" => *s = crate::plans::without_folder(s),
            x => no_folder(x),
        }),
        Value::Array(a) => a.iter_mut().for_each(no_folder),
        _ => {}
    }
}

/// A figure as a copy that does not carry it has it.
fn kept(v: &Value) -> Value {
    let mut v = v.clone();
    (v["value"], v["status"], v["source"]) = (Value::Null, json!("Unknown"), json!(KEPT));
    v
}

pub(super) fn is_kept(v: &Value) -> bool {
    is_val(v) && v["value"].is_null() && v["source"] == KEPT
}

impl Kept {
    pub(super) fn from(things: &Things, party: &str, sent: Sent) -> Kept {
        let mut others: BTreeSet<String> = BTreeSet::new();
        let mut rates = CrewRates::default();
        for t in &things.list {
            others.extend(t.body.get(K_SUPPLY).and_then(|s| s["quotes"].as_object()).into_iter().flatten().map(|(k, _)| k.clone()));
            others.extend(t.body.get(K_BID).and_then(|b| b["from"].as_str()).map(str::to_string));
            if let Some(r) = t.body.get(K_CREW_RATES).and_then(|r| serde_json::from_value(r.clone()).ok()) {
                rates = r;
            }
        }
        let mut others: Vec<String> = others.into_iter().filter(|o| !same_name(o, party) && !o.trim().is_empty()).collect();
        others.sort_by_key(|o| std::cmp::Reverse(o.len()));
        Kept { party: party.to_string(), sent, others, rates, allowances: BTreeSet::new() }
    }
    /// With the allowances the price sent names: those in it, and those what is chosen is set against.
    fn with_allowances(mut self, things: &Things, price: Option<&PriceSent>, standing: &[String]) -> Kept {
        if let (Sent::Price, Some(price)) = (self.sent, price) {
            let against = |name: &str| price.against.iter().any(|a| a.name.eq_ignore_ascii_case(name));
            self.allowances = things.list.iter().filter(|t| t.body.contains_key(K_ALLOWANCE) && (standing.contains(&t.path) || against(&t.name))).map(|t| t.path.clone()).collect();
        }
        self
    }
    /// With the allowances a copy was sent with, by its own marks: a copy made before contract 544T was sent none.
    pub(super) fn sent_as(mut self, base: &Base, things: &Things) -> Kept {
        if self.sent == Sent::Price {
            let way: Way = vec![K_ALLOWANCE.into(), "rate".into()];
            self.allowances = things.list.iter().filter(|t| at_way(&t.body, &way).is_some_and(|v| base.held(&t.path, &way) && !base.kept_back(&t.path, &way, v))).map(|t| t.path.clone()).collect();
        }
        self
    }
    /// Whether a thing of the job stays whole: another party's bid, and an estimate made before, whoever made it.
    pub(super) fn stays(&self, body: &Map<String, Value>) -> bool {
        body.contains_key(K_PRIOR) || body.get(K_BID).is_some_and(|b| !same_name(b["from"].as_str().unwrap_or(""), &self.party))
    }
    /// Where another party's name stands in a text, as a word of its own in any capitals.
    fn named(&self, text: &str) -> Option<(usize, usize)> {
        let low = text.to_ascii_lowercase();
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        let of = |name: &str| -> Vec<(usize, usize)> { low.match_indices(&name.to_ascii_lowercase()).map(|(at, s)| (at, at + s.len())).filter(|(a, b)| edge(text[..*a].chars().next_back()) && edge(text[*b..].chars().next())).collect() };
        // A name that is part of the party's own ("Cedar" in "Cedar Yard") is the party's where it stands in it.
        let own = of(&self.party);
        self.others.iter().flat_map(|o| of(o)).filter(|(a, b)| !own.iter().any(|(x, y)| x <= a && b <= y)).min()
    }
    fn cost(&self, v: &mut Value) {
        // A price the builder took from another yard's list is that yard's (call 108), and is sent by no word.
        let anothers = v["source"].as_str().is_some_and(|s| self.named(s).is_some());
        if !v["value"].is_null() && (!self.sent.costs() || anothers) {
            *v = kept(v);
        }
    }
    pub(super) fn lines(&self, cost: &mut Value) {
        for line in cost["lines"].as_array_mut().into_iter().flatten() {
            // A labor line its crew's rate prices has a price, and it is the builder's.
            let by_crew = line["unit_cost"]["value"].is_null() && !self.sent.costs() && serde_json::from_value::<CostLine>(line.clone()).is_ok_and(|l| self.rates.price_for(&l).is_some());
            if let Some(v) = line.get_mut("unit_cost") {
                if by_crew { *v = kept(v) } else { self.cost(v) }
            }
            // How fast the builder's crew goes, and with it the hours; of supervision the quantity is time itself.
            if !self.sent.hours() && line["order"]["unit"] == crate::components::HOURS {
                if !line["order"]["factor"]["value"].is_null() {
                    line["order"]["factor"] = kept(&line["order"]["factor"]);
                }
                if line["class"] == json!(Class::Supervision) {
                    line["quantity"] = json!(TIME);
                    line["inputs"] = json!({ TIME: { "value": null, "unit": "", "status": "Unknown", "source": KEPT } });
                }
            }
        }
    }
    /// A thing's values as the copy has them.
    pub(super) fn from_body(&self, path: &str, body: &mut Map<String, Value>) {
        // The folders of the builder's machine are the builder's (call 538): a drawing goes by its file's name, and so does each source.
        if let Some(file) = body.get_mut(crate::plans::K_DRAWING).and_then(|d| d.get_mut("file")).and_then(|f| f.get_mut("value")) {
            if let Some(name) = file.as_str().map(|f| crate::plans::file_name(f).to_string()) {
                *file = json!(name);
            }
        }
        body.values_mut().for_each(no_folder);
        if let Some(c) = body.get_mut(K_COST) {
            self.lines(c);
        }
        if let Some(c) = body.get_mut(K_RECIPE).and_then(|r| r.get_mut("cost")) {
            self.lines(c);
        }
        if let Some(v) = body.get_mut(K_ALLOWANCE).and_then(|a| a.get_mut("rate")) {
            if !self.allowances.contains(path) {
                self.cost(v);
            } else if !v["value"].is_null() {
                v["source"] = json!(SENT);
            }
        }
        for (_, v) in body.get_mut(K_CREW_RATES).and_then(Value::as_object_mut).into_iter().flatten() {
            self.cost(v);
        }
        if let Some(supply) = body.get_mut(K_SUPPLY).and_then(Value::as_object_mut) {
            if let Some(v) = supply.get_mut("price") {
                self.cost(v);
            }
            if let Some(quotes) = supply.get_mut("quotes").and_then(Value::as_object_mut) {
                let theirs: Vec<String> = quotes.keys().filter(|k| !same_name(k, &self.party)).cloned().collect();
                theirs.iter().for_each(|k| { quotes.remove(k); });
                if quotes.is_empty() {
                    supply.remove("quotes");
                }
            }
        }
        if self.sent != Sent::Costs {
            for (_, v) in body.get_mut(K_MARKUP).and_then(Value::as_object_mut).into_iter().flatten() {
                if !v["value"].is_null() {
                    *v = kept(v);
                }
            }
        }
        // A day a figure was checked is kept with what it read.
        if let Some(days) = body.get_mut(K_MEASURED_ON).and_then(Value::as_object_mut) {
            let read = |t: &Value, any: &[&str]| t["value"].as_str().is_some_and(|v| any.iter().any(|w| v.contains(w)));
            let held: Vec<String> = days.iter().filter(|(name, t)| !self.sent.costs() && read(t, &["$"]) || !self.sent.hours() && read(t, &["/hr", "hr/"]) || self.sent != Sent::Costs && matches!(name.as_str(), "overhead" | "profit")).map(|(name, _)| name.clone()).collect();
            held.iter().for_each(|k| { days.remove(k); });
            if days.is_empty() {
                body.remove(K_MEASURED_ON);
            }
        }
        if !self.others.is_empty() {
            body.values_mut().for_each(|v| self.unnamed(v));
        }
    }
    /// Another party's name taken out of every source.
    fn unnamed(&self, v: &mut Value) {
        match v {
            Value::Object(m) => {
                for (k, x) in m.iter_mut() {
                    match x {
                        Value::String(s) if k == "source" => {
                            let (mut out, mut rest) = (String::new(), s.as_str());
                            while let Some((a, b)) = self.named(rest) {
                                out.push_str(&rest[..a]);
                                out.push_str(ANOTHER);
                                rest = &rest[b..];
                            }
                            if !out.is_empty() {
                                out.push_str(rest);
                                *s = out;
                            }
                        }
                        x => self.unnamed(x),
                    }
                }
            }
            Value::Array(a) => a.iter_mut().for_each(|x| self.unnamed(x)),
            _ => {}
        }
    }
    /// The job's things as this copy was given them.
    pub(super) fn things(&self, job: &Things) -> Things {
        let list: Vec<Thing> = job.list.iter().filter(|t| !self.stays(&t.body)).map(|t| {
            let mut t = t.clone();
            let path = t.path.clone();
            self.from_body(&path, &mut t.body);
            t
        }).collect();
        Things { at: list.iter().enumerate().map(|(i, t)| (t.path.clone(), i)).collect(), list, shapes: job.shapes.clone(), rules: job.rules.clone() }
    }
}

/// The text of a copy of the job for a party, with what of the builder's money goes with it, and what is said of it. The
/// job is not changed.
pub fn copy_sent(job: &mut Job, party: &str, sent: Sent) -> Result<Copied, String> {
    let party = the_party(party)?;
    let things = things_of(job)?;
    let price = if matches!(sent, Sent::Price | Sent::Costs) { PriceSent::of(job) } else { None };
    let standing: Vec<String> = if sent == Sent::Price { view::estimate(job).allowance_on.into_iter().map(|(path, _, _)| path).collect() } else { Vec::new() };
    let what_stays = Kept::from(&things, &party, sent).with_allowances(&things, price.as_ref(), &standing);
    let mut doc = doc_of(job)?;
    // What was taken into this file, and out of it, is this file's own (contract 544T point 9).
    if let Some(heading) = doc["header"].as_object_mut() {
        heading.remove(TAKEN);
        heading.remove(REMOVED);
    }
    let gone: HashSet<&str> = things.list.iter().filter(|t| what_stays.stays(&t.body)).map(|t| t.path.as_str()).collect();
    if let Some(data) = doc["data"].as_array_mut() {
        data.retain(|d| !gone.contains(d["path"].as_str().unwrap_or("")));
        for d in data {
            if let Some(kids) = d.get_mut("children").and_then(Value::as_object_mut) {
                let left: Map<String, Value> = kids.iter().filter(|(_, p)| !gone.contains(p.as_str().unwrap_or(""))).map(|(n, p)| (n.clone(), p.clone())).collect();
                *kids = left;
            }
            let path = d["path"].as_str().unwrap_or("").to_string();
            if let Some(body) = d.get_mut("attributes").and_then(Value::as_object_mut) {
                what_stays.from_body(&path, body);
            }
        }
    }
    // Read as any job file is, so that every figure worked out from a price is worked out again without it.
    let mut copy = file::load(&doc.to_string())?.0;
    let mut from = where_from(job, party.clone(), &mut copy)?;
    let root = top_of(&things).ok_or("the job does not read")?;
    from.as_it_was.entry(root).or_default().push_str(&format!("{}{}", way_mark(&vec![SENT_WITH.to_string()]), value_mark(sent.mark())));
    from.price = price;
    let price = from.price.as_ref().map(|p| p.price);
    copy.header.extra.insert(COPIED_FROM.into(), serde_json::to_value(from).map_err(|e| e.to_string())?);
    let text = file::save(&mut copy);
    Ok(Copied { text, said: said_of(&things, &party, sent, price) })
}

/// Whether this job is a copy that was sent without the builder's price: it is his, and is not missing (contract 538I point 4). Not where the
/// price was to go and the job had none yet.
pub fn price_not_sent(job: &Job) -> bool {
    let Ok(Some(from)) = copied_from(job) else { return false };
    let Some(root) = job.world.get::<Node>(job.root()).map(|n| n.path.clone()) else { return false };
    from.price.is_none() && Base::read(&from).is_ok_and(|b| matches!(b.sent(&root), Some(Sent::Unpriced | Sent::Hours | Sent::CostsAlone)))
}

/// The job itself, among its things.
pub(super) fn top_of(things: &Things) -> Option<String> {
    things.list.iter().find(|t| t.kind == Kind::Job).map(|t| t.path.clone())
}

/// What went and what did not, in the lines `copy` gives.
fn said_of(things: &Things, party: &str, sent: Sent, price: Option<f64>) -> Vec<String> {
    let so_many = view::so_many;
    let drawn = things.list.iter().filter(|t| said::is_bought(t.kind)).count();
    let lines: usize = things.list.iter().filter_map(|t| t.body.get(K_COST)?["lines"].as_array().map(Vec::len)).sum();
    let own = |key: &str| things.list.iter().filter(|t| match t.body.get(key) {
        Some(v) if key == K_BID => same_name(v["from"].as_str().unwrap_or(""), party),
        Some(v) => v["quotes"].as_object().is_some_and(|q| q.iter().any(|(k, v)| same_name(k, party) && !v["value"].is_null())),
        None => false,
    }).count();
    let mut went = vec![format!("{} and {}, with sizes and quantities", so_many(drawn, "thing"), so_many(lines, "line"))];
    let price = price.map(view::money);
    match sent {
        Sent::Unpriced => {}
        Sent::Hours => went.push("your hours and production rates".into()),
        Sent::Price => went.push(price.map_or_else(|| "no price: the job has none yet".into(), |p| format!("the price, {p}, and each part's price"))),
        Sent::Costs => went.push(format!("unit costs and labor rates, hours, overhead, profit and the price{}", price.map_or_else(|| "; the job has none yet".into(), |p| format!(", {p}")))),
        Sent::CostsAlone => went.push("unit costs, labor rates and hours".into()),
    }
    let theirs: Vec<String> = [(own(K_SUPPLY), "price"), (own(K_BID), "bid")].into_iter().filter(|(n, _)| *n > 0).map(|(n, what)| so_many(n, what)).collect();
    if !theirs.is_empty() {
        went.push(format!("{} of {party}'s", theirs.join(" and ")));
    }
    let mut not = match sent {
        Sent::Unpriced | Sent::Price => "no hours, no costs, no markup, no other party's prices",
        Sent::Hours => "no costs, no markup, no other party's prices",
        Sent::CostsAlone => "no markup, no other party's prices",
        Sent::Costs => "no other party's prices",
    }.to_string();
    if things.list.iter().any(|t| t.body.contains_key(K_PRIOR)) {
        not.push_str(", no earlier estimate");
    }
    // A cost that is another yard's price stays though costs were asked for, and the copy's job cost is short by it; its price is not.
    if sent.costs() {
        let what_stays = Kept::from(things, party, sent);
        let short: usize = things.list.iter().map(|t| {
            let mut b = t.body.clone();
            b.remove(K_MARKUP);
            what_stays.from_body(&t.path, &mut b);
            how_many_kept(&Value::Object(b))
        }).sum();
        if short > 0 {
            not.push_str(&format!("; {} of yours {} another yard's price: not sent, and its job cost leaves {} out; its price is yours as sent", so_many(short, "cost"), if short == 1 { "is" } else { "are" }, if short == 1 { "it" } else { "them" }));
        }
    }
    let mut out = vec![format!("  it has {}", went.join("; ")), format!("  it has {not}")];
    if sent == Sent::Unpriced {
        out.push("  to send more: --with hours, --with price, or --with costs".into());
    }
    out
}

fn how_many_kept(v: &Value) -> usize {
    match v {
        v if is_kept(v) => 1,
        Value::Object(m) => m.values().map(how_many_kept).sum(),
        Value::Array(a) => a.iter().map(how_many_kept).sum(),
        _ => 0,
    }
}

// ---------------------------------------------------------------- when it comes back

impl Base {
    /// What the copy was sent with; None for one made before a copy said, which has everything in it.
    pub(super) fn sent(&self, root: &str) -> Option<Sent> {
        let mark = self.0.get(root)?.get(&way_mark(&vec![SENT_WITH.to_string()]))?;
        Sent::ALL.into_iter().find(|s| value_mark(s.mark()) == *mark)
    }
    /// Whether the figure at this place was kept back when the copy was made: `v` is what either side has there now.
    pub(super) fn kept_back(&self, path: &str, way: &Way, v: &Value) -> bool {
        is_val(v) && self.0.get(path).and_then(|m| m.get(&way_mark(way))) == Some(&value_mark(&kept(v).to_string()))
    }
}

/// A value of the copy's as the job is to take it: wherever in it the copy still has just what it was sent (`copy` the
/// same as `sent`), the job's own (`job`) stands, a price kept back and a source that named another party alike.
pub(super) fn job_stands(out: &Value, copy: &Value, sent: Option<&Value>, job: Option<&Value>) -> Value {
    let (Some(sent), Some(job)) = (sent, job) else { return never_kept(out) };
    if sent == job {
        return never_kept(out);
    }
    if copy == sent {
        return job.clone();
    }
    let at = |v: &Value, k: &str| parts(v).and_then(|p| p.into_iter().find(|(q, _)| q == k).map(|(_, x)| x.clone()));
    match (out, parts(out)) {
        (Value::Object(m), Some(_)) => Value::Object(m.iter().map(|(k, x)| {
            let theirs = at(copy, k).unwrap_or(Value::Null);
            (k.clone(), job_stands(x, &theirs, at(sent, k).as_ref(), at(job, k).as_ref()))
        }).collect()),
        (Value::Array(_), Some(lines)) => Value::Array(lines.into_iter().map(|(k, x)| job_stands(x, &at(copy, &k).unwrap_or(Value::Null), at(sent, &k).as_ref(), at(job, &k).as_ref())).collect()),
        _ => never_kept(out),
    }
}

/// A figure kept back on what the job has no such figure for is one never entered.
fn never_kept(v: &Value) -> Value {
    match v {
        v if is_kept(v) => {
            let mut v = v.clone();
            v["source"] = json!(NO_PRICE);
            v
        }
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), never_kept(x))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(never_kept).collect()),
        other => other.clone(),
    }
}

/// What the job itself prices a cost line at, in words: its own unit cost, its crew's rate or its material's price. None
/// where it has none. `on`: the thing the line is on.
pub(super) fn figure_on_line(job: &Things, on: &Thing, line: &Value) -> Option<String> {
    let line: CostLine = serde_json::from_value(line.clone()).ok()?;
    let said = |v: &Val<f64>| v.value.map(|x| format!("${}{}", view::rate(x), v.unit.trim_start_matches('$')));
    let made_of = if line.of_material { on.body.get(K_MATERIAL).and_then(|m| m["value"].as_str()).map(str::to_string) } else { line.made_of.clone() };
    if let Some(name) = &made_of {
        let supply = job.list.iter().find(|t| t.body.contains_key(K_SUPPLY) && plain_name(&t.name) == plain_name(name))?.body.get(K_SUPPLY)?;
        return said(&serde_json::from_value(supply["price"].clone()).ok()?).map(|p| format!("its material's {p}"));
    }
    said(&line.unit_cost).or_else(|| {
        let rates: CrewRates = job.list.iter().find_map(|t| serde_json::from_value(t.body.get(K_CREW_RATES)?.clone()).ok())?;
        said(&rates.price_for(&line)?).map(|p| format!("the crew's {p}"))
    })
}

/// A party's own price for a material, as a copy has it: the quote under its name, or the price it typed where the
/// builder's was kept back. None where it gave none, and None too where the job has it already.
pub(super) struct OwnPrice {
    pub(super) price: Value,
    /// The job's quote of that party's, if it has one, and whether the job was given it since by somebody else than this copy.
    pub(super) had: Option<Value>,
    pub(super) both: bool,
}

/// Whether a value of a material's is what `own_price` speaks for.
pub(super) fn is_own_price(way: &Way, copy: &Map<String, Value>, party: &str, unpriced: bool) -> bool {
    let quoted = |k: &String| same_name(k, party);
    match way.as_slice() {
        [s, p] if s == K_SUPPLY && p == "price" => unpriced,
        [s, q, k] if s == K_SUPPLY && q == "quotes" => quoted(k) && at_way(copy, way).is_some(),
        [s, q] if s == K_SUPPLY && q == "quotes" => at_way(copy, way).and_then(Value::as_object).is_some_and(|m| m.keys().all(quoted)),
        _ => false,
    }
}

pub(super) fn own_price(base: &Base, copy: &Thing, job: &Thing, sent: &Map<String, Value>, party: &str, unpriced: bool) -> Option<OwnPrice> {
    let quote_in = |b: &Map<String, Value>| b.get(K_SUPPLY).and_then(|s| s["quotes"].as_object()?.iter().find(|(k, _)| same_name(k, party)).map(|(k, v)| (k.clone(), v.clone())));
    let way = |k: &str| -> Way { vec![K_SUPPLY.into(), "quotes".into(), k.into()] };
    let (quote, had) = (quote_in(&copy.body), quote_in(&job.body));
    let new_quote = quote.as_ref().filter(|(k, v)| !v["value"].is_null() && base.differs(&copy.path, &way(k), Some(v), None)).map(|(_, v)| v.clone());
    let price: Way = vec![K_SUPPLY.into(), "price".into()];
    let typed = at_way(&copy.body, &price).filter(|v| unpriced && !v["value"].is_null() && base.differs(&copy.path, &price, Some(v), None) && quote.is_none_or(|(_, q)| q["value"] != v["value"]));
    let own = new_quote.or_else(|| typed.cloned())?;
    let had = had.map(|(k, v)| (base.differs(&job.path, &way(&k), quote_in(sent).as_ref().map(|q| &q.1), Some(&v)), v));
    if had.as_ref().is_some_and(|(_, h)| agree(h, &own)) {
        return None;
    }
    let from_here = |v: &Value| v["source"].as_str().is_some_and(|s| s.ends_with(&taken_by(party)));
    Some(OwnPrice { price: own, both: had.as_ref().is_some_and(|(since, h)| *since && !from_here(h)), had: had.map(|(_, h)| h) })
}
