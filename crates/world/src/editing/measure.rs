//! A measurement taken on site, put on the job: one entered value replaced by what was
//! measured, or marked as looked at and found as drawn. Either way the value is Known and
//! says who measured. This is the last step of the loop: what was traced starts Assumed,
//! and a tape or a laser makes it Known.
//!
//! Ours. BIMCraft keeps no certainty on a value, so it has nothing that does this. What a
//! run's heights are held to (its top, its centre line, its bottom) is BIMCraft's
//! `justify`, which the model here already carries (`building/model.rs`).
//!
//! The value is named as the screen names it ("storey height", "sill", "height above its
//! storey"), because that is what the person measuring is looking at.

use bevy_ecs::entity::Entity;

use super::{after, all_or_nothing, taped};
use crate::building;
use crate::components::*;
use crate::job::Job;
use crate::units::{self, Len};
use crate::value::{Status, Val};
use crate::{check, JoistsBear, JoistsSpan, Stood, Item, Connectors, Floor, FloorType, InSystem, Justify, Level, Opening, OpeningType, Placed, Room, RoomLine, Segment, SegmentType, Wall, WallType};

/// What the person on site has to say about a value.
#[derive(Clone, Copy)]
pub enum Reading<'a> {
    /// What the tape or the laser read, as typed: `8' 10 1/2"`, `8'10"1/2`, `106.5 in`.
    Length(&'a str),
    /// It was looked at and is as drawn.
    Same,
}

/// What `put` is asked to do with a value: one of the two readings, or only to say
/// whether the element has a value of that name and whether it is one length.
#[derive(Clone, Copy)]
pub(super) enum Do<'a> {
    Length(&'a str),
    Same,
    Probe,
}

/// What a measurement did.
#[derive(Clone, Debug, PartialEq)]
pub struct Measured {
    /// The value measured: what it is now and what it was.
    pub said: String,
    /// What else moved because of it, and what was left alone and why.
    pub also: Vec<String>,
}

/// A value that can be marked as found as drawn, whatever it holds.
trait Looked {
    fn settled(&self) -> bool;
    fn mark(&mut self, by: &str);
}

impl<T> Looked for Val<T> {
    fn settled(&self) -> bool {
        self.value.is_some() && self.status != Status::Unknown
    }
    fn mark(&mut self, by: &str) {
        self.status = Status::Known;
        self.source = after(&self.source, "found as drawn", by);
    }
}

/// One entered value of an element: a single length, or anything else.
enum Slot<'a> {
    Length(&'a mut Val<Len>),
    Other(&'a mut dyn Looked),
}

/// A roof whose footprint was just measured or checked is solved again, and what
/// follows is said: its planes, and anything that is gone with what was priced on it.
fn solved_again(job: &mut Job, path: &str, name: &str, also: &mut Vec<String>) -> Result<(), String> {
    let report = crate::solve::solve(job, path)?;
    also.push(format!("{name} solved again: its {} and the eaves, hips, valleys and ridges between them follow", crate::view::so_many(report.planes, "plane")));
    for (gone, carried) in &report.removed {
        also.push(if *carried { format!("{gone} is gone, and what was priced on it with it") } else { format!("{gone} is gone") });
    }
    Ok(())
}

/// A length as it is said, under a name a local `said` does not hide.
fn length_said(v: &Val<Len>) -> String {
    said(v)
}

fn said(v: &Val<Len>) -> String {
    match &v.value {
        Some(len) => units::show_length(len, &v.unit),
        None => "unknown".into(),
    }
}

fn feet_said(feet: f64) -> String {
    units::feet_as_ft_in(feet, 64)
}

fn status_said(s: Status) -> &'static str {
    match s {
        Status::Known => "Known",
        Status::Assumed => "Assumed",
        Status::Unknown => "Unknown",
    }
}

/// Put the reading on the value. Returns what to say of it.
/// A length read on a value that is not yet in the job: written as `put` writes one, and said the same way.
pub(super) fn apply_length(v: &mut Val<Len>, name: &str, what: &str, reading: Do, source: &str) -> Result<String, String> {
    apply(Slot::Length(v), name, what, reading, source)
}

fn apply(slot: Slot, name: &str, what: &str, reading: Do, source: &str) -> Result<String, String> {
    match (slot, reading) {
        (Slot::Length(_), Do::Probe) => Ok("length".into()),
        (Slot::Other(_), Do::Probe) => Ok("other".into()),
        (Slot::Length(v), Do::Length(typed)) => {
            let (len, unit) = units::parse_length(typed)?;
            let was = if v.value.is_some() { format!("it was {}, {}: {}", said(v), status_said(v.status), v.source) } else { format!("it was not known: {}", v.source) };
            *v = Val { value: Some(len), unit: unit.into(), status: Status::Known, source: source.into() };
            Ok(format!("{name}: {what} is {}, measured ({was})", said(v)))
        }
        (Slot::Other(_), Do::Length(_)) if matches!(what, "hinge" | "swing" | building::hand::OPENS) => {
            let is = match what {
                "hinge" => "first or second",
                "swing" => "left or right",
                _ => "a way a door opens",
            };
            Err(format!("{name}'s {what} is {is}, not a length: say \"same\" where it is as drawn, or set it"))
        }
        (Slot::Other(_), Do::Length(_)) => Err(format!("{name}'s {what} is not one length, so one measurement does not give it; move it to where it is, then say \"same\"")),
        (Slot::Length(v), Do::Same) => {
            if !v.settled() {
                return Err(format!("{name}'s {what} is not known, so there is nothing for it to be the same as; measure it"));
            }
            // What was measured before is not "as drawn": it is found the same again.
            let again = v.status == Status::Known;
            v.mark(source);
            Ok(format!("{name}: {what} is {}, {}", said(v), if again { "found the same again" } else { "found as drawn" }))
        }
        (Slot::Other(v), Do::Same) => {
            if !v.settled() {
                return Err(format!("{name}'s {what} is not known, so there is nothing for it to be the same as; say what it is"));
            }
            v.mark(source);
            Ok(format!("{name}: {what} found as drawn"))
        }
    }
}

/// The number after `prefix` in a label, and what follows it: "layer 2 thickness" gives
/// (2, " thickness").
fn numbered<'a>(label: &'a str, prefix: &str) -> Option<(usize, &'a str)> {
    let rest = label.strip_prefix(prefix)?;
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let n: usize = rest[..digits].parse().ok()?;
    (n >= 1).then_some((n, &rest[digits..]))
}

fn layer_slot<'a>(layers: &'a mut [crate::Layer], what: &str) -> Option<Slot<'a>> {
    let (n, rest) = numbered(what, "layer ")?;
    let layer = layers.get_mut(n - 1)?;
    if rest == " thickness" {
        Some(Slot::Length(&mut layer.thickness))
    } else if rest.starts_with(", ") {
        Some(Slot::Other(&mut layer.material))
    } else {
        None
    }
}

