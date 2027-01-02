//! The verify-in-field list: each question the job still asks of the building, where it
//! is, what to measure or check to settle it, and the dollars riding on it.
//!
//! A question is one of three things (DECISIONS.md call 54; contract 487R2):
//!
//! * a thing with a value that can be measured or checked on site and is not Known;
//! * a clash that rests on anything not Known (one that rests only on what is Known is
//!   a finding, and is not on this list);
//! * a roof that does not meet its walls at their outside face, as sure as the two heights: it stays, Known or
//!   not, until the two meet or somebody changes one, since nothing is moved to make them.
//!
//! The dollars riding on a thing are what the estimate's lines come to that its values
//! can move (call 462): each value asked is put off and the figures worked again
//! (`riding`), and an allowance is a line like any other. Where they cannot be worked out (a line with no price or no quantity
//! yet, a value the job will not have moved) that is said, and never that there are none (call 533). The dollars riding on a clash are
//! what the lines on the two things in it come to. A question nothing priced rests on has
//! no dollars, which is not $0.00. A clash that rests only on what is Known is a finding:
//! it asks nothing, and is kept beside the list with what sits on it. Nothing here is kept beside the job: it is read from the figures the job
//! already works out and from what each says it rests on.

use std::collections::{BTreeMap, BTreeSet};

use crate::building::clash::{self, ClashKind};
use crate::building::hand::{HAND, OPENS};
use crate::riding::{self, Figure, Priced, Try};
use crate::value::Status;
use crate::{formula, view, Cost, Job, Kind, Measure, P3};

/// What two things in the same space are, for a question that is a clash.
#[derive(Clone, Debug, PartialEq)]
pub struct Between {
    pub other: String,
    pub other_name: String,
    pub how: ClashKind,
    /// A run through a wall or a floor: a hole to cut, not two things in each other's
    /// way. Where it is is still to verify; nothing priced rides on the hole itself.
    pub through: bool,
    /// The holes of a run that goes through a floor's joists, said (call 462, E).
    pub joists: Option<String>,
    /// How a thing is in a door's way, said (call 462, E).
    pub door_way: Option<String>,
    /// How far one is into the other, or apart, in feet, when that is worked out.
    pub by: Option<f64>,
    /// Everything it rests on is Known: a finding, not a question.
    pub found: bool,
    /// Where, in feet: east, north, height above the datum.
    pub at: P3,
}

