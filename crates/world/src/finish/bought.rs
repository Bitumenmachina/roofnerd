//! What a homeowner is buying, named: the roofing, the outside walls, the windows, the doors, the floors room by room with each
//! room's size (contract 499O point 2), and by its own name each thing of the parts of the work that are things: shelving,
//! appliances, cabinets, a sauna, an elevator, the fixtures (contract 533E point 6). Each is what the job's own lines, materials and assemblies name
//! (`dress`, and the flooring read here); where they name none it says "not chosen yet", or "by allowance" where an
//! allowance stands for it. What is existing or to come down is not bought and is not here.

use super::{about, any, dress, named, not_in_the_work, parts, texts, toned, Outside, WallDress};
use super::{DOOR_KIND, LEAVES, NOT_DOOR, NOT_WINDOW, SASHES, WINDOW_KIND};
use crate::components::{Allowance, Carry, Class, Kind, Measure, Node};
use crate::value::Status;
use crate::{view, Job};
use std::collections::HashMap;

/// One thing bought: "Roofing", "standing seam"; and how sure what it is on is.
#[derive(Clone, Debug, PartialEq)]
pub struct Bought {
    pub what: String,
    pub said: String,
    pub status: Status,
}

const NOT_CHOSEN: &str = "not chosen yet";
const BY_ALLOWANCE: &str = "by allowance";

/// What names a floor's finish wherever it stands.
const FLOORINGS: &[((), &[&str])] = &[((), &["flooring", "hardwood", "hardwoods", "wood floor", "tile floor", "floor tile", "plank floor", "carpet", "carpeting", "vinyl plank", "lvp", "lvt", "sheet vinyl", "laminate", "linoleum", "parquet", "terrazzo", "polished concrete", "stained concrete", "sealed concrete", "epoxy floor"])];
/// What names one on a room's line priced by the room's floor area.
const BY_THE_FLOOR: &[((), &[&str])] = &[((), &["tile", "tiles", "stone", "slate", "marble", "travertine", "oak", "maple", "walnut", "bamboo", "cork", "vinyl", "epoxy", "brick"])];
const NOT_FLOORING: &[&str] = &[
    "underlayment", "underlay", "subfloor", "subflooring", "sheathing", "framing", "joist", "joists", "pad", "padding", "remove", "removal", "demo", "demolition", "tear", "haul", "lay", "laying", "prep", "leveling", "leveler",
    "protection", "base", "baseboard", "shoe", "molding", "moulding", "trim", "transition", "transitions", "threshold", "thresholds", "insulation", "heat", "heating", "drain", "drains", "register", "registers", "wall", "walls",
    "wainscot", "backsplash", "ceiling", "ceilings", "countertop", "countertops", "counter", "cabinet", "cabinets", "shower", "tub", "grout", "thinset", "mortar", "adhesive", "glue", "nails", "staples", "membrane", "backer", "sanding",
    "refinish", "refinishing", "cleaning", "repair", "patch", "allowance",
];

/// One thing on the house: what names its finish (none where nothing does), and how sure it is.
type Named = (Option<String>, Status);

