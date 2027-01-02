//! The field sheet (call 234): the verify-in-field list as a sheet to fill on site, and the
//! measurements brought back by file.
//!
//! Out: a row for each VALUE to measure (not for each question: "check its size" is a
//! width, a depth and a height), by the dollars riding on its question, each with a
//! reference of its own that names one value of one thing, what the job has for it now and
//! how sure, and blanks: As found, Measured by, On.
//!
//! In: each row with something As found puts that value Known by the very functions a typed
//! measurement goes through (`editing::measure`, `editing::measure_on_line`); nothing about
//! what follows is worked out here. Every row is tried, in order, on a copy of the job; the
//! ones that read are put on the job itself, and each that does not is named by its row and
//! nothing is taken from it (call 461 point 4). When no row reads, the job is as it was.
//!
//! Words that are not a measurement ("24 x 30", "Different unit, 4 ton", "not as drawn") are
//! the field's note: they are kept in the value's source, its figure and how sure it is stay
//! as they were, and the list to verify goes on asking for it with the note beside it.
//!
//! Ours. BIMCraft has no field sheet and no certainty on a value to bring back (a survey of
//! its crates for a field sheet, a punch list or a measured value finds nothing to port).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::building::clash;
use crate::names_out::Names;
use crate::found_other::{no_name, take_it_out, NoName, NOT_SAID};
use crate::editing::{self, measure::AGREE_FT, taped::{OutsideFace, PLACE}, Reading};
use crate::value::Status;
use crate::{file, units, view, vif, Cost, Job, Justify, P2};

/// The headings of the sheet, in the order it is written. A sheet read back is read by these
/// headings, not by where its columns lie.
pub const HEADINGS: [&str; 10] = ["Location", "Item", "What to measure", "The job has", "How sure", "Cost impact", "As found", "Measured by", "On", "Reference"];

/// A roof's eave height, as the screen names the value.
const EAVE: &str = "eave height";

/// What a row says to write when the thing is not as drawn.
const NOT_AS_DRAWN: &str = "If it is not as drawn, write not as drawn and what is there.";

/// One value to measure.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub where_said: String,
    pub what: String,
    pub to_do: String,
    /// The value as the job holds it when the sheet goes out, as a man with a tape reads it (`told`).
    pub had: String,
    /// How sure it is then: Assumed or Unknown.
    pub how_sure: Status,
    /// What rides on the question the value belongs to; None when nothing priced does.
    pub dollars: Option<f64>,
    /// Why what rides on it is not worked out, where it is not and there may be some (call 533).
    pub not_worked: Option<String>,
    /// Which value of which thing, by the thing's number: `1 level height`, or for a quantity typed on a line
    /// `1 "Drywall" measured`. (A sheet written before call 464 has the thing's path in place of its number, and is
    /// read back the same.)
    pub reference: String,
}

/// Something of the list that is not a row, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub where_said: String,
    pub what: String,
    pub why: String,
    /// True when the whole question has no row; false for one value of a question that has others.
    pub whole: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    pub rows: Vec<Row>,
    pub left: Vec<Left>,
    /// How many questions the list has.
    pub questions: usize,
}

impl Sheet {
    /// How many questions are on no row.
    pub fn questions_without_rows(&self) -> usize {
        self.left.iter().filter(|l| l.whole).count()
    }

    /// What is on the list and has nothing on it to measure, said once the sheet is written: None where every question has its rows
    /// and nothing of any is left out (call 533).
    pub fn left_said(&self) -> Option<String> {
        if self.left.is_empty() {
            return None;
        }
        let head = match self.questions_without_rows() {
            0 => "To look at, not measured:".to_string(),
            n => format!("{n} of the {} {} nothing to measure; the sheet says why below its rows:", view::so_many(self.questions, "question"), if n == 1 { "has" } else { "have" }),
        };
        Some(std::iter::once(head).chain(self.left.iter().map(|l| format!("  {}: {}", l.what, l.why))).collect::<Vec<_>>().join("\n"))
    }

    /// What is written out: the headings, a row for each value, then a note for what is not a row
    /// (its Reference is empty, so it is never read back as a measurement).
    pub fn table(&self) -> Vec<Vec<String>> {
        let mut out = vec![HEADINGS.iter().map(|h| h.to_string()).collect::<Vec<_>>()];
        for r in &self.rows {
            out.push(vec![
                r.where_said.clone(),
                r.what.clone(),
                r.to_do.clone(),
                r.had.clone(),
                status_said(r.how_sure).to_string(),
                r.dollars.map(view::money).unwrap_or_else(|| r.not_worked.as_ref().map_or_else(|| "no dollars".to_string(), |why| format!("not worked out: {why}"))),
                String::new(),
                String::new(),
                String::new(),
                r.reference.clone(),
            ]);
        }
        for l in &self.left {
            out.push(vec![l.where_said.clone(), l.what.clone(), format!("Not a row: {}", l.why), String::new(), String::new(), String::new(), String::new(), String::new(), String::new(), String::new()]);
        }
        out
    }
}

fn status_said(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

/// Which value of which thing a reference names.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    Value { path: String, label: String },
    Line { path: String, line: String, name: String },
}

impl Target {
    fn path(&self) -> &str {
        match self {
            Target::Value { path, .. } | Target::Line { path, .. } => path,
        }
    }

    /// Whether it is where an opening is in its wall.
    fn is_place(&self) -> bool {
        matches!(self, Target::Value { label, .. } if label == PLACE)
    }
}

fn reference_of(t: &Target, names: &Names) -> String {
    let path = names.number(t.path());
    match t {
        Target::Value { label, .. } => format!("{path} {label}"),
        Target::Line { line, name, .. } => format!("{path} \"{line}\" {name}"),
    }
}

fn parse_reference(text: &str, names: &Names) -> Result<Target, String> {
    let text = text.trim();
    let bad = || format!("{text:?} is not a reference this program wrote (a thing, then the value: 1 level height)");
    let (path, rest) = text.split_once(' ').ok_or_else(bad)?;
    let rest = rest.trim();
    if path.is_empty() || rest.is_empty() {
        return Err(bad());
    }
    let path = names.path(path);
    if let Some(inner) = rest.strip_prefix('"') {
        let end = inner.rfind("\" ").ok_or_else(bad)?;
        let (line, name) = (&inner[..end], inner[end + 2..].trim());
        if name.is_empty() {
            return Err(bad());
        }
        return Ok(Target::Line { path, line: line.to_string(), name: name.to_string() });
    }
    Ok(Target::Value { path, label: rest.to_string() })
}

/// What the job holds for one value now.
#[derive(Clone, Debug)]
struct Has {
    text: String,
    /// The same as a man with a tape reads it, where the screen's words are points on the plan (`told`).
    told: String,
    /// The same as sheets before contract 538A had it, where it was other: a wall's line, a door's place along it.
    before: String,
    status: Status,
    source: String,
    /// The figure, in feet for a length and in its own unit for a quantity typed on a line.
    figure: Option<f64>,
    unit: String,
}

/// The values of every element as the screen has them, by thing and name, and where each lies in the job's own order.
/// Last, the walls read at their outside face.
struct Values(BTreeMap<(String, String), view::Row>, BTreeMap<String, usize>, BTreeMap<(String, String), usize>, HashMap<String, OutsideFace>);