impl Between {
    /// How the two things meet, in a few words, the same on every sheet (call 467 point 1). `by` says how far one is in
    /// the other, the way the sheet writes it.
    pub fn meets_said(&self, by: impl Fn(f64) -> String) -> String {
        if self.door_way.is_some() {
            "in the door's way".to_string()
        } else if self.joists.is_some() {
            "across the joists".to_string()
        } else {
            format!("hard clash{}", self.by.map(by).unwrap_or_default())
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    /// The thing to go to: the thing itself, or the first of the two in a clash.
    pub path: String,
    pub name: String,
    pub kind: Kind,
    /// The storey it is on, by name; a storey's own name for a storey.
    pub storey: String,
    /// The room it is in, by name, where a room's outline on that storey holds the
    /// place it is at. None for a thing in no room (a wall, a thing outside, a roof). For
    /// a clash, the clash list's words: "bath", "in the wall of bath" (call 490).
    pub room: Option<String>,
    /// Where it is, in the clash list's own words (call 566): the level, the room or the wall, and how far from the room's corner.
    /// None for a thing that is a line or an outline of the plan itself, and for a type.
    pub at: Option<clash::Whereabouts>,
    /// For a type's row: each thing of the type, by its name and its level. The row stands for all of them.
    pub stands_for: Vec<(String, String)>,
    /// For a clash: what it is with.
    pub clash: Option<Between>,
    /// For a thing in a wall that comes down (call 160): which wall, and where.
    pub in_the_way: Option<crate::hidden::InTheWay>,
    /// For a roof that does not meet its walls (contract 487R2, call 505): by how much, and which walls.
    pub eave_off: Option<crate::building::EaveOff>,
    /// What to measure (true) or check (false) to settle it: each value as the screen
    /// names it, with how sure it is now. Empty for a clash, whose two things each
    /// have a row of their own when they have such a value.
    pub values: Vec<(String, Status, bool)>,
    /// What rides on each of `values`, in their order: the lines that value can move. None
    /// where it can move none (a door's sill, an upper level nothing stands on).
    pub on_values: Vec<Option<f64>>,
    /// Why what rides on each of `values` is not worked out, in their order, where it is not and there may be some: "3 lines have no
    /// price yet". None where it is, and where nothing rides on it (call 533).
    pub not_worked: Vec<Option<String>>,
    /// Which of its thing's values this row asks, where the thing has two rows: "footprint, pitch and overhang" (call 533).
    pub asks: Option<String>,
    /// What rides on it, to the cent. None when nothing priced rests on it.
    pub dollars: Option<f64>,
    pub dollars_status: Status,
    /// Where these dollars are already on a row above: that row, as the list names it. Its lines are this one's too, all of them (a
    /// roof and its plane, a wall and the type it is), so the two are never added (contract 490E, call 490 point 5). The figure
    /// is kept in `dollars`: the order and the total are as they were.
    pub with: Option<String>,
    /// How many of the estimate's lines that is.
    pub lines: usize,
    /// Lines that ride on it and have no figure yet (no price entered): they are in
    /// no dollar figure here, and are counted so that is said (J17A-7).
    pub unpriced: usize,
    /// Of those, the ones that have a price and no quantity (a room no walls close round).
    pub no_quantity: usize,
    /// What the program says of a wall the work opens besides the values to check (call
    /// 176): what stands on it, and which opening's header is to be sized. Each is a
    /// sentence, with what it is worked from. And what the field said of a value that is
    /// not as drawn (call 461 point 4), with who, the day and the sheet.
    pub also: Vec<String>,
    /// The lines its dollars are, each once, in the order of the estimate (538E).
    pub on_lines: Vec<RowLine>,
}

/// One line of the estimate under a row of the list: the thing it is on, by its path, the line, and what it comes to, or why nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct RowLine {
    pub path: String,
    pub line: String,
    pub amount: Option<f64>,
    pub status: Status,
    pub why: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vif {
    /// Largest first; ties in the job's order; those with no dollars last, clashes
    /// before things.
    pub questions: Vec<Question>,
    /// What rides on all of them together, each line counted once. None when nothing does.
    pub riding: Option<f64>,
    pub riding_status: Status,
    pub riding_lines: usize,
    /// Lines that ride on some question and have no figure yet, each counted once.
    pub riding_unpriced: usize,
    /// Of those, the ones that have a price and no quantity.
    pub riding_no_quantity: usize,
    /// What rides on them is the job's whole cost.
    pub whole_price: bool,
    /// The clashes that are findings: two things in the same space with everything they rest
    /// on Known. Largest first. Nothing is left to verify in them; one of the two has to move.
    pub findings: Vec<Question>,
    /// What sits on the findings, each line counted once; how many lines; and how much of it
    /// rides on a question too.
    pub on_findings: Option<f64>,
    pub on_findings_status: Status,
    pub on_findings_lines: usize,
    pub on_both: Option<f64>,
    /// Why the clashes could not be worked out, when they could not: the list is then
    /// of things only, and says so.
    pub clashes_not_tested: Option<String>,
}

impl Default for Vif {
    fn default() -> Vif {
        Vif { questions: Vec::new(), riding: None, riding_status: Status::Known, riding_lines: 0, riding_unpriced: 0, riding_no_quantity: 0, whole_price: false, findings: Vec::new(), on_findings: None, on_findings_status: Status::Known, on_findings_lines: 0, on_both: None, clashes_not_tested: None }
    }
}

/// A wall's outside corners, as the list asks for them where they cannot be worked (538E).
const OUTSIDE_CORNERS: &str = "outside corners";

/// One line of the estimate as this list needs it: its place, what it comes to, and
/// the things its quantity is worked from.
struct Line {
    key: (String, String),
    on: String,
    /// None: the line has no figure yet.
    /// (`nothing`: and it waits for none, its quantity being 0.)
    amount: Option<f64>,
    nothing: bool,
    /// It has a price, and no quantity to put it on.
    no_quantity: bool,
    /// Why it has no figure, as the estimate says it.
    why: String,
    /// Its wall's outside corners are not worked, and how to give them (538E).
    corners: Option<String>,
    /// How sure its dollars are (its price and its quantity together).
    status: Status,
    /// How sure its quantity is: what a measurement can make surer.
    quantity: Status,
    /// Its quantity and its dollars are Known and its thing is not: the estimate marks it for its thing alone, and what is found of the
    /// thing on site makes it Known (call 550). A line at an Assumed price is not one: no tape makes it surer (call 83).
    by_its_thing: bool,
    rests: BTreeSet<String>,
    /// Its quantity is worked from a measure typed on the line that is not Known: a tape
    /// on the building settles it (call 167).
    typed: bool,
    /// The figure it is worked from, to see whether a value moves it.
    figure: Figure,
    /// It is worked from a count by layout: studs, joists, rafters.
    by_count: bool,
    /// On a door, it buys what is ordered by the door's hand: a line in Doors and Windows that is not labor (the unit, its hardware,
    /// a subcontractor's door installed). Call 564.
    by_hand: bool,
}

/// Whether a figure named of a thing is a count the program lays out.
fn by_count(job: &mut Job, path: &str, names: &[String]) -> bool {
    job.find(path).and_then(|e| job.world.get::<Measure>(e)).is_some_and(|m| names.iter().filter_map(|n| m.0.get(n)).any(|d| d.unit == "EA"))
}

/// What the figures named of a thing rest on (the thing itself, and each thing they say they
/// are worked from), and how sure the least sure of them is. One walk, for a cost line's
/// quantity and for an allowance's alike.
fn rests_on(job: &mut Job, path: &str, names: &[String], on_walls: &BTreeMap<String, Vec<String>>) -> (BTreeSet<String>, Status) {
    let (mut rests, mut sure) = (BTreeSet::new(), Status::Known);
    if let Some(measure) = job.find(path).and_then(|e| job.world.get::<Measure>(e)) {
        for (name, d) in names.iter().filter_map(|n| measure.0.get(n).map(|d| (n, d))) {
            sure = sure.max(d.status);
            rests.insert(path.to_string());
            // The area or the edge of a floor laid by its walls rests on them and their types (calls 460, 467).
            if name == "plan_area" || name == "perimeter" {
                rests.extend(on_walls.get(path).into_iter().flatten().cloned());
            }
            rests.extend(d.inputs.iter().map(|i| i.split('#').next().unwrap_or("").to_string()));
        }
    }
    (rests, sure)
}

/// What an answer to one value can move.
enum Moves {
    /// What the thing is: everything priced on it, and every line worked from it (call 59).
    All,
    /// The same, and what is priced on the openings in it: whether a wall stays or goes.
    AllAndOpenings,
    /// Every line in question that is worked from the thing.
    Worked,
    /// A door's hand: what is ordered by it (call 564).
    ByHand,
    /// Nothing: no figure is worked from it.
    Nothing,
    /// The value is put off and the figures worked again.
    Try,
    /// The value is measured a step off on a copy of the job, for more than the figures follow it (`riding::measured`).
    Measure,
}

/// How what a value can move is found. A type, a size, what a thing is: call 59. A line on the
/// plan, a boundary, a slope is a shape other lines are worked from. A length or a place is tried.
fn how_it_moves(job: &mut Job, path: &str, label: &str, length: bool) -> Moves {
    match label {
        "work" => Moves::AllAndOpenings,
        l if l == crate::hidden::BEARING || l == crate::hidden::IN_THE_WALL => Moves::AllAndOpenings,
        "type" | "what it is" | "size" | OPENS => Moves::All,
        // The yard's unit and its hardware are ordered by hand (`record/research/survey-door-hand-1225.md`); no stud moves with it.
        HAND | "hinge" | "swing" => Moves::ByHand,
        "system" | "number" => Moves::Nothing,
        // The eave line goes out and in with it, and every plane is solved again (call 511).
        "overhang" => Moves::Measure,
        // A wall held at a face moves its center line and one a floor is laid by moves the floor; every wall it meets and every room
        // beside it is another size.
        "wall thickness" => Moves::Measure,
        // Nothing is worked from it as it stands (call 505): what rides on a roof off its walls is on that row.
        "height above plate" => Moves::Nothing,
        l if !length && l.starts_with("connection ") => Moves::Nothing,
        l if (length || l == "position" || l == "turned") && riding::can_try(job, path, l) => Moves::Try,
        _ => Moves::Worked,
    }
}

/// A measure typed on a cost line (a value entered in LF, SF, SQ, CY or EA, and named by
/// the line's formula) that is not Known: what to measure, as the list names it, and how
/// sure it is. An assembly's rule values (a strip's width, a swell) are not in these
/// units and are the estimator's allowances, not a question of the site.
fn typed_unsure(line: &crate::CostLine) -> Option<(String, Status)> {
    typed_unsure_named(line).map(|(_, label, status)| (label, status))
}

/// The same, with the name the value is entered under on the line: what `measure_on_line` is
/// given to put a measurement on it (the field sheet's reference names it, call 234).
pub(crate) fn typed_unsure_named(line: &crate::CostLine) -> Option<(String, String, Status)> {
    let names = formula::parse(&line.quantity).map(|e| formula::names(&e)).unwrap_or_default();
    let mut unsure: Vec<(&String, &crate::Val<crate::units::Len>)> = line.inputs.iter().filter(|(n, v)| names.contains(n) && crate::units::is_measure_unit(&v.unit) && v.status != Status::Known).collect();
    unsure.sort_by(|a, b| a.0.cmp(b.0));
    let (name, v) = unsure.first()?;
    let typed = match &v.value {
        Some(len) => crate::units::show_length(len, &v.unit),
        None => "no figure yet".to_string(),
    };
    Some(((*name).clone(), format!("\"{}\" ({typed})", line.description), v.status))
}

pub fn vif(job: &mut Job) -> Vif {
    let elements = view::elements(job);
    let estimate = view::estimate(job);
    let storeys = crate::building::storeys_of(job);
    let opened = crate::hidden::opened_walls(&mut job.world);
    // What stands on a wall the work opens, and the headers of the openings it cuts (call 176).
    let mut carried = crate::carries::asked(job);
    for (wall, mut sentences) in crate::carries::headers_asked(job) {
        carried.entry(wall).or_default().append(&mut sentences);
    }
    // A fitting that cut a run and whose place is not Known is asked once for both pieces' lengths (call 484).
    let mut cuts = job.world.query::<(&crate::Node, &crate::building::Fitting, &crate::building::Placed)>();
    for (node, fitting, placed) in cuts.iter(&job.world) {
        if !fitting.cut.is_empty() && placed.at.status != Status::Known {
            carried.entry(node.path.clone()).or_default().push("the pieces add to the run's length wherever the cut is".to_string());
        }
    }
    let names: BTreeMap<&str, &str> = elements.iter().map(|e| (e.path.as_str(), e.name.as_str())).collect();
    let storey_name = |path: &str, kind: Kind| -> String {
        if kind == Kind::Storey {
            return names.get(path).copied().unwrap_or(path).to_string();
        }
        storeys.get(path).and_then(|s| names.get(s.as_str()).copied()).unwrap_or("").to_string()
    };

    // The planes a roof's footprint was solved into, each with its roof.
    let solved_from: BTreeMap<String, String> = {
        let mut q = job.world.query::<(&crate::components::Node, &crate::components::Solved)>();
        q.iter(&job.world).map(|(n, s)| (n.path.clone(), s.from.clone())).collect()
    };

    // What was traced over each drawing, each thing with its drawing: a figure traced
    // rests on the sheet's scale as well as on the thing it was traced as.
    let mut laid_openings: BTreeSet<String> = BTreeSet::new();
    let traced_over: BTreeMap<String, String> = {
        let drawings: Vec<String> = elements.iter().filter(|e| e.kind == Kind::Drawing).map(|e| e.path.clone()).collect();
        let mut over = BTreeMap::new();
        for drawing in drawings {
            // What was traced over it, and what was laid from its sheet by `find-walls --lay`: walls, doors and windows (call 191 item 14).
            let mut standing = crate::plans::traced_over(job, &drawing).unwrap_or_default();
            let laid = crate::plans::laid_from(job, &drawing).unwrap_or_default();
            // A door or window laid from the sheet is priced by count and names no measure, but its place along its wall is the sheet's:
            // its lines ride on the scale (call 191 item 16).
            laid_openings.extend(laid.iter().filter(|p| elements.iter().any(|e| &e.path == *p && matches!(e.kind, Kind::Door | Kind::Window))).cloned());
            standing.extend(laid);
            for thing in standing {
                over.insert(thing, drawing.clone());
            }
        }
        over
    };

    // A floor laid by its walls is measured at its walls: what each of its lines rests on is them, and their types (call 460).
    let by_walls = crate::editing::floors_on_their_walls(job);
    let on_walls: BTreeMap<String, Vec<String>> = by_walls
        .iter()
        .map(|(floor, (walls, _))| {
            let types: Vec<String> = walls.iter().filter_map(|w| job.find(w).and_then(|e| job.world.get::<crate::Wall>(e)).and_then(|w| w.type_name.value.clone())).collect();
            (floor.clone(), walls.iter().cloned().chain(types).collect())
        })
        .collect();

    // Each thing's type, by the thing's path: a wall's, an opening's, a floor's, a run's, a post's.
    let type_of: BTreeMap<String, String> = {
        let mut of = BTreeMap::new();
        macro_rules! typed {
            ($c:ty) => {{
                let mut q = job.world.query::<(&crate::Node, &$c)>();
                of.extend(q.iter(&job.world).filter_map(|(n, c)| Some((n.path.clone(), c.type_name.value.clone()?))));
            }};
        }
        typed!(crate::Wall);
        typed!(crate::Opening);
        typed!(crate::building::Floor);
        typed!(crate::building::Segment);
        typed!(crate::building::Stood);
        of
    };

    // The things of each type, by the type's path: each by its name and its level, in the job's order (call 566).
    let stands_for: BTreeMap<String, Vec<(String, String)>> = {
        let mut of: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for e in &job.order {
            let Some(n) = job.world.get::<crate::Node>(*e) else { continue };
            if let Some(t) = type_of.get(&n.path) {
                of.entry(t.clone()).or_default().push((n.name.clone(), storey_name(&n.path, Kind::Wall)));
            }
        }
        of
    };

    // Each wall's type, for what is worked from the wall's faces: a room's clear size, and so its floor, its board, its paint and its
    // base (call 533).
    let mut type_of_wall: BTreeMap<String, String> = BTreeMap::new();
    let mut walls = job.world.query::<(&crate::Node, &crate::Wall)>();
    for (node, wall) in walls.iter(&job.world) {
        type_of_wall.extend(wall.type_name.value.clone().map(|of| (node.path.clone(), of)));
    }
    let and_their_types = |rests: &mut BTreeSet<String>| {
        let types: Vec<String> = rests.iter().filter_map(|p| type_of_wall.get(p)).cloned().collect();
        rests.extend(types);
    };

    // Every line that is in the totals, with what its quantity is worked from: the things
    // the measures its formula names say they rest on. A line under a standing allowance is
    // not: the allowance rides, below, and the line is not beside it (call 456).
    let mut lines: Vec<Line> = Vec::new();
    for sheet in estimate.lines.iter().filter(|l| l.counts()) {
        let amount = sheet.amount.value;
        let Some(e) = job.find(&sheet.path) else { continue };
        let line = job.world.get::<Cost>(e).and_then(|c| c.lines.iter().find(|l| l.description == sheet.description));
        let typed = line.is_some_and(|l| typed_unsure(l).is_some());
        let names = line.and_then(|l| formula::parse(&l.quantity).ok()).map(|expr| formula::names(&expr)).unwrap_or_default();
        let corners = line.and_then(|l| crate::trim::corners_not_known(job, e, l));
        let (mut rests, _) = rests_on(job, &sheet.path, &names, &on_walls);
        and_their_types(&mut rests);
        let by_count = by_count(job, &sheet.path, &names);
        if laid_openings.contains(&sheet.path) {
            rests.insert(sheet.path.clone());
        }
        // What rests on a plane solved from a roof's footprint rests on that roof: the
        // footprint and the pitches are the roof's, and it is at the roof that they
        // are checked (J22A-18).
        for roof in rests.iter().filter_map(|p| solved_from.get(p)).cloned().collect::<Vec<_>>() {
            rests.insert(roof);
        }
        // And what rests on a thing traced over a drawing rests on that drawing's scale.
        for drawing in rests.iter().filter_map(|p| traced_over.get(p)).cloned().collect::<Vec<_>>() {
            rests.insert(drawing);
        }
        lines.push(Line { key: (sheet.path.clone(), sheet.description.clone()), on: sheet.path.clone(), amount, status: if amount.is_some() { crate::sure::sum_sure(sheet.sure()) } else { sheet.priced.status }, quantity: sheet.quantity.status, by_its_thing: sheet.thing != Status::Known && sheet.priced.status == Status::Known && sheet.unit_cost.as_ref().is_none_or(|u| u.status == Status::Known), rests, typed, nothing: crate::lines::waits_for_none(&sheet.amount), no_quantity: amount.is_none() && sheet.quantity.value.is_none() && (sheet.priced.value.is_some() || (corners.is_some() && sheet.unit_cost.as_ref().is_some_and(|c| c.value.is_some()))), why: sheet.amount.note.clone(), corners, figure: Figure::Line(sheet.description.clone()), by_count, by_hand: sheet.division == Some(crate::components::Division::DoorsAndWindows) && sheet.class != Some(crate::components::Class::Labor) });
    }
    // What is carried as an allowance (a thing priced by an allowance until its every
    // line is priced) rides as a line does: it is an area or a length times a rate, and where
    // the thing it is on is not Known a tape can move it (call 123; J27A-11: the
    // largest number in a job was in no dollar figure of this list).
    for (path, _, d) in &estimate.allowance_on {
        // The figure it is a rate on: what a tape can make surer. The rate is not a thing to tape.
        // An allowance for each of a thing set down is a count of it, as a line of 1 EA on it is.
        let name = job.kind(path).and_then(Kind::priced_by).map_or("", |(name, _)| name);
        let names: Vec<String> = if name.is_empty() { Vec::new() } else { vec![name.to_string()] };
        let (mut rests, quantity) = rests_on(job, path, &names, &on_walls);
        rests.insert(path.clone());
        and_their_types(&mut rests);
        for roof in rests.iter().filter_map(|p| solved_from.get(p)).cloned().collect::<Vec<_>>() {
            rests.insert(roof);
        }
        for drawing in rests.iter().filter_map(|p| traced_over.get(p)).cloned().collect::<Vec<_>>() {
            rests.insert(drawing);
        }
        lines.push(Line { key: (path.clone(), "its allowance".to_string()), on: path.clone(), amount: d.value, status: if d.value.is_some() { crate::sure::sum_sure(d.status) } else { d.status }, quantity, by_its_thing: false, rests, typed: false, nothing: false, no_quantity: d.value.is_none(), why: d.note.clone(), corners: None, figure: Figure::Allowance(name), by_count: name.is_empty() && by_count(job, path, &names), by_hand: false });
    }
    let cents = crate::lines::cents;
    // Of the lines with no figure yet, those that have a price and no quantity.
    let without_quantity = |picked: &[&Line]| picked.iter().filter(|l| l.amount.is_none() && !l.nothing && l.no_quantity).count();
    let on_lines = |picked: &[&Line]| -> Vec<RowLine> { picked.iter().map(|l| RowLine { path: l.key.0.clone(), line: l.key.1.clone(), amount: l.amount.map(cents), status: l.status, why: l.why.clone() }).collect() };
    let sum = |picked: &[&Line]| -> (Option<f64>, Status, usize, usize) {
        let unpriced = picked.iter().filter(|l| l.amount.is_none() && !l.nothing).count();
        let priced: Vec<&&Line> = picked.iter().filter(|l| l.amount.is_some()).collect();
        if priced.is_empty() {
            return (None, Status::Known, 0, unpriced);
        }
        (Some(cents(priced.iter().filter_map(|l| l.amount).sum())), priced.iter().map(|l| l.status).max().unwrap_or(Status::Known), priced.len(), unpriced)
    };

    // What is in a wall rides with it: the doors and windows in each wall (call 180, A6).
    let openings_of: BTreeMap<String, Vec<String>> = {
        let mut q = job.world.query::<(&crate::components::Node, &Kind)>();
        let mut m: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (n, k) in q.iter(&job.world) {
            if let (true, Some(parent)) = (k.is_opening(), n.parent.as_ref()) {
                m.entry(parent.clone()).or_default().push(n.path.clone());
            }
        }
        m
    };
    // Each with the priced lines its dollars are, by their place in `lines`.
    let mut with: Vec<(Question, BTreeSet<usize>)> = Vec::new();
    let mut without: Vec<Question> = Vec::new();
    let mut counted: BTreeSet<(String, String)> = BTreeSet::new();
    let place = |q: Question, rides: BTreeSet<usize>, with: &mut Vec<(Question, BTreeSet<usize>)>, without: &mut Vec<Question>| {
        if q.dollars.is_some() {
            with.push((q, rides.into_iter().filter(|&i| lines[i].amount.is_some()).collect()));
        } else {
            without.push(q);
        }
    };

    // The clashes that are questions. What rides on one is what is priced on the two
    // things in it: what may have to move.
    let mut clashes_not_tested = None;
    let mut findings: Vec<Question> = Vec::new();
    let mut on_found: BTreeSet<(String, String)> = BTreeSet::new();
    match clash::clashes(job, None) {
        Err(why) => clashes_not_tested = Some(why),
        Ok(found) => {
            // Where each is: the clash list's own sentence (call 490), so that the two lists send a person to one place.
            let (at, holes_at) = clash::places_of(job, &found);
            let where_of = |c: &clash::Clash| c.hole.filter(|_| c.through).and_then(|h| holes_at.get(h)).or_else(|| found.found.iter().position(|x| std::ptr::eq(x, c)).and_then(|i| at.get(i)));
            let between = |c: &clash::Clash| -> Question {
                let picked: Vec<&Line> = if c.through { Vec::new() } else { lines.iter().filter(|l| l.on == c.a || l.on == c.b).collect() };
                let (dollars, dollars_status, n, unpriced) = sum(&picked);
                Question {
                    path: c.a.clone(),
                    name: c.a_name.clone(),
                    kind: c.a_kind,
                    storey: where_of(c).and_then(|w| w.level.clone()).unwrap_or_else(|| storey_name(&c.a, c.a_kind)),
                    room: where_of(c).map(|w| w.room.clone()).filter(|r| !r.is_empty()),
                    at: where_of(c).cloned(),
                    stands_for: Vec::new(),
                    clash: Some(Between { other: c.b.clone(), other_name: c.b_name.clone(), how: c.how, through: c.through, joists: c.hole.and_then(|h| found.holes.get(h)).filter(|h| h.joists.is_some()).map(clash::Hole::said), door_way: c.door_way.as_ref().map(clash::DoorWay::said), by: c.by, at: c.at, found: c.status == Status::Known }),
                    in_the_way: None,
                    eave_off: None,
                    values: Vec::new(),
                    on_values: Vec::new(),
                    not_worked: Vec::new(),
                    asks: None,
                    dollars,
                    dollars_status,
                    with: None,
                    lines: n,
                    unpriced,
                    no_quantity: without_quantity(&picked),
                    also: Vec::new(),
                    on_lines: on_lines(&picked),
                }
            };
            // A hole to cut that is still in question is a question too (J17C-2): it is
            // on the clash list as one to verify, and so it is here. Nothing rides on
            // it in dollars: neither thing has to move, a hole has to be cut.
            // (A hole is one question however many pieces of the run pass through it.)
            let mut holes_seen: BTreeSet<usize> = BTreeSet::new();
            // (A run laid in a floor or a wall is no hole and no clash: it is not a question, call 179 C5.)
            // (Nor is a thing set against another: it is no clash on any sheet, call 462 E. Where it stands is its own question.)
            for c in found.found.iter().filter(|c| c.status != Status::Known && !c.laid_in && !c.set_against) {
                if let Some(h) = c.hole.filter(|_| c.through) {
                    if !holes_seen.insert(h) {
                        continue;
                    }
                }
                let q = between(c);
                if !c.through {
                    counted.extend(lines.iter().filter(|l| l.on == c.a || l.on == c.b).map(|l| l.key.clone()));
                }
                let rides = (0..lines.len()).filter(|&i| !c.through && (lines[i].on == c.a || lines[i].on == c.b)).collect();
                place(q, rides, &mut with, &mut without);
            }
            // Two things in the same space, or one in a door's way, with everything they rest on Known: a finding (calls 462, 467).
            // It asks nothing, and it is not settled: what is priced on the two sits on it. (A hole
            // to cut and a thing set against another are in nobody's way.)
            for c in found.found.iter().filter(|c| c.status == Status::Known && c.how != ClashKind::Clearance && !c.laid_in && !c.through && !c.set_against) {
                on_found.extend(lines.iter().filter(|l| l.on == c.a || l.on == c.b).map(|l| l.key.clone()));
                findings.push(between(c));
            }
        }
    }

    // The things with a value that can be measured or checked and is not Known.
    struct Asked<'a> {
        el: &'a view::ElementRows,
        values: Vec<(String, Status, bool)>,
        /// The lines each value can move, by their place in `lines`.
        picks: Vec<BTreeSet<usize>>,
        /// What rides on the question whatever its values.
        whole: BTreeSet<usize>,
        /// The lines in question that are worked from the thing.
        worked: BTreeSet<usize>,
        others: Vec<(String, Status)>,
        also: Vec<String>,
        /// The values a step could not be measured of, each with why.
        no_step: BTreeMap<usize, String>,
    }
    // What the field found to be another thing and is at the price of what it was: its price is the question (contract 542E).
    let still_priced = crate::found_other::still_priced(job, &estimate);
    let mut asked: Vec<Asked> = Vec::new();
    let mut tries: Vec<Try> = Vec::new();
    let mut tried_for: Vec<(usize, usize)> = Vec::new();
    // Those a step is measured of on a copy: the question, the value of it, and the value to try.
    let mut to_measure: Vec<(usize, usize, Try)> = Vec::new();
    for el in &elements {
        // An item is a thing that can be placed, not a thing in the building: it is
        // on this list only through what is set down from it (J27A-27: a carpenter
        // was sent to measure a sofa nobody had set down).
        if job.find(&el.path).is_some_and(|e| job.world.get::<crate::Item>(e).is_some()) {
            continue;
        }
        let mut labels: Vec<String> = el.rows.iter().filter(|r| !r.derived && !r.label.contains(": ") && r.status != Status::Known).map(|r| r.label.clone()).collect();
        // What a wall the work opens may hide is asked of it, as things to check; of a
        // wall the work does not open nothing is asked (call 160).
        let is_hidden = |l: &String| l == crate::hidden::BEARING || l == crate::hidden::IN_THE_WALL;
        let asked_hidden: Vec<String> = if opened.contains_key(&el.path) { labels.iter().filter(|l| is_hidden(l)).cloned().collect() } else { Vec::new() };
        labels.retain(|l| !is_hidden(l));
        // The walls of a floor laid by them are asked for, and not its boundary; which line of them it goes to is asked
        // where it was guessed (call 466 point 4).
        if el.kind == Kind::Floor {
            let at_its_walls = by_walls.get(&el.path).is_some_and(|(_, sure)| *sure != Status::Known);
            labels.retain(|l| !(at_its_walls && l == "boundary"));
        }
        // A door there already, or to come down, is bought by nobody: its row says its hand and it is asked nothing of it
        // (call 485, the lead's ruling on 485D).
        if job.find(&el.path).is_some_and(|e| view::work_place(&job.world, e) != 0) {
            labels.retain(|l| !matches!(l.as_str(), HAND | "hinge" | "swing"));
        }
        // A measure typed on a line that is not Known is a measurement of the building,
        // and a field question under its thing, by the line and what was typed (call 167).
        let typed: Vec<(String, Status)> = match job.find(&el.path) {
            Some(e) => job.world.get::<Cost>(e).map(|c| c.lines.iter().filter_map(typed_unsure).collect()).unwrap_or_default(),
            None => Vec::new(),
        };
        let mut also: Vec<String> = carried.get(&el.path).cloned().unwrap_or_default();
        let to_price = still_priced.iter().find(|s| s.path == el.path);
        // A wall whose outside corners are not worked is asked for them, for the lines priced by them alone (538E).
        let cornered: BTreeSet<usize> = (0..lines.len()).filter(|&i| lines[i].on == el.path && lines[i].corners.is_some()).collect();
        if labels.is_empty() && asked_hidden.is_empty() && typed.is_empty() && also.is_empty() && cornered.is_empty() && to_price.is_none() {
            continue;
        }
        let taken = crate::editing::takes_among(job, &el.path, &labels);
        let sure = |label: &str| el.rows.iter().find(|r| r.label == label).map(|r| r.status).unwrap_or(Status::Unknown);
        let mut values: Vec<(String, Status, bool)> = taken.into_iter().map(|(label, length)| (label.clone(), sure(&label), length)).collect();
        // A door whose hand nobody has said: it is ordered by its hand, so what is priced on it rides on that (call 485).
        if labels.iter().any(|l| l == HAND) {
            values.push((HAND.to_string(), Status::Unknown, false));
        }
        // Which line of its walls a floor is measured to, where that is a guess: asked whether or not anything on it is
        // priced (call 466 point 4). `set <floor> edge` answers it.
        if el.kind == Kind::Floor && labels.iter().any(|l| l == "edge") && !values.iter().any(|v| v.0 == "edge") {
            values.push(("edge".to_string(), sure("edge"), false));
        }
        // What `measure` does not take on it and is not Known. It is asked, as a thing to check,
        // where priced lines in question rest on the thing and nothing else asked moves them: left
        // off, an estimator sorting his field questions by dollars is never sent to it (J22A-18
        // was a roof drawn in the window, which `measure` now reaches; this is for whatever it
        // does not). A plane solved from a roof's footprint is not one of those: what is left in
        // question on it is the roof's, and the roof is on the list with it. Nor is a drawing
        // whose scale has been checked: where the sheet sits on the plan is not a thing to find
        // on site. What says what it is priced as, or where it is filed, is not checked on site.
        let not_on_site = |label: &str| {
            let l = label.to_lowercase().replace('_', " ");
            ["cost code", "assembly", "condition", "wbs", "material", "allowance"].iter().any(|w| l.contains(w))
        };
        let others: Vec<(String, Status)> = if solved_from.contains_key(&el.path) || el.kind == Kind::Drawing { Vec::new() } else { labels.iter().filter(|l| !values.iter().any(|v| v.0 == **l) && !not_on_site(l)).map(|l| (l.clone(), sure(l))).collect() };
        // What was typed on a line to measure: that line's dollars ride on it.
        let measured_on = values.len();
        values.extend(typed.iter().map(|(label, status)| (label.clone(), *status, true)));
        let hidden_from = values.len();
        // Everything priced on the wall rides on what it is, as on what any thing is.
        values.extend(asked_hidden.iter().map(|label| (label.clone(), sure(label), false)));
        let corners_from = values.len();
        if !cornered.is_empty() {
            values.push((OUTSIDE_CORNERS.to_string(), Status::Unknown, false));
        }

        // What each can move. What rides on a measurement is a line whose quantity is itself in
        // question: a line of a Known length at an Assumed price is not made surer by a tape, and
        // its dollars do not send anyone to measure (call 83, M21-2). But where what the thing is
        // (its type, what it is, its size) is itself to be checked, everything priced on it rides
        // on that check, however sure its quantity (call 59, J17A-14): a price for a 50 gal heater
        // is a price for nothing if the heater is not that.
        let on_it: BTreeSet<usize> = (0..lines.len()).filter(|&i| lines[i].on == el.path).collect();
        let worked: BTreeSet<usize> = (0..lines.len()).filter(|&i| lines[i].rests.contains(&el.path) && (lines[i].quantity != Status::Known || (el.kind == Kind::Drawing && laid_openings.contains(&lines[i].on)))).collect();
        let on_openings: BTreeSet<usize> = (0..lines.len()).filter(|&i| el.kind == Kind::Wall && openings_of.get(&el.path).is_some_and(|o| o.contains(&lines[i].on))).collect();
        let all: BTreeSet<usize> = on_it.union(&worked).copied().collect();
        let and_openings: BTreeSet<usize> = all.union(&on_openings).copied().collect();
        let mut picks: Vec<BTreeSet<usize>> = Vec::new();
        for (i, (label, _, length)) in values.iter().enumerate() {
            picks.push(if i == corners_from {
                cornered.clone()
            } else if (measured_on..hidden_from).contains(&i) {
                on_it.iter().copied().filter(|&l| lines[l].typed && label.starts_with(&format!("\"{}\" (", lines[l].key.1))).collect()
            } else {
                match how_it_moves(job, &el.path, label, *length) {
                    Moves::All => all.clone(),
                    // A door with no such line carries every line on it: nothing is dropped for want of a division.
                    Moves::ByHand => {
                        let ordered: BTreeSet<usize> = on_it.iter().copied().filter(|&l| lines[l].by_hand).collect();
                        if ordered.is_empty() { on_it.clone() } else { ordered }
                    }
                    Moves::AllAndOpenings => and_openings.clone(),
                    // A slab's dollars never ride on a wall's height (call 467).
                    Moves::Worked if el.kind == Kind::Wall && label == "height" => worked.iter().copied().filter(|&l| !by_walls.contains_key(&lines[l].on)).collect(),
                    Moves::Worked => worked.clone(),
                    Moves::Nothing => BTreeSet::new(),
                    Moves::Try => {
                        tries.push(Try { path: el.path.clone(), label: label.clone(), lines: worked.clone() });
                        tried_for.push((asked.len(), i));
                        BTreeSet::new()
                    }
                    Moves::Measure => {
                        to_measure.push((asked.len(), i, Try { path: el.path.clone(), label: label.clone(), lines: worked.clone() }));
                        BTreeSet::new()
                    }
                }
            });
        }
        // What the program says of a wall the work opens is said of what the wall is.
        let mut whole = if also.is_empty() { BTreeSet::new() } else { and_openings };
        if let Some(s) = to_price {
            whole.extend(on_it.iter().copied().filter(|&l| s.has(&lines[l].key.1)));
            also.push(s.sentence());
        }
        asked.push(Asked { el, values, picks, whole, worked, others, also, no_step: BTreeMap::new() });
    }
    let figures: Vec<Priced> = lines.iter().map(|l| Priced { on: l.on.clone(), figure: l.figure.clone(), by_count: l.by_count }).collect();
    for ((of, value), moved) in tried_for.into_iter().zip(riding::moves(job, &tries, &figures)) {
        asked[of].picks[value].extend(moved);
    }
    if !to_measure.is_empty() && !lines.is_empty() {
        let saved = crate::file::save(job);
        for (of, value, t) in to_measure {
            match riding::measured(job, &saved, &t, &figures) {
                Ok(moved) => asked[of].picks[value].extend(moved),
                Err(why) => {
                    asked[of].no_step.insert(value, why.to_string());
                }
            }
        }
    }
    // Every dollar the estimate marks in doubt for its thing alone is on a row (call 550). A line is no surer than its thing (call 482),
    // and a thing no surer than its type's size: a duct's line by a Known length at a Known rate reads Assumed where the duct's size is,
    // and no answer moves it. It rides on the row that asks for what makes its thing unsure: the thing's own, else its type's; and a
    // type's row that takes one takes every such line on things of that type, so that the row is one figure.
    {
        let mut ridden: BTreeSet<usize> = asked.iter().flat_map(|a| a.picks.iter().flatten().chain(a.whole.iter()).copied()).collect();
        ridden.extend((0..lines.len()).filter(|&i| counted.contains(&lines[i].key)));
        let in_doubt = |i: usize| lines[i].by_its_thing && lines[i].amount.is_some();
        // A value of the thing's place or size: not its outside corners (538E: only that line rides on them), a door's hand, or a
        // measure typed on one line.
        let of_the_thing = |v: &(String, Status, bool)| v.1 != Status::Known && v.0 != OUTSIDE_CORNERS && v.0 != HAND && !v.0.starts_with('"');
        let unsure = |a: &Asked| a.values.iter().any(of_the_thing);
        let left: Vec<usize> = (0..lines.len()).filter(|&i| in_doubt(i) && !ridden.contains(&i)).collect();
        let mut by_type: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
        for i in left {
            let on = &lines[i].on;
            let own = asked.iter().position(|a| a.el.path == *on && unsure(a));
            let of_type = || type_of.get(on).and_then(|t| asked.iter().position(|a| a.el.path == *t && unsure(a)));
            match (own, of_type()) {
                (Some(at), _) => {
                    let Asked { values, picks, .. } = &mut asked[at];
                    values.iter().zip(picks.iter_mut()).filter(|(v, _)| of_the_thing(v)).for_each(|(_, pick)| {
                        pick.insert(i);
                    });
                }
                (None, Some(at)) => {
                    by_type.entry(at).or_default().insert(i);
                }
                (None, None) => {}
            }
        }
        for (at, mut rides) in by_type {
            let of = asked[at].el.path.clone();
            rides.extend((0..lines.len()).filter(|&i| in_doubt(i) && type_of.get(&lines[i].on) == Some(&of)));
            let Asked { values, picks, .. } = &mut asked[at];
            values.iter().zip(picks.iter_mut()).filter(|(v, _)| of_the_thing(v)).for_each(|(_, pick)| pick.extend(rides.iter().copied()));
        }
    }
    for Asked { el, mut values, mut picks, whole, worked, others, also, no_step } in asked {
        let mut riding = picks.iter().fold(whole, |all, p| &all | p);
        if !others.is_empty() && !worked.is_subset(&riding) {
            riding.extend(&worked);
            for (label, status) in others {
                values.push((label, status, false));
                picks.push(worked.clone());
            }
        }
        if values.is_empty() && also.is_empty() {
            continue;
        }
        let of = |set: &BTreeSet<usize>| -> Vec<&Line> { set.iter().map(|&i| &lines[i]).collect() };
        let on_values: Vec<Option<f64>> = picks.iter().map(|p| sum(&of(p)).0).collect();
        let not_worked = picks
            .iter()
            .enumerate()
            .map(|(i, p)| no_step.get(&i).cloned().or_else(|| (on_values[i].is_none()).then(|| waits_said(sum(&of(p)).3, without_quantity(&of(p)), "line")).flatten()))
            .collect();
        let picked = of(&riding);
        // What the field said of a value that is not as drawn stands beside the question until the value is measured (call
        // 461 point 4). Added after `identity`: a note moves no dollars.
        let mut also = also;
        for (label, _, _) in &values {
            also.extend(el.rows.iter().filter(|r| !r.derived && r.label == *label).flat_map(|r| crate::fieldsheet::notes_said(label, &r.basis)));
        }
        if values.iter().any(|v| v.0 == OUTSIDE_CORNERS) {
            also.extend(lines.iter().find(|l| l.on == el.path && l.corners.is_some()).and_then(|l| l.corners.clone()).map(|said| format!("{}{}", said[..1].to_uppercase(), &said[1..])));
        }
        if let Some(cost) = job.find(&el.path).and_then(|e| job.world.get::<Cost>(e)) {
            for l in &cost.lines {
                if let Some((name, label, _)) = typed_unsure_named(l) {
                    also.extend(l.inputs.get(&name).into_iter().flat_map(|v| crate::fieldsheet::notes_said(&label, &v.source)));
                }
            }
        }
        counted.extend(picked.iter().map(|l| l.key.clone()));
        let (dollars, dollars_status, n, unpriced) = sum(&picked);
        place(Question { path: el.path.clone(), name: el.name.clone(), kind: el.kind, storey: storey_name(&el.path, el.kind), room: None, at: None, stands_for: Vec::new(), clash: None, in_the_way: None, eave_off: None, values, on_values, not_worked, asks: None, dollars, dollars_status, with: None, lines: n, unpriced, no_quantity: without_quantity(&picked), also, on_lines: on_lines(&picked) }, riding, &mut with, &mut without);
    }

    // A roof that does not meet its walls (contract 487R2, call 505): one sentence, and what is priced on the roof and on those walls
    // rides on it, as what is priced on the two things of a clash does. It stays while the two do not meet, Known or not.
    for off in crate::building::eaves_off(job) {
        let picked: Vec<&Line> = lines.iter().filter(|l| l.on == off.roof || solved_from.get(&l.on) == Some(&off.roof) || off.walls.contains(&l.on)).collect();
        let rides: BTreeSet<usize> = (0..lines.len()).filter(|&i| { let l = &lines[i]; l.on == off.roof || solved_from.get(&l.on) == Some(&off.roof) || off.walls.contains(&l.on) }).collect();
        counted.extend(picked.iter().map(|l| l.key.clone()));
        let (dollars, dollars_status, n, unpriced) = sum(&picked);
        let (path, name) = (off.roof.clone(), names.get(off.roof.as_str()).copied().unwrap_or("").to_string());
        let values = vec![(off.said(), off.status, false)];
        place(Question { path, name, kind: Kind::Roof, storey: String::new(), room: None, at: None, stands_for: Vec::new(), clash: None, in_the_way: None, eave_off: Some(off), values, on_values: vec![dollars], not_worked: vec![waits_said(unpriced, without_quantity(&picked), "line").filter(|_| dollars.is_none())], asks: None, dollars, dollars_status, with: None, lines: n, unpriced, no_quantity: without_quantity(&picked), also: Vec::new(), on_lines: on_lines(&picked) }, rides, &mut with, &mut without);
    }

    // What is in the way of a wall that comes down: cap it, reroute it or take it out.
    // What rides on it is what is priced on that thing (call 160).
    match clash::in_the_way(job) {
        Err(why) => clashes_not_tested = clashes_not_tested.or(Some(why)),
        Ok(found) => {
            for w in found {
                let picked: Vec<&Line> = lines.iter().filter(|l| l.on == w.thing).collect();
                counted.extend(picked.iter().map(|l| l.key.clone()));
                let (dollars, dollars_status, n, unpriced) = sum(&picked);
                let rides = (0..lines.len()).filter(|&i| lines[i].on == w.thing).collect();
                place(
                    Question { path: w.thing.clone(), name: w.thing_name.clone(), kind: w.thing_kind, storey: storey_name(&w.thing, w.thing_kind), room: None, at: None, stands_for: Vec::new(), clash: None, in_the_way: Some(w), eave_off: None, values: Vec::new(), on_values: Vec::new(), not_worked: Vec::new(), asks: None, dollars, dollars_status, with: None, lines: n, unpriced, no_quantity: without_quantity(&picked), also: Vec::new(), on_lines: on_lines(&picked) },
                    rides,
                    &mut with,
                    &mut without,
                );
            }
        }
    }

    // A thing with two rows says on each which of its values it asks.
    {
        let mut rows: BTreeMap<String, usize> = BTreeMap::new();
        let mut all: Vec<&mut Question> = with.iter_mut().map(|w| &mut w.0).chain(without.iter_mut()).filter(|q| q.clash.is_none()).collect();
        all.iter().for_each(|q| *rows.entry(q.path.clone()).or_default() += 1);
        for q in all.iter_mut().filter(|q| rows[&q.path] > 1) {
            q.asks = Some(q.asks_said());
        }
    }

    // Largest first; a tie keeps the order found, which is clashes and then the job's.
    with.sort_by(|a, b| b.0.dollars.unwrap_or(0.0).total_cmp(&a.0.dollars.unwrap_or(0.0)));
    let mut with = said_with(with, &solved_from);
    let all: Vec<&Line> = lines.iter().filter(|l| counted.contains(&l.key)).collect();
    let (riding, riding_status, riding_lines, riding_unpriced) = sum(&all);
    let riding_no_quantity = without_quantity(&all);
    findings.sort_by(|a, b| b.dollars.unwrap_or(-1.0).total_cmp(&a.dollars.unwrap_or(-1.0)));
    let (on_findings, on_findings_status, on_findings_lines, _) = sum(&lines.iter().filter(|l| on_found.contains(&l.key)).collect::<Vec<_>>());
    // To the cent, as each is said.
    let whole_price = riding.is_some() && riding == estimate.job_cost.value.map(cents);
    let on_both = sum(&lines.iter().filter(|l| on_found.contains(&l.key) && counted.contains(&l.key)).collect::<Vec<_>>()).0;
    with.extend(without);
    // Where each is, to the room: a list a person walks with says "first floor, Bath",
    // not "first floor" (call 117). A clash is where the two meet, and was said above; a thing is where it
    // stands, or the middle of its run.
    let rooms: Vec<(String, String, Vec<[f64; 2]>)> = crate::building::room_outlines(job)
        .into_iter()
        .filter_map(|(path, outline)| {
            let e = job.find(&path)?;
            let n = job.world.get::<crate::Node>(e)?;
            Some((n.parent.clone()?, n.name.clone(), outline))
        })
        .collect();
    let placed = crate::building::placements(job).0;
    for q in with.iter_mut().filter(|q| q.clash.is_none()) {
        let Some(p) = placed.iter().find(|p| p.path == q.path) else { continue };
        let Some(storey) = &p.storey else { continue };
        let at = match &p.shape {
            crate::building::Shape::Box { at, .. } => [at[0], at[1]],
            crate::building::Shape::Run { a, b, .. } => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            _ => continue,
        };
        q.room = rooms.iter().find(|(of, _, outline)| of == storey && inside(outline, at)).map(|r| r.1.clone());
    }
    // And where in it, in the words the clash list says a place in (call 566): a row is walked to as a clash is.
    let asked: Vec<String> = with.iter().filter(|q| q.clash.is_none()).map(|q| q.path.clone()).collect();
    let at = clash::places_with(job, None, &asked).2;
    for (q, at) in with.iter_mut().filter(|q| q.clash.is_none()).zip(at) {
        q.at = at;
    }
    // A type's row stands for every thing of the type: each is named, under its level.
    for q in with.iter_mut().filter(|q| q.clash.is_none() && q.at.is_none()) {
        q.stands_for = stands_for.get(&q.path).cloned().unwrap_or_default();
    }
    Vif { questions: with, riding, riding_status, riding_lines, riding_unpriced, riding_no_quantity, whole_price, findings, on_findings, on_findings_status, on_findings_lines, on_both, clashes_not_tested }
}

/// The rows in their order, each whose dollars are already on a row above saying which (`Question::with`): a plane's, on the
/// roof it was solved from; any row's, on the first of the same lines. Another row's lines and more are two figures, and each is given.
fn said_with(rows: Vec<(Question, BTreeSet<usize>)>, solved_from: &BTreeMap<String, String>) -> Vec<Question> {
    let mut out: Vec<(Question, BTreeSet<usize>)> = Vec::with_capacity(rows.len());
    for (mut q, rides) in rows {
        let roof = if q.clash.is_none() && q.in_the_way.is_none() { solved_from.get(&q.path) } else { None };
        let on_its_roof = out.iter().find(|(above, its)| above.clash.is_none() && Some(&above.path) == roof && rides.is_subset(its));
        let on = on_its_roof.or_else(|| out.iter().find(|(_, its)| *its == rides));
        q.with = on.map(|(above, _)| above.with.clone().unwrap_or_else(|| above.what()));
        out.push((q, rides));
    }
    out.into_iter().map(|(q, _)| q).collect()
}

/// Words that opened a sentence, set after others.
fn small_first(said: &str) -> String {
    let mut letters = said.chars();
    letters.next().map(|first| first.to_lowercase().chain(letters).collect()).unwrap_or_default()
}

/// What the list to verify can say of a row's thing, whatever it says now: to tell the program's own words in a request's
/// Note, written before the job moved on, from words a sub put there (call 482 point 3).
pub(crate) struct Wording {
    /// Each thing's values, as they are asked.
    asked_of: BTreeMap<String, Vec<String>>,
    /// The lines on each thing: a measure typed on one is asked by the line.
    lines_on: BTreeMap<String, Vec<String>>,
    names: Vec<String>,
}

/// As words are compared: without regard to capitals or the spaces between them.
fn plainly(said: &str) -> String {
    said.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// What follows the longest of these that `said` opens with.
fn after_longest<'a>(said: &'a str, of: &[String]) -> Option<&'a str> {
    of.iter().filter(|w| !w.is_empty() && said.starts_with(w.as_str())).max_by_key(|w| w.len()).map(|w| &said[w.len()..])
}