/// Put a measurement taken on site on one entered value of an element. `what` is the
/// value's name as the screen shows it. `to` is for a run's height only: which line of
/// its section the measurement was taken to. The value becomes Known, on `source`'s word.
pub fn measure(job: &mut Job, path: &str, what: &str, reading: Reading, to: Option<Justify>, source: &str) -> Result<Measured, String> {
    if source.trim().is_empty() {
        return Err("a measurement says who measured it, or with what; give its source".into());
    }
    let what = crate::vif::named_by(what.trim());
    let a_floor = job.kind(path) == Some(Kind::Storey);
    super::floors_followed(job);
    let done = all_or_nothing(job, |job| {
        let e = job.find(path).ok_or_else(|| format!("no element {path}"))?;
        let kind = job.kind(path).ok_or_else(|| format!("{path} has no kind"))?;
        let name = building::told_apart(job).remove(path).unwrap_or_else(|| path.to_string());
        if to.is_some() && !kind.is_segment() {
            return Err(format!("{name} is not a run: only a run's height is measured to its bottom, its center or its top"));
        }
        let reading = match reading {
            Reading::Length(typed) => Do::Length(typed),
            Reading::Same => Do::Same,
        };
        // What a run or a placed thing is joined to before it is measured: a height
        // that changes can pull it off its joints, and that has to be said.
        let joined_before = if kind.is_segment() || kind.is_placed() { joined_to(job, path) } else { Vec::new() };
        // And what its own connections meet, said as `move` says it (contract 542F).
        let met_before = kind.is_placed().then(|| crate::joints::Joined::met(job));
        let by_walls = kind == Kind::Floor && job.world.get::<Floor>(e).is_some_and(|f| f.follows());
        let type_was = taped::type_was(job, path);
        // What it was called before, where what it is is what was looked at (contract 542E).
        let called = crate::found_other::is_what_it_is(what).then(|| crate::found_other::called(job, path)).flatten();
        // Words that are no name for what a thing is ("not there", "unknown"): the field's sheet's answer to them (point 5).
        if let (Do::Length(typed), "what it is") = (&reading, what) {
            if let Some((said, also)) = crate::found_other::noted(job, path, &name, typed, source)? {
                return Ok(Measured { said, also });
            }
        }
        // A door's or a window's type before it is measured: another size of it is not what its price is for (point 6).
        let sized = crate::found_other::Sized::of(job, path);
        let mut also = Vec::new();
        // What a tape reads that is not one length held on its own (call 462 part D).
        let said = match reading {
            Do::Length(typed) if kind == Kind::Wall && what == "wall line" => {
                let names = super::stretch::names_of(job);
                Some(taped::wall_length(job, path, &name, typed, source, &mut also).map_err(|why| super::slide::by_name(&names, &why))?)
            }
            Do::Length(_) | Do::Same if what == taped::PLACE && kind.is_opening() => taped::opening_place(job, e, path, kind, &name, what, reading, source)?,
            // A run's own width, depth or diameter: the run read, and no other of its type (contract 543M ruling 2, call 568).
            Do::Length(_) | Do::Same if super::sized::is_side(what) && super::sized::takes_size(kind) => super::sized::run_side(job, path, kind, &name, what, reading, source, &mut also)?,
            _ => match taped::thing_size(job, e, path, kind, &name, what, reading, source, &mut also)? {
                None => match reading {
                    Do::Length(typed) => taped::found_to_be(job, e, path, kind, &name, what, typed, source)?,
                    _ => None,
                },
                said => said,
            },
        };
        let done = match said {
            Some(said) => Some(Measured { said, also }),
            None => put(job, e, path, kind, &name, what, reading, to, source)?,
        };
        if let Some(mut done) = done {
            // Its boundary found as drawn on site: it is by its corners from then on (call 460 point 1).
            if by_walls && what == "boundary" {
                if let Some(mut f) = job.world.get::<Floor>(e).cloned() {
                    f.by_walls = None;
                    job.put(path, f)?;
                }
                job.world.entity_mut(e).remove::<building::FloorEdge>();
                done.also.push(format!("{name} is by its corners from now on: it no longer follows its walls"));
            }
            if let Some(was) = &type_was {
                taped::type_followed(job, path, was, &mut done.also)?;
            }
            if let Some(was) = &sized {
                crate::found_other::resized(job, path, was, &[])?;
            }
            if let Some(was) = &called {
                done.also.extend(crate::found_other::found(job, path, was, &[])?);
            }
            if !joined_before.is_empty() {
                let still = joined_to(job, path);
                let parted: Vec<String> = joined_before.iter().filter(|(p, _)| !still.iter().any(|(q, _)| q == p)).map(|(_, n)| n.clone()).collect();
                if !parted.is_empty() {
                    done.also.push(format!(
                        "{name} no longer meets {}: {} where {} and did not move with it. Measure or move {} too, or the takeoff will count open ends there and the clash list will show a hard clash",
                        parted.join(", "),
                        if parted.len() == 1 { "it is" } else { "they are" },
                        if parted.len() == 1 { "it was" } else { "they were" },
                        if parted.len() == 1 { "it" } else { "them" }
                    ));
                }
            }
            if let Some(met) = met_before {
                done.also.extend(met.left_behind(&crate::joints::Joined::met(job), path));
            }
            return Ok(done);
        }
        // Nothing of that name. Say what it does have.
        let has: Vec<String> = takes(job, path).into_iter().map(|t| t.0).collect();
        Err(if has.is_empty() { format!("{name} has no entered value to measure") } else { format!("{name} has no entered value called {what:?}; it has: {}", has.join(", ")) })
    })
    // A floor brought down onto walls that stand to their own height runs them into the
    // walls above, and the job's own check refuses that as one wall over another. What is
    // wrong is the walls' height, and that is what is said.
    .map_err(|why| {
        if a_floor && why.contains("one wall drawn over another") {
            format!("this measurement puts the floor above lower than walls on this level that stand to their own height, so they would run up into the walls above ({why}). Measure those walls' heights first, or hold their tops to the level above, and then measure this")
        } else {
            why
        }
    });
    done.map(|mut done: Measured| {
        // The floors laid by the walls this measured, worked again from them (call 460).
        done.also.extend(super::floors_followed_said(job));
        done
    })
}

