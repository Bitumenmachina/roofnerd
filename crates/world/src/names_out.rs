//! What is written out, in the names on the screen (DECISIONS.md call 464 part D): a thing is said as the estimate and the
//! window call it, and never by its place in the file; the reference a sheet is read back by is the thing's number, which
//! it keeps for good; walls are counted and not listed; a window or a door goes to the yard by its size; and what the
//! field's list is to verify is given as drawn.
//!
//! Ours. BIMCraft writes out no sheet of its takeoff.

use std::collections::HashMap;

use crate::building::{Opening, OpeningType, RoomLine, Segment, Wall};
use crate::components::{Footprint, Node};
use crate::export::yard_rows;
use crate::units::{self, feet_as_ft_in};
use crate::value::Status;
use crate::view::{self, Estimate, SheetLine};
use crate::{geom, vif, Cost, Job, Kind, Measure, Val, P2};

/// What each thing of a job is called, and its number.
pub struct Names {
    /// By path: its own name; its name with its level, where more than one level has things of its kind; and its kind.
    of: HashMap<String, (String, String, Kind)>,
    /// The thing each number is of; none where a file gives one number to two things.
    by_number: HashMap<u32, Option<String>>,
}

/// The number a path ends in: 117 of `wall-0117`.
fn number_in(path: &str) -> Option<u32> {
    path.rsplit_once('-')?.1.parse().ok()
}

impl Names {
    pub fn of(job: &mut Job) -> Names {
        let with_level = crate::editing::stretch::names_of(job);
        let root = job.root();
        let mut of = HashMap::new();
        let mut by_number: HashMap<u32, Option<String>> = HashMap::new();
        let mut q = job.world.query::<(bevy_ecs::entity::Entity, &Node, &Kind)>();
        for (e, n, k) in q.iter(&job.world) {
            let name = match (e == root, n.name.is_empty()) {
                (true, _) => "the job".to_string(),
                (_, true) => format!("{} {}", k.said(), number_in(&n.path).unwrap_or_default()),
                _ => n.name.clone(),
            };
            let called = if e == root { name.clone() } else { with_level.get(&n.path).cloned().unwrap_or_else(|| name.clone()) };
            of.insert(n.path.clone(), (name, called, *k));
            if let Some(number) = number_in(&n.path) {
                by_number.entry(number).and_modify(|p| *p = None).or_insert_with(|| Some(n.path.clone()));
            }
        }
        Names { of, by_number }
    }

    /// Each path in a text the job has a thing at: where it starts and ends.
    fn paths_in<'a>(&self, text: &'a str) -> Vec<(usize, &'a str)> {
        let part = |c: char| c.is_ascii_alphanumeric() || c == '-';
        let mut out = Vec::new();
        let mut at = 0;
        for word in text.split(|c: char| !part(c)) {
            if word.contains('-') && self.of.contains_key(word) {
                out.push((at, word));
            }
            at += word.len();
            at += text[at..].chars().next().map_or(0, char::len_utf8);
        }
        out
    }

    /// A text with each thing in it said by its name: "wall 1 (wall-0117)" is "wall 1", and "wall-0117" is "wall 1".
    pub fn said(&self, text: &str) -> String {
        let mut out = String::new();
        let mut from = 0;
        for (at, path) in self.paths_in(text) {
            let (name, called, _) = &self.of[path];
            let end = at + path.len();
            let before = &text[from..at];
            match before.strip_suffix(" (") {
                Some(words) if text[end..].starts_with(')') && (words.ends_with(name.as_str()) || words.ends_with(called.as_str())) => {
                    out.push_str(words);
                    from = end + 1;
                }
                _ => {
                    out.push_str(before);
                    out.push_str(called);
                    from = end;
                }
            }
        }
        out.push_str(&text[from..]);
        out
    }

    /// A text with a list of things of one kind counted: "wall 1 (wall-0117), wall 2 (wall-0118) and wall 3 (wall-0119)" is
    /// "3 walls". One alone is left as it is.
    fn counted(&self, text: &str) -> String {
        // Each "name (path)": where it starts, where it ends, and its kind.
        let things: Vec<(usize, usize, Kind)> = self
            .paths_in(text)
            .into_iter()
            .filter_map(|(at, path)| {
                let (name, called, kind) = &self.of[path];
                let words = text[..at].strip_suffix(" (")?;
                let named = [called, name].into_iter().find(|n| words.ends_with(n.as_str()))?;
                text[at + path.len()..].starts_with(')').then(|| (words.len() - named.len(), at + path.len() + 1, *kind))
            })
            .collect();
        let mut out = String::new();
        let mut from = 0;
        let mut i = 0;
        while i < things.len() {
            let mut last = i;
            while last + 1 < things.len() && things[last + 1].2 == things[i].2 && matches!(&text[things[last].1..things[last + 1].0], ", " | " and ") {
                last += 1;
            }
            if last > i {
                out.push_str(&text[from..things[i].0]);
                out.push_str(&things[i].2.so_many(last - i + 1));
                from = things[last].1;
            }
            i = last + 1;
        }
        out.push_str(&text[from..]);
        out
    }

    /// A line's note for a sheet that leaves the job, in names, a list of walls counted.
    pub(crate) fn note(&self, text: &str) -> String {
        self.said(&self.counted(text))
    }

    /// What a sheet calls a thing by, to find it again: its number. (Its path, where a file gives one number to two things.)
    pub fn number(&self, path: &str) -> String {
        number_in(path).filter(|n| self.by_number.get(n).is_some_and(|p| p.as_deref() == Some(path))).map(|n| n.to_string()).unwrap_or_else(|| path.to_string())
    }

    /// The thing a sheet's reference names: by its number, or by its path on a sheet written before call 464. A number the
    /// job has no thing of is given back as it is, and finds nothing.
    pub fn path(&self, reference: &str) -> String {
        reference.parse().ok().and_then(|n: u32| self.by_number.get(&n).cloned().flatten()).unwrap_or_else(|| reference.to_string())
    }
}

