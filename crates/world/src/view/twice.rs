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

/// Dollars, and how sure they are.
type Sum = (f64, Status);

/// What some of them come to, as sure as the least sure. None where they come to nothing: nothing is not there twice (call
/// 480 point 11).
fn summed(figures: impl Iterator<Item = Sum>) -> Option<Sum> {
    let all: Vec<Sum> = figures.collect();
    let sum = crate::lines::cents(all.iter().map(|x| x.0).sum());
    all.iter().map(|x| x.1).max().filter(|_| sum > 0.0).map(|status| (sum, status))
}

fn said(x: Sum) -> String {
    marked(x.0, x.1)
}

/// What a thing is in the price at: its allowance where that is what is carried, and otherwise its lines that are on, have
/// a figure and have a cost type. None where nothing of it is in the price.
fn in_the_price(w: &World, by_bid: &Covered, e: Entity, el: &PricedElement) -> Option<Sum> {
    if el.allowance_stands() {
        return summed(el.allowance.iter().filter(|_| el.allowance_in_the_price()).filter_map(|d| d.value.map(|x| (x, d.status))));
    }
    summed(w.get::<Cost>(e)?.lines.iter().filter_map(|l| line_in_the_price(w, by_bid, e, l)))
}

/// What a line is in the price at. None where it is not, or is there at nothing.
fn line_in_the_price(w: &World, by_bid: &Covered, e: Entity, line: &CostLine) -> Option<Sum> {
    line.class.filter(|_| !line.off && !w.get::<Node>(e).is_some_and(|n| by_bid.holds(&n.path, &line.description)))?;
    let d = w.get::<LineQuantities>(e)?.0.get(&line.description)?.extension.as_ref()?;
    d.value.filter(|x| *x > 0.0).map(|x| (x, d.status))
}

/// Names as these sentences list them: all of three, and past that two and how many more.
fn named(names: &[String]) -> String {
    if names.len() <= 3 { listed(names) } else { format!("{}, {} and {} more", names[0], names[1], names.len() - 2) }
}

