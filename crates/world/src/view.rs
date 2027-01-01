//! A flat reading of the world: every value on every element, entered or derived, with
//! its status. The command line prints this; the sheet and the 3D view will read the
//! same rows. Nothing here computes a quantity. It only reports what the world holds.

use std::collections::BTreeMap;
use crate::components::*;
use crate::job::Job;
use crate::units::{self, Len};
use crate::value::{Derived, Status, Val};

mod awarded;
mod left_out;
mod twice;
pub(crate) use awarded::Covered;
/// The label of the row that says what an item is drawn as, and of the one that says which assembly it takes: named
/// here once, for whoever looks a row up by its label (the window does; call 555).
pub const ROW_DRAWN_AS: &str = "drawn as";
pub const ROW_PRICED_AS: &str = "priced as";

pub use awarded::{price_was_and_is_said, Award};
pub(crate) use left_out::{marked_with, priced_by_its_type, IN_PLACE_OF, KNOWN_PRICE_OF, PRICE_OF};
pub use left_out::{at_the_old_price, at_the_old_price_said, mark_price_kept, old_prices, BeforeCut};
pub use twice::{newly_twice, twice_said, RoofTwice};

#[derive(Clone, Debug)]
pub struct Row {
    pub path: String,
    pub label: String,
    /// The value as text, or "unknown" when there is none.
    pub text: String,
    pub status: Status,
    /// For an entered value, its source. For a derived one, its formula.
    pub basis: String,
    /// Why a derived value is flagged, when it says.
    pub note: String,
    pub derived: bool,
    /// A derived figure as a number with its unit, for a view that sets its own decimal
    /// places. None for an entered value, and for a derived one that has no figure.
    pub number: Option<f64>,
    pub unit: String,
}

#[derive(Clone, Debug)]
pub struct ElementRows {
    pub path: String,
    pub name: String,
    pub kind: Kind,
    pub depth: usize,
    pub rows: Vec<Row>,
    /// Things to read that are not values on the job: a condition's recipe.
    pub notes: Vec<String>,
}

pub fn num(x: f64) -> String {
    // Adding zero shows a "-0" from a file as plain 0.
    let s = format!("{:.4}", x + 0.0);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    s.to_string()
}

/// An "ordered at" or a rate as it was entered, to nine places (call 433): 0.00148 roll/SF shown as 0.0015 does not
/// give the line it was worked from.
pub fn factor(x: f64) -> String {
    let s = format!("{:.9}", x + 0.0);
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub(crate) fn entered<T>(path: &str, label: &str, v: &Val<T>, show: impl Fn(&T) -> String) -> Row {
    let text = match &v.value {
        Some(x) => format!("{} {}", show(x), v.unit).trim().to_string(),
        None => "unknown".to_string(),
    };
    Row { path: path.into(), label: label.into(), text, status: v.status, basis: crate::plans::without_folder(&v.source), note: String::new(), derived: false, number: None, unit: String::new() }
}

/// An entered length, shown in the unit it was entered in: `30 in`, `2.5 ft`, `25' 6 1/2"`.
pub(crate) fn length(path: &str, label: &str, v: &Val<Len>) -> Row {
    let text = match &v.value {
        Some(len) => units::show_length(len, &v.unit),
        None => "unknown".to_string(),
    };
    Row { path: path.into(), label: label.into(), text, status: v.status, basis: crate::plans::without_folder(&v.source), note: String::new(), derived: false, number: None, unit: String::new() }
}

fn derived(path: &str, label: &str, d: &Derived) -> Row {
    let text = match d.value {
        Some(x) => format!("{} {}", num(x), d.unit).trim().to_string(),
        None => "unknown".to_string(),
    };
    Row { path: path.into(), label: label.into(), text, status: d.status, basis: words(&d.formula), note: d.note.clone(), derived: true, number: d.value, unit: d.unit.clone() }
}

/// Every element in tree order (each one, then what is under it), each with all of its
/// values.
pub fn elements(job: &mut Job) -> Vec<ElementRows> {
    elements_at(job, None)
}

/// The same, of the elements at these paths alone where some are named.
pub(crate) fn elements_at(job: &mut Job, only: Option<&std::collections::HashSet<String>>) -> Vec<ElementRows> {
    let carried: std::collections::HashMap<String, (String, Status)> = priced_elements(job).into_iter().filter_map(|e| e.in_the_price_at().map(|at| (e.path, at))).collect();
    let mut out = Vec::new();
    // Tree order: each element, then everything under it, with brothers in the order they
    // were added. A door is listed under its own wall, whenever it was added.
    let order = {
        let w = &job.world;
        let path_of = |e: &bevy_ecs::entity::Entity| w.get::<Node>(*e).map(|n| n.path.clone());
        let known: std::collections::HashSet<String> = job.order.iter().filter_map(path_of).collect();
        let mut under: std::collections::HashMap<Option<String>, Vec<bevy_ecs::entity::Entity>> = std::collections::HashMap::new();
        for e in &job.order {
            // An element whose parent is not in the job is listed at the top, not lost.
            let parent = w.get::<Node>(*e).and_then(|n| n.parent.clone()).filter(|p| known.contains(p));
            under.entry(parent).or_default().push(*e);
        }
        let mut out = Vec::with_capacity(job.order.len());
        let mut stack: Vec<bevy_ecs::entity::Entity> = under.get(&None).cloned().unwrap_or_default().into_iter().rev().collect();
        while let Some(e) = stack.pop() {
            out.push(e);
            if let Some(children) = path_of(&e).and_then(|p| under.get(&Some(p))) {
                stack.extend(children.iter().rev());
            }
        }
        // A loop of parents (which a loaded file cannot have) would leave some out.
        for e in &job.order {
            if !out.contains(e) {
                out.push(*e);
            }
        }
        out
    };
    // Each assembly's recipe, by name: what an assembly brings, to say what a thing lacks of it.
    let recipes: std::collections::HashMap<String, Recipe> = {
        let mut q = job.world.query::<(&Node, &Recipe)>();
        q.iter(&job.world).map(|(n, r)| (n.name.clone(), r.clone())).collect()
    };
    // The walls the work opens, and what the bearing ones say they need (call 160).
    let opened = crate::hidden::opened_walls(&mut job.world);
    let cautions: std::collections::HashMap<String, String> = crate::hidden::cautions(&mut job.world).into_iter().collect();
    // The job's materials by name: a line made of one is ordered at the material's "ordered at", and says so on the
    // thing as a line with its own does (call 387).
    let stock: Vec<(String, String, Supply)> = {
        let mut q = job.world.query::<(&Node, &Kind, &Supply)>();
        q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Material).map(|(n, _, s)| (n.name.clone(), n.path.clone(), s.clone())).collect()
    };
    let crews = job.crew_rates();
    let hands = crate::building::hand::hands(job);
    let w = &job.world;
    // How deep each element sits. The tree was checked on load; the step limit is only
    // so that a world built wrongly in code cannot hang a view.
    let parents: std::collections::HashMap<String, Option<String>> = order.iter().filter_map(|e| w.get::<Node>(*e)).map(|n| (n.path.clone(), n.parent.clone())).collect();
    let depth_of = |mut parent: Option<String>| -> usize {
        let mut d = 0;
        while let Some(p) = parent {
            d += 1;
            if d > parents.len() {
                break;
            }
            parent = parents.get(&p).cloned().flatten();
        }
        d
    };
    let names: std::collections::HashMap<String, String> = order.iter().filter_map(|e| w.get::<Node>(*e)).map(|n| (n.path.clone(), n.name.clone())).collect();
    for &e in &order {
        let node = w.get::<Node>(e).expect("every element has a node");
        let kind = *w.get::<Kind>(e).expect("every element has a kind");
        let p = &node.path;
        if only.is_some_and(|o| !o.contains(p)) {
            continue;
        }
        let mut rows = Vec::new();
        // A roof's footprint: what it is solved from, each value with its flag.
        if let Some(f) = w.get::<Footprint>(e) {
            rows.push(entered(p, "footprint", &f.points, |pts| format!("{} points", pts.len())));
            rows.push(length(p, "eave height", &f.eave_height));
            for (label, held) in [("overhang", &f.overhang), ("height above plate", &f.height_above_plate)] {
                rows.extend(held.as_ref().map(|x| length(p, label, x)));
            }
            for (i, edge) in f.edges.iter().enumerate() {
                rows.push(entered(p, &format!("edge {}", i + 1), edge, |r| match r {
                    Rise::Pitch(x) => num(*x),
                    Rise::Gable => "gable".to_string(),
                }));
            }
        }
        if let Some(state) = w.get::<SolveState>(e) {
            if !state.not_solved.is_empty() {
                rows.push(Row { path: p.clone(), label: "solved roof".into(), text: "not solved".into(), status: Status::Unknown, basis: "the planes and lines under this roof".into(), note: state.not_solved.clone(), derived: true, number: None, unit: String::new() });
            }
            for note in &state.notes {
                rows.push(Row { path: p.clone(), label: "solved roof".into(), text: "see note".into(), status: Status::Assumed, basis: "the planes and lines under this roof".into(), note: note.clone(), derived: true, number: None, unit: String::new() });
            }
        }
        if let Some(o) = w.get::<Outline>(e) {
            rows.push(entered(p, "outline", &o.points, |pts| format!("{} points", pts.len())));
            rows.push(entered(p, "eave line", &o.eave, |[a, b]| format!("({}, {}) to ({}, {})", num(a[0]), num(a[1]), num(b[0]), num(b[1]))));
            rows.push(length(p, "eave height", &o.eave_height));
        }
        if let Some(c) = w.get::<Pitch>(e) {
            rows.push(entered(p, "pitch", &c.0, |x| num(*x)));
        }
        if let Some(x) = w.get::<Work>(e) {
            rows.push(entered(p, "work", &x.status, |s| s.said().to_string()));
        }
        // What a wall the work opens may be hiding: what is said of it, and what is not
        // said and so is not known (call 160). A wall the work does not open is asked
        // nothing; a word said of it anyway is kept and shown.
        if kind == Kind::Wall {
            let said = w.get::<Hidden>(e);
            let asked = opened.contains_key(p);
            match said.and_then(|h| h.bearing.as_ref()) {
                Some(b) => rows.push(entered(p, crate::hidden::BEARING, b, |v| v.said().to_string())),
                None if asked => rows.push(Row { path: p.clone(), label: crate::hidden::BEARING.into(), text: "unknown".into(), status: Status::Unknown, basis: crate::hidden::BEARING_NOT_SEEN.into(), note: String::new(), derived: false, number: None, unit: String::new() }),
                None => {}
            }
            match said.and_then(|h| h.in_the_wall.as_ref()) {
                Some(t) => rows.push(entered(p, crate::hidden::IN_THE_WALL, t, |v| v.clone())),
                None if asked => rows.push(Row { path: p.clone(), label: crate::hidden::IN_THE_WALL.into(), text: "unknown".into(), status: Status::Unknown, basis: crate::hidden::IN_THE_WALL_NOT_SEEN.into(), note: String::new(), derived: false, number: None, unit: String::new() }),
                None => {}
            }
        }
        if let Some(t) = w.get::<Taper>(e) {
            rows.push(entered(p, "drains", &t.drains, |pts| so_many(pts.len(), "drain")));
            rows.push(length(p, "thickness at the drain", &t.at_drain));
        }
        if let Some(c) = w.get::<Run>(e) {
            rows.push(entered(p, "line ends", &c.ends, |[a, b]| format!("({}, {}) to ({}, {})", num(a[0]), num(a[1]), num(b[0]), num(b[1]))));
        }
        if let Some(c) = w.get::<Height>(e) {
            rows.push(length(p, "height", &c.0));
        }
        if let Some(c) = w.get::<Condition>(e) {
            let mut row = entered(p, "condition", &c.0, |s| s.clone());
            // An assembly less a line (taken off with remove-line) says so, so what it
            // leaves out of the thing is not taken for part of it (call 167).
            if let (Some(name), Some(cost)) = (c.0.value.as_deref(), w.get::<Cost>(e)) {
                let lacking: Vec<String> = recipes.get(name).map(|r| r.cost.lines.iter().filter(|l| !cost.lines.iter().any(|h| h.description == l.description)).map(|l| format!("{:?}", l.description)).collect()).unwrap_or_default();
                if !lacking.is_empty() {
                    row.note = format!("without its {} {}", if lacking.len() == 1 { "line" } else { "lines" }, match lacking.as_slice() {
                        [one] => one.clone(),
                        [most @ .., last] => format!("{} and {last}", most.join(", ")),
                        [] => String::new(),
                    });
                }
            }
            rows.push(row);
        }
        if let Some(c) = w.get::<Cost>(e) {
            rows.push(entered(p, "cost code", &c.code, |k| format!("{} {} {}", k.scheme, k.code, k.title)));
            for line in &c.lines {
                if let Some(so) = &line.stretch_out {
                    rows.push(length(p, &format!("stretch-out: {}", line.description), so));
                }
                for (name, v) in &line.inputs {
                    rows.push(length(p, &format!("{name}: {}", line.description), v));
                }
                if let Some(w) = &line.waste {
                    rows.push(entered(p, &format!("waste: {}", line.description), w, |x| num(*x)));
                }
                if let Some(o) = &line.order {
                    // In-house work: how fast it goes. Anything else: how what is
                    // measured becomes what is bought. (Open items said "order factor:
                    // Hang the siding" of a labor line: J24B-56.)
                    let called = if o.unit == crate::components::HOURS { "production rate" } else { "order factor" };
                    rows.push(entered(p, &format!("{called}: {}", line.description), &o.factor, |x| factor(*x)));
                }
                if let Some(m) = &line.made_of {
                    // How what is measured becomes what is bought is the material's too, and is said here as it was
                    // when the line held it (the roof's shingles read "to order: 49 bundle" with no factor shown).
                    if let [(_, _, supply)] = stock.iter().filter(|(n, path, _)| path == m || crate::check::same_name(n, m)).collect::<Vec<_>>().as_slice() {
                        if let Some(o) = &supply.order {
                            rows.push(entered(p, &format!("order factor: {}", line.description), &o.factor, |x| factor(*x)));
                        }
                    }
                    // Its price is the material's, in the price list (call 384).
                    rows.push(Row { path: p.clone(), label: format!("made of: {}", line.description), text: m.clone(), status: Status::Known, basis: "its price is the material's, in the price list".into(), note: String::new(), derived: false, number: None, unit: String::new() });
                } else if !line.of_material {
                    if let Some(trade) = &line.crew {
                        rows.push(Row { path: p.clone(), label: format!("trade: {}", line.description), text: trade.clone(), status: Status::Known, basis: "its rate is that crew's, unless the line has its own".into(), note: String::new(), derived: false, number: None, unit: String::new() });
                    }
                    // A labor line with no rate of its own is at its crew's (call 464 part B).
                    rows.push(entered(p, &format!("unit cost: {}", line.description), crews.price_for(line).as_ref().unwrap_or(&line.unit_cost), |x| rate(*x)));
                }
            }
        }
        if let Some(m) = w.get::<MadeOf>(e) {
            rows.push(entered(p, "material", &m.0, |s| s.clone()));
        }
        if let Some(rates) = w.get::<crate::crews::CrewRates>(e) {
            for (trade, v) in &rates.0 {
                rows.push(entered(p, &format!("crew rate: {trade}"), v, |x| rate(*x)));
            }
        }
        if let Some(supply) = w.get::<Supply>(e) {
            if let Some(o) = &supply.order {
                rows.push(entered(p, "order factor", &o.factor, |x| factor(*x)));
            }
            match supply.sizes(None) {
                None => rows.push(entered(p, "price", &supply.price, |x| rate(*x))),
                Some(sizes) => rows.extend(crate::pricelist::in_order(sizes).into_iter().map(|(size, v)| entered(p, &format!("price, {}", crate::pricelist::size_said(size)), v, |x| rate(*x)))),
            }
            for (supplier, quote) in &supply.quotes {
                match supply.sizes(Some(supplier)) {
                    None => rows.push(entered(p, &format!("quote: {supplier}"), quote, |x| rate(*x))),
                    Some(sizes) => rows.extend(crate::pricelist::in_order(sizes).into_iter().map(|(size, v)| entered(p, &format!("quote: {supplier}, {}", crate::pricelist::size_said(size)), v, |x| rate(*x)))),
                }
            }
        }
        if let Some(m) = w.get::<Markup>(e) {
            rows.push(entered(p, "overhead", &m.overhead, |x| num(*x)));
            rows.push(entered(p, "profit", &m.profit, |x| num(*x)));
        }
        rows.extend(crate::building::rows(w, e, p, &names, &hands));
        rows.extend(crate::plans::rows(w, e, p));
        rows.extend(crate::tables::rows(w, e, p));
        if let Some(c) = w.get::<WorkCode>(e) {
            rows.push(entered(p, "schedule code", &c.wbs, |s| s.clone()));
        }
        if let Some(m) = w.get::<Measure>(e) {
            for (name, d) in &m.0 {
                let mut row = derived(p, name, d);
                // A wall is read at its faces (call 505): what is on its line says so.
                if crate::building::on_center_line(kind, name) {
                    row.basis.push_str(&format!(" ({ON_CENTER_LINE})"));
                }
                rows.push(row);
            }
        }
        if let Some(q) = w.get::<LineQuantities>(e) {
            // In the order the lines are entered, each line's steps together.
            let order: Vec<&String> = match w.get::<Cost>(e) {
                Some(c) => c.lines.iter().map(|l| &l.description).collect(),
                None => q.0.keys().collect(),
            };
            for description in order {
                let Some(f) = q.0.get(description) else { continue };
                let mut row = derived(p, &format!("quantity: {description}"), &f.quantity);
                // A line on a wall says which face its formula reads (call 505).
                if let Some(said) = w.get::<Cost>(e).and_then(|c| c.lines.iter().find(|l| l.description == *description)).and_then(|l| face_of_line(kind, &l.quantity)) {
                    row.basis.push_str(&format!(" ({said})"));
                }
                rows.push(row);
                if let Some(d) = &f.with_waste {
                    rows.push(derived(p, &format!("with waste: {description}"), d));
                }
                if let Some(d) = &f.order {
                    // Hours are worked, not ordered.
                    let called = if d.unit == crate::components::HOURS { "hours" } else { "to order" };
                    rows.push(derived(p, &format!("{called}: {description}"), d));
                }
            }
        }
        // Money: what each line comes to (its unit cost is listed with the cost code,
        // above), the element's allowance, and what the element comes to both ways.
        if let Some(c) = w.get::<Cost>(e) {
            for line in &c.lines {
                let figures = w.get::<LineQuantities>(e).and_then(|q| q.0.get(&line.description));
                if let Some(d) = figures.and_then(|f| f.extension.as_ref()) {
                    rows.push(derived(p, &format!("extension: {}", line.description), d));
                }
                for (supplier, d) in figures.map(|f| &f.quotes).into_iter().flatten() {
                    rows.push(derived(p, &format!("extension at {supplier}: {}", line.description), d));
                }
            }
        }
        if let Some(a) = w.get::<Allowance>(e) {
            rows.push(entered(p, "allowance", &a.rate, |x| rate(*x)));
        }
        if let Some(priced) = w.get::<Priced>(e) {
            for name in ["allowance", "detail", "detail_rate", "under_allowance", "difference", "difference_percent"] {
                if let Some(d) = priced.0.get(name) {
                    // A wall's rate is over the net area it is read by (call 515).
                    let read = (name == "detail_rate").then(|| crate::building::outside_rate(w, e, d)).flatten();
                    rows.push(derived(p, &format!("comes to, {}", name.replace('_', " ")), read.as_ref().unwrap_or(d)));
                }
            }
        }
        // Which of the two it is in the price at, where it has an allowance (call 480 point 9).
        if let Some((text, status)) = carried.get(p) {
            rows.push(Row { path: p.clone(), label: "in the price at".into(), text: text.clone(), status: *status, basis: String::new(), note: String::new(), derived: true, number: None, unit: String::new() });
        }
        // A condition's recipe is read, not counted: its blanks are not this job's unknowns.
        let mut notes = Vec::new();
        // What a bearing wall the work opens needs, and that it is not in the price.
        if let Some(said) = cautions.get(p) {
            notes.push(format!("! {said}"));
        }
        if let Some(t) = w.get::<Recipe>(e) {
            notes.push(format!("applies to: {}", t.applies_to.iter().map(|k| k.said().to_string()).collect::<Vec<_>>().join(", ")));
            for line in &t.cost.lines {
                // What the line takes, and what the recipe already states for it. A value a
                // recipe states goes onto an element with that status, so it is shown here.
                let stated = |status: Status, text: String| if status == Status::Unknown { "blank".to_string() } else { format!("{}{text}", if status == Status::Assumed { "~ " } else { "" }) };
                let mut extra = Vec::new();
                if line.stretch_out.is_some() {
                    extra.push("stretch-out: blank".to_string());
                }
                for (name, v) in &line.inputs {
                    extra.push(format!("{}: {}", words(name), stated(v.status, v.value.as_ref().map(|len| units::show_length(len, &v.unit)).unwrap_or_default())));
                }
                if let Some(w) = &line.waste {
                    extra.push(format!("waste: {}", stated(w.status, w.value.map(|x| format!("{} %", num(x))).unwrap_or_default())));
                }
                if let Some(o) = &line.order {
                    // In-house work is by the hour, and what an hour does is its
                    // production rate: "ordered by the hr" is how a sheet is bought.
                    let what = if o.unit == HOURS { "production rate".to_string() } else { format!("ordered by the {}", o.unit) };
                    extra.push(format!("{what}: {}", stated(o.factor.status, o.factor.value.map(|x| format!("{} {}", factor(x), o.factor.unit)).unwrap_or_default())));
                }
                if let Some(trade) = &line.crew {
                    extra.push(format!("trade: {trade}"));
                }
                extra.push(format!("price: {}", stated(line.unit_cost.status, line.unit_cost.value.map(|x| format!("{} {}", num(x), line.unit_cost.unit)).unwrap_or_default())));
                notes.push(format!("line: {} = {}   ({})", line.description, words(&line.quantity), extra.join("; ")));
            }
        }
        out.push(ElementRows { path: p.clone(), name: node.name.clone(), kind, depth: depth_of(node.parent.clone()), rows, notes });
    }
    out
}