/// A value entered on one of an element's cost lines (one its formula names: `measured`
/// on a line typed as "60 SF", a spacing, a turn-up), measured on site: it becomes Known
/// on `source`'s word, as a length does. The reading is a number and its unit as the
/// value is kept in (`72 SF`), or "same" for a value looked at and found as it was.
pub fn measure_on_line(job: &mut Job, path: &str, line: &str, name: &str, reading: Reading, source: &str) -> Result<Measured, String> {
    if source.trim().is_empty() {
        return Err("a measurement says who measured it, or with what; give its source".into());
    }
    all_or_nothing(job, |job| {
        let e = job.find(path).ok_or_else(|| format!("no element {path}"))?;
        let kind = job.kind(path).ok_or_else(|| format!("{path} has no kind"))?;
        let who = building::told_apart(job).remove(path).unwrap_or_else(|| path.to_string());
        let mut cost = job.world.get::<Cost>(e).cloned().ok_or_else(|| format!("{who} has no line item to measure a value of"))?;
        let have = || cost.lines.iter().map(|l| format!("{:?}", l.description)).collect::<Vec<_>>().join(", ");
        let at = cost.lines.iter().position(|l| l.description == line).ok_or_else(|| format!("{who} has no line item described as {line:?} (it has: {})", have()))?;
        let l = &mut cost.lines[at];
        let named = l.inputs.keys().cloned().collect::<Vec<_>>().join(", ");
        let v = l.inputs.get_mut(name).ok_or_else(|| if named.is_empty() { format!("{who}'s line {line:?} has no entered value to measure") } else { format!("{who}'s line {line:?} has no entered value called {name:?}; it has: {named}") })?;
        let shown = |v: &Val<Len>| match &v.value {
            Some(len) => units::show_length(len, &v.unit),
            None => "unknown".into(),
        };
        let said = match reading {
            Reading::Same => {
                if v.value.is_none() || v.status == Status::Unknown {
                    return Err(format!("{who}'s {name} on {line:?} is not known, so there is nothing for it to be the same as; measure it"));
                }
                let again = v.status == Status::Known;
                v.status = Status::Known;
                v.source = after(&v.source, "found as drawn", source);
                format!("{who}: {name} on {line:?} is {}, {}", shown(v), if again { "found the same again" } else { "found as drawn" })
            }
            Reading::Length(typed) => {
                let was = if v.value.is_some() { format!("it was {}, {}: {}", shown(v), status_said(v.status), v.source) } else { format!("it was not known: {}", v.source) };
                // A measure is read as estimators write it (1,200 SF, 60 sq ft); on a value that
                // is a measure already a length in feet is LF, and what is not a measure there is
                // refused with the units a measure takes.
                let held = units::is_measure_unit(&v.unit);
                let (len, unit) = if let Some(read) = units::read_measure(typed, held) {
                    let (x, unit) = read?;
                    (Len::One(x), unit)
                } else if held {
                    return Err(units::parse_measure(typed).unwrap_err());
                } else if v.unit.is_empty() {
                    (Len::One(units::parse_number(typed)?), "")
                } else {
                    units::parse_length(typed)?
                };
                *v = Val { value: Some(len), unit: unit.into(), status: Status::Known, source: source.into() };
                format!("{who}: {name} on {line:?} is {}, measured ({was})", shown(v))
            }
        };
        check::cost(path, kind, &cost)?;
        job.put(path, cost)?;
        Ok(Measured { said, also: Vec::new() })
    })
}

/// What a run or a placed thing meets at its ends or its connectors, by path and name.
fn joined_to(job: &mut Job, path: &str) -> Vec<(String, String)> {
    let Ok(net) = building::network::network(job, None, None, building::network::TOLERANCE_FT) else { return Vec::new() };
    // A run that passes a connection and has an end that meets nothing is not what the thing is joined to: the test `move` goes by.
    let mut met: Vec<String> = net.nodes.iter().filter(|n| n.joints.iter().any(|j| j.element() == path) && net.only_passes(n).is_none()).flat_map(|n| n.joints.iter().map(|j| j.element().to_string())).filter(|p| p != path).collect();
    met.sort();
    met.dedup();
    met.into_iter().map(|p| {
        let name = job.find(&p).and_then(|e| job.world.get::<Node>(e).map(|n| n.name.clone())).unwrap_or_else(|| p.clone());
        (p, name)
    }).collect()
}

/// How nearly two Known values that say the same thing have to agree: an eighth of an
/// inch. A tape and a laser on the same floor differ by that.
pub const AGREE_FT: f64 = 1.0 / 96.0;

/// The source of a floor's height worked from the floor below and its storey height.
/// A floor that carries it follows that storey height when it is measured again.
fn follows(below: &str) -> String {
    format!("{below}'s floor and its level height")
}

/// So many feet as a length written the way `was` is written: in inches, in feet and
/// inches, or in feet.
fn written_like(was: &Val<Len>, feet: f64) -> (Len, String) {
    let tidy = |x: f64| (x * 1.0e6).round() / 1.0e6 + 0.0;
    match was.unit.as_str() {
        units::IN => (Len::One(tidy(feet * 12.0)), units::IN.to_string()),
        units::FT_IN if feet >= 0.0 => {
            let whole = (feet + 1.0e-9).floor();
            let inches = tidy((feet - whole) * 12.0);
            if inches >= 12.0 { (Len::FtIn([whole + 1.0, 0.0]), units::FT_IN.to_string()) } else { (Len::FtIn([whole, inches]), units::FT_IN.to_string()) }
        }
        _ => (Len::One((feet * 1.0e9).round() / 1.0e9), units::FT.to_string()),
    }
}

/// The entered values of an element that `measure` takes, each by the name the screen
/// shows it under, and whether it is one length (true) or can only be marked "same".
/// Nothing is changed.
pub fn takes(job: &mut Job, path: &str) -> Vec<(String, bool)> {
    let Some(e) = job.find(path) else { return Vec::new() };
    let Some(kind) = job.kind(path) else { return Vec::new() };
    let listed: Vec<String> = crate::view::elements(job).into_iter().filter(|el| el.path == path).flat_map(|el| el.rows.into_iter().filter(|r| !r.derived && !r.label.contains(": ")).map(|r| r.label)).collect();
    let mut has = Vec::new();
    for label in listed {
        if let Ok(Some(found)) = put(job, e, path, kind, "", &label, Do::Probe, None, "") {
            has.push((label, found.said == "length"));
        }
    }
    has
}

/// The same, of the values named: for a caller that has the element's rows to hand
/// and asks about many elements, so the job is not read through again for each.
pub(crate) fn takes_among(job: &mut Job, path: &str, labels: &[String]) -> Vec<(String, bool)> {
    let Some(e) = job.find(path) else { return Vec::new() };
    let Some(kind) = job.kind(path) else { return Vec::new() };
    let mut has = Vec::new();
    for label in labels {
        if let Ok(Some(found)) = put(job, e, path, kind, "", label, Do::Probe, None, "") {
            has.push((label.clone(), found.said == "length"));
        }
    }
    has
}