const BOTH: &str = "both are in the price; take one of the two off";
/// Where only the estimator knows whether the two are one work: framing under a finish is two (call 480 point 1).
const IF_THE_SAME: &str = "both are in the price; if they are the same work, take one of the two off";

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
    let (w, by_bid) = (&job.world, &awarded::covered(job));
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
        let who = |list: &[(&PricedElement, Sum)]| (named(&list.iter().map(|x| x.0.name.clone()).collect::<Vec<_>>()), summed(list.iter().map(|x| x.1)).map(said).unwrap_or_default(), list.len() == 1);
        // The roof at its allowance: it stands for the whole roof, its planes and its edges.
        if roof.allowance_stands() {
            let priced: Vec<(&PricedElement, Sum)> = on.iter().filter_map(|&(c, el)| in_the_price(w, by_bid, c, el).map(|x| (el, x))).collect();
            if let (Some(whole), false) = (in_the_price(w, by_bid, e, roof), priced.is_empty()) {
                let (names, sum, one) = who(&priced);
                out.allowances.push(format!("counted twice: {} is at an allowance ({}), and {names} {} priced on {} own as well ({sum}): {BOTH}", roof.name, said(whole), if one { "is" } else { "are" }, if one { "its" } else { "their" }));
            }
            continue;
        }
        let lines = |e: Entity| w.get::<Cost>(e).map(|c| c.lines.as_slice()).unwrap_or_default().iter().filter(move |l| !l.off && !w.get::<Node>(e).is_some_and(|n| by_bid.holds(&n.path, &l.description)));
        // Its lines, over a plane or an edge at an allowance.
        let mut by: Vec<String> = Vec::new();
        let mut at_allowance: Vec<(&PricedElement, Sum)> = Vec::new();
        for &(c, el) in on.iter().filter(|(_, el)| el.allowance_stands()) {
            let over: Vec<&CostLine> = lines(e).filter(|l| covers(l, el.kind) && line_in_the_price(w, by_bid, e, l).is_some()).collect();
            let Some(x) = in_the_price(w, by_bid, c, el).filter(|_| !over.is_empty()) else { continue };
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
        // Any other line of it, whatever it is measured by, beside a plane at an allowance (call 480 point 5: a roofer's
        // line by the square, typed as a number).
        let others: Vec<(&CostLine, Sum)> = lines(e).filter(|l| !covers(l, Kind::RoofPlane)).filter_map(|l| line_in_the_price(w, by_bid, e, l).map(|x| (l, x))).collect();
        let planes: Vec<(&PricedElement, Sum)> = on.iter().filter(|(_, el)| el.kind.is_area() && el.allowance_stands()).filter_map(|&(c, el)| in_the_price(w, by_bid, c, el).map(|x| (el, x))).collect();
        if let (Some(theirs), false) = (summed(others.iter().map(|x| x.1)), planes.is_empty()) {
            let (names, sum, one) = who(&planes);
            let at = if one { format!("{names}'s allowance") } else { format!("the allowances of {names}") };
            out.allowances.push(format!("may be counted twice: {}'s {} ({}) and {at} ({sum}) are on the same roof: {IF_THE_SAME}", roof.name, named(&others.iter().map(|x| x.0.description.clone()).collect::<Vec<_>>()), said(theirs)));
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

/// Whether a line on a floor and a line on a room over it are both of the ground they share, so that one of them could be
/// the other: neither is worked from something of the room that is no floor of it (its walls).
fn of_the_floor(on_floor: &CostLine, on_room: &CostLine) -> bool {
    could_be_the_same(on_floor, on_room) && !names_any(on_room, &["wall_area", "wall_run", "base_run", "receptacles"])
}

/// Whether a line is a floor's finish: its words name one, and its division, where it has one, is Finishes.
fn is_a_floor_finish(l: &CostLine) -> bool {
    l.division.is_none_or(|d| d == Division::Finishes) && crate::finish::bought::is_flooring(&l.description, names_any(l, &["plan_area", "floor_area"]))
}

/// A room's allowance beside a floor's finish on the room itself at a quantity of its own (a typed area): that line is not under the
/// allowance (call 539), both are in the price, and only the estimator knows whether they are one floor.
pub(super) fn floors_typed_on_rooms(job: &Job, elements: &[PricedElement]) -> Vec<String> {
    // A line an awarded bid carries is not in the price beside the allowance (call 538).
    let (w, by_bid) = (&job.world, &awarded::covered(job));
    let at: std::collections::HashMap<&str, Entity> = job.order.iter().filter_map(|&e| w.get::<Node>(e).map(|n| (n.path.as_str(), e))).collect();
    let of_room = |room: &PricedElement| -> Option<String> {
        let e = *at.get(room.path.as_str())?;
        let its = summed(room.allowance.iter().filter_map(|d| d.value.map(|x| (x, d.status))))?;
        let typed: Vec<(&CostLine, Sum)> = w.get::<Cost>(e)?.lines.iter().filter(|l| !crate::lines::under_allowance(Kind::Room, l) && is_a_floor_finish(l)).filter_map(|l| line_in_the_price(w, by_bid, e, l).map(|x| (l, x))).collect();
        let sum = summed(typed.iter().map(|t| t.1))?;
        Some(format!("may be counted twice: {}'s allowance ({}) and {} ({}), at a quantity of its own on the same room: {IF_THE_SAME}", room.name, said(its), named(&typed.iter().map(|t| t.0.description.clone()).collect::<Vec<_>>()), said(sum)))
    };
    elements.iter().filter(|el| el.kind == Kind::Room && el.allowance_in_the_price()).filter_map(of_room).collect()
}

/// What is found of a floor and the rooms over it, each in its sentence.
#[derive(Default)]
pub(super) struct OnFloors {
    pub twice: Vec<String>,
    /// Lines worked from the same area under other words, as `OnRoofs::same_measure`.
    pub same_measure: Vec<String>,
}

/// A floor and the rooms over it, both in the price (calls 462, B2, and 480 point 1): the same work on both by their
/// lines; an allowance on either beside whatever the other is priced at. Nothing is taken off: framing under a finish is
/// two things, and only the estimator knows.
pub(super) fn rooms_over_floors(job: &mut Job, elements: &[PricedElement]) -> OnFloors {
    let mut out = OnFloors::default();
    let of = |kind: Kind| -> Vec<&PricedElement> { elements.iter().filter(|el| el.kind == kind).collect() };
    let (floors, rooms) = (of(Kind::Floor), of(Kind::Room));
    if floors.is_empty() || rooms.is_empty() {
        return out;
    }
    let outlines = crate::building::room_outlines(job);
    let (w, by_bid) = (&job.world, &awarded::covered(job));
    let nodes: std::collections::HashMap<&str, (Entity, Option<&str>)> = job.order.iter().filter_map(|&e| w.get::<Node>(e).map(|n| (n.path.as_str(), (e, n.parent.as_deref())))).collect();
    let at = |el: &PricedElement| nodes.get(el.path.as_str()).copied();
    let lines = |e: Entity| w.get::<Cost>(e).map(|c| c.lines.as_slice()).unwrap_or_default().iter().filter_map(move |l| line_in_the_price(w, by_bid, e, l).map(|x| (l, x)));
    for floor in floors {
        let Some((fe, level)) = at(floor) else { continue };
        let (Some(ring), Some(x)) = (w.get::<crate::Floor>(fe).and_then(|f| f.boundary_ft()), in_the_price(w, by_bid, fe, floor)) else { continue };
        let over: Vec<(&PricedElement, Entity, Sum)> = rooms
            .iter()
            .filter_map(|&room| at(room).filter(|r| r.1 == level).and_then(|r| in_the_price(w, by_bid, r.0, room).map(|x| (room, r.0, x))))
            .filter(|(room, _, _)| outlines.get(&room.path).is_some_and(|its| crate::building::rings_overlap(&ring, its)))
            .collect();
        let (at_theirs, by_lines): (Vec<_>, Vec<_>) = over.into_iter().partition(|r| r.0.allowance_stands());
        let whose = |list: &[(&PricedElement, Entity, Sum)], what: &str, one: &str| match list {
            [only] => format!("{}'s{one}", only.0.name),
            many => format!("the {what} of {}", named(&many.iter().map(|r| r.0.name.clone()).collect::<Vec<_>>())),
        };
        let sum = |list: &[(&PricedElement, Entity, Sum)]| summed(list.iter().map(|r| r.2)).map(said).unwrap_or_default();
        if !at_theirs.is_empty() && floor.allowance_stands() {
            out.twice.push(format!("may be counted twice: {}'s allowance ({}) and {} ({}) are over the same floor: {IF_THE_SAME}", floor.name, said(x), whose(&at_theirs, "allowances", ""), sum(&at_theirs)));
        } else if !at_theirs.is_empty() {
            // A room's allowance is for its finish: only a finish on the floor under it is the same work, and a slab, its base or
            // its framing is not (call 533, contract 533A point 4).
            let finish: Vec<(&CostLine, Sum)> = lines(fe).filter(|(l, _)| is_a_floor_finish(l)).collect();
            let of_the_finish = |r: &(&PricedElement, Entity, Sum)| {
                let mut its = w.get::<Cost>(r.1).into_iter().flat_map(|c| &c.lines).filter(|l| !l.off && crate::lines::under_allowance(Kind::Room, l)).peekable();
                its.peek().is_none() || its.any(is_a_floor_finish)
            };
            let theirs: Vec<(&PricedElement, Entity, Sum)> = at_theirs.iter().filter(|r| of_the_finish(r)).copied().collect();
            if let (Some(on_floor), false) = (summed(finish.iter().map(|f| f.1)), theirs.is_empty()) {
                let what = named(&finish.iter().map(|f| f.0.description.clone()).collect::<Vec<_>>());
                out.twice.push(format!("may be counted twice: {what} on {} ({}) and {} ({}) are over the same floor: both are in the price", floor.name, said(on_floor), whose(&theirs, "allowances", " allowance"), sum(&theirs)));
            }
        }
        if by_lines.is_empty() {
            continue;
        }
        if floor.allowance_stands() {
            out.twice.push(format!("may be counted twice: {}'s allowance ({}) and {} ({}) are over the same floor: {IF_THE_SAME}", floor.name, said(x), whose(&by_lines, "lines", " lines"), sum(&by_lines)));
            continue;
        }
        // Both by their lines: the same material or words, and then the same area under other words.
        let mut same: (Vec<(&CostLine, Sum)>, Vec<(&PricedElement, &CostLine, Sum)>) = Default::default();
        let mut alike: Vec<String> = Vec::new();
        for (room, re, _) in &by_lines {
            for (l, lx) in lines(*re) {
                for (f, fx) in lines(fe).filter(|(f, _)| of_the_floor(f, l)) {
                    if what_it_buys(w, fe, f) == what_it_buys(w, *re, l) || same_words(f, l) {
                        if !same.0.iter().any(|x| std::ptr::eq(x.0, f)) {
                            same.0.push((f, fx));
                        }
                        if !same.1.iter().any(|x| std::ptr::eq(x.1, l)) {
                            same.1.push((*room, l, lx));
                        }
                    } else if f.division.is_some() && f.division == l.division && f.class == l.class && names_any(f, &["plan_area"]) && names_any(l, &["floor_area", "gross_area"]) {
                        alike.push(format!("priced from the same area: {} on {} ({}), and {} on {} ({}); if they are the same work, take one of the two off", l.description, room.name, said(lx), f.description, floor.name, said(fx)));
                    }
                }
            }
        }
        if let (Some(on_floor), Some(on_rooms)) = (summed(same.0.iter().map(|x| x.1)), summed(same.1.iter().map(|x| x.2))) {
            let each = |names: Vec<String>| {
                let mut once: Vec<String> = Vec::new();
                for n in names {
                    if !once.contains(&n) {
                        once.push(n);
                    }
                }
                named(&once)
            };
            let (what, where_) = (each(same.1.iter().map(|x| x.1.description.clone()).collect()), each(same.1.iter().map(|x| x.0.name.clone()).collect()));
            out.twice.push(format!("counted twice: {} on {} ({}) and {what} on {where_} ({}) are over the same floor: {BOTH}", each(same.0.iter().map(|x| x.0.description.clone()).collect()), floor.name, said(on_floor), said(on_rooms)));
        }
        if let Some(first) = alike.first() {
            out.same_measure.push(if alike.len() > 1 { format!("{first} ({} more the same)", alike.len() - 1) } else { first.clone() });
        }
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

    /// How many of them, for beside the price: "1 counted twice", "2 may be counted twice". Nothing where there is none.
    pub fn twice_counts_said(&self) -> Vec<String> {
        let sure = self.twice.len() + self.twice_allowances.len() + self.board_twice.len();
        [(sure, "counted twice"), (self.same_measure.len(), "may be counted twice")].into_iter().filter(|(n, _)| *n > 0).map(|(n, what)| format!("{n} {what}")).collect()
    }

    /// The same, for the builder when a page goes out with the price on it: the page does not say it (call 480 point 6).
    pub fn twice_in_the_price_said(&self) -> Vec<String> {
        self.counted_twice_said().into_iter().map(|said| match said.strip_prefix("counted twice: ") {
            Some(what) => format!("the price counts something twice: {what}"),
            None => format!("the price may count something twice: {}", said.strip_prefix("may be counted twice: ").unwrap_or(&said)),
        }).collect()
    }
}

/// Of what is counted twice now, each that was not before: told apart by what it names and not by its dollars, which any
/// step may move. What the reply of the step that made it says (call 480 point 6).
pub fn newly_twice(before: &[String], now: &[String]) -> Vec<String> {
    let bare = |said: &String| {
        let (mut out, mut inside) = (String::new(), false);
        for c in said.chars() {
            inside = (inside || c == '(') && c != ')';
            if !inside {
                out.push(c);
            }
        }
        out
    };
    let had: Vec<String> = before.iter().map(bare).collect();
    now.iter().filter(|said| !had.contains(&bare(said))).cloned().collect()
}
