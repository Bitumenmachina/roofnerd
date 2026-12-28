//! A copy of the job goes to another party and comes back (`record/PROPOSALS.md` 51, contract 379C).
//!
//! * `copy_for` writes a copy that says which job it was made from, when and for whom, and carries a mark of each value
//!   as it then was, so that when it comes back what the party changed is told from what the job changed since.
//! * `compare` lists what the copy has that the job has not: added, removed, changed, and both changed where the job
//!   changed the same thing since. What each moves in the price is the estimate of a trial copy of the job with that one
//!   change taken; nothing here adds money up.
//! * `take` makes the changes chosen in the job, all by one road (`make`), which the trial goes by too. A thing is moved,
//!   measured, renamed, priced and taken out by the functions of `editing` and `Job` that a person's own change goes
//!   by; a value that has no such function is written and the whole job read again, so every check a job file goes
//!   through is run on it. What is not taken is said, and why.
//!
//! A thing's path never changes and is never given out twice in one job, so a thing that was in the job when the copy
//! was made is the same thing in both, whatever either calls it now. A thing added since is another thing, whatever its
//! number and its name.

mod said;
mod sent;
pub use said::{ClashMove, Differs};
pub use sent::{copy_sent, price_not_sent, Copied, Sent, KEPT};
use sent::{figure_on_line, is_kept, is_own_price, job_stands, own_price, top_of, Kept};
use said::{line_differs, line_named, line_since, met, on_two_levels, Reading};

use crate::name::WORD;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde_json::{json, Map, Value};

use crate::building::*;
use crate::components::*;
use crate::editing::{self as ed, Entered};
use crate::file;
use crate::job::{now, Job};
use crate::measured::{MeasuredOn, K_MEASURED_ON};
use crate::tables::K_MOUNTING;
use crate::units::{self, Len};
use crate::value::{Status, Val};
use crate::view;

/// The one value a copy's heading carries that a job's does not. Written only by `copy_for`.
pub const COPIED_FROM: &str = "copiedFrom";
/// What `marks` calls a thing's name and what it is in; no component of a job file is called so.
const NAME: &str = "(name)";
const IN: &str = "(in)";
/// Stands before the path of a thing only the copy has, so that it is never read as the job's thing of that number.
const NEW: char = '\u{1}';

// ---------------------------------------------------------------- who is working

/// Who is working on this machine: a name and a trade, asked once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Who {
    pub name: String,
    pub trade: String,
}

impl Who {
    pub fn new(name: &str, trade: &str) -> Result<Who, String> {
        let tidy = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let (name, trade) = (tidy(name), tidy(trade));
        if name.is_empty() || trade.is_empty() {
            return Err("who is working is a name and a trade, like \"Ana Ruiz\" \"plumbing\"".into());
        }
        if [&name, &trade].iter().any(|s| s.contains([',', ';', '(', ')']) || s.chars().any(char::is_control)) {
            return Err("a name and a trade are written without a comma, a semicolon or brackets".into());
        }
        Ok(Who { name, trade })
    }
    pub fn said(&self) -> String {
        format!("{}, {}", self.name, self.trade)
    }
    /// A source with who gave it and the day: "laser, Ana Ruiz, plumbing, 2026-12-25". Said once, however often it is asked. (No
    /// semicolon: a level stops standing on the one below when its source has one, `editing::measure`.)
    pub fn signed(&self, source: &str, day: &str) -> String {
        let by = format!(", {}, {day}", self.said());
        if source.trim().is_empty() || source.ends_with(&by) { source.to_string() } else { format!("{source}{by}") }
    }
}

/// The division a party's words name ("Reyes Plumbing", "electrician"), where they name one.
pub fn division_of_words(words: &str) -> Option<Division> {
    if let Ok(d) = Division::parse(words) {
        return Some(d);
    }
    const STEMS: [(&str, Division); 33] = [
        ("plumb", Division::Mechanical), ("pipefit", Division::Mechanical), ("hvac", Division::Mechanical), ("heating", Division::Mechanical), ("mechanical", Division::Mechanical), ("electric", Division::Electrical),
        ("excavat", Division::SiteConstruction), ("grading", Division::SiteConstruction), ("sitework", Division::SiteConstruction), ("concrete", Division::Concrete), ("foundation", Division::Concrete),
        ("mason", Division::Masonry), ("brick", Division::Masonry), ("stone", Division::Masonry), ("steel", Division::Metals), ("iron", Division::Metals),
        ("fram", Division::WoodAndPlastics), ("carpent", Division::WoodAndPlastics), ("millwork", Division::WoodAndPlastics), ("cabinet", Division::WoodAndPlastics), ("trim", Division::WoodAndPlastics),
        ("roof", Division::ThermalAndMoistureProtection), ("insulat", Division::ThermalAndMoistureProtection), ("waterproof", Division::ThermalAndMoistureProtection), ("siding", Division::ThermalAndMoistureProtection),
        ("glaz", Division::DoorsAndWindows), ("window", Division::DoorsAndWindows), ("door", Division::DoorsAndWindows), ("paint", Division::Finishes), ("drywall", Division::Finishes), ("tile", Division::Finishes),
        ("floor", Division::Finishes), ("elevator", Division::ConveyingSystems),
    ];
    let low = words.to_lowercase();
    low.split(|c: char| !c.is_alphanumeric()).find_map(|w| STEMS.iter().find(|(stem, _)| w.starts_with(stem)).map(|(_, d)| *d))
}

// ---------------------------------------------------------------- the job as values

/// One thing of a job as the file holds it, less what is worked out: its name, what it is in and its entered values.
#[derive(Clone, Debug)]
struct Thing {
    path: String,
    name: String,
    parent: Option<String>,
    kind: Kind,
    body: Map<String, Value>,
}

/// What a job file holds that is worked out from the rest, or is the file's own bookkeeping.
const WORKED_OUT: [&str; 5] = [K_CLASS, K_MEASURE, K_LINE_QUANTITIES, K_PRICED, K_SOLVE];

struct Things {
    list: Vec<Thing>,
    at: HashMap<String, usize>,
    /// The shapes and the cabinet rules of the job's own, by what each is called.
    shapes: BTreeMap<String, Value>,
    rules: BTreeMap<String, Value>,
}

impl Things {
    fn get(&self, path: &str) -> Option<&Thing> {
        self.at.get(path).map(|i| &self.list[*i])
    }
}

fn doc_of(job: &mut Job) -> Result<Value, String> {
    serde_json::from_str(&file::save(job)).map_err(|e| format!("the job could not be read back ({})", file::plainly(&e.to_string())))
}

fn things_of(job: &mut Job) -> Result<Things, String> {
    let doc = doc_of(job)?;
    let empty = Vec::new();
    let data = doc["data"].as_array().unwrap_or(&empty);
    let mut held: HashMap<&str, (&str, &str)> = HashMap::new();
    for d in data {
        for (name, child) in d["children"].as_object().into_iter().flatten() {
            held.insert(child.as_str().unwrap_or(""), (d["path"].as_str().unwrap_or(""), name));
        }
    }
    let mut list = Vec::new();
    for d in data {
        let path = d["path"].as_str().unwrap_or("").to_string();
        let (parent, name) = held.get(path.as_str()).map(|(p, n)| (Some(p.to_string()), n.to_string())).unwrap_or((None, path.clone()));
        let mut body = d["attributes"].as_object().cloned().unwrap_or_default();
        let kind: Kind = serde_json::from_value(body.get(K_CLASS).cloned().unwrap_or(Value::Null)).map_err(|_| format!("{path} does not say what it is"))?;
        for k in WORKED_OUT {
            body.remove(k);
        }
        if let Some(Value::Object(info)) = body.get_mut(K_JOB) {
            info.remove("next_id");
        }
        // A plane or a line of a roof solved from its footprint is drawn from the footprint: only what was priced or said on it is its own.
        if body.contains_key(K_SOLVED) {
            for k in [K_SOLVED, K_OUTLINE, K_PITCH, K_RUN] {
                body.remove(k);
            }
            body.insert(K_SOLVED.into(), d["attributes"][K_SOLVED]["from"].clone());
        }
        if let Some(p) = &parent {
            body.insert(IN.into(), json!(p));
            body.insert(NAME.into(), json!(name));
        }
        list.push(Thing { path, name, parent, kind, body });
    }
    let called = |key: &str, by: &str| -> BTreeMap<String, Value> { doc[key].as_array().into_iter().flatten().filter_map(|s| Some((s[by].as_str()?.to_string(), s.clone()))).collect() };
    let at = list.iter().enumerate().map(|(i, t)| (t.path.clone(), i)).collect();
    Ok(Things { at, shapes: called("shapes", "name"), rules: called("cabinetRules", "code"), list })
}

/// A value with how sure it is and where it came from.
fn is_val(v: &Value) -> bool {
    v.get("status").is_some() && v.get("source").is_some()
}

/// The parts of a value that are compared one by one, each by its key; None where it is one value. Cost lines go by their descriptions.
fn parts(v: &Value) -> Option<Vec<(String, &Value)>> {
    match v {
        Value::Object(m) if !is_val(v) && !m.is_empty() => Some(m.iter().map(|(k, v)| (k.clone(), v)).collect()),
        Value::Array(a) if !a.is_empty() && a.iter().all(|x| x["description"].is_string()) => {
            let mut seen: HashMap<&str, usize> = HashMap::new();
            Some(a.iter().map(|x| {
                let d = x["description"].as_str().unwrap_or("");
                let n = seen.entry(d).or_insert(0);
                *n += 1;
                (if *n == 1 { format!("[{d}]") } else { format!("[{d}]{n}") }, x)
            }).collect())
        }
        _ => None,
    }
}

type Way = Vec<String>;

fn leaves(way: &Way, v: &Value, out: &mut Vec<(Way, String)>) {
    match parts(v) {
        Some(parts) => {
            for (k, x) in parts {
                let mut w = way.clone();
                w.push(k);
                leaves(&w, x, out);
            }
        }
        None => out.push((way.clone(), v.to_string())),
    }
}

/// FNV-1a, 64 bits: the same mark on every machine and in every version of the program, which the standard library's own does not promise.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

fn way_mark(way: &Way) -> String {
    format!("{:08x}", mark(&way.join("\u{1f}")) & 0xffff_ffff)
}

fn value_mark(text: &str) -> String {
    format!("{:012x}", mark(text) & 0xffff_ffff_ffff)
}

/// A thing's values as marks, run together: eight letters for which value, twelve for what it was.
fn marks_of(v: &Value) -> String {
    let mut all = Vec::new();
    leaves(&Vec::new(), v, &mut all);
    all.iter().map(|(w, t)| format!("{}{}", way_mark(w), value_mark(t))).collect()
}

const SHAPE: &str = "shape ";
const RULE: &str = "cabinet rule ";

fn as_it_was(t: &Things) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = t.list.iter().map(|t| (t.path.clone(), marks_of(&Value::Object(t.body.clone())))).collect();
    out.extend(t.shapes.iter().map(|(n, v)| (format!("{SHAPE}{n}"), value_mark(&v.to_string()))));
    out.extend(t.rules.iter().map(|(n, v)| (format!("{RULE}{n}"), value_mark(&v.to_string()))));
    out
}

// ---------------------------------------------------------------- the copy

/// What a copy says of where it came from.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct CopiedFrom {
    /// The job's own id and when it was started, which no save changes.
    pub job: String,
    pub started: String,
    pub title: String,
    /// When the copy was made, and for whom.
    pub made: String,
    #[serde(rename = "for")]
    pub party: String,
    /// Each thing of the job as it then was, as marks: what tells a change made in the copy from one made in the job since.
    #[serde(rename = "asItWas")]
    pub as_it_was: BTreeMap<String, String>,
    /// The builder's price as it was sent (contract 533E). None on a copy sent without it, and on one made before.
    #[serde(rename = "priceSent", default, skip_serializing_if = "Option::is_none")]
    pub price: Option<crate::owner::PriceSent>,
}

fn title_of(job: &Job) -> String {
    job.world.get::<JobInfo>(job.root()).map(|i| i.title.clone()).unwrap_or_default()
}

/// A party's name as a copy has it; refused where there is none.
fn the_party(party: &str) -> Result<String, String> {
    let party = party.split_whitespace().collect::<Vec<_>>().join(" ");
    if party.is_empty() {
        return Err("say who the copy is for, like --for \"Reyes Plumbing\"".into());
    }
    Ok(party)
}

/// Where a copy of a job came from, and what each thing in the copy was as it went.
fn where_from(job: &Job, party: String, copy: &mut Job) -> Result<CopiedFrom, String> {
    Ok(CopiedFrom { job: job.header.id.clone(), started: job.header.timestamp.clone(), title: title_of(job), made: now(), party, as_it_was: as_it_was(&things_of(copy)?), price: None })
}

/// The text of a copy with everything in it, every price and every bid, as each copy was before call 499: what an old copy
/// is. A copy to send is `copy_sent`'s. The job is not changed.
pub fn copy_for(job: &mut Job, party: &str) -> Result<String, String> {
    let party = the_party(party)?;
    let as_it_was = as_it_was(&things_of(job)?);
    let from = CopiedFrom { job: job.header.id.clone(), started: job.header.timestamp.clone(), title: title_of(job), made: now(), party, as_it_was, price: None };
    let was = job.header.extra.insert(COPIED_FROM.into(), serde_json::to_value(from).map_err(|e| e.to_string())?);
    let text = file::save(job);
    match was {
        Some(w) => job.header.extra.insert(COPIED_FROM.into(), w),
        None => job.header.extra.remove(COPIED_FROM),
    };
    Ok(text)
}

/// Where a job was copied from, if it is a copy.
pub fn copied_from(job: &Job) -> Result<Option<CopiedFrom>, String> {
    match job.header.extra.get(COPIED_FROM) {
        None => Ok(None),
        Some(v) => serde_json::from_value(v.clone()).map(Some).map_err(|_| "it says it is a copy, but not of which job in a way this version of the program reads".to_string()),
    }
}

/// The price a copy was sent with, where it was sent with one: what this job's price is, whatever its own lines come to.
pub fn price_sent(job: &Job) -> Option<crate::owner::PriceSent> {
    serde_json::from_value(job.header.extra.get(COPIED_FROM)?.get("priceSent")?.clone()).ok()
}

/// How many things a copy has added, taken out or changed since it was sent: the things that are bought, or where none of them
/// changed, what they go by.
pub fn changed_since_sent(job: &mut Job) -> Result<usize, String> {
    let Some(from) = copied_from(job)? else { return Ok(0) };
    let now = things_of(job)?;
    // The job itself has one mark more, which says what the copy was sent with.
    let as_sent = |t: &Thing| from.as_it_was.get(&t.path).is_some_and(|was| {
        let is = marks_of(&Value::Object(t.body.clone()));
        *was == is || t.kind == Kind::Job && was.starts_with(&is) && was.len() == is.len() + 20
    });
    let changed: Vec<Kind> = now.list.iter().filter(|t| !as_sent(t)).map(|t| t.kind).collect();
    let gone = from.as_it_was.keys().filter(|p| !p.starts_with(SHAPE) && !p.starts_with(RULE) && now.get(p).is_none()).count();
    let bought = changed.iter().filter(|k| said::is_bought(**k)).count() + gone;
    Ok(if bought > 0 { bought } else { changed.len() })
}