/// Every cell of words of what is written out, in names. A line's Ref, which finds it again, is left as it is.
pub(crate) fn in_names(names: &Names, mut sheets: Vec<crate::export::OutSheet>) -> Vec<crate::export::OutSheet> {
    for cell in sheets.iter_mut().flat_map(|s| &mut s.rows).flatten() {
        if let crate::export::Out::Text(words) = cell {
            if !crate::export::read_ref(words).is_some_and(|(thing, _)| names.of.contains_key(&thing)) {
                *words = names.said(words);
            }
        }
    }
    sheets
}

/// A thing a note is of: its path, its name and its kind.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place {
    path: String,
    name: String,
    kind: Kind,
}

impl Place {
    pub fn of(l: &SheetLine) -> Place {
        Place { path: l.path.clone(), name: crate::export::on(l), kind: l.kind }
    }
    /// Whether its name is only its kind and a number ("plane 4"): nothing is lost where it is counted.
    fn only_numbered(&self) -> bool {
        self.name.rsplit_once(' ').is_some_and(|(what, n)| (what == self.kind.stem() || what == self.kind.said()) && n.chars().all(|c| c.is_ascii_digit()))
    }
}

/// So many places in a few words (call 464 part D): one by its name; walls, and things named only by a number, counted, kind
/// by kind; a room or a thing with a name of its own named.
pub(crate) fn places_said(places: &[Place]) -> String {
    let mut once: Vec<&Place> = Vec::new();
    for p in places {
        if !once.iter().any(|q| q.path == p.path) {
            once.push(p);
        }
    }
    let counted = |p: &Place| p.kind == Kind::Wall || p.only_numbered();
    let mut said: Vec<String> = Vec::new();
    let mut kinds: Vec<Kind> = Vec::new();
    for p in &once {
        let alike = once.iter().filter(|q| q.kind == p.kind && counted(q)).count();
        if !counted(p) || alike == 1 {
            // Two baths are said once, as they were.
            if !said.contains(&p.name) {
                said.push(p.name.clone());
            }
        } else if !kinds.contains(&p.kind) {
            kinds.push(p.kind);
            said.push(p.kind.so_many(alike));
        }
    }
    said.join(", ")
}

/// What a window or a door is, in width by height, as its type has it (`3' 0" × 4' 0"`), to the eighth of an inch a tape is
/// read to (a door drawn 6.67 ft high is 6' 8"), and how sure that is.
fn opening_size(job: &mut Job, path: &str) -> Option<(String, Status)> {
    let e = job.find(path)?;
    let type_name = job.world.get::<Opening>(e)?.type_name.clone();
    let t = type_name.value.as_deref().and_then(|t| job.find(t)).and_then(|t| job.world.get::<OpeningType>(t));
    Some(match t.map(|t| (t.width.feet(), t.height.feet(), t.width.status.max(t.height.status).max(type_name.status))) {
        Some((Some(w), Some(h), status)) => (format!("{} × {}", feet_as_ft_in(w, 8), feet_as_ft_in(h, 8)), status),
        _ => ("size not known".to_string(), Status::Unknown),
    })
}

/// One row of the yard's sheet: what is bought, its unit, the lines, and for a window or a door its size and how sure that is.
pub(crate) struct YardRow<'a> {
    pub what: String,
    pub unit: String,
    pub size: Option<(String, Status)>,
    pub lines: Vec<&'a SheetLine>,
}

