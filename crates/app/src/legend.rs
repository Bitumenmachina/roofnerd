//! The legend: one row for each colour and mark that is on the drawing now, with its word and how many there are (contract 495K,
//! point 1). The rows are read from what was drawn (`scene::Drawing`) and by the rules it was drawn by, so that a row is there only
//! while its colour is. Both windows have it: the model window's stands with the view's controls, a plan's with that plan's.
//! `record/research/survey-legend.md` has what a drawing calls it and where its words come from.

use bevy::prelude::*;
use buildos_world::building::Shape;
use buildos_world::value::Status;
use buildos_world::{Kind, WorkStatus};
use std::collections::{BTreeMap, HashSet};

use crate::model::{Doc, Snapshot, Tab};
use crate::scene::{Drawing, PlanOpening, View};
use crate::theme::{self, text, Fonts, Weight};

pub const LEGEND: &str = "Legend";

/// How a thing of the legend is drawn, and so how its row shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drawn {
    Line(Color),
    Broken(Color),
    Fill(Color),
    Cross(Color),
}

impl Drawn {
    pub fn colour(self) -> Color {
        match self {
            Drawn::Line(c) | Drawn::Broken(c) | Drawn::Fill(c) | Drawn::Cross(c) => c,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub group: &'static str,
    pub word: String,
    pub count: usize,
    pub drawn: Drawn,
}

pub const SYSTEMS: &str = "Systems";
pub const ROOF: &str = "Roof";
pub const WORK: &str = "Work";
pub const SURE: &str = "How sure";
pub const CLASHES: &str = "Clashes";
/// What a plan is drawn with whatever the job is: listed with the rest, and never what brings the control.
pub const PLAN: &str = "On the plan";

/// Whether something on the drawing is coloured by meaning: what brings the control.
pub fn stands(rows: &[Row]) -> bool {
    rows.iter().any(|r| r.group != PLAN)
}

/// The systems, in the order the model lists what a system can be.
const ORDER: [&str; 10] = ["Supply Air", "Return Air", "Exhaust Air", "Refrigerant", "Domestic Cold Water", "Domestic Hot Water", "Sanitary", "Vent", "Power", "Lighting"];
/// A roof's edges, in the order a roofer calls them.
const EDGES: [Kind; 8] = [Kind::Eave, Kind::Rake, Kind::Hip, Kind::Ridge, Kind::Valley, Kind::PitchBreak, Kind::Headwall, Kind::Parapet];

/// Every colour and mark on the drawing in this view of it.
pub fn rows(doc: &Doc, snap: &Snapshot, drawing: &Drawing, view: &View) -> Vec<Row> {
    // On the bench one item stands alone, in its own materials; a sheet alone is the sheet's own drawing.
    if (view.bench && doc.bench.is_some()) || view.only_sheet.is_some() {
        return Vec::new();
    }
    let show = &view.show;
    let outlined: HashSet<&str> = drawing.frames.iter().map(|(p, _)| p.as_str()).collect();
    let solid: HashSet<&str> = drawing.surfaces.iter().map(|s| s.path.as_str()).collect();
    let work_of = |p: &str| snap.work.get(p).copied();
    let there = |p: &str| solid.contains(p) || outlined.contains(p);
    let mut out: Vec<Row> = Vec::new();
    let mut add = |group: &'static str, word: &str, count: usize, drawn: Drawn| {
        if count > 0 {
            out.push(Row { group, word: word.to_string(), count, drawn });
        }
    };

    // The systems; where everything is in the colour of how sure it is, only the runs a plan still edges in their system's.
    let hides = Hides::of(snap, view);
    let mut on: BTreeMap<usize, (String, usize)> = BTreeMap::new();
    let mut no_size = 0;
    for p in snap.drawn.iter().filter(|p| (p.kind.is_segment() || p.kind == Kind::Fitting) && there(&p.path) && hides.seen(&p.shape)) {
        if matches!(p.shape, Shape::Run { round: None, rect: None, .. }) {
            no_size += 1;
            continue;
        }
        if (show.certainty && !(view.plan && edged(&p.shape))) || work_of(&p.path) == Some(WorkStatus::Demolish) {
            continue;
        }
        let class = snap.classification(p.system.as_ref());
        let at = ORDER.iter().position(|o| *o == class).unwrap_or(ORDER.len());
        on.entry(at).or_insert_with(|| (class.to_string(), 0)).1 += 1;
    }
    // "Cold water", as the tags and the Layers list have it, and not the BIM file's "Domestic cold water".
    for (at, (class, n)) in &on {
        let word = if *at < ORDER.len() { theme::capital(&class.trim_start_matches("Domestic ").to_lowercase()) } else { "No system".to_string() };
        add(SYSTEMS, &word, *n, Drawn::Line(theme::system_colour(class)));
    }
    add(SYSTEMS, "No size", no_size, Drawn::Broken(if show.certainty { theme::drawn_red() } else { theme::ink_soft() }));

    // The roof's edges, where they are drawn in their colours.
    let edges = !show.ghost && crate::scene::edges_in_colour(doc, snap, drawing, view.plan);
    for kind in EDGES {
        let n = snap.lines.iter().filter(|l| edges && !show.certainty && l.kind == kind && l.length.is_some() && outlined.contains(l.path.as_str())).count();
        add(ROOF, theme::kind_name(kind), n, Drawn::Line(theme::line_colour(kind)));
    }
    add(ROOF, "No length", snap.lines.iter().filter(|l| !show.ghost && l.length.is_none() && outlined.contains(l.path.as_str())).count(), Drawn::Broken(theme::drawn_red()));
    add(ROOF, "Roof above", drawing.lines.iter().filter(|l| l.3 && l.2 == theme::ink_soft()).count(), Drawn::Broken(theme::ink_soft()));

    // The work, from the first thing of the job that is marked. New work is only told from the rest on a plan by its walls' fill.
    if snap.work.values().any(|w| matches!(w, WorkStatus::Existing | WorkStatus::Demolish)) {
        let built = |p: &&buildos_world::building::Placement| there(&p.path) && buildos_world::check::takes_work(p.kind) && (!view.plan || p.kind == Kind::Wall);
        let new = snap.drawn.iter().filter(built).filter(|p| matches!(work_of(&p.path), None | Some(WorkStatus::New))).count();
        let marked = |w: WorkStatus| snap.work.iter().filter(|(p, x)| **x == w && there(p)).count();
        if view.plan || !show.certainty {
            add(WORK, "New", new, Drawn::Fill(if view.plan { theme::plan_new_fill() } else { theme::wall_outside() }));
        }
        if show.existing {
            add(WORK, "Existing to remain", marked(WorkStatus::Existing), Drawn::Fill(if view.plan { theme::plan_existing_fill() } else { theme::existing_tone() }));
        }
        add(WORK, "Demolish", marked(WorkStatus::Demolish), Drawn::Broken(theme::drawn_red()));
    }

    if show.certainty {
        for status in [Status::Known, Status::Assumed, Status::Unknown] {
            let things = snap.drawn.iter().filter(|p| p.status == status && solid.contains(p.path.as_str()) && work_of(&p.path) != Some(WorkStatus::Demolish)).count();
            let planes = snap.planes.iter().filter(|p| p.worst() == status && solid.contains(p.path.as_str())).count();
            add(SURE, theme::status_word(status), things + planes, Drawn::Fill(theme::certainty(status)));
        }
    }

    if (view.slot.is_none() && matches!(doc.tab, Tab::Clashes | Tab::Verify)) || show.clashes {
        if let Some(Ok(found)) = &snap.clashes {
            let all = found.in_the_same_space();
            let sure = all.iter().filter(|c| c.status == Status::Known).count();
            add(CLASHES, "Clash", sure, Drawn::Cross(theme::clash()));
            add(CLASHES, "Clash, VIF", all.len() - sure, Drawn::Cross(theme::clash_to_verify()));
        }
    }

    if view.plan {
        let of = |kind: Kind| drawing.openings.iter().filter(|o| o.1 == kind).count();
        add(PLAN, "Window", of(Kind::Window), Drawn::Line(theme::plan_window()));
        add(PLAN, "Door", of(Kind::Door), Drawn::Line(theme::plan_door()));
        add(PLAN, "Door, swing not set", drawing.openings.iter().filter(|o| drawing.on_plan.get(&o.0) == Some(&PlanOpening::NotSaid)).count(), Drawn::Line(theme::drawn_red()));
        add(PLAN, "Room divider", drawing.room_lines.len(), Drawn::Broken(theme::room_line()));
    }
    out
}

/// Whether a plan draws a run as its two edges (`scene::build_house`): lying down, and wide enough to have any.
fn edged(shape: &Shape) -> bool {
    match shape {
        Shape::Run { a, b, round, rect } => {
            let across = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
            let standing = (b[2] - a[2]).abs() > 0.99 * (across.powi(2) + (b[2] - a[2]).powi(2)).sqrt();
            !standing && (round.is_some_and(|d| d as f32 >= crate::scene::THIN_FT) || (round.is_none() && rect.is_some()))
        }
        _ => false,
    }
}

/// What the house hides. Shut up (its walls and its roof on, not seen through), it shows of what runs inside it only what stands
/// outside it, and what is behind a window's glass.
struct Hides<'a> {
    walls: Vec<Wall<'a>>,
    shut: bool,
}

