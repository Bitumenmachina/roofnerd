//! What a tape reads that is not one length held on its own (call 462 part D): a wall's
//! length, a thing's width, depth or height, what a thing is where nobody knew; what a type
//! measured did to the things of it, and to its name; and a reading far from what was drawn.
//!
//! Ours. BIMCraft keeps no certainty on a value and takes no measurement (`measure.rs` says
//! the same of the rest of this).
//!
//! A wall's line says where it stands and how long it is, and a thing's size is three
//! lengths. A tape settles one part of such a value and says nothing of the others, so the
//! value is not made Known by it: what was read is written after the value's source
//! ("...; wall line measured 19' 10" (JM)"), and `building::model::taped` reads it back.

use std::collections::HashMap;

use bevy_ecs::entity::Entity;

use super::measure::{put, Do, Reading, AGREE_FT};
use super::slide::{by_name, node_of, wall_ends};
use super::stretch::{along_and_off, feet_said, len_in, names_of, on_side, tidy, way_said};
use super::{after, Entered};
use crate::building::{self, taped, FloorType, InSystem, JoistsSpan, OpeningType, Segment, SegmentType, Stood, SystemInfo, WallType};
use crate::check::FIT_TOLERANCE_FT as TOL;
use crate::components::*;
use crate::job::Job;
use crate::units::{self, Len};
use crate::value::{Status, Val};
use crate::{file, geom, Floor, Opening, Placed, Room, Wall};

/// A length as the replies write it.
pub(super) fn long(feet: f64) -> String {
    units::feet_as_ft_in(feet, 64)
}