impl Wording {
    pub(crate) fn of(job: &mut Job, on: &std::collections::HashSet<String>) -> Wording {
        let mut asked_of = BTreeMap::new();
        for e in view::elements_at(job, Some(on)) {
            let known = ["condition", crate::hidden::BEARING, crate::hidden::IN_THE_WALL].into_iter();
            asked_of.insert(e.path.clone(), known.chain(e.rows.iter().map(|r| r.label.as_str())).map(|l| plainly(&to_do_word(l))).collect());
        }
        let mut lines_on = BTreeMap::new();
        for path in on {
            let Some(e) = job.find(path) else { continue };
            let Some(cost) = job.world.get::<Cost>(e) else { continue };
            lines_on.insert(path.clone(), cost.lines.iter().map(|l| plainly(&format!("\"{}\" (", l.description))).collect());
        }
        let mut q = job.world.query::<&crate::components::Node>();
        let mut names: Vec<String> = q.iter(&job.world).map(|n| plainly(&n.name)).collect();
        // A run's elbows are named as they are drawn, and a thing set down by what it is.
        let drawn = crate::building::placements(job).0;
        names.extend(drawn.iter().map(|p| plainly(&p.name)));
        names.extend(clash::called(job, &drawn).values().map(|name| plainly(name)));
        names.sort();
        names.dedup();
        Wording { asked_of, lines_on, names }
    }