/// How a wall's figure on its line is said (call 505).
pub const ON_CENTER_LINE: &str = "on its center line";

/// Which face of its wall a line's quantity reads, by the figures its formula names: "face area is on its center line". None for a
/// line of anything else, or one that names no such figure.
pub fn face_of_line(kind: Kind, quantity: &str) -> Option<String> {
    let mut read: Vec<String> = Vec::new();
    for name in crate::formula::names(&crate::formula::parse(quantity).ok()?) {
        if crate::building::on_center_line(kind, &name) && !read.contains(&words(&name)) {
            read.push(words(&name));
        }
    }
    (!read.is_empty()).then(|| format!("{} {} {ON_CENTER_LINE}", listed(&read), if read.len() == 1 { "is" } else { "are" }))
}

/// **The elements as a list of what is not Known reads them** (call 505; call 503's 490E2): an item's width, depth and height are one
/// row, its size, where they are as sure and from the same place; and the size of a thing set down from an item, which follows it, is
/// not said again beside it. Nothing is dropped whose item says anything else. A count over a list is of these rows (call 511).
pub fn sizes_once(job: &mut Job, elements: &[ElementRows]) -> Vec<ElementRows> {
    let items: std::collections::HashMap<String, (String, crate::Item)> = {
        let mut q = job.world.query::<(&Node, &crate::Item)>();
        q.iter(&job.world).map(|(n, i)| (n.path.clone(), (n.name.clone(), i.clone()))).collect()
    };
    let follows: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(&Node, &crate::Placed)>();
        q.iter(&job.world)
            .filter(|(_, p)| p.item.as_ref().and_then(|i| items.get(i)).is_some_and(|(name, item)| crate::editing::size_from(name, item) == p.size))
            .map(|(n, _)| n.path.clone())
            .collect()
    };
    let mut out = elements.to_vec();
    for el in &mut out {
        if follows.contains(&el.path) {
            el.rows.retain(|r| r.derived || r.label != "size");
        }
        let Some((_, item)) = items.get(&el.path) else { continue };
        let at: Vec<usize> = (0..el.rows.len()).filter(|&i| !el.rows[i].derived && matches!(el.rows[i].label.as_str(), "width" | "depth" | "height")).collect();
        let alike = at.windows(2).all(|w| (el.rows[w[0]].status, &el.rows[w[0]].basis) == (el.rows[w[1]].status, &el.rows[w[1]].basis));
        if let (3, true, Ok((size, ..))) = (at.len(), alike, item.size_ft()) {
            el.rows[at[0]].label = "size".into();
            el.rows[at[0]].text = units::size_said(size);
            el.rows.remove(at[2]);
            el.rows.remove(at[1]);
        }
    }
    out
}

/// How many values stand at each status: (Known, Assumed, Unknown).
pub fn tally(elements: &[ElementRows]) -> (usize, usize, usize) {
    let mut t = (0, 0, 0);
    for r in elements.iter().flat_map(|e| &e.rows) {
        match r.status {
            Status::Known => t.0 += 1,
            Status::Assumed => t.1 += 1,
            Status::Unknown => t.2 += 1,
        }
    }
    t
}

/// The same count for the job and for its tables apart (calls 209 point 8 and 473 point 5): the heading counts the job. A value
/// is the job's when the job's model or price rests on it. `building` is the job's; `chest` is the tables' (`of_the_tables`).
/// The two together are what `tally` has always given.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tallies {
    /// (Known, Assumed, Unknown) of the job's.
    pub building: (usize, usize, usize),
    /// (Known, Assumed, Unknown) of the tables'.
    pub chest: (usize, usize, usize),
}

impl Tallies {
    /// The old count: the two added.
    pub fn total(&self) -> (usize, usize, usize) {
        (self.building.0 + self.chest.0, self.building.1 + self.chest.1, self.building.2 + self.chest.2)
    }
}

/// **The rows of the job's tables that nothing of the job uses, by path** (call 473 point 5): an item nothing set down follows,
/// a type nothing drawn is of, a material no line buys. Everything else is the job's: what is drawn or set down, the job itself,
/// and every row of a table that something uses. (An assembly is read and never counted, and a shape and a rule hold no row of
/// their own.) Whatever counts or lists by certainty asks here.
pub fn of_the_tables(job: &mut Job, elements: &[ElementRows]) -> std::collections::HashSet<String> {
    let bought: std::collections::HashSet<String> = crate::export::yard_rows(&estimate(job)).into_iter().map(|row| row.0).collect();
    let followed: std::collections::HashSet<String> = {
        let mut q = job.world.query::<&crate::Placed>();
        q.iter(&job.world).filter_map(|p| p.item.clone()).collect()
    };
    let drawn_of: std::collections::HashSet<String> = {
        let mut q = job.world.query::<(Option<&crate::Wall>, Option<&crate::Floor>, Option<&crate::Opening>, Option<&crate::Segment>, Option<&crate::Stood>)>();
        q.iter(&job.world)
            .filter_map(|(w, f, o, s, p)| w.map(|x| &x.type_name).or(f.map(|x| &x.type_name)).or(o.map(|x| &x.type_name)).or(s.map(|x| &x.type_name)).or(p.map(|x| &x.type_name)))
            .filter_map(|v| v.value.clone())
            .collect()
    };
    elements
        .iter()
        .filter(|el| match el.kind {
            Kind::Material => !bought.contains(&el.name),
            Kind::Type if job.find(&el.path).is_some_and(|at| job.world.get::<crate::Item>(at).is_some()) => !followed.contains(&el.path),
            Kind::Type => !drawn_of.contains(&el.path),
            _ => false,
        })
        .map(|el| el.path.clone())
        .collect()
}

/// The counts of the elements, those named in `tables` apart from the rest.
pub fn split(elements: &[ElementRows], tables: &std::collections::HashSet<String>) -> Tallies {
    let (mut building, mut chest) = (Vec::new(), Vec::new());
    for e in elements {
        if tables.contains(&e.path) { chest.push(e.clone()) } else { building.push(e.clone()) }
    }
    Tallies { building: tally(&building), chest: tally(&chest) }
}

/// How many values stand at each status, the job's and the tables' apart.
pub fn tallies(job: &mut Job, elements: &[ElementRows]) -> Tallies {
    let tables = of_the_tables(job, elements);
    split(elements, &tables)
}

/// A sum over part of the job, honest about what it could not include.
#[derive(Clone, Debug, PartialEq)]
pub struct Sum {
    /// The total, when every member has a figure. None when any does not: a total that
    /// leaves something out is not a total.
    pub value: Option<f64>,
    pub unit: &'static str,
    /// The worst status among the members.
    pub status: Status,
    pub members: usize,
    /// The members that have no figure, by path.
    pub missing: Vec<String>,
}

/// The same over the things of one kind that a level holds, where having none is itself
/// Known: a level with no wall has, for certain, no wall. (A roof with no planes is not
/// that: its surface is not known. J21-17: a level's zero walls were flagged Unknown at
/// the command line and written in red on the sheet.)
pub(crate) fn sum_of_what_is_there(unit: &'static str, figures: &[(String, Option<f64>, Status)]) -> Sum {
    let mut sum = sum_of(unit, figures);
    if figures.is_empty() {
        sum.status = Status::Known;
    }
    sum
}

pub(crate) fn sum_of(unit: &'static str, figures: &[(String, Option<f64>, Status)]) -> Sum {
    let missing: Vec<String> = figures.iter().filter(|f| f.1.is_none()).map(|f| f.0.clone()).collect();
    // A sum over nothing is not a Known zero: there is nothing there to total, and a view
    // has to say so (`members` is 0) instead of showing 0.00.
    if figures.is_empty() {
        return Sum { value: None, unit, status: Status::Unknown, members: 0, missing };
    }
    let status = figures.iter().map(|f| f.2).max().unwrap_or(Status::Unknown);
    let value = if missing.is_empty() { Some(crate::value::round4(figures.iter().filter_map(|f| f.1).sum())) } else { None };
    Sum { value, unit, status: if missing.is_empty() { status } else { Status::Unknown }, members: figures.len(), missing }
}

/// What a thing's mark says it is to the work, as one of three places (call 158): 0 to
/// build (new, temporary, or no mark: a thing with no mark is new), 1 existing to remain,
/// 2 to demolish.
pub fn work_place(w: &bevy_ecs::world::World, e: bevy_ecs::entity::Entity) -> usize {
    match w.get::<Work>(e).and_then(|k| k.status.value) {
        None | Some(WorkStatus::New) | Some(WorkStatus::Temporary) => 0,
        Some(WorkStatus::Existing) => 1,
        Some(WorkStatus::Demolish) => 2,
    }
}

/// A line's figures, given three ways (call 158): to build, existing to remain, to
/// demolish. Each is the sum of the same figures the line itself sums, so the three add
/// up to it.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkSplit {
    pub to_build: Sum,
    pub existing: Sum,
    pub demolish: Sum,
}

impl WorkSplit {
    /// The three, in order, with the words a builder says for each.
    pub fn parts(&self) -> [(&'static str, &Sum); 3] {
        [("to build", &self.to_build), ("existing to remain", &self.existing), ("to demolish", &self.demolish)]
    }
}

/// The same figures as `sum_of`, split by the place each is in. None where every one is
/// to build: a line with nothing marked prints as it always did.
pub(crate) fn split_by_work(unit: &'static str, figures: &[(String, Option<f64>, Status)], places: &[usize]) -> Option<WorkSplit> {
    if places.iter().all(|p| *p == 0) {
        return None;
    }
    let part = |at: usize| {
        let of: Vec<(String, Option<f64>, Status)> = figures.iter().zip(places).filter(|(_, p)| **p == at).map(|(f, _)| f.clone()).collect();
        sum_of(unit, &of)
    };
    Some(WorkSplit { to_build: part(0), existing: part(1), demolish: part(2) })
}

/// What a roof comes to: its planes' surface in SF, and its lines' length in LF by kind.
#[derive(Clone, Debug)]
pub struct RoofTotals {
    pub surface: Sum,
    pub lines: Vec<(Kind, Sum)>,
    /// The surface and each line given three ways, where a plane or a line is not new
    /// work (call 158): None where nothing is marked. `lines_by_work` is in step with
    /// `lines`.
    pub surface_by_work: Option<WorkSplit>,
    pub lines_by_work: Vec<Option<WorkSplit>>,
    /// How many planes the roof has: its facets, as a roof report counts them.
    pub facets: usize,
    /// The pitch that covers the most of the roof's surface, in inches in 12, with the
    /// worst status among the planes at that pitch. None when it cannot be said: a plane
    /// has no pitch or no surface (it might be the one that tips it), two pitches cover
    /// the same surface, or there are no planes. `pitch_note` says which.
    pub predominant_pitch: Option<(f64, Status)>,
    pub pitch_note: String,
}

/// A pitch as the trade says it, to the four places the model keeps: `6:12`, `6.125:12`.
pub fn pitch_said(rise: f64) -> String {
    format!("{}:12", num(rise))
}

/// A surface in SF, said in roofing squares: one square is 100 SF. The same surface in
/// the trade's other unit, carrying the same status and the same gaps.
pub fn in_squares(surface: &Sum) -> Sum {
    // A surface too small to show in squares at four places is not zero squares.
    let squares = surface.value.map(|sf| crate::value::round4(sf / 100.0));
    if surface.value.is_some_and(|sf| sf != 0.0) && squares == Some(0.0) {
        return Sum { value: None, unit: "SQ", status: Status::Unknown, members: surface.members, missing: surface.missing.clone() };
    }
    Sum { value: squares, unit: "SQ", status: surface.status, members: surface.members, missing: surface.missing.clone() }
}

/// A figure's name as a person reads it: its words. The job file and a formula's own
/// text join them with an underscore; nobody reads that, and either can be typed.
pub fn words(name: &str) -> String {
    name.replace('_', " ")
}

/// A figure as a person reads it on a sheet: thousands separated, to `decimals` places,
/// with zeros kept so a column lines up. Formatting only; nothing is worked out here.
pub fn figure(value: f64, decimals: usize) -> String {
    if !value.is_finite() {
        return "not a number".into();
    }
    let text = format!("{:.*}", decimals, value.abs());
    let (whole, part) = text.split_once('.').unwrap_or((text.as_str(), ""));
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    let minus = if value < 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) { "-" } else { "" };
    if part.is_empty() { format!("{minus}{grouped}") } else { format!("{minus}{grouped}.{part}") }
}

/// A quantity to two places the way the estimate rounds it (`lines::cents`: the half that was meant is rounded up, as on paper, and not down
/// by what binary arithmetic lost): 1.125 reads 1.13 (call 191 item 18).
pub fn figure2(value: f64) -> String {
    figure(if value.is_finite() { crate::lines::cents(value) } else { value }, 2)
}

/// Dollars as they are written everywhere: to the cent, thousands separated, the minus
/// before the sign ("-$12.50", never "$-12.50"). One writer (R21-12: it was written
/// out in about forty places, and a negative came out two ways).
pub fn money(value: f64) -> String {
    if !value.is_finite() {
        return "not a number".into();
    }
    let text = figure(value.abs(), 2);
    let minus = if value < 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) { "-" } else { "" };
    format!("{minus}${text}")
}

/// A figure to `decimals` places, unless that would print a figure that is not zero as
/// zero: then it is shown to the four places the model keeps, exactly as the model has it.
/// A view may round; it may not round something away, or up into something else.
pub fn figure_shown(value: f64, decimals: usize) -> String {
    let text = figure(value, decimals);
    if value.is_finite() && value != 0.0 && !text.chars().any(|c| ('1'..='9').contains(&c)) {
        return num(value);
    }
    text
}

/// A rate (dollars for a unit, or a percentage) as it is written: to the cent, or to as
/// many places as it was entered with. Every place is shown, so a rate of 0.00004 is not
/// written as 0, and one price is written one way wherever it is printed.
/// How many decimal places a quantity that is priced is shown to: two, and four where
/// it has more than two, so that what is on the line times its unit cost is the
/// amount on the line (4.1338 SQ at $95.00 is $392.71; 4.13 SQ is $392.35, and an
/// estimator checking the line by hand finds it 36 cents out: J21-18, J22A-8). Hours
/// are shown to two, as a time sheet has them; money and counts are not quantities.
pub fn priced_places(quantity: f64, unit: &str) -> usize {
    let more = (quantity * 100.0 - (quantity * 100.0).round()).abs() > 1.0e-6;
    if more && unit != "$" && !unit.starts_with("$/") && unit != "EA" && unit != "hr" { 4 } else { 2 }
}

pub fn rate(value: f64) -> String {
    if !value.is_finite() {
        return "not a number".into();
    }
    // The shortest decimal that is this number, which is how it was typed.
    let shortest = format!("{}", value.abs());
    let places = shortest.split_once('.').map(|(_, part)| part.len()).unwrap_or(0);
    figure(value, places.max(2))
}

/// Total the elements directly under `roof_path`.
pub fn roof_totals(job: &mut Job, roof_path: &str) -> RoofTotals {
    let children: Vec<String> = job.children().get(roof_path).map(|c| c.values().cloned().collect()).unwrap_or_default();
    let mut areas = Vec::new();
    // Surface by pitch, to find the pitch most of the roof is at.
    let mut by_pitch: Vec<(f64, f64, Status)> = Vec::new();
    let mut by_kind: Vec<(Kind, Vec<(String, Option<f64>, Status)>)> = Vec::new();
    // Where each plane and each line is, to build, existing or to demolish (call 158).
    let mut area_places: Vec<usize> = Vec::new();
    let mut kind_places: Vec<Vec<usize>> = Vec::new();
    // Planes with no pitch or no surface: any one of them might be what tips the balance.
    let mut unplaced: Vec<String> = Vec::new();
    // In job order, so the sheet reads the same every time.
    for &e in &job.order {
        let w = &job.world;
        let (Some(node), Some(kind)) = (w.get::<Node>(e), w.get::<Kind>(e)) else { continue };
        if !children.contains(&node.path) {
            continue;
        }
        // Each figure as it was worked (call 133), so that the roof's totals are the
        // roof's own figures to the last place (call 134): one arithmetic.
        let figure = |name: &str| w.get::<Measure>(e).and_then(|m| m.0.get(name)).map(|d| (d.worked(), d.status)).unwrap_or((None, Status::Unknown));
        if kind.is_area() {
            let (v, s) = figure("surface_area");
            let pitch_of = w.get::<Pitch>(e).and_then(|p| p.0.value.map(|x| (x, p.0.status)));
            if v.is_none() || pitch_of.is_none() {
                unplaced.push(node.path.clone());
            }
            if let (Some(area), Some(pitch)) = (v, pitch_of) {
                match by_pitch.iter_mut().find(|(p, _, _)| (*p - pitch.0).abs() < 1e-9) {
                    Some(entry) => {
                        entry.1 += area;
                        entry.2 = entry.2.max(s).max(pitch.1);
                    }
                    None => by_pitch.push((pitch.0, area, s.max(pitch.1))),
                }
            }
            areas.push((node.path.clone(), v, s));
            area_places.push(work_place(w, e));
        } else if kind.is_run() {
            // A parapet stands on the plan: its length is its plan length.
            let (v, s) = figure(if *kind == Kind::Parapet { "plan_length" } else { "true_length" });
            match by_kind.iter().position(|(k, _)| k == kind) {
                Some(at) => {
                    by_kind[at].1.push((node.path.clone(), v, s));
                    kind_places[at].push(work_place(w, e));
                }
                None => {
                    by_kind.push((*kind, vec![(node.path.clone(), v, s)]));
                    kind_places.push(vec![work_place(w, e)]);
                }
            }
        }
    }
    by_pitch.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.total_cmp(&b.0)));
    let (predominant_pitch, pitch_note) = if areas.is_empty() {
        (None, "the roof has no planes".to_string())
    } else if !unplaced.is_empty() {
        (None, format!("{} has no pitch or no surface, and might be what tips it", unplaced.join(", ")))
    } else if by_pitch.len() > 1 && (by_pitch[0].1 - by_pitch[1].1).abs() < 0.00005 {
        (None, format!("{} and {} cover the same surface", pitch_said(by_pitch[0].0), pitch_said(by_pitch[1].0)))
    } else {
        (by_pitch.first().map(|(p, _, s)| (*p, *s)), String::new())
    };
    RoofTotals {
        facets: areas.len(),
        predominant_pitch,
        pitch_note,
        surface: sum_of("SF", &areas),
        surface_by_work: split_by_work("SF", &areas, &area_places),
        lines_by_work: by_kind.iter().zip(&kind_places).map(|((_, list), places)| split_by_work("LF", list, places)).collect(),
        lines: by_kind.into_iter().map(|(k, list)| (k, sum_of("LF", &list))).collect(),
    }
}

/// One element as the reconciliation lists it: what it is bought by, and what it comes to
/// from its allowance and from its cost lines.
#[derive(Clone, Debug)]
pub struct PricedElement {
    pub path: String,
    pub name: String,
    pub kind: Kind,
    /// The figure it is bought by, with its name and unit (`surface_area`, `SF`).
    pub figure: Option<(String, String, Derived)>,
    /// The allowance rate as entered, when it has one.
    pub rate: Option<Val<f64>>,
    pub allowance: Option<Derived>,
    pub detail: Option<Derived>,
    pub detail_rate: Option<Derived>,
    pub difference: Option<Derived>,
    pub difference_percent: Option<Derived>,
    /// It has cost lines and every one of them is switched off: it has no detail, and
    /// that is why.
    pub all_off: bool,
    /// What is set against its allowance: its detail, or, where some of its lines are not under its allowance, what those that are come
    /// to (call 539). None where nothing is.
    pub against: Option<Derived>,
    /// The lines on a room with an allowance that it does not stand in for (`lines::under_allowance`): those that are on. They are in the
    /// price as any line is, whichever carries the room. None where there is none. What follows is of its other lines.
    pub beside: Option<LinesBeside>,
    /// Of its cost lines that are on: how many have no figure yet, and what the others
    /// come to, to the cent (None where none has one).
    pub to_price: usize,
    /// How many of those have no quantity either: the trouble is not the price.
    pub no_quantity: usize,
    pub so_far: Option<f64>,
    /// Of its cost lines that are on: how many there are, how many have a figure and no
    /// cost type (they are in no total), and what those with both come to, to the cent.
    pub live: usize,
    pub no_type: usize,
    pub typed: Option<f64>,
    /// What the estimator says carries it, where it has an allowance.
    pub carry: Option<Carry>,
    /// How sure what its priced lines come to is: as the least sure of them.
    pub lines_status: Status,
    /// How many of its cost lines are switched off.
    pub off: usize,
    /// Where it is no new work, what it is: existing to remain, or to demolish. Its allowance is then in no total (call
    /// 480 point 2). A roof's planes and edges are what their roof is.
    pub not_new: Option<WorkStatus>,
    /// How many of its cost lines that are on an awarded bid carries (call 538).
    pub by_bid: usize,
}