/// Do `reading` to the element's value of that name. None when it has no such value.
#[allow(clippy::too_many_arguments)]
pub(super) fn put(job: &mut Job, e: Entity, path: &str, kind: Kind, name: &str, what: &str, reading: Do, to: Option<Justify>, source: &str) -> Result<Option<Measured>, String> {
    {
        let name = name.to_string();
        let mut also = Vec::new();
        // One component after another, until one has a value of this name. `$slot` picks
        // the value out of a copy; the copy is checked whole before it replaces what is
        // there.
        macro_rules! on {
            ($comp:ty, $check:expr, |$c:ident| $slot:expr) => {
                if let Some(mut $c) = job.world.get::<$comp>(e).cloned() {
                    let slot: Option<Slot> = $slot;
                    if let Some(slot) = slot {
                        let said = apply(slot, &name, what, reading, source)?;
                        #[allow(clippy::redundant_closure_call)]
                        ($check)(&$c)?;
                        job.put(path, $c)?;
                        return Ok(Some(Measured { said, also }));
                    }
                }
            };
        }
        // A storey: its height is the floor to floor a person shoots, and it says where
        // the floors above are.
        if let Some(mut c) = job.world.get::<Level>(e).cloned() {
            let slot = match what {
                "elevation" => Some(Slot::Length(&mut c.elevation)),
                "level height" => Some(Slot::Length(&mut c.height)),
                "rooms find their walls at" => c.computation_height.as_mut().map(Slot::Length),
                _ => None,
            };
            if let Some(slot) = slot {
                let said = apply(slot, &name, what, reading, source)?;
                building::check_level(path, kind, &c)?;
                let before = if matches!(reading, Do::Probe) { Vec::new() } else { storeys_beside(job, e) };
                job.put(path, c.clone())?;
                // A storey's floor, its height and the floor above say one thing three
                // ways. Whichever is measured or checked, the three are made to agree,
                // or the measurement is refused: by a length or by "same" alike.
                if !matches!(reading, Do::Probe) {
                    match what {
                        "level height" => floors_above(job, e, path, &name, &c, source, &mut also)?,
                        "elevation" => floor_set(job, e, path, &name, &c, source, &mut also)?,
                        _ => {}
                    }
                    if matches!(what, "level height" | "elevation") {
                        settle(job, e, &before, source, &mut also)?;
                    }
                    if let ("level height", Do::Length(_)) = (what, reading) {
                        walls_as_they_were(job, path, &name, &c.height, &mut also);
                    }
                }
                return Ok(Some(Measured { said, also }));
            }
        }
        // A low-slope roof's drains, checked where they are, and the insulation's
        // thickness at them, measured (call 142: the field list never asked of them,
        // though the insulation's money rides on both).
        // Whether a thing is existing, new or to come down is checked by looking (call 148).
        on!(Work, |c: &Work| check::work(path, kind, c), |c| if what == "work" { Some(Slot::Other(&mut c.status)) } else { None });
        on!(Taper, |c: &Taper| check::taper(path, kind, c), |c| match what {
            "drains" => Some(Slot::Other(&mut c.drains)),
            "thickness at the drain" => Some(Slot::Length(&mut c.at_drain)),
            _ => None,
        });
        on!(WallType, |c: &WallType| building::check_wall_type(path, kind, c), |c| if what == "wall thickness" || what == "footing width" { Some(Slot::Length(&mut c.thickness)) } else { layer_slot(&mut c.layers, what) });
        on!(FloorType, |c: &FloorType| building::check_floor_type(path, kind, c), |c| if what == "floor thickness" { Some(Slot::Length(&mut c.thickness)) } else { layer_slot(&mut c.layers, what) });
        // An item: what is placed from it is as big as it says, so each follows.
        if let Some(mut c) = job.world.get::<Item>(e).cloned() {
            let slot = match what {
                "width" => Some(Slot::Length(&mut c.width)),
                "depth" => Some(Slot::Length(&mut c.depth)),
                "height" => Some(Slot::Length(&mut c.height)),
                _ => None,
            };
            if let Some(slot) = slot {
                let said = apply(slot, &name, what, reading, source)?;
                building::check_item(path, kind, &c)?;
                // Where the item says where it connects, a size that puts a connection outside its box is refused (call 211).
                super::connections::item_fits(job, path, &c).map_err(|why| {
                    // The size typed, and what to do first (call 213 point 10): the connection is moved, then the size is typed.
                    let now = match what {
                        "width" => &c.width,
                        "depth" => &c.depth,
                        _ => &c.height,
                    };
                    let typed = now.value.as_ref().map(|l| units::show_length(l, &now.unit)).unwrap_or_default();
                    let why = why.strip_prefix(&format!("{name:?}: ")).unwrap_or(&why);
                    format!("{what} {typed} for {name}: {why}; move the connection first (change its Up, Back or Across figure), then type the size")
                })?;
                job.put(path, c.clone())?;
                if !matches!(reading, Do::Probe) {
                    for at in super::placed_follow(job, path, &name, &c)? {
                        also.push(format!("{at} is one of it and is now that size"));
                    }
                    // Their connections follow, and a run left standing off its connection is counted.
                    also.extend(super::connections::follow(job, path)?.lines());
                }
                return Ok(Some(Measured { said, also }));
            }
        }
        on!(OpeningType, |c: &OpeningType| building::check_opening_type(path, kind, c), |c| match what {
            "width" => Some(Slot::Length(&mut c.width)),
            "height" => Some(Slot::Length(&mut c.height)),
            building::hand::OPENS => c.operation.as_mut().map(|v| Slot::Other(v)),
            _ => None,
        });
        on!(Wall, |c: &Wall| building::check_wall(path, kind, c), |c| match what {
            "type" => Some(Slot::Other(&mut c.type_name)),
            // A footing's values are listed, and measured, in a footing's words and no
            // other: a wall has a line and a height, a footing a line and a depth (J21-6:
            // "height" was still taken on a footing, as a second name for its depth).
            "wall line" if kind != Kind::Footing => Some(Slot::Other(&mut c.line)),
            "footing line" if kind == Kind::Footing => Some(Slot::Other(&mut c.line)),
            "top level" => c.top_level.as_mut().map(|v| Slot::Other(v)),
            "height" if kind != Kind::Footing => c.height.as_mut().map(Slot::Length),
            "depth" if kind == Kind::Footing => c.height.as_mut().map(Slot::Length),
            "base offset" if kind != Kind::Footing => c.base_offset.as_mut().map(Slot::Length),
            "top, above its level's floor" if kind == Kind::Footing => c.base_offset.as_mut().map(Slot::Length),
            "top offset" => c.top_offset.as_mut().map(Slot::Length),
            _ => None,
        });
        on!(Opening, |c: &Opening| building::check_opening(path, kind, c), |c| match what {
            "type" => Some(Slot::Other(&mut c.type_name)),
            "center, along the wall" => Some(Slot::Length(&mut c.offset)),
            "sill" => Some(Slot::Length(&mut c.sill)),
            "hinge" => c.hinge.as_mut().map(|v| Slot::Other(v)),
            "swing" => c.swing.as_mut().map(|v| Slot::Other(v)),
            _ => None,
        });
        on!(Floor, |c: &Floor| building::check_floor(path, kind, c), |c| match what {
            "type" => Some(Slot::Other(&mut c.type_name)),
            "boundary" => Some(Slot::Other(&mut c.boundary)),
            "offset" => c.offset.as_mut().map(Slot::Length),
            _ => None,
        });
        on!(SegmentType, |c: &SegmentType| building::check_segment_type(path, kind, c), |c| match what {
            "diameter" if c.round => Some(Slot::Length(&mut c.width)),
            "width" if !c.round => Some(Slot::Length(&mut c.width)),
            "depth" => c.depth.as_mut().map(Slot::Length),
            "weight per foot" => c.weight_per_foot.as_mut().map(|v| Slot::Other(v)),
            _ => None,
        });
        // Which way a floor's joists run, found out (call 165).
        on!(JoistsSpan, |c: &JoistsSpan| building::check_joists_span(path, kind, c), |c| if what == "joists span" { Some(Slot::Other(&mut c.0)) } else { None });
        // What a floor's joists bear on, found out (call 428).
        on!(JoistsBear, |c: &JoistsBear| building::check_joists_bear(path, kind, c), |c| if what == "joists bear on" { Some(Slot::Other(&mut c.0)) } else { None });
        // A post and a pad footing (call 164).
        on!(Stood, |c: &Stood| building::check_column(path, kind, c), |c| match what {
            "type" => Some(Slot::Other(&mut c.type_name)),
            "position" => Some(Slot::Other(&mut c.at)),
            "base, above its level's floor" => Some(Slot::Length(&mut c.base_offset)),
            "height" | "thickness" => Some(Slot::Length(&mut c.height)),
            _ => None,
        });
        if let Some(mut c) = job.world.get::<Segment>(e).cloned() {
            let level = c.end_offset.is_none();
            let end = match what {
                "height above its level" if level => Some(false),
                "height above its level, first end" if !level => Some(false),
                "height above its level, second end" if !level => Some(true),
                _ => None,
            };
            if let Some(second) = end {
                if let (Some(to), Do::Length(_)) = (to, reading) {
                    if to != c.justify {
                        if !level {
                            return Err(format!(
                                "{name} slopes, and its heights are held to its {}: a measurement to its {} at one end would leave the other end a guess. Measure to its {}, or work the height out and enter that",
                                line_said(c.justify),
                                line_said(to),
                                line_said(c.justify)
                            ));
                        }
                        if to != Justify::Centre && !sized(job, &c) {
                            return Err(format!("{name}'s size is not known, so its center cannot be worked from its {}; give its type a size first, or measure to its center", line_said(to)));
                        }
                        also.push(format!("{name}'s height is now held to its {} (it was held to its {})", line_said(to), line_said(c.justify)));
                        c.justify = to;
                    }
                } else if to.is_some_and(|to| to != c.justify) {
                    return Err(format!("\"same\" is said of {name}'s height as it is held, to its {}; leave the line out", line_said(c.justify)));
                }
                let slot = if second { c.end_offset.as_mut().map(Slot::Length) } else { Some(Slot::Length(&mut c.offset)) };
                let slot = slot.ok_or_else(|| format!("{name} has no second height"))?;
                let said = apply(slot, &name, what, reading, source)?;
                building::check_segment(path, kind, &c)?;
                job.put(path, c)?;
                return Ok(Some(Measured { said, also }));
            }
            if to.is_some() {
                return Err(format!("only {name}'s height is measured to its bottom, its center or its top"));
            }
        }
        on!(Segment, |c: &Segment| building::check_segment(path, kind, c), |c| match what {
            "type" => Some(Slot::Other(&mut c.type_name)),
            "line on the plan" => Some(Slot::Other(&mut c.line)),
            _ => None,
        });
        on!(Placed, |c: &Placed| building::check_placed(path, kind, c), |c| match what {
            "what it is" => Some(Slot::Other(&mut c.what)),
            "position" => Some(Slot::Other(&mut c.at)),
            "height above its level" => Some(Slot::Length(&mut c.offset)),
            "turned" => c.angle.as_mut().map(|v| Slot::Other(v)),
            "size" => Some(Slot::Other(&mut c.size)),
            _ => None,
        });
        on!(Connectors, |c: &Connectors| building::check_connectors(path, kind, c), |c| numbered(what, "connection ").and_then(|(n, rest)| {
            let k = c.0.get_mut(n - 1)?;
            if rest == " size" {
                k.size.as_mut().map(Slot::Length)
            } else if rest.starts_with(" (") || rest.starts_with(": ") {
                Some(Slot::Other(&mut k.at))
            } else {
                None
            }
        }));
        on!(Room, |c: &Room| building::check_room(path, kind, c), |c| match what {
            "a point inside it" => Some(Slot::Other(&mut c.point)),
            "number" => c.number.as_mut().map(|v| Slot::Other(v)),
            _ => None,
        });
        on!(RoomLine, |c: &RoomLine| building::check_room_line(path, kind, c), |c| if what == "line" { Some(Slot::Other(&mut c.line)) } else { None });
        on!(InSystem, |c: &InSystem| building::check_in_system(path, kind, c), |c| if what == "system" { Some(Slot::Other(&mut c.0)) } else { None });
        // The roof's own lengths.
        on!(Height, |c: &Height| check::height(path, kind, c), |c| if what == "height" { Some(Slot::Length(&mut c.0)) } else { None });
        // A drawing's scale was read off the sheet, and every figure traced over it rests
        // on that. One dimension of the building taped on site and found to be what the
        // sheet says settles it: the dimension the scale was set from is then Known.
        // Where the sheet sits on the plan is not a thing to find on site, and is not
        // asked (J22A-18).
        if what == "scale dimension" {
            if let Some(mut c) = job.world.get::<crate::plans::Drawing>(e).cloned() {
                if let Some(scale) = c.scale.as_mut() {
                    if matches!(reading, Do::Length(_)) {
                        return Err(format!("{name}'s scale is set from two points on the sheet and the dimension between them: tape that dimension on site; if it is as the sheet says, say \"same\"; if it is not, set the scale again from what the tape read"));
                    }
                    let said = apply(Slot::Other(&mut scale.distance), &name, what, reading, source)?;
                    job.put(path, c)?;
                    return Ok(Some(Measured { said, also }));
                }
            }
        }
        // A roof solved from its footprint. Its eave height is one length a person
        // shoots; its footprint and how each edge rises are looked at and found as drawn.
        // The roof is solved again, so every plane and line under it follows and says
        // so: until this was here nothing a roof drawn in the window rested on could be
        // made Known on site, and the verify-in-field list left the roof out (J22A-18).
        if let Some(mut c) = job.world.get::<Footprint>(e).cloned() {
            // An edge found to rise otherwise than drawn is given the pitch read on site
            // ("7:12"): it is not a length, and "move it to where it is" was no answer
            // (J23-1).
            let read_pitch = match (numbered(what, "edge "), reading) {
                (Some((n, "")), Do::Length(typed)) if n <= c.edges.len() => Some((n, typed)),
                _ => None,
            };
            if let Some((n, typed)) = read_pitch {
                let pitch = units::parse_pitch(typed).map_err(|why| format!("{why}. How an edge of a roof rises is read with a pitch gauge: type it like 7:12, or say \"same\""))?;
                let edge = &mut c.edges[n - 1];
                let was = match edge.value {
                    Some(Rise::Pitch(p)) => format!("it was {}:12, {}: {}", crate::view::num(p), status_said(edge.status), edge.source),
                    Some(Rise::Gable) => format!("it was a gable, {}: {}", status_said(edge.status), edge.source),
                    None => format!("it was not known: {}", edge.source),
                };
                *edge = Val { value: Some(Rise::Pitch(pitch)), unit: units::PITCH.into(), status: Status::Known, source: source.into() };
                let said = format!("{name}: {what} is {}:12, measured ({was})", crate::view::num(pitch));
                check::footprint(path, kind, &c)?;
                job.put(path, c)?;
                solved_again(job, path, &name, &mut also)?;
                return Ok(Some(Measured { said, also }));
            }
            let was_out = building::overhang_of(&c);
            // The two a roof may hold none of yet (call 505) are typed as they would be read: the overhang it was drawn with, and
            // a height above plate of 0 ft.
            match what {
                "overhang" => c.overhang = was_out.clone().or_else(|| Some(Val { value: None, unit: units::FT.into(), status: Status::Unknown, source: "none said".into() })),
                "height above plate" => c.height_above_plate = Some(building::plate_of(&c)),
                _ => {}
            }
            let slot = match what {
                "footprint" => Some(Slot::Other(&mut c.points)),
                "eave height" => Some(Slot::Length(&mut c.eave_height)),
                "overhang" => c.overhang.as_mut().map(Slot::Length),
                "height above plate" => c.height_above_plate.as_mut().map(Slot::Length),
                _ => numbered(what, "edge ").filter(|(_, rest)| rest.is_empty()).and_then(|(n, _)| c.edges.get_mut(n - 1)).map(|v| Slot::Other(v)),
            };
            if let Some(slot) = slot {
                let said = apply(slot, &name, what, reading, source)?;
                if matches!(reading, Do::Probe) {
                    return Ok(Some(Measured { said, also }));
                }
                if what == "overhang" {
                    // An eave height someone measured is not worked again from this reading (call 551).
                    let dated = job.find(path).and_then(|e| job.world.get::<crate::measured::MeasuredOn>(e)).and_then(|m| m.0.get("eave height")).is_some_and(|t| t.source == c.eave_height.source);
                    let eave_read = c.eave_height.status == Status::Known && (dated || crate::measured::on_site(&c.eave_height.source));
                    also.extend(building::carry_overhang_by(&mut c, was_out, eave_read)?);
                }
                check::footprint(path, kind, &c)?;
                // An eave at the job's zero or under it is taken (a canopy over a
                // basement door is there) and remarked on: it is far more often a
                // reading typed wrong (J23-4).
                if what == "eave height" && matches!(reading, Do::Length(_)) && c.eave_height.feet().is_some_and(|ft| ft <= 0.0) {
                    also.push(format!("{} puts the eaves at or below the job's zero, where the lowest floor usually is: if that is not where they are, measure again", length_said(&c.eave_height)));
                }
                job.put(path, c)?;
                solved_again(job, path, &name, &mut also)?;
                return Ok(Some(Measured { said, also }));
            }
        }
        // A plane solved from its roof's footprint has the roof's eave height and rises
        // as its edge of the footprint does: what is put on the plane is lost the next
        // time the roof is solved. So a measurement taken at the plane is put on the
        // roof, where it holds, and is said of the roof.
        if let Some(solved) = job.world.get::<Solved>(e).cloned() {
            let of_roof = match (what, solved.edge) {
                ("eave height", _) => Some("eave height".to_string()),
                ("pitch", Some(edge)) => Some(format!("edge {edge}")),
                _ => None,
            };
            if let Some(of_roof) = of_roof {
                let Some(roof) = job.find(&solved.from) else { return Ok(None) };
                let Some(roof_kind) = job.kind(&solved.from) else { return Ok(None) };
                if job.world.get::<Footprint>(roof).is_none() {
                    return Ok(None);
                }
                let roof_name = job.world.get::<Node>(roof).map(|n| n.name.clone()).unwrap_or_else(|| solved.from.clone());
                let Some(mut done) = put(job, roof, &solved.from, roof_kind, &roof_name, &of_roof, reading, None, source)? else { return Ok(None) };
                if !matches!(reading, Do::Probe) {
                    // Said of the plane, which is where it was taken, and then whose it is.
                    done.said = done.said.replacen(&format!("{roof_name}: {of_roof}"), &format!("{name}: {what}"), 1);
                    done.also.insert(0, if what == "pitch" { format!("it is held on the roof this plane is solved from ({roof_name}), as how its edge {} rises", solved.edge.unwrap_or(0)) } else { format!("it is held on the roof this plane is solved from ({roof_name}): every plane of that roof has the one eave height") });
                }
                return Ok(Some(done));
            }
        }
        on!(Outline, |c: &Outline| check::outline(path, kind, c), |c| if what == "eave height" { Some(Slot::Length(&mut c.eave_height)) } else { None });
        Ok(None)
    }
}