// ---------------------------------------------------------------- what differs

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Added,
    Removed,
    Changed,
    BothChanged,
    /// A price of the party's own, on what the builder's was kept back from (contract 499Y).
    Priced,
}

impl Word {
    pub fn said(self) -> &'static str {
        match self {
            Word::Added => "added",
            Word::Removed => "removed",
            Word::Changed => "changed",
            Word::BothChanged => "both changed",
            Word::Priced => "priced",
        }
    }
}

#[derive(Clone, Debug)]
enum Do {
    Add(String),
    Remove(String),
    /// A value of a thing of the job's, and what the copy has there.
    Set(String, Way, Option<Value>),
    /// The values of one cost line that the copy changed, or the whole line put on or taken off: all of them or none.
    Line(String, Vec<(Way, Option<Value>)>),
    /// A thing the job took out since and the copy changed: put back as the copy has it, where a person says so.
    Back(String),
    Shape(String, Option<Value>),
    Rule(String, Option<Value>),
    /// A party's price for a material: its quote on the price list, as `set ... price --supplier` puts one.
    Quote(String, Value),
    /// The thing it was on is not in the job.
    Gone,
}

impl Do {
    /// The values it sets, each with the thing and which value.
    fn sets(&self) -> Vec<(&String, &Way, &Option<Value>)> {
        match self {
            Do::Set(path, way, v) => vec![(path, way, v)],
            Do::Line(path, all) => all.iter().map(|(way, v)| (path, way, v)).collect(),
            _ => Vec::new(),
        }
    }
}

/// One thing the copy has that the job has not, or one cost line.
#[derive(Clone, Debug)]
pub struct Change {
    pub word: Word,
    pub name: String,
    /// The level it is on, where another thing of its name is on another.
    pub level: Option<String>,
    /// The cost line it is about, where it is about one: a line added, removed or changed is said as a line.
    pub line: Option<String>,
    /// The thing's path: the job's where it is in the job, else the copy's. Empty for a shape or a cabinet rule.
    pub path: String,
    pub kind: Option<Kind>,
    pub division: Option<Division>,
    /// Which value, in the words the screen gives it. Empty where the whole thing is added or removed.
    pub what: String,
    /// What the job has and what the copy has, each with where it came from.
    pub job_has: String,
    pub copy_has: String,
    pub job_source: String,
    pub copy_source: String,
    /// The other values that part, where more than one does: said under the first.
    pub also: Vec<Differs>,
    /// What a thing or a line added or removed is: its size, where it is, how much of it and what it comes to.
    pub is: String,
    pub notes: Vec<String>,
    /// The job cost, and the price, with this one change taken; with the copy's side of it, where both changed it. None
    /// where it cannot be (`cannot` says why).
    pub job_cost: Option<Money>,
    pub price: Option<f64>,
    pub cannot: Option<String>,
    /// The party's price would stand in place of one of the job's own: left until the builder says so.
    pub over: bool,
    how: Do,
}

/// The job cost as the estimate has it, and how many lines it leaves out.
pub type Money = (Option<f64>, usize);

/// What a copy that came back has that the job has not.
#[derive(Clone, Debug)]
pub struct Comparison {
    /// None: a job saved without `copy_for`, compared by name and kind.
    pub from: Option<CopiedFrom>,
    pub title: String,
    /// The party's own work first, then division by division.
    pub changes: Vec<Change>,
    /// The things in both that the copy changes nothing of.
    pub unchanged: usize,
    pub job_cost: Money,
    pub price: Option<f64>,
    /// The two with every change taken that can be.
    pub job_cost_all: Money,
    pub price_all: Option<f64>,
    /// How many things would come with nothing priced on them: the two figures above say nothing of them.
    pub added_no_price: usize,
    /// What would be in the price at the price of what it replaced, by name (contract 538I point 1).
    pub at_old_price: Vec<String>,
    /// The clashes that go and come with every change taken that can be; why, where the list could not be worked.
    pub clashes: Result<ClashMove, String>,
    pub notes: Vec<String>,
}

/// "$2,421.00", and what it leaves out.
fn money_said(m: Money) -> String {
    match m {
        (None, _) => "no figure".into(),
        (Some(x), 0) => view::money(x),
        (Some(x), n) => format!("{} ({} left out of it)", view::money(x), view::so_many(n, "line")),
    }
}

/// Every path named in a text put through `to`: `wall-0004` alone, in a list, or in a source.
fn paths_in(text: &str, to: &mut dyn FnMut(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let n = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
        if n == 0 {
            let c = rest.chars().next().map(char::len_utf8).unwrap_or(1);
            out.push_str(&rest[..c]);
            rest = &rest[c..];
            continue;
        }
        let token = &rest[..n];
        let is_path = token.rsplit_once('-').is_some_and(|(stem, no)| !stem.is_empty() && no.len() >= 4 && no.bytes().all(|b| b.is_ascii_digit()));
        out.push_str(&is_path.then(|| to(token)).flatten().unwrap_or_else(|| token.to_string()));
        rest = &rest[n..];
    }
    out
}

fn each_text(v: &Value, to: &mut dyn FnMut(&str) -> Option<String>) -> Value {
    match v {
        Value::String(s) => Value::String(paths_in(s, to)),
        Value::Array(a) => Value::Array(a.iter().map(|x| each_text(x, to)).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), each_text(x, to))).collect()),
        other => other.clone(),
    }
}

/// Two values that say the same, whoever says it.
fn agree(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| (k == "source" && y.contains_key(k)) || y.get(k).is_some_and(|w| agree(v, w))),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(v, w)| agree(v, w)),
        _ => a == b,
    }
}

/// Every source in a value.
fn sources(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            if is_val(v) {
                out.extend(v["source"].as_str().map(str::to_string));
            } else {
                m.values().for_each(|x| sources(x, out));
            }
        }
        Value::Array(a) => a.iter().for_each(|x| sources(x, out)),
        _ => {}
    }
}

fn taken_by(party: &str) -> String {
    format!(", taken from the copy ({party})")
}

/// Where a value taken from the copy came from: what the copy says, and whose copy. Four sources are read by the
/// program to have one thing follow another (a type's or a kind's assembly, a level that stands on the one below, a wall
/// found on a sheet) and are left as they are: said otherwise, the thing would stop following.
fn stamped(v: &Value, party: &str) -> Value {
    match v {
        Value::Object(m) => {
            let mut m: Map<String, Value> = m.iter().map(|(k, x)| (k.clone(), stamped(x, party))).collect();
            if is_val(v) {
                let s = v["source"].as_str().unwrap_or("");
                let read = s.is_empty() || s.contains(": priced as ") || s.starts_with("found on sheet ") || s.contains("'s floor and its level height") || v["value"].is_null();
                if !read {
                    m.insert("source".into(), json!(if s.ends_with(&taken_by(party)) { s.to_string() } else { format!("{s}{}", taken_by(party)) }));
                }
            }
            Value::Object(m)
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| stamped(x, party)).collect()),
        other => other.clone(),
    }
}

/// The marks a copy carries, by thing: which value, and what it was.
struct Base(HashMap<String, HashMap<String, String>>);

impl Base {
    fn read(from: &CopiedFrom) -> Result<Base, String> {
        let mut out = HashMap::new();
        for (path, run) in &from.as_it_was {
            if path.starts_with(SHAPE) || path.starts_with(RULE) {
                out.insert(path.clone(), HashMap::from([(String::new(), run.clone())]));
                continue;
            }
            if !run.is_ascii() || run.len() % 20 != 0 {
                return Err("what it says of the job it was made from does not read".into());
            }
            out.insert(path.clone(), (0..run.len() / 20).map(|i| (run[i * 20..i * 20 + 8].to_string(), run[i * 20 + 8..i * 20 + 20].to_string())).collect());
        }
        Ok(Base(out))
    }
    fn had(&self, path: &str) -> bool {
        self.0.contains_key(path)
    }
    /// Whether there was a value at this one place.
    fn held(&self, path: &str, way: &Way) -> bool {
        self.0.get(path).is_some_and(|m| m.contains_key(&way_mark(way)))
    }
    /// Whether what is at `way` now is not what was there: `v` is what one side has, `other` what the other side has where this side has nothing.
    fn differs(&self, path: &str, way: &Way, v: Option<&Value>, other: Option<&Value>) -> bool {
        let Some(was) = self.0.get(path) else { return true };
        let mut all = Vec::new();
        match (v, other) {
            (Some(v), _) => {
                leaves(way, v, &mut all);
                all.iter().any(|(w, t)| was.get(&way_mark(w)) != Some(&value_mark(t)))
            }
            // Nothing there now: it was taken out if there was something.
            (None, Some(o)) => {
                leaves(way, o, &mut all);
                all.iter().any(|(w, _)| was.contains_key(&way_mark(w)))
            }
            (None, None) => false,
        }
    }
}

/// Where two bodies part, value by value.
fn parted<'a>(way: &Way, a: Option<&'a Value>, b: Option<&'a Value>, out: &mut Vec<(Way, Option<&'a Value>, Option<&'a Value>)>) {
    if a == b {
        return;
    }
    let bare = |v: Option<&Value>| v.is_none_or(|v| v.as_array().is_some_and(Vec::is_empty) || v.as_object().is_some_and(Map::is_empty));
    let (pa, pb) = (a.and_then(parts), b.and_then(parts));
    let line = way.len() == 3 && way[0] == K_COST;
    // Cost lines are listed line by line even on a thing that had none.
    let down = match (&pa, &pb) {
        // How a line is priced, and a formula and the entries it names, go together: half of one is no line.
        (Some(_), Some(_)) if line => {
            let (a, b) = (a.unwrap_or(&Value::Null), b.unwrap_or(&Value::Null));
            let named = |v: &Value| v["inputs"].as_object().map(|m| m.keys().cloned().collect::<Vec<_>>()).unwrap_or_default();
            a["made_of"] == b["made_of"] && a["of_material"] == b["of_material"] && a["order"]["unit"] == b["order"]["unit"] && (a["quantity"] == b["quantity"] || named(a) == named(b))
        }
        // A mounting height is one row of the builder's table, and is taken as one.
        _ if way.len() == 2 && way[0] == K_MOUNTING => false,
        (Some(_), None) | (None, Some(_)) if way.len() == 1 && way[0] == K_MOUNTING => true,
        (Some(_), Some(_)) => true,
        (Some(_), None) => bare(b) && way.first().is_some_and(|w| w == K_COST) && way.len() < 3,
        (None, Some(_)) => bare(a) && way.first().is_some_and(|w| w == K_COST) && way.len() < 3,
        (None, None) => false,
    };
    if !down {
        out.push((way.clone(), a, b));
        return;
    }
    let (pa, pb) = (pa.unwrap_or_default(), pb.unwrap_or_default());
    let mut keys: Vec<&String> = pa.iter().map(|(k, _)| k).collect();
    keys.extend(pb.iter().map(|(k, _)| k).filter(|k| !pa.iter().any(|(q, _)| &q == k)));
    let at = |p: &[(String, &'a Value)], k: &str| p.iter().find(|(q, _)| q == k).map(|(_, v)| *v);
    for k in keys {
        let mut w = way.clone();
        w.push(k.clone());
        let (x, y) = (at(&pa, k), at(&pb, k));
        // A thing with no cost line has no cost code to be blank.
        if way.len() == 1 && way[0] == K_COST && k == "code" && (x.is_none() || y.is_none()) && [x, y].into_iter().flatten().all(|v| v["value"].is_null()) {
            continue;
        }
        parted(&w, x, y, out);
    }
}

/// A job and a copy of it, and which thing of one is which of the other.
struct Pair {
    job: Things,
    /// The job as this copy was given it: without what was kept back. The job itself for a copy with everything in it.
    given: Option<Things>,
    sent: Option<Sent>,
    copy: Things,
    /// The copy's things that are in the job, by the copy's path.
    same: HashMap<String, String>,
    party: String,
    copy_text: String,
}

impl Pair {
    /// A thing of the job as the copy was given it, to tell what the job changed since.
    fn as_given<'a>(&'a self, j: &'a Thing) -> &'a Thing {
        self.given.as_ref().and_then(|g| g.get(&j.path)).unwrap_or(j)
    }
}

/// Which division's work a thing is: its first cost line's, its item's, or what a run or a system is.
fn division_of(things: &Things, t: &Thing) -> Option<Division> {
    let number = |v: &Value| v.as_u64().and_then(|n| Division::of_number(n as u8));
    let b = &t.body;
    let get = |k: &str| b.get(k).unwrap_or(&Value::Null);
    let of_system = |v: &Value| match v["discipline"].as_str() {
        Some("Electrical") => Some(Division::Electrical),
        Some("Mechanical" | "Plumbing") => Some(Division::Mechanical),
        _ => None,
    };
    get(K_COST)["lines"].as_array().into_iter().flatten().find_map(|l| number(&l["division"]))
        .or_else(|| number(&get(K_ITEM)["division"]))
        .or_else(|| get(K_PLACED)["item"].as_str().and_then(|i| things.get(i)).and_then(|i| number(&i.body.get(K_ITEM)?["division"])))
        .or_else(|| of_system(get(K_SYSTEM)))
        .or_else(|| get(K_IN_SYSTEM)["value"].as_str().and_then(|s| things.get(s)).and_then(|s| of_system(s.body.get(K_SYSTEM)?)))
        .or(match t.kind {
            Kind::Duct | Kind::Pipe => Some(Division::Mechanical),
            Kind::Conduit | Kind::Cable => Some(Division::Electrical),
            _ => None,
        })
}

/// A value in words, where the screen has none for it.
fn value_said(v: Option<&Value>) -> String {
    let Some(v) = v else { return "nothing".into() };
    if is_val(v) {
        let unit = v["unit"].as_str().unwrap_or("").to_string();
        if let Ok(len) = serde_json::from_value::<Val<Len>>(v.clone()) {
            return len.value.as_ref().map(|l| units::show_length(l, &unit)).unwrap_or_else(|| "unknown".into());
        }
        let x = value_said(Some(&v["value"]));
        return if unit.is_empty() || v["value"].is_null() { x } else { format!("{x} {unit}") };
    }
    match v {
        Value::Null => "unknown".into(),
        Value::Bool(b) => if *b { "yes" } else { "no" }.into(),
        Value::Number(n) => view::num(n.as_f64().unwrap_or(0.0)),
        Value::String(s) => s.replace(NEW, ""),
        Value::Array(a) if a.len() == 2 && a.iter().all(Value::is_array) => a.iter().map(|p| value_said(Some(p))).collect::<Vec<_>>().join(" to "),
        Value::Array(a) if !a.is_empty() && a.iter().all(Value::is_number) => format!("({})", a.iter().map(|x| value_said(Some(x))).collect::<Vec<_>>().join(", ")),
        Value::Array(a) => format!("{} of them", a.len()),
        Value::Object(m) if m.contains_key("quantity") => {
            let at = value_said(m.get("unit_cost"));
            format!("{}{}", value_said(m.get("quantity")), if m.contains_key("unit_cost") { format!(" at {}", at.replace(" $/", "/")) } else { String::new() })
        }
        // A thing of several values: each by its name.
        Value::Object(m) => m.iter().map(|(k, v)| format!("{} {}", k.replace('_', " "), value_said(Some(v)))).collect::<Vec<_>>().join(", "),
    }
}

/// Which value, where the screen has no word for it.
fn way_said(way: &Way) -> String {
    match way.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [NAME] => "name".into(),
        [IN] => "what it is in".into(),
        [k, "lines", line] if *k == K_COST => format!("cost line {}", line.trim_matches(['[', ']'])),
        [k, "lines", line, rest @ ..] if *k == K_COST => format!("{}: {}", rest.join(" ").replace('_', " "), line.trim_matches(['[', ']'])),
        all => {
            let words = |s: &str| s.trim_start_matches("pl::").trim_matches(['[', ']']).replace('_', " ");
            if all.len() > 1 { all[1..].iter().map(|s| words(s)).collect::<Vec<_>>().join(", ") } else { all.first().map(|s| words(s)).unwrap_or_default() }
        }
    }
}