fn sure(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

fn read_feet(typed: &str) -> Result<(f64, String), String> {
    let (len, unit) = units::parse_length(typed)?;
    let feet = len.feet(unit)?;
    if feet <= 0.0 {
        return Err(format!("{typed:?} is not a length a tape reads: it is nothing or less"));
    }
    Ok((feet, units::show_length(&len, unit)))
}

fn and_said(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

/// The first few by name, and how many more.
fn some_said(names: &[String]) -> String {
    if names.len() <= 5 {
        return and_said(names);
    }
    format!("{} and {} more", names[..5].join(", "), names.len() - 5)
}

// ---------------------------------------------------------------- the face a wall is read by

/// A wall read at its outside face, as every list reads it: how long that face is, and how far it starts before the wall's line
/// does (less than nothing where it starts after it, at an inside corner or at the face of a wall it ends on), in feet.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OutsideFace {
    pub(crate) length: f64,
    pub(crate) before: f64,
}

/// Every wall read at its outside face, by path (contract 538A). A partition is not among them: it is read by its line.
pub(crate) fn outside_faces(job: &mut Job) -> HashMap<String, OutsideFace> {
    let tree = building::Tree::of(&mut job.world);
    let faced = building::faces::all(&mut job.world, &tree);
    faced
        .into_iter()
        .filter_map(|(path, f)| {
            let f = f.ok().filter(|f| f.outside_wall())?;
            let [a, b] = wall_of(job, &path)?.line_ft()?;
            let (start, _) = f.ends?;
            let long = geom::dist(a, b);
            let before = ((a[0] - start.0) * (b[0] - a[0]) + (a[1] - start.1) * (b[1] - a[1])) / long;
            Some((path, OutsideFace { length: f.length(true), before }))
        })
        .collect()
}

/// A wall's length as its lists have it, and which face that is of: `` for a partition's.
fn as_listed(job: &mut Job, path: &str) -> Option<(f64, &'static str)> {
    let [a, b] = wall_of(job, path)?.line_ft()?;
    Some(outside_faces(job).get(path).map_or((geom::dist(a, b), ""), |f| (f.length, " on its outside face")))
}

/// Where along a wall its doors and windows are, as the screen names the value.
pub(crate) const PLACE: &str = "center, along the wall";

/// What an opening's place is taped from: how far that is before the wall's line starts, in feet, and in words ("from the outside
/// corner at its west end"). In an outside wall it is where the outside face starts; in a partition, where its line does.
pub(crate) fn place_from(job: &mut Job, opening: &str, outside: &HashMap<String, OutsideFace>) -> Option<(f64, String)> {
    let wall = node_of(job, opening)?.parent?;
    let line = wall_of(job, &wall)?.line_ft()?;
    let end = wall_ends(line).0;
    if let Some(f) = outside.get(&wall) {
        return Some((f.before, if f.before > TOL { format!("from the outside corner at its {end}") } else { format!("from the {end} of the outside face") }));
    }
    let way = |l: [P2; 2]| [(l[1][0] - l[0][0]) / geom::dist(l[0], l[1]), (l[1][1] - l[0][1]) / geom::dist(l[0], l[1])];
    let (me, names) = (way(line), names_of(job));
    let across = |l: [P2; 2]| (me[0] * way(l)[1] - me[1] * way(l)[0]).abs() > 0.05;
    let on = beside(job, &wall).into_iter().find(|(_, _, l)| across(*l) && geom::point_to_segment(line[0], l[0], l[1]) <= TOL);
    Some((0.0, match on {
        Some((p, _, _)) => format!("from the center of {} at its {end}", names.get(&p).unwrap_or(&p)),
        None => format!("from the wall's {end}"),
    }))
}

/// An opening's place in its wall read by a tape, from where `place_from` says. A reading that is the place it has moves
/// nothing. None when it is not that value, or is only asked about.
pub(super) fn opening_place(job: &mut Job, e: Entity, path: &str, kind: Kind, name: &str, what: &str, reading: Do, source: &str) -> Result<Option<String>, String> {
    let Some(mut o) = job.world.get::<Opening>(e).cloned().filter(|_| what == PLACE) else { return Ok(None) };
    let outside = outside_faces(job);
    let Some((before, from)) = place_from(job, path, &outside) else { return Ok(None) };
    let now = o.offset.feet();
    let told = |along: f64| units::length_said(along + before);
    let was = match now {
        Some(x) => format!("it was {}, {}: {}", told(x), sure(o.offset.status), o.offset.source),
        None => format!("it was not known: {}", o.offset.source),
    };
    let said = match reading {
        Do::Probe => return Ok(None),
        Do::Same => {
            let Some(x) = now.filter(|_| o.offset.status != Status::Unknown) else { return Ok(None) };
            let found = if o.offset.status == Status::Known { "found the same again" } else { "found as drawn" };
            o.offset.source = after(&o.offset.source, "found as drawn", source);
            o.offset.status = Status::Known;
            format!("{name}: center, {from}, is {}, {found}", told(x))
        }
        Do::Length(typed) => {
            let (read, _) = read_feet(typed)?;
            let along = read - before;
            if along < 0.0 {
                return Err(format!("{name}: {} {from} is before its wall starts", units::length_said(read)));
            }
            if !now.is_some_and(|x| (x - along).abs() <= AGREE_FT) {
                let unit = if len_in(0.0, &o.offset.unit).is_some() { o.offset.unit.clone() } else { units::FT.to_string() };
                (o.offset.value, o.offset.unit) = (len_in(along, &unit), unit);
            }
            o.offset.source = if before == 0.0 { source.to_string() } else { format!("{source}, {} {from}", units::length_said(read)) };
            o.offset.status = Status::Known;
            format!("{name}: center, {from}, is {}, measured ({was})", units::length_said(read))
        }
    };
    building::check_opening(path, kind, &o)?;
    job.put(path, o)?;
    Ok(Some(said))
}

// ---------------------------------------------------------------- a wall's length

/// A wall's length as a tape read it, as its lists had it, and on which face both are.
struct Tape {
    read: f64,
    had: f64,
    face: &'static str,
}

impl Tape {
    /// How much longer it is than it was drawn: on its outside face or on its line, the same.
    fn by(&self) -> f64 {
        self.read - self.had
    }
}

/// Every wall of a wall's level but itself: its path and its line in feet.
fn beside(job: &mut Job, path: &str) -> Vec<(String, Wall, [P2; 2])> {
    let level = node_of(job, path).and_then(|n| n.parent);
    let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
    let mut all: Vec<(String, Wall, [P2; 2])> = q.iter(&job.world).filter(|(n, k, _)| **k == Kind::Wall && n.parent == level && n.path != path).filter_map(|(n, _, w)| Some((n.path.clone(), w.clone(), w.line_ft()?))).collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

fn wall_of(job: &mut Job, path: &str) -> Option<Wall> {
    let e = job.find(path)?;
    job.world.get::<Wall>(e).cloned()
}

/// A wall's length read by a tape, on the face it is listed by (contract 538A). The end nothing meets moves. Where both ends are met the
/// length alone does not say which is out: the walls that could be are named with how far,
/// and one is moved only where no other can be. Where the wall stands was not measured, so
/// its line is as sure as it was; how long it is is Known.
pub(super) fn wall_length(job: &mut Job, path: &str, name: &str, typed: &str, source: &str, also: &mut Vec<String>) -> Result<String, String> {
    let w = wall_of(job, path).ok_or_else(|| format!("{name} has no line"))?;
    let Some(line) = w.line_ft() else {
        return Err(format!("where {name} stands is not known, so its length does not place it: draw it where it stands"));
    };
    let (read, text) = read_feet(typed)?;
    let (had, face) = as_listed(job, path).ok_or_else(|| format!("{name} has no line"))?;
    let tape = Tape { read, had, face };
    let was = format!("it was {}, {}: {}", long(had), sure(w.line.status), w.line.source);
    if tape.by().abs() > AGREE_FT {
        let others = beside(job, path);
        let meets = |p: P2| -> Vec<String> { others.iter().filter(|(_, _, l)| geom::point_to_segment(p, l[0], l[1]) <= TOL).map(|o| o.0.clone()).collect() };
        let at = [meets(line[0]), meets(line[1])];
        if !at[0].is_empty() && !at[1].is_empty() {
            also.push(by_a_wall_that_meets_it(job, path, name, line, &tape, &at, source)?);
        } else {
            move_an_end(job, path, name, &w, line, &tape, &at, source, also)?;
        }
        let (now, face) = as_listed(job, path).ok_or_else(|| format!("{name} has no line"))?;
        if (now - read).abs() > AGREE_FT || face != tape.face {
            return Err(format!("{name} would be {}{face}, not {}{}: what it meets there changes how it is read. Draw what is there first", long(now), long(read), tape.face));
        }
    }
    let mut w = wall_of(job, path).ok_or_else(|| format!("{name} has no line"))?;
    // The line is what is held, so what is kept is its length, then what the tape read on the outside face.
    w.line.source = match w.line_ft() {
        Some([a, b]) if !face.is_empty() => after(&w.line.source, &format!("wall line measured {}", long(geom::dist(a, b))), &format!("{}{face}, {source}", long(read))),
        _ => after(&w.line.source, &format!("wall line measured {text}"), source),
    };
    let where_known = w.line.status == Status::Known;
    building::check_wall(path, Kind::Wall, &w)?;
    job.put(path, w)?;
    if !where_known {
        also.push("how long it is is Known; where it stands was not measured: say same once it is seen to stand where it is drawn".to_string());
    }
    Ok(format!("{name}: wall line is {}{}, measured ({was})", long(read), if face.is_empty() { " long" } else { face }))
}

/// Move one end of a wall along its own line: the one no wall meets. Its doors and windows
/// stay where they are in the house, but for one whose place along the wall was measured.
#[allow(clippy::too_many_arguments)]
fn move_an_end(job: &mut Job, path: &str, name: &str, w: &Wall, line: [P2; 2], tape: &Tape, at: &[Vec<String>; 2], source: &str, also: &mut Vec<String>) -> Result<(), String> {
    let names = names_of(job);
    let called = |p: &String| names.get(p).cloned().unwrap_or_else(|| p.clone());
    // As long as its line is now, and as it would be.
    let now = geom::dist(line[0], line[1]);
    let read = now + tape.by();
    if read <= 0.0 {
        return Err(format!("{name} cannot be {}{}: nothing would be left of it", long(tape.read), tape.face));
    }
    let as_read = format!("{}{}", long(tape.read), if tape.face.is_empty() { " long" } else { tape.face });
    let i = if at[1].is_empty() { 1 } else { 0 };
    let hold = 1 - i;
    let way = [(line[i][0] - line[hold][0]) / now, (line[i][1] - line[hold][1]) / now];
    let end = [line[hold][0] + way[0] * read, line[hold][1] + way[1] * read];
    // A wall that meets it along its length has to have it there still, and it does not run through one it did not meet.
    // (One drawn to a face of it meets it as one drawn to its line does: contract 542B.)
    let body = crate::carries::bodies(job).into_iter().find(|b| b.path == path).map(|b| (b.thick, b.ext)).unwrap_or((0.0, 0.0));
    let then = if hold == 0 { [line[0], end] } else { [end, line[1]] };
    for (p, _, l) in beside(job, path) {
        for q in l {
            let on_line = geom::point_to_segment(q, line[0], line[1]) <= TOL && geom::point_to_segment(q, line[hold], end) > TOL;
            let at_a_face = geom::point_to_segment(q, line[0], line[1]) > TOL && on_side(line, body.0, body.1, q);
            if on_line || at_a_face && !on_side(then, body.0, body.1, q) {
                return Err(format!("{name} cannot be {as_read} as the job is drawn: {} meets it {} along. Move {} first, or measure again", called(&p), long(along_and_off([line[hold], line[i]], q).0), called(&p)));
            }
        }
        if let Some(x) = crossed(line[i], end, l) {
            if read > now && geom::dist(line[i], x) > TOL && geom::dist(x, end) > TOL {
                return Err(format!("{name} cannot be {as_read} as the job is drawn: it would run through {}. Move {} first, or measure again", called(&p), called(&p)));
            }
        }
    }
    let lies_on = crate::carries::goes_with(job, path).unwrap_or_default();
    let mut put = w.line.value.ok_or_else(|| format!("where {name} stands is not known"))?;
    let d = units::coord_divisor(&w.line.unit)?;
    put[i] = [tidy(end[0] * d), tidy(end[1] * d)];
    let mut new = w.clone();
    new.line.value = Some(put);
    building::check_wall(path, Kind::Wall, &new)?;
    job.put(path, new)?;
    let ends = wall_ends(line);
    let (this, that) = if i == 0 { (ends.0, ends.1) } else { (ends.1, ends.0) };
    let by = feet_said(read - now);
    also.push(match at[hold].iter().map(called).collect::<Vec<_>>() {
        held if held.is_empty() => format!("no wall meets either end: its {that} was held and its {this} moved {by}"),
        held => format!("its {this}, which no wall meets, moved {by}; its {that} stays on {}", and_said(&held)),
    });
    // Places along a wall are kept from its first end.
    if i == 0 {
        let mut q = job.world.query::<(&Node, &Kind, &Opening)>();
        let mut openings: Vec<(String, String, Kind, Opening)> = q.iter(&job.world).filter(|(n, k, _)| k.is_opening() && n.parent.as_deref() == Some(path)).map(|(n, k, o)| (n.path.clone(), n.name.clone(), *k, o.clone())).collect();
        openings.sort_by(|a, b| a.0.cmp(&b.0));
        for (p, called, kind, mut o) in openings {
            let Some(along) = o.offset.feet() else { continue };
            if o.offset.status == Status::Known {
                also.push(format!("{called} was measured {} from that end and went with it", long(along)));
                continue;
            }
            let Some(len) = len_in(along + read - now, &o.offset.unit) else { continue };
            o.offset.value = Some(len);
            o.offset.source = after(&o.offset.source, &format!("kept in place as {name}'s {this} was moved"), source);
            building::check_opening(&p, kind, &o)?;
            job.put(&p, o)?;
            also.push(format!("{called} stays where it is in the house: {} from that end now", long(along + read - now)));
        }
    }
    let mut on_it: Vec<String> = lies_on.walls.iter().chain(&lies_on.footings).chain(&lies_on.floors).chain(lies_on.roofs.iter().map(|r| &r.0)).map(called).collect();
    on_it.dedup();
    if !on_it.is_empty() {
        also.push(format!("{} on its line and did not move: check {} at that end", if on_it.len() == 1 { format!("{} lies", on_it[0]) } else { format!("{} lie", some_said(&on_it)) }, if on_it.len() == 1 { "it" } else { "them" }));
    }
    Ok(())
}

/// Where the stretch from `a` to `b` crosses a line, if it does.
fn crossed(a: P2, b: P2, l: [P2; 2]) -> Option<P2> {
    let (r, s) = ([b[0] - a[0], b[1] - a[1]], [l[1][0] - l[0][0], l[1][1] - l[0][1]]);
    let k = r[0] * s[1] - r[1] * s[0];
    if k.abs() < 1.0e-12 {
        return None;
    }
    let q = [l[0][0] - a[0], l[0][1] - a[1]];
    let (t, u) = ((q[0] * s[1] - q[1] * s[0]) / k, (q[0] * r[1] - q[1] * r[0]) / k);
    ((0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)).then(|| [a[0] + r[0] * t, a[1] + r[1] * t])
}

/// Both ends of a wall are met, and it reads another length: which wall meeting it is out.
/// Each is tried where the reading would put it, on a copy. One that is Known where it
/// stands, one that will not go there, and one that would undo what was measured of another
/// wall is not a way. The only way is taken; of two, neither is.
#[allow(clippy::too_many_arguments)]
fn by_a_wall_that_meets_it(job: &mut Job, path: &str, name: &str, line: [P2; 2], tape: &Tape, at: &[Vec<String>; 2], source: &str) -> Result<String, String> {
    // As long as its line is now, and as it would be.
    let now = geom::dist(line[0], line[1]);
    let read = now + tape.by();
    let names = names_of(job);
    let called = |p: &String| names.get(p).cloned().unwrap_or_else(|| p.clone());
    let how = Entered { status: Status::Known, source };
    let settled = |job: &mut Job| -> Vec<(String, [P2; 2], bool)> {
        let mut q = job.world.query::<(&Node, &Wall)>();
        let mut all: Vec<(String, [P2; 2], bool)> = q.iter(&job.world).filter(|(n, w)| n.path != path && w.length_status() == Status::Known).filter_map(|(n, w)| Some((n.path.clone(), w.line_ft()?, w.line.status == Status::Known))).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    };
    let measured = settled(job);
    let kept = file::save(job);
    let mut ways: Vec<(String, P2)> = Vec::new();
    let mut not: Vec<String> = Vec::new();
    for i in 0..2 {
        let by = read - now;
        let d = [tidy((line[i][0] - line[1 - i][0]) / now * by), tidy((line[i][1] - line[1 - i][1]) / now * by)];
        for p in &at[i] {
            if measured.iter().any(|(m, _, stands)| m == p && *stands) {
                not.push(format!("{} is Known where it stands", called(p)));
                continue;
            }
            let (mut copy, _) = file::load(&kept).map_err(|why| format!("the job could not be tried before it was changed: {why}"))?;
            if let Err(why) = super::move_wall(&mut copy, p, d[0], d[1], how, false) {
                not.push(format!("{} does not go there ({})", called(p), by_name(&names, &why)));
                continue;
            }
            if !wall_of(&mut copy, path).and_then(|w| w.line_ft()).is_some_and(|l| (geom::dist(l[0], l[1]) - read).abs() <= AGREE_FT) {
                not.push(format!("moving {} does not give it", called(p)));
                continue;
            }
            let undone = measured.iter().find(|(m, l, stands)| {
                let then = wall_of(&mut copy, m).and_then(|w| w.line_ft());
                !then.is_some_and(|t| if *stands { geom::dist(t[0], l[0]) <= AGREE_FT && geom::dist(t[1], l[1]) <= AGREE_FT } else { (geom::dist(t[0], t[1]) - geom::dist(l[0], l[1])).abs() <= AGREE_FT })
            });
            if let Some((m, _, _)) = undone {
                not.push(format!("moving {} would undo what was measured of {}", called(p), called(m)));
                continue;
            }
            ways.push((p.clone(), d));
        }
    }
    match ways.as_slice() {
        [(p, d)] => {
            let done = super::move_wall(job, p, d[0], d[1], how, false)?;
            let mut said = format!("{} moved {}, the only way it can be so: {}", called(p), way_said(d[0], d[1]), not.join("; "));
            for more in done.said() {
                said.push_str("\n  ");
                said.push_str(&more);
            }
            Ok(said)
        }
        [] => Err(format!("{name} reads {}{} and is drawn {}, and is met at both ends: {}. One of them is wrong, and the program does not pick", long(tape.read), tape.face, long(tape.had), not.join("; "))),
        many => Err(format!(
            "{name} reads {}{} and is drawn {}, and is met at both ends: the length does not say which is out. Move {}, whichever is not where it is drawn, and measure {name} again",
            long(tape.read),
            tape.face,
            long(tape.had),
            many.iter().map(|(p, d)| format!("{}, {}", called(p), way_said(d[0], d[1]))).collect::<Vec<_>>().join(", or ")
        )),
    }
}

// ---------------------------------------------------------------- a thing's size

const SIDES: [&str; 3] = ["width", "depth", "height"];
const SIZE_LIKE: &str = "like 2 ft 6 in x 1 ft 9 in x 2 ft 10 in (width, depth, height)";

fn sides_of(typed: &str) -> Result<[(f64, String); 3], String> {
    let parts: Vec<&str> = typed.split(['x', 'X', '×']).collect();
    let [w, d, h] = parts.as_slice() else {
        return Err(format!("{typed:?} is not a size: write all three, {SIZE_LIKE}, or measure its width, its depth or its height"));
    };
    // "36 x 36 x 30 in" is all three in inches, as a plan and the field's sheet write a size (call 567): a figure with no unit takes
    // the unit written once after the last. Where the last is feet and inches together, or has no unit, nothing is lent.
    let bare = |t: &str| !t.trim().is_empty() && t.trim().chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '/' | ' '));
    let last = h.trim();
    let figure = last.trim_end_matches(|c: char| c.is_alphabetic() || matches!(c, '"' | '\'' | '.'));
    let unit = last[figure.len()..].trim();
    let lent = |t: &str| if !unit.is_empty() && bare(figure) && bare(t) { format!("{} {unit}", t.trim()) } else { t.to_string() };
    Ok([read_feet(&lent(w))?, read_feet(&lent(d))?, read_feet(h)?])
}