fn line_said(j: Justify) -> &'static str {
    match j {
        Justify::Top => "top",
        Justify::Centre => "center",
        Justify::Bottom => "bottom",
    }
}

/// Whether the run's type gives it a size, so its centre can be worked from an edge.
fn sized(job: &mut Job, run: &Segment) -> bool {
    let Some(t) = run.type_name.value.as_ref().and_then(|p| job.find(p)) else { return false };
    job.world.get::<SegmentType>(t).is_some_and(|t| t.round_ft().is_some() || t.rect_ft().is_some())
}

/// The storeys beside this one (under the same parent), each with its floor's height in
/// feet where it has one, lowest first.
fn storeys_beside(job: &mut Job, me: Entity) -> Vec<(String, String, Level, Option<f64>)> {
    let parent = job.world.get::<Node>(me).and_then(|n| n.parent.clone());
    let mut q = job.world.query::<(&Node, &Level)>();
    let mut all: Vec<(String, String, Level, Option<f64>)> = q.iter(&job.world).filter(|(n, _)| n.parent == parent).map(|(n, l)| (n.path.clone(), n.name.clone(), l.clone(), l.elevation.feet())).collect();
    all.sort_by(|a, b| a.3.unwrap_or(f64::INFINITY).total_cmp(&b.3.unwrap_or(f64::INFINITY)));
    all
}

