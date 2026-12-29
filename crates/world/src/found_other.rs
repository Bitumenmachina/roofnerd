//! What the field finds to be another thing than was drawn is still priced as what it was, and that is said until someone prices it
//! (contract 542E, call 542). The program does not guess the found thing's price, and does not let the question go.
//!
//! Ours. BIMCraft carries no money (DECISIONS.md call 45).
//!
//! Nothing new is saved. A price of its own on the thing says in its source what it is the price of, in the words a door made another type
//! has it in (`view::mark_price_kept`, contract 538I): `the price of "Air handler, vertical": made-up price`. Whoever prices the line
//! again writes another source, and the mark is gone with the old one. A line priced by a material or by a crew's rate has no price of its
//! own to say it on: what the thing was, and the materials its lines were priced by, stand at the end of the source of what it was found
//! to be. A door or a window of a type measured to another size is held the same way, for the one line that buys its unit.

use std::collections::{BTreeMap, BTreeSet};

use crate::building::Stood;
use crate::check::same_name;
use crate::components::*;
use crate::measured::MeasuredOn;
use crate::value::{Status, Val};
use crate::view::{self, marked_with, Estimate, SheetLine, KNOWN_PRICE_OF, PRICE_OF};
use crate::{Job, Len, Opening, OpeningType, Placed, Segment};

/// What opens the note on what a thing was found to be, for its lines with no price of their own.
const NOTE: &str = " [priced as \"";
/// What a line of the list to verify is called where it is an allowance's.
const ITS_ALLOWANCE: &str = "its allowance";
const PRICED_AS: &str = "priced as ";
const PRICE_IT: &str = ": price it";

/// Whether this value, as the screen names it, says what a thing is and not how big or where.
pub(crate) fn is_what_it_is(label: &str) -> bool {
    matches!(label, "what it is" | "type")
}

/// The value that says what a thing is: what it is, or its type by the type's path. None where the thing is priced by what it is
/// placed or made from (an item, the type of a wall or a floor) and so follows it.
fn held(job: &mut Job, path: &str) -> Option<Val<String>> {
    let e = job.find(path)?;
    let w = &job.world;
    let placed = w.get::<Placed>(e).filter(|c| c.item.is_none()).map(|c| c.what.clone());
    let run = || w.get::<Segment>(e).map(|c| c.type_name.clone());
    placed.or_else(run).or_else(|| w.get::<Stood>(e).map(|c| c.type_name.clone())).or_else(|| w.get::<Opening>(e).map(|c| c.type_name.clone()))
}

/// What a thing is called by what it is, and where that is from. None where nobody has said, and for a thing placed from an item.
pub(crate) fn called(job: &mut Job, path: &str) -> Option<(String, String)> {
    let v = held(job, path)?;
    let of = v.value?;
    let placed = job.find(path).is_some_and(|e| job.world.get::<Placed>(e).is_some());
    let name = match job.find(&of).and_then(|e| job.world.get::<Node>(e)) {
        Some(n) if !placed => n.name.clone(),
        _ => of,
    };
    Some((name, v.source))
}

/// The note at the end of a source: what the thing was priced as, and the materials its lines were priced by.
#[derive(Clone, Debug, PartialEq)]
struct Note {
    was: String,
    of: BTreeSet<String>,
}

fn plain(name: &str) -> String {
    name.replace('"', "'").replace('[', "(").replace(']', ")")
}

/// A source without the note this file puts at its end.
pub(crate) fn bare(source: &str) -> String {
    Note::read(source).0
}

impl Note {
    /// A source without its note, and the note.
    fn read(source: &str) -> (String, Option<Note>) {
        let whole = || (source.to_string(), None);
        let Some((before, rest)) = source.split_once(NOTE) else { return whole() };
        let Some((inside, after)) = rest.split_once("\"]") else { return whole() };
        let mut names = inside.split("\" by \"").map(str::to_string);
        let was = names.next().unwrap_or_default();
        (format!("{before}{after}"), Some(Note { was, of: names.collect() }))
    }
    fn on(&self, source: &str) -> String {
        let by: String = self.of.iter().map(|m| format!("\" by \"{m}")).collect();
        format!("{source}{NOTE}{}{by}\"]", self.was)
    }
}