impl Values {
    fn of(job: &mut Job) -> Values {
        let mut m = BTreeMap::new();
        let (mut things, mut places) = (BTreeMap::new(), BTreeMap::new());
        for (i, el) in view::elements(job).into_iter().enumerate() {
            things.insert(el.path.clone(), i);
            for (j, r) in el.rows.into_iter().filter(|r| !r.derived).enumerate() {
                places.insert((el.path.clone(), r.label.clone()), j);
                m.insert((el.path.clone(), r.label.clone()), r);
            }
        }
        Values(m, things, places, editing::taped::outside_faces(job))
    }

    /// Where a value lies in the job's own order: the things in the order the job lists them (the levels from the bottom up, then what
    /// stands on them), a thing's values in the order the screen shows them, its cost lines after them. The floor above follows the floor
    /// below, so what a sheet measures is put on the job in this order, whatever order the sheet's rows were left in.
    fn rank(&self, job: &mut Job, t: &Target) -> (usize, usize) {
        let thing = self.1.get(t.path()).copied().unwrap_or(usize::MAX);
        match t {
            Target::Value { path, label } => (thing, self.2.get(&(path.clone(), label.clone())).copied().unwrap_or(usize::MAX)),
            Target::Line { path, line, .. } => {
                let at = job.find(path).and_then(|e| job.world.get::<Cost>(e)).and_then(|c| c.lines.iter().position(|l| &l.description == line)).unwrap_or(0);
                (thing, 1_000_000 + at)
            }
        }
    }

    fn has(&self, job: &mut Job, t: &Target) -> Option<Has> {
        match t {
            Target::Value { path, label } => {
                let r = self.0.get(&(path.clone(), label.clone()))?;
                let mut figure = units::parse_length(&r.text).ok().and_then(|(len, unit)| len.feet(unit).ok());
                if label == "wall line" {
                    // What a tape reads of a wall's line is its length, on the face it is listed by.
                    let line = job.find(path).and_then(|e| job.world.get::<crate::Wall>(e)).and_then(|w| w.line_ft());
                    figure = self.3.get(path).map(|f| f.length).or(line.map(|[a, b]| crate::geom::dist(a, b)));
                }
                if label == PLACE {
                    figure = figure.zip(editing::taped::place_from(job, path, &self.3)).map(|(along, from)| along + from.0);
                }
                let as_before = told(job, path, label, &r.text, &HashMap::new());
                Some(Has { text: r.text.clone(), told: told(job, path, label, &r.text, &self.3), before: as_before, status: r.status, source: r.basis.clone(), figure, unit: String::new() })
            }
            Target::Line { path, line, name } => {
                let e = job.find(path)?;
                let cost = job.world.get::<Cost>(e)?;
                let v = cost.lines.iter().find(|l| &l.description == line)?.inputs.get(name)?;
                let (text, figure) = match &v.value {
                    Some(len) => (units::show_length(len, &v.unit), if let units::Len::One(x) = len { Some(*x) } else { None }),
                    None => ("no figure yet".to_string(), None),
                };
                Some(Has { told: text.clone(), before: text.clone(), text, status: v.status, source: v.source.clone(), figure, unit: v.unit.clone() })
            }
        }
    }
}

impl Has {
    /// Whether this is what a sheet had for the value: in a carpenter's words, or as sheets before contract 538A or call 533 wrote it.
    fn is(&self, had: &str, names: &Names) -> bool {
        let same = |a: &str| names.said(had).split_whitespace().eq(names.said(a).split_whitespace());
        same(&self.told) || same(&self.before) || same(&self.text)
    }
}

/// A level's plan, as a place on it is said from, in feet.
#[derive(Clone, Copy)]
struct LevelPlan {
    /// The southwest and the northeast corner by the walls' center lines.
    low: P2,
    high: P2,
    /// The southwest corner outside, at the walls' faces: where a tape is hooked.
    corner: P2,
}

/// The plan of a level by its walls. None where no walls go round one.
fn plan_of(job: &mut Job, level: &str) -> Option<LevelPlan> {
    let mut q = job.world.query::<(&crate::Node, &crate::Kind, &crate::Wall)>();
    let walls: Vec<([P2; 2], Option<String>)> = q.iter(&job.world).filter(|(n, k, _)| **k == crate::Kind::Wall && n.parent.as_deref() == Some(level)).filter_map(|(_, _, w)| Some((w.line_ft()?, w.type_name.value.clone()))).collect();
    let [low, high] = around(&walls.iter().flat_map(|w| w.0).collect::<Vec<_>>())?;
    if high[0] - low[0] <= NEAR || high[1] - low[1] <= NEAR {
        return None;
    }
    let mut corner = low;
    for (line, of) in walls {
        let half = of.and_then(|t| job.find(&t)).and_then(|e| job.world.get::<crate::WallType>(e)).and_then(|t| t.thickness.feet()).unwrap_or(0.0) / 2.0;
        for i in (0..2).filter(|&i| (line[0][i] - line[1][i]).abs() <= NEAR) {
            corner[i] = corner[i].min(line[0][i] - half);
        }
    }
    Some(LevelPlan { low, high, corner })
}

/// The least and the greatest of these points each way.
fn around(points: &[P2]) -> Option<[P2; 2]> {
    let first = *points.first()?;
    Some(points.iter().fold([first, first], |[l, h], p| [[l[0].min(p[0]), l[1].min(p[1])], [h[0].max(p[0]), h[1].max(p[1])]]))
}

/// As near as a place on the plan is said, in feet: half an inch.
const NEAR: f64 = 1.0 / 24.0;

/// How far one way and the other: "3 ft east and 2 ft north".
fn off(at: P2, from: P2) -> String {
    let one = |by: f64, plus: &str, minus: &str| format!("{} {}", units::length_said(by.abs()), if by < 0.0 { minus } else { plus });
    format!("{} and {}", one(at[0] - from[0], "east", "west"), one(at[1] - from[1], "north", "south"))
}

/// A line on the plan by its length and where it is (call 533). One along an outside edge of its level is that side's: "south wall,
/// 32 ft on its outside face, 23 ft 6 in on center from the north wall". Any other, by the end nearer the southwest corner.
/// `outside` is how long its outside face is, where a wall is read by it.
fn line_told(line: [P2; 2], plan: Option<LevelPlan>, wall: bool, outside: Option<f64>) -> String {
    let long = outside.map_or_else(|| units::length_said(crate::geom::dist(line[0], line[1])), |x| format!("{} on its outside face", units::length_said(x)));
    let across = |i: usize| (line[0][i] - line[1][i]).abs() <= NEAR;
    let (way, run) = match (across(1), across(0)) {
        (true, _) => ("east and west", 0),
        (_, true) => ("north and south", 1),
        _ => ("at an angle", 2),
    };
    let Some(LevelPlan { low, high, corner }) = plan else { return format!("runs {way}, {long}") };
    if run == 2 {
        return format!("runs at an angle, {long}, from {} to {} of the outside southwest corner", off(line[0], corner), off(line[1], corner));
    }
    let other = 1 - run;
    let (at, from) = (line[0][other], line[0][run].min(line[1][run]));
    let names = [["south", "north"], ["west", "east"]][run];
    let side = if (at - low[other]).abs() <= NEAR { Some(0) } else if (at - high[other]).abs() <= NEAR { Some(1) } else { None };
    let end = ["west", "south"][run];
    match side.filter(|_| wall) {
        Some(side) => {
            let along = if from - low[run] > NEAR { format!(", its {end} end {} from the {end} wall", units::length_said(from - low[run])) } else { String::new() };
            format!("{} wall, {long}, {} on center from the {} wall{along}", names[side], units::length_said(high[other] - low[other]), names[1 - side])
        }
        None => format!("runs {way}, {long}, its {end} end {} of the outside southwest corner", off(if run == 0 { [from, at] } else { [at, from] }, corner)),
    }
}

