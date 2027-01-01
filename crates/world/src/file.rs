//! The saved job. It is the world written out: one entry per element, each entry holding
//! that element's components under their `pl::` keys. The layout follows IFC5's
//! entity-and-component pattern (`header`, `imports`, `schemas`, `data`; each data entry a
//! `path` with `children` and `attributes`). It is plain JSON a person can read and diff.
//!
//! Saving is repeatable: the same world always writes the same bytes, so a diff between
//! two saves shows exactly what was edited and what followed from it, and nothing else.
//!
//! Loading checks the file against the rules in `check.rs` and refuses what breaks them.
//! Nothing is dropped quietly: a key this program does not know is either kept and
//! written back (at the top of the file, in the header, on an entry, or as an attribute)
//! or, inside one of this program's own components, refused with its name.
//! Measures are recomputed from the geometry, and any measure in the file that does not
//! match its recomputed figure is reported.

use std::collections::{BTreeMap, BTreeSet};

use serde::de::{self, DeserializeOwned, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};

use crate::building::{self, *};
use crate::check;
use crate::components::*;
use crate::measured::{MeasuredOn, K_MEASURED_ON};
use crate::crews::{self, CrewRates, K_CREW_RATES};
use crate::tables::{MountingHeights, K_MOUNTING};
use crate::job::{Header, Job, DATA_VERSION};

#[derive(Serialize, Deserialize)]
struct FileRoot {
    header: Header,
    #[serde(default)]
    imports: Vec<Value>,
    #[serde(default)]
    schemas: BTreeMap<String, Value>,
    data: Vec<Entry>,
    /// The shapes of its own the job carries (call 198). Left out when there are none, so a
    /// job that names none saves as it always did.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    shapes: Vec<building::shape::Shape>,
    /// The cabinet rules of its own the job carries (call 215). Left out when there are none, so
    /// a job that never touched them saves as it always did.
    #[serde(default, rename = "cabinetRules", skip_serializing_if = "Vec::is_empty")]
    cabinet_rules: Vec<building::cabinet::Rule>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    path: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    children: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    inherits: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    attributes: BTreeMap<String, Value>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}

const KNOWN_KEYS: [&str; 52] = [K_MOUNTING, K_CREW_RATES, K_MEASURED_ON, crate::building::K_FLOOR_EDGE, K_BID, K_PRICED_AS, K_HIDDEN, K_ITEM, K_ITEM_CONNECTIONS, crate::tables::K_PRIOR, crate::plans::K_DRAWING, K_MATERIAL, K_SUPPLY, K_MARKUP, K_CLASS, K_JOB, K_FOOTPRINT, K_SOLVE, K_SOLVED, K_OUTLINE, K_PITCH, K_TAPER, K_WORK, K_RUN, K_HEIGHT, K_CONDITION, K_COST, K_SCHEDULE, K_RECIPE, K_MEASURE, K_LINE_QUANTITIES, K_ALLOWANCE, K_PRICED, K_LEVEL, K_WALL, K_WALL_TYPE, K_OPENING, K_OPENING_TYPE, K_FLOOR, K_FLOOR_TYPE, K_SEGMENT, K_SEGMENT_TYPE, K_FITTING, K_CONNECTORS, K_ROOM, K_ROOM_LINE, K_PLACED, K_COLUMN, K_JOISTS_SPAN, K_JOISTS_BEAR, K_SYSTEM, K_IN_SYSTEM];

/// The figures of a wall's faces (call 464), newer than jobs saved before it.
const FACE_FIGURES: [&str; 8] = ["outside_length", "outside_area", "outside_net_area", "outside_net_length", "inside_length", "inside_area", "inside_net_area", "both_faces_net_area"];

/// What loading found that the reader should know about. Not errors: the job loaded.
#[derive(Debug, Default)]
pub struct LoadReport {
    /// Elements whose measures or line quantities in the file did not match what the
    /// geometry gives.
    pub stale: Vec<String>,
    /// The things of a job saved before the estimator chose what carries an allowance
    /// whose lines were all priced: carried by their lines, as they were priced (call
    /// 462). Each by its name. Empty once the job has been saved again.
    pub carried_by_lines: Vec<String>,
    /// The materials of a job saved before prices by size were kept by size (call 533) whose price, or a yard's quote, is
    /// an average of them. Each by its name. Empty once the job has been saved again.
    pub averages: Vec<String>,
    /// The file has lost its own list of what it holds (`schemas`), which every save writes (call 543).
    pub list_gone: bool,
}

impl LoadReport {
    /// What is said of a file whose own list of what it holds is gone. None where it is there.
    pub fn list_gone_said(&self) -> Option<&'static str> {
        self.list_gone.then_some("its own list of what it holds is gone: the file was cut or changed outside this program. What is here was read")
    }
    /// What is said of those, once. None where there is none.
    pub fn averages_said(&self) -> Option<String> {
        let one = self.averages.len() == 1;
        (!self.averages.is_empty()).then(|| format!("{}: {} an average over its sizes, as this job was priced before; bring the yard's sheet in again to price each size", crate::view::listed(&self.averages), if one { "its price is" } else { "each price is" }))
    }
    /// What is said of them, once: "wall 1 is carried by its lines, as this job was priced
    /// before". None where there is none.
    pub fn carried_by_lines_said(&self) -> Option<String> {
        let many = self.carried_by_lines.len() > 1;
        let names = if self.carried_by_lines.len() > 4 { format!("{} and {} more", self.carried_by_lines[..3].join(", "), self.carried_by_lines.len() - 3) } else { crate::view::listed(&self.carried_by_lines) };
        (!self.carried_by_lines.is_empty()).then(|| format!("{names} {} lines, as this job was priced before", if many { "are carried by their" } else { "is carried by its" }))
    }
}