/// What prices a line of the estimate, where it is no price of its own.
enum By {
    Own(String),
    Material(String),
    Crew,
}

fn priced_by(l: &SheetLine, cost: &Cost) -> Option<By> {
    let line = cost.lines.iter().find(|c| c.description == l.description)?;
    Some(match &l.material {
        _ if !line.priced_by_material() && line.unit_cost.value.is_some() => By::Own(line.unit_cost.source.clone()),
        Some(m) => By::Material(plain(m)),
        None => By::Crew,
    })
}

/// What a price's own source says it is the price of, where that is another thing than this one is.
fn price_of<'a>(source: &'a str, now: &str) -> Option<&'a str> {
    let (of, _) = marked_with(KNOWN_PRICE_OF, source).or_else(|| marked_with(PRICE_OF, source))?;
    (!same_name(of, now)).then_some(of)
}

/// A thing at the price of what it was before the field found it to be another.
#[derive(Clone, Debug, PartialEq)]
pub struct StillPriced {
    pub path: String,
    pub name: String,
    /// What it is priced as: one name, unless it was found twice and priced in part between.
    pub priced_as: String,
    /// What it is, and whether that is Known: found, and not only said.
    pub is: String,
    pub found: bool,
    /// Its lines at the old price, each by its words, and what they come to.
    pub lines: Vec<String>,
    pub dollars: f64,
}

impl StillPriced {
    /// Whether this line of it is at the old price.
    pub(crate) fn has(&self, line: &str) -> bool {
        self.lines.iter().any(|l| l == line)
    }
    /// "priced as Air handler, vertical; found Air handler, horizontal: price it". Of a door or a window, whose size is what changed, "now".
    pub fn said(&self) -> String {
        format!("{PRICED_AS}{}; {} {}{PRICE_IT}", self.priced_as, if self.found { "found" } else { "now" }, self.is)
    }
    /// The same as a sentence of the list to verify.
    pub(crate) fn sentence(&self) -> String {
        format!("{}.", view::first_capital(&self.said()))
    }
    /// As the reply to the finding says it: "still priced as Air handler, vertical: 1 line, $4,300.00; price it as found".
    pub fn reply(&self) -> String {
        format!("still {PRICED_AS}{}: {}, {}; price it{}", self.priced_as, view::so_many(self.lines.len(), "line"), view::money(self.dollars), if self.found { " as found" } else { "" })
    }
}

/// Whether a sentence of the list to verify is this one.
pub(crate) fn is_sentence(said: &str) -> bool {
    said.strip_suffix('.').is_some_and(|s| s.starts_with("Priced as ") && s.ends_with(PRICE_IT))
}

/// What is said on a line of the estimate that is at the old price.
pub fn on_line(still: &[StillPriced], line: &SheetLine) -> Option<String> {
    still.iter().find(|s| s.path == line.path && s.has(&line.description)).map(StillPriced::said)
}

