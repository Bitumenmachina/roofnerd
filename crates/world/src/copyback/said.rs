//! What a copy changed, in a builder's words (contract 499C): a thing added or removed said by what it is and whether it is
//! priced, a cost line value by value, what each side did where both changed it, and the clashes that go and come. Every
//! figure here is one the model worked out (the measures, the estimate, the clash list); nothing is worked out a second time.
//!
//! The words are "added", "removed" and "changed", as the model comparison programs write them
//! (`record/research/survey-shared-file-1216.md`, 4: Speckle's "added", "removed"), and "taken off" for a cost line, as
//! `remove-line` says it.

use super::*;
use crate::building::clash::{self, ClashKind};

/// One value of a thing or of a cost line that differs, in words, each side with where it came from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Differs {
    pub what: String,
    pub job_has: String,
    pub copy_has: String,
    pub job_source: String,
    pub copy_source: String,
}

// ---------------------------------------------------------------- a cost line, value by value

/// One value of a cost line.
struct OfLine {
    /// Where on the line it is held; the first is what it is known by.
    held: Vec<Vec<&'static str>>,
    /// The input it is, where it is one: held under `inputs`.
    input: Option<String>,
    what: String,
    text: String,
    status: Option<Status>,
    source: String,
    /// The value itself, to tell two apart.
    raw: Value,
}

impl OfLine {
    fn ways(&self) -> Vec<Way> {
        let mut all: Vec<Way> = self.held.iter().map(|w| w.iter().map(|s| s.to_string()).collect()).collect();
        all.extend(self.input.iter().map(|n| vec!["inputs".to_string(), n.clone()]));
        all
    }
    /// The value in a sentence: "its waste is 15 %".
    fn sentence(&self) -> String {
        match self.what.as_str() {
            MADE_OF => format!("it is made of {}", self.text),
            SWITCHED => format!("it is switched {}", self.text),
            what => format!("its {what} is {}", self.text),
        }
    }
}

const MADE_OF: &str = "made of";
const SWITCHED: &str = "switched";

fn status_of(v: &Value) -> Option<Status> {
    serde_json::from_value(v["status"].clone()).ok()
}

/// "$4.00/SF", as a price is written.
fn price_said(v: &Value) -> String {
    match v["value"].as_f64() {
        Some(x) => format!("${}{}", view::rate(x), v["unit"].as_str().unwrap_or("").trim_start_matches('$')),
        None => "not priced".into(),
    }
}

/// A cost line's values in the order they are said: what it is made of, how much, and then the rest.
fn of_line(line: &Value) -> Vec<OfLine> {
    let mut out = Vec::new();
    let mut put = |held: Vec<Vec<&'static str>>, what: &str, text: String, v: Option<&Value>, raw: Value| {
        out.push(OfLine { held, input: None, what: what.into(), text, status: v.and_then(status_of), source: v.and_then(|v| v["source"].as_str()).unwrap_or("").to_string(), raw });
    };
    let of_material = line["of_material"] == true;
    if line["made_of"].is_string() || of_material {
        let text = line["made_of"].as_str().map(str::to_string).unwrap_or_else(|| "its thing's material".into());
        put(vec![vec!["made_of"], vec!["of_material"]], MADE_OF, text, None, json!([line["made_of"], of_material]));
    }
    // A measure typed outright is the line's quantity, and is said as the figure it is.
    let typed = line["quantity"] == "measured";
    let measured = &line["inputs"]["measured"];
    if typed {
        put(vec![vec!["quantity"], vec!["inputs", "measured"]], "quantity", value_said(Some(measured)), Some(measured), json!(["measured", measured]));
    } else {
        put(vec![vec!["quantity"]], "quantity", view::words(line["quantity"].as_str().unwrap_or("")), None, line["quantity"].clone());
    }
    if let Some(v) = line.get("stretch_out") {
        put(vec![vec!["stretch_out"]], "stretch-out", value_said(Some(v)), Some(v), v.clone());
    }
    if let Some(v) = line.get("waste") {
        put(vec![vec!["waste"]], "waste", value_said(Some(v)), Some(v), v.clone());
    }
    if let Some(v) = line.get("order") {
        let called = if v["unit"] == HOURS { "production rate" } else { "order factor" };
        put(vec![vec!["order"]], called, value_said(Some(&v["factor"])), Some(&v["factor"]), v.clone());
    }
    if let Some(v) = line.get("unit_cost") {
        put(vec![vec!["unit_cost"]], "unit cost", price_said(v), Some(v), v.clone());
    }
    if let Some(v) = line.get("crew") {
        put(vec![vec!["crew"]], "trade", value_said(Some(v)), None, v.clone());
    }
    if let Some(v) = line.get("class") {
        let text = serde_json::from_value::<Class>(v.clone()).map(|c| c.title().to_string()).unwrap_or_else(|_| value_said(Some(v)));
        put(vec![vec!["class"]], "cost type", text, None, v.clone());
    }
    if let Some(v) = line.get("division") {
        put(vec![vec!["division"]], "division", value_said(Some(v)), None, v.clone());
    }
    let off = line["off"] == true;
    put(vec![vec!["off"]], SWITCHED, if off { "off" } else { "on" }.into(), None, json!(off));
    for (name, v) in line["inputs"].as_object().into_iter().flatten().filter(|(n, _)| !(typed && *n == "measured")) {
        out.push(OfLine { held: Vec::new(), input: Some(name.clone()), what: view::words(name), text: value_said(Some(v)), status: status_of(v), source: v["source"].as_str().unwrap_or("").into(), raw: v.clone() });
    }
    out
}