/// An outline by its size: "34 ft by 26 ft", and one that is no rectangle by how far it goes each way and what it covers.
fn outline_told(ring: &[P2]) -> Option<String> {
    let [low, high] = around(ring)?;
    let (wide, deep) = (high[0] - low[0], high[1] - low[1]);
    let size = format!("{} by {}", units::length_said(wide), units::length_said(deep));
    let area = crate::geom::plan_area(ring).abs();
    Some(if (area - wide * deep).abs() <= 0.5 { size } else { format!("{size} overall, {} sides, {} SF on plan", ring.len(), view::figure(area, 0)) })
}

/// What the job has for a value, as a man with a tape reads it (call 533): a line by its length and where it is, an outline by its size,
/// a pitch as 6:12, a place from the outside southwest corner of its level's walls. Any other is as the screen has it.
fn told(job: &mut Job, path: &str, label: &str, text: &str, outside: &HashMap<String, OutsideFace>) -> String {
    let as_it_is = || text.to_string();
    if let Some(rise) = text.strip_suffix(" in/12") {
        return format!("{rise}:12");
    }
    let Some(e) = job.find(path) else { return as_it_is() };
    let level = job.world.get::<crate::Node>(e).and_then(|n| n.parent.clone()).unwrap_or_default();
    match label {
        "wall line" | "footing line" | "line" | "line on the plan" => {
            let w = &job.world;
            let line = w.get::<crate::Wall>(e).and_then(|w| w.line_ft()).or_else(|| w.get::<crate::RoomLine>(e).and_then(|l| l.line_ft())).or_else(|| w.get::<crate::Segment>(e).and_then(|s| s.line_ft()));
            let Some(line) = line else { return as_it_is() };
            let plan = plan_of(job, &level);
            line_told(line, plan, label == "wall line", outside.get(path).filter(|_| label == "wall line").map(|f| f.length))
        }
        PLACE if outside.contains_key(&level) => match (job.world.get::<crate::Opening>(e).and_then(|o| o.offset.feet()), editing::taped::place_from(job, path, outside)) {
            (Some(along), Some((before, _))) => units::length_said(along + before),
            _ => as_it_is(),
        },
        "footprint" => job.world.get::<crate::components::Footprint>(e).and_then(|f| f.points_ft()).and_then(|r| outline_told(&r)).unwrap_or_else(as_it_is),
        "boundary" => job.world.get::<crate::Floor>(e).and_then(|f| f.boundary_ft()).and_then(|r| outline_told(&r)).unwrap_or_else(as_it_is),
        "a point inside it" | "position" => {
            let w = &job.world;
            let at = w.get::<crate::Room>(e).and_then(|r| r.point_ft()).or_else(|| w.get::<crate::Placed>(e).and_then(|p| p.at_ft())).or_else(|| w.get::<crate::Stood>(e).and_then(|s| s.at_ft()));
            match (at, plan_of(job, &level)) {
                (Some(at), Some(plan)) => format!("{} of the outside southwest corner", off(at, plan.corner)),
                _ => as_it_is(),
            }
        }
        _ => as_it_is(),
    }
}

/// How a note of the field's begins in a value's source, and how it ends. A note has no "; " in it: what follows a floor
/// or an item is told by a source with none (`editing::measure`).
const NOTE: &str = "[the field says ";

/// What the field wrote, on one line and with nothing in it that would end the note.
fn plain_words(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ").replace('[', "(").replace(']', ")").replace(';', ",")
}

/// The source with the field's words put to it, once however often the same words come in.
pub(crate) fn with_note(source: &str, words: &str, from: &str) -> String {
    let begins = format!("{NOTE}\"{}\" (", plain_words(words));
    if source.contains(&begins) {
        return source.to_string();
    }
    format!("{source} {begins}{})]", plain_words(from))
}

/// The field's notes in a value's source, each as a sentence about that value (`label` as the screen names it).
pub(crate) fn notes_said(label: &str, source: &str) -> Vec<String> {
    source.split(NOTE).skip(1).filter_map(|rest| rest.split_once(']')).map(|(note, _)| format!("On {}, the field says {note}.", vif::to_do_word(label))).collect()
}

/// Whether a value is the line of its walls a floor is measured to.
fn is_edge(kind: crate::Kind, label: &str) -> bool {
    kind == crate::Kind::Floor && label == "edge"
}