/// The lines of a room that its allowance does not stand in for: how many are on, how many of them want a figure and how many a cost
/// type, and what those with both come to, to the cent, with how sure.
#[derive(Clone, Debug)]
pub struct LinesBeside {
    pub live: usize,
    pub to_price: usize,
    pub no_type: usize,
    pub typed: Option<f64>,
    pub status: Status,
}

impl LinesBeside {
    /// "4 lines of their own quantity", "1 line of its own quantity".
    fn whose(&self) -> String {
        format!("{} of {} own quantity", so_many(self.live, "line"), if self.live == 1 { "its" } else { "their" })
    }

    fn carried_status(&self) -> Status {
        if self.to_price + self.no_type > 0 { self.status.max(Status::Assumed) } else { self.status }
    }

    /// "4 lines of their own quantity, ~$28,496.00, are in the price as well"; and what of them is not in it: "1 line, no price".
    fn said(&self) -> String {
        let left = left_words(self.to_price, self.no_type);
        let are = if self.live == 1 { "is" } else { "are" };
        match (self.typed, left) {
            (Some(x), None) => format!("{}, {}, {are} in the price as well", self.whose(), marked(x, self.status)),
            (Some(x), Some(left)) => format!("{}, {} so far, {are} in the price as well ({left})", self.whose(), marked(x, self.carried_status())),
            (None, Some(left)) => format!("{} {are} beside it: {left}", self.whose()),
            (None, None) => format!("{} {are} beside it, at a quantity of 0", self.whose()),
        }
    }
}

impl PricedElement {
    /// What of it is in the price beside what carries it, to go on the end of a sentence. Nothing for a thing with no such line.
    fn and_beside(&self) -> String {
        self.beside.as_ref().map(|b| format!("; {}", b.said())).unwrap_or_default()
    }

    /// Of a room whose allowance does not stand in for every line on it: what its difference is of, and what is in the price beside it:
    /// "the difference is of the lines under the allowance, ~$2,482.77; 4 lines of their own quantity, ~$28,496.00, are in the price as
    /// well". None for any other.
    pub fn beside_said(&self) -> Option<String> {
        let b = self.beside.as_ref()?;
        let of = self.difference.as_ref().and(self.against.as_ref()).and_then(|d| d.value.map(|x| marked(x, d.status)));
        Some(of.map(|x| format!("the difference is of the lines under the allowance, {x}; ")).unwrap_or_default() + &b.said())
    }

    /// Whether its allowance is its price: it has one, the estimator has not said that
    /// its lines carry it, and no awarded bid carries a line it stands in for (calls 538 and 539: a bid on a
    /// line with a quantity of its own, the cabinets of a kitchen, leaves the room's rate standing). The ONE rule
    /// for it (call 462 point 1): the estimate, and all that is written from it, follows this, and no line priced
    /// or added changes it.
    pub fn allowance_stands(&self) -> bool {
        self.allowance.is_some() && self.carry == Some(Carry::Allowance) && self.by_bid == 0
    }

    /// Whether its allowance is in the price: it stands, and the thing is new work.
    pub fn allowance_in_the_price(&self) -> bool {
        self.allowance_stands() && self.not_new.is_none()
    }

    /// An allowance that stands on what is existing to remain or to demolish, and so is in no total (call 480 point 2):
    /// "wall 1's allowance of $4,320.00 is in no total: wall 1 is to demolish, and an allowance is for new work". None
    /// for any other.
    pub fn not_new_said(&self) -> Option<String> {
        let what = self.not_new.filter(|_| self.allowance_stands())?;
        let of = self.allowance_said().map(|x| format!(" of {x}")).unwrap_or_default();
        let lines = if self.live > 0 { format!("; its {} {} in no total until {} it", so_many(self.live, "line"), if self.live == 1 { "is" } else { "are" }, if self.live == 1 { "it carries" } else { "they carry" }) } else { String::new() };
        Some(format!("{name}'s allowance{of} is in no total: {name} is {}, and an allowance is for new work{lines}{}", what.said(), self.and_beside(), name = self.name))
    }

    /// What it is in the price at, and how sure: "its allowance, $4,320.00", "its lines, ~$1,440.00". None for a thing
    /// with no allowance, which its lines carry.
    pub fn in_the_price_at(&self) -> Option<(String, Status)> {
        let status = self.allowance.as_ref().map_or(Status::Unknown, |d| d.status);
        if let Some(what) = self.not_new.filter(|_| self.allowance_stands()) {
            return Some((format!("nothing: its allowance is in no total, as it is {}", what.said()), Status::Known));
        }
        if self.carry.is_some() && self.by_bid > 0 {
            return Some((format!("nothing of its allowance: an awarded bid carries its lines{}", self.and_beside()), Status::Known));
        }
        let (at, status) = match self.carry? {
            Carry::Allowance => (format!("its allowance, {}", self.allowance_said().unwrap_or_else(|| "no figure".into())), status),
            Carry::Lines => (format!("its lines, {}", self.typed.map(|x| marked(x, self.carried_status())).unwrap_or_else(|| "nothing of it yet".into())), self.carried_status()),
        };
        Some(match &self.beside {
            Some(b) => (format!("{at}{}", self.and_beside()), if b.typed.is_some() { status.max(b.carried_status()) } else { status }),
            None => (at, status),
        })
    }

    /// What its allowance comes to, with the mark of how sure it is. None where it has no figure.
    pub fn allowance_said(&self) -> Option<String> {
        self.allowance.as_ref().and_then(|d| d.value.map(|x| marked(x, d.status)))
    }

    /// How sure what its lines come to is where they carry it: as the estimate's own total of them, which is no surer than
    /// Assumed where it leaves one out (`finish_total`; call 480 point 11).
    fn carried_status(&self) -> Status {
        if self.to_price + self.no_type > 0 { self.lines_status.max(Status::Assumed) } else { self.lines_status }
    }

    /// What its lines come to, with the mark of how sure they are.
    fn lines_said(&self, x: f64) -> String {
        marked(x, self.lines_status)
    }

    /// What of its lines keeps them from carrying it whole, as a list says it: "1 line still
    /// to price", "1 line with no cost type".
    fn not_whole(&self) -> Vec<String> {
        let said = |n: usize, what: &str| (n > 0).then(|| format!("{} {what}", so_many(n, "line")));
        [said(self.to_price, "still to price"), said(self.no_type, "with no cost type")].into_iter().flatten().collect()
    }

    /// What of it is priced, where its lines do not all come to a figure in the price: their sum (None where none does), how sure (no
    /// surer than Assumed, as any total that leaves something out), and what it leaves out: "1 line, no price". None where they all do.
    pub fn priced_so_far(&self) -> Option<(Option<f64>, Status, String)> {
        // All of its lines: those its allowance does not stand in for too.
        let of = |count: fn(&LinesBeside) -> usize| self.beside.as_ref().map_or(0, count);
        let left = left_words(self.to_price + of(|b| b.to_price), self.no_type + of(|b| b.no_type))?;
        let sums = [self.typed.map(|x| (x, self.carried_status())), self.beside.as_ref().and_then(|b| Some((b.typed?, b.carried_status())))];
        let sums: Vec<(f64, Status)> = sums.into_iter().flatten().collect();
        let status = sums.iter().map(|x| x.1).max().map_or(Status::Unknown, |s| s.max(Status::Assumed));
        Some(((!sums.is_empty()).then(|| crate::lines::cents(sums.iter().map(|x| x.0).sum())), status, left))
    }

    /// How far what its lines come to is from its allowance: "$2,880.00 under".
    fn apart(&self, lines: f64, sure: Status) -> Option<String> {
        let allowance = self.allowance.as_ref()?;
        let d = crate::lines::cents(lines - allowance.value?);
        Some(if d == 0.0 { "the same as".to_string() } else { format!("{} {}", marked(d.abs(), sure.max(allowance.status)), if d > 0.0 { "over" } else { "under" }) })
    }

    /// An allowance that stands over cost lines, in the one sentence every view says it
    /// with: "wall 1's allowance of $4,320.00 stands: 1 line still to price, $1,170.00
    /// priced so far, $3,150.00 under it; its lines are in no total until they carry it".
    /// None where it does not stand, or stands with no cost line that is on under it.
    pub fn stands_said(&self) -> Option<String> {
        if !self.allowance_in_the_price() || (self.live == 0 && self.beside.is_none()) {
            return None;
        }
        if self.live == 0 {
            return Some(format!("{}, with no line under it{}", self.stands_words(), self.and_beside()));
        }
        let mut parts = self.not_whole();
        if parts.is_empty() {
            parts.push(if self.beside.is_some() { "every line under it priced" } else { "every line priced" }.into());
            parts.extend(self.so_far.map(|x| self.lines_said(x)));
        } else {
            parts.push(self.so_far.map(|x| format!("{} priced so far", self.lines_said(x))).unwrap_or_else(|| "none priced so far".to_string()));
        }
        parts.extend(self.so_far.and_then(|x| self.apart(x, self.lines_status)).map(|d| format!("{d} it")));
        let its = if self.beside.is_some() { "those" } else { "its" };
        Some(format!("{}: {}; {its} lines are in no total until they carry it{}", self.stands_words(), parts.join(", "), self.and_beside()))
    }

    fn stands_words(&self) -> String {
        match self.allowance_said() {
            Some(x) => format!("{}'s allowance of {x} stands", self.name),
            None => format!("{}'s allowance stands, with no figure", self.name),
        }
    }

    /// A thing with an allowance that its lines carry: "wall 1 is carried by its lines,
    /// $1,440.00: $2,880.00 under its allowance of $4,320.00". What of them is not in the
    /// price is said, and where none is, that nothing of the thing is. None where its
    /// allowance stands or it has none.
    pub fn by_lines_said(&self) -> Option<String> {
        if self.carry != Some(Carry::Lines) || self.by_bid > 0 {
            return None;
        }
        let allowance = self.allowance_said().map(|x| format!("allowance of {x}"));
        let apart = match (allowance, self.typed.and_then(|x| self.apart(x, self.carried_status()))) {
            (Some(of), Some(d)) => format!(": {d} its {of}"),
            (Some(of), None) => format!(": nothing of it is in the price; its {of} is not carried"),
            (None, _) => String::new(),
        };
        let name = &self.name;
        if self.live == 0 {
            if self.beside.is_some() {
                return Some(format!("{name} is carried by its lines, and none for what its allowance{} was for is on{}", self.allowance_said().map(|x| format!(" of {x}")).unwrap_or_default(), self.and_beside()));
            }
            return Some(format!("{name} is carried by its lines, and none is on{apart}"));
        }
        let left = self.not_whole();
        let lines = match (self.typed, left.is_empty()) {
            (Some(x), true) => marked(x, self.carried_status()),
            (Some(x), false) => format!("{} so far, {}", marked(x, self.carried_status()), left.join(", ")),
            (None, _) => left.join(", "),
        };
        Some(format!("{name} is carried by its lines, {lines}{apart}{}", self.and_beside()))
    }

    /// What it has that keeps its lines from being set against its allowance whole ("a line with no price"); None where
    /// they can be.
    fn not_counted(&self) -> Option<&'static str> {
        if self.allowance.as_ref().is_none_or(|d| d.value.is_none()) {
            Some("no figure for its allowance")
        } else if self.live == 0 {
            Some(if self.beside.is_some() { "no line from its own size that is on" } else { "no line that is on" })
        } else if self.no_quantity > 0 {
            Some("a line with no quantity")
        } else if self.to_price > 0 {
            Some("a line with no price")
        } else if self.no_type > 0 {
            Some("a line with no cost type")
        } else {
            None
        }
    }

    /// What carries it, whichever does. None for a thing with no allowance.
    pub fn carry_said(&self) -> Option<String> {
        let bare = || match self.off {
            0 => format!("{}, with no line under it", self.stands_words()),
            1 => format!("{}; its 1 line is switched off", self.stands_words()),
            n => format!("{}; its {n} lines are switched off", self.stands_words()),
        };
        self.by_bid_said().or_else(|| self.not_new_said()).or_else(|| self.stands_said()).or_else(|| self.by_lines_said()).or_else(|| self.allowance_stands().then(bare))
    }
}

/// Money with the mark of how sure it is: "~$1,440.00".
pub fn marked(x: f64, status: Status) -> String {
    format!("{}{}", status.flag().trim_end(), money(x))
}

/// A total of money that says what it rests on and what it leaves out.
#[derive(Clone, Debug, PartialEq)]
pub struct MoneyTotal {
    /// The sum of what is included, to the cent. None when nothing is included: a sum
    /// over nothing is not $0.00.
    pub value: Option<f64>,
    /// The worst status among what is included.
    pub status: Status,
    /// How many elements are included.
    pub members: usize,
    /// How many dollars of it are from elements whose figure is Assumed.
    pub assumed: f64,
    /// How many dollars of it are from what is Unknown: a priced line on a thing nobody has said what it is. They are never in
    /// `assumed` (call 565).
    pub unknown: f64,
    /// The elements left out, each with why.
    pub left_out: Vec<(String, String)>,
}

impl MoneyTotal {
    /// What is said where a total has no figure: "none" where there is nothing in it, "no
    /// figure" where there is and none of it is priced. The one place that is decided
    /// (call 452, W7).
    pub fn no_figure(&self) -> &'static str {
        if self.left_out.is_empty() { "none" } else { "no figure" }
    }

    /// The lines that wait for a figure: "43 lines to price". None where none does.
    pub fn to_price_said(&self) -> Option<String> {
        (!self.left_out.is_empty()).then(|| format!("{} to price", so_many(self.left_out.len(), "line")))
    }

    /// Both in one cell: "none", or "no figure, 43 lines to price".
    pub fn no_figure_said(&self) -> String {
        [Some(self.no_figure().to_string()), self.to_price_said()].into_iter().flatten().collect::<Vec<_>>().join(", ")
    }
}

/// What the job comes to both ways, and the two set against each other.
#[derive(Clone, Debug)]
pub struct Pricing {
    /// Every element that has an allowance or a cost line, in the job's order.
    pub elements: Vec<PricedElement>,
    /// Over the elements whose allowance is in the price: the estimate's own total of them (call 480 point 9). Left out:
    /// those whose allowance has no figure.
    pub allowance: MoneyTotal,
    /// The allowances that are not in the price, each by its thing's name, what it comes to and why.
    pub allowance_not_carried: Vec<(String, Option<String>, &'static str)>,
    /// Over the elements whose detail is whole. Left out: those whose detail is not.
    pub detail: MoneyTotal,
    /// The allowance and the detail of the elements that have both figures, and only
    /// those: the like-for-like comparison.
    /// Each sum with its own status, then the worse of the two, then how many elements.
    pub both: Option<((f64, Status), (f64, Status), Status, usize)>,
    /// Elements that could carry a price (they have a figure to be bought by, or are
    /// bought by the each) and carry neither an allowance nor a cost line: how many of
    /// each kind.
    pub not_priced: Vec<(Kind, usize)>,
    /// A roof priced whole (it carries cost lines) with planes that are priced on their
    /// own as well, or with an edge that carries a line for what the whole roof buys
    /// along it (a hip cap: call 452, W5). The two assemblies name the
    /// same shingles differently ("Field shingles", "Asphalt shingles"), so it is the
    /// pricing both ways that is said, not a line's name (call 136).
    pub twice: Vec<RoofTwice>,
    /// An allowance and what else is in the price for the same thing: a roof's over its
    /// planes', a room's over its floor's (call 462, B2), each in its sentence.
    pub twice_allowances: Vec<String>,
    /// Lines worked from one length or one area under different words, each in its sentence:
    /// twice only if they are the same work, which the estimator knows (call 462, B2).
    pub same_measure: Vec<String>,
    /// Rooms whose walls' board is priced by the room's wall area, each with the walls
    /// round it that carry board of their own (call 146).
    pub board_twice: Vec<(String, Vec<String>)>,
    /// A lump line on a room (a plain number: "Cabinets" 1 EA) priced beside the lines of
    /// things set in that room in its division: both are in the price (call 162).
    pub lumps: Vec<LumpLine>,
}

/// What lines the price leaves out, one phrase in every view: "5 lines, no price", "1 line, no cost type", "3 lines, no price or cost
/// type" where some want the one and some the other. None where there is none.
fn left_words(no_price: usize, no_type: usize) -> Option<String> {
    match (no_price, no_type) {
        (0, 0) => None,
        (n, 0) => Some(no_price_said(n)),
        (0, n) => Some(format!("{}, no cost type", so_many(n, "line"))),
        (a, b) => Some(format!("{}, no price or cost type", so_many(a + b, "line"))),
    }
}

impl SheetLine {
    /// Why the price leaves this line out: it is in the work and at no allowance, and has no cost type or comes to no figure. None for a
    /// line that is in the price, and for one that waits for none (switched off, under an allowance, or of a quantity of 0). The ONE rule
    /// (contract 495N): both windows, their messages and what is written out count by it.
    pub fn left_out_why(&self) -> Option<&str> {
        match self.class {
            _ if !self.counts() => None,
            None => Some(NO_COST_TYPE),
            Some(_) => (self.amount.value.is_none() && !crate::lines::waits_for_none(&self.amount)).then_some(self.amount.note.as_str()),
        }
    }
}

const NO_COST_TYPE: &str = "the line has no cost type, so it is in no row of the recap";

impl Estimate {
    /// The lines the price leaves out, each with why, in the order of the sheet: the job cost's own list (`job_cost.left_out`) less its
    /// allowances.
    pub fn lines_left_out(&self) -> impl Iterator<Item = (&SheetLine, &str)> {
        self.lines.iter().filter_map(|l| l.left_out_why().map(|why| (l, why)))
    }

    /// How many, and what they want: "5 lines, no price". None where none is left out.
    pub fn lines_left_out_said(&self) -> Option<String> {
        let no_type = self.lines_left_out().filter(|(l, _)| l.class.is_none()).count();
        left_words(self.lines_left_out().count() - no_type, no_type)
    }

    /// What the price leaves out, for beside it, a phrase each: the lines, then the allowances ("1 allowance, no price").
    pub fn left_out_each_said(&self) -> Vec<String> {
        let allowances = self.allowances.left_out.len();
        self.lines_left_out_said().into_iter().chain((allowances > 0).then(|| format!("{}, no price", so_many(allowances, "allowance")))).collect()
    }

    /// The lines under an allowance that stands, and those an awarded bid carries, together (of a division, or of any other part): what they come to, which is in no total.
    pub fn under_allowance(&self, of: impl Fn(&SheetLine) -> bool) -> MoneyTotal {
        total_of(&self.lines.iter().filter(|l| (l.under_allowance || l.under_bid) && !l.off && of(l)).map(|l| (format!("{}: {:?}", l.path, l.description), &l.amount)).collect::<Vec<_>>())
    }

    /// How the sixteen divisions stand, in one line: "5 of 16 with work", and the line items in none of them: "9 line items have no
    /// division", alone where no division has work.
    pub fn divisions_said(&self) -> String {
        let with_work = self.divisions.iter().filter(|d| d.total.members > 0 || !d.total.left_out.is_empty()).count();
        let of_sixteen = format!("{with_work} of 16 with work");
        // Every line item in no division, priced or not (call 332, point 2).
        let none = match self.no_division.members + self.no_division.left_out.len() {
            0 => return self.under_allowance_said(|_| true).filter(|_| with_work == 0).unwrap_or(of_sixteen),
            1 => "1 line item has no division".to_string(),
            n => format!("{n} line items have no division"),
        };
        if with_work == 0 { none } else { format!("{of_sixteen}; {none}") }
    }

    /// How many of the sixteen have no line, priced or not: "12 divisions with no line". None where each has one. Which they are,
    /// the table by division says (contract 490E, call 490 point 11).
    pub fn empty_divisions_said(&self) -> Option<String> {
        let n = self.divisions.iter().filter(|d| d.total.members == 0 && d.total.left_out.is_empty()).count();
        (n > 0).then(|| format!("{} with no line", so_many(n, "division")))
    }

