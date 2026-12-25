//! What is in the price twice (calls 136, 146, 452 and 462): a roof and what is on it, a room's floor and the floor
//! under it, by what each is carried at. Nothing is taken off: each is said, with what is there and what it comes to.

use super::*;
use crate::derive::ROOF_LINES;
use bevy_ecs::{entity::Entity, world::World};

/// A roof priced whole, with what is on it that is priced on its own as well.
#[derive(Clone, Debug, PartialEq)]
pub struct RoofTwice {
    pub roof: String,
    /// Its planes and its edges that carry lines of their own for what the roof's lines buy, by name.
    pub on: Vec<String>,
    /// Those lines, each once: by its own words, and by the roof's where they are not the same.
    pub buys: Vec<String>,
}

/// The figures a line for the whole of a roof plane, or of a roof, is worked from.
pub(super) const AREA: &[&str] = &["surface_area", "squares"];

/// The figure of a roof that adds up the edges of this kind (`eave_length`). None for a thing that is no edge of one.
pub(super) fn length_on_the_roof(kind: Kind) -> Option<&'static str> {
    ROOF_LINES.iter().find(|(k, _)| *k == kind).map(|(_, name)| *name)
}

/// Whether a line of a roof is worked from the area of its planes, or from the length of its edges of this kind: such a
/// line buys them, and no other line of the roof does (call 462, B3).
pub(super) fn covers(line: &CostLine, kind: Kind) -> bool {
    if kind.is_area() { names_any(line, AREA) } else { length_on_the_roof(kind).is_some_and(|name| names_any(line, &[name])) }
}

/// Whether two lines could be the same work: neither says another cost type or another division than the other. A
/// subcontract takes in its material and its labor.
fn could_be_the_same(a: &CostLine, b: &CostLine) -> bool {
    let class = match (a.class, b.class) {
        (Some(x), Some(y)) => x == y || x == Class::Subcontract || y == Class::Subcontract,
        _ => true,
    };
    class && a.division.zip(b.division).is_none_or(|(x, y)| x == y)
}

/// Whether a roof's line and a line on a plane or an edge of it are worked from the same area or the same length.
fn same_measure(roof: &CostLine, on: &CostLine, kind: Kind) -> bool {
    let own: &[&str] = if kind.is_area() { &["surface_area", "squares", "plan_area"] } else { &["true_length", "plan_length"] };
    could_be_the_same(roof, on) && covers(roof, kind) && names_any(on, own)
}

/// What a material line buys, as names are compared: the material it is made of, or its
/// own words where it names none.
fn what_it_buys(w: &World, e: Entity, line: &CostLine) -> String {
    let of_the_thing = || w.get::<MadeOf>(e).filter(|_| line.of_material).and_then(|m| m.0.value.clone());
    crate::check::plain_name(&line.made_of.clone().or_else(of_the_thing).unwrap_or_else(|| line.description.clone()))
}

/// Whether one line's words, the edges' own and any size aside, hold the other's. The assemblies name one cap "Hip cap" on
/// a hip and "Hip and ridge cap" on the roof (call 452, W5).
fn same_words(a: &CostLine, b: &CostLine) -> bool {
    let words = |text: &str| -> std::collections::BTreeSet<String> {
        let text = text.to_lowercase();
        let singular = text.split(|c: char| !c.is_alphanumeric()).map(|t| t.trim_end_matches('s'));
        singular.filter(|t| !t.is_empty() && !t.contains(|c: char| c.is_ascii_digit()) && !["hip", "ridge", "valley", "eave", "rake", "and", "at", "the", "in", "of"].contains(t)).map(str::to_string).collect()
    };
    let (a, b) = (words(&a.description), words(&b.description));
    !a.is_empty() && !b.is_empty() && (a.is_subset(&b) || b.is_subset(&a))
}

/// What a line on a plane or an edge buys that a line of its roof buys as well, said by what is there. None where it is
/// not the same work: the same material; the same words over the same length or area; or, on a plane, two roofings
/// (shingles and copper).
fn bought_again(w: &World, roof: (Entity, &CostLine), on: (Entity, &CostLine), kind: Kind) -> Option<String> {
    let own = on.1.description.clone();
    if !could_be_the_same(roof.1, on.1) {
        return None;
    }
    if what_it_buys(w, roof.0, roof.1) == what_it_buys(w, on.0, on.1) || (same_measure(roof.1, on.1, kind) && same_words(roof.1, on.1)) {
        return Some(own);
    }
    let roofing = |l: &CostLine| crate::finish::roofing_in(&l.description).is_some();
    (kind.is_area() && same_measure(roof.1, on.1, kind) && roofing(roof.1) && roofing(on.1)).then(|| format!("{own} where the roof has {}", roof.1.description))
}