fn source_of(v: Option<&Value>) -> String {
    let mut all = Vec::new();
    if let Some(v) = v {
        sources(v, &mut all);
    }
    all.into_iter().find(|s| !s.is_empty()).unwrap_or_default()
}

/// Where a whole thing came from: what says where it is, or failing that the first thing said of it.
fn thing_source(b: &Map<String, Value>) -> String {
    for (k, v) in [(K_PLACED, "at"), (K_WALL, "line"), (K_SEGMENT, "line"), (K_OPENING, "offset"), (K_ROOM, "point")] {
        if let Some(s) = b.get(k).and_then(|c| c[v]["source"].as_str()) {
            return s.to_string();
        }
    }
    b.iter().filter(|(k, _)| *k != K_COST).map(|(_, v)| source_of(Some(v))).find(|s| !s.is_empty()).unwrap_or_default()
}

/// A name and the name the job gave a second thing of it: "Lavatory", "Lavatory 2".
fn numbered_from(name: &str, base: &str) -> bool {
    name.strip_prefix(base).and_then(|r| r.strip_prefix(' ')).is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Read the two, refuse a file that is no copy of this job, and say which thing is which.
fn pair(job: &mut Job, copy: &mut Job) -> Result<(Pair, Option<(CopiedFrom, Base)>), String> {
    let title = title_of(copy);
    let from = copied_from(copy).map_err(|why| format!("{title:?}: {why}"))?;
    let (id, started) = from.as_ref().map(|f| (f.job.clone(), f.started.clone())).unwrap_or((copy.header.id.clone(), copy.header.timestamp.clone()));
    if (id, started) != (job.header.id.clone(), job.header.timestamp.clone()) {
        let of = match &from {
            Some(f) => format!("it was made from {:?}", f.title),
            None => format!("it is {title:?}"),
        };
        return Err(format!("that is not a copy of this job: {of}, and this is {:?}", title_of(job)));
    }
    let base = from.map(|f| Base::read(&f).map(|b| (f, b))).transpose().map_err(|why| format!("{title:?}: {why}"))?;
    let (jt, ct) = (things_of(job)?, things_of(copy)?);
    let mut same: HashMap<String, String> = HashMap::new();
    let mut used: HashSet<String> = HashSet::new();
    if let Some((from, base)) = &base {
        for c in &ct.list {
            if base.had(&c.path) && jt.get(&c.path).is_some_and(|j| j.kind == c.kind) {
                same.insert(c.path.clone(), c.path.clone());
                used.insert(c.path.clone());
            }
        }
        // What was added in the copy: brought in before, or put back under the name of a thing it took out, or new.
        let stamp = taken_by(&from.party);
        for c in ct.list.iter().filter(|c| !base.had(&c.path) || jt.get(&c.path).is_none()) {
            let parent = c.parent.as_ref().and_then(|p| same.get(p));
            let like = |j: &&Thing| j.kind == c.kind && j.parent.as_ref() == parent && !used.contains(&j.path) && (j.name == c.name || numbered_from(&j.name, &c.name));
            let brought = |j: &&Thing| {
                let mut s = Vec::new();
                sources(&Value::Object(j.body.clone()), &mut s);
                // One the job took out since is the same thing only where it was put back from this copy.
                s.iter().any(|s| s.contains(&stamp)) || !base.had(&c.path) && {
                    // Nothing in it to say so: the same in everything but its name.
                    let bare = |b: &Map<String, Value>| Value::Object(b.iter().filter(|(k, _)| *k != NAME).map(|(k, v)| (k.clone(), v.clone())).collect());
                    let theirs = each_text(&bare(&c.body), &mut |p| ct.get(p).map(|_| same.get(p).cloned().unwrap_or_else(|| format!("{NEW}{p}"))));
                    agree(&bare(&j.body), &theirs)
                }
            };
            let found = jt.list.iter().filter(|j| !base.had(&j.path)).filter(like).find(brought).or_else(|| jt.list.iter().filter(|j| !base.had(&c.path) && base.had(&j.path) && ct.get(&j.path).is_none() && j.name == c.name).find(like));
            if let Some(j) = found {
                same.insert(c.path.clone(), j.path.clone());
                used.insert(j.path.clone());
            }
        }
    } else {
        // By name and kind, from the job down: no two things in one place go by one name.
        let chains = |t: &Things| -> HashMap<String, String> {
            t.list.iter().map(|x| {
                let (mut chain, mut at) = (String::new(), Some(x));
                while let Some(a) = at {
                    chain = format!("{}\u{1f}{}\u{1e}{chain}", a.kind.said(), if a.parent.is_some() { a.name.as_str() } else { "" });
                    at = a.parent.as_ref().and_then(|p| t.get(p));
                }
                (chain, x.path.clone())
            }).collect()
        };
        let here = chains(&jt);
        for (chain, path) in chains(&ct) {
            if let Some(j) = here.get(&chain) {
                same.insert(path, j.clone());
            }
        }
    }
    let party = base.as_ref().map(|(f, _)| f.party.clone()).unwrap_or_else(|| "saved without saying whose".into());
    let root = top_of(&jt).unwrap_or_default();
    let sent = base.as_ref().and_then(|(_, b)| b.sent(&root));
    let given = sent.map(|s| Kept::from(&jt, &party, s).things(&jt));
    Ok((Pair { job: jt, given, sent, copy: ct, same, party, copy_text: file::save(copy) }, base))
}

/// The copy's body in the job's paths; a thing only the copy has keeps its own, marked as new.
fn in_the_jobs_paths(p: &Pair, c: &Thing) -> Map<String, Value> {
    match each_text(&Value::Object(c.body.clone()), &mut |path| p.copy.get(path).map(|_| p.same.get(path).cloned().unwrap_or_else(|| format!("{NEW}{path}")))) {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

fn blank(word: Word, t: &Thing, division: Option<Division>, how: Do) -> Change {
    let name = if t.kind == Kind::Job { THE_JOB.to_string() } else { t.name.clone() };
    Change { word, name, level: None, line: None, path: t.path.clone(), kind: Some(t.kind), division, what: String::new(), job_has: String::new(), copy_has: String::new(), job_source: String::new(), copy_source: String::new(), also: Vec::new(), is: String::new(), notes: Vec::new(), job_cost: None, price: None, cannot: None, over: false, how }
}

/// What the job itself is called in a row: its overhead, its profit and its tables are the job's.
const THE_JOB: &str = "the job";

/// What one side changed of a thing since the copy was made, each value as it is now: "its line on the plan is (2, 3) to (12, 3) ft".
fn thing_since(base: Option<&Base>, t: &Thing) -> String {
    let mut ways = Vec::new();
    leaves(&Way::new(), &Value::Object(t.body.clone()), &mut ways);
    let was = base.and_then(|b| b.0.get(&t.path));
    // The day a value was measured comes with the value, and is no change of its own.
    let moved = ways.iter().filter(|(w, t)| w[0] != K_MEASURED_ON && was.and_then(|b| b.get(&way_mark(w))) != Some(&value_mark(t)));
    let mut out: Vec<String> = Vec::new();
    for (w, _) in moved {
        let said = if w[0] == IN || w.last().is_some_and(|k| k == "type") { format!("its {} changed", way_said(w)) } else { format!("its {} is {}", way_said(w), value_said(at_way(&t.body, w))) };
        if !out.contains(&said) {
            out.push(said);
        }
    }
    if out.is_empty() { "changed".into() } else { out.join(", ") }
}

/// The cost line of a thing that a way is about, by its key ("[Lap siding]"); None for any other value.
fn line_of(way: &Way) -> Option<&String> {
    if way.len() >= 3 && way[0] == K_COST && way[1] == "lines" { way.get(2) } else { None }
}

/// The rows of one cost line that parted: one for what the copy alone changed, whatever there is of it, and one for each value
/// that both changed. `subs`: where the two part and who changed it.
fn line_rows(p: &Pair, base: Option<&Base>, j: &Thing, c: &Thing, theirs: &Map<String, Value>, key: &str, subs: &[(Way, Word)], division: Option<Division>) -> Vec<Change> {
    let at: Way = vec![K_COST.into(), "lines".into(), key.into()];
    let (mine, copys, own) = (at_way(&j.body, &at), at_way(theirs, &at), at_way(&c.body, &at));
    let given = at_way(&p.as_given(j).body, &at).or(mine);
    let (name, nth) = line_named(key);
    let called = if nth == 0 { name.to_string() } else { format!("{name}, line {} of that name", nth + 1) };
    let row = |word: Word, ways: Vec<Way>| {
        let how = Do::Line(j.path.clone(), ways.into_iter().map(|w| (w.clone(), at_way(&c.body, &w).cloned())).collect());
        Change { line: Some(called.clone()), ..blank(word, j, division, how) }
    };
    let filled = |mut ch: Change, all: Vec<Differs>| {
        let mut all = all.into_iter();
        if let Some(d) = all.next() {
            (ch.what, ch.job_has, ch.copy_has, ch.job_source, ch.copy_source) = (d.what, d.job_has, d.copy_has, d.job_source, d.copy_source);
        }
        ch.also = all.collect();
        ch
    };
    let Some((mine, copys)) = mine.zip(copys) else {
        // On one side alone: put on, taken off, or taken off by one and changed by the other.
        let both = subs.iter().any(|(_, w)| *w == Word::BothChanged);
        let mut ch = row(if both { Word::BothChanged } else if mine.is_some() { Word::Removed } else { Word::Added }, vec![at.clone()]);
        match (both, mine, own) {
            (true, Some(mine), _) => {
                let (said, source) = line_since(base, &j.path, &at, given.unwrap_or(mine));
                (ch.job_has, ch.copy_has, ch.job_source) = (format!("in the job {said}"), "taken off".into(), source);
            }
            (true, None, Some(own)) => {
                let (said, source) = line_since(base, &c.path, &at, own);
                (ch.job_has, ch.copy_has, ch.copy_source) = ("taken off in the job".into(), said, source);
            }
            (false, None, Some(own)) => {
                let mut all = Vec::new();
                sources(own, &mut all);
                // Where its quantity came from, where that was typed; else the first thing said of it.
                ch.copy_source = own["inputs"]["measured"]["source"].as_str().map(str::to_string).or_else(|| all.into_iter().find(|s| !s.is_empty() && s != "no price entered")).unwrap_or_default();
            }
            _ => {}
        }
        return vec![ch];
    };
    let mut out = Vec::new();
    let rest = |way: &Way| -> Way { way[3..].to_vec() };
    let theirs_alone: Vec<Way> = subs.iter().filter(|(_, w)| *w == Word::Changed).map(|(w, _)| w.clone()).collect();
    if !theirs_alone.is_empty() {
        let only: Vec<Way> = if theirs_alone.iter().any(|w| w.len() == 3) { Vec::new() } else { theirs_alone.iter().map(rest).collect() };
        out.push(filled(row(Word::Changed, theirs_alone), line_differs(mine, copys, &only)));
    }
    for (way, _) in subs.iter().filter(|(_, w)| *w == Word::BothChanged) {
        let ch = row(Word::BothChanged, vec![way.clone()]);
        // The whole of a line, how it is priced changed by one side: what each side did of it.
        if way.len() == 3 {
            let ((ours, source), (said, copys)) = (line_since(base, &j.path, &at, given.unwrap_or(mine)), line_since(base, &c.path, &at, own.unwrap_or(copys)));
            out.push(Change { job_has: format!("in the job {ours}"), copy_has: said, job_source: source, copy_source: copys, ..ch });
        } else {
            out.push(filled(ch, line_differs(mine, copys, &[rest(way)])));
        }
    }
    // The party's own price, on a line the builder's was kept back from: a row of its own, over the job's where the job has one.
    for (way, _) in subs.iter().filter(|(_, w)| *w == Word::Priced) {
        let only = if way.len() == 3 { Vec::new() } else { vec![rest(way)] };
        let mut ch = filled(row(Word::Priced, vec![way.clone()]), line_differs(mine, copys, &only));
        if let Some(figure) = figure_on_line(&p.job, j, mine) {
            ch.over = true;
            // A crew's rate is not on the line, and is what the price would stand in place of.
            if ch.what == "unit cost" && mine["unit_cost"]["value"].is_null() {
                (ch.job_has, ch.job_source) = (figure, String::new());
            }
        }
        out.push(ch);
    }
    out
}

/// What differs, with nothing priced yet, and how many things the copy changes nothing of.
fn differences(p: &Pair, base: Option<&Base>) -> (Vec<Change>, usize) {
    let mut out: Vec<Change> = Vec::new();
    let mut unchanged = 0;
    let stamp = taken_by(&p.party);
    let whole = |t: &Thing| Value::Object(t.body.clone());
    let nothing = Way::new();
    for c in &p.copy.list {
        let division = division_of(&p.copy, c);
        let Some(j) = p.same.get(&c.path).and_then(|j| p.job.get(j)) else {
            // A roof's planes and lines come with the footprint they are solved from.
            let solved = c.body.get(K_SOLVED).and_then(Value::as_str);
            if base.is_some_and(|b| b.had(&c.path)) {
                // The job took it out since. If the copy left it as it was there is nothing to say.
                if solved.is_none() && base.is_some_and(|b| b.differs(&c.path, &nothing, Some(&whole(c)), None)) {
                    let mut ch = blank(Word::BothChanged, c, division, Do::Back(c.path.clone()));
                    ch.job_has = "not in the job now".into();
                    ch.copy_has = thing_since(base, c);
                    ch.copy_source = thing_source(&c.body);
                    out.push(ch);
                }
                continue;
            }
            if let Some(roof) = solved {
                // A plane the copy's footprint makes and the job's does not: it comes when the footprint does, but not what was priced on it.
                if let (Some(of), true) = (p.same.get(roof), c.body.contains_key(K_COST) || c.body.contains_key(K_CONDITION)) {
                    let name = p.job.get(of).map(|r| r.name.clone()).unwrap_or_default();
                    let mut ch = blank(Word::Added, c, division, Do::Gone);
                    ch.cannot = Some(format!("it is made by {name}'s footprint: take that, and price it in the job"));
                    out.push(ch);
                }
                continue;
            }
            let mut ch = blank(Word::Added, c, division, Do::Add(c.path.clone()));
            ch.copy_source = thing_source(&c.body);
            out.push(ch);
            continue;
        };
        let given = p.as_given(j);
        // What was kept back and not touched is the job's own, and is not listed.
        let theirs = match (p.sent, in_the_jobs_paths(p, c)) {
            (Some(_), m) => match job_stands(&Value::Object(m), &whole(c), Some(&whole(given)), Some(&whole(j))) { Value::Object(m) => m, _ => Map::new() },
            (None, m) => m,
        };
        let (a, b) = (whole(j), Value::Object(theirs.clone()));
        let mut ways = Vec::new();
        parted(&nothing, Some(&a), Some(&b), &mut ways);
        let mut any = false;
        let mut values: Vec<Change> = Vec::new();
        let mut lines: Vec<(String, Vec<(Way, Word)>)> = Vec::new();
        let unpriced = p.sent.is_some_and(|s| !s.costs());
        if let Some(own) = base.filter(|_| p.sent.is_some()).and_then(|b| own_price(b, c, j, &given.body, &p.party, unpriced)) {
            let said = |v: &Value| value_said(Some(v)).replace(" $/", "/");
            let marked = |v: &Value, other: Option<&Value>| if v["status"] == "Known" && other.is_none_or(|o| o["status"] == "Known") { format!("${}", said(v)) } else { format!("${}, {}", said(v), v["status"].as_str().unwrap_or("")) };
            let mut ch = blank(if own.both { Word::BothChanged } else { Word::Priced }, j, division_of(&p.job, j).or(division), Do::Quote(j.path.clone(), own.price.clone()));
            ch.what = format!("{}'s price", p.party);
            ch.job_has = own.had.as_ref().map(|h| marked(h, Some(&own.price))).unwrap_or_else(|| "none".into());
            ch.copy_has = marked(&own.price, own.had.as_ref());
            (ch.job_source, ch.copy_source) = (source_of(own.had.as_ref()), source_of(Some(&own.price)));
            values.push(ch);
            any = true;
        }
        for (way, here, there) in ways {
            let first = way.first().map(String::as_str).unwrap_or("");
            // What is set down from an item is as big as its item: the item's own size is what is listed.
            let follows = p.same.iter().find(|(_, v)| Some(v.as_str()) == j.body.get(K_PLACED).and_then(|x| x["item"].as_str())).is_some_and(|(ci, ji)| {
                let (Some(ci), Some(ji)) = (p.copy.get(ci), p.job.get(ji)) else { return false };
                let (ci, ji) = (in_the_jobs_paths(p, ci), &ji.body);
                match way.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
                    [k, "size"] if *k == K_PLACED => ci.get(K_ITEM) != ji.get(K_ITEM) || ci.get(NAME) != ji.get(NAME),
                    [k] if *k == K_CONNECTORS => ci.get(K_ITEM_CONNECTIONS) != ji.get(K_ITEM_CONNECTIONS) || ci.get(K_ITEM) != ji.get(K_ITEM),
                    _ => false,
                }
            });
            // The day a value was measured is the value's own and comes with it (`days_come`): it is no change of its own.
            if follows || first == K_SOLVED || first == K_MEASURED_ON || p.sent.is_some() && is_own_price(&way, &c.body, &p.party, unpriced) {
                continue;
            }
            let mut word = Word::Changed;
            if let Some(base) = base {
                // Each side against what it was, in the numbers it was written in: the copy's own paths, not the job's.
                let own = at_way(&c.body, &way);
                if !base.differs(&c.path, &way, own, here) {
                    continue; // the job's own change
                }
                let was_given = at_way(&given.body, &way);
                // A price of its own where the builder's was kept back; and one of a third party's the job has and did not send.
                let priced = own.filter(|_| p.sent.is_some()).is_some_and(|v| match line_of(&way).filter(|_| way.len() == 3) {
                    None if v["value"].is_null() => false,
                    // Kept back; or never entered in the job, and the party's the first.
                    None => base.kept_back(&c.path, &way, v) || is_rate(&way) && was_given.is_some_and(is_kept) || unpriced && v["unit"].as_str().is_some_and(|u| u.starts_with('$')) && here.is_some_and(|h| h["value"].is_null()),
                    Some(_) => v["unit_cost"]["value"].is_number() && here.is_some_and(|h| h["unit_cost"]["value"] != v["unit_cost"]["value"]) && !base.differs(&j.path, &way, was_given, own) && here.is_some_and(|h| figure_on_line(&p.job, j, h).is_some()),
                });
                if priced {
                    if here.zip(there).is_some_and(|(x, y)| agree(x, y)) {
                        continue; // taken before
                    }
                    word = Word::Priced;
                } else if here.is_some() && was_given.is_none() && p.sent.is_some() {
                    word = Word::BothChanged;
                } else if base.differs(&j.path, &way, was_given, own) {
                    if here.zip(there).is_some_and(|(x, y)| agree(x, y)) || (first == NAME && numbered_from(&j.name, &c.name)) {
                        continue; // both say the same
                    }
                    // Not a change of the job's if what it has is what this copy brought before.
                    let mut s = Vec::new();
                    here.inspect(|v| sources(v, &mut s));
                    if s.is_empty() || !s.iter().all(|s| s.ends_with(&stamp)) {
                        word = Word::BothChanged;
                    }
                }
            }
            any = true;
            if let Some(key) = line_of(&way) {
                match lines.iter_mut().find(|(k, _)| k == key) {
                    Some((_, subs)) => subs.push((way, word)),
                    None => lines.push((key.clone(), vec![(way, word)])),
                }
                continue;
            }
            let over = word == Word::Priced && here.is_some_and(|v| !v["value"].is_null());
            let mut ch = blank(word, j, division_of(&p.job, j).or(division), Do::Set(j.path.clone(), way.clone(), at_way(&c.body, &way).cloned()));
            ch.over = over;
            ch.what = way_said(&way);
            ch.job_has = value_said(here);
            ch.copy_has = value_said(there);
            if first == IN {
                // By name, as every other thing is said.
                ch.job_has = j.parent.as_ref().and_then(|q| p.job.get(q)).map(|t| t.name.clone()).unwrap_or(ch.job_has);
                ch.copy_has = c.parent.as_ref().and_then(|q| p.copy.get(q)).map(|t| t.name.clone()).unwrap_or(ch.copy_has);
            }
            ch.job_source = source_of(here);
            ch.copy_source = source_of(there);
            values.push(ch);
        }
        // What the copy alone changed of a thing is read together, then what both did, then its lines.
        values.sort_by_key(|c| c.word == Word::BothChanged);
        out.extend(values);
        let of = division_of(&p.job, j).or(division);
        out.extend(lines.iter().flat_map(|(key, subs)| line_rows(p, base, j, c, &theirs, key, subs, of)));
        if !any {
            unchanged += 1;
        }
    }
    let matched: HashSet<&String> = p.same.values().collect();
    for j in p.job.list.iter().filter(|j| !matched.contains(&j.path)) {
        if base.is_some_and(|b| !b.had(&j.path)) || p.copy.get(&j.path).is_some_and(|_| base.is_some()) {
            continue; // the job added it since
        }
        if j.body.get(K_SOLVED).and_then(Value::as_str).is_some_and(|r| p.job.get(r).is_some()) {
            continue; // it goes when its roof's footprint does
        }
        let given = p.as_given(j);
        let since = base.is_some_and(|b| b.differs(&j.path, &nothing, Some(&whole(given)), None));
        let mut ch = blank(if since { Word::BothChanged } else { Word::Removed }, j, division_of(&p.job, j), Do::Remove(j.path.clone()));
        if since {
            ch.job_has = format!("changed in the job since: {}", thing_since(base, given));
            ch.copy_has = "removed".into();
            ch.job_source = thing_source(&j.body);
        }
        if base.is_none() {
            ch.notes.push("the job may have added it since: taken off only when it is named".into());
        }
        out.push(ch);
    }
    let mut kept = |word_for: &str, here: &BTreeMap<String, Value>, there: &BTreeMap<String, Value>, how: &dyn Fn(String, Option<Value>) -> Do| {
        for n in here.keys().chain(there.keys().filter(|n| !here.contains_key(*n))) {
            let (a, b) = (here.get(n), there.get(n));
            if a == b {
                continue;
            }
            let mut word = match (a, b) {
                (None, _) => Word::Added,
                (_, None) => Word::Removed,
                _ => Word::Changed,
            };
            if let Some(base) = base {
                let key = format!("{word_for}{n}");
                let was = base.0.get(&key).and_then(|m| m.get("")).cloned();
                let now = |v: Option<&Value>| v.map(|v| value_mark(&v.to_string()));
                if now(b) == was {
                    continue;
                }
                if now(a) != was {
                    word = Word::BothChanged;
                }
            }
            out.push(Change { word, name: format!("{word_for}{n}"), level: None, line: None, path: String::new(), kind: None, division: None, what: String::new(), job_has: String::new(), copy_has: String::new(), job_source: String::new(), copy_source: String::new(), also: Vec::new(), is: String::new(), notes: Vec::new(), job_cost: None, price: None, cannot: None, over: false, how: how(n.clone(), b.cloned()) });
        }
    };
    kept(SHAPE, &p.job.shapes, &p.copy.shapes, &Do::Shape);
    kept(RULE, &p.job.rules, &p.copy.rules, &Do::Rule);
    (out, unchanged)
}

/// Whether a value is how fast a line's work goes.
fn is_rate(way: &Way) -> bool {
    line_of(way).is_some() && way[3..].iter().map(String::as_str).eq(["order", "factor"])
}

fn at_way<'a>(body: &'a Map<String, Value>, way: &[String]) -> Option<&'a Value> {
    let mut v = body.get(way.first()?)?;
    for k in &way[1..] {
        v = parts(v)?.into_iter().find(|(q, _)| q == k)?.1;
    }
    Some(v)
}