/// A placed thing's size read by a tape: all three, or its width, its depth or its height.
/// The size is Known when each of the three has been read. One set down from an item is as
/// big as its item, so the item is measured. None when it is not a size that was read.
#[allow(clippy::too_many_arguments)]
pub(super) fn thing_size(job: &mut Job, e: Entity, path: &str, kind: Kind, name: &str, what: &str, reading: Do, source: &str, also: &mut Vec<String>) -> Result<Option<String>, String> {
    let side = SIDES.iter().position(|s| *s == what);
    if side.is_none() && what != "size" {
        return Ok(None);
    }
    let Some(mut p) = job.world.get::<Placed>(e).cloned() else { return Ok(None) };
    let typed = match (reading, side) {
        (Do::Length(typed), _) => typed,
        // One side found as it is drawn is that side read as it is drawn.
        (Do::Same, Some(_)) => "same",
        _ => return Ok(None),
    };
    if let Some(item) = p.item.clone() {
        let (Some(ie), Some(ik)) = (job.find(&item), job.kind(&item)) else { return Ok(None) };
        let item_name = node_of(job, &item).map(|n| n.name).unwrap_or_else(|| item.clone());
        let each: Vec<(&str, String)> = match side {
            Some(_) => vec![(what, typed.to_string())],
            None => SIDES.into_iter().zip(sides_of(typed)?).map(|(s, (_, text))| (s, text)).collect(),
        };
        let mut said = Vec::new();
        for (s, text) in &each {
            let reading = if text == "same" { Do::Same } else { Do::Length(text) };
            let done = put(job, ie, &item, ik, &item_name, s, reading, None, source)?.ok_or_else(|| format!("{item_name} has no {s}"))?;
            said.push(done.said.replacen(&format!("{item_name}: "), "", 1));
            also.extend(done.also);
        }
        also.dedup();
        also.insert(0, format!("it is one of the item {item_name}, and the item is what was measured: every one placed is that size"));
        return Ok(Some(format!("{name}: {}", said.join("; "))));
    }
    let three = |s: &[f64; 3]| s.iter().map(|x| long(*x)).collect::<Vec<_>>().join(" x ");
    let Some(i) = side else {
        let read = sides_of(typed)?;
        let sides = [read[0].0, read[1].0, read[2].0];
        let was = match p.size_ft() {
            Some(s) => format!("it was {}, {}: {}", three(&s), sure(p.size.status), p.size.source),
            None => format!("it was not known: {}", p.size.source),
        };
        p.size = Val { value: Some(sides.map(tidy)), unit: units::FT.into(), status: Status::Known, source: source.into() };
        building::check_placed(path, kind, &p)?;
        job.put(path, p)?;
        return Ok(Some(format!("{name}: size is {}, measured ({was})", three(&sides))));
    };
    let Some(mut sides) = p.size_ft() else {
        return Err(format!("{name}'s size is not known, and one side does not give it: measure all three and type them as its size, {SIZE_LIKE}"));
    };
    let (read, text) = if typed == "same" { (sides[i], long(sides[i])) } else { read_feet(typed)? };
    let was = format!("it was {}, {}: {}", long(sides[i]), sure(p.size.status), p.size.source);
    sides[i] = read;
    let d = units::coord_divisor(&p.size.unit)?;
    let note = after(&p.size.source, &format!("{what} measured {text}"), source);
    let left: Vec<String> = SIDES.iter().enumerate().filter(|(k, s)| !taped(&note, s).is_some_and(|x| (x - sides[*k]).abs() <= AGREE_FT)).map(|(_, s)| format!("its {s}")).collect();
    let status = if left.is_empty() { Status::Known } else { p.size.status };
    p.size = Val { value: Some(sides.map(|x| tidy(x * d))), unit: p.size.unit.clone(), status, source: note };
    building::check_placed(path, kind, &p)?;
    job.put(path, p)?;
    if status != Status::Known {
        also.push(format!("{} still to measure", if left.len() == 1 { format!("{} is", left[0]) } else { format!("{} are", and_said(&left)) }));
    }
    Ok(Some(format!("{name}: {what} is {}, measured ({was})", long(read))))
}