/// Everything that is bought, in the order a homeowner reads it. `est` is the job's own estimate.
pub fn bought(job: &mut Job, est: &view::Estimate) -> Vec<Bought> {
    let d = dress(job);
    let elements = view::elements(job);
    let sure = crate::sure::things_sure(job, &elements);
    let outlines = crate::building::room_outlines(job);
    let nodes: HashMap<String, (bevy_ecs::entity::Entity, Kind, Node)> = job.order.iter().filter_map(|&e| Some((e, *job.world.get::<Kind>(e)?, job.world.get::<Node>(e)?.clone()))).map(|(e, k, n)| (n.path.clone(), (e, k, n))).collect();
    let new: Vec<&view::ElementRows> = elements.iter().filter(|x| nodes.get(&x.path).is_some_and(|n| view::not_new(job, n.0).is_none())).collect();
    let parent = |path: &str| nodes.get(path).and_then(|n| n.2.parent.clone()).and_then(|p| nodes.get(&p));
    let at_allowance = |e: bevy_ecs::entity::Entity| job.world.get::<Allowance>(e).is_some_and(|a| a.carry == Carry::Allowance);
    let bare = |on: bool| if on { Some(BY_ALLOWANCE.to_string()) } else { None };
    // How sure what is said of a thing is: no surer than the thing, nor than the quantity of the line that names it.
    let of = |path: &str, by: &[&str]| -> Status {
        let thing = sure.get(path).copied().unwrap_or(Status::Known);
        est.lines.iter().filter(|l| l.path == path && !l.off && by.iter().any(|b| *b == l.description)).map(|l| l.sure_of(&l.quantity)).fold(thing, Ord::max)
    };
    let mut out = Vec::new();

    // The roof.
    let mut roofs: Vec<Named> = Vec::new();
    for x in new.iter().filter(|x| x.kind.is_area()) {
        let its_roof = parent(&x.path).filter(|p| p.1 == Kind::Roof).map(|p| p.0);
        let said = d.roofs.get(&x.path).filter(|r| !not_in_the_work(&r.by));
        let what = said.map(|r| with_others(format!("{}{}", r.what.said(), toned(&r.tone)), &r.also));
        let allowed = nodes.get(&x.path).is_some_and(|n| at_allowance(n.0)) || its_roof.is_some_and(at_allowance);
        roofs.push((what.or_else(|| bare(allowed)), of(&x.path, &said.map(|r| line_in(&r.by)).into_iter().collect::<Vec<_>>())));
    }
    out.extend(in_one("Roofing", &roofs));

    // The outside walls. A partition is no one's siding; a wall whose outside face is not known, or that stands outside
    // the house, is here only where a cladding is named on it; one of concrete alone is a foundation.
    let mut walls: Vec<Named> = Vec::new();
    for x in new.iter().filter(|x| x.kind == Kind::Wall) {
        let Some(w) = d.walls.get(&x.path) else { continue };
        let clad = clad_in(w);
        let of_the_house = matches!(w.outside, Outside::Left | Outside::Right | Outside::Mixed);
        if w.outside == Outside::Neither || (clad.is_none() && (!of_the_house || w.concrete)) {
            continue;
        }
        let by: Vec<&str> = [w.cladding.as_ref().map(|c| line_in(&c.by)), w.wainscot.as_ref().map(|c| line_in(&c.0.by))].into_iter().flatten().collect();
        walls.push((clad.or_else(|| bare(nodes.get(&x.path).is_some_and(|n| at_allowance(n.0)))), of(&x.path, &by)));
    }
    out.extend(in_one("Outside walls", &walls));

    // The windows, and the doors: those in the outside walls, those inside, and those in a wall whose outside is not known.
    let (mut windows, mut doors, mut inside, mut others): (Vec<Named>, Vec<Named>, Vec<Named>, Vec<Named>) = Default::default();
    for x in &new {
        let its: fn(&str) -> bool = match x.kind {
            Kind::Window => |t| about(t, SASHES, WINDOW_KIND, NOT_WINDOW),
            Kind::Door => |t| about(t, LEAVES, DOOR_KIND, NOT_DOOR),
            _ => continue,
        };
        let its_wall = parent(&x.path).and_then(|w| d.walls.get(&w.2.path)).map(|w| w.outside);
        let Some(&(e, _, _)) = nodes.get(&x.path) else { continue };
        // Its lines for the thing itself, and what it is made of: setting it is labor, and says nothing of what was chosen.
        let labor = |t: &str| est.lines.iter().any(|l| l.path == x.path && !l.off && l.description == t && !matches!(l.class, None | Some(Class::Material | Class::Subcontract)));
        let lines: Vec<String> = texts(job, e).into_iter().map(|t| t.0).filter(|t| its(t) && !not_in_the_work(t) && !labor(t)).collect();
        let o = d.openings.get(&x.path).filter(|_| !lines.is_empty());
        let built = o.and_then(|o| o.sash.as_ref().map(|s| s.what.said()).or_else(|| o.leaf.as_ref().map(|l| l.what.said().trim_start_matches("an ").trim_start_matches("a ").trim_end_matches(" door"))));
        // Where no line says how it is built, it is named in the line's own words.
        let what = built.map(|b| format!("{b}{}{}", o.and_then(|o| o.divided).map(|l| format!(", {}", l.said())).unwrap_or_default(), toned(&o.and_then(|o| o.tone)))).or_else(|| lines.iter().find(|t| says_more_than_its_name(t)).cloned());
        let one = (what.or_else(|| bare(at_allowance(e))), of(&x.path, &lines.iter().map(String::as_str).collect::<Vec<_>>()));
        match (x.kind, its_wall) {
            (Kind::Window, _) => &mut windows,
            (_, Some(Outside::Neither)) => &mut inside,
            (_, None | Some(Outside::NotKnown)) => &mut others,
            _ => &mut doors,
        }
        .push(one);
    }
    out.extend(counted("window", &windows));
    out.extend(counted("exterior door", &doors));
    out.extend(counted("interior door", &inside));
    out.extend(counted("door", &others));

    // The floors, room by room: the room's own line, or that of the floor it lies on.
    let floors: Vec<(Option<String>, Vec<[f64; 2]>, Vec<(String, Status)>)> = new
        .iter()
        .filter(|x| x.kind == Kind::Floor)
        .filter_map(|x| {
            let n = nodes.get(&x.path)?;
            Some((n.2.parent.clone(), job.world.get::<crate::Floor>(n.0)?.boundary_ft()?, floored_in(est, &x.path)))
        })
        .collect();
    let rooms: Vec<&&view::ElementRows> = new.iter().filter(|x| x.kind == Kind::Room).collect();
    let mut by_finish: Vec<Bought> = Vec::new();
    for x in &rooms {
        let Some((e, _, node)) = nodes.get(&x.path) else { continue };
        let mut its = floored_in(est, &x.path);
        if its.is_empty() {
            let under = floors.iter().filter(|f| f.0 == node.parent && outlines.get(&x.path).is_some_and(|ring| crate::building::rings_overlap(&f.1, ring)));
            for named in under.flat_map(|f| &f.2) {
                if !its.iter().any(|i| i.0 == named.0) {
                    its.push(named.clone());
                }
            }
        }
        let thing = sure.get(&x.path).copied().unwrap_or(Status::Known);
        if its.is_empty() {
            its.push((format!("Floor {}", if at_allowance(*e) { BY_ALLOWANCE } else { NOT_CHOSEN }), thing));
        }
        let area = job.world.get::<Measure>(*e).and_then(|m| m.0.get("floor_area")).and_then(|a| a.value);
        // Two rooms of one name are told apart by their levels.
        let level = rooms.iter().any(|o| o.path != x.path && o.name.eq_ignore_ascii_case(&x.name)).then(|| parent(&x.path).map(|p| format!(" ({})", p.2.name))).flatten().unwrap_or_default();
        let said = format!("{}{level} {}", x.name, area.map_or_else(|| "no size yet".to_string(), |a| format!("{} SF", view::figure(a, 0))));
        for (what, status) in its {
            let status = status.max(thing);
            match by_finish.iter_mut().find(|b| b.what.eq_ignore_ascii_case(&what)) {
                Some(b) => {
                    b.said = format!("{}, {said}", b.said);
                    b.status = b.status.max(status);
                }
                None => by_finish.push(Bought { what, said: said.clone(), status }),
            }
        }
    }
    out.extend(by_finish);
    let places: Vec<Vec<String>> = elements.iter().filter(|x| matches!(x.kind, Kind::Room | Kind::Storey)).map(|x| super::words(&x.name)).collect();
    out.extend(in_the_parts(est, &places));
    out
}