/// Walls on a storey that stand to their own height, taller than the storey now is:
/// each said, since nothing moves them.
fn walls_through(job: &mut Job, storey: &str, tall: f64, above: &str, also: &mut Vec<String>) {
    let mut q = job.world.query::<(&Node, &Wall)>();
    for (n, w) in q.iter(&job.world) {
        if n.parent.as_deref() != Some(storey) || w.top_level.is_some() {
            continue;
        }
        let Some(height) = w.height.as_ref().and_then(|h| h.feet()) else { continue };
        let top = w.base_offset.as_ref().and_then(|o| o.feet()).unwrap_or(0.0) + height;
        if top > tall + AGREE_FT {
            also.push(format!("{} stands {} by its own height: that is {} above {above}'s floor now. Measure its height, or hold its top to {above}", n.name, feet_said(top), feet_said(top - tall)));
        }
    }
}

/// The walls of a level that stand by their own height, at another than the level's as it was just measured: how many, how high, and
/// that they were not changed (contract 543K). A wall whose top is held to a level follows, and is not among them.
fn walls_as_they_were(job: &mut Job, storey: &str, name: &str, measured: &Val<Len>, also: &mut Vec<String>) {
    let Some(tall) = measured.feet() else { return };
    let gone = crate::components::demolished(&mut job.world);
    let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
    let mut own: Vec<f64> = q.iter(&job.world).filter(|(n, k, w)| **k == Kind::Wall && n.parent.as_deref() == Some(storey) && w.top_level.is_none() && !gone.contains(&n.path)).filter_map(|(_, _, w)| w.height.as_ref()?.feet()).filter(|h| (h - tall).abs() > AGREE_FT).collect();
    if own.is_empty() {
        return;
    }
    let count = own.len();
    own.sort_by(f64::total_cmp);
    own.dedup_by(|a, b| (*a - *b).abs() <= AGREE_FT);
    let heights: Vec<String> = own.iter().map(|h| units::length_said(*h)).collect();
    let (walls, stand, were) = if count == 1 { ("wall", "stands", "was") } else { ("walls", "stand", "were") };
    also.push(format!("{count} {walls} on {name} {stand} at {} by {} own height and {were} not changed", crate::view::listed(&heights), if count == 1 { "its" } else { "their" }));
}