/// What a line has in place of a value it does not carry.
fn without(what: &str, line: &Value) -> String {
    match what {
        "unit cost" if line["made_of"].is_string() || line["of_material"] == true => "its material's",
        "trade" => "its division's",
        _ => "none",
    }
    .into()
}

/// Where a job's line and the copy's part, value by value, what it is made of first. `only`: the places on the line that are
/// asked of (none: all of it).
pub(super) fn line_differs(job: &Value, copy: &Value, only: &[Way]) -> Vec<Differs> {
    let (a, b) = (of_line(job), of_line(copy));
    let mut whats: Vec<&OfLine> = a.iter().collect();
    whats.extend(b.iter().filter(|y| !a.iter().any(|x| x.what == y.what)));
    // The order they are said in is one side's: a line that had nothing it was made of still has that said first.
    whats.sort_by_key(|x| x.what != MADE_OF);
    let find = |all: &[OfLine], what: &str| all.iter().position(|x| x.what == what);
    let mut out = Vec::new();
    let mut resourced = Vec::new();
    for w in whats {
        let (x, y) = (find(&a, &w.what).map(|i| &a[i]), find(&b, &w.what).map(|i| &b[i]));
        let raw = |v: Option<&OfLine>| v.map(|v| v.raw.clone());
        let asked = only.is_empty() || w.ways().iter().any(|h| only.iter().any(|o| h.starts_with(o) || o.starts_with(h)));
        if !asked || raw(x) == raw(y) {
            continue;
        }
        let one_sure = x.and_then(|v| v.status) == y.and_then(|v| v.status);
        let said = |v: Option<&OfLine>, line: &Value| match v {
            None => without(&w.what, line),
            Some(v) => match v.status {
                Some(s) if s != Status::Unknown && !(one_sure && s == Status::Known) => format!("{}, {s:?}", v.text),
                _ => v.text.clone(),
            },
        };
        let source = |v: Option<&OfLine>| v.map(|v| v.source.clone()).unwrap_or_default();
        let d = Differs { what: w.what.clone(), job_has: said(x, job), copy_has: said(y, copy), job_source: source(x), copy_source: source(y) };
        if d.job_has == d.copy_has { resourced.push(d) } else { out.push(d) }
    }
    if out.is_empty() {
        out.extend(resourced.into_iter().map(|d| Differs { copy_has: "the same, its source said otherwise".into(), ..d }));
    }
    out
}

/// What one side changed of a line since the copy was made: "its waste is 15 %, its unit cost is $5.00/SF", with where the
/// first of them came from. What the line was is held only as marks, so what is said is what it is now.
pub(super) fn line_since(base: Option<&Base>, path: &str, at: &Way, line: &Value) -> (String, String) {
    let Some(base) = base else { return ("it is changed".into(), String::new()) };
    let under = |rest: &Way| at.iter().chain(rest).cloned().collect::<Way>();
    let held = |rest: &Way| rest.iter().try_fold(line, |v, k| v.get(k));
    let now = of_line(line);
    let mut out = Vec::new();
    let mut source = String::new();
    for v in &now {
        if v.ways().iter().any(|w| held(w).is_some_and(|x| base.differs(path, &under(w), Some(x), None))) {
            if source.is_empty() {
                source = v.source.clone();
            }
            out.push(v.sentence());
        }
    }
    for (key, what) in [("made_of", "it is made of no material"), ("waste", "it has no waste"), ("stretch_out", "it has no stretch-out"), ("crew", "it names no trade"), ("off", "it is switched on")] {
        let w = vec![key.to_string()];
        if line.get(key).is_none() && base.held(path, &under(&w)) && !(key == "made_of" && now.iter().any(|v| v.what == MADE_OF)) {
            out.push(what.into());
        }
    }
    (if out.is_empty() { "it is changed".into() } else { out.join(", ") }, source)
}