/// What a thing is in the price at: its allowance where that is what is carried, and otherwise its lines that are on, have
/// a figure and have a cost type. None where nothing of it is in the price.
fn in_the_price(w: &World, e: Entity, el: &PricedElement) -> Option<f64> {
    if el.allowance_stands() {
        return el.allowance.as_ref().and_then(|d| d.value);
    }
    let figures: Vec<f64> = w.get::<Cost>(e)?.lines.iter().filter_map(|l| line_in_the_price(w, e, l)).collect();
    (!figures.is_empty()).then(|| crate::lines::cents(figures.iter().sum()))
}

fn line_in_the_price(w: &World, e: Entity, line: &CostLine) -> Option<f64> {
    line.class.filter(|_| !line.off)?;
    w.get::<LineQuantities>(e)?.0.get(&line.description)?.extension.as_ref()?.value
}

/// Names as these sentences list them: all of three, and past that two and how many more.
fn named(names: &[String]) -> String {
    if names.len() <= 3 { listed(names) } else { format!("{}, {} and {} more", names[0], names[1], names.len() - 2) }
}

const BOTH: &str = "both are in the price; take one of the two off";

/// What is found on the roofs of a job, in the job's order.
#[derive(Default)]
pub(super) struct OnRoofs {
    /// A line of the roof and a line on a plane or an edge of it that buy the same.
    pub twice: Vec<RoofTwice>,
    /// The roof at an allowance over what is priced on it, or its lines over allowances on it, each in its sentence.
    pub allowances: Vec<String>,
    /// Lines worked from the same length or area under other words, one sentence a roof: the program cannot know whether
    /// a gutter and a drip edge are one thing or two, so it names them and leaves it to the estimator.
    pub same_measure: Vec<String>,
}

pub(super) fn on_the_roofs(job: &Job, elements: &[PricedElement]) -> OnRoofs {
    let w = &job.world;
    let of: std::collections::HashMap<&str, &PricedElement> = elements.iter().map(|el| (el.path.as_str(), el)).collect();
    let mut out = OnRoofs::default();
    for &e in &job.order {
        let (Some(node), Some(Kind::Roof)) = (w.get::<Node>(e), w.get::<Kind>(e)) else { continue };
        let Some(&roof) = of.get(node.path.as_str()) else { continue };
        let mut on: Vec<(Entity, &PricedElement)> = job
            .order
            .iter()
            .filter_map(|&c| w.get::<Node>(c).filter(|n| n.parent.as_deref() == Some(node.path.as_str())).and_then(|n| of.get(n.path.as_str())).map(|&el| (c, el)))
            .filter(|(_, el)| el.kind.is_area() || length_on_the_roof(el.kind).is_some())
            .collect();
        on.sort_by(|a, b| a.1.path.cmp(&b.1.path));
        // The sentence's two halves from what is on it: who, and what they come to together.
        let who = |list: &[(&PricedElement, f64)]| (named(&list.iter().map(|x| x.0.name.clone()).collect::<Vec<_>>()), money(crate::lines::cents(list.iter().map(|x| x.1).sum())), list.len() == 1);
        // The roof at its allowance: it stands for the whole roof, its planes and its edges.
        if roof.allowance_stands() {
            let priced: Vec<(&PricedElement, f64)> = on.iter().filter_map(|&(c, el)| in_the_price(w, c, el).map(|x| (el, x))).collect();
            if let (Some(whole), false) = (in_the_price(w, e, roof), priced.is_empty()) {
                let (names, sum, one) = who(&priced);
                out.allowances.push(format!("counted twice: {} is at an allowance ({}), and {names} {} priced on {} own as well ({sum}): {BOTH}", roof.name, money(whole), if one { "is" } else { "are" }, if one { "its" } else { "their" }));
            }
            continue;
        }
        let lines = |e: Entity| w.get::<Cost>(e).map(|c| c.lines.as_slice()).unwrap_or_default().iter().filter(|l| !l.off);
        // Its lines, over a plane or an edge at an allowance.
        let mut by: Vec<String> = Vec::new();
        let mut at_allowance: Vec<(&PricedElement, f64)> = Vec::new();
        for &(c, el) in on.iter().filter(|(_, el)| el.allowance_stands()) {
            let over: Vec<&CostLine> = lines(e).filter(|l| covers(l, el.kind) && line_in_the_price(w, e, l).is_some()).collect();
            let Some(x) = in_the_price(w, c, el).filter(|_| !over.is_empty()) else { continue };
            at_allowance.push((el, x));
            for l in over {
                if !by.contains(&l.description) {
                    by.push(l.description.clone());
                }
            }
        }
        if !at_allowance.is_empty() {
            let (names, sum, one) = who(&at_allowance);
            let are = if one { "is at an allowance of its own" } else { "are at allowances of their own" };
            out.allowances.push(format!("counted twice: {} has lines for the whole roof ({}), and {names} {are} ({sum}): {BOTH}", roof.name, named(&by)));
        }
        // Its lines, over the lines of a plane or an edge.
        let mut twice = RoofTwice { roof: roof.name.clone(), on: Vec::new(), buys: Vec::new() };
        let mut alike: Vec<String> = Vec::new();
        for &(c, el) in on.iter().filter(|(_, el)| !el.allowance_stands()) {
            let again: Vec<String> = lines(c).filter_map(|l| lines(e).find_map(|r| bought_again(w, (e, r), (c, l), el.kind))).collect();
            if !again.is_empty() {
                twice.on.push(el.name.clone());
                for line in again {
                    if !twice.buys.contains(&line) {
                        twice.buys.push(line);
                    }
                }
                continue;
            }
            for l in lines(c) {
                let whole: Vec<String> = lines(e).filter(|r| same_measure(r, l, el.kind)).map(|r| r.description.clone()).collect();
                if !whole.is_empty() {
                    alike.push(format!("priced from the same {}: {} on {}, and {} on {}; if they are the same work, take one of the two off", if el.kind.is_area() { "area" } else { "length" }, l.description, el.name, named(&whole), roof.name));
                }
            }
        }
        if !twice.on.is_empty() {
            out.twice.push(twice);
        }
        if let Some(first) = alike.first() {
            out.same_measure.push(if alike.len() > 1 { format!("{first} ({} more the same)", alike.len() - 1) } else { first.clone() });
        }
    }
    out
}