    /// The sixteen divisions together, to the cent: what the divisions that come to a
    /// figure add to (None where none does), no surer than the least sure of them, and
    /// how many lines the divisions leave out. Worked here and nowhere else: the
    /// command line and the workbook each added them up for themselves (M21-13).
    pub fn sixteen(&self) -> (Option<f64>, Status, usize) {
        let with: Vec<&DivisionTotal> = self.divisions.iter().filter(|d| d.total.value.is_some()).collect();
        let total = (!with.is_empty()).then(|| crate::lines::cents(with.iter().filter_map(|d| d.total.value).sum()));
        (total, with.iter().map(|d| d.total.status).max().unwrap_or(Status::Known), self.divisions.iter().map(|d| d.total.left_out.len()).sum())
    }
}

impl Pricing {
    /// Like for like, worked here and nowhere else: over the elements that have both,
    /// the detail less the allowances to the cent (over is above nought), and that as
    /// a percentage of the allowances (None where they add to nothing). Each window
    /// worked these out for itself before (R21-10, M21-13).
    pub fn like_for_like(&self) -> Option<(f64, Option<f64>)> {
        let ((allowance, _), (detail, _), _, _) = self.both?;
        let difference = crate::lines::cents(detail - allowance);
        Some((difference, (allowance != 0.0).then(|| difference / allowance * 100.0)))
    }
}

/// A count with its thing, said as a person says it: "1 line", "3 lines", "0 doors".
/// For a thing whose plural only adds an s.
/// Names as a sentence lists them: "plane 1", "plane 1 and plane 2", "plane 1, plane 2
/// and plane 4".
pub fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// Things by name and what they have: "wall 2 has a line with no price", "wall 1 and wall 2 have ..."; more than three are
/// counted: "5 have ...".
fn named_with(names: &[String], what: &str) -> String {
    match names.len() {
        1 => format!("{} has {what}", names[0]),
        2 | 3 => format!("{} have {what}", listed(names)),
        n => format!("{n} have {what}"),
    }
}

/// What a total leaves out, lines and allowances counted apart: "3 lines", "1 allowance", "1 line and 1 allowance".
fn lines_and_allowances(lines: usize, allowances: usize) -> String {
    match (lines, allowances) {
        (n, 0) => so_many(n, "line"),
        (0, n) => so_many(n, "allowance"),
        (l, a) => format!("{} and {}", so_many(l, "line"), so_many(a, "allowance")),
    }
}

pub fn so_many(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}

/// What the price leaves out, of the things that are drawn and are on no line of the estimate: "7 drawn, no line" (contract 490E,
/// call 490 point 9: "7 things not priced 5 lines not priced" did not say which was which).
pub fn no_line_said(n: usize) -> String {
    format!("{n} drawn, no line")
}

/// And of the lines it leaves out for want of a price: "5 lines, no price".
pub fn no_price_said(n: usize) -> String {
    format!("{}, no price", so_many(n, "line"))
}

/// Overhead or profit typed over 100 %: taken, and answered, since it is a slip (250
/// for 25) far more often than a markup, and the program does not know which
/// (J22A-19; J23-8: the command line took it without a word). And one typed over nothing
/// and under 1 %: 0.10 for 10 takes nearly all of it out of the price (call 452, W9).
pub fn markup_large_said(typed: &str) -> Option<String> {
    let x = typed.trim().trim_end_matches('%').trim().parse::<f64>().ok()?;
    if x > 100.0 {
        return Some(format!("That is more than what it is a percentage of. {}", meant_said(x)));
    }
    if x > 0.0 && x < 1.0 {
        let typed = typed.trim().trim_end_matches('%').trim();
        let is = if (x - 0.1).abs() < 1e-9 { "a tenth of one percent" } else { "less than one percent" };
        let meant = num((x * 1e6).round() / 1e4);
        return Some(format!("{typed} % is {is}. If {meant} % was meant, enter {meant}."));
    }
    // 100 typed for 10 doubles a bid and was taken without a word (J27A-19).
    (x >= 50.0).then(|| format!("That is a large markup. {}", meant_said(x)))
}

/// What to enter for a markup typed ten times too large, and in place of what (contract 490S point 5).
fn meant_said(typed: f64) -> String {
    let meant = num(typed / 10.0);
    format!("If {meant} % was meant, enter {meant} in place of {}.", num(typed))
}

/// What was priced on the things a step took out of the job, in the one sentence that
/// is said as they go: the cost lines that went with them, what those came to, and
/// how many had no figure. `before` is the estimate as it stood before the step. None
/// when nothing priced went. A priced wall was deleted with "Deleted wall 1." and the
/// price fell by what was on it without a word (J22A-17).
pub fn went_with_said(before: &Estimate, job: &mut Job) -> Option<String> {
    gone_said(before, job, false)
}

/// The same for cost lines taken off a thing that stays: an assembly changed for
/// another takes off the lines the new one does not have, and their dollars with
/// them (J23-5).
pub fn came_off_said(before: &Estimate, job: &mut Job) -> Option<String> {
    gone_said(before, job, true)
}

/// A name or a sentence with its first letter a capital, whatever letter it is: "Écurie" as
/// well as "Wall 1" (the first BYTE of a name was cut off here, and a name beginning with a
/// letter of two bytes stopped the program: call 462 point 6).
pub fn first_capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The lines of a thing that would be in no total if they carried it, each with what it has not: `"Trim" has no price`.
/// The trouble is the price where the line has a quantity and comes to nothing, and the figure where it has none.
fn lines_in_no_total(live: &[&SheetLine]) -> Vec<String> {
    live.iter()
        .filter_map(|l| {
            let no_amount = l.amount.value.is_none() && !crate::lines::waits_for_none(&l.amount);
            let what = if l.priced.value.is_some() { "price" } else { "figure" };
            match (no_amount, l.class.is_none()) {
                (false, false) => None,
                (true, false) => Some(format!("{:?} has no {what}", l.description)),
                (false, true) => Some(format!("{:?} has no cost type", l.description)),
                (true, true) => Some(format!("{:?} has no {what} and no cost type", l.description)),
            }
        })
        .collect()
}

/// Whether the lines of a thing can carry it (call 462 point 2): every line of it that is on
/// would be in the total. Refused by name otherwise, so that money never leaves the price in
/// silence.
pub fn lines_can_carry(job: &mut Job, path: &str) -> Result<(), String> {
    let est = estimate(job);
    // Those that would carry it: a line it does not stand in for is in the price as it is, and carries nothing of it (call 539).
    let on: Vec<&SheetLine> = est.lines.iter().filter(|l| l.path == path && !l.off).collect();
    let live: Vec<&SheetLine> = on.iter().copied().filter(|l| l.for_allowance).collect();
    let name = job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| path.to_string());
    if live.is_empty() {
        let none = if on.is_empty() { "no line that is on" } else { "no line worked from its own size that is on" };
        return Err(format!("{name} has {none}: nothing would carry it. It stays at its allowance"));
    }
    let out = lines_in_no_total(&live);
    if out.is_empty() { Ok(()) } else { Err(format!("{name}'s lines cannot carry it yet, as {} would be in no total: {}. It stays at its allowance", if out.len() == 1 { "a line" } else { "lines" }, out.join("; "))) }
}

/// Each thing that has an allowance, with its lines and which of them are off: what is set
/// against the same after a change, to say what carries what the change touched.
pub fn carry_states(job: &mut Job) -> Vec<(PricedElement, Vec<(String, bool)>)> {
    let elements = pricing(job).elements;
    elements
        .into_iter()
        .filter(|e| e.carry.is_some())
        .map(|e| {
            let lines = job.find(&e.path).and_then(|x| job.world.get::<Cost>(x)).map(|c| c.lines.iter().map(|l| (l.description.clone(), l.off)).collect()).unwrap_or_default();
            (e, lines)
        })
        .collect()
}

/// The things whose allowance or whose lines under it a change touched: what each is
/// carried at, what its lines come to or how many there are is not what it was (call 462
/// point 1). The words for each are its `carry_said`.
pub fn carry_changed(before: &[(PricedElement, Vec<(String, bool)>)], after: Vec<(PricedElement, Vec<(String, bool)>)>) -> Vec<PricedElement> {
    let as_it_was = |now: &(PricedElement, Vec<(String, bool)>)| before.iter().find(|was| was.0.path == now.0.path).is_some_and(|was| was.0.carry_said() == now.0.carry_said() && was.1 == now.1);
    after.into_iter().filter(|now| !as_it_was(now)).map(|now| now.0).collect()
}

/// What `carry_kind` did.
#[derive(Clone, Debug)]
pub struct KindCarried {
    pub kind: Kind,
    pub carry: Carry,
    /// The things that are carried the other way now, by path, in the job's order.
    pub changed: Vec<String>,
    /// Those left as they were: already carried so, with no line that is on (by name), with no allowance.
    pub already: usize,
    pub no_line: Vec<String>,
    /// Rooms whose every line that is on has a quantity of its own, by name: none would carry the room.
    pub own_only: Vec<String>,
    pub no_allowance: usize,
}

impl KindCarried {
    /// "2 walls now carried by their lines; 2 left as they were: wall 3 has no line that is on, 1 with no allowance".
    pub fn said(&self) -> String {
        let n = self.changed.len();
        let by = match (self.carry, n) {
            (Carry::Lines, 1) => "its lines",
            (Carry::Lines, _) => "their lines",
            (Carry::Allowance, 1) => "its allowance",
            (Carry::Allowance, _) => "their allowances",
        };
        let now = if n == 0 { format!("no {} changed", self.kind.said()) } else { format!("{} now carried by {by}", self.kind.so_many(n)) };
        let left = self.already + self.no_line.len() + self.own_only.len() + self.no_allowance;
        if left == 0 {
            return now;
        }
        let counted = |n: usize, why: &str| (n > 0).then(|| format!("{n} {why}"));
        let no_line = (!self.no_line.is_empty()).then(|| named_with(&self.no_line, "no line that is on"));
        let own_only = (!self.own_only.is_empty()).then(|| named_with(&self.own_only, "no line from its own size that is on"));
        let why: Vec<String> = [counted(self.already, "already so"), no_line, own_only, counted(self.no_allowance, "with no allowance")].into_iter().flatten().collect();
        format!("{now}; {left} left as {}: {}", if left == 1 { "it was" } else { "they were" }, why.join(", "))
    }
}

/// Every thing of one kind carried by its lines, or by its allowance: each by the one-thing change (`Job::set`, "carry"),
/// all of them or none. One whose lines would not all be in the total refuses the whole, by name; one with no line that is
/// on, no allowance, or carried so already is left as it is and counted.
pub fn carry_kind(job: &mut Job, kind: Kind, carry: Carry) -> Result<KindCarried, String> {
    let of_kind = |job: &Job, kind: Kind| job.order.iter().filter(|&&e| job.world.get::<Kind>(e) == Some(&kind)).count();
    if kind.allowance_by().is_none() {
        let mut takes: Vec<String> = Vec::new();
        for kind in job.order.iter().filter_map(|&e| job.world.get::<Kind>(e)).filter(|k| k.allowance_by().is_some()) {
            if !takes.contains(&kind.plural()) {
                takes.push(kind.plural());
            }
        }
        let these = if takes.is_empty() { String::new() } else { format!(": in this job {} do", listed(&takes)) };
        return Err(format!("{} takes no allowance{these}", kind.a()));
    }
    job.derive();
    let all = of_kind(job, kind);
    if all == 0 {
        return Err(format!("this job has no {}", kind.said()));
    }
    let its: Vec<PricedElement> = priced_elements(job).into_iter().filter(|e| e.kind == kind && e.carry.is_some()).collect();
    if its.is_empty() {
        return Err(format!("no {} in this job has an allowance", kind.said()));
    }
    let mut done = KindCarried { kind, carry, changed: Vec::new(), already: 0, no_line: Vec::new(), own_only: Vec::new(), no_allowance: all - its.len() };
    let mut cannot = Vec::new();
    for e in &its {
        if e.carry == Some(carry) {
            done.already += 1;
        } else if carry == Carry::Lines && e.live == 0 {
            if e.beside.is_some() { &mut done.own_only } else { &mut done.no_line }.push(e.name.clone());
        } else {
            if carry == Carry::Lines {
                if let Err(why) = lines_can_carry(job, &e.path) {
                    cannot.push((e, why));
                }
            }
            done.changed.push(e.path.clone());
        }
    }
    match cannot.as_slice() {
        [] => {}
        [(_, why)] => return Err(format!("no {} changed. {why}", kind.said())),
        // Several: the sentence once, then each by name with what its lines have not.
        many => {
            let est = estimate(job);
            let each: Vec<String> = many.iter().map(|(e, _)| format!("  {}: {}", e.name, lines_in_no_total(&est.lines.iter().filter(|l| l.path == e.path && !l.off && l.for_allowance).collect::<Vec<_>>()).join("; "))).collect();
            return Err(format!("no {} changed: the lines of {} cannot carry them yet, as these would be in no total. They stay at their allowances:\n{}", kind.said(), kind.so_many(many.len()), each.join("\n")));
        }
    }
    let word = if carry == Carry::Lines { "lines" } else { "allowance" };
    for path in &done.changed {
        job.set(path, "carry", Some(word), Status::Known, "")?;
    }
    job.derive();
    Ok(done)
}

/// After any change: each thing whose allowance was carried in the price before and
/// is not now, though the thing is still there (its lines carry it, by the estimator's
/// choice: call 462). A price that falls by an allowance says so (J27A-28, call
/// 126). `before` is what was carried: each thing's path, name and what it came to.
pub fn allowance_dropped_said(before: &[(String, String, Option<f64>)], job: &mut Job) -> Option<String> {
    let est = estimate(job);
    let now: Vec<String> = est.allowance_on.into_iter().map(|(path, _, _)| path).collect();
    let said: Vec<String> = before
        .iter()
        .filter(|(path, _, _)| !now.contains(path) && job.find(path).is_some())
        .map(|(path, name, value)| {
            if let Some((_, _, said)) = est.allowances_out.iter().find(|out| out.0 == *path) {
                return format!("{}.", first_capital(said));
            }
            let name = first_capital(name);
            match value {
                Some(x) => format!("{name}'s allowance of {} is no longer carried in the price: it is priced by its line items now.", money(*x)),
                None => format!("{name}'s allowance is no longer carried in the price: it is priced by its line items now."),
            }
        })
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}

/// What is carried as an allowance now, as `allowance_dropped_said` takes it.
pub fn carried_now(job: &mut Job) -> Vec<(String, String, Option<f64>)> {
    estimate(job).allowance_on.into_iter().map(|(path, name, d)| (path, name, d.value)).collect()
}

/// After a roof change that dropped a priced plane: what the job cost was and is. The
/// planes that stay change size when one goes, and what is priced on them changes
/// with it: a hip made a gable drops a plane's dollars and the two planes beside it
/// take nearly all of them back. "$71.55 is out of the job cost" is true of what went
/// and is not the whole of it. None when either job cost has no figure.
pub fn job_cost_was_and_is_said(before: &Estimate, job: &mut Job) -> Option<String> {
    let (was, is) = (before.job_cost.value?, estimate(job).job_cost.value?);
    // Where they took all of it back, the one figure is said once, and why (contract 490S point 9).
    if (was - is).abs() < 0.005 {
        return Some(format!("The planes that stay took it back: the job cost is ${}, as it was.", figure(is, 2)));
    }
    Some(format!("The planes that stay changed with it: the job cost was ${} and is ${}.", figure(was, 2), figure(is, 2)))
}

/// After a roof change that dropped nothing (a pitch made steeper, an eave moved): what
/// the job cost was and is, when what is priced on the roof moved it. None when it did
/// not move, or when either has no figure.
pub fn job_cost_moved_said(before: &Estimate, job: &mut Job) -> Option<String> {
    let (was, is) = (before.job_cost.value?, estimate(job).job_cost.value?);
    ((was - is).abs() >= 0.005).then(|| format!("What is priced on the roof changed with it: the job cost was {} and is {}.", money(was), money(is)))
}

/// What a change to a solved roof did to what is priced on it, a sentence each (call 480 point 4): the allowance or the
/// lines that went with a plane, by its name, with the dollars; what the job cost was and is; and each plane the change
/// made (`added`) that nothing prices while the roof's others are priced. Nothing where none of it moved.
pub fn roof_changed_said(before: &Estimate, added: &[String], job: &mut Job) -> Vec<String> {
    let mut out = Vec::new();
    let gone: Vec<String> = before.allowance_on.iter().filter(|(path, _, _)| job.find(path).is_none()).map(|(_, name, _)| name.clone()).collect();
    match went_with_said(before, job) {
        Some(went) => {
            out.push(match gone.as_slice() {
                [] => went,
                [one] => went.replacen("its allowance went", &format!("{one}'s allowance went"), 1).replacen("an allowance", &format!("{one}'s allowance"), 1),
                many => went.replacen(&format!("{} went with it", so_many(many.len(), "allowance")), &format!("the allowances of {} went with them", listed(many)), 1),
            });
            // And what the planes that stay did to it (call 103).
            out.extend(job_cost_was_and_is_said(before, job));
        }
        None => out.extend(job_cost_moved_said(before, job)),
    }
    let bare = not_priced_paths(job);
    let priced: Vec<String> = before.allowance_on.iter().map(|a| a.0.clone()).chain(before.lines.iter().map(|l| l.path.clone())).collect();
    for path in added.iter().filter(|p| bare.contains(p)) {
        let Some(node) = job.find(path).filter(|e| job.world.get::<Kind>(*e) == Some(&Kind::RoofPlane)).and_then(|e| job.world.get::<Node>(e)).cloned() else { continue };
        // Said where a plane of the roof is priced, or one that went was: a roof nothing is priced on has nothing to miss.
        let others = priced.iter().any(|p| match job.find(p) {
            Some(e) => job.world.get::<Kind>(e).is_some_and(|k| k.is_area()) && job.world.get::<Node>(e).is_some_and(|n| n.parent == node.parent),
            None => true,
        });
        if others {
            out.push(format!("{} is new, and nothing is priced on it.", node.name));
        }
    }
    out
}

/// The lines an assembly changed for another brought in, and what those came to in the job cost: "1 cost line came in:
/// $1,800.00 is in the job cost." (call 480 point 11). None when none came.
pub fn came_in_said(before: &Estimate, job: &mut Job, path: &str) -> Option<String> {
    let after = estimate(job);
    let came: Vec<&SheetLine> = after.lines.iter().filter(|l| l.path == path && !before.lines.iter().any(|b| b.path == l.path && b.description == l.description)).collect();
    if came.is_empty() {
        return None;
    }
    let priced: Vec<(f64, Status)> = came.iter().filter(|l| l.in_the_price()).filter_map(|l| l.amount.value.map(|x| (x, l.amount.status))).collect();
    let what = format!("{} came in", so_many(came.len(), "line item"));
    if priced.is_empty() {
        return Some(if came.iter().all(|l| l.under_allowance) { format!("{what}, in no total: its allowance stands.") } else { format!("{what}, and nothing of {} is in the job cost yet.", if came.len() == 1 { "it" } else { "them" }) });
    }
    let sum = marked(crate::lines::cents(priced.iter().map(|p| p.0).sum()), priced.iter().map(|p| p.1).max().unwrap_or(Status::Known));
    let waits = came.iter().filter(|l| l.counts()).count() - priced.len();
    Some(format!("{what}: {sum} is in the job cost{}.", if waits > 0 { format!(" ({waits} still to price)") } else { String::new() }))
}

/// What prices a thing whose allowance is taken off and that no line of its own prices: its roof, where the roof is at an
/// allowance or a line of it buys it (call 480 point 11). None where nothing does.
pub fn priced_by_its_roof(job: &mut Job, path: &str) -> Option<String> {
    let e = job.find(path)?;
    let kind = *job.world.get::<Kind>(e)?;
    let roof = job.world.get::<Node>(e)?.parent.clone().and_then(|p| job.find(&p)).filter(|r| job.world.get::<Kind>(*r) == Some(&Kind::Roof))?;
    if !could_be_priced(kind) || !nothing_priced_on(&job.world, e) || not_priced_things(job).iter().any(|x| x.0 == e) {
        return None;
    }
    let name = job.world.get::<Node>(roof).map(|n| n.name.clone())?;
    Some(if job.world.get::<Allowance>(roof).is_some_and(|a| a.carry == Carry::Allowance) { format!("{name}'s allowance prices it") } else { format!("{name}'s lines price it") })
}

/// After a thing is removed: what the job cost was and is, where that is not what
/// `went_with_said` says left with it, since what stays changed too (a door taken out of a
/// wall at an allowance makes the wall larger). None where the two are the same, or a job
/// cost has no figure.
pub fn went_and_moved_said(before: &Estimate, job: &mut Job) -> Option<String> {
    let after = estimate(job);
    let (was, is) = (before.job_cost.value?, after.job_cost.value?);
    let (_, _, priced, allowances) = what_went(before, &after, job);
    let went: f64 = priced.iter().chain(&allowances).sum();
    ((was - is - went).abs() >= 0.005).then(|| format!("what stays changed with it: the job cost was {} and is {}.", money(was), money(is)))
}

/// What the estimate had that is gone: the lines, how many of them were in the price, what
/// those came to, and what the allowances of the things that are gone came to where they stood.
fn what_went<'a>(before: &'a Estimate, after: &Estimate, job: &mut Job) -> (Vec<&'a SheetLine>, usize, Vec<f64>, Vec<f64>) {
    let now: std::collections::BTreeSet<(&str, &str)> = after.lines.iter().map(|l| (l.path.as_str(), l.description.as_str())).collect();
    let gone: Vec<&SheetLine> = before.lines.iter().filter(|l| !now.contains(&(l.path.as_str(), l.description.as_str()))).collect();
    let live = gone.iter().filter(|l| l.counts()).count();
    let priced = gone.iter().filter(|l| l.in_the_price()).filter_map(|l| l.amount.value).collect();
    let allowances = before.allowance_on.iter().filter(|(path, _, _)| job.find(path).is_none()).filter_map(|(_, _, d)| d.value).collect();
    (gone, live, priced, allowances)
}