// ---------------------------------------------------------------- a thing, said so a person knows it

/// Whether a thing of this kind is drawn or set down to be bought, and is not what others go by.
pub(super) fn is_bought(kind: Kind) -> bool {
    !matches!(kind, Kind::Job | Kind::Type | Kind::System | Kind::Material | Kind::Condition | Kind::Storey | Kind::Drawing | Kind::RoomLine | Kind::Prior | Kind::Bid | Kind::Roof)
}

/// One cost line of the estimate as a row says it: how much of it is bought and what it comes to.
#[derive(Clone, Debug)]
pub(super) struct Priced {
    description: String,
    said: String,
}

/// What a job works out of its things, read once: what each is by its size and where, its cost lines, and its price.
pub(super) struct Reading {
    is: HashMap<String, String>,
    lines: HashMap<String, Vec<Priced>>,
    /// What has an allowance in the price in place of its lines.
    allowed: HashSet<String>,
    pub(super) cost: Money,
    pub(super) price: Option<f64>,
    /// What is drawn and has nothing priced on it, or has a line with no price.
    bare: HashSet<String>,
    /// What is in the price at what it was before it was made another type, by name (contract 538I point 1).
    pub(super) at_old_price: Vec<String>,
    /// The estimate it was read from.
    pub(super) est: view::Estimate,
    /// What tells each thing whose name another has apart from it, by path: "first floor, living room".
    pub(super) apart: HashMap<String, String>,
}

impl Reading {
    /// The money alone, and what each line comes to.
    pub(super) fn of_money(job: &mut Job) -> Reading {
        let est = view::estimate(job);
        let mut lines: HashMap<String, Vec<Priced>> = HashMap::new();
        for l in &est.lines {
            let much = l.priced.value.map(|q| format!("{} {}, ", quantity_said(q, &l.priced.unit), l.priced.unit)).unwrap_or_else(|| "quantity not known, ".into());
            let money = l.amount.value.map(view::money).unwrap_or_else(|| "not priced".into());
            let out = if l.off { ", switched off" } else if l.under_allowance { ", under an allowance" } else if l.under_bid { ", under an awarded bid" } else { "" };
            lines.entry(l.path.clone()).or_default().push(Priced { description: l.description.clone(), said: format!("{much}{money}{out}") });
        }
        let allowed = est.allowance_on.iter().map(|(p, _, _)| p.clone()).collect();
        let at_old_price = view::at_the_old_price(job, &est);
        let bare = view::not_priced_things(job).into_iter().filter_map(|(e, _)| Some(job.world.get::<Node>(e)?.path.clone())).chain(crate::export::with_no_price(job, &est)).collect();
        Reading { at_old_price, is: HashMap::new(), apart: HashMap::new(), lines, allowed, cost: (est.job_cost.value, est.job_cost.left_out.len()), price: est.price.value, bare, est }
    }
    /// How many things it has that a job did not have before and that nobody has priced: they are in no total (contract 533E).
    pub(super) fn added_no_price(&self, before: &Things) -> usize {
        self.bare.iter().filter(|p| before.get(p).is_none()).count()
    }
    /// The money, and what each thing is.
    pub(super) fn of(job: &mut Job, things: &Things) -> Reading {
        let apart = crate::owner::names_apart(job).into_iter().filter_map(|(path, said)| Some((path.clone(), said.strip_prefix(&things.get(&path)?.name)?.strip_prefix(", ")?.to_string()))).collect();
        Reading { is: what_each_is(job, things), apart, ..Reading::of_money(job) }
    }
    /// The line a way names ("[Lap siding]", or "[Lap siding]2" for the second of that name): "88 SF, $352.00".
    pub(super) fn line(&self, path: &str, key: &str) -> String {
        let (name, nth) = line_named(key);
        self.lines.get(path).and_then(|all| all.iter().filter(|l| l.description == name).nth(nth)).map(|l| l.said.clone()).unwrap_or_else(|| "not priced".into())
    }
    /// What a thing is, and whether it is priced; and its lines, each said.
    pub(super) fn thing(&self, t: &Thing, path: &str) -> (String, Vec<String>) {
        let mut said: Vec<String> = self.is.get(path).filter(|s| !s.is_empty()).cloned().into_iter().collect();
        let lines: &[Priced] = self.lines.get(path).map(Vec::as_slice).unwrap_or_default();
        let bought = is_bought(t.kind);
        if self.allowed.contains(path) {
            said.push("priced by its allowance".into());
        } else if lines.is_empty() && bought {
            said.push("not priced".into());
        }
        (said.join(", "), lines.iter().map(|l| format!("{}: {}", l.description, l.said)).collect())
    }
}