/// A roof's eave height is its own value and does not follow a floor: said when a
/// floor has moved.
fn roofs_stay(job: &mut Job, also: &mut Vec<String>) {
    let mut q = job.world.query::<(&Node, &Kind)>();
    let roofs: Vec<String> = q.iter(&job.world).filter(|(_, k)| **k == Kind::Roof).map(|(n, _)| n.name.clone()).collect();
    if !roofs.is_empty() {
        also.push(format!("the eave height of {} is its own value and did not move with the floor: check it against the walls under it", roofs.join(", ")));
    }
}

/// A storey's height was measured floor to floor, or checked: the floors above are where
/// that puts them. The next storey up sits at this floor plus the height, as sure as the
/// less sure of the two. Storeys above that move by the same amount and stay as sure as
/// they were. A floor that is Known in its own right is not moved: if it is the next one
/// up and this puts it more than an eighth of an inch elsewhere, the three values
/// disagree and the measurement is refused. A floor that is Known only because this
/// storey's height was measured before follows it when it is measured again.
fn floors_above(job: &mut Job, me: Entity, path: &str, name: &str, level: &Level, source: &str, also: &mut Vec<String>) -> Result<(), String> {
    let measured = level.height.feet().ok_or("the level height is not a length this program can use")?;
    let Some(floor) = level.elevation.feet() else {
        also.push(format!("no floor above was moved: {name}'s own floor is not known"));
        return Ok(());
    };
    let beside = storeys_beside(job, me);
    for (_, n, _, z) in &beside {
        if z.is_none() {
            also.push(format!("{n}'s floor is not known and was left so"));
        }
    }
    let above: Vec<(String, String, Level, f64)> = beside.into_iter().filter(|(p, ..)| p != path).filter_map(|(p, n, l, z)| z.filter(|z| *z > floor + 1.0e-9).map(|z| (p, n, l, z))).collect();
    let Some((next_path, next_name, next, was)) = above.first().cloned() else { return Ok(()) };
    let target = ((floor + measured) * 1.0e9).round() / 1.0e9;
    // Known in its own right: not a floor that is Known only because this storey's
    // height was measured before. One that followed and was then checked on site has
    // had that said of it ("...; found as drawn"), and is its own.
    let followed = next.elevation.source.starts_with(&follows(name)) && !next.elevation.source.contains("; ");
    let its_own = next.elevation.status == Status::Known && !followed;
    if its_own {
        if (target - was).abs() > AGREE_FT {
            return Err(format!(
                "{name}'s floor is at {} ({}) and {next_name}'s floor is Known at {} ({}): that is {} floor to floor, and this measurement says {}. One of the three is wrong, and the program does not pick",
                feet_said(floor),
                level.elevation.source,
                feet_said(was),
                next.elevation.source,
                feet_said(was - floor),
                feet_said(measured)
            ));
        }
        if (target - was).abs() > 1.0e-6 {
            also.push(format!("{next_name}'s floor is Known at {}; this puts it at {}, within an eighth of an inch, and it was left where it is", feet_said(was), feet_said(target)));
        }
        walls_through(job, path, was - floor, &next_name, also);
        return Ok(());
    }
    let status = level.elevation.status.max(level.height.status);
    let mut moved = next.clone();
    let (value, unit) = written_like(&next.elevation, target);
    moved.elevation = Val { value: Some(value), unit, status, source: format!("{} ({source})", follows(name)) };
    building::check_level(&next_path, Kind::Storey, &moved)?;
    job.put(&next_path, moved)?;
    let by = target - was;
    if by.abs() > 1.0e-9 || status != next.elevation.status {
        also.push(format!("{next_name}'s floor is now at {}, {}; it was at {}", feet_said(target), status_said(status), feet_said(was)));
    }
    walls_through(job, path, measured, &next_name, also);
    if by.abs() < 1.0e-9 {
        return Ok(());
    }
    let how = if by > 0.0 { format!("moved up {}", feet_said(by)) } else { format!("moved down {}", feet_said(-by)) };
    let mut top = target;
    let mut below = next_name;
    for (p, n, l, z) in above.into_iter().skip(1) {
        // Known only as the floor below it and that level's height: it goes with them, as sure as it was.
        let worked = l.elevation.status == Status::Known && l.elevation.source.starts_with(&follows(&below)) && !l.elevation.source.contains("; ");
        below = n.clone();
        if l.elevation.status == Status::Known && !worked {
            if z <= top + 1.0e-9 {
                return Err(format!("{n}'s floor is Known at {} ({}), and this measurement puts the floor below it at {}: one of them is wrong, and the program does not pick", feet_said(z), l.elevation.source, feet_said(top)));
            }
            also.push(format!("{n}'s floor is Known at {} and was left there, with every floor above it", feet_said(z)));
            break;
        }
        let mut shifted = l.clone();
        top = ((z + by) * 1.0e9).round() / 1.0e9;
        let (value, unit) = written_like(&l.elevation, top);
        shifted.elevation = Val { value: Some(value), unit, status: l.elevation.status, source: if worked { l.elevation.source.clone() } else { after(&l.elevation.source, &format!("{how} with the floor below"), source) } };
        building::check_level(&p, Kind::Storey, &shifted)?;
        job.put(&p, shifted)?;
        also.push(format!("{n}'s floor is now at {}; it was at {}", feet_said(top), feet_said(z)));
    }
    roofs_stay(job, also);
    Ok(())
}

/// Whether a storey's height is Known only as the way up between two floors: nobody measured
/// it, and it follows them when one is measured again.
fn height_follows(height: &Val<Len>, name: &str) -> bool {
    let s = &height.source;
    (s.starts_with(&format!("{name}'s floor and ")) || s.starts_with(&format!("{name}'s floor ("))) && s.contains("'s floor") && !s.contains("; found ")
}