/// What the copy has that the job has not, each with what it moves in the price, and the clashes that go and come with it all.
/// Neither job is changed.
pub fn compare(job: &mut Job, copy: &mut Job) -> Result<Comparison, String> {
    compared(job, copy, true)
}

/// `clashes`: whether the clash list is worked for all of it taken; `take` works it for what it took.
fn compared(job: &mut Job, copy: &mut Job, clashes: bool) -> Result<Comparison, String> {
    let (p, base) = pair(job, copy)?;
    let (mut changes, unchanged) = differences(&p, base.as_ref().map(|(_, b)| b));
    let text = file::save(job);
    let here = Reading::of(job, &p.job);
    let there = Reading::of(copy, &p.copy);
    let before = rows_by_path(job);
    let heights = (crate::tables::mounting_heights_out(job), crate::tables::mounting_heights_out(copy));
    let twice = on_two_levels([&p.job, &p.copy]);
    let plain = base.is_none();
    let nobody = HashSet::new();
    let joined = crate::joints::Joined::of(job);
    for i in 0..changes.len() {
        said_whole(&mut changes[i], &p, &here, &there, &twice);
        if changes[i].cannot.is_some() || matches!(changes[i].how, Do::Gone) {
            continue;
        }
        let mut trial = file::load(&text)?.0;
        let made = make(&mut trial, &p.job, &p, &changes, &[i], &nobody)?;
        if let Do::Set(path, way, v) = &changes[i].how {
            let after = rows_by_path(&mut trial);
            let shown = in_other_words(way, v.as_ref(), &heights).or_else(|| in_the_screens_words(before.get(path), after.get(path)));
            if let Some(shown) = shown {
                shown_in(&mut changes[i], shown, &p.party);
            }
        }
        let ch = &mut changes[i];
        match made.not.into_iter().next() {
            Some((_, why)) => ch.cannot = Some(why),
            None => priced_with(ch, &mut trial, &made.paths, &p),
        }
        ch.notes.extend(made.said);
        // One that waits is in no list of what is taken: what it would leave open is read with it alone.
        if ch.waits() && ch.moves_or_sizes() {
            ch.notes.extend(joined.since(&crate::joints::Joined::of(&mut trial), &ch.path));
        }
    }
    let mut trial = file::load(&text)?.0;
    let all: Vec<usize> = (0..changes.len()).filter(|i| to_take(&changes[*i], plain)).collect();
    let made = make(&mut trial, &p.job, &p, &changes, &all, &nobody)?;
    for i in &made.done {
        let Some(why) = changes[*i].cannot.take() else { continue };
        // It goes with another of the copy's changes: which, so that a person can name the two.
        let mut others: Vec<usize> = made.done.iter().copied().filter(|j| j != i).collect();
        others.sort_by_key(|j| {
            let o = &changes[*j];
            !(why.contains(&o.path) && !o.path.is_empty() || why.contains(&o.name) || o.path == changes[*i].path)
        });
        let mut said = None;
        for j in others.into_iter().take(MOST_TRIED) {
            let mut trial = file::load(&text)?.0;
            let two = make(&mut trial, &p.job, &p, &changes, &[j, *i], &nobody)?;
            if two.done.contains(i) {
                priced_with(&mut changes[*i], &mut trial, &two.paths, &p);
                said = Some(format!("goes only with {}", changes[j].as_needed()));
                break;
            }
        }
        changes[*i].notes.push(said.unwrap_or_else(|| format!("goes only when all are taken; alone it is refused: {why}")));
    }
    let after = Reading::of_money(&mut trial);
    // What the copy's changes together leave off its pipes, or with a fitting made for another size (contract 538F points 5 and 6).
    for (i, said) in joints_since(&joined, &mut trial, &changes, &made.done) {
        changes[i].notes.extend(said);
    }
    let clashes = if !clashes || made.done.is_empty() { Ok(ClashMove::default()) } else { met(job).and_then(|before| Ok(ClashMove::between(&before, &met(&mut trial)?))) };
    // The party's own work first: the trade its name says, or the trade of whoever signed what it changed.
    let own = base.as_ref().and_then(|(f, _)| division_of_words(&f.party)).or_else(|| changes.iter().find_map(|c| signer(&c.copy_source).and_then(|w| division_of_words(&w.trade))));
    changes.sort_by_key(|c| (c.division != own || own.is_none(), c.division.map(|d| d.number()).unwrap_or(99)));
    let mut notes = Vec::new();
    if plain {
        notes.push("it does not say when it was made from this job: compared by name and kind, and what the job changed since cannot be told from what the copy changed".to_string());
    }
    if job.extra != copy.extra || job.imports != copy.imports {
        notes.push("it carries parts of another program's that differ from the job's: they are left".to_string());
    }
    Ok(Comparison { from: base.map(|(f, _)| f), title: title_of(copy), changes, unchanged, job_cost: here.cost, price: here.price, job_cost_all: after.cost, price_all: after.price, added_no_price: after.added_no_price(&p.job), at_old_price: after.at_old_price, clashes, notes })
}