// ---------------------------------------------------------------- what a thing is, where nobody knew

/// What a person found a thing to be, in words: the type it is, by its name; what it is; the
/// system it is on; its number; what it weighs; how it is turned. None where `what` is not
/// one of those, or is a wall's, a floor's or an opening's type already said: what is priced
/// on one follows its type, and it is drawn again as the other.
#[allow(clippy::too_many_arguments)]
pub(super) fn found_to_be(job: &mut Job, e: Entity, path: &str, kind: Kind, name: &str, what: &str, typed: &str, source: &str) -> Result<Option<String>, String> {
    let typed = typed.trim();
    let was = |v: &Val<String>, called: Option<String>| match &v.value {
        Some(x) => format!("it was {}, {}: {}", called.unwrap_or_else(|| x.clone()), sure(v.status), v.source),
        None => format!("it was not known: {}", v.source),
    };
    let known = |value: String| Val { value: Some(value), unit: String::new(), status: Status::Known, source: source.to_string() };
    // "what it is" says its own "is" (contract 542E point 4).
    let of = if what == "what it is" { format!("{name} is") } else { format!("{name}: {what} is") };
    let said = |now: &str, was: String| Ok(Some(format!("{of} {now}, found on site ({was})")));
    macro_rules! typed_as {
        ($comp:ty, $always:expr, $check:expr) => {
            if let Some(mut c) = job.world.get::<$comp>(e).cloned() {
                if !$always && c.type_name.value.is_some() {
                    return Ok(None);
                }
                let (t, called) = type_of_kind(job, kind, typed)?;
                let old = c.type_name.value.as_ref().and_then(|p| node_of(job, p)).map(|n| n.name);
                let was = was(&c.type_name, old);
                c.type_name = known(t);
                $check(path, kind, &c)?;
                job.put(path, c)?;
                return said(&called, was);
            }
        };
    }
    match what {
        "type" => {
            typed_as!(Segment, true, building::check_segment);
            typed_as!(Stood, true, building::check_column);
            typed_as!(Wall, false, building::check_wall);
            typed_as!(Floor, false, building::check_floor);
            typed_as!(Opening, false, building::check_opening);
        }
        "what it is" => {
            if let Some(mut c) = job.world.get::<Placed>(e).cloned().filter(|c| c.item.is_none()) {
                let was = was(&c.what, None);
                c.what = known(typed.to_string());
                building::check_placed(path, kind, &c)?;
                job.put(path, c)?;
                return said(typed, was);
            }
        }
        "turned" => {
            if let Some(mut c) = job.world.get::<Placed>(e).cloned() {
                let degrees = units::parse_number(typed.trim_end_matches("degrees").trim_end_matches("deg").trim()).map_err(|why| format!("{why}. How a thing is turned is in degrees, like 90"))?;
                let before = c.angle.as_ref().and_then(|a| a.value).map(|a| format!("it was {} degrees", crate::view::num(a))).unwrap_or_else(|| "it was not known".to_string());
                c.angle = Some(Val { value: Some(degrees), unit: "deg".into(), status: Status::Known, source: source.into() });
                building::check_placed(path, kind, &c)?;
                job.put(path, c)?;
                return said(&format!("{} degrees", crate::view::num(degrees)), before);
            }
        }
        "weight per foot" => {
            if let Some(mut c) = job.world.get::<SegmentType>(e).cloned() {
                let pounds = units::parse_number(typed.trim_end_matches("lb/ft").trim_end_matches("plf").trim_end_matches("lb").trim()).map_err(|why| format!("{why}. A weight per foot is in pounds, like 18 lb/ft"))?;
                let before = c.weight_per_foot.as_ref().and_then(|v| v.value).map(|x| format!("it was {} lb/ft", crate::view::num(x))).unwrap_or_else(|| "it was not known".to_string());
                let unit = c.weight_per_foot.as_ref().map(|v| v.unit.clone()).unwrap_or_else(|| "lb/ft".to_string());
                c.weight_per_foot = Some(Val { value: Some(pounds), unit, status: Status::Known, source: source.into() });
                building::check_segment_type(path, kind, &c)?;
                job.put(path, c)?;
                return said(&format!("{} lb/ft", crate::view::num(pounds)), before);
            }
        }
        "number" => {
            if let Some(mut c) = job.world.get::<Room>(e).cloned() {
                let before = c.number.as_ref().map(|v| was(v, None)).unwrap_or_else(|| "it was not known".to_string());
                c.number = Some(known(typed.to_string()));
                building::check_room(path, kind, &c)?;
                job.put(path, c)?;
                return said(typed, before);
            }
        }
        "joists span" => {
            if let Some(c) = job.world.get::<JoistsSpan>(e).cloned() {
                let c2 = JoistsSpan(known(JoistsSpan::read(typed)?.to_string()));
                let before = was(&c.0, None);
                building::check_joists_span(path, kind, &c2)?;
                let now = c2.0.value.clone().unwrap_or_default();
                job.put(path, c2)?;
                return said(&now, before);
            }
        }
        "system" => {
            if let Some(c) = job.world.get::<InSystem>(e).cloned() {
                let mut all: Vec<(String, String)> = {
                    let mut q = job.world.query::<(&Node, &SystemInfo)>();
                    q.iter(&job.world).map(|(n, _)| (n.path.clone(), n.name.clone())).collect()
                };
                all.sort();
                let (at, called) = named(&all, typed).map_err(|have| format!("the job has no system called {typed:?}{have}"))?;
                let old = c.0.value.as_ref().and_then(|p| node_of(job, p)).map(|n| n.name);
                let before = was(&c.0, old);
                let c2 = InSystem(known(at));
                building::check_in_system(path, kind, &c2)?;
                job.put(path, c2)?;
                return said(&called, before);
            }
        }
        _ => {}
    }
    Ok(None)
}