/// Everything in the totals at the price of what it was, in the order of the estimate. A crew's hour costs the same whatever it is spent
/// on, so a thing with a price besides its hours has been priced again once no such price is the old one's; its hours are named with
/// the rest until then.
pub fn still_priced(job: &mut Job, est: &Estimate) -> Vec<StillPriced> {
    let mut order: Vec<&str> = Vec::new();
    let mut on: BTreeMap<&str, Vec<&SheetLine>> = BTreeMap::new();
    for l in est.lines.iter().filter(|l| l.counts() && l.amount.value.is_some_and(|x| x != 0.0)) {
        on.entry(&l.path).or_insert_with(|| { order.push(&l.path); Vec::new() }).push(l);
    }
    for (path, _, _) in &est.allowance_on {
        on.entry(path).or_insert_with(|| { order.push(path); Vec::new() });
    }
    let mut out = Vec::new();
    for path in order {
        let Some((now, source)) = called(job, path) else { continue };
        let Some(e) = job.find(path) else { continue };
        if job.world.get::<Opening>(e).is_some() {
            out.extend(unit_still_priced(job, path, e, &on[path], &now, &source));
            continue;
        }
        let note = Note::read(&source).1.filter(|n| !same_name(&n.was, &plain(&now)));
        // Each price on it: its words, dollars, whether it is by the hour, and what it is the price of where that is not this.
        let mut each: Vec<(String, f64, bool, Option<String>)> = Vec::new();
        if let Some(cost) = job.world.get::<Cost>(e) {
            for l in &on[path] {
                let old = match priced_by(l, cost) {
                    Some(By::Own(source)) => price_of(&source, &now).map(str::to_string),
                    Some(By::Material(m)) => note.as_ref().filter(|n| n.of.contains(&m)).map(|n| n.was.clone()),
                    Some(By::Crew) => note.as_ref().map(|n| n.was.clone()),
                    None => None,
                };
                each.push((l.description.clone(), l.amount.value.unwrap_or(0.0), l.priced.unit == HOURS, old));
            }
        }
        for (_, _, d) in est.allowance_on.iter().filter(|a| a.0 == path) {
            let old = job.world.get::<Allowance>(e).and_then(|a| price_of(&a.rate.source, &now)).map(str::to_string);
            each.extend(d.value.filter(|x| *x != 0.0).map(|x| (ITS_ALLOWANCE.to_string(), x, false, old)));
        }
        let all_hours = each.iter().all(|p| p.2);
        if !each.iter().any(|p| p.3.is_some() && (all_hours || !p.2)) {
            continue;
        }
        let old: Vec<_> = each.into_iter().filter_map(|(line, x, _, of)| Some((line, x, of?))).collect();
        let mut names: Vec<String> = Vec::new();
        for (_, _, of) in &old {
            if !names.contains(of) {
                names.push(of.clone());
            }
        }
        out.push(StillPriced {
            path: path.to_string(),
            name: job.world.get::<Node>(e).map(|n| n.name.clone()).unwrap_or_default(),
            priced_as: view::listed(&names),
            is: now,
            found: held(job, path).is_some_and(|v| v.status == Status::Known),
            dollars: crate::lines::cents(old.iter().map(|p| p.1).sum()),
            lines: old.into_iter().map(|p| p.0).collect(),
        });
    }
    out
}

/// The line that buys a door or a window: the dearest thing on it that is not a crew's hours, where that is bought by the each. One bought
/// by its size has no such line, for its price followed.
fn unit_line<'a>(on: &[&'a SheetLine]) -> Option<&'a SheetLine> {
    let dearest = on.iter().copied().filter(|l| l.priced.unit != HOURS).max_by(|a, b| a.amount.value.unwrap_or(0.0).total_cmp(&b.amount.value.unwrap_or(0.0)))?;
    (dearest.priced.unit == "EA").then_some(dearest)
}

/// A door or a window whose unit is at the price of the size or the type it was (contract 542E point 6, and 538I's marks).
fn unit_still_priced(job: &mut Job, path: &str, e: bevy_ecs::entity::Entity, on: &[&SheetLine], now: &str, source: &str) -> Option<StillPriced> {
    let line = unit_line(on)?;
    let was = match priced_by(line, job.world.get::<Cost>(e)?)? {
        By::Own(source) => price_of(&source, now).map(str::to_string),
        By::Material(m) => match Note::read(source).1.filter(|n| n.of.contains(&m)) {
            Some(n) => Some(n.was),
            None if view::priced_by_its_type(job, e) => None,
            None => marked_with(view::IN_PLACE_OF, source).map(|(was, _)| was.to_string()),
        },
        By::Crew => None,
    }
    .filter(|was| !same_name(was, &plain(now)))?;
    // A type not called by its size is told from what it was by its size.
    let is = match held(job, path).and_then(|v| v.value).and_then(|t| Sized::of(job, &t)) {
        Some(size) if was.starts_with(&format!("{}, ", plain(now))) => size.with_its_size(),
        _ => now.to_string(),
    };
    Some(StillPriced {
        path: path.to_string(),
        name: job.world.get::<Node>(e).map(|n| n.name.clone()).unwrap_or_default(),
        priced_as: was,
        is,
        found: false,
        lines: vec![line.description.clone()],
        dollars: line.amount.value.unwrap_or(0.0),
    })
}