/// What the changes made did to what their things are joined to, each once, under the first of its thing's rows.
fn joints_since(was: &crate::joints::Joined, job: &mut Job, changes: &[Change], done: &[usize]) -> Vec<(usize, Vec<String>)> {
    let mut seen = HashSet::new();
    let mut of: Vec<usize> = done.iter().copied().filter(|i| !changes[*i].waits() && changes[*i].moves_or_sizes()).collect();
    of.sort_unstable();
    of.retain(|i| seen.insert(changes[*i].path.as_str()));
    if of.is_empty() {
        return Vec::new();
    }
    let now = crate::joints::Joined::of(job);
    of.into_iter().map(|i| (i, was.since(&now, &changes[i].path))).filter(|x| !x.1.is_empty()).collect()
}

/// How many of the copy's other changes are tried beside one that does not go alone, the likeliest first.
const MOST_TRIED: usize = 12;

/// What a thing or a line added or removed is, and the level of a thing whose name is on two.
fn said_whole(ch: &mut Change, p: &Pair, here: &Reading, there: &Reading, twice: &HashSet<String>) {
    let side = |copys: bool| if copys { (&p.copy, there) } else { (&p.job, here) };
    let from_copy = matches!(ch.how, Do::Add(_) | Do::Back(_)) || p.job.get(&ch.path).is_none();
    let (things, reading) = side(from_copy);
    let Some(t) = things.get(&ch.path) else { return };
    if twice.contains(&t.name) {
        ch.level = said::level_of(things, t);
    }
    match (&ch.how, ch.word) {
        (Do::Add(path) | Do::Remove(path), Word::Added | Word::Removed) => {
            let (is, lines) = reading.thing(t, path);
            ch.is = is;
            ch.notes.extend(lines);
        }
        (Do::Line(path, all), Word::Removed) => ch.is = all.first().map(|(w, _)| here.line(path, &w[2])).unwrap_or_default(),
        _ => {}
    }
}

/// What the job comes to with a change taken; and an added line as it comes out in the job.
fn priced_with(ch: &mut Change, trial: &mut Job, paths: &HashMap<String, String>, p: &Pair) {
    let now = Reading::of_money(trial);
    // A thing added in a copy with no prices is priced by the job's: its lines are said as they come out here.
    if let (Do::Add(path), Some(_)) = (&ch.how, p.sent) {
        if let Some(t) = p.copy.get(path) {
            ch.notes = now.thing(t, paths.get(path).unwrap_or(path)).1;
        }
    }
    if let (Do::Line(path, all), Word::Added) = (&ch.how, ch.word) {
        ch.is = all.first().map(|(w, _)| now.line(paths.get(path).unwrap_or(path), &w[2])).unwrap_or_default();
    }
    (ch.job_cost, ch.price) = (Some(now.cost), now.price);
}

fn shown_in(ch: &mut Change, shown: Vec<(String, String, String, String, String)>, party: &str) {
    // The copy's source as the copy gives it, without the mark it bears once taken.
    let own = |copys: String, jobs: &str| copys.strip_suffix(&taken_by(party)).filter(|_| copys != jobs).map(str::to_string).unwrap_or(copys);
    let mut all = shown.into_iter().map(|(what, job_has, copy_has, job_source, copy_source)| Differs { what, job_has, copy_has, copy_source: own(copy_source, &job_source), job_source });
    let Some(first) = all.next() else { return };
    (ch.what, ch.job_has, ch.copy_has) = (first.what, first.job_has, first.copy_has);
    // A value's own source stands where the screen says none of it.
    if !first.job_source.is_empty() || !first.copy_source.is_empty() {
        (ch.job_source, ch.copy_source) = (first.job_source, first.copy_source);
    }
    ch.also = all.collect();
}

/// A value the lists of values do not name: which of the two carries a thing's price, and a row of the builder's mounting heights.
fn in_other_words(way: &Way, v: Option<&Value>, heights: &(Vec<Vec<String>>, Vec<Vec<String>>)) -> Option<Vec<(String, String, String, String, String)>> {
    match way.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [K_ALLOWANCE, "carry"] => {
            let (its, lines) = ("its allowance".to_string(), "its lines".to_string());
            let (a, b) = if v.is_some_and(|v| v == "lines") { (its, lines) } else { (lines, its) };
            Some(vec![("in the price at".into(), a, b, String::new(), String::new())])
        }
        [K_MOUNTING, drawn_as] => {
            let row = |rows: &[Vec<String>]| rows.iter().skip(1).find(|r| r[0].eq_ignore_ascii_case(drawn_as)).map(|r| (if r[1].is_empty() { "no height".to_string() } else { r[1].clone() }, r[2].clone(), r[3].clone()));
            let (a, b) = (row(&heights.0), row(&heights.1));
            let one_sure = a.as_ref().map(|r| &r.1) == b.as_ref().map(|r| &r.1);
            let said = |r: &Option<(String, String, String)>| match r {
                None => "none".to_string(),
                Some((h, sure, _)) if one_sure && sure == "Known" => h.clone(),
                Some((h, sure, _)) => format!("{h}, {sure}"),
            };
            let source = |r: &Option<(String, String, String)>| r.as_ref().map(|r| r.2.clone()).unwrap_or_default();
            Some(vec![(format!("{MOUNTING_HEIGHT}{drawn_as}"), said(&a), said(&b), source(&a), source(&b))])
        }
        _ => None,
    }
}

const MOUNTING_HEIGHT: &str = "mounting height, ";

/// Who signed a source last, if somebody did: "laser, Ana Ruiz, plumbing, 2026-12-25".
pub fn signer(source: &str) -> Option<Who> {
    let is_day = |d: &str| d.len() == 10 && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() });
    let parts: Vec<&str> = source.split([',', ';']).map(|p| p.trim().trim_end_matches(')')).collect();
    let day = parts.iter().rposition(|p| is_day(p)).filter(|d| *d >= 2)?;
    Who::new(parts[day - 2].rsplit('(').next().unwrap_or(""), parts[day - 1]).ok()
}

fn to_take(c: &Change, plain: bool) -> bool {
    !c.waits() && !matches!(c.how, Do::Gone) && !(plain && c.word == Word::Removed)
}

fn rows_by_path(job: &mut Job) -> HashMap<String, Vec<view::Row>> {
    view::elements(job).into_iter().map(|e| (e.path, e.rows.into_iter().filter(|r| !r.derived).collect())).collect()
}

/// A change in the words the screen lists the values by: of each value that reads otherwise with the change made, which it is, what
/// the job shows, what the copy does, and where each came from.
fn in_the_screens_words(before: Option<&Vec<view::Row>>, after: Option<&Vec<view::Row>>) -> Option<Vec<(String, String, String, String, String)>> {
    let (before, after) = (before?, after?);
    let find = |rows: &[view::Row], label: &str| rows.iter().find(|r| r.label == label).cloned();
    let mut labels: Vec<&String> = before.iter().map(|r| &r.label).collect();
    labels.extend(after.iter().map(|r| &r.label).filter(|l| !before.iter().any(|r| &r.label == *l)));
    let differs = |l: &&&String, basis: bool| match (find(before, l), find(after, l)) {
        (Some(a), Some(b)) => a.text != b.text || a.status != b.status || (basis && a.basis != b.basis),
        _ => true,
    };
    let mut which: Vec<&&String> = labels.iter().filter(|l| differs(l, false)).collect();
    let otherwise = which.is_empty();
    if otherwise {
        which = labels.iter().filter(|l| differs(l, true)).take(1).collect();
    }
    let shown: Vec<_> = which.into_iter().map(|label| {
        let (a, b) = (find(before, label), find(after, label));
        let one_sure = a.as_ref().map(|r| r.status) == b.as_ref().map(|r| r.status);
        let said = |r: &Option<view::Row>| match r {
            None => "none".to_string(),
            Some(r) if r.status == Status::Unknown || (one_sure && r.status == Status::Known) => r.text.clone(),
            Some(r) => format!("{}, {:?}", r.text, r.status),
        };
        let source = |r: &Option<view::Row>| r.as_ref().map(|r| r.basis.clone()).unwrap_or_default();
        // The same to read, and only its source said otherwise.
        let copys = if otherwise { "the same, its source said otherwise".to_string() } else { said(&b) };
        (label.replace("condition", "assembly"), said(&a), copys, source(&a), source(&b))
    }).collect();
    (!shown.is_empty()).then_some(shown)
}

// ---------------------------------------------------------------- made in the job

#[derive(Default)]
struct Made {
    done: Vec<usize>,
    not: Vec<(usize, String)>,
    /// What came or went with what was taken, and what the copy's thing is called in the job.
    said: Vec<String>,
    /// The job's path of each of the copy's things, those added with it.
    paths: HashMap<String, String>,
}

/// What is known while changes are being made: the job's path of each of the copy's things, and the names given anew.
struct Hand<'a> {
    p: &'a Pair,
    map: HashMap<String, String>,
    names: HashMap<String, String>,
    /// The copy's things a person said to leave.
    left: &'a HashSet<String>,
    adds: HashMap<String, usize>,
    said: Vec<String>,
}

impl Hand<'_> {
    /// A value of the copy's as the job is to hold it: its paths the job's, its names the job's, and whose copy it came from.
    fn ours(&self, way: &[String], v: &Value) -> Value {
        let v = each_text(v, &mut |p| self.map.get(p).cloned());
        stamped(&self.renamed(way.first().map(String::as_str).unwrap_or(""), way.last().map(String::as_str).unwrap_or(""), &v), &self.p.party)
    }
    /// The same for a value of a thing the job has: what the copy was not given, and what it left as it was given it, is the job's own.
    fn ours_on(&self, path: &str, way: &[String], v: &Value) -> Value {
        let out = self.ours(way, v);
        if self.p.sent.is_none() {
            return out;
        }
        let j = self.p.job.get(path);
        job_stands(&out, v, j.and_then(|j| at_way(&self.p.as_given(j).body, way)), j.and_then(|j| at_way(&j.body, way)))
    }
    /// Materials and assemblies are named by their names: one that came in under another name is named by that.
    fn renamed(&self, component: &str, key: &str, v: &Value) -> Value {
        if self.names.is_empty() {
            return v.clone();
        }
        let new = |s: &str| self.names.get(s).map(|n| json!(n));
        match v {
            Value::String(s) if matches!(key, "made_of" | "priced_as") || component == K_PRICED_AS => new(s).unwrap_or_else(|| v.clone()),
            Value::Object(m) if is_val(v) && matches!(component, K_CONDITION | K_MATERIAL) => {
                let mut m = m.clone();
                if let Some(n) = v["value"].as_str().and_then(new) {
                    m.insert("value".into(), n);
                }
                Value::Object(m)
            }
            Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), self.renamed(component, k, x))).collect()),
            Value::Array(a) => Value::Array(a.iter().map(|x| self.renamed(component, key, x)).collect()),
            other => other.clone(),
        }
    }
    /// The copy's own things a value names that the job has not got yet, each with what it names in turn, the first needed first.
    fn needs(&self, v: &Value, found: &mut Vec<String>) -> Result<(), String> {
        let mut named: Vec<String> = Vec::new();
        each_text(v, &mut |p| {
            named.push(p.to_string());
            None
        });
        let mut by_name: Vec<String> = Vec::new();
        texts(v, &mut |s| by_name.push(s.to_string()));
        named.extend(self.adds.keys().filter(|p| self.p.copy.get(p).is_some_and(|t| matches!(t.kind, Kind::Material | Kind::Condition) && by_name.contains(&t.name))).cloned());
        for n in named {
            if self.map.contains_key(&n) || found.contains(&n) {
                continue;
            }
            let Some(t) = self.p.copy.get(&n) else { continue };
            if !self.adds.contains_key(&n) {
                return Err(format!("it goes by {}, which is not in the job now", t.name));
            }
            if self.left.contains(&n) {
                return Err(format!("it goes by {}, which is left", t.name));
            }
            found.push(n.clone());
            self.needs(&Value::Object(t.body.clone()), found)?;
        }
        Ok(())
    }
    /// Things of the copy's put in the job together, each under what it is in, with everything they hold.
    fn add(&mut self, job: &mut Job, paths: &[String]) -> Result<(), String> {
        let copy = &self.p.copy;
        // A roof's planes and lines with it, and a holder before what it holds.
        let mut all: Vec<&Thing> = copy.list.iter().filter(|t| paths.contains(&t.path) || t.body.get(K_SOLVED).and_then(Value::as_str).is_some_and(|r| paths.iter().any(|p| p == r))).collect();
        let depth = |t: &Thing| std::iter::successors(t.parent.as_ref(), |p| copy.get(p).and_then(|t| t.parent.as_ref())).count();
        all.sort_by_key(|t| depth(t));
        let (kept_map, kept_names, kept_said) = (self.map.clone(), self.names.clone(), self.said.clone());
        let done = ed::all_or_nothing(job, |job| {
            for t in &all {
                let parent = t.parent.as_ref().and_then(|p| self.map.get(p)).cloned().ok_or_else(|| "what it is in is not in the job".to_string())?;
                let name = free_name(job, copy, t, &parent);
                let path = job.add(&parent, t.kind, &name)?;
                self.map.insert(t.path.clone(), path);
                if name != t.name {
                    self.said.push(format!("comes in as {name}: the job has another {}", t.name));
                    if matches!(t.kind, Kind::Material | Kind::Condition) {
                        self.names.insert(t.name.clone(), name);
                    }
                }
            }
            let mut doc = doc_of(job)?;
            for t in &all {
                let held = entry(&mut doc, &self.map[&t.path])?;
                let body = held.as_object_mut().ok_or("the job does not read")?.entry("attributes").or_insert_with(|| json!({}));
                // The planes of a roof keep where they lie as the copy has it; the job solves them again as it reads them.
                let raw = raw_attributes(self.p, &t.path)?;
                for (k, v) in raw {
                    body[&k] = self.ours_on("", std::slice::from_ref(&k), &v);
                }
            }
            read_again(job, &doc)
        });
        if done.is_err() {
            (self.map, self.names, self.said) = (kept_map, kept_names, kept_said);
        }
        done
    }
    /// One change made, and what it needs of the copy's before it.
    fn one(&mut self, job: &mut Job, ch: &Change) -> Result<(), String> {
        let mut need = Vec::new();
        match &ch.how {
            Do::Gone => Err("it is not in the job".into()),
            Do::Add(path) if self.map.contains_key(path) => Ok(()),
            Do::Add(path) => {
                need.push(path.clone());
                self.needs(&Value::Object(self.p.copy.get(path).map(|t| t.body.clone()).unwrap_or_default()), &mut need)?;
                self.add(job, &need)?;
                self.came_with(&need[1..]);
                Ok(())
            }
            Do::Back(path) => {
                // With what it held when the job took it out: a wall's doors and windows went with it.
                let copy = &self.p.copy;
                let under = |t: &Thing| std::iter::successors(t.parent.as_ref(), |p| copy.get(p).and_then(|t| t.parent.as_ref())).any(|p| p == path);
                need.push(path.clone());
                need.extend(copy.list.iter().filter(|t| under(t) && !self.map.contains_key(&t.path) && !self.adds.contains_key(&t.path)).map(|t| t.path.clone()));
                self.needs(&Value::Object(copy.get(path).map(|t| t.body.clone()).unwrap_or_default()), &mut need)?;
                self.add(job, &need)?;
                self.came_with(&need[1..]);
                Ok(())
            }
            Do::Remove(path) => {
                if job.find(path).is_none() {
                    return Ok(());
                }
                ed::remove(job, path).map(|_| ())
            }
            Do::Set(..) | Do::Line(..) => {
                for (_, _, v) in ch.how.sets() {
                    if let Some(v) = v {
                        self.needs(v, &mut need)?;
                    }
                }
                if need.is_empty() {
                    return self.set(job, &ch.how);
                }
                // What it goes by first, and that taken out again if the value cannot be set.
                let (kept, said) = (file::save(job), self.said.clone());
                self.add(job, &need)?;
                self.came_with(&need);
                let set = self.set(job, &ch.how);
                if set.is_err() {
                    *job = file::load(&kept)?.0;
                    self.said = said;
                    need.iter().for_each(|n| { self.map.remove(n); });
                }
                set
            }
            Do::Quote(path, v) => {
                let unit = v["unit"].as_str().unwrap_or("").trim_start_matches("$/");
                let source = format!("{}{}", v["source"].as_str().unwrap_or(""), taken_by(&self.p.party));
                let how = Entered { status: if v["status"] == "Known" { Status::Known } else { Status::Assumed }, source: &source };
                let set = crate::pricelist::set_price(job, path, Some(&self.p.party), Some(&format!("{}/{unit}", v["value"])), how)?;
                self.said.extend(set.done.iter().filter(|d| d.contains("the job had no price for it")).cloned());
                Ok(())
            }
            Do::Shape(name, v) => table_row(job, "shapes", "name", name, v.clone()),
            Do::Rule(code, v) => table_row(job, "cabinetRules", "code", code, v.clone()),
        }
    }
    /// The values of one change set, all of them or none: each by the editing it goes by, and where one is refused before the next is
    /// there (a price on a line that is still made of a material), all in one reading.
    fn set(&self, job: &mut Job, how: &Do) -> Result<(), String> {
        let sets: Vec<(&String, &Way, Option<Value>)> = how.sets().into_iter().map(|(path, way, v)| (path, way, v.as_ref().map(|v| self.ours_on(path, way, v)))).collect();
        if let [(path, way, v)] = sets.as_slice() {
            return set_value(job, path, way, v.clone(), &self.p.party);
        }
        let kept = file::save(job);
        if sets.iter().try_for_each(|(path, way, v)| set_value(job, path, way, v.clone(), &self.p.party)).is_ok() {
            return Ok(());
        }
        *job = file::load(&kept)?.0;
        ed::all_or_nothing(job, |job| {
            let mut doc = doc_of(job)?;
            for (path, way, v) in &sets {
                write_at(&mut doc, path, way, v.clone())?;
            }
            read_again(job, &doc)
        })
    }
    /// Values set together in one reading of the job: all of them or none. What was set.
    fn together(&self, job: &mut Job, changes: &[Change], which: &[usize]) -> Vec<usize> {
        let sets: Vec<(usize, &String, &Way, Option<Value>)> = which.iter().flat_map(|i| {
            let all = changes[*i].how.sets();
            let ready = all.iter().all(|(_, _, v)| {
                let mut need = Vec::new();
                v.as_ref().is_none_or(|v| self.needs(v, &mut need).is_ok()) && need.is_empty()
            });
            let all = if ready { all } else { Vec::new() };
            all.into_iter().map(|(path, way, v)| (*i, path, way, v.as_ref().map(|v| self.ours_on(path, way, v)))).collect::<Vec<_>>()
        }).collect();
        let done = ed::all_or_nothing(job, |job| {
            let mut doc = doc_of(job)?;
            for (_, path, way, v) in &sets {
                write_at(&mut doc, path, way, v.clone())?;
            }
            read_again(job, &doc)
        });
        if done.is_ok() { sets.iter().map(|s| s.0).collect::<BTreeSet<_>>().into_iter().collect() } else { Vec::new() }
    }
    fn came_with(&mut self, need: &[String]) {
        for n in need {
            if let Some(t) = self.p.copy.get(n) {
                self.said.push(format!("comes with {}, {}", t.name, t.kind.said()));
            }
        }
    }
}