/// The one of these a person named, by its name in any capitals or by its path; else what there is.
fn named(all: &[(String, String)], typed: &str) -> Result<(String, String), String> {
    let hits: Vec<&(String, String)> = all.iter().filter(|(p, n)| p == typed || crate::check::same_name(n, typed)).collect();
    match hits.as_slice() {
        [one] => Ok((*one).clone()),
        [] if all.is_empty() => Err(": it has none".to_string()),
        [] => Err(format!(". It has: {}", some_said(&all.iter().map(|a| a.1.clone()).collect::<Vec<_>>()))),
        many => Err(format!(" alone: name it by what is in the brackets, {}", many.iter().map(|(p, n)| format!("{n} [{p}]")).collect::<Vec<_>>().join(" or "))),
    }
}

/// The job's type of this kind of thing that a person named.
fn type_of_kind(job: &mut Job, kind: Kind, typed: &str) -> Result<(String, String), String> {
    let mut q = job.world.query::<(&Node, Option<&WallType>, Option<&FloorType>, Option<&OpeningType>, Option<&SegmentType>)>();
    let mut all: Vec<(String, String)> = q
        .iter(&job.world)
        .filter(|(_, w, f, o, s)| match kind {
            Kind::Wall => w.is_some_and(|w| !w.footing),
            Kind::Footing => w.is_some_and(|w| w.footing),
            Kind::Floor => f.is_some(),
            _ => o.is_some_and(|o| o.category == kind) || s.is_some_and(|s| s.category == kind),
        })
        .map(|(n, ..)| (n.path.clone(), n.name.clone()))
        .collect();
    all.sort_by(|a, b| a.1.cmp(&b.1));
    named(&all, typed).map_err(|have| format!("the job has no type of {} called {typed:?}{have}", kind.said()))
}