/// The line a way's key names, and which of them where a thing has two of one name.
pub(super) fn line_named(key: &str) -> (&str, usize) {
    let (name, n) = key.strip_prefix('[').and_then(|k| k.rsplit_once(']')).unwrap_or((key, ""));
    (name, n.parse::<usize>().map(|n| n.saturating_sub(1)).unwrap_or(0))
}

/// A quantity with no more places than it has, thousands parted.
fn quantity_said(q: f64, unit: &str) -> String {
    let text = view::figure_shown(q, view::priced_places(q, unit));
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_string() } else { text }
}

/// Each thing by what a person knows it by: its size, how long it is, what it is in, and its level.
fn what_each_is(job: &mut Job, things: &Things) -> HashMap<String, String> {
    let placed: HashMap<String, Placement> = placements(job).0.into_iter().map(|p| (p.path.clone(), p)).collect();
    let rooms = room_outlines(job);
    let measures: HashMap<String, Measure> = job.world.query::<(&Node, &Measure)>().iter(&job.world).map(|(n, m)| (n.path.clone(), m.clone())).collect();
    let measured = |path: &str, name: &str| measures.get(path)?.0.get(name)?.value;
    let text = |v: &Value| v["value"].as_str().map(str::to_string);
    let named = |v: &Value| text(v).map(|p| things.get(&p).map(|t| t.name.clone()).unwrap_or(p));
    let feet = |v: &Value| serde_json::from_value::<Val<Len>>(v.clone()).ok().and_then(|v| v.feet());
    let across = |v: &Value| feet(v).map(units::length_said).unwrap_or_else(|| "not known".into());
    let mut out = HashMap::new();
    for t in &things.list {
        let get = |k: &str| t.body.get(k).unwrap_or(&Value::Null);
        let mut said: Vec<String> = Vec::new();
        match t.kind {
            Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable | Kind::Beam => {
                let system = named(get(K_IN_SYSTEM));
                said.push(placed.get(&t.path).and_then(|p| p.tag.clone()).or_else(|| named(&get(K_SEGMENT)["type"])).unwrap_or_else(|| "size not known".into()));
                // The size says what it carries where the trade has a word for it; else its system's own name does.
                let carried = text(get(K_IN_SYSTEM)).and_then(|s| things.get(&s)).and_then(|s| trade_word(s.body.get(K_SYSTEM)?["classification"].as_str()?)).is_some();
                match system {
                    Some(name) if !carried => said.push(name),
                    None if t.kind != Kind::Beam => said.push("on no system".into()),
                    _ => {}
                }
                let long = measured(&t.path, if t.kind == Kind::Beam { "length" } else { "true_length" });
                said.push(long.map(|x| format!("{} long", units::length_said(x))).unwrap_or_else(|| "length not known".into()));
            }
            Kind::Door | Kind::Window | Kind::Opening => {
                let kind = text(&get(K_OPENING)["type"]).and_then(|p| things.get(&p));
                said.extend(kind.map(|k| k.name.clone()));
                if let Some(k) = kind.and_then(|k| k.body.get(K_OPENING_TYPE)) {
                    said.push(format!("{} wide by {} high", across(&k["width"]), across(&k["height"])));
                }
                said.extend(t.parent.as_ref().and_then(|p| things.get(p)).map(|w| format!("in {}", w.name)));
            }
            Kind::Fixture | Kind::Equipment | Kind::Furnishing => {
                said.extend(text(&get(K_PLACED)["what"]).filter(|w| *w != t.name && !numbered_from(&t.name, w)));
                let at = job_point(get(K_PLACED));
                let room = at.and_then(|at| things.list.iter().filter(|r| r.kind == Kind::Room && r.parent == t.parent).find(|r| rooms.get(&r.path).is_some_and(|o| crate::vif::inside(o, at))));
                said.extend(room.map(|r| format!("in {}", r.name)));
            }
            Kind::Wall | Kind::Footing => {
                said.extend(named(&get(K_WALL)["type"]));
                // As the takeoff reads it (call 505): an outside wall at its outside face.
                let long = job.find(&t.path).and_then(|e| crate::building::wall_read(&job.world, e)).and_then(|r| r.length.value).or_else(|| measured(&t.path, "plan_length"));
                said.extend(long.map(|x| format!("{} long", units::length_said(x))));
                said.extend(measured(&t.path, "height").filter(|_| t.kind == Kind::Wall).map(|x| format!("{} high", units::length_said(x))));
            }
            Kind::Type => {
                said.extend([K_OPENING_TYPE, K_ITEM].iter().filter_map(|k| t.body.get(*k)).map(|k| format!("{} wide by {} high", across(&k["width"]), across(&k["height"]))));
            }
            Kind::Material => said.extend(t.body.get(K_SUPPLY).map(|s| price_said(&s["price"]))),
            k => {
                if let Some((x, unit)) = k.priced_by().and_then(|(name, unit)| Some((measured(&t.path, name)?, unit))) {
                    said.push(format!("{} {unit}", quantity_said(x, unit)));
                }
            }
        }
        said.extend(level_of(things, t));
        out.insert(t.path.clone(), said.join(", "));
    }
    out
}