struct Wall<'a> {
    a: [f64; 2],
    b: [f64; 2],
    base: f64,
    height: f64,
    half: f64,
    holes: &'a [(String, Kind, [f64; 4])],
}

impl<'a> Hides<'a> {
    fn of(snap: &'a Snapshot, view: &View) -> Hides<'a> {
        let show = &view.show;
        let whole = show.architecture && show.roof && show.ground && show.storey.is_none() && show.off_levels.is_empty();
        let shut = whole && !view.plan && !view.walk && !show.ghost && !show.framing && !snap.planes.is_empty();
        let walls = snap.drawn.iter().filter(|p| p.kind == Kind::Wall && snap.work.get(&p.path) != Some(&WorkStatus::Demolish));
        let walls = walls.filter_map(|p| match &p.shape {
            Shape::Wall { a, b, base, height, thickness, holes } => Some(Wall { a: *a, b: *b, base: *base, height: *height, half: thickness / 2.0, holes }),
            _ => None,
        });
        Hides { walls: if shut { walls.collect() } else { Vec::new() }, shut }
    }

    fn seen(&self, shape: &Shape) -> bool {
        if !self.shut || self.walls.is_empty() {
            return true;
        }
        let mid = |a: [f64; 3], b: [f64; 3], t: f64| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
        let points: Vec<[f64; 3]> = match shape {
            Shape::Run { a, b, .. } => (0..=8).map(|i| mid(*a, *b, f64::from(i) / 8.0)).collect(),
            Shape::Box { at, size, .. } => vec![[at[0], at[1], at[2] + size[2] / 2.0]],
            _ => return true,
        };
        points.iter().any(|p| self.in_sight(*p))
    }

    /// A place no wall is round is outside; one inside is seen where a straight line from it goes out through a window.
    fn in_sight(&self, p: [f64; 3]) -> bool {
        let level: Vec<&Wall> = self.walls.iter().filter(|w| p[2] > w.base && p[2] < w.base + w.height).collect();
        let at = [p[0], p[1]];
        // The lines out from the place, one each 5 degrees: outside, one of them meets no wall at all.
        if (0..72).any(|i| {
            let way = (f64::from(i) * 5.0 + 0.5).to_radians();
            let far = [at[0] + way.cos() * 1.0e4, at[1] + way.sin() * 1.0e4];
            level.iter().all(|w| w.meets(at, far).is_none() && !w.holds(at))
        }) {
            // Under the ground, or over a level's walls between floors, there is no telling it from outside: it is inside.
            return !level.is_empty();
        }
        level.iter().enumerate().any(|(i, w)| {
            let along = [w.b[0] - w.a[0], w.b[1] - w.a[1]];
            let len = along[0].hypot(along[1]).max(1.0e-9);
            w.holes.iter().filter(|h| h.1 == Kind::Window && p[2] > w.base + h.2[2] && p[2] < w.base + h.2[3]).any(|h| {
                let t = (h.2[0] + h.2[1]) / 2.0 / len;
                let pane = [w.a[0] + along[0] * t, w.a[1] + along[1] * t];
                !w.holds(at) && level.iter().enumerate().all(|(j, o)| j == i || (!o.holds(at) && o.meets(at, pane).is_none()))
            })
        })
    }
}

impl Wall<'_> {
    /// In the wall itself.
    fn holds(&self, p: [f64; 2]) -> bool {
        let d = [self.b[0] - self.a[0], self.b[1] - self.a[1]];
        let len = d[0].hypot(d[1]).max(1.0e-9);
        let (x, y) = (((p[0] - self.a[0]) * d[0] + (p[1] - self.a[1]) * d[1]) / len, ((p[1] - self.a[1]) * d[0] - (p[0] - self.a[0]) * d[1]) / len);
        x > -self.half && x < len + self.half && y.abs() <= self.half + 1.0e-6
    }
    /// Where a line from `p` to `q` crosses the wall's own line, carried half its thickness past each end so that corners close.
    fn meets(&self, p: [f64; 2], q: [f64; 2]) -> Option<f64> {
        let d = [self.b[0] - self.a[0], self.b[1] - self.a[1]];
        let e = [q[0] - p[0], q[1] - p[1]];
        let len = d[0].hypot(d[1]).max(1.0e-9);
        let cross = e[0] * d[1] - e[1] * d[0];
        if cross.abs() < 1.0e-9 {
            return None;
        }
        let f = [self.a[0] - p[0], self.a[1] - p[1]];
        let (t, s) = ((f[0] * d[1] - f[1] * d[0]) / cross, (f[0] * e[1] - f[1] * e[0]) / cross);
        let past = self.half / len;
        (t > 0.0 && t < 1.0 && s > -past && s < 1.0 + past).then_some(t)
    }
}