fn texts(v: &Value, to: &mut dyn FnMut(&str)) {
    match v {
        Value::String(s) => to(s),
        Value::Array(a) => a.iter().for_each(|x| texts(x, to)),
        Value::Object(m) => m.iter().filter(|(k, _)| *k != "source" && *k != "description" && *k != NAME).for_each(|(_, x)| texts(x, to)),
        _ => {}
    }
}

/// What the copy's thing is called in the job: its own name, or the next free one where the job gave that name to another thing on the level.
fn free_name(job: &mut Job, copy: &Things, t: &Thing, parent: &str) -> String {
    let taken = ed::names_in_scope(job, parent);
    // Two things of the copy's own may go by one name in two places on a level, as a model brought in has them.
    let twice = copy.list.iter().filter(|c| c.name == t.name).count() > 1;
    if job.name_free(parent, &t.name, None).is_ok() && (twice || !taken.contains(&t.name)) {
        return t.name.clone();
    }
    // "wall 5" is followed by "wall 6", "Lavatory" by "Lavatory 2".
    let (base, first) = match t.name.rsplit_once(' ').and_then(|(b, n)| Some((b, n.parse::<u32>().ok()?))) {
        Some((b, n)) if b == t.kind.stem() => (b.to_string(), n.saturating_add(1)),
        _ => (t.name.clone(), 2),
    };
    (first..).map(|n| format!("{base} {n}")).find(|n| !taken.contains(n) && job.name_free(parent, n, None).is_ok()).unwrap_or_else(|| t.name.clone())
}

fn raw_attributes(p: &Pair, path: &str) -> Result<Map<String, Value>, String> {
    let t = p.copy.get(path).ok_or("it is not in the copy")?;
    let mut raw = t.body.clone();
    raw.remove(NAME);
    raw.remove(IN);
    if raw.contains_key(K_SOLVED) {
        let doc: Value = serde_json::from_str(&p.copy_text).map_err(|_| "the copy does not read")?;
        let held = doc["data"].as_array().into_iter().flatten().find(|d| d["path"] == path).cloned().unwrap_or_default();
        for k in [K_SOLVED, K_OUTLINE, K_PITCH, K_RUN] {
            if let Some(v) = held["attributes"].get(k) {
                raw.insert(k.into(), v.clone());
            }
        }
    }
    Ok(raw)
}

fn entry<'a>(doc: &'a mut Value, path: &str) -> Result<&'a mut Value, String> {
    doc["data"].as_array_mut().and_then(|d| d.iter_mut().find(|e| e["path"] == path)).ok_or_else(|| "it is not in the job now".to_string())
}

/// The job read again from what it is to be, through every check a job file goes through.
fn read_again(job: &mut Job, doc: &Value) -> Result<(), String> {
    *job = file::load(&doc.to_string()).map_err(|why| why.strip_prefix("not a job file: ").map(str::to_string).unwrap_or(why))?.0;
    Ok(())
}

fn table_row(job: &mut Job, table: &str, by: &str, name: &str, v: Option<Value>) -> Result<(), String> {
    ed::all_or_nothing(job, |job| {
        let mut doc = doc_of(job)?;
        let rows = doc.as_object_mut().ok_or("the job does not read")?.entry(table).or_insert_with(|| json!([])).as_array_mut().ok_or("the job does not read")?;
        let at = rows.iter().position(|r| r[by] == name);
        match (at, v) {
            (Some(i), Some(v)) => rows[i] = v,
            (Some(i), None) => { rows.remove(i); }
            (None, Some(v)) => rows.push(v),
            (None, None) => {}
        }
        read_again(job, &doc)
    })
}

/// How far a line or a point was moved whole, in feet east and north; None where it was not.
fn moved_whole(was: &Value, is: &Value) -> Option<[f64; 2]> {
    let unit = was["unit"].as_str()?;
    if is["unit"].as_str() != Some(unit) {
        return None;
    }
    let d = units::coord_divisor(unit).ok()?;
    let points = |v: &Value| -> Option<Vec<[f64; 2]>> { serde_json::from_value::<Vec<[f64; 2]>>(v["value"].clone()).ok().or_else(|| serde_json::from_value::<[f64; 2]>(v["value"].clone()).ok().map(|p| vec![p])) };
    let (a, b) = (points(was)?, points(is)?);
    let by = [b.first()?[0] - a.first()?[0], b.first()?[1] - a.first()?[1]];
    (a.len() == b.len() && by != [0.0, 0.0] && a.iter().zip(&b).all(|(p, q)| (q[0] - p[0] - by[0]).abs() < 1.0e-9 && (q[1] - p[1] - by[1]).abs() < 1.0e-9)).then_some([by[0] / d, by[1] / d])
}

/// Whether the program's own editing of a value has something follow it: a thing moved, a size or a level measured, an item called
/// something else, a price that is a material's to answer. `set_value` goes by that editing for these.
fn something_follows(way: &Way, v: Option<&Value>) -> bool {
    v.is_some() && match way.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        [K_ITEM, ..] | [NAME] | [K_COST, "lines", _, "unit_cost"] => true,
        [K_WALL | K_SEGMENT | K_ROOM_LINE | K_PLACED | K_ROOM | K_LEVEL | K_OPENING, ..] => true,
        _ => false,
    }
}

/// The value at `way` of a thing in a job as its file holds it. What a thing is called and is in are held by what it is in.
fn held(doc: &Value, path: &str, way: &Way) -> Option<Value> {
    let data = doc["data"].as_array()?;
    if way[0] == NAME || way[0] == IN {
        let (holder, name) = data.iter().find_map(|d| d["children"].as_object()?.iter().find(|(_, p)| p.as_str() == Some(path)).map(|(n, _)| (d["path"].clone(), n.clone())))?;
        return Some(if way[0] == NAME { json!(name) } else { holder });
    }
    at_way(data.iter().find(|d| d["path"] == path)?["attributes"].as_object()?, way).cloned()
}

/// A value of the job's made the copy's. By the editing a person's own change goes by first, which carries
/// what follows from it (the walls that meet a wall moved, what is set down from an item measured, the levels above one);
/// the value is then what the copy has to the last figure, through every check of a job file.
fn set_value(job: &mut Job, path: &str, way: &Way, v: Option<Value>, party: &str) -> Result<(), String> {
    ed::all_or_nothing(job, |job| {
        let mut doc = doc_of(job)?;
        if let Some(v) = v.as_ref() {
            let was = held(&doc, path, way);
            let mut edited = true;
            let source = v["source"].as_str().filter(|s| !s.is_empty()).map(str::to_string).unwrap_or_else(|| format!("the copy ({party})"));
            let status = if v["status"] == "Known" { Status::Known } else { Status::Assumed };
            let how = Entered { status, source: &source };
            let ways: Vec<&str> = way.iter().map(String::as_str).collect();
            // A refusal here is not the end of it: the copy's own editing let the value stand, and the checks below rule on it.
            match ways.as_slice() {
                [K_WALL | K_SEGMENT | K_ROOM_LINE, "line"] | [K_PLACED, "at"] | [K_ROOM, "point"] => {
                    if let Some([e, n]) = was.as_ref().and_then(|w| moved_whole(w, v)) {
                        let _ = ed::move_by(job, path, e, n, how);
                    } else {
                        edited = false;
                    }
                }
                [NAME] if job.find(path).is_some_and(|e| job.world.get::<Item>(e).is_some()) => {
                    ed::rename_item(job, path, v.as_str().unwrap_or(""))?;
                }
                [K_COST, "lines", line, "unit_cost"] if v["value"].is_number() && line.ends_with(']') => {
                    let typed = format!("${}/{}", v["value"], v["unit"].as_str().unwrap_or("").trim_start_matches("$/"));
                    let _ = job.set_on_line(path, "unit_cost", Some(&line[1..line.len() - 1]), Some(&typed), status, &source);
                }
                [K_LEVEL | K_ITEM | K_WALL | K_OPENING | K_SEGMENT, _] if status == Status::Known => {
                    // Measured: by the name the screen lists the value under, so what follows a measurement follows this one.
                    if let Ok(len) = serde_json::from_value::<Val<Len>>(v.clone()) {
                        if let (Some(l), Some(label)) = (len.value.as_ref(), label_of(job, path, way, v)?) {
                            let _ = ed::measure(job, path, &label, ed::Reading::Length(&units::show_length(l, &len.unit)), None, &source);
                        }
                    }
                }
                _ => edited = false,
            }
            if edited {
                doc = doc_of(job)?;
            }
        }
        if held(&doc, path, way) == v {
            return Ok(());
        }
        write_at(&mut doc, path, way, v)?;
        read_again(job, &doc)?;
        // What is set down from an item is as big as its item, however sure the size is.
        if way.first().is_some_and(|w| w == K_ITEM) {
            if let Some((name, item)) = job.find(path).and_then(|e| Some((job.world.get::<Node>(e)?.name.clone(), job.world.get::<Item>(e)?.clone()))) {
                ed::placed_follow(job, path, &name, &item)?;
            }
        }
        Ok(())
    })
}

/// The name the screen lists a value under: the one row that reads otherwise when the value is the copy's.
fn label_of(job: &mut Job, path: &str, way: &Way, v: &Value) -> Result<Option<String>, String> {
    let before = rows_by_path(job);
    let mut doc = doc_of(job)?;
    write_at(&mut doc, path, way, Some(v.clone()))?;
    let Ok((mut trial, _)) = file::load(&doc.to_string()) else { return Ok(None) };
    let after = rows_by_path(&mut trial);
    let (Some(a), Some(b)) = (before.get(path), after.get(path)) else { return Ok(None) };
    Ok(a.iter().zip(b).find(|(x, y)| x.label == y.label && (x.text != y.text || x.basis != y.basis || x.status != y.status)).map(|(x, _)| x.label.clone()))
}