fn gone_said(before: &Estimate, job: &mut Job, came_off: bool) -> Option<String> {
    let after = estimate(job);
    // Every allowance that stood on a thing that is gone is out of the job cost with it,
    // whether or not the thing had lines (call 462 point 7).
    let (gone, live, priced, allowance) = what_went(before, &after, job);
    if gone.is_empty() {
        let n = allowance.len();
        let left = money(crate::lines::cents(allowance.iter().sum()));
        return (n > 0).then(|| format!("{} went with it: {left} is out of the job cost.", if n == 1 { "its allowance".to_string() } else { so_many(n, "allowance") }));
    }
    // A line with a figure and no cost type was in no total: its dollars did not leave the job cost.
    let no_type = gone.iter().filter(|l| l.counts() && l.class.is_none() && l.amount.value.is_some()).count();
    let waiting = live - priced.len() - no_type;
    let off = gone.iter().filter(|l| l.off).count();
    // Lines under an allowance that stood were in no total: what is out of the job cost
    // is the allowance, where its thing went with them (call 452, W1).
    let under = gone.len() - live - off;
    let went = if came_off {
        format!("{} came off", so_many(gone.len(), "line item"))
    } else {
        format!("{} went with {}", so_many(gone.len(), "line item"), if gone.iter().any(|l| l.path != gone[0].path) { "them" } else { "it" })
    };
    let mut said = if !priced.is_empty() || !allowance.is_empty() {
        let stood = match allowance.len() {
            0 => String::new(),
            1 if under > 0 => ", and the allowance that stood for them".to_string(),
            1 => ", and an allowance".to_string(),
            n => format!(", and {}", so_many(n, "allowance")),
        };
        format!("{went}{stood}: ${} is out of the job cost", figure(crate::lines::cents(priced.iter().chain(&allowance).sum()), 2))
    } else if under > 0 {
        format!("{went}; an allowance stood for {}, so no line's figure was in the job cost", if gone.len() == 1 { "it" } else { "them" })
    } else if no_type > 0 {
        format!("{went}; none of them was in the price, so it is as it was")
    } else {
        format!("{went}; none of them had come to a figure, so the price is as it was")
    };
    // What else is true of them, in one bracket.
    let mut also = Vec::new();
    if !priced.is_empty() && waiting > 0 {
        also.push(format!("{} had no price yet", if waiting == 1 { "1 of them".to_string() } else { format!("{waiting} of them") }));
    }
    if off > 0 {
        also.push(format!("{} switched off, and in no total", if off == 1 { "1 was".to_string() } else { format!("{off} were") }));
    }
    if no_type > 0 {
        also.push(format!("{no_type} had no cost type, and {} in no total", if no_type == 1 { "was" } else { "were" }));
    }
    if !also.is_empty() {
        said.push_str(&format!(" ({})", also.join("; ")));
    }
    Some(format!("{said}."))
}

/// What is built and has nothing priced on it, in the one sentence every view says it
/// with: "3 with no line items (2 doors, 1 window)". None when everything that could be priced is.
pub fn not_priced_said(not_priced: &[(Kind, usize)]) -> Option<String> {
    if not_priced.is_empty() {
        return None;
    }
    let n: usize = not_priced.iter().map(|x| x.1).sum();
    let kinds: Vec<String> = not_priced.iter().map(|(k, n)| k.so_many(*n)).collect();
    Some(format!("{n} with no line items ({})", kinds.join(", ")))
}

/// More things than this with nothing priced on them are counted by kind alone.
const MOST_NAMED: usize = 10;

/// `not_priced_said`, with each of them named where they are few: "1 with no line items (1 wall): wall 12 [wall-0031]" (538E).
pub fn not_priced_named_said(job: &mut Job) -> Option<String> {
    let said = not_priced_said(&pricing(job).not_priced)?;
    let paths = not_priced_paths(job);
    if paths.is_empty() || paths.len() > MOST_NAMED {
        return Some(said);
    }
    let names: Vec<String> = paths.iter().map(|p| job.find(p).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).filter(|n| !n.is_empty() && n != p).map_or_else(|| p.clone(), |n| format!("{n} [{p}]"))).collect();
    Some(format!("{said}: {}", listed(&names)))
}

impl SheetLine {
    /// How many decimal places what is priced on this line is shown to: two, unless
    /// at two it would not multiply by the line's price to its amount on a
    /// calculator, and then the four it is held to (J17A-9, J22A-8). Hours are shown
    /// to `hours` places: four where they are added up, two as a time sheet has them.
    /// The command line worked this out for itself and the window showed two always.
    pub fn priced_places(&self, hours: usize) -> usize {
        let Some(x) = self.priced.value else { return 2 };
        if self.priced.unit == crate::HOURS {
            return hours;
        }
        match (self.unit_cost.as_ref().and_then(|v| v.value), self.amount.value) {
            (Some(p), Some(a)) if (crate::lines::cents((x * 100.0).round() / 100.0 * p) - a).abs() > 0.004 => 4,
            _ => 2,
        }
    }
}

impl Pricing {
    /// Each allowance that stands over cost lines, named, in the job's order
    /// (`PricedElement::stands_said`).
    pub fn allowances_standing_said(&self) -> Vec<String> {
        self.elements.iter().filter_map(|e| e.stands_said()).collect()
    }

    /// Each thing with an allowance that its lines carry, with the difference, in the job's
    /// order (`PricedElement::by_lines_said`).
    pub fn carried_by_lines_said(&self) -> Vec<String> {
        self.elements.iter().filter_map(|e| e.by_lines_said()).collect()
    }

    /// Those things in one line: what their allowances come to, what their lines come to, and how far apart the two are:
    /// "carried by lines, in all: allowances $6,120.00, in no total; lines $1,980.00; $4,140.00 under". A thing whose
    /// difference is not worked is in none of the three, and is named with why it is not counted. None where no thing is carried by its lines.
    pub fn carried_in_all_said(&self) -> Option<String> {
        let by_lines: Vec<&PricedElement> = self.elements.iter().filter(|e| e.carry == Some(Carry::Lines) && e.by_bid == 0).collect();
        if by_lines.is_empty() {
            return None;
        }
        let mut worked: Vec<(&Derived, f64, Status)> = Vec::new();
        let mut not_counted: Vec<(&'static str, Vec<String>)> = Vec::new();
        for e in by_lines {
            match (e.not_counted(), &e.allowance, e.typed) {
                (None, Some(allowance), Some(lines)) => worked.push((allowance, lines, e.lines_status)),
                (why, _, _) => {
                    let why = why.unwrap_or("no figure for its lines");
                    match not_counted.iter_mut().find(|n| n.0 == why) {
                        Some(n) => n.1.push(e.name.clone()),
                        None => not_counted.push((why, vec![e.name.clone()])),
                    }
                }
            }
        }
        let mut parts = Vec::new();
        if !worked.is_empty() {
            let allowances = crate::lines::cents(worked.iter().filter_map(|w| w.0.value).sum());
            let lines = crate::lines::cents(worked.iter().map(|w| w.1).sum());
            let of_allowances = worked.iter().map(|w| w.0.status).max().unwrap_or(Status::Unknown);
            let of_lines = worked.iter().map(|w| w.2).max().unwrap_or(Status::Unknown);
            parts.push(format!("allowance{} {}, in no total", if worked.len() == 1 { "" } else { "s" }, marked(allowances, of_allowances)));
            parts.push(format!("lines {}", marked(lines, of_lines)));
            let apart = crate::lines::cents(lines - allowances);
            parts.push(if apart == 0.0 { "the same".to_string() } else { format!("{} {}", marked(apart.abs(), of_allowances.max(of_lines)), if apart > 0.0 { "over" } else { "under" }) });
        }
        let n: usize = not_counted.iter().map(|x| x.1.len()).sum();
        if n > 0 {
            parts.push(format!("{n} not counted: {}", not_counted.iter().map(|(what, names)| named_with(names, what)).collect::<Vec<_>>().join(", ")));
        }
        Some(format!("carried by lines, in all: {}", parts.join("; ")))
    }

    /// What is priced by an allowance and by no cost line: how many things whose allowance has a figure, and what
    /// those come to, to the cent. One with no figure is left out of the price, by name, and is not counted here. Each is carried in the
    /// job cost and the price as an allowance (call 114).
    pub fn allowances_alone(&self) -> Option<(usize, Option<f64>)> {
        let figures: Vec<f64> = self.elements.iter().filter(|e| e.allowance_in_the_price() && e.live == 0 && e.beside.is_none()).filter_map(|e| e.allowance.as_ref()?.value).collect();
        (!figures.is_empty()).then(|| (figures.len(), Some(crate::lines::cents(figures.iter().sum()))))
    }

    /// The same, in the one sentence every view says it with. None when nothing is
    /// priced by an allowance alone. (J22A-10: $8,580 of allowance on a room was in
    /// no line and no total of the price, the room was no longer counted as not
    /// priced, and the screen the price is read on said nothing.)
    pub fn allowances_alone_said(&self) -> Option<String> {
        let (n, sum) = self.allowances_alone()?;
        let money = sum.map(money).unwrap_or_else(|| "no figure".to_string());
        Some(format!("{n} thing{} priced by an allowance and no line item ({money}): {} carried in the job cost and the price as {}, and noted as such, until lines carry {}", if n == 1 { " is" } else { "s are" }, if n == 1 { "it is" } else { "they are" }, if n == 1 { "an allowance" } else { "allowances" }, if n == 1 { "it" } else { "them" }))
    }
}

fn money_total(parts: &[(&PricedElement, &Derived)]) -> MoneyTotal {
    let included: Vec<&(&PricedElement, &Derived)> = parts.iter().filter(|(_, d)| d.value.is_some()).collect();
    let left_out = parts.iter().filter(|(_, d)| d.value.is_none() && !crate::lines::waits_for_none(d)).map(|(e, d)| (e.path.clone(), d.note.clone())).collect();
    let cents = crate::lines::cents;
    finish_total(MoneyTotal {
        value: if included.is_empty() { None } else { Some(cents(included.iter().filter_map(|(_, d)| d.value).sum())) },
        status: included.iter().map(|(_, d)| d.status).max().unwrap_or(Status::Unknown),
        members: included.len(),
        assumed: cents(included.iter().filter(|(_, d)| d.status == Status::Assumed).filter_map(|(_, d)| d.value).sum()),
        unknown: cents(included.iter().filter(|(_, d)| d.status == Status::Unknown).filter_map(|(_, d)| d.value).sum()),
        left_out,
    })
}

/// The two things every total of money is held to. A total that leaves something out is
/// never shown as Known: it is the sum of what is in it, and reads as that. And a total
/// too large to hold to the cent is not given.
fn finish_total(mut t: MoneyTotal) -> MoneyTotal {
    if t.value.is_some_and(|v| v.abs() > crate::lines::MAX_DOLLARS) {
        t.value = None;
        t.left_out.insert(0, ("the total".into(), "it comes to more than can be held to the cent".into()));
    }
    if t.value.is_some() && !t.left_out.is_empty() {
        t.status = t.status.max(Status::Assumed);
    }
    t
}

/// Whether nothing is priced on a thing that could be: no cost line, no allowance, and not existing to remain (which is
/// not bought: nothing is owed on it, call 148). The ONE rule `pricing` counts what is "not priced at all" by, and a level's
/// set-down count by (contract 205M).
pub fn nothing_priced_on(w: &bevy_ecs::world::World, e: bevy_ecs::entity::Entity) -> bool {
    let has_lines = w.get::<Cost>(e).is_some_and(|c| !c.lines.is_empty());
    w.get::<Allowance>(e).is_none() && !has_lines && !w.get::<Work>(e).is_some_and(|x| x.status.value == Some(WorkStatus::Existing))
}

/// Whether a thing of this kind could carry a price: it has a figure to be bought by, or is bought by the each.
/// A roof is counted by its planes and its edges, not as one more thing beside them.
fn could_be_priced(kind: Kind) -> bool {
    (kind != Kind::Roof && kind.priced_by().is_some()) || matches!(kind, Kind::Door | Kind::Window | Kind::Opening | Kind::Fitting | Kind::Fixture | Kind::Furnishing | Kind::Equipment)
}

/// The word a thing is shown by. An opening with no leaf is a "cased opening" where casing is priced on it (a line that is on,
/// in the work, and names `casing_length` or says casing) and an "opening" where it is not; anything else is its kind's word.
pub fn kind_word(w: &bevy_ecs::world::World, e: bevy_ecs::entity::Entity, kind: Kind) -> &'static str {
    if kind != Kind::Opening {
        return kind.said();
    }
    let cased = w.get::<Cost>(e).is_some_and(|c| {
        c.lines.iter().any(|l| !l.off && !crate::finish::not_in_the_work(&l.description) && (names_any(l, &[crate::trim::CASING_LENGTH]) || l.description.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| w == "casing" || w == "cased")))
    });
    if cased {
        "cased opening"
    } else {
        "opening"
    }
}

/// The word the thing at `path` is shown by (`kind_word`). None where the job has no such thing.
pub fn called(job: &mut Job, path: &str) -> Option<&'static str> {
    let e = job.find(path)?;
    Some(kind_word(&job.world, e, *job.world.get::<Kind>(e)?))
}

/// Whether a cost line names one of these figures of its thing.
fn names_any(line: &CostLine, figures: &[&str]) -> bool {
    crate::formula::parse(&line.quantity).is_ok_and(|x| crate::formula::names(&x).iter().any(|n| figures.contains(&n.as_str())))
}

/// Every thing of the job that could be priced and has nothing priced on it, in the job's
/// order. The one list `pricing` counts, `not_priced_groups` groups and `not_priced_paths`
/// names. What a roof's own lines buy is not among them (call 452, W5): its planes where a line
/// of it that is on is worked from its area, and its eaves, rakes, hips, valleys, ridges or
/// headwalls where one is worked from their length (call 462, B3). A roof carried at an
/// allowance is priced whole by it, edges and all.
pub(crate) fn not_priced_things(job: &Job) -> Vec<(bevy_ecs::entity::Entity, Kind)> {
    let w = &job.world;
    let carried: std::collections::HashSet<String> = priced_elements(job).into_iter().filter(|el| el.kind == Kind::Roof && el.allowance_stands()).map(|el| el.path).collect();
    let lines: std::collections::HashMap<&str, &[CostLine]> = job.order.iter().filter(|&&e| w.get::<Kind>(e) == Some(&Kind::Roof)).filter_map(|&e| Some((w.get::<Node>(e)?.path.as_str(), w.get::<Cost>(e)?.lines.as_slice()))).collect();
    let bought = |kind: Kind, roof: &str| {
        let on_a_roof = kind.is_area() || twice::length_on_the_roof(kind).is_some();
        on_a_roof && (carried.contains(roof) || lines.get(roof).is_some_and(|c| c.iter().any(|l| !l.off && twice::covers(l, kind))))
    };
    job.order
        .iter()
        .filter_map(|&e| {
            let (node, kind) = (w.get::<Node>(e)?, w.get::<Kind>(e).copied()?);
            (nothing_priced_on(w, e) && could_be_priced(kind) && !node.parent.as_deref().is_some_and(|p| bought(kind, p))).then_some((e, kind))
        })
        .collect()
}

/// One group of the things nothing is priced on (call 374): a kind that has types, by its type; a kind with none, by its kind.
#[derive(Clone, Debug, PartialEq)]
pub struct NotPricedGroup {
    pub kind: Kind,
    /// The type's path and name, for a wall, strip footing, door, window or floor that names a type of the job.
    pub type_path: Option<String>,
    pub type_name: Option<String>,
    /// How many things are in the group.
    pub count: usize,
    /// What the type or the kind is already priced as, where it says.
    pub rule: Option<String>,
    /// Whether a rule can price the group: a type of the job, or a kind priced by kind.
    pub can_rule: bool,
}

/// The things `pricing` counts as not priced, grouped by type where the kind has types and by kind where it has none, in the
/// order each group first appears in the job. The counts add up to `not_priced_said`'s, kind by kind (call 374).
pub fn not_priced_groups(job: &mut Job) -> Vec<NotPricedGroup> {
    let things = not_priced_things(job);
    let root = job.root();
    let by_kind_rules: Option<PricedAs> = job.world.get::<PricedAs>(root).cloned();
    let mut out: Vec<NotPricedGroup> = Vec::new();
    for (e, kind) in things {
        let w = &job.world;
        let typed = matches!(kind, Kind::Wall | Kind::Footing | Kind::Door | Kind::Window | Kind::Opening | Kind::Floor);
        let named: Option<Option<String>> = if typed {
            Some(w.get::<crate::Wall>(e).map(|x| x.type_name.value.clone()).or_else(|| w.get::<crate::Opening>(e).map(|x| x.type_name.value.clone())).or_else(|| w.get::<crate::Floor>(e).map(|x| x.type_name.value.clone())).flatten())
        } else {
            None
        };
        // The type, where the thing names one that the job has.
        let found: Option<(String, String)> = named.flatten().and_then(|t| job.find(&t)).and_then(|te| {
            let w = &job.world;
            (w.get::<crate::WallType>(te).is_some() || w.get::<crate::FloorType>(te).is_some() || w.get::<crate::OpeningType>(te).is_some()).then(|| w.get::<Node>(te).map(|n| (n.path.clone(), n.name.clone()))).flatten()
        });
        let at = out.iter().position(|g| g.kind == kind && g.type_path == found.as_ref().map(|f| f.0.clone()));
        match at {
            Some(i) => out[i].count += 1,
            None => {
                let (rule, can_rule) = match &found {
                    Some((path, _)) => (crate::editing::type_rule_said(job, path), true),
                    None if priced_by_kind(kind) => (by_kind_rules.as_ref().and_then(|p| p.of(kind)).map(str::to_string), true),
                    None => (None, false),
                };
                out.push(NotPricedGroup { kind, type_path: found.as_ref().map(|f| f.0.clone()), type_name: found.map(|f| f.1), count: 1, rule, can_rule });
            }
        }
    }
    // A kind's groups stand together, the kinds in the order they first come (the sentence's order): a wall of a second type
    // drawn after the roof is listed with the walls (call 376).
    let first: Vec<Kind> = out.iter().map(|g| g.kind).collect();
    out.sort_by_key(|g| first.iter().position(|k| *k == g.kind));
    out
}

/// The things `pricing` counts as not priced, each by its path, in the job's order: the test `not_priced_groups` groups by,
/// for a window that marks each one where it lists it (call 381, the judge's C4: the wall in no total read as the surest).
pub fn not_priced_paths(job: &mut Job) -> Vec<String> {
    not_priced_things(job).into_iter().filter_map(|(e, _)| job.world.get::<Node>(e).map(|n| n.path.clone())).collect()
}

/// What a thing is where it is no new work: existing to remain, or to demolish. A roof is marked whole, so its planes and
/// its edges are what it is.
pub(crate) fn not_new(job: &Job, e: bevy_ecs::entity::Entity) -> Option<WorkStatus> {
    let w = &job.world;
    let its = |e: bevy_ecs::entity::Entity| w.get::<Work>(e).and_then(|x| x.status.value);
    let of_its_roof = || {
        let parent = w.get::<Node>(e)?.parent.as_deref()?;
        let kind = w.get::<Kind>(e)?;
        if !kind.is_area() && twice::length_on_the_roof(*kind).is_none() {
            return None;
        }
        job.order.iter().copied().find(|&r| w.get::<Kind>(r) == Some(&Kind::Roof) && w.get::<Node>(r).is_some_and(|n| n.path == parent)).and_then(its)
    };
    its(e).or_else(of_its_roof).filter(|s| matches!(s, WorkStatus::Existing | WorkStatus::Demolish))
}

/// Why an allowance has no figure, where what it is a rate on has none, in a builder's words: "no walls close round it, so
/// it has no floor area". Any other allowance is as it was.
fn allowance_in_words(d: Derived, figure: Option<&(String, String, Derived)>) -> Derived {
    let Some((name, _, on)) = figure.filter(|f| d.value.is_none() && f.2.value.is_none() && d.note.contains(&f.0)) else { return d };
    let none = format!("it has no {}", name.replace('_', " "));
    let note = match on.note.as_str() {
        "" => none,
        why if why.starts_with("no loop of walls closes round") => format!("no walls close round it, so {none}"),
        why => format!("{none}: {why}"),
    };
    Derived { note, ..d }
}