// ---------------------------------------------------------------- a type measured

/// What a type is of, and its sizes, before it is measured.
pub(super) struct TypeWas {
    /// Its width (a wall's or a floor's thickness, a diameter) and its depth or height, in feet, with how sure each is.
    sides: [Option<(Option<f64>, Status)>; 2],
}

fn type_sides(job: &mut Job, e: Entity) -> Option<TypeWas> {
    let of = |v: &Val<Len>| Some((v.feet(), v.status));
    let w = &job.world;
    let sides = if let Some(t) = w.get::<WallType>(e) {
        [of(&t.thickness), None]
    } else if let Some(t) = w.get::<FloorType>(e) {
        [of(&t.thickness), None]
    } else if let Some(t) = w.get::<OpeningType>(e) {
        [of(&t.width), of(&t.height)]
    } else if let Some(t) = w.get::<SegmentType>(e) {
        [of(&t.width), t.depth.as_ref().and_then(of)]
    } else {
        return None;
    };
    Some(TypeWas { sides })
}

pub(super) fn type_was(job: &mut Job, path: &str) -> Option<TypeWas> {
    let e = job.find(path)?;
    type_sides(job, e)
}

/// The things of a type, by path, with what each is.
pub(crate) fn of_type(job: &mut Job, path: &str) -> Vec<(String, Kind)> {
    let is = |v: &Val<String>| v.value.as_deref() == Some(path);
    let mut q = job.world.query::<(&Node, &Kind, Option<&Wall>, Option<&Floor>, Option<&Opening>, Option<&Segment>, Option<&Stood>)>();
    let mut all: Vec<(String, Kind)> = q
        .iter(&job.world)
        .filter(|(_, _, w, f, o, s, c)| w.is_some_and(|x| is(&x.type_name)) || f.is_some_and(|x| is(&x.type_name)) || o.is_some_and(|x| is(&x.type_name)) || s.is_some_and(|x| is(&x.type_name)) || c.is_some_and(|x| is(&x.type_name)))
        .map(|(n, k, ..)| (n.path.clone(), *k))
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

/// How many things a type stands for ("10 doors"), and whether that is more than one. None where it is no type, or of nothing.
pub(crate) fn stands_for(job: &mut Job, path: &str) -> Option<(String, bool)> {
    let e = job.find(path)?;
    type_sides(job, e)?;
    let all = of_type(job, path);
    let mut kinds: Vec<(Kind, usize)> = Vec::new();
    for (_, k) in &all {
        match kinds.iter_mut().find(|x| x.0 == *k) {
            Some(x) => x.1 += 1,
            None => kinds.push((*k, 1)),
        }
    }
    if kinds.is_empty() {
        return None;
    }
    let said: Vec<String> = kinds.iter().map(|(k, n)| if *n == 1 { format!("1 {}", k.said()) } else { format!("{n} {}", k.plural()) }).collect();
    Some((and_said(&said), all.len() > 1))
}

/// The things of a type by name, a run in pieces said once: "return riser (2 pieces); first-floor return". The first eight.
pub(super) fn of_type_named(job: &mut Job, path: &str) -> String {
    let names = building::told_apart(job);
    // A run in pieces: its name, how many of its pieces are of the type, and the first of them by its whole name.
    let mut said: Vec<(String, usize, String)> = Vec::new();
    for (p, _) in of_type(job, path) {
        let name = names.get(&p).cloned().unwrap_or(p);
        match name.split_once(", piece ") {
            Some((stem, _)) => match said.iter_mut().find(|x| x.0 == stem) {
                Some(x) => x.1 += 1,
                None => said.push((stem.to_string(), 1, name.clone())),
            },
            None => said.push((name.clone(), 1, name)),
        }
    }
    let more = said.len().saturating_sub(8);
    let mut out: Vec<String> = said.into_iter().take(8).map(|(stem, k, whole)| if k > 1 { format!("{stem} ({k} pieces)") } else { whole }).collect();
    if more > 0 {
        out.push(format!("and {more} more"));
    }
    out.join("; ")
}

/// What is said of the fittings on a run that has another size now: they are as they were made. None where there is none.
pub(crate) fn fittings_keep_said(names: &[String]) -> Option<String> {
    match names {
        [] => None,
        [one] => Some(format!("{one} is on it, and keeps the size it was made: check it")),
        _ => Some(format!("{} are on it, and keep the size they were made: check them", some_said(names))),
    }
}

/// What measuring a type did besides the type: how many things are of it, what it is called
/// now if it was called by its size, and the fittings on its runs, which keep theirs.
pub(super) fn type_followed(job: &mut Job, path: &str, was: &TypeWas, also: &mut Vec<String>) -> Result<(), String> {
    let Some(now) = type_was(job, path) else { return Ok(()) };
    let differs = |k: usize| match (&was.sides[k], &now.sides[k]) {
        (Some((a, _)), Some((b, _))) => match (a, b) {
            (Some(a), Some(b)) => (a - b).abs() > 1.0e-6,
            (a, b) => a.is_some() != b.is_some(),
        },
        _ => false,
    };
    let changed = differs(0) || differs(1);
    if let Some((said, many)) = stands_for(job, path) {
        // The reading is the man's word for every one of them, so each is named (contract 543M ruling 2, call 568).
        let named = if many { format!(": {}", of_type_named(job, path)) } else { String::new() };
        also.push(format!("{said} {} of this type and {}{named}", if many { "are" } else { "is" }, if changed { "changed with it" } else if many { "are as sure as it is" } else { "is as sure as it is" }));
    }
    if let Some(node) = node_of(job, path) {
        let sides: Vec<Side> = (0..2).map(|k| Side { was: was.sides[k].and_then(|s| s.0), now: now.sides[k].and_then(|s| s.0) }).collect();
        let all_known = now.sides.iter().flatten().all(|(v, s)| v.is_some() && *s == Status::Known);
        let wanted = named_now(&node.name, &sides, all_known);
        if wanted != node.name && !wanted.is_empty() {
            let free = super::put::free_type_name(job, &wanted);
            if let Some(mut n) = job.find(path).and_then(|e| job.world.get_mut::<Node>(e)) {
                n.name = free.clone();
            }
            also.push(format!("it is called {free} now"));
        }
    }
    if changed {
        let runs: std::collections::HashSet<String> = of_type(job, path).into_iter().filter(|(_, k)| k.is_segment()).map(|x| x.0).collect();
        if !runs.is_empty() {
            let mut met: Vec<String> = match building::network::network(job, None, None, building::network::TOLERANCE_FT) {
                Ok(net) => net.nodes.iter().filter(|n| n.joints.iter().any(|j| runs.contains(j.element()))).flat_map(|n| n.joints.iter().map(|j| j.element().to_string())).collect(),
                Err(_) => Vec::new(),
            };
            met.sort();
            met.dedup();
            met.retain(|p| job.kind(p) == Some(Kind::Fitting));
            let names: Vec<String> = met.iter().filter_map(|p| node_of(job, p)).map(|n| n.name).collect();
            also.extend(fittings_keep_said(&names));
        }
    }
    Ok(())
}

struct Side {
    was: Option<f64>,
    now: Option<f64>,
}

/// A size written in a name: where it is, what it comes to in feet, and whether it has its unit.
struct Written {
    from: usize,
    to: usize,
    feet: f64,
    unit: bool,
}

fn sizes_in(name: &str) -> Vec<Written> {
    let mut out: Vec<Written> = Vec::new();
    let mut i = 0;
    while i < name.len() {
        let rest = match name.get(i..) {
            Some(r) => r,
            None => {
                i += 1;
                continue;
            }
        };
        let starts = rest.starts_with(|c: char| c.is_ascii_digit()) && !name[..i].ends_with(|c: char| c.is_alphanumeric() || ".-/".contains(c));
        if !starts {
            i += 1;
            continue;
        }
        // The longest run of letters from here that reads as a length; else the number alone, in inches.
        let ends: Vec<usize> = rest.char_indices().map(|(k, c)| k + c.len_utf8()).take(20).collect();
        let whole_word = |k: usize| !(rest[..k].ends_with(char::is_alphanumeric) && rest[k..].starts_with(char::is_alphanumeric));
        let length = ends.iter().rev().filter(|k| !rest[..**k].ends_with(' ') && whole_word(**k)).find_map(|k| units::parse_length(&rest[..*k]).ok().filter(|_| &rest[..*k] != "0").and_then(|(l, u)| Some((*k, l.feet(u).ok()?))));
        if let Some((k, feet)) = length {
            out.push(Written { from: i, to: i + k, feet, unit: true });
            i += k;
            continue;
        }
        let k = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
        if let Ok(x) = rest[..k].parse::<f64>() {
            out.push(Written { from: i, to: i + k, feet: x / 12.0, unit: false });
        }
        i += k.max(1);
    }
    out
}

/// So many feet written the way `like` is: 10 in, 2-8, 2' 8", 2 ft 8 in, or a number of inches alone.
fn written_as(like: &str, unit: bool, feet: f64) -> String {
    let inches = |x: f64| units::show_length(&Len::One(tidy(x * 12.0)), units::IN);
    let bare = |x: f64| inches(x).trim_end_matches(" in").to_string();
    if !unit {
        return bare(feet);
    }
    if like.contains('\'') {
        return long(feet);
    }
    if like.contains("ft") || like.contains("feet") || like.contains("foot") {
        return feet_said(feet);
    }
    if like.contains('-') && !like.contains('"') {
        let whole = (feet + 1.0e-9).floor();
        return format!("{whole}-{}", bare(feet - whole));
    }
    if like.contains('"') {
        return format!("{}\"", bare(feet));
    }
    inches(feet)
}

/// A name that says a type's size, with the size it has now; and without "assumed" at its end once nothing of it is.
fn named_now(name: &str, sides: &[Side], all_known: bool) -> String {
    let sizes = sizes_in(name);
    let is = |x: f64, y: Option<f64>| y.is_some_and(|y| (x - y).abs() < 1.0e-4);
    let mut swaps: Vec<(usize, usize, String)> = Vec::new();
    let mut paired = vec![false; sizes.len()];
    for k in 1..sizes.len() {
        let (a, b) = (&sizes[k - 1], &sizes[k]);
        if !matches!(name[a.to..b.from].trim(), "x" | "X" | "×") {
            continue;
        }
        paired[k - 1] = true;
        paired[k] = true;
        // "12 x 8" and "12 x 8 in" are inches; "3 x 7 ft" is not read as either.
        let readable = |s: &Written, other: &Written| s.unit || !other.unit || name[other.from..other.to].contains("in") || name[other.from..other.to].contains('"');
        // Both sides are what the type was, or the name is of something else.
        if !(readable(a, b) && readable(b, a) && is(a.feet, sides[0].was) && is(b.feet, sides[1].was)) {
            continue;
        }
        for (s, side) in [(a, &sides[0]), (b, &sides[1])] {
            if let Some(now) = side.now.filter(|n| !is(*n, side.was)) {
                swaps.push((s.from, s.to, written_as(&name[s.from..s.to], s.unit, now)));
            }
        }
    }
    for (_, s) in sizes.iter().enumerate().filter(|(k, s)| s.unit && !paired[*k]) {
        if let Some(now) = sides.iter().find(|side| is(s.feet, side.was) && side.now.is_some_and(|n| !is(n, side.was))).and_then(|side| side.now) {
            swaps.push((s.from, s.to, written_as(&name[s.from..s.to], true, now)));
        }
    }
    let mut out = name.to_string();
    swaps.sort_by_key(|s| std::cmp::Reverse(s.0));
    for (from, to, text) in swaps {
        out.replace_range(from..to, &text);
    }
    if all_known {
        if let Some(cut) = out.strip_suffix(", assumed").or_else(|| out.strip_suffix(", Assumed")) {
            out = cut.to_string();
        }
    }
    out
}

// ---------------------------------------------------------------- a reading far from what was drawn

/// The value as the job has it and as it was read, in one unit, with how the job writes it.
fn had_and_read(job: &mut Job, path: &str, what: &str, line: Option<&str>, typed: &str) -> Option<(f64, f64, String)> {
    let e = job.find(path)?;
    let feet = |t: &str| units::parse_length(t).ok().and_then(|(l, u)| l.feet(u).ok());
    if let Some(line) = line {
        let cost = job.world.get::<Cost>(e)?;
        let v = cost.lines.iter().find(|l| l.description == line)?.inputs.get(what)?;
        let text = units::show_length(v.value.as_ref()?, &v.unit);
        if units::is_measure_unit(&v.unit) {
            let (read, unit) = units::read_measure(typed, true)?.ok()?;
            let Some(Len::One(had)) = v.value else { return None };
            return (unit == v.unit).then_some((had, read, text));
        }
        return Some((v.feet()?, feet(typed)?, text));
    }
    let side = SIDES.iter().position(|s| *s == what);
    if let Some(p) = job.world.get::<Placed>(e).filter(|_| side.is_some() || what == "size") {
        let had = p.size_ft()?;
        return match side {
            Some(i) => Some((had[i], feet(typed)?, long(had[i]))),
            None => {
                let read = sides_of(typed).ok()?;
                (0..3).map(|i| (had[i], read[i].0, format!("{} {}", long(had[i]), SIDES[i]))).find(|(h, r, _)| far(*h, *r).is_some())
            }
        };
    }
    if what == "wall line" && job.world.get::<Wall>(e).is_some() {
        let (had, _) = as_listed(job, path)?;
        return Some((had, feet(typed)?, long(had)));
    }
    if let Some(along) = job.world.get::<Opening>(e).filter(|_| what == PLACE).and_then(|o| o.offset.feet()) {
        let outside = outside_faces(job);
        let had = along + place_from(job, path, &outside)?.0;
        return Some((had, feet(typed)?, units::length_said(had)));
    }
    let row = crate::view::elements(job).into_iter().find(|el| el.path == path)?.rows.into_iter().find(|r| !r.derived && r.label == what)?;
    if let (Ok(had), Ok(read)) = (units::parse_pitch(&row.text), units::parse_pitch(typed)) {
        return Some((had, read, row.text));
    }
    Some((feet(&row.text)?, feet(typed)?, row.text))
}

/// Over twice what the job has, or under half of it. A value of nothing is no measure of a reading.
fn far(had: f64, read: f64) -> Option<&'static str> {
    if had.abs() < 1.0e-9 {
        return None;
    }
    let times = read / had;
    if times > 2.0 + 1.0e-9 {
        Some("over twice")
    } else if times < 0.5 - 1.0e-9 {
        Some("under half")
    } else {
        None
    }
}