    /// Whether these words are the list's own of this thing, to the last one: one word of his among them and they are his.
    /// What it says of a clash in a door's way or through joists is told only by what it says now, by whoever asks.
    pub(crate) fn wrote(&self, said: &str, path: &str) -> bool {
        let whole = plainly(said);
        let mut left = whole.trim();
        while !left.is_empty() {
            let Some(rest) = self.after_things(left).or_else(|| self.after_values(left, path)).or_else(|| self.after_eave(left)).or_else(|| left.strip_prefix("what stands on it.")) else { return false };
            left = rest.trim_start();
        }
        true
    }

    /// "With pipe 1, pipe 2: one passes through the other: a hole to cut. Where is still to verify."
    fn after_things<'a>(&self, said: &'a str) -> Option<&'a str> {
        let mut left = said.strip_prefix("with ")?;
        loop {
            left = after_longest(left, &self.names)?;
            // A run is named by its piece: ", piece 2 of 3".
            if let Some(piece) = left.strip_prefix(", piece ") {
                let (n, rest) = piece.split_once(" of ")?;
                let past = rest.trim_start_matches(|c: char| c.is_ascii_digit());
                if n.parse::<usize>().is_ok() && past.len() < rest.len() {
                    left = past;
                }
            }
            match left.strip_prefix(", ") {
                Some(next) => left = next,
                None => break,
            }
        }
        let left = left.strip_prefix(": ")?;
        if let Some(rest) = left.strip_prefix("one passes through the other: a hole to cut. where is still to verify.") {
            return Some(rest);
        }
        // "hard clash, overlap 3 in" since call 559; a sheet written before says "in the same space, by 3 in".
        let left = left.strip_prefix("hard clash").or_else(|| left.strip_prefix("in the same space"))?;
        const CLOSE: &str = ". measure either one.";
        let end = left.find(CLOSE)?;
        let by = &left[..end];
        let far = by.strip_prefix(", overlap ").or_else(|| by.strip_prefix(", by "));
        (by.is_empty() || far.is_some_and(|by| crate::units::parse_length(by).is_ok())).then(|| &left[end + CLOSE.len()..])
    }

    /// "Eave 1 ft 2 in above the walls' top."; "Eave 1 ft above the top of wall 1, wall 2; 6 in below the top of wall 3."
    fn after_eave<'a>(&self, said: &'a str) -> Option<&'a str> {
        if let Some(left) = said.strip_prefix(crate::building::ROOF_OFF) {
            return self.after_roof(left);
        }
        let mut left = said.strip_prefix(EAVE_OFF)?;
        loop {
            let at = [" above the ", " below the "].iter().filter_map(|w| left.find(w).map(|i| (i, i + w.len()))).min()?;
            crate::units::parse_length(&left[..at.0]).ok()?;
            left = &left[at.1..];
            left = match left.strip_prefix("top of ") {
                None => left.strip_prefix("walls' top")?,
                Some(mut named) => loop {
                    named = after_longest(named, &self.names)?;
                    match named.strip_prefix(", ") {
                        Some(next) => named = next,
                        None => break named,
                    }
                },
            };
            match left.strip_prefix("; ") {
                Some(next) => left = next,
                None => return left.strip_prefix('.'),
            }
        }
    }

    /// What follows "Roof " of a roof off its walls (call 505): "6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft.";
    /// "1 ft below the top of wall 1, wall 2 plus 3 in above plate: ...; ...".
    fn after_roof<'a>(&self, said: &'a str) -> Option<&'a str> {
        let length = |s: &str| crate::units::parse_length(s).is_ok();
        let mut left = said;
        loop {
            let at = [" above the ", " below the "].iter().filter_map(|w| left.find(w).map(|i| (i, i + w.len()))).min()?;
            left = length(&left[..at.0]).then(|| &left[at.1..])?;
            left = match left.strip_prefix("top of ") {
                None => left.strip_prefix("walls' top")?,
                Some(mut named) => loop {
                    named = after_longest(named, &self.names)?;
                    match named.strip_prefix(", ") {
                        Some(next) => named = next,
                        None => break named,
                    }
                },
            };
            if let Some(plate) = left.strip_prefix(" plus ") {
                let (by, rest) = plate.split_once(" above plate")?;
                left = length(by).then_some(rest)?;
            }
            let (at, rest) = left.strip_prefix(": ")?.split_once(" at the outside face, top at ")?;
            let end = rest.find([';', '.'])?;
            if !length(at) || !length(&rest[..end]) {
                return None;
            }
            match rest[end..].strip_prefix("; ") {
                Some(next) => left = next,
                None => return rest[end..].strip_prefix('.'),
            }
        }
    }

    /// "Measure its width and its height; check what it is."
    fn after_values<'a>(&self, said: &'a str, path: &str) -> Option<&'a str> {
        let (asked, lines) = (self.asked_of.get(path)?, self.lines_on.get(path));
        let one = |left: &'a str| {
            after_longest(left, asked).or_else(|| {
                let (typed, rest) = after_longest(left, lines?)?.split_once(')')?;
                (typed == "no figure yet" || crate::units::parse_length(typed).is_ok() || matches!(crate::units::read_measure(typed, false), Some(Ok(_)))).then_some(rest)
            })
        };
        let listed = |mut left: &'a str| {
            loop {
                left = one(left)?;
                match left.strip_prefix(", ").or_else(|| left.strip_prefix(" and ")) {
                    Some(next) => left = next,
                    None => return Some(left),
                }
            }
        };
        let left = match said.strip_prefix("measure ") {
            Some(measure) => {
                let left = listed(measure)?;
                left.strip_prefix("; check ").map_or(Some(left), listed)?
            }
            None => listed(said.strip_prefix("check ")?)?,
        };
        left.strip_prefix('.')
    }
}

