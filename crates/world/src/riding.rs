//! Which of the estimate's lines a value asked in the field can move (DECISIONS.md call
//! 462 part C, loop 11): the value is put a little more and a little less than it is, the
//! figures are worked again by the one arithmetic that works them (`derive`), and a line
//! whose quantity comes out otherwise rides on it. Every value and every figure is then
//! put back as it was.
//!
//! The whole job is worked again at each try, so many values are tried at once: where a
//! line does not move with all of them out, none of them moves it. Only where one does is
//! it asked which, and then values that share no such line are still tried together.
//!
//! Two values move more than the figures do, and are measured on a copy of the job by the way a tape's reading goes in
//! (`editing::measure`; call 533): a roof's overhang, whose planes are solved again, and the thickness of a
//! wall's type, which moves the walls held at a face, the floors laid by them, the walls they meet and the rooms beside them (`measured`).

use std::collections::BTreeSet;

use bevy_ecs::prelude::*;

use crate::components::{Footprint, Height, Kind, LineQuantities, Measure, Node, Outline, Solved, Taper};
use crate::units::Len;
use crate::editing::{self, Reading};
use crate::value::{Status, Val};
use crate::{file, Connectors, Floor, FloorType, Job, Level, Opening, OpeningType, Placed, Segment, SegmentType, Stood, Wall, WallType};

/// What of a thing is priced: the line of that name, or the figure its allowance is a rate on.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Figure {
    Line(String),
    Allowance(&'static str),
}

/// One priced figure to watch.
pub(crate) struct Priced {
    pub on: String,
    pub figure: Figure,
    /// It is worked from a count by layout (studs, joists, rafters, receptacles), which goes by
    /// whole pieces: an inch may not show in it, and a bay does.
    pub by_count: bool,
}

/// One value to try, and the lines (by their place in the caller's list) that rest on the thing it is on.
pub(crate) struct Try {
    pub path: String,
    pub label: String,
    pub lines: BTreeSet<usize>,
}

/// How far a value is put from where it is, in feet: an inch, which every length and area
/// shows; an inch the other way, for a line that lost its figure at the first; then, for
/// a line worked from a count by layout, a bay and a part of one (`share`), and half as
/// much the other way for what that did not move or lost.
const STEPS: [f64; 4] = [1.0 / 12.0, -1.0 / 12.0, 16.0 / 12.0, -8.0 / 12.0];