/// Write one value in a job as its file holds it.
fn write_at(doc: &mut Value, path: &str, way: &Way, v: Option<Value>) -> Result<(), String> {
    let first = way.first().map(String::as_str).unwrap_or("");
    if first == NAME || first == IN {
        // What a thing is called and what it is in are held by what it is in.
        let data = doc["data"].as_array_mut().ok_or("the job does not read")?;
        let (mut name, mut parent) = (String::new(), String::new());
        for d in data.iter_mut() {
            let holder = d["path"].as_str().unwrap_or("").to_string();
            if let Some(kids) = d.get_mut("children").and_then(Value::as_object_mut) {
                if let Some(n) = kids.iter().find(|(_, p)| p.as_str() == Some(path)).map(|(n, _)| n.clone()) {
                    kids.remove(&n);
                    (name, parent) = (n, holder);
                }
            }
        }
        let new = v.as_ref().and_then(Value::as_str).unwrap_or("").to_string();
        if first == NAME { name = new } else { parent = new }
        let to = data.iter_mut().find(|d| d["path"] == parent.as_str()).ok_or("what it is in is not in the job now")?;
        let kids = to.as_object_mut().ok_or("the job does not read")?.entry("children").or_insert_with(|| json!({}));
        if kids.get(&name).is_some() {
            return Err(format!("there is already something called {name:?} there"));
        }
        kids[&name] = json!(path);
        return Ok(());
    }
    let mut at = entry(doc, path)?.as_object_mut().ok_or("the job does not read")?.entry("attributes").or_insert_with(|| json!({}));
    if first == K_COST && at.get(K_COST).is_none() {
        at[K_COST] = json!({ "code": { "value": null, "status": "Unknown", "source": "not coded" }, "lines": [] });
    }
    for (i, k) in way.iter().enumerate() {
        let last = i + 1 == way.len();
        if at.is_array() {
            let found = parts(at).and_then(|p| p.iter().position(|(q, _)| q == k));
            let rows = at.as_array_mut().ok_or("the job does not read")?;
            match (found, last) {
                (Some(n), false) => at = &mut rows[n],
                (Some(n), true) => {
                    match v {
                        Some(v) => rows[n] = v,
                        None => { rows.remove(n); }
                    }
                    return Ok(());
                }
                (None, true) => {
                    rows.extend(v);
                    return Ok(());
                }
                (None, false) => return Err("the line it is on is not in the job now".into()),
            }
        } else {
            let m = at.as_object_mut().ok_or("the job does not read")?;
            if last {
                match v {
                    Some(v) => { m.insert(k.clone(), v); }
                    None => { m.remove(k); }
                }
                break;
            }
            at = m.entry(k.clone()).or_insert_with(|| json!({}));
        }
    }
    // A job with none of its own mounting heights says nothing of them.
    if first == K_MOUNTING {
        let held = entry(doc, path)?["attributes"].as_object_mut().ok_or("the job does not read")?;
        if held.get(K_MOUNTING).and_then(Value::as_object).is_some_and(Map::is_empty) {
            held.remove(K_MOUNTING);
        }
    }
    Ok(())
}

/// What stands where: the parts of a thing a wall moved can carry along.
const STANDS: [&str; 8] = [K_LEVEL, K_WALL, K_SEGMENT, K_FOOTPRINT, K_FLOOR, K_ROOM_LINE, K_OPENING, K_PLACED];

/// The changes chosen made in the job, the one road for a trial and for the job itself. What cannot be made is said and the rest stands.
fn make(job: &mut Job, was: &Things, p: &Pair, changes: &[Change], chosen: &[usize], left: &HashSet<String>) -> Result<Made, String> {
    let adds = changes.iter().enumerate().filter_map(|(i, c)| match &c.how { Do::Add(path) => Some((path.clone(), i)), _ => None }).collect();
    let mut hand = Hand { p, map: p.same.clone(), names: HashMap::new(), left, adds, said: Vec::new() };
    let mut made = Made::default();
    // Names first, so that a name given up is free; what is taken out last, when nothing goes by it any more.
    let turn = |c: &Change| match &c.how {
        Do::Shape(..) | Do::Rule(..) => 0,
        Do::Set(_, way, _) if way[0] == NAME => 1,
        Do::Add(_) | Do::Back(_) => 2,
        Do::Set(..) | Do::Line(..) => 3,
        _ => 4,
    };
    let mut todo: Vec<usize> = chosen.to_vec();
    todo.sort_by_key(|i| turn(&changes[*i]));
    // Some can be made only after others: gone over again while any is.
    loop {
        let mut still = Vec::new();
        let mut why = Vec::new();
        // Values nothing follows from are written in one go, the job read once for all of them; one by one where that is refused.
        let first = todo.iter().position(|i| turn(&changes[*i]) >= 3).unwrap_or(todo.len());
        let mut in_one_go: Vec<usize> = Vec::new();
        for (n, &i) in todo.iter().enumerate() {
            if n == first {
                let plain: Vec<usize> = todo[first..].iter().copied().filter(|i| {
                    let sets = changes[*i].how.sets();
                    !sets.is_empty() && !sets.iter().any(|(_, way, v)| something_follows(way, v.as_ref()))
                }).collect();
                if plain.len() > 1 {
                    in_one_go = hand.together(job, changes, &plain);
                    made.done.extend(&in_one_go);
                }
            }
            if in_one_go.contains(&i) {
                continue;
            }
            match hand.one(job, &changes[i]) {
                Ok(()) => made.done.push(i),
                Err(e) => {
                    still.push(i);
                    why.push((i, e));
                }
            }
        }
        if still.is_empty() || still.len() == todo.len() - in_one_go.len() && in_one_go.is_empty() {
            made.not = why;
            break;
        }
        todo = still;
    }
    // And some only together: a line whose material is changed in the same breath.
    if made.not.len() > 1 {
        let failed: Vec<usize> = made.not.iter().map(|(i, _)| *i).collect();
        let done = hand.together(job, changes, &failed);
        made.not.retain(|(i, _)| !done.contains(i));
        made.done.extend(done);
    }
    // One change that moves nothing draws nothing along.
    let moves = |i: &usize| changes[*i].how.sets().iter().any(|(_, way, _)| STANDS.contains(&way[0].as_str()));
    if made.done.len() > 1 || made.done.iter().any(moves) {
        settle(job, was, &mut hand, changes, &mut made)?;
    }
    kept_prices(job, was, changes, &made.done);
    made.said = hand.said;
    made.said.dedup();
    made.paths = hand.map;
    Ok(made)
}

/// A door or a window made another type by what was taken, and given no price with it: it is at the price of what it was, and is marked so
/// as it is where the job's own is changed (contract 538I point 1).
fn kept_prices(job: &mut Job, was: &Things, changes: &[Change], done: &[usize]) {
    let done: Vec<&Change> = done.iter().map(|i| &changes[*i]).collect();
    let sets = || done.iter().flat_map(|c| c.how.sets());
    let retyped: BTreeSet<&String> = sets().filter(|(_, way, _)| way[0] == K_OPENING && way.get(1).is_none_or(|k| k == "type")).map(|(path, _, _)| path).collect();
    for path in retyped {
        let Some(before) = was.get(path).and_then(|t| serde_json::from_value::<Val<String>>(t.body.get(K_OPENING)?.get("type")?.clone()).ok()) else { continue };
        let Some(name) = before.value.as_deref().and_then(|t| was.get(t)).map(|t| t.name.clone()) else { continue };
        let priced: Vec<String> = sets().filter(|(p, way, v)| *p == path && v.is_some() && way[0] == K_COST && way.get(2).is_some() && way.get(3).is_none_or(|k| k == "unit_cost")).map(|(_, way, _)| line_named(&way[2]).0.to_string()).collect();
        view::mark_price_kept(job, path, &name, &before.source, &priced);
    }
}

/// One change can move what another set, as a wall moved draws the walls that meet it. What was taken is put as the copy has
/// it; what was drawn along and the copy left where it was is put back; so is
/// what both changed; anything else that followed is said.
fn settle(job: &mut Job, was: &Things, hand: &mut Hand, changes: &[Change], made: &mut Made) -> Result<(), String> {
    let now = things_of(job)?;
    let mut puts: Vec<(String, Way, Value)> = Vec::new();
    let mut ours: HashSet<(String, String)> = HashSet::new();
    for &i in &made.done {
        for (path, way, v) in changes[i].how.sets() {
            let Some(v) = v else { continue };
            ours.insert((path.clone(), way[0].clone()));
            let v = hand.ours_on(path, way, v);
            let have = now.get(path).and_then(|t| at_way(&t.body, way));
            if have.is_some_and(|h| *h != v) {
                puts.push((path.clone(), way.clone(), v));
            }
        }
        match &changes[i].how {
            Do::Add(from) | Do::Back(from) => {
                let (Some(t), Some(path)) = (hand.p.copy.get(from), hand.map.get(from)) else { continue };
                for k in STANDS {
                    let Some(v) = t.body.get(k) else { continue };
                    let (way, have) = (vec![k.to_string()], now.get(path).and_then(|t| t.body.get(k)));
                    let v = hand.ours(&way, v);
                    if have.is_some_and(|h| *h != v) {
                        puts.push((path.clone(), way, v));
                    }
                }
            }
            _ => {}
        }
    }
    let back: HashMap<&String, &String> = hand.p.same.iter().map(|(c, j)| (j, c)).collect();
    // What both changed is a person's to settle: nothing taken beside it moves it.
    let settled_by_hand: HashSet<(&String, &String)> = changes.iter().filter(|c| c.word == Word::BothChanged).flat_map(|c| c.how.sets()).map(|(p, way, _)| (p, &way[0])).collect();
    let mut followed = Vec::new();
    for t in &now.list {
        let Some(before) = was.get(&t.path) else { continue };
        for k in STANDS {
            // Of a thing set down, where it stands: its size is its item's.
            let way: Way = if k == K_PLACED { vec![k.into(), "at".into()] } else { vec![k.into()] };
            let (Some(a), Some(b)) = (at_way(&before.body, &way), at_way(&t.body, &way)) else { continue };
            if agree(a, b) || ours.contains(&(t.path.clone(), k.to_string())) {
                continue;
            }
            // The copy has it where the job had it: there the wall was moved alone.
            let theirs = back.get(&t.path).and_then(|c| hand.p.copy.get(c)).map(|c| in_the_jobs_paths(hand.p, c));
            if settled_by_hand.contains(&(&t.path, &k.to_string())) || theirs.is_some_and(|m| at_way(&m, &way).is_some_and(|c| agree(c, a))) {
                puts.push((t.path.clone(), way, a.clone()));
            } else {
                followed.push(t.name.clone());
            }
        }
    }
    if !puts.is_empty() {
        ed::all_or_nothing(job, |job| {
            let mut doc = doc_of(job)?;
            for (path, way, v) in puts {
                write_at(&mut doc, &path, &way, Some(v))?;
            }
            read_again(job, &doc)
        })?;
    }
    if !followed.is_empty() {
        hand.said.push(format!("{} moved with it", followed.join(", ")));
    }
    Ok(())
}

// ---------------------------------------------------------------- taken or left

/// Which changes to take: all, only those named, or all but those named. A thing is named by its name or its path.
#[derive(Clone, Debug)]
pub enum Which {
    All,
    Only(Vec<String>),
    But(Vec<String>),
    /// The copy's side of one row that both changed, and nothing else.
    TheCopys(String),
}

/// What was done with a copy that came back.
#[derive(Clone, Debug)]
pub struct Taken {
    pub list: Comparison,
    /// Each by its place in the list.
    pub taken: Vec<usize>,
    /// Each with why it was left.
    pub left: Vec<(usize, String)>,
    pub notes: Vec<String>,
    pub job_cost: Money,
    pub price: Option<f64>,
    /// How many things came with nothing priced on them.
    pub added_no_price: usize,
    /// What the price now has at the price of what it replaced, by name (contract 538I point 1).
    pub at_old_price: Vec<String>,
    /// The clashes that went and came with what was taken.
    pub clashes: Result<ClashMove, String>,
}

/// Make the changes chosen in the job. All that can be is, what is left says why, and a name that is nothing in the list is refused.
pub fn take(job: &mut Job, copy: &mut Job, which: &Which) -> Result<Taken, String> {
    let list = compared(job, copy, false)?;
    let plain = list.from.is_none();
    let (names, only) = match which {
        Which::TheCopys(n) => (std::slice::from_ref(n), true),
        Which::All => (&[][..], false),
        Which::Only(n) => (n.as_slice(), true),
        Which::But(n) => (n.as_slice(), false),
    };
    if names.is_empty() && !matches!(which, Which::All) {
        return Err("say which: the names of the things in the list".into());
    }
    let mut named: HashSet<usize> = HashSet::new();
    for n in names {
        let hits = list.named(n);
        let things: BTreeSet<&String> = hits.iter().map(|i| &list.changes[*i].path).collect();
        if hits.is_empty() {
            return Err(format!("{n:?} is not in the list: `{WORD} compare` lists what the copy changed, by name"));
        }
        if things.len() > 1 {
            // Things of one name by their numbers, one line on several by its thing and its name.
            let of_a_thing = hits.iter().all(|i| list.changes[*i].is_called(n));
            let which: BTreeSet<String> = hits.iter().map(|i| if of_a_thing { list.changes[*i].path.clone() } else { format!("{:?}", list.changes[*i].key()) }).collect();
            return Err(format!("{n:?} is {} things in the list: say which by its number, {}", things.len(), which.into_iter().collect::<Vec<_>>().join(" or ")));
        }
        named.extend(hits);
    }
    if let Which::TheCopys(n) = which {
        let both: Vec<usize> = named.iter().copied().filter(|i| list.changes[*i].waits()).collect();
        match both.as_slice() {
            [] => return Err(format!("{n:?} was changed in the copy alone: take it with --only")),
            [_] => named = both.into_iter().collect(),
            many => {
                let keys: BTreeSet<String> = many.iter().map(|i| format!("{:?}", list.changes[*i].key())).collect();
                return Err(format!("the copy's side is taken one row at a time, and {n:?} is {} both changed: {}", view::so_many(many.len(), "row"), keys.into_iter().collect::<Vec<_>>().join(" or ")));
            }
        }
    }
    let (mut chosen, mut left) = (Vec::new(), Vec::new());
    for (i, c) in list.changes.iter().enumerate() {
        let wanted = named.contains(&i) == only || names.is_empty();
        if c.waits() && matches!(which, Which::TheCopys(_)) && wanted {
            chosen.push(i);
        } else if c.waits() {
            left.push((i, String::new()));
        } else if !wanted {
            left.push((i, "as you said".to_string()));
        } else if plain && c.word == Word::Removed && !(only && named.contains(&i)) {
            left.push((i, "the job may have added it since: name it with --only to take it off".to_string()));
        } else if matches!(c.how, Do::Gone) {
            left.push((i, c.cannot.clone().unwrap_or_default()));
        } else {
            chosen.push(i);
        }
    }
    // What a person named to be left is not brought in behind something else; what `--only` did not name comes where it is needed, and is said.
    let said_left: HashSet<String> = if only { HashSet::new() } else { named.iter().filter_map(|i| match &list.changes[*i].how { Do::Add(p) => Some(p.clone()), _ => None }).collect() };
    let (p, _) = pair(job, copy)?;
    let before = file::save(job);
    let joined = crate::joints::Joined::of(job);
    let met_before = if chosen.is_empty() { Ok(Default::default()) } else { met(job) };
    let made = match make(job, &p.job, &p, &list.changes, &chosen, &said_left) {
        Ok(m) => m,
        Err(why) => {
            *job = file::load(&before)?.0;
            return Err(why);
        }
    };
    days_come(job, &p, &made.paths)?;
    // What followed from what was taken, and is now as the copy has it, was not left: a level that stands on the one measured.
    let mut notes = made.said;
    let now = things_of(job)?;
    left.retain(|(i, _)| {
        let c = &list.changes[*i];
        let sets = c.how.sets();
        let came = !c.waits() && !sets.is_empty() && sets.iter().all(|(path, way, _)| {
            let theirs = p.same.iter().find(|(_, j)| j == path).and_then(|(c, _)| p.copy.get(c)).map(|t| in_the_jobs_paths(&p, t));
            now.get(path).and_then(|t| at_way(&t.body, way)).zip(theirs.as_ref().and_then(|b| at_way(b, way))).is_some_and(|(a, b)| agree(a, b))
        });
        if came {
            notes.push(format!("{}: came with it", c.said()));
        }
        !came
    });
    for (i, said) in joints_since(&joined, job, &list.changes, &made.done) {
        let c = &list.changes[i];
        notes.extend(said.into_iter().map(|s| if s.starts_with("its ") { format!("{}: {s}", c.name) } else { s }));
    }
    left.extend(made.not);
    left.sort_by_key(|(i, _)| *i);
    let mut taken = made.done;
    taken.sort_unstable();
    let clashes = if taken.is_empty() { Ok(ClashMove::default()) } else { met_before.and_then(|before| Ok(ClashMove::between(&before, &met(job)?))) };
    let now = Reading::of_money(job);
    Ok(Taken { job_cost: now.cost, price: now.price, added_no_price: now.added_no_price(&p.job), at_old_price: now.at_old_price, clashes, list, taken, left, notes })
}