/// The model window's rows, kept for the panels that are drawn after it: worked when what is on show has changed. Put away when
/// nothing is left for it to say.
pub fn keep(mut doc: ResMut<Doc>, snap: Res<Snapshot>, drawing: Res<Drawing>, mut was: Local<u64>) {
    if snap.revision != doc.revision || *was == snap.revision {
        return;
    }
    *was = snap.revision;
    let view = View { slot: None, show: doc.show.clone(), plan: doc.plan && !doc.walk, walk: doc.walk, bench: true, only_sheet: None };
    let now = rows(&doc, &snap, &drawing, &view);
    let glass = &mut doc.bypass_change_detection().glass;
    if !stands(&now) && glass.menu == Some(crate::clusters::Menu::Legend) {
        glass.menu = None;
    }
    glass.legend_on_line = on_line(&now, &snap, &view);
    glass.legend = now;
}

/// Whether the control has a place on the view's line. The house shut up, as a job opens, with nothing in colour but the runs that come out of it,
/// it is a row of the View list: a first screen has no more than 24 things to press (`docs/VISUAL.md` G 2; `demos/quietw.sh`).
pub fn on_line(rows: &[Row], snap: &Snapshot, view: &View) -> bool {
    stands(rows) && !(Hides::of(snap, view).shut && rows.iter().all(|r| r.group == SYSTEMS || r.group == PLAN))
}