/// A floor and the rooms over it, each at an allowance: the same floor bought twice (call 462, B2). One sentence a floor.
pub(super) fn rooms_over_floors(job: &mut Job, elements: &[PricedElement]) -> Vec<String> {
    let at = |kind: Kind| -> Vec<(&PricedElement, f64)> { elements.iter().filter(|el| el.kind == kind && el.allowance_stands()).filter_map(|el| el.allowance.as_ref().and_then(|d| d.value).map(|x| (el, x))).collect() };
    let (floors, rooms) = (at(Kind::Floor), at(Kind::Room));
    if floors.is_empty() || rooms.is_empty() {
        return Vec::new();
    }
    let outlines = crate::building::room_outlines(job);
    let w = &job.world;
    let nodes: std::collections::HashMap<&str, (Entity, Option<&str>)> = job.order.iter().filter_map(|&e| w.get::<Node>(e).map(|n| (n.path.as_str(), (e, n.parent.as_deref())))).collect();
    let level = |path: &str| nodes.get(path).and_then(|n| n.1);
    let mut out = Vec::new();
    for (floor, x) in floors {
        let Some(ring) = nodes.get(floor.path.as_str()).and_then(|n| w.get::<crate::Floor>(n.0)).and_then(|f| f.boundary_ft()) else { continue };
        let over: Vec<&(&PricedElement, f64)> = rooms.iter().filter(|(room, _)| level(&room.path) == level(&floor.path) && outlines.get(&room.path).is_some_and(|its| crate::building::rings_overlap(&ring, its))).collect();
        if over.is_empty() {
            continue;
        }
        let theirs = if let [one] = over[..] { format!("{}'s", one.0.name) } else { format!("the allowances of {}", named(&over.iter().map(|r| r.0.name.clone()).collect::<Vec<_>>())) };
        out.push(format!("counted twice: {}'s allowance ({}) and {theirs} ({}) are over the same floor: {BOTH}", floor.name, money(x), money(crate::lines::cents(over.iter().map(|r| r.1).sum()))));
    }
    out
}

/// A roof priced whole and plane by plane, in one sentence: "Main roof is priced whole,
/// and plane 1 and plane 2 are priced on their own as well: what both carry (Roof sheathing,
/// Copper where the roof has Shingles) is in the price twice; take one of the two off". An edge
/// of it that buys what the roof buys is said the same way. None when no roof is.
pub fn twice_said(twice: &[RoofTwice]) -> Option<String> {
    let RoofTwice { roof, on, buys } = twice.first()?;
    let more = if twice.len() > 1 { format!(" ({} more roofs the same)", twice.len() - 1) } else { String::new() };
    let (are, own) = if on.len() == 1 { ("is", "its") } else { ("are", "their") };
    Some(format!("counted twice: {roof} is priced whole, and {} {are} priced on {own} own as well: what both carry ({}) is in the price twice; take one of the two off{more}", named(on), buys.join(", ")))
}

impl Pricing {
    /// Everything that is in the price twice, or may be, each in the one sentence every view says it with.
    pub fn counted_twice_said(&self) -> Vec<String> {
        twice_said(&self.twice).into_iter().chain(self.twice_allowances.iter().cloned()).chain(board_twice_said(&self.board_twice)).chain(self.same_measure.iter().cloned()).collect()
    }
}