impl Vif {
    /// What is still to verify on a thing, as a row on it says it to who prices it: what to measure and check, then each
    /// clash and hole to cut with what it is with, those that read alike said once. None where the thing is not on the
    /// list. What the program or the field said of it besides is the builder's own.
    pub fn to_verify_on(&self, path: &str) -> Option<String> {
        let mut said: Vec<(String, Vec<String>)> = Vec::new();
        for q in &self.questions {
            let with = match &q.clash {
                Some(c) if q.path == path => vec![c.other_name.clone()],
                Some(c) if c.other == path => vec![q.name.clone()],
                None if q.path == path => Vec::new(),
                _ => continue,
            };
            // What it is to be priced as is the builder's own (contract 542E).
            if q.only_to_price() {
                continue;
            }
            let to_do = Question { also: Vec::new(), ..q.clone() }.to_do();
            let to_do = if to_do.is_empty() { "what stands on it.".to_string() } else { to_do };
            match said.iter_mut().find(|s| s.0 == to_do) {
                Some(s) => s.1.extend(with),
                None => said.push((to_do, with)),
            }
        }
        // What is asked of the thing itself comes first.
        said.sort_by_key(|s| !s.1.is_empty());
        (!said.is_empty()).then(|| said.into_iter().map(|(to_do, with)| if with.is_empty() { to_do } else { format!("With {}: {}", with.join(", "), small_first(&to_do)) }).collect::<Vec<_>>().join(" "))
    }