pub fn save(job: &mut Job) -> String {
    let children = job.children();
    let mut data = Vec::new();
    for &e in &job.order.clone() {
        let w = &job.world;
        let node = w.get::<Node>(e).expect("every element has a node");
        let mut a: BTreeMap<String, Value> = BTreeMap::new();
        macro_rules! put {
            ($t:ty, $k:expr) => {
                if let Some(c) = w.get::<$t>(e) {
                    a.insert($k.to_string(), serde_json::to_value(c).expect("components serialise"));
                }
            };
        }
        put!(Kind, K_CLASS);
        put!(JobInfo, K_JOB);
        put!(PricedAs, K_PRICED_AS);
        put!(Footprint, K_FOOTPRINT);
        put!(SolveState, K_SOLVE);
        put!(Solved, K_SOLVED);
        put!(Outline, K_OUTLINE);
        put!(Pitch, K_PITCH);
        put!(Taper, K_TAPER);
        put!(Work, K_WORK);
        put!(Hidden, K_HIDDEN);
        put!(MeasuredOn, K_MEASURED_ON);
        put!(Run, K_RUN);
        put!(Height, K_HEIGHT);
        put!(Condition, K_CONDITION);
        put!(Cost, K_COST);
        put!(WorkCode, K_SCHEDULE);
        put!(Recipe, K_RECIPE);
        put!(Allowance, K_ALLOWANCE);
        put!(MadeOf, K_MATERIAL);
        put!(Supply, K_SUPPLY);
        put!(Markup, K_MARKUP);
        put!(CrewRates, K_CREW_RATES);
        put!(MountingHeights, K_MOUNTING);
        put!(crate::plans::Drawing, crate::plans::K_DRAWING);
        put!(crate::tables::Prior, crate::tables::K_PRIOR);
        put!(Bid, K_BID);
        put!(Level, K_LEVEL);
        put!(Wall, K_WALL);
        put!(Opening, K_OPENING);
        put!(Floor, K_FLOOR);
        put!(WallType, K_WALL_TYPE);
        put!(FloorType, K_FLOOR_TYPE);
        put!(OpeningType, K_OPENING_TYPE);
        put!(Item, K_ITEM);
        put!(ItemConnections, K_ITEM_CONNECTIONS);
        put!(Segment, K_SEGMENT);
        put!(SegmentType, K_SEGMENT_TYPE);
        put!(Fitting, K_FITTING);
        put!(Connectors, K_CONNECTORS);
        put!(Room, K_ROOM);
        put!(RoomLine, K_ROOM_LINE);
        put!(Placed, K_PLACED);
        put!(Stood, K_COLUMN);
        put!(JoistsSpan, K_JOISTS_SPAN);
        put!(building::FloorEdge, building::K_FLOOR_EDGE);
        put!(JoistsBear, K_JOISTS_BEAR);
        put!(SystemInfo, K_SYSTEM);
        put!(InSystem, K_IN_SYSTEM);
        if let Some(m) = w.get::<Measure>(e) {
            if !m.0.is_empty() {
                a.insert(K_MEASURE.to_string(), serde_json::to_value(m).expect("measures serialise"));
            }
        }
        if let Some(q) = w.get::<LineQuantities>(e) {
            if !q.0.is_empty() {
                a.insert(K_LINE_QUANTITIES.to_string(), serde_json::to_value(q).expect("line quantities serialise"));
            }
        }
        if let Some(p) = w.get::<Priced>(e) {
            if !p.0.is_empty() {
                a.insert(K_PRICED.to_string(), serde_json::to_value(p).expect("prices serialise"));
            }
        }
        if let Some(f) = w.get::<Foreign>(e) {
            for (k, v) in &f.0 {
                a.insert(k.clone(), v.clone());
            }
        }
        data.push(Entry {
            path: node.path.clone(),
            children: children.get(&node.path).cloned().unwrap_or_default(),
            inherits: node.inherits.clone(),
            attributes: a,
            extra: node.extra.clone(),
        });
    }
    // The file's own schema entries are kept; ours are added beside them.
    let mut schemas = job.schemas.clone();
    // `pl::hidden` is written only where something says it (call 160): a job that says
    // nothing of what is in a wall saves as it always did, schema and all.
    let says_hidden = job.order.iter().any(|e| job.world.get::<Hidden>(*e).is_some());
    // The same for `pl::column` (call 164): a job with no post or pad footing saves as it
    // always did, schema and all.
    let says_column = job.order.iter().any(|e| job.world.get::<Stood>(*e).is_some());
    let says_span = job.order.iter().any(|e| job.world.get::<JoistsSpan>(*e).is_some());
    // The same for `pl::floor_edge` (call 460): a job where nobody said which line of the walls a floor goes to saves as it always did.
    let says_edge = job.order.iter().any(|e| job.world.get::<building::FloorEdge>(*e).is_some());
    // The same for `pl::joists_bear` (call 428): a job whose floors name no bearing saves as it always did.
    let says_bear = job.order.iter().any(|e| job.world.get::<JoistsBear>(*e).is_some());
    // The same for `pl::item_connections` (call 211): a job whose items say nowhere they connect saves as it always did.
    let says_connections = job.order.iter().any(|e| job.world.get::<ItemConnections>(*e).is_some());
    // The same for `pl::priced_as` (call 363): a job that says no kind is priced as anything saves as it always did.
    let says_priced_as = job.order.iter().any(|e| job.world.get::<PricedAs>(*e).is_some());
    // The same for `pl::bid` (call 440): a job with no bid saves as it always did.
    let says_bid = job.order.iter().any(|e| job.world.get::<Bid>(*e).is_some());
    // The same for `pl::measured_on` (call 462): a job nothing was measured in saves as it always did.
    let says_measured = job.order.iter().any(|e| job.world.get::<MeasuredOn>(*e).is_some());
    // The same for `pl::crew_rates` (call 464): a job with no crew's rate entered saves as it always did.
    let says_crews = job.order.iter().any(|e| job.world.get::<CrewRates>(*e).is_some());
    // The same for `pl::mounting` (contract 493H): a job where nobody changed a mounting height saves as it always did.
    let says_mounting = job.order.iter().any(|e| job.world.get::<MountingHeights>(*e).is_some());
    for k in KNOWN_KEYS {
        if (k == K_MOUNTING && !says_mounting) || (k == K_CREW_RATES && !says_crews) || (k == K_MEASURED_ON && !says_measured) || (k == K_BID && !says_bid) || (k == K_PRICED_AS && !says_priced_as) || (k == K_HIDDEN && !says_hidden) || (k == K_COLUMN && !says_column) || (k == K_JOISTS_SPAN && !says_span) || (k == building::K_FLOOR_EDGE && !says_edge) || (k == K_JOISTS_BEAR && !says_bear) || (k == K_ITEM_CONNECTIONS && !says_connections) {
            continue;
        }
        schemas.entry(k.to_string()).or_insert_with(|| json!({ "value": { "dataType": if k == K_CLASS { "String" } else { "Object" } } }));
    }
    let root = FileRoot { header: job.header.clone(), imports: job.imports.clone(), schemas, data, shapes: job.shapes.clone(), cabinet_rules: job.cabinet_rules.clone(), extra: job.extra.clone() };
    let mut out = String::new();
    write_pretty(&serde_json::to_value(&root).expect("the job serialises"), 0, &mut out);
    out.push('\n');
    out
}

