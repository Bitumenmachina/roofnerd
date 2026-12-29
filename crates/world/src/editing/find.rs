//! One search of the job by name (call 219 point 7, the model's side).
//!
//! What can be found by name, and where each name is: a level (its `Node` name; a `Storey`), a room (`Room`), a thing set
//! down (a fixture, a piece of equipment, a furnishing: named for what it is and numbered, "Lavatory 2"), what is built (a
//! wall, a footing, a floor, a door, a window, a run, a beam, a post, a roof and its planes), a type (a wall's, a floor's, a
//! door's or window's, a run's), an item of the tool chest (a `Type` that carries an `Item`), a system, a material, and
//! each line of the estimate by its description. Nothing is found by a path: a path is how the saved file tells things
//! apart and not how a builder does.
//!
//! The order of what is found: a name that is the whole of what was typed comes first, then a name that begins with it,
//! then a name that has every word of it in it (BIMCraft's Find is the last rule alone: `crates/ui-egui/src/find.rs`
//! `matches`, every word, in any capitals). Within each, a level, a room, a thing set down, what is built, an item, a
//! type, a system, a material, a line of the estimate; and within that, the job's own order. Capitals do not matter.
//! The window's commands and its keys are the window's to find; they are not in the job.

use crate::components::*;
use crate::job::Job;
use crate::view;
use crate::{FloorType, Item, OpeningType, SegmentType, WallType};

/// What was found, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct NameFound {
    /// The thing, by path (a line of the estimate: its thing's).
    pub path: String,
    pub name: String,
    pub kind: Kind,
    /// The word for what it is ("level", "room", "item", "wall type", "estimate line").
    pub is: String,
    /// The level it is on, by name, where it is on one.
    pub level: Option<String>,
    /// The whole of what was typed is its name.
    pub exact: bool,
    /// An estimate line's amount; none where it has none, and none for a thing.
    pub amount: Option<f64>,
    /// The line's description, for a line of the estimate.
    pub line: Option<String>,
}

impl NameFound {
    /// "Lavatory 2: fixture, on Ground" / "Siding: estimate line on wall 1, $1,234.50".
    pub fn said(&self) -> String {
        let on = self.level.as_ref().map(|l| format!(", on {l}")).unwrap_or_default();
        match &self.line {
            Some(d) => format!("{d}: {} of {}{on}, {}", self.is, self.name, self.amount.map(view::money).unwrap_or_else(|| "no price yet".to_string())),
            None => format!("{}: {}{on}", self.name, self.is),
        }
    }
}

/// What is said where nothing was found.
pub fn nothing_said(text: &str) -> String {
    if text.trim().is_empty() { "type a name, or a word of one".to_string() } else { format!("nothing in the job is called {:?}, and no line of the estimate has it", text.trim()) }
}

fn words_in(label: &str, text: &str) -> bool {
    let label = label.to_lowercase();
    let mut words = text.split_whitespace().peekable();
    words.peek().is_some() && words.all(|w| label.contains(&w.to_lowercase()))
}

/// How well a name fits what was typed: 0 is the whole of it, 1 begins with it, 2 has every word, none is no match.
fn rank(label: &str, text: &str) -> Option<u8> {
    let (l, t) = (label.trim().to_lowercase(), text.trim().to_lowercase());
    if t.is_empty() {
        return None;
    }
    if l == t {
        Some(0)
    } else if l.starts_with(&t) {
        Some(1)
    } else if words_in(label, text) {
        Some(2)
    } else {
        None
    }
}

fn level_of(job: &mut Job, path: &str) -> Option<String> {
    let mut at = path.to_string();
    for _ in 0..64 {
        let e = job.find(&at)?;
        let n = job.world.get::<Node>(e)?.clone();
        if job.world.get::<Kind>(e) == Some(&Kind::Storey) && at != path {
            return Some(n.name);
        }
        at = n.parent.clone()?;
    }
    None
}

/// What a thing is called as a kind of thing, and where it sorts among the rest.
fn is_and_group(job: &mut Job, e: bevy_ecs::entity::Entity, kind: Kind) -> (String, u8) {
    let w = &job.world;
    match kind {
        Kind::Storey => ("level".into(), 0),
        Kind::Room => ("room".into(), 1),
        Kind::Fixture | Kind::Equipment | Kind::Furnishing => (kind.said().into(), 2),
        Kind::Type => {
            if w.get::<Item>(e).is_some() {
                ("item in the tool chest".into(), 4)
            } else if let Some(t) = w.get::<WallType>(e) {
                (if t.footing { "footing type" } else { "wall type" }.into(), 5)
            } else if w.get::<FloorType>(e).is_some() {
                ("floor type".into(), 5)
            } else if let Some(t) = w.get::<OpeningType>(e) {
                (format!("{} type", t.category.said()), 5)
            } else if let Some(t) = w.get::<SegmentType>(e) {
                (format!("{} type", t.category.said()), 5)
            } else {
                ("type".into(), 5)
            }
        }
        Kind::System => ("system".into(), 6),
        Kind::Material => ("material".into(), 7),
        other => (other.said().into(), 3),
    }
}