/// The parts of the work that are things to a homeowner, each with its things by their own names. What is set down goes by the name
/// it has on the job, once with how many ("water closet (2)"); what is on a room or on the job, by its line's. What runs in the walls
/// is in the part's price and is not a thing bought. `places` are the words of each room's and level's name.
fn in_the_parts(est: &view::Estimate, places: &[Vec<String>]) -> Vec<Bought> {
    use crate::components::Division as D;
    // What stands in the house in one row, so that the page stays on its one sheet; what a trade sets, in a row of its own.
    const THINGS: [(&str, &[D]); 3] = [
        ("Appliances and built-ins", &[D::Specialties, D::Equipment, D::Furnishings, D::SpecialConstruction, D::ConveyingSystems]),
        ("Plumbing, heating and cooling", &[D::Mechanical]),
        ("Electrical", &[D::Electrical]),
    ];
    // In a copy that holds the price of a line back, it is paid for all the same.
    let paid = |l: &view::SheetLine| l.amount.value.map_or_else(|| l.unit_cost.as_ref().is_some_and(|c| c.source == crate::copyback::KEPT), |x| x > 0.0);
    let mut out = Vec::new();
    for (what, parts) in THINGS {
        // Each name, whether it is a thing set down, and which things go by it.
        let mut named: Vec<(String, bool, Vec<&str>)> = Vec::new();
        let mut status = Status::Known;
        for l in est.lines.iter().filter(|l| l.division.is_some_and(|d| parts.contains(&d)) && (l.counts() || l.under_bid) && matches!(l.class, Some(Class::Material | Class::Subcontract)) && paid(l)) {
            let set_down = matches!(l.kind, Kind::Fixture | Kind::Equipment | Kind::Furnishing);
            let name = if set_down {
                its_name(&l.element, places)
            } else if matches!(l.kind, Kind::Job | Kind::Room | Kind::Window) && !not_in_the_work(&l.description) {
                l.made_of.clone().unwrap_or_else(|| l.description.clone())
            } else {
                continue;
            };
            // A grille where the air comes out is part of the ducts.
            if set_down && any(&super::words(&name), &["register", "grille", "diffuser"]) {
                continue;
            }
            status = status.max(l.sure_of(&l.quantity));
            match named.iter_mut().find(|n| n.0.eq_ignore_ascii_case(&name)) {
                Some(n) if !n.2.contains(&l.path.as_str()) => n.2.push(&l.path),
                Some(_) => {}
                None => named.push((name, set_down, vec![&l.path])),
            }
        }
        if !named.is_empty() {
            let said = named.into_iter().map(|(n, set_down, at)| if set_down && at.len() > 1 { format!("{n} ({})", at.len()) } else { n }).collect::<Vec<_>>().join("; ");
            out.push(Bought { what: what.into(), said, status });
        }
    }
    out
}