/// What a part of an element is called, for a refusal: the file's key in words.
fn key_said(key: &str) -> String {
    match key.strip_prefix("pl::").unwrap_or(key) {
        "cost" => "line items".to_string(),
        "measure" => "worked figures".to_string(),
        "condition" => "assembly".to_string(),
        other => other.replace('_', " "),
    }
}

/// Why a file could not be read, in a person's words. The reader underneath speaks of
/// variants, fields and number types; none of that is said to someone whose job file
/// will not open (J17A-1, J17B-20).
pub fn plainly(why: &str) -> String {
    // "... at line 240 column 21": the line is worth saying, the column is not.
    let (what, line) = match why.rfind(" at line ") {
        Some(i) => (&why[..i], why[i + 9..].split(' ').next().and_then(|n| n.parse::<usize>().ok())),
        None => (why, None),
    };
    let bare = |s: &str| s.trim().trim_matches('`').to_string();
    // What the file holds there: "floating point `7.5`", "string \"7\"", "map".
    let got = |s: &str| -> String {
        let s = s.trim();
        if let Some(rest) = s.strip_prefix("string ") {
            return rest.to_string();
        }
        for kind in ["floating point ", "integer ", "boolean ", "character "] {
            if let Some(rest) = s.strip_prefix(kind) {
                return bare(rest);
            }
        }
        match s {
            "map" => "a set of named values".into(),
            "sequence" => "a list".into(),
            "null" | "unit value" => "nothing".into(),
            other => other.to_string(),
        }
    };
    let wanted = |s: &str| -> String {
        let s = s.trim();
        match s {
            "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize" => "a whole number".into(),
            "f32" | "f64" => "a number".into(),
            "a string" | "string" | "a borrowed string" => "words".into(),
            "a boolean" => "true or false".into(),
            "a sequence" | "an array" => "a list".into(),
            "a map" | "unit" => "a set of named values".into(),
            other if other.starts_with("struct ") || other.starts_with("enum ") => "a set of named values".into(),
            other if other.starts_with("a tuple") || other.starts_with("an array of") || other.starts_with("tuple ") => "a list".into(),
            other => other.to_string(),
        }
    };
    let list = |s: &str| s.replace("one of ", "").replace('`', "").replace(" or ", ", ");
    let said = if let Some(rest) = what.strip_prefix("invalid type: ") {
        match rest.split_once(", expected ") {
            Some((have, want)) => format!("it holds {} where {} belongs", got(have), wanted(want)),
            None => format!("it holds {}, which does not belong there", got(rest)),
        }
    } else if let Some(rest) = what.strip_prefix("invalid value: ") {
        match rest.split_once(", expected ") {
            Some((have, _)) => format!("it holds {}, which is not a figure that can stand there", got(have)),
            None => format!("it holds {}, which cannot stand there", got(rest)),
        }
    } else if let Some(rest) = what.strip_prefix("unknown variant ") {
        match rest.split_once(", expected ") {
            Some((have, want)) => format!("it says \"{}\", which is not one of: {}", bare(have), list(want)),
            None => format!("it says \"{}\", which is not something it can say there", bare(rest)),
        }
    } else if let Some(rest) = what.strip_prefix("missing field ") {
        format!("it has no \"{}\", and needs one", bare(rest).replace('_', " "))
    } else if let Some(rest) = what.strip_prefix("unknown field ") {
        format!("it has \"{}\", which is nothing it holds", bare(rest.split(", expected").next().unwrap_or(rest)))
    } else if let Some(rest) = what.strip_prefix("duplicate field ") {
        format!("it has \"{}\" twice", bare(rest).replace('_', " "))
    } else if what.starts_with("EOF while parsing") {
        "the file stops short, as if part of it was cut off".to_string()
    } else if what.starts_with("expected") || what.starts_with("trailing") || what.starts_with("key must be") || what.starts_with("invalid") || what.starts_with("control character") || what.starts_with("lone ") || what.starts_with("unexpected") {
        "it is not written the way this program writes a job".to_string()
    } else {
        what.to_string()
    };
    match line {
        Some(n) => format!("{said} (line {n} of the file)"),
        None => said,
    }
}