/// A door's or a window's type before it is measured: what it is called, and its size.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sized {
    pub name: String,
    pub width: Val<Len>,
    pub height: Val<Len>,
}

impl Sized {
    pub fn of(job: &mut Job, path: &str) -> Option<Sized> {
        let e = job.find(path)?;
        let t = job.world.get::<OpeningType>(e)?;
        Some(Sized { name: job.world.get::<Node>(e)?.name.clone(), width: t.width.clone(), height: t.height.clone() })
    }
    fn as_large_as(&self, other: &Sized) -> bool {
        let alike = |a: &Val<Len>, b: &Val<Len>| a.feet().zip(b.feet()).map_or(a.value == b.value, |(a, b)| (a - b).abs() < 1.0e-6);
        alike(&self.width, &other.width) && alike(&self.height, &other.height)
    }
    /// "Picture window, 5 ft × 5 ft".
    fn with_its_size(&self) -> String {
        let said = |v: &Val<Len>| v.value.as_ref().map_or("size not known".to_string(), |x| crate::units::show_length(x, &v.unit));
        format!("{}, {} × {}", self.name, said(&self.width), said(&self.height))
    }
}

/// A door's or a window's type has another size now: each of it whose unit's line kept its price is at the price of the size it was. No
/// figure moves. `priced` names the lines given a price with the change, each by its thing.
pub(crate) fn resized(job: &mut Job, of: &str, was: &Sized, priced: &[(String, String)]) -> Result<(), String> {
    let Some(now) = Sized::of(job, of).filter(|now| !now.as_large_as(was)) else { return Ok(()) };
    let (was, now) = if was.name == now.name { (was.with_its_size(), now.with_its_size()) } else { (was.name.clone(), now.name) };
    let each: Vec<String> = view::elements(job).into_iter().filter(|e| e.kind.is_opening()).map(|e| e.path).collect();
    job.derive();
    let est = view::estimate(job);
    for path in each {
        let (Some(e), Some(held)) = (job.find(&path), held(job, &path)) else { continue };
        if held.value.as_deref() != Some(of) {
            continue;
        }
        let on: Vec<&SheetLine> = est.lines.iter().filter(|l| l.path == path && l.counts() && l.amount.value.is_some_and(|x| x != 0.0)).collect();
        let Some(line) = unit_line(&on).filter(|l| !priced.iter().any(|(p, d)| *p == path && *d == l.description)) else { continue };
        let Some(mut cost) = job.world.get::<Cost>(e).cloned() else { continue };
        let (bare, had) = Note::read(&held.source);
        match priced_by(line, &cost) {
            Some(By::Own(_)) => {
                for l in cost.lines.iter_mut().filter(|l| l.description == line.description) {
                    mark(&mut l.unit_cost, &was, &now, true);
                }
                job.put(&path, cost)?;
            }
            // Measured twice, it is still the price of the size it was first.
            Some(By::Material(m)) => {
                let first = had.filter(|n| n.of.contains(&m)).map_or(plain(&was), |n| n.was);
                let source = if same_name(&first, &plain(&now)) { bare } else { Note { was: first, of: BTreeSet::from([m]) }.on(&bare) };
                write_source(job, &path, source)?;
            }
            _ => {}
        }
    }
    job.derive();
    Ok(())
}

/// What the field wrote where a thing is, that is no name for what it is (contract 542E point 5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum NoName {
    /// It is not there: kept as the field's note, and it is still a question.
    Gone,
    /// Nobody could say: nothing changes.
    NotSaid,
}

pub(crate) fn no_name(text: &str) -> Option<NoName> {
    let said = text.trim().trim_end_matches('.').to_lowercase();
    match said.split_whitespace().collect::<Vec<_>>().join(" ").as_str() {
        "not there" | "none" | "not installed" | "removed" | "gone" | "missing" => Some(NoName::Gone),
        "" | "unknown" | "not known" | "n/a" | "na" => Some(NoName::NotSaid),
        x if x.chars().all(|c| c == '?') => Some(NoName::NotSaid),
        _ => None,
    }
}