/// Whether it is a row of the View list now: there is something to say, and it is not on the line.
pub fn in_the_list(doc: &Doc) -> bool {
    stands(&doc.glass.legend) && (!doc.glass.legend_on_line || crate::panels::view_folds(doc))
}

/// How a row's colour is shown: as it is drawn.
fn sample(r: &mut ChildSpawnerCommands, drawn: Drawn) {
    r.spawn((Node { width: px(22.0), height: px(12.0), column_gap: px(3.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|s| match drawn {
        Drawn::Line(c) => {
            s.spawn((Node { width: px(22.0), height: px(3.0), ..default() }, BackgroundColor(c), Pickable::IGNORE));
        }
        Drawn::Broken(c) => {
            for _ in 0..3 {
                s.spawn((Node { width: px(5.0), height: px(3.0), ..default() }, BackgroundColor(c), Pickable::IGNORE));
            }
        }
        Drawn::Fill(c) => {
            s.spawn((Node { width: px(18.0), height: px(10.0), border: UiRect::all(px(1.0)), ..default() }, BackgroundColor(c), BorderColor::all(theme::ink_faint()), Pickable::IGNORE));
        }
        Drawn::Cross(c) => {
            for turn in [45.0, -45.0] {
                s.spawn((Node { position_type: PositionType::Absolute, left: px(5.0), top: px(5.0), width: px(12.0), height: px(2.0), ..default() }, UiTransform { rotation: Rot2::degrees(turn), ..default() }, BackgroundColor(c), Pickable::IGNORE));
            }
        }
    });
}

/// The rows as they are read, each group under its head where there is more than one.
pub fn block(c: &mut ChildSpawnerCommands, fonts: &Fonts, rows: &[Row]) {
    let mut group = "";
    let one = rows.iter().all(|r| r.group == rows[0].group);
    for row in rows {
        if row.group != group && !one {
            c.spawn((Node { margin: UiRect { top: px(if group.is_empty() { 0.0 } else { 8.0 }), bottom: px(2.0), ..default() }, padding: UiRect::horizontal(px(6.0)), flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_child((text(fonts, row.group, 13.0, Weight::Semibold, theme::ink_soft()), Pickable::IGNORE));
        }
        group = row.group;
        c.spawn((Node { align_items: AlignItems::Center, column_gap: px(8.0), padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|r| {
            sample(r, row.drawn);
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }, Pickable::IGNORE)).with_child((text(fonts, row.word.clone(), 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
            r.spawn((text(fonts, row.count.to_string(), 13.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
        });
    }
}

/// The legend that is open, for the map: which window, group, word, count, colour.
pub fn map_lines(doc: &Doc) -> String {
    let mut out = String::new();
    let mut say = |window: &str, rows: &[Row]| {
        for r in rows {
            let c = r.drawn.colour().to_srgba().to_u8_array();
            let how = match r.drawn {
                Drawn::Line(_) => "line",
                Drawn::Broken(_) => "broken",
                Drawn::Fill(_) => "fill",
                Drawn::Cross(_) => "cross",
            };
            out.push_str(&format!("legend\t{window}\t{}\t{}\t{}\t{how}\t{:02X}{:02X}{:02X}\n", r.group, r.word, r.count, c[0], c[1], c[2]));
        }
    };
    if doc.glass.menu == Some(crate::clusters::Menu::Legend) && !doc.glass.hidden {
        say("model", &doc.glass.legend);
    }
    for (n, h) in doc.second.halves.iter().enumerate().take(doc.second.mode.halves()) {
        if h.open == crate::second::Open::Legend {
            say(&format!("plan {}", n + 1), &h.legend);
        }
    }
    out
}