/// Where a thing set down stands on plan, in feet.
fn job_point(placed: &Value) -> Option<[f64; 2]> {
    serde_json::from_value::<Val<P2>>(placed["at"].clone()).ok().and_then(|at| {
        let d = units::coord_divisor(&at.unit).ok()?;
        at.value.map(|p| p.map(|x| x / d))
    })
}

/// The level a thing is on, by name; None for a level itself and for what is on none.
pub(super) fn level_of(things: &Things, t: &Thing) -> Option<String> {
    std::iter::successors(t.parent.as_ref().and_then(|p| things.get(p)), |t| t.parent.as_ref().and_then(|p| things.get(p))).find(|t| t.kind == Kind::Storey).map(|t| t.name.clone())
}

/// The names that stand on two levels or more, in the job or in the copy: each of those things is said with its level.
pub(super) fn on_two_levels(all: [&Things; 2]) -> HashSet<String> {
    let mut seen: HashMap<&str, String> = HashMap::new();
    let mut out = HashSet::new();
    for things in all {
        for t in &things.list {
            let Some(level) = level_of(things, t) else { continue };
            match seen.get(t.name.as_str()) {
                Some(l) if *l != level => {
                    out.insert(t.name.clone());
                }
                Some(_) => {}
                None => {
                    seen.insert(&t.name, level);
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------- the clashes

/// What a copy does to the clash list: each clash by its two things and where, as the list itself says them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClashMove {
    pub gone: Vec<String>,
    pub new: Vec<String>,
}

/// The clashes of a job by their two things: what is in the same space, and what is in a door's way.
pub(super) type Met = BTreeMap<(String, String, bool), String>;

/// The clash list as the model finds it (`clash::clashes`), each pair once, in the list's own words.
pub(super) fn met(job: &mut Job) -> Result<Met, String> {
    let found = clash::clashes(job, None)?;
    let (pairs, places) = (clash::pairs_said(job, &found), clash::places_of(job, &found).0);
    let mut out = Met::new();
    for ((c, pair), at) in found.found.iter().zip(pairs).zip(places) {
        let door = c.how == ClashKind::DoorWay;
        if !door && (c.how != ClashKind::Hard || c.through || c.set_against) {
            continue;
        }
        let key = if c.a <= c.b { (c.a.clone(), c.b.clone(), door) } else { (c.b.clone(), c.a.clone(), door) };
        let at = at.level_and_room();
        let mut said = pair;
        if door {
            said.push_str(", in the door's way");
        }
        if !at.is_empty() {
            said.push_str(&format!(": {at}"));
        }
        if c.status != Status::Known {
            said.push_str(", to verify");
        }
        out.entry(key).or_insert(said);
    }
    Ok(out)
}

impl ClashMove {
    pub(super) fn between(before: &Met, after: &Met) -> ClashMove {
        let not_in = |a: &Met, b: &Met| a.iter().filter(|(k, _)| !b.contains_key(*k)).map(|(_, s)| s.clone()).collect();
        ClashMove { gone: not_in(before, after), new: not_in(after, before) }
    }
    /// "clashes: 1 gone, 1 new", and each under it.
    pub(super) fn lines(&self, heading: &str) -> Vec<String> {
        let n = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.len().to_string() };
        let mut out = vec![format!("  {heading}: {} gone, {} new", n(&self.gone), n(&self.new))];
        out.extend(self.gone.iter().map(|s| format!("    gone  {s}")));
        out.extend(self.new.iter().map(|s| format!("    new   {s}")));
        out
    }
}