/// Why a reading is asked about before it is taken: it is over twice or under half what the
/// job has, and what the price would become with it. None where it is neither, or where the
/// job would refuse it whatever was said (that is said instead).
pub fn far_off(job: &mut Job, path: &str, what: &str, line: Option<&str>, reading: Reading, to: Option<crate::Justify>, source: &str) -> Option<String> {
    let Reading::Length(typed) = reading else { return None };
    let what = what.trim();
    let (had, read, text) = had_and_read(job, path, what, line, typed)?;
    let how = far(had, read)?;
    let name = node_of(job, path).map(|n| n.name)?;
    let (mut copy, _) = file::load(&file::save(job)).ok()?;
    match line {
        Some(line) => super::measure_on_line(&mut copy, path, line, what, reading, source).ok()?,
        None => super::measure(&mut copy, path, what, reading, to, source).ok()?,
    };
    let (before, then) = (crate::view::estimate(job).price.value, crate::view::estimate(&mut copy).price.value);
    let price = match (before, then) {
        (Some(a), Some(b)) if (a - b).abs() < 0.005 => format!("the price would stay {}", crate::view::money(a)),
        (Some(a), Some(b)) => format!("the price would go from {} to {}", crate::view::money(a), crate::view::money(b)),
        (Some(a), None) => format!("the price is {} and would have no figure", crate::view::money(a)),
        (None, Some(b)) => format!("the price would be {}", crate::view::money(b)),
        (None, None) => "there is no price yet".to_string(),
    };
    Some(format!("{name}: {} read as {} is {how} the {text} the job has; {price}. Measure it again, or add --anyway if that is what it reads", what.replace('_', " "), typed.trim()))
}