/// The sheet for a job: its verify-in-field list, a row for each value a tape or a laser can answer.
pub fn make(job: &mut Job) -> Sheet {
    let list = vif::vif(job);
    let values = Values::of(job);
    let names = Names::of(job);
    let mut rows = Vec::new();
    let mut left = Vec::new();
    for q in &list.questions {
        let (where_said, what) = (q.where_whole(), q.thing());
        if let Some(c) = &q.clash {
            let why = if c.joists.is_some() {
                "a run through a floor's joists is a hole in each: which way the joists run is looked at, and there is no length to type for it"
            } else if c.through {
                "a penetration is a hole to cut, and where it is is looked at: there is no length to type for it"
            } else if c.door_way.is_some() {
                "a thing in a door's way is settled by measuring where either one is: each has a row of its own where it has a value to measure"
            } else {
                "a hard clash is settled by measuring either one: each has a row of its own where it has a value to measure"
            };
            left.push(Left { where_said, what, why: why.to_string(), whole: true });
            continue;
        }
        if q.in_the_way.is_some() {
            left.push(Left { where_said, what, why: "what to do about a thing in the way of a wall that comes down (cap it, reroute it or take it out) is decided, not measured".to_string(), whole: true });
            continue;
        }
        if q.only_to_price() {
            left.push(Left { where_said, what, why: format!("{} It is priced in the office, not measured", q.also.join(" ")), whole: true });
            continue;
        }
        // A roof that does not meet its walls is settled by the eave's height: a line to write it on (call 499).
        if let Some(off) = &q.eave_off {
            let target = Target::Value { path: q.path.clone(), label: EAVE.to_string() };
            let Some(has) = values.has(job, &target) else {
                left.push(Left { where_said, what, why: format!("{}: the job has no eave height to measure", off.said()), whole: true });
                continue;
            };
            let drawn = off.said();
            let ask = format!("Eave height, {what}: ____ (drawn {})", drawn.strip_prefix(crate::building::ROOF_OFF).unwrap_or(&drawn));
            let to_do = std::iter::once(ask).chain(notes_said(EAVE, &has.source)).collect::<Vec<_>>().join(" ");
            let row = Row { where_said, what, to_do: names.said(&to_do), had: names.said(&has.told), how_sure: has.status, dollars: q.dollars, not_worked: q.not_worked_said(), reference: reference_of(&target, &names) };
            // One row for one value: in place of the one the roof's own question has for it.
            match rows.iter().position(|r: &Row| r.reference == row.reference) {
                Some(at) => rows[at] = row,
                None => rows.push(row),
            }
            continue;
        }
        let e = job.find(&q.path);
        let lines: Vec<crate::CostLine> = e.and_then(|e| job.world.get::<Cost>(e)).map(|c| c.lines.clone()).unwrap_or_default();
        let mut made = 0;
        let mut not_rows: Vec<String> = Vec::new();
        for (label, _, length) in &q.values {
            // A quantity typed on a cost line: measured with the line and the name it is entered under.
            let typed = lines.iter().find_map(|l| vif::typed_unsure_named(l).filter(|(_, shown, _)| shown == label).map(|(name, _, _)| Target::Line { path: q.path.clone(), line: l.description.clone(), name }));
            let target = match typed {
                Some(t) => t,
                // Which line of its walls a floor goes to is answered in words, not taped (call 487).
                None if is_edge(q.kind, label) => Target::Value { path: q.path.clone(), label: label.clone() },
                None => {
                    if editing::takes_among(job, &q.path, std::slice::from_ref(label)).is_empty() {
                        not_rows.push(vif::to_do_word(label));
                        continue;
                    }
                    Target::Value { path: q.path.clone(), label: label.clone() }
                }
            };
            // The eave's height has its row already where the eave is off the walls' tops.
            if label == EAVE && rows.iter().any(|r| r.reference == reference_of(&target, &names)) {
                made += 1;
                continue;
            }
            let Some(has) = values.has(job, &target) else {
                not_rows.push(vif::to_do_word(label));
                continue;
            };
            let to_do = match &target {
                Target::Line { line, name, .. } => format!("Measure the quantity of the line \"{line}\" ({}), with its unit, like 72 SF. {NOT_AS_DRAWN}", name.replace('_', " ")),
                Target::Value { label, .. } if is_edge(q.kind, label) => "Check the line of the walls its edge is on. Write same, or outside face or centerline.".to_string(),
                Target::Value { label, .. } if *length => {
                    let from = if label == PLACE { editing::taped::place_from(job, &q.path, &values.3) } else { None };
                    let mut said = format!("Measure {}, with its unit.", from.map_or_else(|| vif::to_do_word(label), |(_, from)| format!("its center, {from}")));
                    if label.starts_with("height above its level") && q.kind.is_segment() {
                        said.push_str(" Put bottom, center or top before the reading to say where it was shot to.");
                    }
                    said.push(' ');
                    said.push_str(NOT_AS_DRAWN);
                    said
                }
                Target::Value { label, .. } => {
                    let item = job.find(&q.path).and_then(|e| job.world.get::<crate::Placed>(e)).is_some_and(|p| p.item.is_some());
                    // A wall whose length was taped is asked only where it stands.
                    let taped = label == "wall line" && job.find(&q.path).and_then(|e| job.world.get::<crate::Wall>(e)).is_some_and(|w| w.length_status() == Status::Known);
                    format!("Check {}.{} {}", vif::to_do_word(label), if taped { " Its length is measured." } else { "" }, editing::taped::what_to_write(q.kind, label, has.status, item, values.3.contains_key(&q.path)))
                }
            };
            // One reading of a type is a reading of every thing of it (call 462 part D).
            let to_do = match editing::taped::stands_for(job, &q.path) {
                Some((said, _)) if matches!(target, Target::Value { .. }) => format!("{to_do} It stands for {said}."),
                _ => to_do,
            };
            // What the field has said of it already goes out with it.
            let to_do = std::iter::once(to_do).chain(notes_said(label, &has.source)).collect::<Vec<_>>().join(" ");
            rows.push(Row { where_said: where_said.clone(), what: what.clone(), to_do: names.said(&to_do), had: names.said(&has.told), how_sure: has.status, dollars: q.on_value(label), not_worked: q.not_worked_on(label).map(str::to_string), reference: reference_of(&target, &names) });
            made += 1;
        }
        if made == 0 {
            let why = if not_rows.is_empty() { "nothing on it is a value to measure; priced lines rest on it and it is looked at".to_string() } else { format!("{} looked at, not measured: no reading is typed for it", not_rows.join(", ")) };
            left.push(Left { where_said, what, why, whole: true });
        } else if !not_rows.is_empty() {
            left.push(Left { where_said, what, why: format!("{} looked at, not measured: no reading is typed for it", not_rows.join(", ")), whole: false });
        }
    }
    Sheet { rows, left, questions: list.questions.len() }
}

/// One row of a sheet read back, as the cells hold it.
struct Filled {
    number: usize,
    reference: String,
    target: Target,
    had: Option<String>,
    how: Option<String>,
    found: String,
    by: String,
    on: String,
}

/// What putting one row on the job did.
#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    /// The row's number in the file.
    pub number: usize,
    pub reference: String,
    /// What a typed measurement says of it, and what else followed.
    pub said: String,
    pub also: Vec<String>,
    /// The price before and after: None where there is no price yet.
    pub price: (Option<f64>, Option<f64>),
    /// The job cost before and after, which is what is said where the price has no figure for want of overhead or profit.
    pub cost: (Option<f64>, Option<f64>),
    /// Which clash was confirmed (is now a finding) or cleared, and any new one.
    pub clashes: Vec<String>,
}

impl Done {
    /// The reply for this row, in the order a person reads it.
    pub fn lines(&self) -> Vec<String> {
        let mut out = vec![format!("row {}: {}", self.number, self.said)];
        out.extend(self.also.iter().map(|a| format!("  {a}")));
        out.push(format!("  {}", money_said(self.price, self.cost)));
        out.extend(self.clashes.iter().map(|c| format!("  {c}")));
        out
    }
}

/// What a measurement, or a quantity typed (call 538), did to the price.
pub fn price_said(price: (Option<f64>, Option<f64>)) -> String {
    did_said("the price", price)
}

fn did_said(what: &str, figure: (Option<f64>, Option<f64>)) -> String {
    match figure {
        (Some(a), Some(b)) if (a - b).abs() < 0.005 => format!("{what} is {}, as it was", view::money(b)),
        (Some(a), Some(b)) => format!("{what} was {} and is {}", view::money(a), view::money(b)),
        (None, Some(b)) => format!("{what} is {} (it had no figure before)", view::money(b)),
        (Some(a), None) => format!("{what} was {} and has no figure now", view::money(a)),
        (None, None) => format!("{what} has no figure yet"),
    }
}

/// The same of a job whose overhead and profit are not in yet: what it did to the job cost, where that has a figure (contract 543K).
fn money_said(price: (Option<f64>, Option<f64>), cost: (Option<f64>, Option<f64>)) -> String {
    match (price, cost) {
        ((None, None), (Some(_), _) | (_, Some(_))) => did_said("the job cost", cost),
        _ => price_said(price),
    }
}

/// The price and the clashes before a measurement, so that one typed says what it did to
/// them in the words the sheet says it in (call 462 part D).
pub struct Before {
    price: Option<f64>,
    cost: Option<f64>,
    clashes: Option<Vec<clash::Clash>>,
}

impl Before {
    pub fn of(job: &mut Job) -> Before {
        let (price, cost) = price_of(job);
        Before { price, cost, clashes: clash_state(job) }
    }
    /// What the price did, then what clash was cleared or confirmed or is new.
    pub fn did(&self, job: &mut Job) -> Vec<String> {
        self.did_with(job, &BTreeSet::new())
    }