/// Why such words are not taken, on the field's sheet and typed alike.
pub(crate) const NOT_SAID: &str = "it does not say what it is, and nothing is changed";

/// What to do about a thing that is not there.
pub(crate) fn take_it_out(path: &str) -> String {
    format!("to take it out of the job: remove {path}")
}

/// Words typed as what a placed thing is that are the field's note on it, as on the field's sheet: it is not renamed by them. What it is
/// is a question again where the drawing alone had said it. None where the words are a name.
pub(crate) fn noted(job: &mut Job, path: &str, name: &str, typed: &str, source: &str) -> Result<Option<(String, Vec<String>)>, String> {
    let Some(mut c) = job.find(path).and_then(|e| job.world.get::<Placed>(e)).cloned() else { return Ok(None) };
    let gone = match no_name(typed) {
        Some(NoName::NotSaid) if typed.trim().is_empty() => return Err(format!("{name}: nothing is written for what it is, and nothing is changed")),
        Some(NoName::NotSaid) => return Err(format!("{name}: \"{}\": {NOT_SAID}", typed.trim())),
        Some(NoName::Gone) => true,
        None if crate::fieldsheet::says_not_so(typed) => false,
        None => return Ok(None),
    };
    c.what.source = crate::fieldsheet::with_note(&c.what.source, typed, source);
    if c.what.status == Status::Known {
        c.what.status = Status::Assumed;
    }
    let stays = match &c.what.value {
        Some(what) => format!("it stays {what}, Assumed, still to verify"),
        None => "it is still not known, still to verify".to_string(),
    };
    job.put(path, c)?;
    Ok(Some((format!("{name}: noted \"{}\"; {stays}", typed.trim()), gone.then(|| take_it_out(path)).into_iter().collect())))
}

/// A thing placed that is called by what it was ("heat pump", drawn as "Heat pump, outdoor unit") is called what it was found to be, on
/// every page that names it. A name of its own ("the unit by the stairs") stays.
fn renamed(job: &mut Job, path: &str, was: &str, now: &str) -> Option<String> {
    let e = job.find(path)?;
    job.world.get::<Placed>(e)?;
    let node = job.world.get::<Node>(e)?.clone();
    let words = |s: &str| -> Vec<String> { crate::check::plain_name(s).split_whitespace().map(str::to_string).collect() };
    let called = node.name.rsplit_once(' ').filter(|(_, n)| n.parse::<usize>().is_ok()).map_or(node.name.as_str(), |(first, _)| first);
    let (called, what) = (words(called), words(was));
    if called.is_empty() || !called.iter().all(|w| what.contains(w)) {
        return None;
    }
    let parent = node.parent.clone().unwrap_or_default();
    let taken = job.children().remove(&parent).unwrap_or_default();
    let free = |name: &String| taken.get(name).is_none_or(|p| p == path);
    let name = std::iter::once(now.to_string()).chain((2..).map(|n| format!("{now} {n}"))).find(free)?;
    if name == node.name {
        return None;
    }
    job.world.get_mut::<Node>(e)?.name = name.clone();
    Some(format!("it is called {name} now"))
}

/// A price of its own marked as the price of what the thing was, and Assumed where it was Known; its mark taken off where the thing is
/// that after all.
fn mark(v: &mut Val<f64>, was: &str, now: &str, another: bool) {
    let marked = marked_with(KNOWN_PRICE_OF, &v.source).map(|m| (m, true)).or_else(|| marked_with(PRICE_OF, &v.source).map(|m| (m, false)));
    match marked.map(|((of, source), known)| (same_name(of, now), source.to_string(), known)) {
        Some((true, source, known)) => (v.source, v.status) = (source, if known { Status::Known } else { v.status }),
        Some(_) => {}
        None if another && v.value.is_some() => {
            v.source = format!("{}{}\": {}", if v.status == Status::Known { KNOWN_PRICE_OF } else { PRICE_OF }, plain(was), v.source);
            v.status = Status::Assumed;
        }
        None => {}
    }
}