/// What kinds of thing a verb takes where one of its words names one (contract 533G).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    Any,
    /// A thing of one of these kinds.
    Of(&'static [Kind]),
    /// A type that things of one of these kinds are drawn of.
    TypeOf(&'static [Kind]),
}

/// A name as it is compared: any capitals, spaces read as one, and the quotes round it left off.
fn said_as(typed: &str) -> String {
    let t = typed.trim();
    let t = ['"', '\''].iter().find_map(|q| t.strip_prefix(*q).and_then(|t| t.strip_suffix(*q))).unwrap_or(t);
    t.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// Whether anything in the job is called this.
pub fn is_called(job: &mut Job, typed: &str) -> bool {
    let t = said_as(typed);
    let mut q = job.world.query::<&Node>();
    !t.is_empty() && q.iter(&job.world).any(|n| said_as(&n.name) == t)
}

fn is_wanted(job: &Job, e: bevy_ecs::entity::Entity, kind: Kind, wanted: Wanted) -> bool {
    let w = &job.world;
    match wanted {
        Wanted::Any => true,
        Wanted::Of(kinds) => kinds.contains(&kind),
        Wanted::TypeOf(kinds) => {
            let of = if w.get::<Item>(e).is_some() {
                None
            } else if let Some(t) = w.get::<WallType>(e) {
                Some(if t.footing { Kind::Footing } else { Kind::Wall })
            } else if w.get::<FloorType>(e).is_some() {
                Some(Kind::Floor)
            } else if let Some(t) = w.get::<OpeningType>(e) {
                Some(t.category)
            } else {
                w.get::<SegmentType>(e).map(|t| t.category)
            };
            kind == Kind::Type && of.is_some_and(|of| kinds.contains(&of))
        }
    }
}

/// Where a thing is, as a row of a list says it: its level and its room; a door or a window, its wall; a type or a
/// material, what it is.
fn where_said(job: &mut Job, e: bevy_ecs::entity::Entity, path: &str, kind: Kind) -> String {
    let mut out: Vec<String> = level_of(job, path).into_iter().collect();
    if kind.is_opening() {
        let wall = job.world.get::<Node>(e).and_then(|n| n.parent.clone()).and_then(|p| job.find(&p));
        out.extend(wall.and_then(|w| job.world.get::<Node>(w)).map(|n| n.name.clone()));
    }
    if let Some((at, unit)) = job.world.get::<crate::Placed>(e).and_then(|p| Some((p.at.value?, p.at.unit.clone()))) {
        if let Ok(d) = crate::units::coord_divisor(&unit) {
            let storey = job.world.get::<Node>(e).and_then(|n| n.parent.clone());
            let outlines = crate::building::room_outlines(job);
            for (room, outline) in outlines {
                let Some(r) = job.find(&room).and_then(|r| job.world.get::<Node>(r)) else { continue };
                if r.parent == storey && crate::vif::inside(&outline, [at[0] / d, at[1] / d]) {
                    out.push(r.name.clone());
                    break;
                }
            }
        }
    }
    if out.is_empty() {
        out.push(if kind == Kind::Storey { "level".to_string() } else { is_and_group(job, e, kind).0 });
    }
    out.join(", ")
}

/// How many letters are to be changed, added or left out to make one name the other.
fn letters_apart(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut before = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (before + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            before = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// A thing's number as the job gives it: "wall-0004".
fn is_a_number(typed: &str) -> bool {
    typed.rsplit_once('-').is_some_and(|(word, n)| !word.is_empty() && !word.contains(' ') && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// The one lookup of a thing by what was typed for it (contract 533G): its number, else its name, among the kinds
/// `wanted` where any of them has it. "The job", "job" and its title are the job (call 538). A name of more than one is refused with each and where it is. A name of one thing
/// of another kind comes back as that thing, for the model to refuse as what it is. A name of nothing is refused with
/// what is closest; where nothing is close it comes back as typed, and the model says it has no such thing.
pub fn thing_named(job: &mut Job, typed: &str, wanted: Wanted) -> Result<String, String> {
    let t = said_as(typed);
    if t.is_empty() || job.find(typed).is_some() {
        return Ok(typed.to_string());
    }
    let order = job.order.clone();
    let all: Vec<(bevy_ecs::entity::Entity, Node, Kind)> = order.into_iter().filter_map(|e| Some((e, job.world.get::<Node>(e)?.clone(), job.world.get::<Kind>(e).copied()?))).collect();
    let called: Vec<&(bevy_ecs::entity::Entity, Node, Kind)> = all.iter().filter(|a| said_as(&a.1.name) == t).collect();
    let mut hits: Vec<&(bevy_ecs::entity::Entity, Node, Kind)> = called.iter().copied().filter(|a| is_wanted(job, a.0, a.2, wanted)).collect();
    // A system by the name of its kind, as the takeoff heads it (contract 542F): the one there is; where there are two or none it comes
    // back as typed, and the model says which systems the job has.
    if hits.is_empty() && matches!(wanted, Wanted::Of([Kind::System])) {
        if let Some((kind, _)) = crate::building::CLASSIFICATIONS.iter().find(|c| said_as(c.0) == t) {
            let of: Vec<&Node> = all.iter().filter(|a| job.world.get::<crate::building::SystemInfo>(a.0).is_some_and(|s| s.classification == *kind)).map(|a| &a.1).collect();
            return Ok(if let [one] = of.as_slice() { one.path.clone() } else { typed.to_string() });
        }
    }
    if hits.is_empty() {
        hits = called;
    }
    // The job itself, by what the program calls it and by its title (call 538), where nothing in it has the name.
    if hits.is_empty() {
        let root = job.root();
        let titled = job.world.get::<JobInfo>(root).is_some_and(|j| said_as(&j.title) == t);
        if let Some(n) = job.world.get::<Node>(root).filter(|_| titled || t == "job" || t == "the job") {
            return Ok(n.path.clone());
        }
    }
    let shown = typed.trim().trim_matches(['"', '\'']);
    match hits.as_slice() {
        [one] => Ok(one.1.path.clone()),
        [] => {
            if is_a_number(&t) {
                return Ok(typed.to_string());
            }
            let mut close: Vec<(u8, usize, String)> = Vec::new();
            for (i, a) in all.iter().enumerate() {
                if a.2 == Kind::Job || !is_wanted(job, a.0, a.2, wanted) {
                    continue;
                }
                // A slip of a letter in a short name, two in a long one.
                let slips = match t.chars().count() {
                    0..=3 => 0,
                    4..=6 => 1,
                    _ => 2,
                };
                let score = rank(&a.1.name, &t).or_else(|| (slips > 0 && letters_apart(&said_as(&a.1.name), &t) <= slips).then_some(3));
                if let Some(score) = score {
                    close.push((score, i, format!("{} ({})", a.1.name, a.1.path)));
                }
            }
            close.sort();
            if close.is_empty() {
                return Ok(typed.to_string());
            }
            Err(format!("Nothing in this job is called {shown:?}. Closest: {}", close.iter().take(3).map(|c| c.2.as_str()).collect::<Vec<_>>().join(", ")))
        }
        many => {
            let mut out = format!("{} things are called {shown:?}; type the number of one:", many.len());
            for (e, node, kind) in many.iter().take(10) {
                let at = where_said(job, *e, &node.path, *kind);
                out.push_str(&format!("\n  {}: {}, {at}", node.name, node.path));
            }
            if many.len() > 10 {
                out.push_str(&format!("\n  and {} more", many.len() - 10));
            }
            Err(out)
        }
    }
}

/// Everything in the job that has a name and that `text` fits, in the order above. Nothing is changed.
pub fn find_names(job: &mut Job, text: &str) -> Vec<NameFound> {
    let order = job.order.clone();
    let mut hits: Vec<((u8, u8, usize), NameFound)> = Vec::new();
    for (i, e) in order.into_iter().enumerate() {
        let (Some(node), Some(kind)) = (job.world.get::<Node>(e).cloned(), job.world.get::<Kind>(e).copied()) else { continue };
        if kind == Kind::Job {
            continue;
        }
        let Some(r) = rank(&node.name, text) else { continue };
        let (is, group) = is_and_group(job, e, kind);
        let level = level_of(job, &node.path);
        hits.push(((r, group, i), NameFound { path: node.path, name: node.name, kind, is, level, exact: r == 0, amount: None, line: None }));
    }
    hits.sort_by_key(|h| h.0);
    hits.into_iter().map(|h| h.1).collect()
}

/// The lines of the estimate that `text` fits, by their description, and what each comes to.
pub fn find_lines(job: &mut Job, text: &str) -> Vec<NameFound> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let sheet = view::estimate(job);
    let mut hits: Vec<((u8, usize), NameFound)> = Vec::new();
    for (i, l) in sheet.lines.iter().enumerate() {
        let Some(r) = rank(&l.description, text) else { continue };
        let level = level_of(job, &l.path);
        hits.push(((r, i), NameFound { path: l.path.clone(), name: l.element.clone(), kind: l.kind, is: "estimate line".into(), level, exact: r == 0, amount: l.amount.worked(), line: Some(l.description.clone()) }));
    }
    hits.sort_by_key(|h| h.0);
    hits.into_iter().map(|h| h.1).collect()
}

/// Names first, then lines of the estimate: one search.
pub fn find_in_job(job: &mut Job, text: &str) -> Vec<NameFound> {
    let mut out = find_names(job, text);
    out.extend(find_lines(job, text));
    out
}