/// What to write on the field's sheet for a value that is looked at, where it is not as it is drawn.
/// `outside` is a wall read at its outside face.
pub(crate) fn what_to_write(kind: Kind, label: &str, how_sure: Status, item: bool, outside: bool) -> String {
    let unknown = how_sure == Status::Unknown;
    let not = if unknown { "It is not known." } else { "Write same if it is as drawn." };
    let runs = kind.is_segment() || matches!(kind, Kind::Post | Kind::PadFooting | Kind::Beam);
    let other = match label {
        "wall line" if !unknown && outside => "If not, write its length as taped on its outside face, like 19 ft 10 in.",
        "wall line" if !unknown => "If not, write its length as taped, like 19 ft 10 in.",
        "size" => "Write its width x depth x height as taped, like 2 ft 6 in x 1 ft 9 in x 2 ft 10 in.",
        "type" if unknown || runs => "Write the name of the type it is.",
        "what it is" if !item => "Write what it is.",
        "turned" => "Write how far it is turned, in degrees.",
        "weight per foot" => "Write its weight, like 18 lb/ft.",
        "system" => "Write the name of the system it is on.",
        "number" => "Write its number.",
        "joists span" => "Write the short way or the long way.",
        l if l == "pitch" || l.starts_with("edge ") => "Write how it rises, like 7:12.",
        _ if unknown => "Write what is there.",
        _ => "If it is not as drawn, write not as drawn and what is there.",
    };
    let other = if unknown { other.trim_start_matches("If not, ").to_string() } else if other.starts_with("Write ") { other.replacen("Write ", "If not, write ", 1) } else { other.to_string() };
    let mut c = other.chars();
    let other = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
    format!("{not} {other}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn now(name: &str, was: [Option<f64>; 2], then: [Option<f64>; 2], known: bool) -> String {
        named_now(name, &[Side { was: was[0], now: then[0] }, Side { was: was[1], now: then[1] }], known)
    }

    #[test]
    fn a_name_that_says_a_size_says_the_size_it_has() {
        let inch = |x: f64| Some(x / 12.0);
        assert_eq!(now("Duct 16 in x 8 in, assumed", [inch(16.0), inch(8.0)], [inch(16.0), inch(10.0)], false), "Duct 16 in x 10 in, assumed");
        assert_eq!(now("Duct 16 in x 10 in, assumed", [inch(16.0), inch(10.0)], [inch(16.0), inch(10.0)], true), "Duct 16 in x 10 in");
        // The second of two that read alike is the depth.
        assert_eq!(now("8 in x 8 in", [inch(8.0), inch(8.0)], [inch(8.0), inch(6.5)], true), "8 in x 6 1/2 in");
        assert_eq!(now("12 x 8", [inch(12.0), inch(8.0)], [inch(14.0), inch(8.0)], true), "14 x 8");
        assert_eq!(now("6 in wall 2", [inch(6.0), None], [inch(5.5), None], true), "5 1/2 in wall 2");
        assert_eq!(now("3-0 x 7-0 entry", [Some(3.0), Some(7.0)], [Some(2.0 + 8.0 / 12.0), Some(7.0)], true), "2-8 x 7-0 entry");
        assert_eq!(now("3 ft x 7 ft door", [Some(3.0), Some(7.0)], [Some(2.0 + 8.0 / 12.0), Some(7.0)], true), "2 ft 8 in x 7 ft door");
        // A number that is not its size, or has no unit, is not a size: the name stays.
        assert_eq!(now("ext 6", [inch(6.0), None], [inch(5.5), None], true), "ext 6");
        assert_eq!(now("2x6 at 16 in", [inch(6.0), None], [inch(5.5), None], true), "2x6 at 16 in");
        assert_eq!(now("Entrée, 36 in", [inch(36.0), None], [inch(32.0), None], true), "Entrée, 32 in");
        assert_eq!(now("Hall door", [Some(3.0), None], [Some(2.5), None], true), "Hall door");
    }
}