fn parse<T: DeserializeOwned>(path: &str, key: &str, v: Value) -> Result<T, String> {
    serde_json::from_value(v).map_err(|e| format!("{path}, its {}: {}", key_said(key), plainly(&e.to_string())))
}

/// A saved job opened for a person: `load`, and where the file is damaged, its things called by their names and what to do next
/// (call 543). A job of a newer version says its own.
pub fn open(text: &str) -> Result<(Job, LoadReport), String> {
    load(text).map_err(|why| if why.starts_with(NEWER) { why } else { format!("{}. Open the recovery copy beside it (its name ends .recovery) or an earlier copy", by_name(text, &why)) })
}

/// How a refusal of a job of a newer version begins.
const NEWER: &str = "it was saved by a newer version";

/// The numbers of a dotted version, the later one the greater: 1.10.0 is after 1.9.0, and 1.0 is 1.0.0. None where it is no version.
fn version(said: &str) -> Option<Vec<u64>> {
    let mut all: Vec<u64> = said.trim().split('.').map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok()).collect::<Option<_>>()?;
    while all.last() == Some(&0) {
        all.pop();
    }
    Some(all)
}

/// A thing of the file by its kind and its name: `wall "south wall"`; the job is "the job". `named` is each thing's name by its number.
fn called(path: &str, named: &BTreeMap<String, String>) -> String {
    let kind = kind_of_number(path);
    match named.get(path) {
        _ if kind == "job" => "the job".to_string(),
        Some(name) => format!("{kind} {name:?}"),
        None => format!("{kind} {path}"),
    }
}

/// The kind a thing's number says it is, in a builder's words: `wall-0010` is a wall, `plane-0003` a roof plane.
fn kind_of_number(path: &str) -> &str {
    match path.rsplit_once('-').map_or(path, |(stem, _)| stem) {
        "plane" => "roof plane",
        "lowslope" => "low-slope area",
        "break" => "pitch break",
        "roomline" => "room line",
        "condition" => "assembly",
        "pad" => "pad footing",
        "" => "thing",
        stem => stem,
    }
}