    /// Whether this roof does not meet its walls, and by how much (contract 487R2): the row's own, for the roof's panel.
    pub fn eave_off_on(&self, path: &str) -> Option<&crate::building::EaveOff> {
        self.questions.iter().filter_map(|q| q.eave_off.as_ref()).find(|off| off.roof == path)
    }

    /// The list as the price's bar has it: how many, and the dollars riding on them, or that they are the whole price: "15 VIF, the
    /// whole price", "93 VIF, $27,003.44 cost impact", "5 VIF" (contract 490E, call 490 point 4: every dollar of a first job read
    /// as an impact).
    pub fn bar_said(&self) -> String {
        let n = self.questions.len();
        match self.riding {
            Some(_) if self.whole_price => format!("{n} VIF, the whole price"),
            Some(x) => format!("{n} VIF, {} cost impact", view::money(x)),
            None => format!("{n} VIF"),
        }
    }

    /// What a sheet says of its rows, so that nobody adds its column up: they share lines, and
    /// what rides on them with each line counted once.
    pub fn once_said(&self) -> String {
        let more = waits_said(self.riding_unpriced, self.riding_no_quantity, "more line").map(|w| format!("; {w}")).unwrap_or_default();
        match self.riding {
            // In the list's own words, its mark with them (call 565): "(Assumed)" was said of a sum that holds Known lines.
            Some(x) => format!("Rows share line items: do not add them up. Each counted once, {}{} cost impact on {}{more}.", self.riding_status.flag().trim(), view::money(x), view::so_many(self.riding_lines, "line item")),
            None => format!("Nothing priced rides on these rows{more}."),
        }
    }