/// Every element that has an allowance or a cost line, in the job's order, with what it
/// comes to each way: `pricing`'s list, and what tells which of the two it is carried at.
fn priced_elements(job: &Job) -> Vec<PricedElement> {
    let w = &job.world;
    let covered = awarded::covered(job);
    let mut elements = Vec::new();
    for &e in &job.order {
        let (Some(node), Some(kind)) = (w.get::<Node>(e), w.get::<Kind>(e).copied()) else { continue };
        let priced = w.get::<Priced>(e);
        let has_lines = w.get::<Cost>(e).is_some_and(|c| !c.lines.is_empty());
        let all_off = has_lines && w.get::<Cost>(e).is_some_and(|c| c.lines.iter().all(|l| l.off));
        let rate = w.get::<Allowance>(e).map(|a| a.rate.clone());
        let carry = w.get::<Allowance>(e).map(|a| a.carry);
        // Nothing priced on it is worked in one place (`nothing_priced_on`, call 208 point 2); what is existing to remain is
        // not bought and nothing is owed on it (call 148), so it is neither priced nor counted.
        if nothing_priced_on(w, e) || (rate.is_none() && !has_lines) {
            continue;
        }
        // (An outside wall by its outside net area, as its lines are and its allowance is: call 543.)
        let outside = crate::building::allowance_on(w, e);
        let figure = kind.priced_by().map(|(name, unit)| {
            if let Some(net) = &outside {
                return (crate::building::wall_figures(true)[2].to_string(), unit.to_string(), net.clone());
            }
            let d = w.get::<Measure>(e).and_then(|m| m.0.get(name)).cloned().unwrap_or_else(|| Derived::refused(unit, "", &[], &format!("it has no {name}")));
            (name.to_string(), unit.to_string(), d)
        });
        // The rate its lines come to is on the area its allowance is on, where it has one.
        let on_one_area = outside.is_some() || w.get::<Allowance>(e).is_none();
        let get = |name: &str| priced.and_then(|p| p.0.get(name)).cloned();
        let allowance = get("allowance").map(|d| allowance_in_words(d, figure.as_ref()));
        // Its lines that are on: those its allowance does not stand in for apart, where it has one (call 539).
        let on: Vec<&CostLine> = w.get::<Cost>(e).map(|c| c.lines.iter().filter(|l| !l.off).collect()).unwrap_or_default();
        let (on, own): (Vec<&CostLine>, Vec<&CostLine>) = on.into_iter().partition(|l| rate.is_none() || crate::lines::under_allowance(kind, l));
        let extension = |l: &CostLine| w.get::<LineQuantities>(e).and_then(|q| q.0.get(&l.description)).and_then(|f| f.extension.as_ref());
        // Its lines split (call 539); and of those of their own quantity, one an awarded bid carries is not in the price beside it (call 538).
        let split = !own.is_empty();
        let own: Vec<&CostLine> = own.into_iter().filter(|l| !covered.holds(&node.path, &l.description)).collect();
        let beside = (!own.is_empty()).then(|| {
            let has: Vec<(&Derived, bool)> = own.iter().filter_map(|l| Some((extension(l).filter(|d| d.value.is_some())?, l.class.is_some()))).collect();
            let typed: Vec<f64> = has.iter().filter(|x| x.1).filter_map(|x| x.0.value).collect();
            LinesBeside {
                live: own.len(),
                to_price: own.iter().filter(|l| extension(l).is_none_or(|d| d.value.is_none() && !crate::lines::waits_for_none(d))).count(),
                no_type: has.iter().filter(|x| !x.1).count(),
                typed: (!typed.is_empty()).then(|| crate::lines::cents(typed.iter().sum())),
                status: has.iter().map(|x| x.0.status).max().unwrap_or(Status::Known),
            }
        });
        // And of the others, each with what it comes to.
        let lines: Vec<(Option<f64>, bool)> = on.iter().map(|l| (extension(l).and_then(|d| d.value), l.class.is_some())).collect();
        let figures: Vec<Option<f64>> = lines.iter().map(|l| l.0).collect();
        let of_a_type: Vec<f64> = lines.iter().filter(|l| l.1).filter_map(|l| l.0).collect();
        let no_type = lines.iter().filter(|l| l.0.is_some() && !l.1).count();
        let typed = (!of_a_type.is_empty()).then(|| crate::lines::cents(of_a_type.iter().sum()));
        // A line of 0 with no price is not one still to price (call 482 point 3).
        let of_nothing = on.iter().filter(|l| extension(l).is_some_and(crate::lines::waits_for_none)).count();
        let to_price = figures.iter().filter(|f| f.is_none()).count() - of_nothing;
        let quantity = |l: &crate::components::CostLine| w.get::<LineQuantities>(e)?.0.get(&l.description).map(|f| f.order.as_ref().or(f.with_waste.as_ref()).unwrap_or(&f.quantity).value.is_none());
        let no_quantity = on.iter().filter(|l| quantity(l) == Some(true)).count();
        let so_far = figures.iter().any(Option::is_some).then(|| crate::lines::cents(figures.iter().flatten().sum()));
        let lines_status = on.iter().filter_map(|l| extension(l)).filter(|d| d.value.is_some()).map(|d| d.status).max().unwrap_or(Status::Known);
        let off = w.get::<Cost>(e).map_or(0, |c| c.lines.iter().filter(|l| l.off).count());
        let against = if split { get("under_allowance") } else { get("detail") };
        // A bid that carries a line the allowance stands in for (call 539: of the lines under it, not of those of their own quantity).
        let by_bid = on.iter().filter(|l| covered.holds(&node.path, &l.description)).count();
        elements.push(PricedElement { path: node.path.clone(), name: node.name.clone(), kind, figure, rate, allowance, detail: get("detail"), detail_rate: get("detail_rate").map(|d| crate::building::outside_rate(w, e, &d).filter(|_| on_one_area).unwrap_or(d)), difference: get("difference"), difference_percent: get("difference_percent"), all_off, against, beside, to_price, no_quantity, so_far, live: lines.len(), no_type, typed, carry, lines_status, off, not_new: not_new(job, e), by_bid });
    }
    elements
}

/// The job priced from its allowances and from its cost lines, and the two reconciled.
/// Nothing here is arithmetic of its own beyond adding up: each element's figures are
/// its `pl::priced`, worked out in `derive`.
pub fn pricing(job: &mut Job) -> Pricing {
    let elements = priced_elements(job);
    let mut bare: Vec<(Kind, usize)> = Vec::new();
    for (_, kind) in not_priced_things(job) {
        match bare.iter_mut().find(|b| b.0 == kind) {
            Some(b) => b.1 += 1,
            None => bare.push((kind, 1)),
        }
    }
    let allowances: Vec<(&PricedElement, &Derived)> = elements.iter().filter(|e| e.allowance_in_the_price()).filter_map(|e| e.allowance.as_ref().map(|d| (e, d))).collect();
    let allowance_not_carried = elements
        .iter()
        .filter(|e| e.carry.is_some() && !e.allowance_in_the_price())
        .map(|e| (e.name.clone(), e.allowance_said(), match e.not_new.filter(|_| e.allowance_stands()) {
            Some(WorkStatus::Existing) => "existing to remain",
            Some(_) => "to demolish",
            None if e.by_bid > 0 => "an awarded bid carries its lines",
            None => "its lines carry it",
        }))
        .collect();
    let details: Vec<(&PricedElement, &Derived)> = elements.iter().filter_map(|e| e.detail.as_ref().map(|d| (e, d))).collect();
    let cents = crate::lines::cents;
    let pairs: Vec<((f64, Status), (f64, Status))> = elements.iter().filter_map(|e| e.allowance.as_ref().zip(e.against.as_ref())).filter_map(|(a, d)| a.value.zip(d.value).map(|(x, y)| ((x, a.status), (y, d.status)))).collect();
    let worst = |side: &dyn Fn(&((f64, Status), (f64, Status))) -> Status| pairs.iter().map(side).max().unwrap_or(Status::Unknown);
    let (sa, sd) = (worst(&|p| p.0 .1), worst(&|p| p.1 .1));
    let both = if pairs.is_empty() { None } else { Some(((cents(pairs.iter().map(|p| p.0 .0).sum()), sa), (cents(pairs.iter().map(|p| p.1 .0).sum()), sd), sa.max(sd), pairs.len())) };
    let twice::OnRoofs { twice, allowances: mut twice_allowances, mut same_measure } = twice::on_the_roofs(job, &elements);
    let on_floors = twice::rooms_over_floors(job, &elements);
    twice_allowances.extend(on_floors.twice);
    twice_allowances.extend(twice::floors_typed_on_rooms(job, &elements));
    same_measure.extend(on_floors.same_measure);
    let board_twice = board_on_the_room_and_a_wall(job);
    let lumps = lump_lines(job);
    Pricing { allowance: money_total(&allowances), allowance_not_carried, detail: money_total(&details), both, not_priced: bare, elements, twice, twice_allowances, same_measure, board_twice, lumps }
}

/// A line on a room whose quantity is a plain number, in a division where things set in
/// the room carry lines of their own (call 162): the design-phase allowance ("Cabinets",
/// 1 EA) and the things it stands for, both in the price.
#[derive(Clone, Debug, PartialEq)]
pub struct LumpLine {
    /// The room, by path and name.
    pub room: String,
    pub room_name: String,
    pub line: String,
    /// The plain number the line's quantity is.
    pub quantity: f64,
    pub division: Division,
    /// How many things set in the room carry lines in that division.
    pub things: usize,
}

impl LumpLine {
    /// "Kitchen's line "Cabinets" (1 EA, 12 Furnishings) is in the price beside the lines of
    /// 7 things set in Kitchen in that division: if it stands for them, take the line off."
    pub fn said(&self) -> String {
        let lines = if self.things == 1 { "the line of 1 thing".to_string() } else { format!("the lines of {} things", self.things) };
        format!("{room}'s line {line:?} ({} EA, {} {}) is in the price beside {lines} set in {room} in that division: if it stands for {them}, take the line off.", num(self.quantity), self.division.number(), self.division.title(), room = self.room_name, line = self.line, them = if self.things == 1 { "it" } else { "them" })
    }
}

/// What a line's quantity is when it names no figure of the building and is more than
/// nothing (call 167): a number, numbers worked together (`1 + 1`), or a count typed on the
/// line as a measure (`4 EA`). None for any other, and for a quantity of 0.
fn lump_quantity(line: &CostLine) -> Option<f64> {
    use crate::formula::{self, Operand};
    let expr = formula::parse(&line.quantity).ok()?;
    // What the formula names has to be a count or a plain number entered on this line.
    let counted = |name: &str| -> Result<Operand, String> {
        match line.inputs.get(name) {
            Some(v) if v.unit.is_empty() || v.unit == "EA" => match &v.value {
                Some(crate::units::Len::One(x)) => Ok(Operand { value: Some(*x), dim: 0, status: v.status, shown: name.to_string() }),
                _ => Err(format!("{name} has no figure")),
            },
            _ => Err(format!("{name} is a figure of the thing")),
        }
    };
    let worked = formula::work(&expr, &counted).ok()?;
    match worked.value {
        Some(x) if worked.dim == 0 && x > 0.0 => Some(x),
        _ => None,
    }
}

/// Every such line, once, in the job's order. A thing is set in a room where it stands (its
/// plan's middle is inside the room's outline, on the room's storey); it counts where it
/// carries a line that is not switched off in the line's division. Nothing is taken off.
pub fn lump_lines(job: &mut Job) -> Vec<LumpLine> {
    let outlines = crate::building::room_outlines(job);
    let (drawn, _) = crate::building::placements(job);
    let by_bid = awarded::covered(job);
    let w = &job.world;
    // The divisions each thing carries a live line in.
    let divisions: std::collections::HashMap<&str, Vec<Division>> = job.order.iter().filter_map(|&e| Some((w.get::<Node>(e)?.path.as_str(), w.get::<Cost>(e)?.lines.iter().filter(|l| !l.off && !w.get::<Node>(e).is_some_and(|n| by_bid.holds(&n.path, &l.description))).filter_map(|l| l.division).collect()))).collect();
    let mut out = Vec::new();
    for &e in &job.order {
        let (Some(node), Some(Kind::Room), Some(cost)) = (w.get::<Node>(e), w.get::<Kind>(e).copied(), w.get::<Cost>(e)) else { continue };
        let Some(outline) = outlines.get(&node.path) else { continue };
        for line in cost.lines.iter().filter(|l| !l.off && !by_bid.holds(&node.path, &l.description)) {
            let (Some(division), Some(quantity)) = (line.division, lump_quantity(line)) else { continue };
            let things = drawn
                .iter()
                .filter(|p| matches!(p.kind, Kind::Furnishing | Kind::Equipment | Kind::Fixture) && p.storey.as_deref() == node.parent.as_deref())
                .filter(|p| matches!(p.shape, crate::building::Shape::Box { at, .. } if crate::vif::inside(outline, [at[0], at[1]])))
                .filter(|p| divisions.get(p.path.as_str()).is_some_and(|d| d.contains(&division)))
                .count();
            if things > 0 {
                out.push(LumpLine { room: node.path.clone(), room_name: node.name.clone(), line: line.description.clone(), quantity, division, things });
            }
        }
    }
    out
}

/// Does a line's text name wallboard?
fn names_board(text: &str) -> bool {
    let t = text.to_lowercase();
    ["gypsum", "drywall", "sheetrock", "wallboard", "plasterboard"].iter().any(|w| t.contains(w))
}

/// Rooms with a line priced by their walls' area (`wall_area`, call 144) whose walls
/// carry board lines of their own: the same board bought twice (call 146). Each room by
/// its name, with the names of those walls.
fn board_on_the_room_and_a_wall(job: &mut Job) -> Vec<(String, Vec<String>)> {
    let by_bid = awarded::covered(job);
    let w = &job.world;
    let mut boarded: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for &e in &job.order {
        let (Some(node), Some(Kind::Wall)) = (w.get::<Node>(e), w.get::<Kind>(e)) else { continue };
        if w.get::<Cost>(e).is_some_and(|c| c.lines.iter().any(|l| !l.off && names_board(&l.description) && !by_bid.holds(&node.path, &l.description))) {
            boarded.insert(node.path.clone(), node.name.clone());
        }
    }
    let mut out = Vec::new();
    for &e in &job.order {
        let (Some(node), Some(Kind::Room)) = (w.get::<Node>(e), w.get::<Kind>(e)) else { continue };
        let by_walls = w.get::<Cost>(e).is_some_and(|c| c.lines.iter().any(|l| !l.off && !by_bid.holds(&node.path, &l.description) && crate::formula::parse(&l.quantity).is_ok_and(|x| crate::formula::names(&x).iter().any(|n| n == "wall_area"))));
        if !by_walls {
            continue;
        }
        let cited: Vec<String> = w.get::<Measure>(e).and_then(|m| m.0.get("wall_area")).map(|d| d.inputs.iter().filter_map(|i| i.strip_suffix(&format!("#{}", crate::building::K_WALL))).map(str::to_string).collect()).unwrap_or_default();
        let mut walls: Vec<String> = cited.iter().filter_map(|p| boarded.get(p).cloned()).collect();
        walls.dedup();
        if !walls.is_empty() {
            out.push((node.name.clone(), walls));
        }
    }
    out
}

/// "counted twice: Kitchen's walls are priced by its wall area, and wall 1 and wall 2
/// carry board of their own: ...". None when no room is.
pub fn board_twice_said(twice: &[(String, Vec<String>)]) -> Option<String> {
    let (room, walls) = twice.first()?;
    let named = match walls.len() {
        1 => format!("{} carries", walls[0]),
        n if n <= 3 => format!("{} and {} carry", walls[..n - 1].join(", "), walls[n - 1]),
        n => format!("{}, {} and {} more carry", walls[0], walls[1], n - 2),
    };
    let more = if twice.len() > 1 { format!(" ({} more rooms the same)", twice.len() - 1) } else { String::new() };
    Some(format!("counted twice: {room}'s walls are priced by its wall area, and {named} board of {} own: the board on those walls is in the price twice; take one of the two off{more}", if walls.len() == 1 { "its" } else { "their" }))
}

/// One cost line as the estimate sheet lists it.
#[derive(Clone, Debug)]
pub struct SheetLine {
    pub path: String,
    pub element: String,
    pub kind: Kind,
    pub description: String,
    pub class: Option<Class>,
    /// Which of the sixteen divisions its work is.
    pub division: Option<crate::components::Division>,
    /// Switched off: on the sheet, out of every total.
    pub off: bool,
    /// Its thing's allowance stands, and its lines do not carry it: on the sheet with what
    /// it comes to, out of every total (calls 452 and 462).
    pub under_allowance: bool,
    /// An awarded bid carries it (call 538): on the sheet with what it comes to, out of every total.
    pub under_bid: bool,
    /// An allowance on its thing stands in for it, whether or not there is one and whichever carries (`lines::under_allowance`): every
    /// line, save one on a room with a quantity of its own.
    pub for_allowance: bool,
    /// The material it is made of, when it is made of its element's or of a named one.
    pub material: Option<String>,
    /// The material it names, when it is made of a named one (call 384), not of its element's: a price typed on such a
    /// line is taken as the line's own (call 385), so a window offers the line's price to type.
    pub made_of: Option<String>,
    pub quantity: Derived,
    /// What is priced: its order quantity, else its quantity with waste, else its quantity.
    pub priced: Derived,
    /// The price it is extended at: its own, or its material's. None when its material
    /// cannot be found.
    pub unit_cost: Option<Val<f64>>,
    /// The trade whose crew does it, for a labor line in hours: the one it names, else its division's (call 464 part B).
    pub trade: Option<String>,
    /// The line names that trade itself: it is another than its division's.
    pub names_trade: bool,
    /// A labor line at a rate of its own, and not its crew's.
    pub own_rate: bool,
    /// What it comes to. Its status is the line's own mark: the worst of its quantity's, its price's and its thing's
    /// (`sure::line_sure`, call 482 point 1).
    pub amount: Derived,
    /// How sure its thing is: the worst of where it is and what size it is. Known for a line on no thing drawn (the job).
    pub thing: Status,
    /// What it comes to at each supplier's price, when it is made of a material: each marked as `amount` is.
    pub quotes: BTreeMap<String, Derived>,
    /// Its stretch-out, when its detail has one: the girth of the piece the line is
    /// cut from. It belongs to the line, and is changed on the line.
    pub stretch_out: Option<Val<crate::Len>>,
    /// For in-house work: how fast it goes, as its order factor says it ("40 SF/hr" or
    /// "0.025 hr/SF"). None for a line that is not in hours. Its value is None where a
    /// library brought the line with no rate: the estimator's crew is the estimator's.
    pub rate: Option<Val<f64>>,
    /// The waste its quantity holds, in percent, as the line has it entered: None where its quantity holds none (no
    /// waste, a waste of 0 or one not known). Said with the line wherever it is read (call 421 point 4).
    pub waste: Option<f64>,
}

impl SheetLine {
    /// "the average of 2 sizes", where that is what its unit cost is: the material is priced by size and the line is of more
    /// than one (call 533).
    pub fn average_said(&self) -> Option<&str> {
        self.unit_cost.as_ref().and_then(crate::pricelist::average_said)
    }

    /// The production rate as it is said and typed: "40 SF/hr". None when the line is
    /// not in hours, or its rate has not been entered.
    pub fn rate_said(&self) -> Option<String> {
        // Hours that were typed are worked by none (call 543).
        let rate = self.rate.as_ref().filter(|_| !self.hours_typed())?;
        rate.value.map(|x| format!("{} {}", num(x), rate.unit))
    }

    /// Whether its hours are a figure typed on it, and no production rate works them (call 543).
    pub fn hours_typed(&self) -> bool {
        self.rate.as_ref().is_some_and(|r| r.source == crate::line_changed::TYPED_SAID)
    }

    /// How sure the line is.
    pub fn sure(&self) -> Status {
        crate::sure::line_sure(self.priced.status, Some(self.amount.status), self.thing)
    }

    /// How sure it is on a sheet that shows no price of ours, over the quantity that sheet asks for.
    pub fn sure_of(&self, quantity: &Derived) -> Status {
        crate::sure::line_sure(quantity.status, None, self.thing)
    }

    /// Whether it is in the totals: switched on, not under an allowance that stands, and not
    /// carried by an awarded bid.
    pub fn counts(&self) -> bool {
        !self.off && !self.under_allowance && !self.under_bid
    }

    /// Why a line under an allowance, or one an awarded bid carries, is in no total, as every view says it on the line.
    pub fn under_allowance_said(&self) -> Option<&'static str> {
        match (self.off, self.under_bid, self.under_allowance) {
            (false, true, _) => Some("in no total: an awarded bid carries it"),
            (false, _, true) => Some("in no total: its allowance stands until its lines carry it"),
            _ => None,
        }
    }

    /// Whether what it comes to is in the price: it counts, it has a figure, and it has a
    /// cost type.
    pub fn in_the_price(&self) -> bool {
        self.counts() && self.class.is_some() && self.amount.value.is_some()
    }

    /// The waste its quantity holds, as `show` writes a percent: "includes 5 % waste" (call 421 point 4; the words are call 424's). None where it holds
    /// none.
    pub fn waste_said(&self) -> Option<String> {
        self.waste.map(waste_said)
    }
}

/// A waste in percent as a line says it holds it: "includes 12.5 % waste". "Includes", so that nobody at a counter
/// adds it a second time (call 424 point 3).
pub fn waste_said(percent: f64) -> String {
    format!("includes {} % waste", num(percent))
}

/// One division of the estimate: what the lines of the job cost in it come to.
#[derive(Clone, Debug)]
pub struct DivisionTotal {
    pub division: crate::components::Division,
    pub total: MoneyTotal,
}

/// One row of the recap.
#[derive(Clone, Debug)]
pub struct ClassTotal {
    pub class: Class,
    pub total: MoneyTotal,
    /// For in-house work: the hours of the lines in the total, and how sure they are.
    /// None where no line is in the total.
    pub hours: Option<(f64, Status)>,
    /// For in-house work: the hours of the lines of this cost type that have hours and
    /// no price, and how many such lines. They are in neither the dollars nor `hours`,
    /// and whoever shows the hours says them beside (call 82).
    pub hours_unpriced: Option<(f64, usize)>,
}

impl ClassTotal {
    /// The hours that wait for a price, as they are said beside the hours: "18.00 hr
    /// more on 1 line with no price". None where there are none.
    pub fn hours_unpriced_said(&self) -> Option<String> {
        self.hours_unpriced.map(|(h, n)| format!("{} hr more on {} with no price", figure(h, 2), so_many(n, "line")))
    }
}