/// Whether a line is a window or a door itself, bought by its size: counted by the EA, on a window or a door, in Doors and
/// Windows or in no division; and not its hardware, which goes on any size.
pub(crate) fn is_sized(l: &SheetLine) -> bool {
    let words = l.description.to_lowercase();
    l.kind.is_opening()
        && l.priced.unit.eq_ignore_ascii_case("EA")
        && l.division.is_none_or(|d| d.number() == 8)
        && !["hardware", "lockset", "hinge", "closer"].iter().any(|w| words.contains(w))
}

/// A window or a door as a yard's row has it: its size as a schedule writes it (`3'-0" x 5'-0"`); then a window's type, by its
/// name, or a door's hand or how it opens (`hands`: `building::hand::said`), its mark taken into the size's.
pub(crate) fn sized_as(job: &mut Job, l: &SheetLine, hands: &HashMap<String, String>) -> Option<(String, Status)> {
    let (size, status) = opening_size(job, &l.path)?;
    let size = size.replace("' ", "'-").replace('×', "x");
    if l.kind == Kind::Door {
        let Some(hand) = hands.get(&l.path) else { return Some((size, status)) };
        return Some(match hand.strip_suffix(" (Assumed)") {
            Some(hand) => (format!("{size}, {hand}"), status.max(Status::Assumed)),
            None => (format!("{size}, {hand}"), status),
        });
    }
    let type_name = job.find(&l.path).and_then(|e| job.world.get::<Opening>(e)?.type_name.value.clone());
    let name = type_name.and_then(|t| job.find(&t)).and_then(|t| job.world.get::<Node>(t)).map(|n| n.name.replace(';', ","));
    // "Window 3 ft × 4 ft" is no more than its size.
    let named = |name: &String| name.to_lowercase().split(|c: char| !c.is_alphabetic()).any(|w| !["", "window", "opening", "ft", "in", "x", "by"].contains(&w));
    Some((if let (Some(name), true) = (name.filter(named), status != Status::Unknown) { format!("{size}, {name}") } else { size }, status))
}

/// The rows of the yard's sheet as they go out: `yard_rows`, with windows a row for each size and type, and doors one for each
/// size, way of opening and hand (contract 469Y).
pub(crate) fn yard_rows_by_size<'a>(job: &mut Job, est: &'a Estimate) -> Vec<YardRow<'a>> {
    let hands = crate::building::hand::said(job);
    let mut out: Vec<YardRow> = Vec::new();
    for (what, unit, lines) in yard_rows(est) {
        let first = out.len();
        for l in lines {
            let size = if is_sized(l) { sized_as(job, l, &hands) } else { None };
            let alike = |r: &YardRow| r.size.as_ref().map(|s| &s.0) == size.as_ref().map(|s| &s.0);
            match out[first..].iter_mut().find(|r| alike(r)) {
                Some(r) => {
                    if let (Some(held), Some(new)) = (&mut r.size, &size) {
                        held.1 = held.1.max(new.1);
                    }
                    r.lines.push(l);
                }
                None => out.push(YardRow { what: what.clone(), unit: unit.clone(), size, lines: vec![l] }),
            }
        }
    }
    out
}

/// How far an outline goes each way: `24' 0" × 16' 0" overall`.
fn overall(points: &Val<Vec<P2>>) -> Option<String> {
    let d = units::coord_divisor(&points.unit).ok()?;
    let points = points.value.as_ref().filter(|p| !p.is_empty())?;
    let across = |i: usize| {
        let (low, high) = points.iter().fold((f64::MAX, f64::MIN), |(low, high), p| (low.min(p[i]), high.max(p[i])));
        feet_as_ft_in((high - low) / d, 16)
    };
    Some(format!("{} × {} overall", across(0), across(1)))
}