    /// What sits on the clashes that are findings, each line counted once; None where there is
    /// no finding. `marked`: dollars that are not Known carry the ~ a screen marks them with,
    /// where a sheet says it in a word.
    pub fn findings_said(&self, marked: bool) -> Option<String> {
        let n = self.findings.len();
        let them = match n {
            0 => return None,
            1 => "it",
            _ => "them",
        };
        let both = match self.on_both {
            Some(x) => format!(" {} of that rides on a question too.", view::money(x)),
            None => String::new(),
        };
        Some(match self.on_findings {
            Some(x) => {
                let money = if marked { format!("{}{}", self.on_findings_status.flag().trim(), view::money(x)) } else { format!("{}{}", view::money(x), assumed(self.on_findings_status)) };
                format!("Findings, clashes with all of it Known: {n}. {money} sits on {them} ({} of the estimate, each counted once).{both}", view::so_many(self.on_findings_lines, "line"))
            }
            None => format!("Findings, clashes with all of it Known: {n}. Nothing priced sits on {them}."),
        })
    }
}

/// What lines with no figure yet wait on: "13 lines have no price yet", "2 lines have no quantity yet", or both. None where none waits.
/// `lines` is the word for them.
pub fn waits_said(unpriced: usize, no_quantity: usize, lines: &str) -> Option<String> {
    let said = |n: usize, what: &str| (n > 0).then(|| format!("{} {} no {what} yet", view::so_many(n, lines), if n == 1 { "has" } else { "have" }));
    let both: Vec<String> = [said(unpriced.saturating_sub(no_quantity), "price"), said(no_quantity, "quantity")].into_iter().flatten().collect();
    (!both.is_empty()).then(|| both.join(", "))
}

/// Beside dollars on a printed sheet that rest on something not Known.
fn assumed(status: Status) -> &'static str {
    if status == Status::Known { "" } else { " (Assumed)" }
}