/// The estimate: every cost line, the three columns, the recap, and the suppliers side
/// by side. Nothing here is arithmetic beyond adding up and the two percentages: each
/// line's figures are its `pl::line_quantities`, worked out in `derive`.
#[derive(Clone, Debug)]
pub struct Estimate {
    pub lines: Vec<SheetLine>,
    /// The awarded bids, each in the price or beside it (call 538).
    pub awards: Vec<Award>,
    /// Material, Labor, General: each over the lines whose class stands in that column.
    pub columns: Vec<(Column, MoneyTotal)>,
    /// All six classes, in order, whether or not anything is in them.
    pub classes: Vec<ClassTotal>,
    /// Lines with no class. They are in no column and no row of the recap.
    pub not_classed: Vec<(String, String)>,
    /// What is priced by an allowance: carried in the job cost and the price as an
    /// allowance, on its own row, until the estimator says the thing's lines carry it
    /// (Patrick, 2026-11-17: "Allowances are allowed and noted as such"; call 462).
    /// Each by its path and name, with what its allowance comes to.
    pub allowances: MoneyTotal,
    pub allowance_on: Vec<(String, String, Derived)>,
    /// Those of them that stand over cost lines, each in its sentence.
    pub allowances_standing: Vec<String>,
    /// The things with an allowance that their lines carry, each in its sentence, with the
    /// allowance and the difference.
    pub carried_by_lines: Vec<String>,
    /// Those things in one line, the allowances against the lines (`Pricing::carried_in_all_said`).
    pub carried_in_all: Option<String>,
    /// The allowances on what is existing to remain or to demolish, in no total (call 480 point 2): each thing by its path
    /// and name, with its sentence.
    pub allowances_out: Vec<(String, String, String)>,
    /// The sum of the classes and the allowances. Left out: every classed line with no
    /// figure, every line with no class, and every allowance with no figure.
    pub job_cost: MoneyTotal,
    /// The job cost read division by division: all sixteen, in order, whether or not
    /// anything is in them. Each is over the lines of the job cost in that division.
    pub divisions: Vec<DivisionTotal>,
    /// The lines of the job cost that are in no division. The sixteen, this and
    /// `allowances` come to the job cost.
    pub no_division: MoneyTotal,
    pub markup: Option<Markup>,
    pub overhead: Derived,
    pub profit: Derived,
    pub price: Derived,
    /// The suppliers that have quoted any material of the job, by name.
    pub suppliers: Vec<String>,
    /// Over the lines made of a material: at our own price; then what each supplier would bill, its prices on the whole
    /// quantities its sheet asks (`bills`), with no held quote in it (call 538).
    pub at_generic: MoneyTotal,
    pub at_supplier: Vec<(String, MoneyTotal)>,
    /// The same over the lines made of a material that are under an allowance: what each yard would come to, in no total
    /// of the job (call 480 point 8).
    pub under_generic: MoneyTotal,
    pub under_supplier: Vec<(String, MoneyTotal)>,
    /// What each supplier would bill, row by row of the sheet it is asked on.
    pub bills: Vec<crate::export::Bill>,
    /// How many lines that are on come to $0.00 at a price of $0.00 as entered (call 389 point 6): counted here, once,
    /// for the recap to say.
    pub at_nothing: usize,
    /// How many lines in the totals come to nothing because their quantity is 0, priced or not (call 482 point 3).
    pub of_nothing: usize,
}

/// One item of the estimate as an estimator writes it: every line of one description,
/// one cost type and one division, bought by one unit, added up. A house with four
/// footings has one line for its footings, with how many places it is made of.
#[derive(Clone, Debug)]
pub struct ItemTotal {
    pub division: Option<crate::components::Division>,
    pub class: Option<Class>,
    pub description: String,
    /// The unit the lines are priced in (CY, SF, hr).
    pub unit: String,
    /// How many lines of the sheet it is the sum of.
    pub places: usize,
    /// What they come to in that unit, when every one of them has a quantity.
    pub quantity: Option<f64>,
    pub quantity_status: Status,
    /// The price each is at, when every one of them is at the same price.
    pub unit_cost: Option<f64>,
    /// How many of its lines have a price at all.
    pub priced_places: usize,
    pub amount: MoneyTotal,
}

impl ItemTotal {
    /// What stands where the unit cost would when the lines are not all at one price:
    /// "no price" where none has one, how many have where some do, and "prices vary"
    /// only where every line is priced and they differ.
    pub fn no_one_price_said(&self) -> String {
        match self.priced_places {
            0 => "no price".to_string(),
            n if n < self.places => format!("{n} of {} priced", self.places),
            _ => "prices vary".to_string(),
        }
    }

    /// The quantity as it is written, for the window and the command line alike: a
    /// count of whole things whole; anything else to two places unless, at two, it
    /// would not multiply by its price to its amount on a calculator, and then to the
    /// four it is held to (the rule a line of the sheet follows, J17A-9; call 120).
    /// None where some line of the item has no quantity.
    pub fn quantity_said(&self) -> Option<String> {
        let q = self.quantity?;
        let places = if self.unit == "EA" && q.fract() == 0.0 {
            0
        } else {
            match (self.unit_cost, self.amount.value) {
                (Some(p), Some(a)) if (crate::lines::cents((q * 100.0).round() / 100.0 * p) - a).abs() > 0.005 => 4,
                _ => 2,
            }
        };
        Some(figure(q, places))
    }
}

impl Estimate {
    /// What the allowances' row is over: "2 things priced by an allowance and no cost
    /// line", or "2 things carried at an allowance" where one of them has cost lines too. The things the row's dollars are
    /// of: one whose allowance has no figure is left out, by name (`left_out_said`).
    pub fn allowances_over_said(&self) -> String {
        let things = so_many(self.allowances.members, "thing");
        if self.allowances_standing.is_empty() { format!("{things} priced by an allowance and no line item") } else { format!("{things} carried at an allowance") }
    }

    /// Each thing its lines carry, against its allowance, then all of them in one line: what every view of the recap lists.
    pub fn carried_rows(&self) -> impl Iterator<Item = &String> {
        self.carried_by_lines.iter().chain(&self.carried_in_all)
    }

    /// The heading over the allowances in no total: "Left out of the job cost, and of everything taken on it: 1 allowance".
    pub fn allowances_out_said(&self) -> String {
        format!("Left out of the job cost, and of everything taken on it: {}", so_many(self.allowances_out.len(), "allowance"))
    }

    /// The heading over what the job cost leaves out: the lines in the windows' own words, and the allowances, each named with why under
    /// it: "1 line, no price; 1 allowance".
    pub fn left_out_said(&self) -> String {
        let allowances = self.allowances.left_out.len();
        self.lines_left_out_said().into_iter().chain((allowances > 0).then(|| so_many(allowances, "allowance"))).collect::<Vec<_>>().join("; ")
    }

    /// What the job cost is over, as it is counted: "3 lines and 1 allowance", since an
    /// allowance carried in it is not a line.
    pub fn job_cost_over_said(&self) -> String {
        let lines = so_many(self.job_cost.members - self.allowances.members, "line");
        match self.allowances.members {
            0 => lines,
            n => format!("{lines} and {}", so_many(n, "allowance")),
        }
    }

    /// Of a cost type, or of a division: the lines under an allowance that stands, in the
    /// words its row says them with: "1 line under an allowance, in no total"; and those an awarded bid carries. None where
    /// it has none (call 462 point 8).
    pub fn under_allowance_said(&self, of: impl Fn(&SheetLine) -> bool) -> Option<String> {
        let n = self.lines.iter().filter(|l| l.under_allowance && of(l)).count();
        let said = (n > 0).then(|| format!("{} under an allowance, in no total", so_many(n, "line")));
        [said, self.under_bid_said(of)].into_iter().flatten().reduce(|a, b| format!("{a}; {b}"))
    }

    /// The lines that are in the totals, read item by item: in the order of the divisions (what is
    /// in none comes last), and within one in the order each item first appears. It is
    /// the same lines and the same amounts as the sheet, added up; nothing is worked
    /// out again. (2026-11-17: the sheet of the sample house was 399 lines, four of
    /// them the same footing line, and read as a list of the model and not an estimate.)
    pub fn by_item(&self) -> Vec<ItemTotal> {
        let mut groups: Vec<((u8, String, String, Option<Class>), Vec<&SheetLine>)> = Vec::new();
        for l in self.lines.iter().filter(|l| l.counts()) {
            let key = (l.division.map(|d| d.number()).unwrap_or(u8::MAX), l.description.clone(), l.priced.unit.clone(), l.class);
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.1.push(l),
                None => groups.push((key, vec![l])),
            }
        }
        groups.sort_by_key(|g| g.0 .0);
        groups
            .into_iter()
            .map(|((_, description, unit, class), lines)| {
                let parts: Vec<Part> = lines.iter().map(|l| (format!("{}: {:?}", l.path, l.description), &l.amount)).collect();
                let quantities: Vec<f64> = lines.iter().filter_map(|l| l.priced.value).collect();
                let costs: Vec<f64> = lines.iter().filter_map(|l| l.unit_cost.as_ref().and_then(|v| v.value)).collect();
                let one_price = costs.len() == lines.len() && costs.iter().all(|c| (c - costs[0]).abs() < 1.0e-9);
                ItemTotal {
                    division: lines[0].division,
                    class,
                    description,
                    unit,
                    places: lines.len(),
                    quantity: (quantities.len() == lines.len()).then(|| (quantities.iter().sum::<f64>() * 10000.0).round() / 10000.0),
                    quantity_status: lines.iter().map(|l| l.priced.status).max().unwrap_or(Status::Unknown),
                    unit_cost: one_price.then(|| costs[0]),
                    priced_places: costs.len(),
                    amount: total_of(&parts),
                }
            })
            .collect()
    }
}

/// What a total is over: what each is called and what it comes to.
type Part<'a> = (String, &'a Derived);

pub(crate) fn total_of(parts: &[Part]) -> MoneyTotal {
    let included: Vec<&Part> = parts.iter().filter(|p| p.1.value.is_some()).collect();
    let cents = crate::lines::cents;
    finish_total(MoneyTotal {
        value: if included.is_empty() { None } else { Some(cents(included.iter().filter_map(|p| p.1.value).sum())) },
        status: included.iter().map(|p| crate::sure::sum_sure(p.1.status)).max().unwrap_or(Status::Unknown),
        members: included.len(),
        assumed: cents(included.iter().filter(|p| p.1.status == Status::Assumed).filter_map(|p| p.1.value).sum()),
        unknown: cents(included.iter().filter(|p| p.1.status == Status::Unknown).filter_map(|p| p.1.value).sum()),
        left_out: parts.iter().filter(|p| p.1.value.is_none() && !crate::lines::waits_for_none(p.1)).map(|(who, d)| (who.clone(), d.note.clone())).collect(),
    })
}

/// The estimate sheet and its recap.
/// Which of the two percentages, overhead and profit, has never been entered (call 290, point 1): a job with no markup has had neither, and one
/// of the two typed leaves the other as the blank it was given ("not entered", `Job::set`). One entered as not known has been entered. It
/// changes no number: it says why the price, worked below, has no figure, for a window to say "not entered".
pub fn percent_not_entered(markup: Option<&Markup>) -> (bool, bool) {
    let never = |v: &Val<f64>| v.value.is_none() && v.status == Status::Unknown && v.source == "not entered";
    match markup {
        None => (true, true),
        Some(m) => (never(&m.overhead), never(&m.profit)),
    }
}

/// What a price waits on (calls 290 and 318): a percentage that was never entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriceNeeds {
    OverheadAndProfit,
    Overhead,
    Profit,
}

impl PriceNeeds {
    /// As it is said where a price would stand: "needs overhead and profit", "needs overhead", "needs profit". `short`: in a narrow cell
    /// under rows or beside columns that name the two, "needs both" (call 292, point 2).
    pub fn said(self, short: bool) -> &'static str {
        match self {
            PriceNeeds::OverheadAndProfit if short => "needs both",
            PriceNeeds::OverheadAndProfit => "needs overhead and profit",
            PriceNeeds::Overhead => "needs overhead",
            PriceNeeds::Profit => "needs profit",
        }
    }

    /// As it is said in a table's cell with no row near it that names the two (the compare, call 318): the two together are the markup
    /// (`VOCABULARY.md`, "Overhead and profit together").
    pub fn said_in_a_cell(self) -> &'static str {
        match self {
            PriceNeeds::OverheadAndProfit => "needs markup",
            PriceNeeds::Overhead => "needs overhead",
            PriceNeeds::Profit => "needs profit",
        }
    }
}

/// What the price waits on, said in one place for every screen that shows a price (call 318): only where the price has no figure over a job
/// cost that has one, and every percentage that has no figure is one never entered. One entered as not known is not a box left empty: the
/// price then has no figure and waits on nothing a person has yet to type.
pub fn price_needs(est: &Estimate) -> Option<PriceNeeds> {
    if est.price.value.is_some() || est.job_cost.value.is_none() {
        return None;
    }
    let (overhead, profit) = percent_not_entered(est.markup.as_ref());
    let lacks = |v: Option<&Val<f64>>| v.is_none_or(|v| v.value.is_none());
    let (no_overhead, no_profit) = (lacks(est.markup.as_ref().map(|m| &m.overhead)), lacks(est.markup.as_ref().map(|m| &m.profit)));
    if (no_overhead && !overhead) || (no_profit && !profit) {
        return None;
    }
    match (no_overhead, no_profit) {
        (true, true) => Some(PriceNeeds::OverheadAndProfit),
        (true, false) => Some(PriceNeeds::Overhead),
        (false, true) => Some(PriceNeeds::Profit),
        (false, false) => None,
    }
}

/// What is said when a price or an "ordered at" is typed on a line that was made of `material` (call 385): the line
/// takes both as its own and no longer follows the material (one sentence for both, call 387 N2). The command line and
/// the window say the same.
pub fn left_material_said(material: &str) -> String {
    format!("the line has its own price and \"ordered at\" now; it no longer follows {material:?} in the price list")
}

/// A line made of a material whose price is marked unknown on the line, the material having one (call 393, T1): it has no
/// price, so it is not said to have one of its own.
pub fn left_material_unpriced_said(material: &str) -> String {
    format!("the line no longer follows {material:?} in the price list; it has no price of its own")
}

/// Which line of its walls a line's quantity is measured to: said of a line bought by the area or the edge of a floor laid
/// by its walls (call 460 point 3). Of a floor on its last outline, that it is: said of every line worked from the outline, its
/// joists and its rim among them (call 543).
fn line_of_walls(w: &bevy_ecs::prelude::World, e: bevy_ecs::prelude::Entity, formula: &str) -> Option<String> {
    let floor = w.get::<crate::Floor>(e)?;
    let named = crate::formula::parse(formula).map(|x| crate::formula::names(&x)).unwrap_or_default();
    match floor.last_outline_said() {
        Some(last) => named.iter().any(|n| n != "thickness").then_some(last),
        None => named.iter().any(|n| n == "plan_area" || n == "perimeter").then(|| floor.edge_said().map(str::to_string))?,
    }
}

pub fn estimate(job: &mut Job) -> Estimate {
    let mut est = estimate_of_lines(job);
    if est.suppliers.is_empty() {
        return est;
    }
    est.bills = crate::export::by_size::bills(job, &est);
    for (under, totals) in [(false, &mut est.at_supplier), (true, &mut est.under_supplier)] {
        for (who, total) in totals.iter_mut() {
            as_billed(who, total, &est.lines, &est.bills, under);
        }
    }
    est
}

/// A supplier's total over its lines at the quantities the estimate carries, made what it would bill (call 538). A line the sheet
/// does not ask it for stays as it is.
fn as_billed(who: &str, total: &mut MoneyTotal, lines: &[SheetLine], bills: &[crate::export::Bill], under: bool) {
    let its: Vec<(f64, &crate::export::Bill)> = bills.iter().filter(|b| b.supplier == who).map(|b| (if under { b.under } else { b.on }, b)).filter(|b| b.0 != 0.0).collect();
    if its.is_empty() {
        return;
    }
    let off_the_sheet = |l: &&SheetLine| l.class != Some(Class::Material) && l.material.is_some() && if under { l.under_allowance } else { l.counts() };
    let beside: f64 = lines.iter().filter(off_the_sheet).filter_map(|l| l.quotes.get(who)).filter(|d| !held(d)).filter_map(|d| d.value).sum();
    total.value = Some(crate::lines::cents(its.iter().map(|b| b.0).sum::<f64>() + beside));
    total.assumed = crate::lines::cents(its.iter().filter(|b| b.1.status == Status::Assumed).map(|b| b.0).sum());
    total.unknown = crate::lines::cents(its.iter().filter(|b| b.1.status == Status::Unknown).map(|b| b.0).sum());
    total.status = its.iter().map(|b| crate::sure::sum_sure(b.1.status)).chain((total.members > 0).then_some(total.status)).max().unwrap_or(total.status);
    // A line of two sizes, one with no price: its other size is billed.
    for (line, why) in total.left_out.iter_mut().filter(|(_, why)| why.starts_with("no price for ")) {
        let billed = its.iter().flat_map(|b| &b.1.lines).any(|(path, words)| format!("{path}: {words:?}") == *line);
        if billed {
            why.push_str("; its other sizes are in the total");
        }
    }
    *total = finish_total(total.clone());
}

/// Whether a supplier's figure for a line is of a quote that is held: in no total (call 538).
pub fn held(quote: &Derived) -> bool {
    quote.note.starts_with("held: ")
}

/// What takes a supplier's figures on the lines, at the quantities the estimate carries, to its total; none where they come to
/// it already (call 538).
pub fn to_whole(est: &Estimate, who: &str, under: bool) -> Option<f64> {
    let total = if under { &est.under_supplier } else { &est.at_supplier }.iter().find(|t| t.0 == who)?.1.value?;
    let its = est.lines.iter().filter(|l| l.material.is_some() && if under { l.under_allowance } else { l.counts() });
    let at_lines: f64 = its.filter_map(|l| l.quotes.get(who)).filter(|d| !held(d)).filter_map(|d| d.value).sum();
    Some(crate::lines::cents(total - at_lines)).filter(|x| *x != 0.0)
}