/// What a thing is called without its number or its room: "water closet 2" is a water closet, "light, hall" a light.
fn its_name(name: &str, places: &[Vec<String>]) -> String {
    let name = match name.rsplit_once(' ') {
        Some((first, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => first,
        _ => name,
    };
    match name.rsplit_once(", ") {
        Some((what, at)) if super::words(at).first().is_some_and(|w| places.iter().any(|p| p.contains(w))) => what.to_string(),
        _ => name.to_string(),
    }
}

/// Whether a window's or a door's line says anything of it but that it is one: "Window unit" and "Entry door, prehung" do not
/// say what was chosen.
fn says_more_than_its_name(line: &str) -> bool {
    const ITS_NAME: &[&str] = &["window", "windows", "unit", "units", "door", "doors", "entry", "front", "back", "side", "exterior", "interior", "inside", "outside", "prehung", "new", "set", "hang", "fit", "the", "a", "and", "install", "installed", "installation", "furnish", "supply", "of", "for", "frame", "with"];
    super::words(line).iter().any(|w| !ITS_NAME.contains(&w.as_str()) && w.parse::<f64>().is_err())
}

/// The line a finish was read from, out of how `dress` says it (`the line "Lap siding"`).
fn line_in(by: &str) -> &str {
    by.split_once("line \"").map_or(by, |(_, l)| l.trim_end_matches('"'))
}

fn with_others(first: String, also: &[(String, String)]) -> String {
    let mut all = vec![first];
    for (what, by) in also {
        if !all.contains(what) && !not_in_the_work(by) {
            all.push(what.clone());
        }
    }
    all.join("; ")
}

/// What a wall is clad in, its wainscot after it: "lap siding, cedar; stone veneer wainscot".
fn clad_in(w: &WallDress) -> Option<String> {
    let clad = w.cladding.as_ref().filter(|c| !not_in_the_work(&c.by)).map(|c| with_others(format!("{}{}", c.what.said(), toned(&c.tone)), &c.also));
    let low = w.wainscot.as_ref().map(|c| &c.0).filter(|c| !not_in_the_work(&c.by)).map(|c| format!("{} wainscot{}", c.what.said(), toned(&c.tone)));
    let all: Vec<String> = [clad, low].into_iter().flatten().collect();
    (!all.is_empty()).then(|| all.join("; "))
}

/// Whether a line's words name a floor's finish. `by_the_floor`: it is priced by a floor's area, so that "oak" there is a floor.
pub(crate) fn is_flooring(description: &str, by_the_floor: bool) -> bool {
    let is = named(description, FLOORINGS, NOT_FLOORING).or_else(|| named(description, BY_THE_FLOOR, NOT_FLOORING).filter(|_| by_the_floor)).is_some();
    is && !parts(description, NOT_FLOORING).iter().any(|p| any(p, NOT_FLOORING))
}

/// What the lines of a room or a floor name as its finish: what the line is made of where that is a flooring, whatever it was first
/// called (contract 533E point 3), and else the line's own words. Labor is not a finish.
fn floored_in(est: &view::Estimate, path: &str) -> Vec<(String, Status)> {
    let mut out: Vec<(String, Status)> = Vec::new();
    for l in est.lines.iter().filter(|l| l.path == path && !l.off && matches!(l.class, None | Some(Class::Material | Class::Subcontract)) && !not_in_the_work(&l.description)) {
        let by_the_floor = l.kind == Kind::Room && l.quantity.formula.contains("floor_area");
        if !is_flooring(&l.description, by_the_floor) {
            continue;
        }
        let what = l.made_of.as_ref().filter(|m| is_flooring(m, by_the_floor)).unwrap_or(&l.description);
        if !out.iter().any(|o| o.0 == *what) {
            out.push((what.clone(), l.sure_of(&l.quantity)));
        }
    }
    out
}

/// Several things that are one to a homeowner, the roof or the outside walls: each finish once, and that part of it has
/// none where some do. None where there is no such thing.
fn in_one(what: &str, each: &[Named]) -> Option<Bought> {
    let status = each.iter().map(|x| x.1).max()?;
    let mut said: Vec<String> = Vec::new();
    for finish in each.iter().filter_map(|x| x.0.as_ref()).flat_map(|f| f.split("; ")) {
        if !said.iter().any(|s| s == finish) {
            said.push(finish.to_string());
        }
    }
    if said.is_empty() {
        said.push(NOT_CHOSEN.into());
    } else if each.iter().any(|x| x.0.is_none()) {
        said.push(format!("part {NOT_CHOSEN}"));
    }
    Some(Bought { what: what.into(), said: said.join("; "), status })
}

/// Things that are counted: "3 windows", "2 casement, white; 1 not chosen yet"; all of one kind, that kind alone.
fn counted(one: &str, each: &[Named]) -> Option<Bought> {
    let status = each.iter().map(|x| x.1).max()?;
    let mut kinds: Vec<(&str, usize)> = Vec::new();
    // What is not chosen comes last.
    for of in each.iter().filter_map(|x| x.0.as_deref()).chain(each.iter().filter(|x| x.0.is_none()).map(|_| NOT_CHOSEN)) {
        match kinds.iter_mut().find(|k| k.0 == of) {
            Some(k) => k.1 += 1,
            None => kinds.push((of, 1)),
        }
    }
    let said = match kinds.as_slice() {
        [(all, _)] => all.to_string(),
        many => many.iter().map(|(of, n)| format!("{n} {of}")).collect::<Vec<_>>().join("; "),
    };
    Some(Bought { what: view::so_many(each.len(), one), said, status })
}