/// How much of a step this value takes. No two of one thing take quite the same, so that two
/// tried together do not cancel out; and it is the value's own, whatever it is tried beside,
/// so that what is found does not turn on how the values were put together.
fn share(path: &str, label: &str) -> f64 {
    let n = path.bytes().chain([0]).chain(label.bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    1.0 + 0.0005 * (n % 997) as f64
}

type Undo = Box<dyn FnOnce(&mut World)>;

/// Change a copy of a component and put it in the place of what is there, keeping what was there.
fn change<C: Component + Clone>(world: &mut World, e: Entity, undo: &mut Vec<Undo>, f: impl FnOnce(&mut C) -> bool) -> bool {
    let Some(was) = world.get::<C>(e).cloned() else { return false };
    let mut new = was.clone();
    if !f(&mut new) {
        return false;
    }
    world.entity_mut(e).insert(new);
    undo.push(Box::new(move |w: &mut World| {
        w.entity_mut(e).insert(was);
    }));
    true
}

fn longer(v: &mut Val<Len>, by: f64) -> bool {
    let Some(feet) = v.feet() else { return false };
    (v.value, v.unit) = (Some(Len::One(feet + by)), crate::units::FT.to_string());
    true
}

fn longer_if(v: Option<&mut Val<Len>>, by: f64) -> bool {
    v.is_some_and(|v| longer(v, by))
}

fn moved(v: &mut Val<[f64; 2]>, by: f64) -> bool {
    let Some(at) = v.value.as_mut() else { return false };
    at[0] += by;
    at[1] += by;
    true
}

/// The number of a layer in "layer 2 thickness".
fn layer(label: &str) -> Option<usize> {
    label.strip_prefix("layer ")?.strip_suffix(" thickness")?.parse::<usize>().ok()?.checked_sub(1)
}

/// The levels over this one go up or down with it, as a measurement takes them
/// (`editing::measure`): each that is not Known in its own right, up to the first that is.
fn levels_over(world: &mut World, e: Entity, by: f64, undo: &mut Vec<Undo>) {
    let parent = world.get::<Node>(e).and_then(|n| n.parent.clone());
    let Some(floor) = world.get::<Level>(e).and_then(|l| l.elevation.feet()) else { return };
    let mut q = world.query::<(Entity, &Node, &Level)>();
    let mut over: Vec<(Entity, f64, bool)> = q
        .iter(world)
        .filter(|(other, n, _)| *other != e && n.parent == parent)
        .filter_map(|(other, _, l)| {
            let followed = l.elevation.source.contains("'s floor and its level height") && !l.elevation.source.contains("; ");
            l.elevation.feet().filter(|z| *z > floor + 1.0e-9).map(|z| (other, z, l.elevation.status == Status::Known && !followed))
        })
        .collect();
    over.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (other, ..) in over.into_iter().take_while(|o| !o.2) {
        change(world, other, undo, |l: &mut Level| longer(&mut l.elevation, by));
    }
}

/// A roof solved from a footprint has one eave height: its planes and lines go up and down with it.
fn eaves(world: &mut World, e: Entity, by: f64, undo: &mut Vec<Undo>) -> bool {
    let me = world.get::<Node>(e).map(|n| n.path.clone()).unwrap_or_default();
    let roof = world.get::<Solved>(e).map(|s| s.from.clone()).or_else(|| world.get::<Footprint>(e).map(|_| me));
    let Some(roof) = roof else { return change(world, e, undo, |o: &mut Outline| longer(&mut o.eave_height, by)) };
    let mut q = world.query::<(Entity, &Node, Option<&Solved>)>();
    let of: Vec<Entity> = q.iter(world).filter(|(_, n, s)| n.path == roof || s.is_some_and(|s| s.from == roof)).map(|x| x.0).collect();
    let mut any = false;
    for e in of {
        any |= change(world, e, undo, |f: &mut Footprint| longer(&mut f.eave_height, by));
        any |= change(world, e, undo, |o: &mut Outline| longer(&mut o.eave_height, by));
    }
    any
}

/// Put a value, named as the list names it, `by` feet from where it is. False where it is
/// not a value this moves (a choice, a line, one with no figure): nothing is changed then.
fn put_off(world: &mut World, e: Entity, label: &str, by: f64, undo: &mut Vec<Undo>) -> bool {
    let kind = world.get::<Kind>(e).copied();
    let footing = kind == Some(Kind::Footing);
    match label {
        "elevation" => {
            let carries = world.get::<Level>(e).is_some_and(|l| l.height.status == Status::Known);
            if carries {
                levels_over(world, e, by, undo);
            }
            change(world, e, undo, |l: &mut Level| longer(&mut l.elevation, by))
        }
        "level height" => {
            levels_over(world, e, by, undo);
            change(world, e, undo, |l: &mut Level| longer(&mut l.height, by))
        }
        "rooms find their walls at" => change(world, e, undo, |l: &mut Level| longer_if(l.computation_height.as_mut(), by)),
        "eave height" => eaves(world, e, by, undo),
        "wall thickness" | "footing width" => change(world, e, undo, |t: &mut WallType| longer(&mut t.thickness, by)),
        "floor thickness" => change(world, e, undo, |t: &mut FloorType| longer(&mut t.thickness, by)),
        "center, along the wall" => change(world, e, undo, |o: &mut Opening| longer(&mut o.offset, by)),
        "sill" => change(world, e, undo, |o: &mut Opening| longer(&mut o.sill, by)),
        "base offset" | "top, above its level's floor" => change(world, e, undo, |w: &mut Wall| longer_if(w.base_offset.as_mut(), by)),
        "top offset" => change(world, e, undo, |w: &mut Wall| longer_if(w.top_offset.as_mut(), by)),
        "offset" => change(world, e, undo, |f: &mut Floor| longer_if(f.offset.as_mut(), by)),
        "thickness at the drain" => change(world, e, undo, |t: &mut Taper| longer(&mut t.at_drain, by)),
        "base, above its level's floor" => change(world, e, undo, |c: &mut Stood| longer(&mut c.base_offset, by)),
        "thickness" => change(world, e, undo, |c: &mut Stood| longer(&mut c.height, by)),
        "diameter" => change(world, e, undo, |t: &mut SegmentType| longer(&mut t.width, by)),
        "width" => change(world, e, undo, |t: &mut OpeningType| longer(&mut t.width, by)) || change(world, e, undo, |t: &mut SegmentType| longer(&mut t.width, by)),
        "depth" if footing => change(world, e, undo, |w: &mut Wall| longer_if(w.height.as_mut(), by)),
        "depth" => change(world, e, undo, |t: &mut SegmentType| longer_if(t.depth.as_mut(), by)),
        "height" => {
            change(world, e, undo, |t: &mut OpeningType| longer(&mut t.height, by))
                || change(world, e, undo, |w: &mut Wall| longer_if(w.height.as_mut(), by))
                || change(world, e, undo, |c: &mut Stood| longer(&mut c.height, by))
                || change(world, e, undo, |h: &mut Height| longer(&mut h.0, by))
        }
        "height above its level" => change(world, e, undo, |s: &mut Segment| longer(&mut s.offset, by)) || change(world, e, undo, |p: &mut Placed| longer(&mut p.offset, by)),
        "height above its level, first end" => change(world, e, undo, |s: &mut Segment| longer(&mut s.offset, by)),
        "height above its level, second end" => change(world, e, undo, |s: &mut Segment| longer_if(s.end_offset.as_mut(), by)),
        "position" => change(world, e, undo, |p: &mut Placed| moved(&mut p.at, by)) || change(world, e, undo, |c: &mut Stood| moved(&mut c.at, by)),
        // A quarter turn is a foot here: what a turn moves, a small one does.
        "turned" => change(world, e, undo, |p: &mut Placed| {
            let Some(angle) = p.angle.as_mut().and_then(|a| a.value.as_mut()) else { return false };
            *angle += by * 90.0;
            true
        }),
        _ => {
            if let Some(n) = layer(label) {
                return change(world, e, undo, |t: &mut WallType| longer_if(t.layers.get_mut(n).map(|l| &mut l.thickness), by)) || change(world, e, undo, |t: &mut FloorType| longer_if(t.layers.get_mut(n).map(|l| &mut l.thickness), by));
            }
            let connection = label.strip_prefix("connection ").and_then(|r| r.strip_suffix(" size")).and_then(|n| n.parse::<usize>().ok()).and_then(|n| n.checked_sub(1));
            connection.is_some_and(|n| change(world, e, undo, |c: &mut Connectors| longer_if(c.0.get_mut(n).and_then(|k| k.size.as_mut()), by)))
        }
    }
}

/// Whether the value is one this can move from where it is. Nothing is changed.
pub(crate) fn can_try(job: &mut Job, path: &str, label: &str) -> bool {
    let Some(e) = job.find(path) else { return false };
    let mut undo = Vec::new();
    let can = put_off(&mut job.world, e, label, STEPS[0], &mut undo);
    put_back(job, undo);
    can
}

fn put_back(job: &mut Job, undo: Vec<Undo>) {
    // Last changed, first put back: a thing changed twice ends as it began.
    for back in undo.into_iter().rev() {
        back(&mut job.world);
    }
}

/// What the priced figure of a line comes to now, and, of a count, what it was rounded from.
fn figure(job: &mut Job, on: &str, of: &Figure) -> Option<(f64, String)> {
    let e = job.find(on)?;
    match of {
        Figure::Line(line) => job.world.get::<LineQuantities>(e)?.0.get(line).and_then(|f| f.quantity.worked().map(|x| (x, f.quantity.note.clone()))),
        Figure::Allowance("") => Some((1.0, String::new())),
        Figure::Allowance(name) => job.world.get::<Measure>(e)?.0.get(*name).and_then(|d| d.worked().map(|x| (x, String::new()))),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Went {
    Same,
    Moved,
    /// It has no figure with the value there (a door past the end of its wall): nothing is learned.
    Lost,
}

/// Why the dollars on a value are not worked out: the job takes neither step.
pub(crate) const NO_STEP: &str = "an inch either way does not fit";

/// What a value moves, measured on a copy of the job a step (`STEPS`) from where it is: every line that comes out otherwise or
/// has no figure then, whatever stands between the two; and, where a line in `t.lines` goes by whole pieces and an inch did not
/// show in it, those a bay moves. Err where the job takes the value neither an inch more nor an inch less. `saved` is the job,
/// written out.
pub(crate) fn measured(job: &mut Job, saved: &str, t: &Try, priced: &[Priced]) -> Result<BTreeSet<usize>, &'static str> {
    let now = job.find(&t.path).and_then(|e| length_now(&job.world, e, &t.label)).ok_or(NO_STEP)?;
    let was: Vec<Option<(f64, String)>> = priced.iter().map(|p| figure(job, &p.on, &p.figure)).collect();
    let out = |by: f64| -> Option<BTreeSet<usize>> {
        let mut job = file::load(saved).ok()?.0;
        editing::measure(&mut job, &t.path, &t.label, Reading::Length(&format!("{} ft", now + by)), None, "a step to see what moves").ok()?;
        Some((0..priced.len()).filter(|&l| was[l].is_some() && went(&was[l], &figure(&mut job, &priced[l].on, &priced[l].figure)) != Went::Same).collect())
    };
    let mut moved = out(STEPS[0]).or_else(|| out(STEPS[1])).ok_or(NO_STEP)?;
    if t.lines.iter().any(|&l| priced[l].by_count && !moved.contains(&l)) {
        moved.extend(out(STEPS[2]).or_else(|| out(STEPS[3])).into_iter().flatten().filter(|&l| priced[l].by_count));
    }
    // A line with no figure as it stands is still a question: nothing a step does tells of it.
    moved.extend(t.lines.iter().copied().filter(|&l| was[l].is_none()));
    Ok(moved)
}

/// A value `measured` tries, in feet.
fn length_now(world: &World, e: Entity, label: &str) -> Option<f64> {
    match label {
        "overhang" => crate::building::overhang_of(world.get::<Footprint>(e)?)?.feet(),
        _ => world.get::<WallType>(e)?.thickness.feet(),
    }
}

/// How a line went from one figure to another.
fn went(was: &Option<(f64, String)>, now: &Option<(f64, String)>) -> Went {
    match (was, now) {
        (Some((a, from)), Some((b, to))) if (a - b).abs() <= 1.0e-9 * a.abs().max(1.0) && from == to => Went::Same,
        (_, None) => Went::Lost,
        _ => Went::Moved,
    }
}

/// Values a wall, a floor or a run is seldom measured by: tried together first, since they
/// mostly move nothing.
fn quiet(label: &str) -> bool {
    !matches!(label, "elevation" | "level height" | "width" | "height" | "depth")
}

/// Which of its lines each value moves. The job is as it was when this returns.
pub(crate) fn moves(job: &mut Job, tries: &[Try], priced: &[Priced]) -> Vec<BTreeSet<usize>> {
    let mut rides: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); tries.len()];
    let mut left: Vec<BTreeSet<usize>> = tries.iter().map(|t| t.lines.clone()).collect();
    if left.iter().all(BTreeSet::is_empty) {
        return rides;
    }
    let was: Vec<Option<(f64, String)>> = priced.iter().map(|p| figure(job, &p.on, &p.figure)).collect();
    let mut learned: BTreeSet<(usize, usize)> = BTreeSet::new();
    let entities: Vec<Option<Entity>> = tries.iter().map(|t| job.find(&t.path)).collect();
    // One trial: every value of `group` out by its own share of `by`, and how each line went.
    let out = |job: &mut Job, group: &[usize], by: f64, lines: &BTreeSet<usize>| -> Vec<(usize, Went)> {
        let mut undo = Vec::new();
        for &t in group {
            if let Some(e) = entities[t] {
                put_off(&mut job.world, e, &tries[t].label, by * share(&tries[t].path, &tries[t].label), &mut undo);
            }
        }
        job.derive();
        let went = lines
            .iter()
            .map(|&l| {
                let now = figure(job, &priced[l].on, &priced[l].figure);
                (l, went(&was[l], &now))
            })
            .collect();
        put_back(job, undo);
        went
    };
    for (step, by) in STEPS.into_iter().enumerate() {
        // First all together, those that mostly move nothing: the quiet ones, and after the first
        // step whatever an inch did not move. Then what a line moved with, apart.
        let quiet = |label: &str| step > 0 || quiet(label);
        let ask_now: Vec<BTreeSet<usize>> = left.iter().enumerate().map(|(t, lines)| lines.iter().copied().filter(|&l| if step < 2 { !learned.contains(&(t, l)) } else { priced[l].by_count }).collect()).collect();
        let mut still: Vec<(usize, BTreeSet<usize>)> = (0..tries.len()).filter(|&t| !quiet(&tries[t].label) && !ask_now[t].is_empty()).map(|t| (t, ask_now[t].clone())).collect();
        let together: Vec<usize> = (0..tries.len()).filter(|&t| quiet(&tries[t].label) && !ask_now[t].is_empty()).collect();
        if !together.is_empty() {
            let lines: BTreeSet<usize> = together.iter().flat_map(|&t| ask_now[t].iter().copied()).collect();
            let went = out(job, &together, by, &lines);
            let same: BTreeSet<usize> = went.iter().filter(|w| w.1 == Went::Same).map(|w| w.0).collect();
            for &t in &together {
                learned.extend(ask_now[t].intersection(&same).map(|&l| (t, l)));
                let ask: BTreeSet<usize> = ask_now[t].difference(&same).copied().collect();
                if !ask.is_empty() {
                    still.push((t, ask));
                }
            }
        }
        // Values that share no line are tried together: a line that moves then moves by one.
        let mut groups: Vec<(Vec<usize>, BTreeSet<usize>)> = Vec::new();
        for (t, ask) in &still {
            match groups.iter_mut().find(|(_, lines)| lines.is_disjoint(ask)) {
                Some((group, lines)) => {
                    group.push(*t);
                    lines.extend(ask);
                }
                None => groups.push((vec![*t], ask.clone())),
            }
        }
        for (group, lines) in groups {
            for (l, went) in out(job, &group, by, &lines) {
                let Some(&(t, _)) = still.iter().find(|(t, ask)| group.contains(t) && ask.contains(&l)) else { continue };
                match went {
                    Went::Same => {
                        learned.insert((t, l));
                    }
                    Went::Moved => {
                        left[t].remove(&l);
                        rides[t].insert(l);
                    }
                    Went::Lost => {}
                }
            }
        }
    }
    job.derive();
    // Where no try told anything (the line has no figure, or lost it each way), it is still a
    // question: the line rides.
    for (t, lines) in left.into_iter().enumerate() {
        rides[t].extend(lines.into_iter().filter(|l| !learned.contains(&(t, *l))));
    }
    rides
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::{load, save};

    /// Each of the made-up house's values, with nothing Known, tried beside the others and tried
    /// by itself moves the same lines; and the job is byte for byte what it was.
    #[test]
    fn a_value_tried_beside_others_moves_what_it_moves_alone() {
        let text = save(&mut crate::sample::house_priced()).replace("\"status\": \"Known\"", "\"status\": \"Assumed\"").replace("\"status\":\"Known\"", "\"status\":\"Assumed\"");
        let mut job = load(&text).unwrap().0;
        let before = save(&mut job);
        let elements = crate::view::elements(&mut job);
        let lines: Vec<Priced> = crate::view::estimate(&mut job).lines.iter().filter(|l| l.counts()).map(|l| Priced { on: l.path.clone(), figure: Figure::Line(l.description.clone()), by_count: false }).collect();
        // One door, the windows of one wall and their types; levels; a wall of the frame.
        let wanted = |p: &str, label: &str| (p.starts_with("door-0019") || p.starts_with("window-002") || p.starts_with("type-002") || p.starts_with("level-") || p == "wall-0014") && !label.contains(": ");
        let mut tries = Vec::new();
        for e in elements.iter().filter(|e| wanted(&e.path, "")) {
            for r in e.rows.iter().filter(|r| !r.derived && wanted(&e.path, &r.label)) {
                if can_try(&mut job, &e.path, &r.label) {
                    tries.push(Try { path: e.path.clone(), label: r.label.clone(), lines: (0..lines.len()).collect() });
                }
            }
        }
        assert!(tries.len() > 12, "{} values to try", tries.len());
        let together = moves(&mut job, &tries, &lines);
        assert!(together.iter().any(|m| !m.is_empty()) && together.iter().any(BTreeSet::is_empty));
        for (t, all) in tries.into_iter().zip(&together) {
            let named = format!("{} {}", t.path, t.label);
            assert_eq!(&moves(&mut job, std::slice::from_ref(&t), &lines)[0], all, "{named}");
        }
        assert_eq!(save(&mut job), before);
    }
}