/// The source of what a thing is, changed; the day it was measured is kept beside it by its source, and goes with it.
fn write_source(job: &mut Job, path: &str, source: String) -> Result<(), String> {
    let Some(e) = job.find(path) else { return Ok(()) };
    let had = held(job, path).map(|v| v.source);
    if had.as_ref() == Some(&source) {
        return Ok(());
    }
    if let Some(mut c) = job.world.get::<Placed>(e).cloned() {
        c.what.source = source.clone();
        job.put(path, c)?;
    } else if let Some(mut c) = job.world.get::<Segment>(e).cloned() {
        c.type_name.source = source.clone();
        job.put(path, c)?;
    } else if let Some(mut c) = job.world.get::<Stood>(e).cloned() {
        c.type_name.source = source.clone();
        job.put(path, c)?;
    } else if let Some(mut c) = job.world.get::<Opening>(e).cloned() {
        c.type_name.source = source.clone();
        job.put(path, c)?;
    }
    if let Some(mut days) = job.world.get::<MeasuredOn>(e).cloned() {
        for (label, t) in days.0.iter_mut() {
            if is_what_it_is(label) && Some(&t.source) == had.as_ref() {
                t.source = source.clone();
            }
        }
        job.put(path, days)?;
    }
    Ok(())
}

/// A thing that was `was` (what it was called, and where that was from) has been looked at, and is what the job has it as now: what
/// prices it is marked as the price of what it was. `priced` names the lines given a price with the finding. No figure moves. What is
/// to be said of it comes back: nothing where it is what it was.
pub(crate) fn found(job: &mut Job, path: &str, was: &(String, String), priced: &[String]) -> Result<Vec<String>, String> {
    let (Some((now, source)), Some(e)) = (called(job, path), job.find(path)) else { return Ok(Vec::new()) };
    let another = !same_name(&was.0, &now);
    let renamed = if another { renamed(job, path, &was.0, &now) } else { None };
    if let Some(mut cost) = job.world.get::<Cost>(e).cloned() {
        let before = cost.clone();
        for l in cost.lines.iter_mut().filter(|l| !l.priced_by_material() && !priced.contains(&l.description)) {
            mark(&mut l.unit_cost, &was.0, &now, another);
        }
        if cost != before {
            job.put(path, cost)?;
        }
    }
    if let Some(mut allowance) = job.world.get::<Allowance>(e).cloned() {
        let before = allowance.clone();
        mark(&mut allowance.rate, &was.0, &now, another);
        if allowance != before {
            job.put(path, allowance)?;
        }
    }
    job.derive();
    let est = view::estimate(job);
    let had = Note::read(&was.1).1;
    let bare = Note::read(&source).0;
    let mut note = had.clone().unwrap_or(Note { was: plain(&was.0), of: BTreeSet::new() });
    // The lines with no price of their own: found to be another again, they are still the price of what it was first.
    let mut any = had.is_some();
    if let (true, Some(cost)) = (another, job.world.get::<Cost>(e)) {
        for l in est.lines.iter().filter(|l| l.path == path && l.amount.value.is_some() && !priced.contains(&l.description)) {
            match priced_by(l, cost) {
                Some(By::Material(m)) => {
                    any = true;
                    note.of.insert(m);
                }
                Some(By::Crew) => any = true,
                _ => {}
            }
        }
    }
    let source = if any && !same_name(&note.was, &plain(&now)) { note.on(&bare) } else { bare };
    write_source(job, path, source)?;
    let still = if another { still_priced(job, &est).into_iter().find(|s| s.path == path).map(|s| s.reply()) } else { None };
    Ok(renamed.into_iter().chain(still).collect())
}

/// A line priced by a material, where a person says the material's price stands for what the thing was found to be: it is asked no more.
/// What is said of it; None where it was not asked.
pub(crate) fn stands(job: &mut Job, path: &str, material: &str) -> Result<Option<String>, String> {
    let Some((now, source)) = called(job, path) else { return Ok(None) };
    let (bare, Some(mut note)) = Note::read(&source) else { return Ok(None) };
    if !note.of.remove(&plain(material)) {
        return Ok(None);
    }
    let source = if note.of.is_empty() { bare } else { note.on(&bare) };
    write_source(job, path, source)?;
    Ok(Some(format!("the price stands for {now}")))
}