    /// The same after a reading on `path`, and what that thing still clashes with (contract 543M ruling 5, call 569).
    pub fn did_on(&self, job: &mut Job, path: &str) -> Vec<String> {
        let about = read_on(job, path);
        self.did_with(job, &about)
    }

    /// What a reading on `path` did to the clashes, and what the thing read still clashes with: the lines of `did_on` less the
    /// price's, for a window that shows the price (call 573).
    pub fn clashes_did_on(&self, job: &mut Job, path: &str) -> Vec<String> {
        let about = read_on(job, path);
        clash_said(&self.clashes, &clash_state(job), &about)
    }

    fn did_with(&self, job: &mut Job, about: &BTreeSet<String>) -> Vec<String> {
        let (price, cost) = price_of(job);
        let mut out = vec![money_said((self.price, price), (self.cost, cost))];
        out.extend(clash_said(&self.clashes, &clash_state(job), about));
        out
    }
}

/// A row whose words were kept as the field's note.
#[derive(Clone, Debug, PartialEq)]
pub struct Noted {
    pub number: usize,
    pub reference: String,
    /// The reply for this row.
    pub said: String,
}

/// What was brought in.
#[derive(Clone, Debug, PartialEq)]
pub struct Brought {
    pub done: Vec<Done>,
    /// Rows that say the thing is not as drawn, in words: the value is as it was, with the words in its source.
    pub noted: Vec<Noted>,
    /// Rows nothing was taken from, each named with what was written and why, in one line.
    pub not_taken: Vec<String>,
    /// Rows with a reference and nothing As found: nothing was done with them.
    pub blank: usize,
    /// Questions still to verify in the field, and what rides on them.
    pub questions_left: usize,
    pub riding: Option<f64>,
    pub riding_status: Status,
}

impl Brought {
    pub fn closing(&self) -> String {
        let measured = match self.done.len() {
            0 => "no value was measured".to_string(),
            1 => "1 value was measured".to_string(),
            n => format!("{n} values were measured"),
        };
        let blank = match self.blank {
            0 => String::new(),
            1 => "; 1 row was blank and left alone".to_string(),
            n => format!("; {n} rows were blank and left alone"),
        };
        let left = match self.questions_left {
            0 => "no question is left to verify in the field".to_string(),
            1 => "1 question is left to verify in the field".to_string(),
            n => format!("{n} questions are left to verify in the field"),
        };
        let them = if self.questions_left == 1 { "it" } else { "them" };
        let riding = match self.riding {
            Some(x) => format!(", with {} still riding on {them}{}", view::money(x), if self.riding_status == Status::Known { "" } else { " (it rests on something not yet measured)" }),
            None if self.questions_left == 0 => String::new(),
            None => format!(", and nothing priced rides on {them}"),
        };
        format!("{measured}{blank}; {left}{riding}.")
    }

    /// How many rows were taken and how many were not; None for a sheet that read whole.
    pub fn count_said(&self) -> Option<String> {
        if self.noted.is_empty() && self.not_taken.is_empty() {
            return None;
        }
        let kept = match self.noted.len() {
            0 => String::new(),
            1 => ", 1 kept as a note".to_string(),
            n => format!(", {n} kept as notes"),
        };
        Some(format!("{} taken{kept}, {} not taken.", view::so_many(self.done.len(), "row"), self.not_taken.len()))
    }
}

/// A column of the sheet's headings, by its heading (capitals and spaces do not matter).
fn column(heading: &[String], name: &str) -> Option<usize> {
    heading.iter().position(|h| h.trim().eq_ignore_ascii_case(name))
}

/// The day a workbook turned a typed date into, written as a day; a date a person typed as text is left as it is.
fn day_said(cell: &str) -> String {
    let cell = cell.trim();
    let Some(inner) = cell.strip_prefix("a date or a time (").and_then(|s| s.strip_suffix(')')) else { return cell.to_string() };
    if let Some(n) = inner.strip_prefix("day ").and_then(|d| d.trim().parse::<f64>().ok()) {
        // A workbook counts days from the 30th of December 1899.
        return civil(n.floor() as i64 - 25569);
    }
    inner.chars().take(10).collect()
}

/// A day number (days since 1970-01-01) as YYYY-MM-DD.
fn civil(days: i64) -> String {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{d:02}", if m <= 2 { y + 1 } else { y })
}

/// What was found, as it was written on the row.
enum Found {
    Same,
    Length(String, Option<Justify>),
    /// Words that are not a measurement.
    Note(String),
}

/// The words of what was written, with a figure parted from what is written against it: 24in is 24 and in, 24x30 is 24, x and 30.
fn words_of(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let sort = |c: char| if c.is_ascii_digit() || matches!(c, '.' | '/') { 0 } else if c.is_alphabetic() { 1 } else { 2 };
    let mut last = 3;
    for c in text.to_lowercase().chars().map(|c| if c == '×' { 'x' } else { c }) {
        if c.is_whitespace() {
            last = 3;
            continue;
        }
        if sort(c) != last {
            words.push(String::new());
        }
        last = sort(c);
        words.last_mut().expect("a word was begun").push(c);
    }
    words
}

/// Whether the words say the thing is not as drawn.
pub(crate) fn says_not_so(text: &str) -> bool {
    words_of(text).iter().any(|w| matches!(w.as_str(), "not" | "no" | "different" | "wrong" | "changed" | "moved" | "missing" | "gone"))
}

/// Why a filled row with nobody under Measured by is not taken.
pub const NO_ONE: &str = "the row names no one. Write who measured it under Measured by";

/// Whether what was written is the field saying how the thing is, and not a reading someone meant to give. Words that say it is
/// not as drawn are a note. Any other cell with a figure in it is a reading, read or refused as one; words with no figure are a note.
fn is_note(text: &str) -> bool {
    // Words that say the thing is not as drawn are a note, figures in them or not. Any other cell with a figure in it, or a length
    // said in words ("about nine feet"), is an attempt at a reading (contract 543M ruling 3, call 567): "16 lb" on a width and
    // "36 x 36 x 36" with no unit are not taken, and the row says what to write. Only words with neither are a note.
    if says_not_so(text) {
        return true;
    }
    let words = words_of(text);
    let said_as_a_length = words.iter().any(|w| matches!(w.as_str(), "ft" | "foot" | "feet" | "inch" | "inches"));
    words.iter().any(|w| w.starts_with(char::is_alphabetic)) && !text.chars().any(|c| c.is_ascii_digit()) && !said_as_a_length
}