/// What the job has now for each value a question asks about, so that a man with a tape has something to set his reading
/// against: "height 8 ft; type Outside, 6 in; wall line 24' 0" long". A line drawn is said by its length and an outline by
/// how far it goes each way: points on the plan are nothing to a tape. Nothing for a clash, whose own words say by how much.
pub(crate) fn as_drawn(job: &mut Job, names: &Names, list: &vif::Vif) -> Vec<String> {
    let elements: HashMap<String, Vec<view::Row>> = view::elements(job).into_iter().map(|e| (e.path, e.rows)).collect();
    list.questions
        .iter()
        .map(|q| {
            let Some(e) = job.find(&q.path) else { return String::new() };
            let mut said = Vec::new();
            // What is measured, then what is checked, as What to do has them.
            for (label, _, _) in q.values.iter().filter(|v| v.2).chain(q.values.iter().filter(|v| !v.2)) {
                // A quantity typed on a cost line: its words hold the figure.
                if label.starts_with('"') && job.world.get::<Cost>(e).is_some() {
                    said.push(label.clone());
                    continue;
                }
                let w = &job.world;
                let line = w.get::<Wall>(e).and_then(Wall::line_ft).or_else(|| w.get::<RoomLine>(e).and_then(RoomLine::line_ft)).or_else(|| w.get::<Segment>(e).and_then(Segment::line_ft));
                let text = elements.get(&q.path).and_then(|rows| rows.iter().find(|r| !r.derived && r.label == *label)).map(|r| names.said(&r.text));
                let word = label.replace('_', " ");
                said.push(match (label.as_str(), text) {
                    ("wall line" | "footing line" | "line" | "line on the plan", _) if line.is_some() => format!("{word} {} long", line.map(|[a, b]| feet_as_ft_in(geom::dist(a, b), 16)).unwrap_or_default()),
                    ("boundary", _) if w.get::<crate::building::Floor>(e).is_some_and(|f| f.boundary.value.is_some()) => format!("boundary {}", w.get::<crate::building::Floor>(e).and_then(|f| overall(&f.boundary)).unwrap_or_default()),
                    ("footprint", _) if w.get::<Footprint>(e).is_some_and(|f| f.points.value.is_some()) => format!("footprint {}", w.get::<Footprint>(e).and_then(|f| overall(&f.points)).unwrap_or_default()),
                    ("a point inside it", _) => match w.get::<Measure>(e).and_then(|m| m.0.get("floor_area")).and_then(|d| d.value.map(|x| (x, d.unit.clone()))) {
                        Some((x, unit)) => format!("floor area {} {unit}", view::figure(x, 2)),
                        None => "floor area not known".to_string(),
                    },
                    (_, None) => format!("{word} not known"),
                    (_, Some(t)) if t.is_empty() || t == "unknown" => format!("{word} not known"),
                    ("type", Some(t)) if q.kind.is_opening() => format!("type {t}, {}", opening_size(job, &q.path).map(|s| s.0).unwrap_or_default()),
                    (_, Some(t)) => format!("{word} {t}"),
                });
            }
            said.join("; ")
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_are_counted_and_a_room_is_named() {
        let of = |path: &str, name: &str, kind: Kind| Place { path: path.into(), name: name.into(), kind };
        let walls: Vec<Place> = (1..=4).map(|n| of(&format!("wall-000{n}"), &format!("wall {n}"), Kind::Wall)).collect();
        assert_eq!(places_said(&walls), "4 walls");
        assert_eq!(places_said(&walls[1..2]), "wall 2");
        let mixed = [walls[0].clone(), of("room-0009", "Living", Kind::Room), walls[1].clone(), walls[1].clone(), of("room-0010", "Office", Kind::Room)];
        assert_eq!(places_said(&mixed), "2 walls, Living, Office");
        // A wall with a name of its own is a wall; two rooms of one name are said once.
        assert_eq!(places_said(&[of("wall-0001", "north wall", Kind::Wall), walls[1].clone()]), "2 walls");
        assert_eq!(places_said(&[of("room-0001", "bath", Kind::Room), of("room-0002", "bath", Kind::Room)]), "bath");
    }

    #[test]
    fn a_run_of_walls_in_a_note_is_counted_and_one_alone_is_named() {
        let named = |n: u32, kind: Kind, name: &str| (format!("{}-{n:04}", kind.stem()), (name.to_string(), name.to_string(), kind));
        let names = Names { of: [named(1, Kind::Wall, "wall 1"), named(2, Kind::Wall, "wall 2"), named(3, Kind::Wall, "wall 3"), named(4, Kind::Room, "Living")].into(), by_number: HashMap::new() };
        assert_eq!(names.note("its outline counts on wall 1 (wall-0001), wall 2 (wall-0002) and wall 3 (wall-0003), whose heights are assumed"), "its outline counts on 3 walls, whose heights are assumed");
        assert_eq!(names.note("it counts on wall 1 (wall-0001), whose height is assumed"), "it counts on wall 1, whose height is assumed");
        assert_eq!(names.note("wall 1 (wall-0001) and Living (room-0004)"), "wall 1 and Living");
        assert_eq!(names.note("nothing named"), "nothing named");
    }

    /// A floor drawn by its corners is asked for its boundary: an L 24' 6" by 16' 6" over all.
    #[test]
    fn an_outline_is_said_by_how_far_it_goes_each_way() {
        let l = vec![[0.0, 0.0], [24.5, 0.0], [24.5, 8.0], [10.0, 8.0], [10.0, 16.5], [0.0, 16.5]];
        assert_eq!(overall(&Val::assumed(l, "ft", "made up")).as_deref(), Some("24' 6\" × 16' 6\" overall"));
        assert_eq!(overall(&Val::assumed(Vec::new(), "ft", "made up")), None);
    }
}