/// What follows by arithmetic from the floors and heights that are Known, from the lowest
/// floor up: a floor and the height over it give the floor above, and two floors give the
/// height between them. So the same readings leave the same certainty in whatever order they
/// are typed, and one that agrees leaves no less Known than one that differs (call 462 part D).
/// `before` is the storeys as they were: a contradiction this measurement did not make is not its to refuse.
fn settle(job: &mut Job, me: Entity, before: &[(String, String, Level, Option<f64>)], source: &str, also: &mut Vec<String>) -> Result<(), String> {
    let apart = |lo: &Level, hi: &Level| Some((lo.elevation.feet()? + lo.height.feet()? - hi.elevation.feet()?).abs());
    let count = storeys_beside(job, me).iter().filter(|s| s.3.is_some()).count();
    for i in 1..count {
        // Read again each time: the pair below may just have moved this one.
        let all = storeys_beside(job, me);
        let ((lo_path, lo_name, lo, _), (hi_path, hi_name, hi, _)) = (&all[i - 1], &all[i]);
        if lo.elevation.status != Status::Known {
            continue;
        }
        // Two floors this measurement did not reach stay as they were drawn, agreeing or not.
        let as_it_was = |p: &String, l: &Level| before.iter().any(|b| &b.0 == p && b.2.elevation == l.elevation && b.2.height == l.height);
        if as_it_was(lo_path, lo) && as_it_was(hi_path, hi) {
            continue;
        }
        let height_known = lo.height.status == Status::Known && lo.height.feet().is_some();
        let worked = height_known && height_follows(&lo.height, lo_name);
        let floor_known = hi.elevation.status == Status::Known;
        let floor_follows = hi.elevation.source.starts_with(&follows(lo_name)) && !hi.elevation.source.contains("; ");
        let off = apart(lo, hi);
        let differs = off.is_none_or(|d| d > 1.0e-6);
        if height_known && !worked && (!floor_known || (floor_follows && differs)) {
            let Some(lo_e) = job.find(lo_path) else { continue };
            floors_above(job, lo_e, lo_path, lo_name, lo, source, also)?;
        } else if floor_known && (!height_known || (worked && differs)) {
            let (Some(under), Some(over)) = (lo.elevation.feet(), hi.elevation.feet()) else { continue };
            let way_up = ((over - under) * 1.0e9).round() / 1.0e9;
            let mut fitted = lo.clone();
            if differs {
                let (value, unit) = written_like(&lo.height, way_up);
                (fitted.height.value, fitted.height.unit) = (Some(value), unit);
            }
            fitted.height.status = Status::Known;
            fitted.height.source = format!("{lo_name}'s floor and {hi_name}'s floor ({source})");
            building::check_level(lo_path, Kind::Storey, &fitted)?;
            job.put(lo_path, fitted)?;
            let was = if differs { lo.height.feet().map(feet_said).unwrap_or_else(|| "not known".to_string()) } else { status_said(lo.height.status).to_string() };
            also.push(format!("{lo_name}'s level height is now {}, Known: the way up from its floor to {hi_name}'s; it was {was}", feet_said(way_up)));
            if differs {
                walls_through(job, lo_path, way_up, hi_name, also);
            }
        } else if height_known && floor_known && off.is_some_and(|d| d > AGREE_FT) {
            let had = |p: &String| before.iter().find(|b| &b.0 == p).map(|b| &b.2);
            if had(lo_path).zip(had(hi_path)).and_then(|(a, b)| apart(a, b)).is_none_or(|d| d <= AGREE_FT) {
                return Err(format!(
                    "this puts {lo_name}'s floor at {}, and its level height is Known at {} ({}) and {hi_name}'s floor at {} ({}): the three do not agree. One of them is wrong, and the program does not pick",
                    lo.elevation.feet().map(feet_said).unwrap_or_default(),
                    lo.height.feet().map(feet_said).unwrap_or_default(),
                    lo.height.source,
                    hi.elevation.feet().map(feet_said).unwrap_or_default(),
                    hi.elevation.source
                ));
            }
        }
    }
    Ok(())
}

/// A storey's floor was measured, or checked. The storey below's height is the way up
/// to this floor, and this storey's own height is the way up to the next: each is made
/// to agree with the floor, as sure as what it is worked from, or, where it is Known in
/// its own right and more than an eighth of an inch out, the measurement is refused.
fn floor_set(job: &mut Job, me: Entity, path: &str, name: &str, level: &Level, source: &str, also: &mut Vec<String>) -> Result<(), String> {
    let Some(floor) = level.elevation.feet() else { return Ok(()) };
    let beside = storeys_beside(job, me);
    // The storey below: the highest whose floor is under this one.
    let below = beside.iter().filter(|(p, ..)| p != path).rfind(|(.., z)| z.is_some_and(|z| z < floor - 1.0e-9)).cloned();
    if let Some((below_path, below_name, below_level, Some(under))) = below {
        let way_up = ((floor - under) * 1.0e9).round() / 1.0e9;
        match below_level.height.feet() {
            Some(h) if (h - way_up).abs() <= AGREE_FT => {}
            // A height that was itself measured is not written over, however sure the floor
            // under it is: typed the other way round, the same readings are refused too.
            Some(h) if below_level.height.status == Status::Known && !height_follows(&below_level.height, &below_name) => {
                return Err(format!(
                    "{below_name}'s floor is at {} ({}) and its level height is Known at {} ({}): that puts {name}'s floor at {}, and this says {}. One of the three is wrong, and the program does not pick",
                    feet_said(under),
                    below_level.elevation.source,
                    feet_said(h),
                    below_level.height.source,
                    feet_said(under + h),
                    feet_said(floor)
                ));
            }
            was => {
                let mut fitted = below_level.clone();
                let status = below_level.elevation.status.max(level.elevation.status);
                let (value, unit) = written_like(&below_level.height, way_up);
                fitted.height = Val { value: Some(value), unit, status, source: format!("{below_name}'s floor and {name}'s floor ({source})") };
                building::check_level(&below_path, Kind::Storey, &fitted)?;
                job.put(&below_path, fitted)?;
                also.push(format!("{below_name}'s level height is now {}, {}: the way up from its floor to this one; it was {}", feet_said(way_up), status_said(status), was.map(feet_said).unwrap_or_else(|| "not known".to_string())));
                walls_through(job, &below_path, way_up, name, also);
            }
        }
    }
    // The storey above: this storey's own height is the way up to it.
    let above = beside.iter().filter(|(p, ..)| p != path).find(|(.., z)| z.is_some_and(|z| z > floor + 1.0e-9)).cloned();
    if let Some((_, above_name, above_level, Some(over))) = above {
        let way_up = ((over - floor) * 1.0e9).round() / 1.0e9;
        match level.height.feet() {
            Some(h) if (h - way_up).abs() <= AGREE_FT => {}
            // This storey's height is Known: the floor above follows it, or, Known in
            // its own right and elsewhere, refuses the measurement.
            Some(_) if level.height.status == Status::Known && !height_follows(&level.height, name) => floors_above(job, me, path, name, level, source, also)?,
            was => {
                let mut fitted = level.clone();
                let status = level.elevation.status.max(above_level.elevation.status);
                let (value, unit) = written_like(&level.height, way_up);
                fitted.height = Val { value: Some(value), unit, status, source: format!("{name}'s floor ({source}) and {above_name}'s floor") };
                building::check_level(path, Kind::Storey, &fitted)?;
                job.put(path, fitted)?;
                also.push(format!("{name}'s level height is now {}, {}: the way up from this floor to {above_name}'s; it was {}", feet_said(way_up), status_said(status), was.map(feet_said).unwrap_or_else(|| "not known".to_string())));
                walls_through(job, path, way_up, &above_name, also);
            }
        }
    }
    Ok(())
}