/// `has` is what the job has for the value the row asks for. Words that say the thing is not as drawn are a note; other words
/// are tried on the value first, for some values are words (a type, what a thing is, a system), and are a note only when the
/// value does not take them (`bring`).
fn read_found(text: &str, has: &Has, target: &Target) -> Result<Found, String> {
    let text = text.trim();
    if text.starts_with("a date or a time") {
        return Err("the workbook turned what was written into a date. Write it as a length with its unit (8 ft 6 in), and format the cell as text".to_string());
    }
    if text.eq_ignore_ascii_case("same") || text.eq_ignore_ascii_case("as drawn") {
        return Ok(Found::Same);
    }
    // What a thing is, is never "unknown" or "not there": typed or on the sheet, the answer is one (contract 542E point 5).
    if matches!(target, Target::Value { label, .. } if label == "what it is") {
        match no_name(text) {
            Some(NoName::NotSaid) => return Err(NOT_SAID.to_string()),
            Some(NoName::Gone) => return Ok(Found::Note(text.to_string())),
            None => {}
        }
    }
    if says_not_so(text) {
        return Ok(Found::Note(text.to_string()));
    }
    // Only a height is shot to a line: "top" in the name of a type is part of the name.
    if matches!(target, Target::Value { label, .. } if matches!(label.as_str(), "type" | "what it is" | "system" | "number" | "joists span" | "edge")) {
        return Ok(Found::Length(text.to_string(), None));
    }
    // A count needs no unit written: the row asks how many.
    if has.unit == "EA" && !text.is_empty() && text.chars().all(|c| c.is_ascii_digit()) {
        return Ok(Found::Length(format!("{text} EA"), None));
    }
    // What a run's height was shot to, before the reading or after it, as the window takes it.
    let line = |w: &&str| match w.to_ascii_lowercase().as_str() {
        "bottom" => Some(Justify::Bottom),
        "top" => Some(Justify::Top),
        "centre" | "center" => Some(Justify::Centre),
        _ => None,
    };
    let mut words: Vec<&str> = text.split_whitespace().collect();
    let mut to = None;
    if let Some(j) = words.first().and_then(line) {
        to = Some(j);
        words.remove(0);
    } else if let Some(j) = words.last().and_then(line) {
        to = Some(j);
        words.pop();
    }
    let reading = words.join(" ");
    if reading.is_empty() {
        return Err("it says where a height was shot to and gives no length".to_string());
    }
    Ok(Found::Length(reading, to))
}

/// Whether a reading is the figure the job already has (to an eighth of an inch for a length).
fn agrees(has: &Has, found: &str) -> bool {
    match (has.figure, &has.unit[..]) {
        (Some(x), "") => units::parse_length(found).ok().and_then(|(len, unit)| len.feet(unit).ok()).is_some_and(|y| (x - y).abs() <= AGREE_FT),
        (Some(x), unit) => units::read_measure(found, true).and_then(|r| r.ok()).is_some_and(|(y, u)| u == unit && (x - y).abs() < 1.0e-9),
        (None, _) => false,
    }
}

/// How a row will be put on the job.
struct Plan {
    rank: (usize, usize),
    number: usize,
    reference: String,
    target: Target,
    reading: Option<(String, Option<Justify>)>,
    source: String,
    /// Whether the job has the value Known already, and who, when and which row, should what is written turn out to be a note.
    known: bool,
    from: String,
}

/// A row whose words are to be kept.
struct Words {
    number: usize,
    reference: String,
    target: Target,
    words: String,
    /// Who, when, and which row of which sheet.
    from: String,
}

/// Put the field's words on the values they are of: each value's source takes them, and nothing else of the job is touched.
/// What could not be kept comes back by its place in `notes`, with why.
///
/// Where the job's file keeps a value is asked of the screen's own rows and not listed here a second time: on a copy every
/// value of the thing is given a source that is its place in the file, and the row the screen shows under the value's name
/// then says which place that is.
fn put_notes(job: &mut Job, notes: &[Words]) -> Result<Vec<(usize, String)>, String> {
    let mut failed = Vec::new();
    if notes.is_empty() {
        return Ok(failed);
    }
    let unread = |e: serde_json::Error| format!("the job could not be read back: {e}");
    let mut real: serde_json::Value = serde_json::from_str(&file::save(job)).map_err(unread)?;
    let mut copy = real.clone();
    let things: BTreeSet<&str> = notes.iter().map(|n| n.target.path()).collect();
    for (i, entry) in copy["data"].as_array_mut().into_iter().flatten().enumerate() {
        if entry["path"].as_str().is_some_and(|p| things.contains(p)) {
            place_as_source(entry, &format!("/data/{i}"));
        }
    }
    let (mut copy, _) = file::load(&copy.to_string())?;
    let places = Values::of(&mut copy);
    for (i, n) in notes.iter().enumerate() {
        let source = places.has(&mut copy, &n.target).and_then(|h| real.pointer_mut(&h.source));
        match source {
            Some(serde_json::Value::String(s)) => *s = with_note(s, &n.words, &n.from),
            _ => failed.push((i, "a note cannot be kept on this value".to_string())),
        }
    }
    *job = file::load(&real.to_string())?.0;
    Ok(failed)
}