/// The day a value was measured comes with the value (call 474): where the job now holds a value as this copy
/// measured it, taken from the copy, the job keeps the copy's day for it. A value the job kept keeps its own day.
fn days_come(job: &mut Job, p: &Pair, paths: &HashMap<String, String>) -> Result<(), String> {
    let theirs: Vec<(&String, MeasuredOn)> = p.copy.list.iter().filter_map(|t| {
        let days = serde_json::from_value::<MeasuredOn>(t.body.get(K_MEASURED_ON)?.clone()).ok()?;
        Some((paths.get(&t.path)?, days))
    }).collect();
    if theirs.is_empty() {
        return Ok(());
    }
    let rows = rows_by_path(job);
    for (path, days) in theirs {
        let Some(e) = job.find(path) else { continue };
        let mut mine = job.world.get::<MeasuredOn>(e).cloned().unwrap_or_default();
        let was = mine.clone();
        for (label, t) in days.0 {
            let came = format!("{}{}", t.source, taken_by(&p.party));
            let now = rows.get(path).and_then(|r| r.iter().find(|r| r.label == label));
            if let Some(r) = now.filter(|r| r.status == Status::Known && r.text == t.value && r.basis == came) {
                mine.0.insert(label, crate::measured::Taken { value: r.text.clone(), source: r.basis.clone(), on: t.on });
            }
        }
        if mine != was {
            job.put(path, mine)?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- in words

impl Change {
    /// The thing by name, with its level where another of its name is on another, and its number.
    fn thing(&self) -> String {
        let level = self.level.as_ref().map(|l| format!(", {l}")).unwrap_or_default();
        if self.path.is_empty() { format!("{}{level}", self.name) } else { format!("{}{level} ({})", self.name, self.path) }
    }
    /// Whether it is left for the builder: both changed it, or the party's price would stand in place of the job's.
    fn waits(&self) -> bool {
        self.word == Word::BothChanged || self.over
    }
    /// Whether it is a value of where a thing is or what size a run is: what it is joined to can change with it.
    fn moves_or_sizes(&self) -> bool {
        matches!(&self.how, Do::Set(_, way, _) if matches!(way.first().map(String::as_str), Some("pl::placed" | "pl::segment")))
    }
    /// What is said where the party priced what the job has a price for.
    fn stands(&self) -> &'static str {
        if self.of_the_job() || self.what.ends_with("production rate") { "left for you: the job's own figure stands" } else { "left for you: the job's own price stands" }
    }
    fn of_the_job(&self) -> bool {
        self.kind == Some(Kind::Job) && self.line.is_none()
    }
    /// Whether it is about the thing of this name or this number.
    fn is_called(&self, n: &str) -> bool {
        !self.path.is_empty() && self.path == n || self.name.trim().to_lowercase() == n.trim().to_lowercase()
    }
    /// What the row itself is called, to take it alone: "wall-0010: Lap siding", "wall-0010: height", "profit", "switch".
    pub fn key(&self) -> String {
        let value = match (&self.line, self.what.as_str()) {
            (Some(line), what) if matches!(self.word, Word::BothChanged | Word::Priced) && !what.is_empty() => format!("{line}, {what}"),
            (Some(line), _) => line.clone(),
            (None, what) => what.trim_start_matches(MOUNTING_HEIGHT).to_string(),
        };
        match (value.is_empty(), self.path.is_empty() || self.of_the_job()) {
            (true, true) => self.name.clone(),
            (true, false) => self.path.clone(),
            (false, true) => value,
            (false, false) => format!("{}: {value}", self.path),
        }
    }
    /// Whether a name typed is this row's own.
    fn is_the_row(&self, n: &str) -> bool {
        let n = n.trim().to_lowercase();
        let alone = self.line.as_ref().filter(|l| l.to_lowercase() == n || format!("{}: {l}", self.path).to_lowercase() == n).is_some();
        alone || self.key().to_lowercase() == n || self.of_the_job() && self.what.to_lowercase() == n
    }
    /// The thing, and which value of it: "pipe 1 (pipe-0010), line on the plan: (2, 2) to (12, 2) ft; in the copy ...".
    pub fn said(&self) -> String {
        let is = |lead: &str| if self.is.is_empty() { String::new() } else { format!("{lead}{}", self.is) };
        let mut s = if self.of_the_job() { "the job's ".to_string() } else { self.thing() };
        if let Some(line) = &self.line {
            s.push_str(&format!(", line {line}"));
        }
        match (self.word, &self.line) {
            (Word::Added, Some(_)) => s.push_str(&is(": ")),
            (Word::Removed, Some(_)) => s.push_str(&format!(" taken off{}", is(": "))),
            (Word::Added | Word::Removed, None) => s.push_str(&format!("{}{}", self.kind.map(|k| format!(", {}", k.said())).unwrap_or_default(), is(": "))),
            _ if self.job_has.is_empty() => {}
            _ => {
                let what = if self.what.is_empty() { String::new() } else { format!("{}{}", if self.of_the_job() { "" } else { ", " }, self.what) };
                s.push_str(&format!("{what}: {}; in the copy {}", self.job_has, self.copy_has));
            }
        }
        s
    }
    /// The change as one that another needs: "window 1 (window-0011) removed".
    fn as_needed(&self) -> String {
        let line = self.line.as_ref().map(|l| format!(", line {l}")).unwrap_or_default();
        let what = if self.what.is_empty() || !line.is_empty() { String::new() } else { format!(", {}", self.what) };
        format!("{}{line}{what} {}", self.thing(), if self.line.is_some() && self.word == Word::Removed { "taken off" } else { self.word.said() })
    }
    /// Who made it, and where each value it brings came from as the copy says it. A value whose source the copy left as the job has
    /// it is said so: who measured the old one did not measure this.
    fn by(&self, party: Option<&str>) -> String {
        let who = party.map(|p| format!("by {p}")).unwrap_or_else(|| "by: the copy does not say whose it is".to_string());
        let said = |copys: &str, jobs: &str| if copys == jobs && self.word != Word::Added { format!("the source as the job has it, {copys}") } else { copys.to_string() };
        let mut all: Vec<(&str, String)> = Vec::new();
        for (what, copys, jobs) in std::iter::once((&self.what, &self.copy_source, &self.job_source)).chain(self.also.iter().map(|d| (&d.what, &d.copy_source, &d.job_source))) {
            if !copys.is_empty() {
                all.push((what, said(copys, jobs)));
            }
        }
        let distinct: BTreeSet<&String> = all.iter().map(|(_, s)| s).collect();
        match distinct.len() {
            0 => who,
            1 => format!("{who}: {}", all[0].1),
            _ => format!("{who}: {}", all.iter().map(|(w, s)| if w.is_empty() { s.clone() } else { format!("{w}, {s}") }).collect::<Vec<_>>().join("; ")),
        }
    }
    /// Which of the job's things or rows it is one of, to count: a thing's values are one thing changed.
    fn counted(&self) -> (Word, &str, &str) {
        let own = if self.path.is_empty() { self.name.as_str() } else if self.of_the_job() { self.what.as_str() } else { "" };
        (self.word, &self.path, own)
    }
}

fn price_or_none(p: Option<f64>) -> String {
    p.map(view::money).unwrap_or_else(|| "no figure".into())
}

fn clash_lines(c: &Result<ClashMove, String>, heading: &str) -> Vec<String> {
    match c {
        Ok(c) => c.lines(heading),
        Err(why) => vec![format!("  ! {heading}: could not be worked: {why}")],
    }
}

impl Comparison {
    fn heading(&self) -> String {
        match &self.from {
            Some(f) => format!("the copy made for {} on {}, of {:?}", f.party, f.made.split('T').next().unwrap_or(""), f.title),
            None => format!("a saved copy of {:?}", self.title),
        }
    }
    pub fn count(&self, word: Word) -> usize {
        self.changes.iter().filter(|c| c.word == word).count()
    }
    /// The rows a name typed is of: a thing's, by its name or its number, or one row by its own.
    fn named(&self, n: &str) -> Vec<usize> {
        let of = |f: &dyn Fn(&Change) -> bool| self.changes.iter().enumerate().filter(|(_, c)| f(c)).map(|(i, _)| i).collect::<Vec<_>>();
        let things = of(&|c| c.is_called(n));
        if things.is_empty() { of(&|c| c.is_the_row(n)) } else { things }
    }
    /// "1 added, 0 removed, 2 changed, 0 both changed": of the things, or of the cost lines.
    fn counts(&self, lines: bool) -> String {
        let n = |word: Word| {
            let all = self.changes.iter().filter(|c| c.word == word && c.line.is_some() == lines);
            if lines { all.count() } else { all.map(Change::counted).map(|(_, p, w)| (p, w)).collect::<HashSet<_>>().len() }
        };
        let mut out = [Word::Added, Word::Removed, Word::Changed, Word::BothChanged].map(|w| format!("{} {}", n(w), w.said())).join(", ");
        if n(Word::Priced) > 0 {
            out.push_str(&format!(", {} priced", n(Word::Priced)));
        }
        out
    }
    /// The list as it is read: the party's own work first, division by division, each with what it moves in the price.
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!("COMPARED: {}", self.heading())];
        out.extend(self.notes.iter().map(|n| format!("  ! {n}")));
        let party = self.from.as_ref().map(|f| f.party.as_str());
        let mut under: Option<Option<Division>> = None;
        let mut last: Option<&Change> = None;
        for c in &self.changes {
            if under != Some(c.division) {
                under = Some(c.division);
                out.push(String::new());
                out.push(format!("  {}", c.division.map(|d| d.said()).unwrap_or_else(|| "In no division".into())));
            }
            let pad = "              ";
            // The values of one thing are read under it: one thing changed is one row of the count.
            let on = last.is_some_and(|l| l.line.is_none() && c.line.is_none() && l.counted() == c.counted() && !c.what.is_empty());
            last = Some(c);
            out.push(if on {
                format!("{pad}and {}: {}; in the copy {}", c.what, c.job_has, c.copy_has)
            } else if c.word == Word::BothChanged {
                format!("    both changed  {}", c.said())
            } else {
                format!("    {:<8}  {}", c.word.said(), c.said())
            });
            out.extend(c.also.iter().map(|d| format!("{pad}{}: {}; in the copy {}", d.what, d.job_has, d.copy_has)));
            if c.word == Word::BothChanged && !c.job_source.is_empty() {
                out.push(format!("{pad}in the job: {}", c.job_source));
            }
            out.push(format!("{pad}{}", c.by(party)));
            out.extend(c.notes.iter().map(|n| format!("{pad}{n}")));
            let without = |lead: &str, m: Money| {
                // Overhead and profit move the price and not the job cost.
                if matches!(&c.how, Do::Set(_, way, _) if way[0] == K_MARKUP) {
                    format!("{pad}{lead}price with it {}, without {}", price_or_none(c.price), price_or_none(self.price))
                } else {
                    format!("{pad}{lead}job cost with it {}, without {}", money_said(m), money_said(self.job_cost))
                }
            };
            // A change that moves no price has no job cost with it and without (contract 538F point 8).
            let moves = c.job_cost.filter(|m| *m != self.job_cost || matches!(&c.how, Do::Set(_, way, _) if way[0] == K_MARKUP));
            if c.waits() {
                out.push(format!("{pad}{}", if c.over { c.stands() } else { "left for you to settle" }));
                out.extend(c.cannot.iter().map(|why| format!("{pad}! the copy's cannot be taken: {why}")));
                out.extend(moves.map(|m| without("the copy's: ", m)));
            } else if let Some(why) = &c.cannot {
                out.push(format!("{pad}! it cannot be taken: {why}"));
            } else if let Some(m) = moves {
                out.push(without("", m));
            }
        }
        out.push(String::new());
        out.push(format!("  things: {}; {} unchanged in the copy", self.counts(false), view::so_many(self.unchanged, "thing")));
        out.push(format!("  lines: {}", self.counts(true)));
        out.push(format!("  job cost {} now, {} with all taken", money_said(self.job_cost), money_said(self.job_cost_all)));
        out.push(format!("  price {} now, {} with all taken", price_or_none(self.price), price_or_none(self.price_all)));
        if self.added_no_price > 0 {
            out.push(format!("  added work with no price: {}", view::so_many(self.added_no_price, "thing")));
        }
        out.extend(view::at_the_old_price_said(&self.at_old_price).map(|said| format!("  ! {said}")));
        out.extend(clash_lines(&self.clashes, "clashes with all taken"));
        out
    }
}

impl Taken {
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!("TAKEN from {}", self.list.heading())];
        if self.taken.is_empty() {
            out.push("  nothing to take".into());
        }
        for i in &self.taken {
            let c = &self.list.changes[*i];
            let word = match c.word {
                Word::Removed if c.line.is_some() => "",
                Word::BothChanged => ", the copy's side of what both changed",
                Word::Priced if c.over => ", in place of the job's own",
                w => &format!(", {}", w.said()),
            };
            out.push(format!("  taken     {}{word}", c.said()));
            out.extend(c.also.iter().map(|d| format!("            {}: {}; in the copy {}", d.what, d.job_has, d.copy_has)));
        }
        out.extend(self.notes.iter().map(|n| format!("            {n}")));
        for (i, why) in &self.left {
            let c = &self.list.changes[*i];
            if !c.waits() {
                out.push(format!("  left      {}, {}: {why}", c.said(), c.word.said()));
                continue;
            }
            out.push(if c.over { format!("  priced    {}: {}", c.said(), c.stands()) } else { format!("  both changed  {}: left for you", c.said()) });
            out.push(if why.is_empty() { format!("                to take the copy's: --use-copy {:?}; or set it by hand", c.key()) } else { format!("                ! the copy's cannot be taken: {why}") });
        }
        let more = match self.added_no_price {
            0 => String::new(),
            n => format!("; {} added {} no price yet", view::so_many(n, "thing"), if n == 1 { "has" } else { "have" }),
        };
        out.push(format!("  {}{more}", crate::pricelist::job_cost_said(self.list.job_cost, self.job_cost)));
        if self.list.job_cost == self.job_cost && self.list.price != self.price {
            out.push(format!("  the price was {} and is now {}", price_or_none(self.list.price), price_or_none(self.price)));
        }
        out.extend(view::at_the_old_price_said(&self.at_old_price).map(|said| format!("  ! {said}")));
        out.extend(clash_lines(&self.clashes, "clashes"));
        out
    }
}