/// The estimate, with each supplier's total over its lines as they stand (`estimate` makes it what the supplier would bill):
/// all of it that a reader of its lines wants.
pub(crate) fn estimate_of_lines(job: &mut Job) -> Estimate {
    // How sure each thing is: no line on it is surer (call 482 point 1).
    let things = crate::sure::priced_things_sure(job);
    let thing_of = |path: &str| things.get(path).copied().unwrap_or(Status::Known);
    // What is priced by its allowance (the one rule for it is `PricedElement`'s).
    let pricing = pricing(job);
    let allowances_standing = pricing.allowances_standing_said();
    let carried_by_lines = pricing.carried_by_lines_said();
    let carried_in_all = pricing.carried_in_all_said();
    let by_bid_out: Vec<(String, String, String)> = pricing.elements.iter().filter(|e| e.carry == Some(Carry::Allowance)).filter_map(|e| Some((e.path.clone(), e.name.clone(), e.by_bid_said()?))).collect();
    let covered = awarded::covered(job);
    let standing: Vec<PricedElement> = pricing.elements.into_iter().filter(PricedElement::allowance_stands).collect();
    let under: std::collections::HashSet<String> = standing.iter().map(|e| e.path.clone()).collect();
    let allowances_out: Vec<(String, String, String)> = standing.iter().filter_map(|e| Some((e.path.clone(), e.name.clone(), e.not_new_said()?))).chain(by_bid_out).collect();
    let allowance_on: Vec<(String, String, Derived)> = standing.into_iter().filter(PricedElement::allowance_in_the_price).filter_map(|e| e.allowance.map(|a| (e.path, e.name, a))).collect();
    // How sure what a line comes to is, with its thing. One with no figure stays as it is, and says why it has none.
    let marked = |d: Derived, quantity: Status, thing: Status| Derived { status: if d.value.is_some() { crate::sure::line_sure(quantity, Some(d.status), thing) } else { d.status }, ..d };
    let allowance_on: Vec<(String, String, Derived)> = allowance_on.into_iter().map(|(path, name, d)| { let thing = thing_of(&path); (path, name, marked(d, Status::Known, thing)) }).collect();
    let order = job.order.clone();
    let root = job.root();
    let crews = job.crew_rates();
    let w = &job.world;
    // The job's materials, to show the price a line made of one is extended at.
    let mut materials: Vec<(String, String, Supply)> = Vec::new();
    for &e in &order {
        if let (Some(node), Some(Kind::Material | Kind::Type), Some(supply)) = (w.get::<Node>(e), w.get::<Kind>(e).copied(), w.get::<Supply>(e)) {
            materials.push((node.name.clone(), node.path.clone(), supply.clone()));
        }
    }
    let mut suppliers: Vec<String> = materials.iter().flat_map(|m| m.2.quotes.keys().cloned()).collect();
    suppliers.sort();
    suppliers.dedup();
    // A line made of the element's material, on a thing set down from an item, is made of its item (call 196).
    let item_material: std::collections::HashMap<String, String> = order.iter().filter_map(|&e| match (w.get::<Node>(e), w.get::<crate::Item>(e)) {
        (Some(n), Some(_)) => Some((n.path.clone(), crate::editing::item_material_name(&n.name))),
        _ => None,
    }).collect();

    let mut lines = Vec::new();
    for &e in &order {
        let (Some(node), Some(kind), Some(cost)) = (w.get::<Node>(e), w.get::<Kind>(e).copied(), w.get::<Cost>(e)) else { continue };
        // A condition's recipe is not on the job's sheet; it carries its lines in `pl::recipe`.
        let made_of = w.get::<MadeOf>(e).and_then(|m| m.0.value.clone()).or_else(|| match w.get::<MadeOf>(e) {
            Some(_) => None,
            None => w.get::<crate::Placed>(e).and_then(|p| p.item.as_ref()).and_then(|i| item_material.get(i).cloned()),
        });
        let found = made_of.as_ref().and_then(|name| {
            let found: Vec<&(String, String, Supply)> = materials.iter().filter(|(n, p, _)| p == name || crate::check::same_name(n, name)).collect();
            (found.len() == 1).then(|| found[0].clone())
        });
        // The material by its name, however the element names it (it may name its path).
        let made_of = found.as_ref().map(|f| f.0.clone()).or(made_of);
        let supply = found.map(|f| f.2);
        for line in &cost.lines {
            let Some(f) = w.get::<LineQuantities>(e).and_then(|q| q.0.get(&line.description)) else { continue };
            // A line made of a material it names (call 384): that material, found as the element's is.
            let named = line.made_of.as_ref().map(|name| {
                let found: Vec<&(String, String, Supply)> = materials.iter().filter(|(n, p, _)| p == name || crate::check::same_name(n, name)).collect();
                match found.as_slice() {
                    [one] => (one.0.clone(), Some(one.2.clone())),
                    _ => (name.clone(), None),
                }
            });
            let priced = f.order.as_ref().or(f.with_waste.as_ref()).unwrap_or(&f.quantity).clone();
            let amount = f.extension.clone().unwrap_or_else(|| Derived::refused("$", "", &[], "it has no extension"));
            let thing = thing_of(&node.path);
            let quotes = f.quotes.iter().map(|(s, d)| (s.clone(), marked(d.clone(), priced.status, thing))).collect();
            let mut amount = marked(amount, priced.status, thing);
            // A corner the program cannot work is said by its name, with how to give it (538E).
            if amount.value.is_none() && f.quantity.value.is_none() && amount.note.starts_with("the line has no quantity to price") {
                if let Some(why) = crate::trim::corners_not_known(job, e, line) {
                    amount.note = why;
                }
            }
            lines.push(SheetLine {
                thing,
                path: node.path.clone(),
                element: node.name.clone(),
                kind,
                description: line.description.clone(),
                class: line.class,
                division: line.division,
                off: line.off,
                under_allowance: !line.off && under.contains(&node.path) && crate::lines::under_allowance(kind, line),
                under_bid: !line.off && covered.holds(&node.path, &line.description),
                for_allowance: crate::lines::under_allowance(kind, line),
                material: match &named {
                    Some((name, _)) => Some(name.clone()),
                    None if line.of_material => Some(made_of.clone().unwrap_or_default()),
                    None => None,
                },
                made_of: named.as_ref().map(|(name, _)| name.clone()),
                quantity: match line_of_walls(w, e, &line.quantity) {
                    Some(to) => Derived { note: if f.quantity.note.is_empty() { to } else { format!("{}; {to}", f.quantity.note) }, ..f.quantity.clone() },
                    None => f.quantity.clone(),
                },
                priced,
                unit_cost: match &named {
                    Some((_, found)) => found.as_ref().map(|s| crate::pricelist::SizeParts::of_line(w, s, &node.path, &line.description).price),
                    None if line.of_material => supply.as_ref().map(|s| crate::pricelist::SizeParts::of_line(w, s, &node.path, &line.description).price),
                    None => Some(crews.price_for(line).unwrap_or_else(|| line.unit_cost.clone())),
                },
                trade: crate::crews::trade_of(line),
                names_trade: line.crew.is_some(),
                own_rate: crate::crews::is_crews(line) && line.unit_cost.value.is_some(),
                amount,
                quotes,
                stretch_out: line.stretch_out.clone(),
                rate: line.order.as_ref().filter(|o| o.unit == crate::components::HOURS).map(|o| o.factor.clone()),
                waste: f.with_waste.as_ref().and(line.waste.as_ref()).and_then(|w| w.value).filter(|w| *w > 0.0),
            });
        }
    }

    // The awarded bids that are in the price, last: each as the Subcontract amount it stands at (call 538).
    let bids = awarded::amounts(job, &lines);
    lines.extend(bids);

    let label = |l: &SheetLine| format!("{}: {:?}", l.path, l.description);
    let on: Vec<&SheetLine> = lines.iter().filter(|l| l.counts()).collect();
    let classed = |c: Class| -> Vec<Part> { on.iter().filter(|l| l.class == Some(c)).map(|l| (label(l), &l.amount)).collect() };
    let classes: Vec<ClassTotal> = Class::ALL
        .iter()
        .map(|&class| {
            let total = total_of(&classed(class));
            let four = |x: f64| (x * 10000.0).round() / 10000.0;
            let of_class = |priced: bool| -> Vec<&Derived> { on.iter().filter(|l| l.class == Some(class) && l.amount.value.is_some() == priced).map(|l| &l.priced).collect() };
            let hours = class.in_hours().then(|| of_class(true)).filter(|counted| !counted.is_empty()).map(|counted| (four(counted.iter().filter_map(|d| d.value).sum()), counted.iter().map(|d| d.status).max().unwrap_or(Status::Unknown)));
            let waiting: Vec<f64> = if class.in_hours() { of_class(false).iter().filter_map(|d| d.value).collect() } else { Vec::new() };
            let hours_unpriced = (!waiting.is_empty()).then(|| (four(waiting.iter().sum()), waiting.len()));
            ClassTotal { class, total, hours, hours_unpriced }
        })
        .collect();
    let columns = [Column::Material, Column::Labor, Column::General]
        .iter()
        .map(|&col| {
            let parts: Vec<Part> = on.iter().filter(|l| l.class.is_some_and(|c| c.column() == col)).map(|l| (label(l), &l.amount)).collect();
            (col, total_of(&parts))
        })
        .collect();
    let not_classed: Vec<(String, String)> = on.iter().filter(|l| l.class.is_none()).map(|l| (l.path.clone(), l.description.clone())).collect();
    // The job cost: every classed line that is on. A line with no class is left out and
    // named with the rest.
    let no_class = Derived::refused("$", "", &[], NO_COST_TYPE);
    let mut all: Vec<Part> = on.iter().map(|l| (label(l), if l.class.is_some() { &l.amount } else { &no_class })).collect();
    // And every allowance that stands: in the job cost, and so in the
    // price, as an allowance. It is in no cost type's row and no division: it has a
    // row of its own in the recap, and is counted with what the sixteen leave out.
    let carried: Vec<Part> = allowance_on.iter().map(|(_, name, d)| (format!("{name}'s allowance"), d)).collect();
    let allowances = total_of(&carried);
    all.extend(carried.iter().cloned());
    let job_cost = total_of(&all);
    // The same lines, division by division. A line with no cost type is out of the job
    // cost and so out of every division; one with a cost type and no division is in
    // the job cost and in no division, and is counted apart so the two can be squared.
    // A line given a division and no cost type is out of its division's total as it is
    // out of the job cost, and the division says so by name (J17A-3): a total that
    // leaves something out says what it left out.
    let in_division = |d: Option<crate::components::Division>| -> Vec<Part> {
        on.iter().filter(|l| l.division == d && (l.class.is_some() || d.is_some())).map(|l| (label(l), if l.class.is_some() { &l.amount } else { &no_class })).collect()
    };
    let divisions: Vec<DivisionTotal> = crate::components::Division::ALL.iter().map(|&division| DivisionTotal { division, total: total_of(&in_division(Some(division))) }).collect();
    // What is carried as an allowance is in the job cost and in neither of these: it
    // is `allowances`, on a row of its own (call 123). The sixteen, the lines in no
    // division and the allowances come to the job cost.
    let no_division = total_of(&in_division(None));

    let markup = w.get::<Markup>(root).cloned();
    let root_path = w.get::<Node>(root).map(|n| n.path.clone()).unwrap_or_default();
    let inputs = [format!("{root_path}#{K_MARKUP}")];
    // A percentage of a base. Neither has a default: one not entered gives no figure.
    let percent_of = |base: Option<(f64, Status)>, no_base: &str, rate: Option<&Val<f64>>, what: &str, formula: &str| -> Derived {
        match (rate, base) {
            (None, _) => Derived::refused("$", formula, &inputs, &format!("{what} not entered: enter a %, or 0")),
            (Some(r), _) if r.value.is_none() => Derived::refused("$", formula, &inputs, &format!("{what} is not known ({})", r.source)),
            (Some(_), None) => Derived::refused("$", formula, &inputs, no_base),
            (Some(r), Some((b, status))) => crate::lines::dollars(Some(b * r.value.unwrap_or(0.0) / 100.0), &[status, r.status], formula, &inputs),
        }
    };
    let no_cost = "no job cost: no line item or allowance is priced";
    let cost = job_cost.value.map(|v| (v, job_cost.status));
    let overhead = percent_of(cost, no_cost, markup.as_ref().map(|m| &m.overhead), "overhead", "job cost × overhead ÷ 100");
    let with_overhead = cost.zip(overhead.value).map(|((c, s), o)| (crate::lines::cents(c + o), s.max(overhead.status)));
    let no_base = if cost.is_none() { no_cost.to_string() } else { format!("profit is taken on the job cost and the overhead together, and the overhead has no figure: {}", overhead.note) };
    let profit = percent_of(with_overhead, &no_base, markup.as_ref().map(|m| &m.profit), "profit", "(job cost + overhead) × profit ÷ 100");
    let price = match (cost, overhead.value, profit.value) {
        (Some((c, s)), Some(o), Some(p)) => crate::lines::dollars(Some(c + o + p), &[s, overhead.status, profit.status], "job cost + overhead + profit", &inputs),
        (None, _, _) => Derived::refused("$", "job cost + overhead + profit", &inputs, no_cost),
        (_, None, _) => Derived::refused("$", "job cost + overhead + profit", &inputs, &overhead.note),
        (_, _, None) => Derived::refused("$", "job cost + overhead + profit", &inputs, &profit.note),
    };

    // A price over a job cost that leaves lines out is the price of what is in it, and
    // says so on its own line: it is not the price of the job.
    let mut price = price;
    if let (Some(_), n @ 1..) = (price.value, job_cost.left_out.len()) {
        let of_allowances = allowances.left_out.len();
        let left = lines_and_allowances(n - of_allowances, of_allowances);
        price.note = format!("{left} not in the price, named below");
    }
    // A copy sent with the builder's price has that price and no other (call 533).
    if let Some(sent) = crate::copyback::price_sent(job) {
        price = sent.stands();
    }
    // The suppliers, side by side, over the lines made of a material: those in the totals, and those under an allowance.
    type AtEach = (MoneyTotal, Vec<(String, MoneyTotal)>);
    let side_by_side = |of_material: Vec<&SheetLine>| -> AtEach {
        let at_generic = total_of(&of_material.iter().map(|l| (label(l), &l.amount)).collect::<Vec<_>>());
        let at_supplier = suppliers
            .iter()
            .map(|s| {
                // Why a line has no figure at this supplier: the line has none at all (and says
                // why itself), or this supplier has not quoted what it is made of.
                let none: Vec<Derived> = of_material
                    .iter()
                    .map(|l| match l.amount.value {
                        // A line of 0 comes to nothing at any supplier's price, quoted or not.
                        _ if l.amount.note == crate::lines::ZERO_QUANTITY => Derived::refused("$", "", &[], crate::lines::ZERO_QUANTITY),
                        None => Derived::refused("$", "", &[], &format!("the line has no figure at any price: {}", l.amount.note)),
                        Some(_) => Derived::refused("$", "", &[], &format!("{s} has not quoted {}", l.material.as_ref().filter(|m| !m.is_empty()).map(|m| format!("{m:?}")).unwrap_or_else(|| "its material".into()))),
                    })
                    .collect();
                // A held quote counts as none, and says that it is held (call 538).
                let none: Vec<Derived> = of_material.iter().zip(none).map(|(l, none)| l.quotes.get(s).filter(|d| held(d)).map(|d| Derived::refused("$", "", &[], &d.note)).unwrap_or(none)).collect();
                let parts: Vec<Part> = of_material.iter().zip(&none).map(|(l, none)| (label(l), l.quotes.get(s).filter(|d| !held(d)).unwrap_or(none))).collect();
                (s.clone(), total_of(&parts))
            })
            .collect();
        (at_generic, at_supplier)
    };
    let (at_generic, at_supplier) = side_by_side(on.iter().copied().filter(|l| l.material.is_some()).collect());
    let (under_generic, under_supplier) = side_by_side(lines.iter().filter(|l| l.under_allowance && l.material.is_some()).collect());
    let at_nothing = on.iter().filter(|l| l.amount.value.is_some() && l.amount.note == crate::lines::ZERO_PRICE).count();
    let of_nothing = on.iter().filter(|l| l.amount.note == crate::lines::ZERO_QUANTITY).count();
    let mut est = Estimate { lines, awards: Vec::new(), columns, classes, not_classed, allowances, allowance_on, allowances_standing, carried_by_lines, carried_in_all, allowances_out, job_cost, divisions, no_division, markup, overhead, profit, price, suppliers, at_generic, at_supplier, under_generic, under_supplier, bills: Vec::new(), at_nothing, of_nothing };
    est.awards = awarded::awards(job, &est);
    est
}

// ---------------------------------------------------------------------------------------
// Two or three layouts side by side (call 154).

/// One figure of one layout: what its own job's takeoff or estimate gives it.
#[derive(Clone, Debug, PartialEq)]
pub enum OptionFigure {
    /// The layout has nothing of this: no such room, no wall of this kind, no work in it.
    None,
    /// It has the thing and the thing has no figure.
    NoFigure,
    Is(f64, Status),
    /// A price over a job cost that has a figure, waiting on a percentage never entered (call 318).
    Needs(PriceNeeds),
}

/// Which part of the table a row belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionGroup {
    Rooms,
    Walls,
    Cost,
    Divisions,
}

#[derive(Clone, Debug)]
pub struct OptionRow {
    pub group: OptionGroup,
    pub label: String,
    /// "SF", "LF", "$" or "lines".
    pub unit: &'static str,
    /// One figure for each layout, in the order they were given.
    pub figures: Vec<OptionFigure>,
    /// The last layout less the first; not worked where either has no value.
    pub difference: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct Options {
    /// Each layout's job title, in the order given.
    pub titles: Vec<String>,
    pub rows: Vec<OptionRow>,
}

impl OptionFigure {
    /// As a figure is written beside its flag: "~368.125 SF", "$5,777.00", "none", "no figure".
    pub fn said(&self, unit: &str) -> String {
        match self {
            OptionFigure::None => "none".to_string(),
            OptionFigure::NoFigure => "no figure".to_string(),
            OptionFigure::Needs(n) => n.said(false).to_string(),
            OptionFigure::Is(x, _) if unit == "lines" => match *x as usize {
                0 => "none".to_string(),
                1 => "1 line".to_string(),
                n => format!("{n} lines"),
            },
            OptionFigure::Is(x, status) => {
                let flag = status.flag().trim_end();
                if unit == "$" { format!("{flag}{}", money(*x)) } else { format!("{flag}{} {unit}", num(*x)) }
            }
        }
    }
}

impl OptionRow {
    /// The difference as a builder writes it: "+62 SF", "-8 LF", "+$1,360.00", "same";
    /// "not worked" where a layout has no value.
    pub fn difference_said(&self) -> String {
        let Some(d) = self.difference else { return "not worked".to_string() };
        let tiny = if self.unit == "$" { 0.005 } else { 0.00005 };
        if d.abs() < tiny {
            return "same".to_string();
        }
        let sign = if d < 0.0 { "-" } else { "+" };
        if self.unit == "lines" {
            return format!("{sign}{} line{}", num(d.abs()), if d.abs() == 1.0 { "" } else { "s" });
        }
        if self.unit == "$" { format!("{sign}{}", money(d.abs())) } else { format!("{sign}{} {}", num(d.abs()), self.unit) }
    }
}

/// The layouts set side by side. Every figure is the one the job's own takeoff and estimate
/// work out (a room's floor area and a wall's plan length as the takeoff adds them, the
/// job cost and each division as the estimate has them); this adds up nothing of its own
/// but the differences. Nothing in a job is changed.
pub fn options(jobs: &mut [&mut Job]) -> Options {
    type Fig = (String, Option<f64>, Status);
    let from_sum = |s: &Sum| match (s.members, s.value) {
        (0, _) => OptionFigure::None,
        (_, Some(x)) => OptionFigure::Is(x, s.status),
        (_, None) => OptionFigure::NoFigure,
    };
    let from_money = |t: &MoneyTotal| match t.value {
        Some(x) => OptionFigure::Is(x, t.status),
        None if t.left_out.is_empty() => OptionFigure::None,
        None => OptionFigure::NoFigure,
    };
    let mut titles = Vec::new();
    // Rooms by name, in the order each is first met; walls by what the work does.
    let mut room_names: Vec<String> = Vec::new();
    let mut rooms: Vec<(Vec<(String, Vec<Fig>)>, Vec<Fig>)> = Vec::new();
    let mut walls: Vec<[Vec<Fig>; 3]> = Vec::new();
    let mut estimates = Vec::new();
    for job in jobs.iter_mut() {
        let root = job.root();
        titles.push(job.world.get::<JobInfo>(root).map(|i| i.title.clone()).unwrap_or_default());
        let (mut by_name, mut all): (Vec<(String, Vec<Fig>)>, Vec<Fig>) = (Vec::new(), Vec::new());
        let mut by_work: [Vec<Fig>; 3] = Default::default();
        let w = &job.world;
        for &e in &job.order {
            let (Some(n), Some(kind)) = (w.get::<Node>(e), w.get::<Kind>(e)) else { continue };
            let figure = |name: &str| w.get::<Measure>(e).and_then(|m| m.0.get(name)).map(|d| (n.path.clone(), d.value, d.status)).unwrap_or((n.path.clone(), None, Status::Unknown));
            match kind {
                Kind::Room => {
                    let f = figure("floor_area");
                    if !room_names.contains(&n.name) {
                        room_names.push(n.name.clone());
                    }
                    match by_name.iter_mut().find(|(name, _)| *name == n.name) {
                        Some((_, v)) => v.push(f.clone()),
                        None => by_name.push((n.name.clone(), vec![f.clone()])),
                    }
                    all.push(f);
                }
                Kind::Wall => {
                    // A thing with no mark is new; a temporary wall is counted with the new.
                    let at = match w.get::<Work>(e).and_then(|k| k.status.value) {
                        None | Some(WorkStatus::New) | Some(WorkStatus::Temporary) => 0,
                        Some(WorkStatus::Existing) => 1,
                        Some(WorkStatus::Demolish) => 2,
                    };
                    by_work[at].push(match crate::building::wall_read(w, e) {
                        Some(read) => (n.path.clone(), read.length.value, read.length.status),
                        None => figure("plan_length"),
                    });
                }
                _ => {}
            }
        }
        rooms.push((by_name, all));
        walls.push(by_work);
        estimates.push(estimate(job));
    }
    let mut rows: Vec<OptionRow> = Vec::new();
    let mut push = |group: OptionGroup, label: String, unit: &'static str, figures: Vec<OptionFigure>| {
        let difference = match (figures.first(), figures.last()) {
            (Some(OptionFigure::Is(a, _)), Some(OptionFigure::Is(b, _))) if figures.len() > 1 => Some(crate::value::round4(b - a)),
            _ => None,
        };
        rows.push(OptionRow { group, label, unit, figures, difference });
    };
    for name in &room_names {
        let figures = rooms.iter().map(|(by_name, _)| by_name.iter().find(|(n, _)| n == name).map(|(_, f)| from_sum(&sum_of("SF", f))).unwrap_or(OptionFigure::None)).collect();
        push(OptionGroup::Rooms, name.clone(), "SF", figures);
    }
    push(OptionGroup::Rooms, "all rooms".into(), "SF", rooms.iter().map(|(_, all)| from_sum(&sum_of("SF", all))).collect());
    for (at, label) in ["walls, new (with temporary)", "walls, existing to remain", "walls, to demolish"].into_iter().enumerate() {
        push(OptionGroup::Walls, label.into(), "LF", walls.iter().map(|w| from_sum(&sum_of("LF", &w[at]))).collect());
    }
    push(OptionGroup::Cost, "job cost".into(), "$", estimates.iter().map(|e| match e.job_cost.value { Some(x) => OptionFigure::Is(x, e.job_cost.status), None => OptionFigure::NoFigure }).collect());
    // The price, as the estimate has it (call 318): an owner is quoted the price, not the job cost. Where it waits on a percentage it says which.
    push(
        OptionGroup::Cost,
        "price".into(),
        "$",
        estimates
            .iter()
            .map(|e| match (e.price.value, price_needs(e)) {
                (Some(x), _) => OptionFigure::Is(x, e.price.status),
                (None, Some(n)) => OptionFigure::Needs(n),
                (None, None) => OptionFigure::NoFigure,
            })
            .collect(),
    );
    // What each job cost leaves out, and so each price over it: the lines the estimate has no figure for (call 157). It stands
    // under both and names both, so that neither is set beside another as if it were whole (call 318, point 8).
    push(OptionGroup::Cost, "left out of job cost and price".into(), "lines", estimates.iter().map(|e| OptionFigure::Is(e.job_cost.left_out.len() as f64, Status::Known)).collect());
    for (i, d) in Division::ALL.iter().enumerate() {
        let totals: Vec<&MoneyTotal> = estimates.iter().map(|e| &e.divisions[i].total).collect();
        if totals.iter().any(|t| t.members > 0 || !t.left_out.is_empty()) {
            push(OptionGroup::Divisions, format!("{:>2} {}", d.number(), d.title()), "$", totals.into_iter().map(from_money).collect());
        }
    }
    // What the job cost holds that is in none of the sixteen is said, so the rows add up.
    let others: [(&str, fn(&Estimate) -> &MoneyTotal); 2] = [("Allowances", |e| &e.allowances), ("in no division", |e| &e.no_division)];
    for (label, of) in others {
        let totals: Vec<&MoneyTotal> = estimates.iter().map(of).collect();
        if totals.iter().any(|t| t.members > 0 || !t.left_out.is_empty()) {
            push(OptionGroup::Divisions, label.into(), "$", totals.into_iter().map(from_money).collect());
        }
    }
    Options { titles, rows }
}