/// Give every value under `v` its own place in the file as its source.
fn place_as_source(v: &mut serde_json::Value, at: &str) {
    match v {
        serde_json::Value::Object(m) => {
            let value = m.contains_key("status") && m.get("source").is_some_and(|s| s.is_string());
            for (k, x) in m.iter_mut() {
                let here = format!("{at}/{}", k.replace('~', "~0").replace('/', "~1"));
                if value && k == "source" {
                    *x = serde_json::Value::String(here);
                } else {
                    place_as_source(x, &here);
                }
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().enumerate().for_each(|(i, x)| place_as_source(x, &format!("{at}/{i}"))),
        _ => {}
    }
}

fn put_on(job: &mut Job, plan: &Plan) -> Result<editing::Measured, String> {
    let reading = match &plan.reading {
        Some((text, _)) => Reading::Length(text),
        None => Reading::Same,
    };
    let to = plan.reading.as_ref().and_then(|(_, to)| *to);
    match &plan.target {
        // The floor is worked again to the line found, as `set <floor> edge` does.
        Target::Value { path, label } if job.kind(path).is_some_and(|k| is_edge(k, label)) => {
            let word = match &plan.reading {
                Some((text, _)) => text.to_lowercase().replace("centerline", "center line"),
                None => job.find(path).and_then(|e| job.world.get::<crate::Floor>(e)?.edge(job.world.get::<crate::building::FloorEdge>(e))?.value).ok_or("the line it goes to is not known: write outside face or centerline")?,
            };
            let mut said = editing::floor_edge(job, path, &word, editing::Entered { status: Status::Known, source: &plan.source })?;
            Ok(editing::Measured { said: if said.is_empty() { String::new() } else { said.remove(0) }, also: said })
        }
        Target::Value { path, label } => editing::measure(job, path, label, reading, to, &plan.source),
        Target::Line { path, line, name } => editing::measure_on_line(job, path, line, name, reading, &plan.source),
    }
}

/// The clashes that are questions, by the two things in each, as they stand.
fn clash_state(job: &mut Job) -> Option<Vec<clash::Clash>> {
    clash::clashes(job, None).ok().map(|c| c.found.into_iter().filter(|c| !c.laid_in).collect())
}

/// The price and the job cost.
fn price_of(job: &mut Job) -> (Option<f64>, Option<f64>) {
    let est = view::estimate(job);
    (est.price.value, est.job_cost.value)
}

/// What a reading was read on: the thing, and where it is a type, every thing of it.
fn read_on(job: &mut Job, path: &str) -> BTreeSet<String> {
    let mut about: BTreeSet<String> = editing::taped::of_type(job, path).into_iter().map(|t| t.0).collect();
    about.insert(path.to_string());
    about
}

/// What a measurement did to the clashes: which was cleared, which is now a finding, which is new, and which of the thing read
/// (`about`) still stands. A man who read a duct and is told only what cleared takes the rest for cleared too.
fn clash_said(before: &Option<Vec<clash::Clash>>, after: &Option<Vec<clash::Clash>>, about: &BTreeSet<String>) -> Vec<String> {
    let (Some(before), Some(after)) = (before, after) else { return Vec::new() };
    let key = |c: &clash::Clash| (c.a.clone(), c.b.clone(), c.through, c.set_against);
    let now: BTreeMap<_, _> = after.iter().map(|c| (key(c), c)).collect();
    let was: BTreeSet<_> = before.iter().map(key).collect();
    let by = |c: &clash::Clash| match (c.how, c.by) {
        _ if c.door_way.is_some() => ", in the door's way".to_string(),
        (clash::ClashKind::Hard, Some(by)) if !c.through => format!(", overlap {}", units::length_said(by)),
        _ => String::new(),
    };
    let mut out = Vec::new();
    for c in before.iter().filter(|c| c.status != Status::Known && !c.set_against) {
        match now.get(&key(c)) {
            None => out.push(format!("clash cleared: {} and {} no longer clash", c.a_name, c.b_name)),
            Some(n) if n.status == Status::Known => out.push(format!("clash confirmed, now a finding: {} and {}{}; everything it rests on is Known", n.a_name, n.b_name, by(n))),
            Some(n) if n.how == clash::ClashKind::Hard && !n.through && (about.contains(&n.a) || about.contains(&n.b)) => out.push(format!("clash still stands: {} and {}{}", n.a_name, n.b_name, by(n))),
            Some(_) => {}
        }
    }
    for c in after.iter().filter(|c| !was.contains(&key(c)) && c.how != clash::ClashKind::Clearance && !c.through && !c.set_against) {
        let what = if c.status == Status::Known { "a new clash, a finding" } else { "a new clash to verify in the field" };
        out.push(format!("{what}: {} and {}{}", c.a_name, c.b_name, by(c)));
    }
    // Two clashes of one pair (a run through a wall, and in it) that clear together are said once (call 568).
    let mut seen = BTreeSet::new();
    out.retain(|line| seen.insert(line.clone()));
    out
}

/// Bring the rows of a filled sheet in. `table` is the sheet as read (`buildos_sheets::Sheet::rows`), `numbers` each row's
/// number in its file, `name` what the file is called (it is written into each measurement's source). A row that reads is
/// taken, words that are not a measurement are kept as a note, and a row that does not read is named and nothing of it is
/// taken. When no row is taken the job is as it was and every refusal comes back, each named by its row.
pub fn bring(job: &mut Job, table: &[Vec<String>], numbers: &[usize], name: &str, anyway: bool) -> Result<Brought, Vec<String>> {
    let head = field_sheet_head(table)
        .ok_or_else(|| vec!["this is not a field sheet: no row of it has the headings Reference and As found".to_string()])?;
    let heading = &table[head];
    let (c_ref, c_found) = (column(heading, "Reference").unwrap_or(0), column(heading, "As found").unwrap_or(0));
    let (c_by, c_on, c_had, c_how) = (column(heading, "Measured by"), column(heading, "On"), column(heading, "The job has"), column(heading, "How sure"));
    let cell = |row: &Vec<String>, c: Option<usize>| c.and_then(|c| row.get(c)).map(|s| s.trim().to_string()).unwrap_or_default();

    let names = Names::of(job);
    let mut refused: Vec<String> = Vec::new();
    let mut blank = 0;
    let mut filled: Vec<Filled> = Vec::new();
    // Which rows are filled for each value: where two are, neither is taken, for nothing says which is right.
    let mut rows_for: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, row) in table.iter().enumerate().skip(head + 1).filter(|(_, row)| !cell(row, Some(c_found)).is_empty()) {
        if let Ok(t) = parse_reference(&cell(row, Some(c_ref)), &names) {
            rows_for.entry(reference_of(&t, &names)).or_default().push(numbers.get(i).copied().unwrap_or(i + 1));
        }
    }
    for (i, row) in table.iter().enumerate().skip(head + 1) {
        let number = numbers.get(i).copied().unwrap_or(i + 1);
        let (reference, found) = (cell(row, Some(c_ref)), cell(row, Some(c_found)));
        if found.is_empty() {
            if !reference.is_empty() {
                blank += 1;
            }
            continue;
        }
        if reference.is_empty() {
            refused.push(format!("row {number}: not taken: \"{found}\" has no reference: it cannot be told which value it measures"));
            continue;
        }
        let target = match parse_reference(&reference, &names) {
            Ok(t) => t,
            Err(why) => {
                refused.push(format!("row {number}: not taken: \"{found}\": {why}"));
                continue;
            }
        };
        let key = reference_of(&target, &names);
        if let Some(other) = rows_for.get(&key).and_then(|all| all.iter().find(|n| **n != number)) {
            refused.push(format!("row {number} ({key}) not taken: \"{found}\" measures the same value as row {other}; one row for each value"));
            continue;
        }
        let had = c_had.map(|_| cell(row, c_had));
        let how = c_how.map(|_| cell(row, c_how));
        filled.push(Filled { number, reference, target, had, how, found, by: cell(row, c_by), on: day_said(&cell(row, c_on)), });
    }

    // What each row says, read against the job as it stands now, before any row is put on it.
    let values = Values::of(job);
    let mut plans: Vec<Plan> = Vec::new();
    let mut words: Vec<Words> = Vec::new();
    // A refusal says what was written once: a reading's own refusal quotes it already.
    let not_taken = |number: usize, who: &str, found: &str, why: &str| {
        let quoted = format!("\"{}\"", found.trim());
        if why.starts_with(&quoted) || why.starts_with(&format!("{:?}", found.trim())) { format!("row {number} ({who}) not taken: {why}") } else { format!("row {number} ({who}) not taken: {quoted}: {why}") }
    };
    for f in &filled {
        let who = &f.reference;
        // A measurement is somebody's (contract 543M ruling 4, call 567): a row that names no one is not taken, as `measure` takes
        // none without its source. The rest of the sheet is.
        if f.by.trim().is_empty() {
            refused.push(not_taken(f.number, who, &f.found, NO_ONE));
            continue;
        }
        let Some(has) = values.has(job, &f.target) else {
            let why = if job.find(f.target.path()).is_none() { format!("the job has no {}", f.target.path()) } else { format!("{} has no value like that to measure", f.target.path()) };
            refused.push(not_taken(f.number, who, &f.found, &why));
            continue;
        };
        let found = match read_found(&f.found, &has, &f.target) {
            Ok(x) => x,
            Err(why) => {
                refused.push(not_taken(f.number, who, &f.found, &why));
                continue;
            }
        };
        // Is it the same value the sheet went out with?
        let stamp = match (&f.had, &f.how) {
            (Some(h), Some(k)) => Some((h.clone(), k.clone())),
            _ => None,
        };
        let status = status_said(has.status);
        let unchanged = stamp.as_ref().is_some_and(|(h, k)| has.is(h, &names) && k.eq_ignore_ascii_case(status));
        let (reading, agrees_now) = match &found {
            // Marked Known since at the very figure the sheet went out with (this sheet brought in before, or another hand): the same again.
            Found::Same => (None, has.status == Status::Known && f.had.as_ref().is_some_and(|h| has.is(h, &names))),
            Found::Note(_) => (None, false),
            Found::Length(text, to) => (Some((text.clone(), *to)), agrees(&has, text)),
        };
        let mut reading = reading;
        // A value already Known that the reading agrees with is found the same again; it keeps who measured it first.
        if has.status == Status::Known && agrees_now && !matches!(found, Found::Same) {
            reading = None;
        }
        let how_said = |had: &str| format!("the sheet had {had} and the job has {}, {status} ({})", names.said(&has.told), has.source);
        if !(unchanged || agrees_now || anyway) {
            let had = match &stamp {
                Some((h, k)) => format!("{h}, {k}"),
                None => "no figure of its own (it has no The job has and How sure columns)".to_string(),
            };
            let since = if has.status == Status::Known { " It has been measured since the sheet went out." } else { "" };
            refused.push(not_taken(f.number, who, &f.found, &format!("{}.{since} It is not put over what the job has without --anyway", how_said(&had))));
            continue;
        }
        if has.status == Status::Known && !agrees_now && !anyway {
            refused.push(not_taken(f.number, who, &f.found, &format!("the job has {}, Known ({}). A second measurement that differs is not put over it without --anyway", has.told, has.source)));
            continue;
        }
        let from = [f.by.clone(), f.on.clone(), format!("field sheet {name:?}"), format!("row {}", f.number)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        if let Found::Note(said) = &found {
            // Words are not a measurement: they do not go over one, --anyway or not.
            if has.status == Status::Known {
                refused.push(not_taken(f.number, who, &f.found, &format!("the job has {}, Known ({}), and words are not put over a measurement", has.told, has.source)));
                continue;
            }
            words.push(Words { number: f.number, reference: f.reference.clone(), target: f.target.clone(), words: said.clone(), from });
            continue;
        }
        // A reading over twice or under half what the job has is asked about first.
        if let (false, Some((text, to))) = (anyway, &reading) {
            let (path, what, line) = match &f.target {
                Target::Value { path, label } => (path, label, None),
                Target::Line { path, line, name } => (path, name, Some(line.as_str())),
            };
            if let Some(why) = editing::far_off(job, path, what, line, Reading::Length(text), *to, "tried") {
                refused.push(not_taken(f.number, who, &f.found, &why));
                continue;
            }
        }
        let by = format!("measured in the field by {}", f.by);
        let on = if f.on.is_empty() { String::new() } else { format!(" on {}", f.on) };
        plans.push(Plan { rank: values.rank(job, &f.target), number: f.number, reference: f.reference.clone(), target: f.target.clone(), reading, source: format!("{by}{on}: field sheet {name:?}, row {}", f.number), known: has.status == Status::Known, from });
    }

    // In the job's own order, not the sheet's: the same rows come to the same job however the sheet was sorted or cut down.
    plans.sort_by_key(|p| (p.rank, p.number));
    // Each row tried, in order, on a copy; every refusal is kept, and its row left out. Nothing of the job is touched.
    if !(plans.is_empty() && words.is_empty()) {
        let (mut trial, _) = file::load(&file::save(job)).map_err(|why| vec![format!("the job could not be tried before it was changed: {why}")])?;
        let written: BTreeMap<usize, &str> = filled.iter().map(|f| (f.number, f.found.as_str())).collect();
        plans.retain(|p| match put_on(&mut trial, p) {
            Ok(_) => true,
            Err(why) => {
                let found = written.get(&p.number).copied().unwrap_or_default();
                // Words the value does not take are the field's note, and are not put over a measurement.
                if p.reading.is_some() && is_note(found) {
                    if p.known {
                        refused.push(not_taken(p.number, &p.reference, found, "the value is Known, and words are not put over a measurement"));
                    } else {
                        words.push(Words { number: p.number, reference: p.reference.clone(), target: p.target.clone(), words: found.trim().to_string(), from: p.from.clone() });
                    }
                    return false;
                }
                let hint = if found.chars().any(char::is_alphabetic) && p.reading.is_some() { ". To keep the words as a note, write not as drawn before them" } else { "" };
                refused.push(not_taken(p.number, &p.reference, found, &format!("{why}{hint}")));
                false
            }
        });
        words.sort_by_key(|w| w.number);
        let failed: BTreeMap<usize, String> = put_notes(&mut trial, &words).map_err(|why| vec![why])?.into_iter().collect();
        let mut at = 0;
        words.retain(|w| {
            at += 1;
            failed.get(&(at - 1)).is_none_or(|why| {
                refused.push(not_taken(w.number, &w.reference, &w.words, why));
                false
            })
        });
    }
    let row_of = |said: &String| said.trim_start_matches("row ").split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<usize>().ok()).unwrap_or(usize::MAX);
    refused.sort_by_key(row_of);
    if !refused.is_empty() && plans.is_empty() && words.is_empty() {
        refused.push(format!("nothing was brought in: {}", if refused.len() == 1 { "the row above is refused" } else { "the rows above are refused" }));
        return Err(refused);
    }

    // And now on the job itself: every row that was tried and read, or none of them.
    let (done, noted) = editing::all_or_nothing(job, |job| {
        let mut done = Vec::new();
        let mut clashes = clash_state(job);
        let mut price = price_of(job);
        for p in &plans {
            let m = put_on(job, p).map_err(|why| format!("row {} ({}): {why}", p.number, p.reference))?;
            let (now_clashes, now_price) = (clash_state(job), price_of(job));
            done.push(Done { number: p.number, reference: p.reference.clone(), said: m.said, also: m.also, price: (price.0, now_price.0), cost: (price.1, now_price.1), clashes: clash_said(&clashes, &now_clashes, &read_on(job, p.target.path())) });
            clashes = now_clashes;
            price = now_price;
        }
        // The notes last: a value that follows one measured above has its source written again when it does.
        if let Some((i, why)) = put_notes(job, &words)?.into_iter().next() {
            return Err(format!("row {} ({}): {why}", words[i].number, words[i].reference));
        }
        let mut noted = Vec::new();
        if !words.is_empty() {
            let values = Values::of(job);
            for w in &words {
                let has = values.has(job, &w.target).ok_or_else(|| format!("row {} ({}): it is no longer in the job", w.number, w.reference))?;
                let stays = match has.status {
                    Status::Unknown => "it is still not known, still to verify".to_string(),
                    Status::Assumed => format!("it stays {}, Assumed, still to verify", if w.target.is_place() { &has.told } else { &has.text }),
                    // A floor that follows the one below, measured on this same sheet.
                    Status::Known => format!("it is {}, Known by what else this sheet measured", has.text),
                };
                let gone = matches!(&w.target, Target::Value { label, .. } if label == "what it is") && no_name(&w.words) == Some(NoName::Gone);
                let to_do = if gone { format!("; {}", take_it_out(w.target.path())) } else { String::new() };
                noted.push(Noted { number: w.number, reference: w.reference.clone(), said: format!("row {} ({}): noted \"{}\"; {stays}{to_do}", w.number, w.reference, w.words) });
            }
        }
        Ok((done, noted))
    })
    .map_err(|why| vec![why])?;
    let list = vif::vif(job);
    Ok(Brought { done, noted, not_taken: refused, blank, questions_left: list.questions.len(), riding: list.riding, riding_status: list.riding_status })
}

/// The row of a table that has the headings Reference and As found: a field sheet's.
fn field_sheet_head(table: &[Vec<String>]) -> Option<usize> {
    table.iter().position(|r| column(r, "Reference").is_some() && column(r, "As found").is_some())
}

/// Whether a table's rows are a filled field sheet's: a row of it has the headings Reference and As found.
pub fn field_sheet_headings(table: &[Vec<String>]) -> bool {
    field_sheet_head(table).is_some()
}