/// Whether a place lies inside an outline on plan.
pub(crate) fn inside(outline: &[[f64; 2]], at: [f64; 2]) -> bool {
    let mut odd = false;
    for i in 0..outline.len() {
        let (a, b) = (outline[i], outline[(i + 1) % outline.len()]);
        if (a[1] > at[1]) != (b[1] > at[1]) && at[0] < a[0] + (at[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            odd = !odd;
        }
    }
    odd
}

/// A value as the to-do sentence names it ("its level height", "where it is"): one wording for the list and the field sheet.
pub(crate) fn to_do_word(name: &str) -> String {
    match name {
        "condition" => "its assembly".to_string(),
        n if n == crate::hidden::BEARING => "whether it is bearing".to_string(),
        n if n == crate::hidden::IN_THE_WALL => "what is in the wall".to_string(),
        n if n.starts_with("what ") => n.to_string(),
        // A measure typed on a line: the line and what was typed, as they read.
        n if n.starts_with('"') => n.to_string(),
        // A roof that does not meet its walls is said as it is, in the words of now and of before call 505.
        n if n.strip_prefix(crate::building::ROOF_OFF).or_else(|| n.strip_prefix(EAVE_OFF)).is_some_and(|by| by.starts_with(|c: char| c.is_ascii_digit())) => n.to_string(),
        // A room is kept by a point inside it: on site that is where it is.
        "a point inside it" => "where it is".to_string(),
        n if shown_as(n) != n => shown_as(n).to_string(),
        n => format!("its {}", n.replace('_', " ")),
    }
}

/// A value as the list to verify shows it where a person asks it of a thing: where it is, which way it faces (call 482
/// point 4). Any other is by its own name.
pub fn shown_as(name: &str) -> &str {
    SHOWN.iter().find(|s| s.0 == name).map_or(name, |s| s.1)
}

/// The value a person means by what the list shows, for a measurement to be put on it.
pub(crate) fn named_by(shown: &str) -> &str {
    SHOWN.iter().find(|s| s.1 == shown).map_or(shown, |s| s.0)
}
/// How the sentence for a roof off its walls opened before call 505, on lists already sent out: an eave, then a length. What
/// `building::EaveOff::said` opens with now is `building::ROOF_OFF`.
const EAVE_OFF: &str = "eave ";
const SHOWN: [(&str, &str); 2] = [("position", "where it is"), ("turned", "which way it faces")];

impl Question {
    /// All it asks is a price: the field found the thing to be another, and nothing is left to measure on it (contract 542E).
    pub fn only_to_price(&self) -> bool {
        self.clash.is_none() && self.in_the_way.is_none() && self.eave_off.is_none() && self.values.is_empty() && !self.also.is_empty() && self.also.iter().all(|s| crate::found_other::is_sentence(s))
    }

    /// What rides on one of its values, by the name the list has it under.
    pub fn on_value(&self, label: &str) -> Option<f64> {
        self.values.iter().position(|v| v.0 == label).and_then(|i| self.on_values.get(i).copied()).flatten()
    }

    /// Why what rides on one of its values is not worked out, by the name the list has it under: None where it is, or none rides.
    pub fn not_worked_on(&self, label: &str) -> Option<&str> {
        self.values.iter().position(|v| v.0 == label).and_then(|i| self.not_worked.get(i)).and_then(|w| w.as_deref())
    }

    /// Why what rides on it is not worked out, where it has no dollars and there may be some (call 533).
    pub fn not_worked_said(&self) -> Option<String> {
        self.dollars.is_none().then(|| waits_said(self.unpriced, self.no_quantity, "line").or_else(|| self.not_worked.iter().flatten().next().cloned())).flatten()
    }

    /// In the dollars' place where it has none: "no cost impact" where nothing priced moves with it, or that it is not worked out, and why.
    pub fn no_dollars_said(&self) -> String {
        self.not_worked_said().map_or_else(|| "no cost impact".to_string(), |why| format!("not worked out: {why}"))
    }

    /// Which of its values a row asks, in a few words: "footprint, pitch and overhang". A roof's edges are its pitch; its eave height
    /// is the other row's, where the roof does not meet its walls, and is named only where it is all this row asks.
    fn asks_said(&self) -> String {
        if let Some(w) = &self.in_the_way {
            return format!("in {}, which comes down", w.wall_name);
        }
        if self.eave_off.is_some() {
            return "eave at the walls".to_string();
        }
        if self.only_to_price() {
            return "its price".to_string();
        }
        let mut words: Vec<&str> = Vec::new();
        for (name, ..) in &self.values {
            let word = if name.starts_with("edge ") && self.kind == Kind::Roof { "pitch" } else { shown_as(name) };
            if !words.contains(&word) {
                words.push(word);
            }
        }
        if words.len() > 1 && self.kind == Kind::Roof {
            words.retain(|w| *w != "eave height");
        }
        view::listed(&words.iter().map(|w| w.to_string()).collect::<Vec<_>>())
    }

    /// The thing itself, or the two things of a clash, without which of its values the row asks.
    pub fn thing(&self) -> String {
        Question { asks: None, ..self.clone() }.what()
    }

    /// In the dollars' place, where they are already on a row above: "with Main roof". None where they are its own.
    pub fn with_said(&self) -> Option<String> {
        self.with.as_ref().map(|row| format!("with {row}"))
    }

    /// What it is, as the list names it: the thing, or the two things of a clash.
    pub fn what(&self) -> String {
        // A run is drawn piece by piece and each piece is named "..., piece 2 of 3":
        // on the job it is the run a person goes to, so the piece is not said.
        let run = |name: &str| -> String {
            match name.rfind(", piece ") {
                Some(i) if name[i + 8..].split(" of ").count() == 2 && name[i + 8..].split(" of ").all(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) => name[..i].to_string(),
                _ => name.to_string(),
            }
        };
        match &self.clash {
            Some(c) => format!("{} and {}", run(&self.name), run(&c.other_name)),
            None => match &self.asks {
                Some(asks) => format!("{}: {asks}", run(&self.name)),
                None => run(&self.name),
            },
        }
    }

    /// Where it is, as a person finds it: the level, and the room where it is in one.
    pub fn where_said(&self) -> String {
        match (&self.room, self.storey.is_empty()) {
            (Some(room), false) => format!("{}, {room}", self.storey),
            (Some(room), true) => room.clone(),
            // A roof is on no level: where it is is the roof (it was a blank).
            (None, true) if matches!(self.kind, Kind::Roof | Kind::RoofPlane) => "Roof".to_string(),
            (None, _) => self.storey.clone(),
        }
    }

    /// Where it is, whole (call 566): the clash list's sentence where the thing has a place ("first floor, utility, 7' 0\" E, 0' 2\" N of
    /// the SW corner, 0' 8\" up"); on a type's row the things it stands for; else the level and the room.
    pub fn where_whole(&self) -> String {
        match (&self.at, self.stands_for_said()) {
            (Some(at), _) => at.said(),
            (None, Some(things)) => things,
            (None, None) => self.where_said(),
        }
    }

    /// The things a type's row stands for, under their levels, a run's pieces once: "first floor: trunk, west (3 pieces); return.
    /// second floor: riser". None where it stands for none.
    pub fn stands_for_said(&self) -> Option<String> {
        if self.stands_for.is_empty() {
            return None;
        }
        // A run in pieces is said once with how many; one piece alone is said by its whole name (call 568).
        let mut levels: Vec<(&str, Vec<(&str, usize, &str)>)> = Vec::new();
        for (name, level) in &self.stands_for {
            let run = name.rfind(", piece ").map_or(name.as_str(), |at| &name[..at]);
            let at = match levels.iter().position(|l| l.0 == level.as_str()) {
                Some(at) => at,
                None => {
                    levels.push((level.as_str(), Vec::new()));
                    levels.len() - 1
                }
            };
            match levels[at].1.iter_mut().find(|t| t.0 == run) {
                Some(t) => t.1 += 1,
                None => levels[at].1.push((run, 1, name.as_str())),
            }
        }
        let said = |things: &[(&str, usize, &str)]| things.iter().map(|(name, n, whole)| if *n > 1 { format!("{name} ({n} pieces)") } else { whole.to_string() }).collect::<Vec<_>>().join("; ");
        Some(levels.iter().map(|(level, things)| if level.is_empty() { said(things) } else { format!("{level}: {}", said(things)) }).collect::<Vec<_>>().join(". "))
    }

    /// What to do about it on site, in one sentence. Inches are written as a tape
    /// reads them (1/2 in, not 0.50 in). One wording for the window, the command line
    /// and the list that is written out.
    pub fn to_do(&self) -> String {
        if let Some(w) = &self.in_the_way {
            return w.said();
        }
        if let Some(off) = &self.eave_off {
            let said = off.said();
            return format!("{}{}.", said[..1].to_uppercase(), &said[1..]);
        }
        match &self.clash {
            Some(Between { joists: Some(said), .. }) => format!("Through the floor's joists: {said}. Which way the joists run, and where it is, are still to verify."),
            Some(Between { door_way: Some(said), found: true, .. }) => format!("In the door's way: {said}. One has to move."),
            Some(Between { door_way: Some(said), .. }) => format!("In the door's way: {said}. Measure either one."),
            Some(c) if c.through => "One passes through the other: a hole to cut. Where is still to verify.".to_string(),
            Some(c) => {
                let met = c.meets_said(|by| format!(", overlap {}", crate::units::show_length(&crate::units::Len::One((by * 12.0 * 16.0).round() / 16.0 + 0.0), "in")));
                if c.found {
                    return format!("Clash confirmed: {met}. One has to move.");
                }
                // The same words, opening the sentence.
                let mut letters = met.chars();
                let met = letters.next().map(|first| first.to_uppercase().chain(letters).collect::<String>()).unwrap_or_default();
                format!("{met}. Measure either one.")
            }
            None => {
                // "Measure its width and its height; check what it is and its size."
                let said = to_do_word;
                let listed = |length: bool| -> String {
                    let all: Vec<String> = self.values.iter().filter(|v| v.2 == length).map(|v| said(&v.0)).collect();
                    match all.as_slice() {
                        [] => String::new(),
                        [one] => one.clone(),
                        [most @ .., last] => format!("{} and {last}", most.join(", ")),
                    }
                };
                let (measure, check) = (listed(true), listed(false));
                let mut to_do = Vec::new();
                if !measure.is_empty() {
                    to_do.push(format!("Measure {measure}"));
                }
                if !check.is_empty() {
                    to_do.push(format!("{} {check}", if to_do.is_empty() { "Check" } else { "check" }));
                }
                let mut said = if to_do.is_empty() { String::new() } else { format!("{}.", to_do.join("; ")) };
                // What the program says of what stands on it and of its headers (call 176).
                for s in &self.also {
                    if !said.is_empty() {
                        said.push(' ');
                    }
                    said.push_str(s);
                }
                said
            }
        }
    }
}

/// The list as a sheet a person takes to the job: one row a question, largest dollars
/// first, with a box to tick, the size as drawn and a blank for what was found. Text only: it is printed,
/// written on, and typed back in at the window.
pub fn field_list(job: &mut Job) -> Vec<Vec<String>> {
    let list = vif(job);
    question_rows(job, &list)
}

fn question_rows(job: &mut Job, list: &Vif) -> Vec<Vec<String>> {
    let names = crate::names_out::Names::of(job);
    let mut rows = vec![vec!["Done".to_string(), "Cost impact".to_string(), "Location".to_string(), "Item".to_string(), "To do".to_string(), "As drawn".to_string(), "As found".to_string()]];
    for (q, drawn) in list.questions.iter().zip(crate::names_out::as_drawn(job, &names, list)) {
        rows.push(vec![
            "[  ]".to_string(),
            q.dollars.map(view::money).unwrap_or_else(|| "no dollars".to_string()),
            names.said(&q.where_whole()),
            names.said(&q.what()),
            names.said(&q.to_do()),
            q.eave_off.as_ref().map_or(drawn, |off| names.said(&off.drawn())),
            String::new(),
        ]);
    }
    rows
}

/// The verify sheet as it is written out, and how many of its rows are questions: the list;
/// then each clash that is a finding, and what rides on the rows with each line of the
/// estimate counted once.
pub fn verify_sheet(job: &mut Job) -> (Vec<Vec<String>>, usize) {
    let list = vif(job);
    let mut rows = question_rows(job, &list);
    let names = crate::names_out::Names::of(job);
    // The clashes that are findings stay on the sheet: nothing to measure, and one of the two has to move.
    for q in &list.findings {
        rows.push(vec!["Finding".to_string(), q.dollars.map(view::money).unwrap_or_else(|| "no dollars".to_string()), names.said(&q.where_whole()), names.said(&q.what()), names.said(&q.to_do()), String::new(), String::new()]);
    }
    let foot = |said: String| vec![String::new(), String::new(), String::new(), String::new(), names.said(&said), String::new(), String::new()];
    if !list.questions.is_empty() {
        rows.push(foot(list.once_said()));
    }
    rows.extend(list.findings_said(false).map(foot));
    (rows, list.questions.len())
}

#[cfg(test)]
mod wording_tests {
    use super::*;

    /// Everything the list says to verify of the made-up houses' things is known for the program's own, though the job says
    /// something else now; and with a word of a sub's before it, in it or after it, it is his (call 482 point 3).
    #[test]
    fn the_lists_own_words_are_told_from_a_subs() {
        for mut job in [crate::sample::house_priced(), crate::sample::house_assembled()] {
            let list = vif(&mut job);
            let on: std::collections::HashSet<String> = list.questions.iter().flat_map(|q| std::iter::once(q.path.clone()).chain(q.clash.as_ref().map(|c| c.other.clone()))).collect();
            let wording = Wording::of(&mut job, &on);
            let (mut read, mut tried) = (0, BTreeSet::new());
            for path in &on {
                let said = list.to_verify_on(path).unwrap();
                // What is said of a door's way and of joists is told only by what the job says now.
                if said.contains("n the door's way") || said.contains("hrough the floor's joists") {
                    assert!(!wording.wrote(&said, path), "{said}");
                    continue;
                }
                read += 1;
                assert!(wording.wrote(&said, path), "{path}: {said}");
                assert!(!wording.wrote(&format!("{said} By others."), path) && !wording.wrote(&format!("by others {said}"), path), "{said}");
                if !tried.insert(said.clone()) {
                    continue;
                }
                // A word of his after any word of ours but the last.
                for (i, _) in said.match_indices(' ') {
                    let his = format!("{} not mine{}", &said[..i], &said[i..]);
                    assert!(!wording.wrote(&his, path), "{his}");
                }
            }
            assert!(read > 5, "{read}");
        }
    }

    /// Contract 487R2: the list's own words of an eave off its walls' tops are told from a person's, whatever the job says now.
    #[test]
    fn the_words_of_an_eave_off_its_walls_are_the_lists_own() {
        let wording = Wording { asked_of: BTreeMap::new(), lines_on: BTreeMap::new(), names: vec!["wall 1".into(), "wall 12".into(), "wall 3".into()] };
        for said in ["Eave 1 ft 2 in above the walls' top.", "Eave 7 1/2 in below the top of wall 12, wall 3.", "Eave 1 ft above the top of wall 1, wall 12; 6 in below the top of wall 3."] {
            assert!(wording.wrote(said, "roof-0001"), "{said}");
        }
        for said in [
            "Roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft.",
            "Roof 4 in above the walls' top plus 2 in above plate: 9 ft 6 in at the outside face, top at 9 ft.",
            "Roof 1 ft below the top of wall 1, wall 12: 8 ft at the outside face, top at 9 ft; 3/8 in above the top of wall 3: 9 ft 3/8 in at the outside face, top at 9 ft.",
        ] {
            assert!(wording.wrote(said, "roof-0001"), "{said}");
        }
        for his in ["Roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft. By others.", "Roof 6 in above the walls' top.", "Roof leaks above the walls' top: fix it."] {
            assert!(!wording.wrote(his, "roof-0001"), "{his}");
        }
        assert_eq!(to_do_word("roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft"), "roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft");
        for his in ["Eave 1 ft 2 in above the walls' top. By others.", "Eave looks above the walls' top.", "Eave 1 ft above the top of wall 1 and mine.", "Eave height by others."] {
            assert!(!wording.wrote(his, "roof-0001"), "{his}");
        }
        assert_eq!(to_do_word("eave height"), "its eave height");
        assert_eq!(to_do_word("eave 1 ft above the walls' top"), "eave 1 ft above the walls' top");
    }
}