/// A refusal with each number that is a thing of the file said as its kind and its name.
fn by_name(text: &str, why: &str) -> String {
    let Ok(file) = serde_json::from_str::<Value>(text) else { return why.to_string() };
    let entries = file["data"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut named: BTreeMap<String, String> = entries.iter().filter_map(|e| e["children"].as_object()).flatten().filter_map(|(name, path)| Some((path.as_str()?.to_string(), name.clone()))).collect();
    for path in entries.iter().filter_map(|e| e["path"].as_str()) {
        named.entry(path.to_string()).or_insert_with(|| path.to_string());
    }
    // A number is letters, digits and dashes; what is typed in quotes is left as it is typed.
    let (mut out, mut word, mut quoted) = (String::new(), String::new(), false);
    for c in why.chars().map(Some).chain([None]) {
        match c {
            Some(c) if c.is_alphanumeric() || c == '-' || c == '_' => word.push(c),
            _ => {
                if !quoted && named.contains_key(&word) {
                    out.push_str(&called(&word, &named));
                } else {
                    out.push_str(&word);
                }
                word.clear();
                quoted ^= c == Some('"');
                out.extend(c);
            }
        }
    }
    out.replace("is in a loop of children that never reaches the job", "is held by itself and by nothing of the job")
}

pub fn load(text: &str) -> Result<(Job, LoadReport), String> {
    let strict: Strict = serde_json::from_str(text).map_err(|e| format!("not a job file: {}", plainly(&e.to_string())))?;
    // A job of a version ahead of this one may hold what this one would lose: refused before any of it is read (call 543).
    if let Some(theirs) = strict.0["header"]["dataVersion"].as_str() {
        if version(theirs).zip(version(DATA_VERSION)).is_some_and(|(theirs, ours)| theirs > ours) {
            return Err(format!("{NEWER} ({}; this one reads {DATA_VERSION}): open it with that version. Nothing was changed", theirs.trim()));
        }
    }
    let list_gone = strict.0["schemas"].as_object().is_none_or(Map::is_empty);
    let root: FileRoot = serde_json::from_value(strict.0).map_err(|e| format!("not a job file: {}", plainly(&e.to_string())))?;
    if root.data.is_empty() {
        return Err("the file has no elements".into());
    }
    let mut seen = BTreeSet::new();
    for entry in &root.data {
        if entry.path.trim().is_empty() {
            return Err("an element has a blank path".into());
        }
        if !seen.insert(entry.path.clone()) {
            return Err(format!("{} appears twice; a job has one entry per element", entry.path));
        }
    }
    // Who is whose child, and under what name.
    let names: BTreeMap<String, String> = root.data.iter().flat_map(|e| e.children.iter().map(|(name, path)| (path.clone(), name.clone()))).collect();
    let mut parent_of: BTreeMap<String, (String, String)> = BTreeMap::new();
    for entry in &root.data {
        for (name, child) in &entry.children {
            if name.trim().is_empty() {
                return Err(format!("{} has a {} with no name", called(&entry.path, &names), kind_of_number(child)));
            }
            if !seen.contains(child) {
                return Err(format!("{} has a {}, {name:?}, that is not in the file", called(&entry.path, &names), kind_of_number(child)));
            }
            if let Some((other, _)) = parent_of.insert(child.clone(), (entry.path.clone(), name.clone())) {
                return Err(format!("{} is in two places: {} and {}", called(child, &names), called(&other, &names), called(&entry.path, &names)));
            }
        }
    }
    // The tree: the first entry is the job, it alone has no parent, and every other
    // element leads back up to it. A loop of children cut off from the job is refused.
    let top = root.data[0].path.clone();
    if parent_of.contains_key(&top) {
        return Err(format!("the first element, {top}, has to be the job and cannot be in something else"));
    }
    for entry in &root.data[1..] {
        let mut at = &entry.path;
        let mut steps = 0;
        loop {
            match parent_of.get(at) {
                Some((parent, _)) => at = parent,
                None if *at == top => break,
                None => return Err(format!("{} is in no part of the job", called(at, &names))),
            }
            steps += 1;
            if steps > root.data.len() {
                return Err(format!("{} is in a loop of children that never reaches the job", entry.path));
            }
        }
    }

    if root.shapes.len() > building::shape::MOST_SHAPES {
        return Err(format!("the file carries {} shapes; a job carries at most {}", root.shapes.len(), building::shape::MOST_SHAPES));
    }
    let mut named: BTreeSet<String> = BTreeSet::new();
    for shape in &root.shapes {
        shape.check()?;
        if !named.insert(shape.name.to_lowercase()) {
            return Err(format!("shape {:?} appears twice; a job has one shape of a name", shape.name));
        }
    }
    if root.cabinet_rules.len() > building::cabinet::MOST_RULES {
        return Err(format!("the file carries {} cabinet rules; a job carries at most {}", root.cabinet_rules.len(), building::cabinet::MOST_RULES));
    }
    let mut ruled: BTreeSet<String> = BTreeSet::new();
    for rule in &root.cabinet_rules {
        rule.check().map_err(|why| format!("cabinet rule {}: {why}", rule.code))?;
        building::shape::check_drawn_as(&root.shapes, &rule.drawn_as).map_err(|why| format!("cabinet rule {}: drawn as: {why}", rule.code))?;
        if !ruled.insert(rule.code.clone()) {
            return Err(format!("cabinet rule {:?} appears twice; a job has one rule for a code", rule.code));
        }
    }
    let mut job = Job { header: root.header, world: bevy_ecs::world::World::new(), order: Vec::new(), imports: root.imports, schemas: root.schemas, extra: root.extra, shapes: root.shapes, cabinet_rules: root.cabinet_rules, found: std::collections::HashMap::new() };
    for k in KNOWN_KEYS {
        // Ours are rewritten on save; do not keep a stale copy.
        if job.schemas.get(k) == Some(&json!({ "value": { "dataType": if k == K_CLASS { "String" } else { "Object" } } })) {
            job.schemas.remove(k);
        }
    }
    let mut file_measures: BTreeMap<String, Measure> = BTreeMap::new();
    let mut file_line_quantities: BTreeMap<String, LineQuantities> = BTreeMap::new();
    let mut file_priced: BTreeMap<String, Priced> = BTreeMap::new();
    // The things whose allowance does not say what carries it: a job saved before call 462.
    let mut no_choice: BTreeSet<String> = BTreeSet::new();
    let mut averages: Vec<String> = Vec::new();
    let mut file_solve: BTreeMap<String, SolveState> = BTreeMap::new();

    for (i, entry) in root.data.into_iter().enumerate() {
        let path = entry.path.clone();
        let (parent, name) = match parent_of.get(&path) {
            Some((p, n)) => (Some(p.clone()), n.clone()),
            None => (None, path.clone()),
        };
        let mut attributes = entry.attributes;
        let kind: Kind = match attributes.remove(K_CLASS) {
            Some(v) => parse(&path, K_CLASS, v)?,
            None => return Err(format!("{path} has no {K_CLASS}; every element says what it is")),
        };
        if (kind == Kind::Job) != (i == 0) {
            return Err(if i == 0 { format!("the first element, {path}, has to be the job; it is {kind:#}") } else { format!("{path} is a second job element; a file holds one job") });
        }
        if (i == 0) != attributes.contains_key(K_JOB) {
            return Err(if i == 0 { format!("the job element {path} must carry {K_JOB}") } else { format!("{path} carries {K_JOB}; only the job element does") });
        }
        let called = name.clone();
        let node = Node { path: path.clone(), name, parent, inherits: entry.inherits, extra: entry.extra };
        let id = job.world.spawn((node, kind)).id();
        job.order.push(id);
        let mut foreign = BTreeMap::new();
        for (k, v) in attributes {
            let mut ent = job.world.entity_mut(id);
            match k.as_str() {
                K_JOB => {
                    let c: JobInfo = parse(&path, &k, v)?;
                    check::job_info(&path, &c)?;
                    ent.insert(c);
                }
                K_CREW_RATES => {
                    let c: CrewRates = parse(&path, &k, v)?;
                    crews::check_rates(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_MOUNTING => {
                    let c: MountingHeights = parse(&path, &k, v)?;
                    crate::tables::check_mounting(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_PRICED_AS => {
                    let c: PricedAs = parse(&path, &k, v)?;
                    check_priced_as(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_OUTLINE => {
                    let c: Outline = parse(&path, &k, v)?;
                    check::outline(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_PITCH => {
                    let c: Pitch = parse(&path, &k, v)?;
                    check::pitch(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_WORK => {
                    let c: Work = parse(&path, &k, v)?;
                    check::work(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_MEASURED_ON => {
                    let c: MeasuredOn = parse(&path, &k, v)?;
                    crate::measured::check(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_HIDDEN => {
                    let c: Hidden = parse(&path, &k, v)?;
                    check::hidden(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_TAPER => {
                    let c: Taper = parse(&path, &k, v)?;
                    check::taper(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_RUN => {
                    let c: Run = parse(&path, &k, v)?;
                    check::run(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_HEIGHT => {
                    let c: Height = parse(&path, &k, v)?;
                    check::height(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_CONDITION => {
                    let c: Condition = parse(&path, &k, v)?;
                    check::condition(&path, &c)?;
                    ent.insert(c);
                }
                K_COST => {
                    let c: Cost = parse(&path, &k, v)?;
                    check::cost(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_MATERIAL => {
                    let c: MadeOf = parse(&path, &k, v)?;
                    check::made_of(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_SUPPLY => {
                    let mut c: Supply = parse(&path, &k, v)?;
                    c.tidy();
                    // An average an earlier version held for prices by size (call 533): it stands as it was, and is said the once.
                    let mut averaged = false;
                    for v in std::iter::once(&mut c.price).chain(c.quotes.values_mut()) {
                        if let Some(at) = v.source.find("; the average of ").filter(|at| v.source[*at..].contains(" sizes, carried by quantity")) {
                            let rest = v.source[at..].replacen("the average of ", "", 1).replacen("sizes, carried by quantity", crate::tables::WAS_AVERAGED, 1);
                            v.source.replace_range(at.., &rest);
                            averaged = true;
                        }
                    }
                    if averaged {
                        averages.push(path.clone());
                    }
                    check::supply(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_MARKUP => {
                    let c: Markup = parse(&path, &k, v)?;
                    check::markup(&path, kind, &c)?;
                    ent.insert(c);
                }
                crate::tables::K_PRIOR => {
                    let c: crate::tables::Prior = parse(&path, &k, v)?;
                    crate::tables::check_prior(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_BID => {
                    let c: Bid = parse(&path, &k, v)?;
                    check::bid(&path, kind, &c)?;
                    ent.insert(c);
                }
                crate::plans::K_DRAWING => {
                    let c: crate::plans::Drawing = parse(&path, &k, v)?;
                    crate::plans::check(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_SCHEDULE => {
                    let c: WorkCode = parse(&path, &k, v)?;
                    check::work_code(&path, &c)?;
                    ent.insert(c);
                }
                K_FOOTPRINT => {
                    let c: Footprint = parse(&path, &k, v)?;
                    check::footprint(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_SOLVE => {
                    // Worked out, like a measure: read only to see whether it still holds.
                    let c: SolveState = parse(&path, &k, v)?;
                    file_solve.insert(path.clone(), c);
                }
                K_SOLVED => {
                    let c: Solved = parse(&path, &k, v)?;
                    check::solved(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_RECIPE => {
                    let c: Recipe = parse(&path, &k, v)?;
                    check::recipe(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_LEVEL => {
                    let c: Level = parse(&path, &k, v)?;
                    building::check_level(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_WALL => {
                    let c: Wall = parse(&path, &k, v)?;
                    building::check_wall(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_OPENING => {
                    let c: Opening = parse(&path, &k, v)?;
                    building::check_opening(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_FLOOR => {
                    let c: Floor = parse(&path, &k, v)?;
                    building::check_floor(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_WALL_TYPE => {
                    let c: WallType = parse(&path, &k, v)?;
                    building::check_wall_type(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_FLOOR_TYPE => {
                    let c: FloorType = parse(&path, &k, v)?;
                    building::check_floor_type(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_OPENING_TYPE => {
                    let c: OpeningType = parse(&path, &k, v)?;
                    building::check_opening_type(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_ITEM => {
                    let c: Item = parse(&path, &k, v)?;
                    building::check_item(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_ITEM_CONNECTIONS => {
                    let c: ItemConnections = parse(&path, &k, v)?;
                    if kind != Kind::Type {
                        return Err(format!("{path}: {kind:#} cannot carry where an item connects; only an item can"));
                    }
                    building::connections::check_item_connections(&called, &c)?;
                    ent.insert(c);
                }
                K_SEGMENT => {
                    let c: Segment = parse(&path, &k, v)?;
                    building::check_segment(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_SEGMENT_TYPE => {
                    let c: SegmentType = parse(&path, &k, v)?;
                    building::check_segment_type(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_FITTING => {
                    let c: Fitting = parse(&path, &k, v)?;
                    building::check_fitting(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_ROOM => {
                    let c: Room = parse(&path, &k, v)?;
                    building::check_room(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_ROOM_LINE => {
                    let c: RoomLine = parse(&path, &k, v)?;
                    building::check_room_line(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_CONNECTORS => {
                    let c: Connectors = parse(&path, &k, v)?;
                    building::check_connectors(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_PLACED => {
                    let c: Placed = parse(&path, &k, v)?;
                    building::check_placed(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_COLUMN => {
                    let c: Stood = parse(&path, &k, v)?;
                    building::check_column(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_JOISTS_SPAN => {
                    let c: JoistsSpan = parse(&path, &k, v)?;
                    building::check_joists_span(&path, kind, &c)?;
                    ent.insert(c);
                }
                building::K_FLOOR_EDGE => {
                    let c: building::FloorEdge = parse(&path, &k, v)?;
                    building::check_floor_edge(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_JOISTS_BEAR => {
                    let c: JoistsBear = parse(&path, &k, v)?;
                    building::check_joists_bear(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_SYSTEM => {
                    let c: SystemInfo = parse(&path, &k, v)?;
                    building::check_system(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_IN_SYSTEM => {
                    let c: InSystem = parse(&path, &k, v)?;
                    building::check_in_system(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_MEASURE => {
                    file_measures.insert(path.clone(), parse(&path, &k, v)?);
                }
                K_LINE_QUANTITIES => {
                    file_line_quantities.insert(path.clone(), parse(&path, &k, v)?);
                }
                K_ALLOWANCE => {
                    if v.get("carry").is_none() {
                        no_choice.insert(path.clone());
                    }
                    let c: Allowance = parse(&path, &k, v)?;
                    check::allowance(&path, kind, &c)?;
                    ent.insert(c);
                }
                K_PRICED => {
                    // Worked out, like a measure: read only to see whether it still holds.
                    file_priced.insert(path.clone(), parse(&path, &k, v)?);
                }
                _ if near_miss(&k).is_some() => {
                    let near = near_miss(&k).unwrap_or(K_CLASS);
                    return Err(format!(
                        "{path} carries {k:?}, which is not one of this program's components but is spelled like one (did you mean {near:?}?); a value under a key the program does not read would sit in the file unused"
                    ));
                }
                _ => {
                    foreign.insert(k, v);
                }
            }
        }
        if !foreign.is_empty() {
            job.world.entity_mut(id).insert(Foreign(foreign));
        }
        if kind == Kind::Condition && job.world.get::<Recipe>(id).is_none() {
            return Err(format!("{path} is an assembly with no {K_RECIPE}; an assembly is its lines"));
        }
    }

    building::check_whole(&mut job)?;
    check::bids(&mut job)?;

    // An item is drawn as a shape the job has, or one the program has, or as its box: one
    // that names a shape that is nowhere is refused, naming it (call 198, point 4).
    {
        let mut q = job.world.query::<(&Node, &Item)>();
        for (node, item) in q.iter(&job.world) {
            if let Some(said) = &item.form {
                building::shape::check_drawn_as(&job.shapes, said).map_err(|why| format!("{} item: drawn as: {why}", node.path))?;
            }
        }
    }

    // The path counter has to be past every number already in use.
    let root_id = job.root();
    let next_id = job.world.get::<JobInfo>(root_id).map(|j| j.next_id).unwrap_or(0);
    for path in &seen {
        let digits = path.rsplit('-').next().unwrap_or("");
        if let Ok(n) = digits.parse::<u32>() {
            if n >= next_id {
                return Err(format!("the job's next_id is {next_id}, but {path} already uses {n}; next_id has to be higher than every path number in use"));
            }
        }
    }

    // What was solved from a footprint is never trusted from the file either. Every such
    // roof is solved again; what the file held for its planes and lines is compared with
    // what the footprint gives now, and a roof whose footprint can no longer be solved
    // does not keep the planes of an earlier solve as if they still stood.
    let solved_now = |job: &mut Job| -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let mut q = job.world.query::<(&Node, Option<&Solved>, Option<&Outline>, Option<&Pitch>, Option<&Run>)>();
        for (node, solved, outline, pitch, run) in q.iter(&job.world) {
            if solved.is_some() {
                out.insert(node.path.clone(), format!("{:?}", (&node.name, solved, outline, pitch, run)));
            }
        }
        out
    };
    let solved_before = solved_now(&mut job);
    crate::solve::solve_all(&mut job);
    let solved_after = solved_now(&mut job);
    let mut report = LoadReport { list_gone, ..LoadReport::default() };
    for path in solved_before.keys().chain(solved_after.keys()) {
        if solved_before.get(path) != solved_after.get(path) && !report.stale.contains(path) {
            report.stale.push(path.clone());
        }
    }
    {
        let mut q = job.world.query::<(&Node, Option<&SolveState>)>();
        for (node, state) in q.iter(&job.world) {
            let then = file_solve.remove(&node.path);
            if then.as_ref() != state && !report.stale.contains(&node.path) {
                report.stale.push(node.path.clone());
            }
        }
    }

    // Measures are never trusted from the file. Work them out again and compare.
    job.derive();
    let mut q = job.world.query::<(&Node, Option<&Measure>, Option<&LineQuantities>, Option<&Priced>)>();
    for (node, measure, line_quantities, priced) in q.iter(&job.world) {
        let mut now = measure.cloned().unwrap_or_default();
        let then = file_measures.remove(&node.path).unwrap_or_default();
        // A job saved before a wall's faces were figured (call 464) has none of them: that is no disagreement with what is drawn.
        for name in FACE_FIGURES {
            if !then.0.contains_key(name) {
                now.0.remove(name);
            }
        }
        let now_lq = line_quantities.cloned().unwrap_or_default();
        let then_lq = file_line_quantities.remove(&node.path).unwrap_or_default();
        let now_p = priced.cloned().unwrap_or_default();
        let then_p = file_priced.remove(&node.path).unwrap_or_default();
        if (now != then || now_lq != then_lq || now_p != then_p) && !report.stale.contains(&node.path) {
            report.stale.push(node.path.clone());
        }
    }
    report.stale.sort();
    report.averages = averages.iter().filter_map(|p| { let e = job.find(p)?; job.world.get::<Node>(e).map(|n| n.name.clone()) }).collect();
    // An allowance saved before the estimator chose what carries it (call 462): where every
    // line of its thing that is on had a figure the lines carried it, and still do.
    for &e in &job.order.clone() {
        let Some(node) = job.world.get::<Node>(e).filter(|n| no_choice.contains(&n.path)) else { continue };
        let (path, name) = (node.path.clone(), node.name.clone());
        if job.world.get::<Priced>(e).and_then(|p| p.0.get("detail")).is_some_and(|d| d.value.is_some()) {
            if let Some(mut a) = job.world.get::<Allowance>(e).cloned() {
                a.carry = crate::components::Carry::Lines;
                job.put(&path, a)?;
                report.carried_by_lines.push(name);
            }
        }
    }
    Ok((job, report))
}

/// One of this program's keys that `key` is a mistyping of, if it is one. Two ways:
/// the key is under our prefix, however the prefix and its colons are spelled (`PL::`,
/// `pl:`, ` pl ::`, `pl;;`), and is not one of our components; or its prefix is one
/// letter off ours (`pI::`, `p1::`) and the rest is exactly one of our names. Another
/// program's key (`ex::cost`, `ifc::class`) is neither, and is kept.
fn near_miss(key: &str) -> Option<&'static str> {
    let squeezed: String = key.chars().filter(|c| !c.is_whitespace()).flat_map(|c| c.to_lowercase()).map(|c| if matches!(c, ';' | '\u{FF1A}' | '\u{FF1B}') { ':' } else { c }).collect();
    if KNOWN_KEYS.contains(&key) {
        return None;
    }
    let (prefix, rest) = squeezed.split_once(':')?;
    let name = rest.trim_start_matches(':');
    let nearest = |name: &str| {
        // The known key whose name is fewest edits from this one.
        KNOWN_KEYS.iter().copied().min_by_key(|known| {
            let k: Vec<char> = known.trim_start_matches("pl::").chars().collect();
            let mut row: Vec<usize> = (0..=k.len()).collect();
            for (i, a) in name.chars().enumerate() {
                let mut prev = row[0];
                row[0] = i + 1;
                for (j, b) in k.iter().enumerate() {
                    let cost = if a == *b { prev } else { prev + 1 };
                    prev = row[j + 1];
                    row[j + 1] = cost.min(row[j] + 1).min(prev + 1);
                }
            }
            row[k.len()]
        })
    };
    if prefix == "pl" {
        return nearest(name);
    }
    let one_off = prefix.chars().count() == 2 && prefix.chars().zip("pl".chars()).filter(|(a, b)| a != b).count() == 1 && prefix.starts_with('p');
    if one_off && KNOWN_KEYS.iter().any(|known| known.trim_start_matches("pl::") == name) {
        return nearest(name);
    }
    None
}

/// JSON read strictly: the same key twice in one object is an error, anywhere in the
/// file. Left alone, the parser would keep the last one and drop the other without a word.
struct Strict(Value);

impl<'de> Deserialize<'de> for Strict {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(StrictVisitor).map(Strict)
    }
}

struct StrictVisitor;

impl<'de> Visitor<'de> for StrictVisitor {
    type Value = Value;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("JSON")
    }
    fn visit_bool<E>(self, v: bool) -> Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E>(self, v: i64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_u64<E>(self, v: u64) -> Result<Value, E> {
        Ok(Value::from(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Value, E> {
        serde_json::Number::from_f64(v).map(Value::Number).ok_or_else(|| E::custom("a number is not finite"))
    }
    fn visit_str<E>(self, v: &str) -> Result<Value, E> {
        Ok(Value::String(v.to_string()))
    }
    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut out = Vec::new();
        while let Some(item) = seq.next_element::<Strict>()? {
            out.push(item.0);
        }
        Ok(Value::Array(out))
    }
    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut out = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if out.contains_key(&key) {
                return Err(de::Error::custom(format!("the key {key:?} appears twice in one object; one of them would be lost")));
            }
            let value = map.next_value::<Strict>()?;
            out.insert(key, value.0);
        }
        Ok(Value::Object(out))
    }
}

/// JSON laid out for reading: one key per line, but a list of plain numbers (a point, a
/// row of points) stays on one line, so an outline reads as a row of coordinates.
fn write_pretty(v: &Value, depth: usize, out: &mut String) {
    match v {
        Value::Object(map) => write_object(map, depth, out),
        Value::Array(items) => {
            if items.is_empty() {
                out.push_str("[]");
            } else if items.iter().all(is_flat) {
                out.push_str(&serde_json::to_string(v).expect("values serialise").replace(',', ", "));
            } else {
                out.push_str("[\n");
                for (i, item) in items.iter().enumerate() {
                    indent(depth + 1, out);
                    write_pretty(item, depth + 1, out);
                    out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
                }
                indent(depth, out);
                out.push(']');
            }
        }
        other => out.push_str(&serde_json::to_string(other).expect("values serialise")),
    }
}

fn write_object(map: &Map<String, Value>, depth: usize, out: &mut String) {
    if map.is_empty() {
        out.push_str("{}");
        return;
    }
    out.push_str("{\n");
    let n = map.len();
    for (i, (k, v)) in map.iter().enumerate() {
        indent(depth + 1, out);
        out.push_str(&serde_json::to_string(k).expect("keys serialise"));
        out.push_str(": ");
        write_pretty(v, depth + 1, out);
        out.push_str(if i + 1 < n { ",\n" } else { "\n" });
    }
    indent(depth, out);
    out.push('}');
}

/// A number, or a list of numbers, or a list of those: something that reads fine on one line.
fn is_flat(v: &Value) -> bool {
    match v {
        Value::Number(_) => true,
        Value::Array(a) => a.iter().all(|x| x.is_number()),
        _ => false,
    }
}

fn indent(depth: usize, out: &mut String) {
    for _ in 0..depth {
        out.push_str("  ");
    }
}
