//! The clusters of the model window (contract 240B1; DECISIONS.md calls 240, 242, 257 and 258): small floating things that hold the job's
//! menu, the price, the next step, the view, the tools, and the sheets they open. What is here is state of looking only and is never saved with
//! a job.
//!
//! A control that lives in a menu that is shut has a *way* on the map (call 242, point 3): `way<TAB>control<TAB>opener`. The kit's `on` presses
//! the opener, waits for a drawn frame, then presses the control, as a person does.

use bevy::prelude::*;
use buildos_world::value::Status;
use buildos_world::{view, Kind};

use crate::legend::LEGEND;
use crate::model::{Doc, Entry, Snapshot, Tone};
use crate::panels::{glass_card, on_click};
use crate::theme::{self, named, text, Fonts, Named, Weight};

/// How far in from the window's edge the clusters stand, and how tall a cluster is.
pub const MARGIN: f32 = 16.0;
pub const CLUSTER_H: f32 = 40.0;
/// The widths the sheets are drawn at.
pub const MENU_W: f32 = 288.0;
pub const SHEET_W: f32 = 340.0;
pub const ITEMS_W: f32 = 320.0;

/// A menu or a sheet that can be open over the model.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Menu {
    /// The job's menu, opened by the job's name.
    Job,
    /// Bring in: one row for each kind of file.
    Bring,
    /// Write out: one row for each kind of file that goes out.
    Write,
    /// The nine steps of the first job.
    Steps,
    /// What was said, newest first.
    Messages,
    /// Every key, and what it does.
    Keys,
    /// The levels, top down, each with its switch and height; All levels first and Add level at the foot.
    Levels,
    /// Every layer's switch, in three groups, with the presets at the head and the plans under the tracing.
    Layers,
    /// The colours and marks that are on the drawing now, each with its word (contract 495K).
    Legend,
    /// How the model is looked at: the sun, and the tilt of the dive.
    View,
    /// The tool chest: every item, at the left.
    Items,
    /// The tools of "Cabinets and items", opening upward from the dock.
    Cabinets,
    /// The tools of "Systems", opening upward from the dock.
    Systems,
    /// On a job with nothing drawn, the rest of the tools in one flyout.
    More,
}

/// The tools of the two groups, in the order they are laid.
pub const ITEMS: [crate::tools::Tool; 3] = [crate::tools::Tool::Cabinets, crate::tools::Tool::Thing(Kind::Fixture), crate::tools::Tool::Thing(Kind::Equipment)];
pub const SYSTEMS: [crate::tools::Tool; 6] = [crate::tools::Tool::Run(Kind::Duct), crate::tools::Tool::Run(Kind::Pipe), crate::tools::Tool::Run(Kind::Conduit), crate::tools::Tool::Run(Kind::Cable), crate::tools::Tool::Fitting, crate::tools::Tool::Join];

impl Menu {
    pub const ALL: [Menu; 14] = [Menu::Job, Menu::Bring, Menu::Write, Menu::Steps, Menu::Messages, Menu::Keys, Menu::Levels, Menu::Layers, Menu::Legend, Menu::View, Menu::Items, Menu::Cabinets, Menu::Systems, Menu::More];
    /// The name on the map of the control that opens it.
    pub fn opener(self) -> &'static str {
        match self {
            Menu::Job => "Job menu",
            Menu::Bring => "Import",
            Menu::Write => "Export",
            Menu::Steps => "Getting started",
            Menu::Messages => "Activity log",
            Menu::Keys => "Shortcuts",
            Menu::Levels => "Levels",
            Menu::Layers => "Layers",
            Menu::Legend => LEGEND,
            Menu::View => "View",
            Menu::Items => "All items",
            Menu::Cabinets => "Cabinets and items",
            Menu::Systems => "Systems",
            Menu::More => "More tools",
        }
    }
}

/// What has come to a job that began empty (call 242, point 6: a new job shows less, and grows). Each is kept once it has come.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Came {
    /// Undo and Redo: the first thing done.
    pub undo: bool,
    /// The layers: the first thing to show.
    pub layers: bool,
    /// The price: the first thing priced.
    pub price: bool,
    /// Walk and the compass: the first wall.
    pub walk: bool,
    /// Move, Delete and the two groups of tools: the first thing drawn.
    pub more: bool,
}

/// What the clusters have open and what has been put away: never saved.
#[derive(Clone, Debug, Default)]
pub struct Glass {
    pub menu: Option<Menu>,
    /// The next step has been put away (it is under Help).
    pub guide_away: bool,
    /// A plan under the level on show has no scale: the line and Set scale stand, though the next step was put away (contract 452E).
    pub unscaled: bool,
    /// Every floating thing is put away (Tab); the model has the window.
    pub hidden: bool,
    pub came: Came,
    /// What was said, oldest first, the last thirty.
    pub said: Vec<String>,
    /// What stood when the message that is up was said: it goes when what it names no longer does (contract 473M point 1). None until the
    /// frame after it was said.
    pub about: Option<crate::panels::About>,
    /// How many messages gave way to the one that is up before they were read or put away (contract 473M point 2).
    pub waiting: usize,
    /// The estimate window's strip has been opened to the whole of its message (contract 490S point 4).
    pub foot_open: bool,
    /// The job has no cabinet boxes to set: the Cabinets tool's card is what mends that (contract 490S point 1). Read with the job.
    pub no_boxes: bool,
    /// The level last on show alone: where a tool taken up from All levels goes.
    pub last_level: Option<String>,
    /// The layers' sheet is pinned open: it stays while the others come and go.
    pub pinned: bool,
    /// The tool last used from each group of the dock, which the group's button then shows.
    pub last_items: Option<crate::tools::Tool>,
    pub last_systems: Option<crate::tools::Tool>,
    /// The Move tool in hand is to leave the thing where it is and make a copy that far away (Copy, in the panel for a thing).
    pub copying: bool,
    /// The rows of the panel for a thing that are open: Price, Where it came from, Work (closed at first; kept while the program runs).
    pub rows_open: [bool; 3],
    /// How wide the view's cluster really stands, in the panels' own units, as the last layout measured it (0: not yet measured): the dock folds against
    /// the room this leaves (call 267, point 1).
    pub view_real: f32,
    /// How wide the view's cluster stood when it last stood in full, measured as `view_real` is (0: not yet): whether it folds is worked from this
    /// alone (call 278), so that folding cannot change it.
    pub view_full: f32,
    /// The panel of the tool in hand on a small window (contract 498S, point 2): how tall it stood with all it has, as the last layout measured it.
    pub tool_panel: Option<crate::panels::ToolPanel>,
    /// What that panel folded away has been opened with its "More".
    pub tool_more: bool,
    /// The head of Import or Export that is open (one at a time; shut again with the sheet).
    pub head: Option<crate::bring::sheets::Head>,
    /// The colours and marks that are on the drawing now, as the legend lists them (contract 495K).
    pub legend: Vec<crate::legend::Row>,
    /// Whether its control stands on the view's line; else, while there is anything to say, it is a row of the View list.
    pub legend_on_line: bool,
    /// What a row of Import or Export asks, by a list to pick from in the sheet's place.
    pub ask: Option<crate::bring::sheets::Ask>,
}

impl Glass {
    /// A message is kept for the list of Messages.
    pub fn keep(&mut self, message: &str) {
        let one = message.lines().next().unwrap_or("").trim();
        if one.is_empty() || self.said.last().is_some_and(|last| last == one) {
            return;
        }
        self.said.push(one.to_string());
        if self.said.len() > 30 {
            self.said.remove(0);
        }
    }
}

/// The menu that is open, whatever was pressed: a value being typed that belongs to a sheet brings the sheet, so that nothing is typed out of
/// sight (as the panels did).
pub fn open_menu(doc: &Doc) -> Option<Menu> {
    match doc.entry.as_ref().map(|e| e.0) {
        Some(Entry::BringIn(_) | Entry::Drawing) => Some(Menu::Bring),
        Some(Entry::Storey) => Some(Menu::Levels),
        Some(Entry::NewItem) => Some(Menu::Items),
        // On the bench (call 195, 268) the tool chest stays beside the item, so that another item's Change puts it on the bench; the dock is away there.
        _ => doc.glass.menu.or(doc.bench.is_some().then_some(Menu::Items)),
    }
}

/// The controls each menu holds, by their names on the map: a control of a menu that is shut is reached through its opener.
pub fn names_in(menu: Menu, doc: &Doc, snap: &Snapshot) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    match menu {
        Menu::Job => out.extend(["Import", "Export", "Save", "Save as", "Builder", "Activity log", "Shortcuts", "Getting started", "Smaller text", "Larger text"].map(String::from)),
        // The rows a sheet opens on and its heads; what is under a head has a way of its own (`bring::sheets::ways`).
        Menu::Bring | Menu::Write => {
            let (first, under) = crate::bring::sheets::rows_of(menu);
            out.extend(first.into_iter().map(String::from));
            out.extend(under.into_iter().map(|(head, _)| head.named(menu)));
        }
        Menu::Steps => out.extend(crate::panels::steps_of(snap).iter().map(|s| format!("Step: {}", s.what))),
        Menu::Messages | Menu::Keys | Menu::Legend => {}
        Menu::Levels => {
            if snap.storeys.len() > 1 {
                out.push("All levels".into());
            }
            for storey in &snap.storeys {
                out.push(format!("Level {}", storey.name));
                out.push(format!("Show level {}", storey.name));
            }
            out.push("Add level".into());
        }
        Menu::Layers => {
            out.extend(crate::trades::TRADES.map(String::from));
            out.extend(crate::panels::layers_state(doc, snap).into_iter().map(|(name, _, _)| format!("Show {name}")));
            // What is shown on the model itself, which every job has (Clashes only where there are some).
            out.extend(["Show See through", "Show Sizes", "Show Known, Assumed, Unknown", "Show Clashes"].map(String::from));
            for l in snap.drawings.iter().filter(|l| doc.show.storey.as_deref().is_none_or(|s| s == l.storey)) {
                out.push(format!("Drawing {}", l.name));
            }
            if snap.drawings.iter().any(|l| doc.show.storey.as_deref().is_none_or(|s| s == l.storey)) {
                out.extend(["Set scale", "Line up"].map(String::from));
            }
            for system in &snap.systems {
                out.push(format!("System {}", system.takeoff.name));
                if !system.takeoff.path.is_empty() {
                    out.push(format!("Show system {}", system.takeoff.name));
                }
            }
            out.push("Pin".into());
        }
        Menu::View => {
            // The cluster folded (call 278): Walk, Whole job and the north arrow are rows of this list, where they would stand on the cluster.
            if crate::panels::view_folds(doc) {
                if doc.bench.is_none() && (doc.glass.came.walk || doc.walk) {
                    out.push("Walk".into());
                }
                out.push("Whole job".into());
                if doc.bench.is_none() && doc.glass.came.walk && !doc.walk {
                    out.push("North arrow".into());
                }
            }
            if crate::legend::in_the_list(doc) {
                out.push(LEGEND.into());
            }
            out.extend(["Sun", "Tilt on zoom"].map(String::from));
            if doc.sun.open {
                out.extend(["Earlier", "Later", "Month before", "Month after"].map(String::from));
            }
        }
        Menu::Items => {
            out.push("New item".into());
            for (_, name, _, _, _) in &snap.items {
                out.push(format!("Item {name}"));
                out.push(format!("Change item {name}"));
            }
        }
        Menu::Cabinets => {
            out.extend(ITEMS.map(|t| t.name().to_string()));
            out.push("All items".into());
        }
        Menu::Systems => out.extend(SYSTEMS.map(|t| t.name().to_string())),
        Menu::More => {
            // What the room left no place for on the dock stands first (call 264, point 1).
            out.extend(crate::panels::BUILDING_SIX[crate::panels::dock_plan(doc).building..].iter().map(|t| t.name().to_string()));
            out.extend(ITEMS.map(|t| t.name().to_string()));
            out.extend(SYSTEMS.map(|t| t.name().to_string()));
            out.push("All items".into());
        }
    }
    out
}

/// The control that opens a menu, and the menu that control is in: "Price list" is in the Bring in sheet, opened by "Bring in", which is in the job's
/// menu, opened by "Job menu". The kit follows each in turn.
fn opener_of(menu: Menu) -> &'static str {
    match menu {
        Menu::Job => Menu::Job.opener(),
        // Each sheet is opened by the row of the job's menu that has its name.
        Menu::Bring => "Import",
        Menu::Write => "Export",
        Menu::Steps => "Getting started",
        Menu::Messages => "Activity log",
        Menu::Keys => "Shortcuts",
        Menu::Levels => "Levels",
        Menu::Layers => "Layers",
        Menu::Legend => LEGEND,
        Menu::View => "View",
        // The list of items is opened by the foot of the flyout of "Cabinets and items".
        Menu::Items => "All items",
        Menu::Cabinets => "Cabinets and items",
        Menu::Systems => "Systems",
        Menu::More => "More tools",
    }
}

/// Every control that is in a menu that is shut, with the control that opens that menu: the map's `way` rows.
pub fn ways(doc: &Doc, snap: &Snapshot) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let open = open_menu(doc);
    // "Cabinets and items" and "Systems" stand on the dock, or are in "More tools" (a new job, or a room too small for both).
    let stand = crate::panels::dock_plan(doc).groups_stand;
    for menu in Menu::ALL {
        // Skipped: a sheet that is open, the layers' sheet while it is pinned, and the group of tools the dock does not have (it has either the two
        // groups or "More tools").
        let there = match menu {
            Menu::Cabinets | Menu::Systems => !stand,
            Menu::More => stand,
            Menu::Layers => open == Some(Menu::Layers) || doc.glass.pinned,
            // Their own ways, below.
            Menu::Bring | Menu::Write => true,
            _ => open == Some(menu),
        };
        if there {
            continue;
        }
        for name in names_in(menu, doc, snap) {
            // The sun's own controls are reached through its row once the sheet is open.
            let opener = if matches!(name.as_str(), "Earlier" | "Later" | "Month before" | "Month after") && !doc.sun.open { "Sun" } else { opener_of(menu) };
            // Pinned layers are in view without a way.
            out.push((name, opener.to_string()));
        }
    }
    out.extend(crate::bring::sheets::ways(doc, open));
    out.extend(selection_ways(doc, snap));
    out.extend(crate::sheet::ways(doc, snap));
    out.extend(crate::panels::tool_ways(doc));
    out
}

/// The controls of the panel for a thing that are inside a row that is closed, and the row that opens them.
fn selection_ways(doc: &Doc, snap: &Snapshot) -> Vec<(String, String)> {
    let Some(el) = &snap.selected else { return Vec::new() };
    if matches!(el.kind, Kind::System | Kind::Drawing) {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut add = |names: Vec<String>, row: usize, opener: &str| {
        if !doc.glass.rows_open[row] {
            out.extend(names.into_iter().map(|n| (n, opener.to_string())));
        }
    };
    let mut price: Vec<String> = ["Assembly", "Unit cost", "Add line item", "Material", "Labor on or off"].map(String::from).to_vec();
    if let Some((_, unit)) = el.kind.allowance_by() {
        price.push(format!("Allowance, $/{unit}"));
    }
    let mut lines: Vec<&str> = Vec::new();
    for row in &el.rows {
        if let Some((_, line)) = row.label.split_once(": ") {
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    price.extend(lines.iter().map(|l| format!("Remove line item: {l}")));
    add(price, 0, "Price");
    // Where it came from holds what a wall may be hiding too (Bearing, and what is in the wall): they are reached through the row (call 277).
    let mut came: Vec<String> = snap.takes.iter().map(|(what, _)| theme::spoken(&crate::panels::pretty(what))).collect();
    if el.rows.iter().any(|r| r.label == buildos_world::hidden::BEARING) {
        came.extend(["Bearing", "Not bearing"].map(String::from));
    }
    if el.rows.iter().any(|r| r.label == buildos_world::hidden::IN_THE_WALL) {
        came.push("In the wall".to_string());
    }
    if el.kind == Kind::Floor && el.rows.iter().any(|r| r.label == "edge") {
        came.extend(crate::panels::EDGES.map(|e| e.0.to_string()));
    }
    add(came, 1, "Where it came from");
    add(["Existing", "To demolish", "New work", "Take its lines off", "Keep its lines", "Pitch", "Steeper", "Flatter", "Move eave", "Eave out 6 in", "Eave in 6 in", "Gable", "Whole roof", "Turn a quarter", "Select all on this level"].map(String::from).to_vec(), 2, "Work");
    out
}

/// The menu opened by its opener, or put away by it when it is open.
pub fn toggle(doc: &mut Doc, menu: Menu) {
    doc.glass.menu = if doc.glass.menu == Some(menu) { None } else { Some(menu) };
    doc.touch();
}

/// What has come to the job, kept once it has come (call 242, point 6). Run each frame; the window is drawn again only when something came.
pub fn grow(mut doc: ResMut<Doc>, snap: Res<Snapshot>, mut was: Local<(bool, bool, bool)>) {
    // A sheet that was opened to ask for something goes when the asking is done: a file picked or given up, a level added, an item taken in hand.
    let asking = (matches!(doc.entry, Some((Entry::BringIn(_) | Entry::Drawing, _))), matches!(doc.entry, Some((Entry::Storey, _))), doc.placing.is_some());
    let done = (was.0 && !asking.0 && doc.glass.menu == Some(Menu::Bring) && doc.glass.ask.is_none()) || (was.1 && !asking.1 && doc.glass.menu == Some(Menu::Levels)) || (!was.2 && asking.2 && doc.glass.menu == Some(Menu::Items));
    *was = asking;
    if done {
        doc.glass.menu = None;
        doc.touch();
    }
    // Import and Export open on their first rows each time: a head or a question goes with the sheet it was in.
    if (doc.glass.head.is_some() || doc.glass.ask.is_some()) && !matches!(open_menu(&doc), Some(Menu::Bring | Menu::Write)) {
        doc.glass.head = None;
        doc.glass.ask = None;
        doc.touch();
    }
    let bare = unscaled(&doc, &snap);
    if doc.glass.unscaled != bare {
        doc.glass.unscaled = bare;
        doc.touch();
    }
    let walls = snap.fabric.iter().any(|(_, el)| el.kind == Kind::Wall);
    let priced = snap.estimate.as_ref().is_some_and(|e| !e.lines.is_empty() || !e.allowance_on.is_empty());
    let was = doc.glass.came;
    let now = Came {
        undo: was.undo || doc.draw.edits > 0 || !doc.draw.history.labels(false).is_empty() || !doc.draw.history.labels(true).is_empty(),
        // The first thing to show: something drawn, or a plan laid under the tracing (its scale and line-up are in the layers' sheet).
        layers: was.layers || !snap.drawn.is_empty() || !snap.drawings.is_empty(),
        // A house with nothing of it priced has a price to show too: "Not priced" (contract 495N, point 3).
        price: was.price || priced || snap.pricing.as_ref().is_some_and(|p| !p.not_priced.is_empty()),
        walk: was.walk || walls,
        more: was.more || !snap.fabric.is_empty() || !snap.drawn.is_empty(),
    };
    if now != was {
        doc.glass.came = now;
        doc.touch();
    }
}

// ---------------------------------------------------------------- the job's cluster

/// A small arrowhead that says a control opens something: two strokes, `up` for what opens upward.
pub fn caret(p: &mut ChildSpawnerCommands, up: bool, colour: Color) {
    p.spawn((Node { width: px(6.0), height: px(6.0), border: UiRect { right: px(1.5), bottom: px(1.5), ..default() }, margin: UiRect { bottom: px(if up { -3.0 } else { 3.0 }), ..default() }, flex_shrink: 0.0, ..default() }, BorderColor::all(colour), UiTransform { rotation: Rot2::degrees(if up { 225.0 } else { 45.0 }), ..default() }, Pickable::IGNORE));
}

/// The job's name, which opens the job's menu; Undo and Redo once something has been done; and the way to save (call 257, point 6).
pub fn job_cluster(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let tight = crate::panels::layout(doc).tight;
    let key = |l: char| if tight { String::new() } else { crate::screen::command_key(l) };
    let wide = crate::panels::bar_width(doc);
    // The job's name whole, up to two fifths of the window's width; past that it ends in an ellipsis and the whole of it is said when the pointer
    // rests on it (call 248, point 9). A letter of the name at 15 is about 8.4 dots.
    let share = if wide < 900.0 { 0.28 } else { 0.4 };
    let letters = ((wide * share / 8.4) as usize).max(12);
    let cut = snap.title.chars().count() > letters;
    p.spawn(glass_card(Node { position_type: PositionType::Absolute, top: px(MARGIN), left: px(MARGIN), height: px(CLUSTER_H), padding: UiRect::horizontal(px(6.0)), align_items: AlignItems::Center, column_gap: px(2.0), ..default() })).with_children(|bar| {
        let mut name = bar.spawn((theme::rounded(Node { flex_shrink: 0.0, padding: UiRect::axes(px(8.0), px(4.0)), align_items: AlignItems::Center, column_gap: px(7.0), min_height: px(28.0), ..default() }, theme::BUTTON_RADIUS), BackgroundColor(Color::NONE), theme::Washed, named(Menu::Job.opener())));
        name.with_children(|n| {
            n.spawn((theme::name(fonts, if cut { crate::panels::one_line(&snap.title, letters) } else { snap.title.clone() }, 15.0, Weight::Semibold, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
            caret(n, false, theme::ink_soft());
        });
        if cut {
            name.insert(theme::Keyed(snap.title.clone()));
        }
        on_click(&mut name, |doc| toggle(doc, Menu::Job));
        if doc.glass.came.undo {
            // Undo with nothing to undo, and Redo with nothing to redo, keep the fainter ink; they are still pressed, and say so (call 257, point 5).
            let ink_of = |can: bool| if can { theme::ink() } else { theme::ink_disabled() };
            on_click(&mut theme::plain_button_in(bar, fonts, "Undo", &key('z'), ink_of(!doc.draw.history.labels(false).is_empty())), |doc| doc.press(KeyCode::KeyZ));
            on_click(&mut theme::plain_button_in(bar, fonts, "Redo", &key('y'), ink_of(!doc.draw.history.labels(true).is_empty())), |doc| doc.press(KeyCode::KeyY));
        }
        // Whether the job is saved, as one word that is also the way to save it: "Save" in ink while there is something to save, "Saved" in the
        // fainter ink when there is not (call 257, point 6). The name on the map is the one it always had: Save.
        let (said, ink) = if doc.edited { ("Save", theme::ink()) } else { ("Saved", theme::ink_disabled()) };
        let mut save = bar.spawn((theme::rounded(Node { align_items: AlignItems::Center, padding: UiRect::axes(px(8.0), px(4.0)), min_height: px(28.0), flex_shrink: 0.0, ..default() }, theme::BUTTON_RADIUS), BackgroundColor(Color::NONE), theme::Washed, named("Save"), theme::Keyed(crate::screen::command_key('s'))));
        save.with_child((text(fonts, said, 13.0, Weight::Medium, ink), TextLayout::no_wrap(), Pickable::IGNORE));
        on_click(&mut save, |doc| doc.press(KeyCode::F2));
    });
}

// ---------------------------------------------------------------- the price's cluster

/// Under this many units wide the price is in whole dollars.
const PRICE_WHOLE_BELOW: f32 = 900.0;

/// The price once, with its cents (whole dollars in a narrow window) and the mark of how sure it is; what it leaves out, said once; and how many things are to verify, which opens
/// Verify in field in the estimate window. The counts of Known, Assumed and Unknown are said when the pointer rests on the price.
pub fn price_cluster(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    if !doc.glass.came.price {
        return;
    }
    // The dollars riding are never left out (call 264, point 5): where the line is too short for them the cluster takes a second line.
    let two = crate::panels::bar_width(doc) < 1100.0;
    let node = if two {
        Node { position_type: PositionType::Absolute, top: px(MARGIN), right: px(MARGIN), min_height: px(CLUSTER_H), padding: UiRect::axes(px(14.0), px(3.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, overflow: Overflow::clip(), min_width: px(0.0), ..default() }
    } else {
        Node { position_type: PositionType::Absolute, top: px(MARGIN), right: px(MARGIN), height: px(CLUSTER_H), padding: UiRect::horizontal(px(14.0)), align_items: AlignItems::Center, column_gap: px(10.0), overflow: Overflow::clip(), min_width: px(0.0), ..default() }
    };
    p.spawn(glass_card(node)).with_children(|card| {
        let first = |bar: &mut ChildSpawnerCommands| {
        // Nothing in the job cost: "Not priced", whether nothing has a line or no line has a price (contract 495N, point 3).
        let priced = snap.estimate.as_ref().is_some_and(|e| e.job_cost.value.is_some());
        let (price, status) = match (&snap.estimate, priced) {
            // Short of room the figure gives way before its name does: whole dollars, as the recap parts them (contract 498S, point 3).
            (Some(e), true) => match (crate::sheet::price_said(e, false), e.price.value) {
                ((_, status), Some(x)) if crate::panels::bar_width(doc) < PRICE_WHOLE_BELOW => (format!("${}", view::figure(x, 0)), status),
                (said, _) => said,
            },
            _ => ("Not priced".to_string(), Status::Known),
        };
        let (known, assumed, unknown) = snap.tally;
        let counts = format!("{} Known, {} Assumed, {} Unknown", view::figure(known as f64, 0), view::figure(assumed as f64, 0), view::figure(unknown as f64, 0));
        let built = snap.pricing.as_ref().map(|p| p.not_priced.iter().map(|x| x.1).sum::<usize>()).filter(|n| *n > 0);
        // What it leaves out, a phrase each, and what is in it twice: each the model's own count and words (contract 495N, points 1 and 2).
        let mut out: Vec<String> = built.map(view::no_line_said).into_iter().collect();
        out.extend(snap.estimate.iter().flat_map(|e| e.left_out_each_said()));
        let waits = !out.is_empty();
        out.extend(snap.pricing.iter().flat_map(|p| p.twice_counts_said()));
        // The price and what it leaves out are one control: it opens the list of what is not priced (call 464, C). With nothing waiting
        // for a price they are words, as before: there is no list to open, and the window holds no more to press (VISUAL.md G2). (Its padding is taken back by its margin: the cluster stands as wide as it did.)
        let mut whole = bar.spawn(theme::rounded(Node { align_items: AlignItems::Center, column_gap: px(10.0), min_height: px(28.0), padding: UiRect::horizontal(px(6.0)), margin: UiRect::horizontal(px(-6.0)), flex_shrink: 0.0, ..default() }, theme::BUTTON_RADIUS));
        if !out.is_empty() {
            whole.insert((BackgroundColor(Color::NONE), theme::Washed, named("Job price")));
            on_click(&mut whole, crate::sheet::open_not_priced);
        }
        whole.with_children(|bar| {
        bar.spawn((Node { align_items: AlignItems::Center, column_gap: px(7.0), flex_shrink: 0.0, ..default() }, theme::Keyed(counts))).with_children(|b| {
            // A dollar figure without its name is not a builder's figure: job cost and price are two (call 248, point 1). Over lines not
            // priced it is the price so far (call 464, C). The name is never left out, however narrow the window (contract 498S, point 3).
            let label = snap.estimate.as_ref().map_or("Price", |e| crate::sheet::price_label(e, snap));
            // "Not priced" is the whole of it: no name before it. A price's name is never left out (contract 498S, point 3).
            if priced {
                b.spawn((text(fonts, label, 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
            }
            if priced {
                theme::sure_mark(b, status);
            }
            b.spawn((text(fonts, price, if priced { 15.0 } else { 13.0 }, if priced { Weight::Semibold } else { Weight::Regular }, if priced { theme::figure_ink(status) } else { theme::ink_soft() }), TextLayout::no_wrap(), Pickable::IGNORE));
        });
        // What the price leaves out, said once: how many things are built and in no line of it (J19-48), and how many lines it leaves out for want
        // of a figure (J22A-9). One open red circle, and the words in ink.
        if !out.is_empty() {
            bar.spawn((Node { align_items: AlignItems::Center, column_gap: px(6.0), flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|b| {
                if waits {
                    theme::sure_mark(b, Status::Unknown);
                }
                // Three or more stand in two short rows, so that the cluster is no wider for them.
                b.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, Pickable::IGNORE)).with_children(|rows| {
                    for some in out.chunks(if out.len() > 2 { 2 } else { out.len() }) {
                        rows.spawn((Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }, Pickable::IGNORE)).with_children(|r| {
                            for said in some {
                                r.spawn((text(fonts, said.clone(), 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                            }
                        });
                    }
                });
            });
        }
        });
        };
        let second = |bar: &mut ChildSpawnerCommands| {
        let questions = snap.verify.questions.len();
        if questions > 0 {
            // One control, in ink: how many questions, and the dollars that ride on them; it opens Verify in field.
            let said = snap.verify.bar_said();
            let on = doc.tab == crate::model::Tab::Verify;
            let mut go = bar.spawn((theme::rounded(Node { align_items: AlignItems::Center, padding: UiRect::axes(px(8.0), px(4.0)), min_height: px(28.0), flex_shrink: 0.0, ..default() }, theme::BUTTON_RADIUS), BackgroundColor(if on { theme::accent_glass() } else { Color::NONE }), theme::Washed, named("VIF")));
            go.with_child((text(fonts, said, 13.0, Weight::Medium, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
            on_click(&mut go, |doc| {
                doc.tab = crate::model::Tab::Verify;
                doc.redraw();
            });
        }
        };
        if two {
            card.spawn(Node { align_items: AlignItems::Center, column_gap: px(10.0), min_height: px(28.0), flex_shrink: 0.0, ..default() }).with_children(|row| first(row));
            second(card);
        } else {
            first(card);
            second(card);
        }
    });
}

// ---------------------------------------------------------------- the next step

/// The one thing to do next, as one line under the job's cluster, with how far the first job is; pressed, the nine steps; a mark puts it away, and
/// afterwards the steps are under Help (call 242, point 6).
/// The next-step line's words, or none once it is put away or every step is done.
pub fn next_step_text(doc: &Doc, snap: &Snapshot) -> Option<String> {
    if !next_step_stands(doc) {
        return None;
    }
    let all = crate::panels::steps_of(snap);
    let done = all.iter().filter(|s| s.done).count();
    // Nothing is traced over a plan with no scale: that comes before whatever step is next.
    if doc.glass.unscaled {
        return Some(next_said("Set the drawing's scale", done, all.len()));
    }
    let next = all.iter().position(|s| !s.done)?;
    Some(next_said(all[next].what, done, all.len()))
}

/// Whether the next-step line stands: until it is put away, and while a plan on show has no scale.
pub fn next_step_stands(doc: &Doc) -> bool {
    !doc.glass.guide_away || doc.glass.unscaled
}

/// A plan under the level on show (under any, with every level on show) that has no scale yet.
fn unscaled(doc: &Doc, snap: &Snapshot) -> bool {
    snap.drawings.iter().any(|l| doc.show.storey.as_deref().is_none_or(|s| s == l.storey) && l.drawing.feet_per_unit().is_none())
}

/// The next-step line's words: the step, and how many of the steps are done (call 281: "9 of 10" beside "85 to verify" read as nine verified).
pub fn next_said(what: &str, done: usize, of: usize) -> String {
    format!("Next: {what} \u{b7} {done} of {of}")
}

/// How many lines the next-step line takes: the room it has is 60% of the window less its padding (6 each side), the line's own (8 each side) and the mark
/// that puts it away (about 28), and a letter of its lettering is about 6.9 wide. One line when it fits; a second before a word is lost.
pub fn next_step_lines(words: &str, window: f32) -> usize {
    let room = (window * 0.6 - 12.0 - 16.0 - 28.0).max(60.0);
    ((words.chars().count() as f32 * 6.9) / room).ceil().max(1.0) as usize
}

/// How tall the next-step line stands: 32, and 17 more for each line after the first.
pub fn next_step_height(lines: usize) -> f32 {
    32.0 + 17.0 * (lines.max(1) - 1) as f32
}

/// The control the next step is done with, while there is one and it is not Set scale, which the line holds by itself.
fn next_control(doc: &Doc, snap: &Snapshot) -> Option<&'static str> {
    if doc.glass.unscaled {
        return None;
    }
    crate::panels::steps_of(snap).into_iter().find(|s| !s.done).map(|s| s.control)
}

/// The control that stands beside the next-step line: the one the step names, where that is not on the window already by the same word
/// (Wall on the dock, how many VIF by the price). Standing twice, it was one thing more to press than a quiet window
/// has (docs/VISUAL.md, section G, line 2).
pub fn beside_next(doc: &Doc, snap: &Snapshot) -> Option<&'static str> {
    let on_the_dock = |control: &str| crate::panels::BUILDING_SIX[..crate::panels::dock_plan(doc).building].iter().any(|t| t.name() == control);
    next_control(doc, snap).filter(|control| match *control {
        "VIF list" => !doc.glass.came.price || snap.verify.questions.is_empty(),
        "Job price" => !doc.glass.came.price,
        control => !on_the_dock(control),
    })
}

/// How wide the control beside the next-step line stands, with its gap (a letter at 13 is about 6.9, and its padding and edges 24).
fn control_width(word: &str) -> f32 {
    word.chars().count() as f32 * 6.9 + 26.0
}

/// The room the next-step line's words are laid in, as `next_step_lines` counts it: the window less what stands on the line beside them.
fn next_step_room(doc: &Doc, snap: &Snapshot) -> f32 {
    // Set scale, about 84 wide, stands on the line in the place of the mark that puts it away, about 28.
    let beside = if doc.glass.unscaled { 56.0 } else { beside_next(doc, snap).map_or(0.0, control_width) };
    crate::panels::bar_width(doc) - beside / 0.6
}

/// Bring the control a step names into view, or, where it is in view already, press it (call 487, point 6). `menu` is the one the control is in
/// while that one is shut; `thing` is what an assembly is to go on.
fn go_to_step(doc: &mut Doc, control: &str, menu: Option<Menu>, thing: Option<String>) {
    use crate::tools::{start, Tool};
    let tool = crate::panels::BUILDING_SIX.into_iter().find(|t| t.name() == control);
    match (control, menu, tool) {
        ("Assembly", ..) => {
            // On the panel of the first thing nothing is priced on, its Price row open.
            doc.glass.menu = None;
            if let Some(path) = thing {
                doc.select(&path);
            }
            doc.glass.rows_open[0] = true;
        }
        ("VIF list", ..) => {
            doc.glass.menu = None;
            crate::second::set_mode(doc, crate::second::Mode::Estimate);
            doc.tab = crate::model::Tab::Verify;
        }
        ("Job price", ..) => {
            doc.glass.menu = None;
            crate::sheet::open_not_priced(doc);
        }
        // Beside the next step while a plan has no scale; under Plans, in Layers, once it has.
        ("Set scale", ..) if doc.glass.unscaled => start(doc, Tool::Scale),
        (_, Some(menu), _) => doc.glass.menu = Some(menu),
        (_, None, Some(tool)) => start(doc, tool),
        // In view already, in a sheet that is open.
        _ => {}
    }
    doc.redraw();
}

/// What a press on a step does, worked out as the panels are made: the control, the menu it is in, and the first thing with no price on it.
fn step_way(doc: &Doc, snap: &Snapshot, control: &'static str) -> impl Fn(&mut Doc) + Send + Sync + 'static {
    let stand = crate::panels::dock_plan(doc).groups_stand;
    let menu = [Menu::Levels, Menu::Bring, Menu::Layers, Menu::Systems, Menu::More].into_iter().find(|m| match m {
        Menu::Systems => stand,
        Menu::More => !stand,
        _ => true,
    } && names_in(*m, doc, snap).iter().any(|n| n == control));
    let thing = snap.not_priced_paths.iter().find(|p| snap.fabric.iter().any(|(_, el)| el.path == **p && snap.assemblies.iter().any(|a| a.1.contains(&el.kind)))).or(snap.not_priced_paths.first()).cloned();
    move |doc| go_to_step(doc, control, menu, thing.clone())
}

pub fn next_step(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let Some(words) = next_step_text(doc, snap) else { return };
    p.spawn(glass_card(Node { position_type: PositionType::Absolute, top: px(MARGIN + CLUSTER_H + 8.0), left: px(MARGIN), min_height: px(32.0), padding: UiRect::axes(px(6.0), px(0.0)), align_items: AlignItems::Center, column_gap: px(2.0), max_width: percent(60.0), overflow: Overflow::clip(), ..default() })).with_children(|bar| {
        let mut line = bar.spawn((theme::rounded(Node { padding: UiRect::axes(px(8.0), px(3.0)), align_items: AlignItems::Center, min_height: px(24.0), flex_shrink: 1.0, min_width: px(0.0), ..default() }, theme::BUTTON_RADIUS), BackgroundColor(Color::NONE), theme::Washed, named(Menu::Steps.opener())));
        line.with_child((text(fonts, words, 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
        on_click(&mut line, |doc| toggle(doc, Menu::Steps));
        // Where a plan has no scale the way to set it is here, and the line is not put away until it is set.
        if doc.glass.unscaled {
            on_click(&mut theme::button(bar, fonts, "Set scale", "", doc.draw.tool == Some(crate::tools::Tool::Scale)), |doc| crate::tools::start(doc, crate::tools::Tool::Scale));
            return;
        }
        // The control the step names, beside its words, by its own word (call 487, point 6), where it is not in view already.
        if let Some(control) = beside_next(doc, snap) {
            let mut go = theme::button(bar, fonts, control, "", false);
            go.insert(Named { name: format!("Next step: {control}"), scrolls: false });
            on_click(&mut go, step_way(doc, snap, control));
        }
        let mut away = bar.spawn((theme::rounded(Node { padding: UiRect::axes(px(8.0), px(3.0)), align_items: AlignItems::Center, min_height: px(24.0), flex_shrink: 0.0, ..default() }, theme::BUTTON_RADIUS), BackgroundColor(Color::NONE), theme::Washed, named("Put the next step away")));
        away.with_child((text(fonts, "\u{d7}", 13.0, Weight::Medium, theme::ink_soft()), Pickable::IGNORE));
        on_click(&mut away, |doc| {
            doc.glass.guide_away = true;
            if doc.glass.menu == Some(Menu::Steps) {
                doc.glass.menu = None;
            }
            doc.say(Tone::Done, "The next step is put away. It is under Getting started, in the job's menu.");
            doc.touch();
        });
    });
}

// ---------------------------------------------------------------- sheets

/// A sheet over the model: a card of glass at the job's corner, with its title, and under it what it holds, which scrolls when there is more than
/// fits. `scrolled` is where the scroll stands.
fn sheet_at_job(p: &mut ChildSpawnerCommands, fonts: &Fonts, name: &str, title: &str, (top, bottom): (f32, f32), width: f32, scrolled: f32, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    // The sheet takes the height its rows ask, and no more than lies between the bars above it and the tools below.
    p.spawn((Node { position_type: PositionType::Absolute, top: px(top), bottom: px(bottom), left: px(MARGIN), width: px(width), flex_direction: FlexDirection::Column, ..default() }, Pickable::IGNORE)).with_children(|room| {
    room.spawn((glass_card(Node { max_height: percent(100.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(8.0)), ..default() }), named(name))).with_children(|card| {
        if !title.is_empty() {
            card.spawn(Node { padding: UiRect { left: px(14.0), right: px(14.0), bottom: px(6.0), top: px(2.0) }, flex_shrink: 0.0, ..default() }).with_child((text(fonts, title, 15.0, Weight::Semibold, theme::ink()), Pickable::IGNORE));
        }
        card.spawn((
            Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, min_height: px(0.0), padding: UiRect::axes(px(8.0), px(0.0)), overflow: Overflow::scroll_y(), ..default() },
            ScrollPosition(Vec2::new(0.0, scrolled)),
            crate::panels::BrowserScroll,
        ))
        .with_children(|c| {
            c.spawn(crate::panels::thumb(2));
            build(c);
        });
        crate::panels::more_below(card, fonts, 2);
    });
    });
}

/// One row of a menu: its word, and what it does; the row's name on the map is `name`.
fn menu_row(c: &mut ChildSpawnerCommands, fonts: &Fonts, name: &str, word: &str, hint: &str, act: impl Fn(&mut Doc) + Send + Sync + 'static) {
    crate::panels::row(c, false, name.to_string(), act, |r| {
        r.spawn((text(fonts, word, 13.0, Weight::Medium, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
        if !hint.is_empty() {
            r.spawn(Node { flex_grow: 1.0, ..default() });
            r.spawn((text(fonts, hint, 11.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
        }
    });
}

/// The builder's row on the job's menu (call 505), with the name it holds, and its field under it while it is typed.
fn builder_row(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    let held = doc.job.builder().unwrap_or_default().to_string();
    let shown = if held.chars().count() > 16 { format!("{}…", held.chars().take(15).collect::<String>().trim_end()) } else { held.clone() };
    menu_row(c, fonts, "Builder", "Builder", &shown, move |doc| {
        doc.open(crate::model::Entry::Builder, held.clone());
        doc.fresh = !held.is_empty();
    });
    if let Some((crate::model::Entry::Builder, typed)) = &doc.entry {
        c.spawn(Node { padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|f| {
            theme::field(f, fonts, "Builder's name", typed, "", if doc.fresh { 3 } else { 1 }, MENU_W - 40.0);
        });
    }
}

/// Where the job's sheets stand, down from the window's top and up from its foot: under the next-step line while it stands, so that a sheet never
/// lies over another floating thing, and ending 8 above the tools, whatever the lettering (what is longer than the room scrolls). What was said and
/// the chip that reads the pointer stand aside while a sheet is open, so nothing else is reserved (call 264, points 4 and 8).
#[cfg(test)]
pub fn sheet_room(doc: &Doc) -> (f32, f32) {
    sheet_room_for(doc, 1)
}

/// The same with the next-step line on `lines` lines: the top of a sheet follows the line's real height, so that a line on two lines never lies over a sheet.
pub fn sheet_room_for(doc: &Doc, lines: usize) -> (f32, f32) {
    (MARGIN + CLUSTER_H + 8.0 + if next_step_stands(doc) { next_step_height(lines) + 8.0 } else { 0.0 }, crate::panels::glass_edges(doc).3 + 8.0)
}

/// The job's menu, under the job's cluster, and the sheets it opens.
pub fn menus(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, plans: &crate::plans::Plans, scrolled: f32) {
    let open = open_menu(doc);
    // The layers' sheet stays while it is pinned, and then does not scroll when another sheet is open (one scroll at a time).
    if doc.glass.pinned && open != Some(Menu::Layers) {
        // It keeps its wheel unless another sheet that scrolls is open with it.
        let other = matches!(open, Some(Menu::Job | Menu::Bring | Menu::Write | Menu::Steps | Menu::Messages | Menu::Keys | Menu::Levels | Menu::View | Menu::Items));
        layers_sheet(p, fonts, doc, snap, plans, if other { 0.0 } else { scrolled }, !other);
    }
    let Some(menu) = open else { return };
    let room = next_step_room(doc, snap);
    let lines = next_step_text(doc, snap).map_or(1, |w| next_step_lines(&w, room));
    let (top, bottom) = sheet_room_for(doc, lines);
    // Nothing else stands over the tools while one of these sheets is open: what was said and the chip that reads the pointer stand aside (call 264,
    // points 4 and 8), so the sheet's room runs down to the tools, with 8 clear. Levels, Layers and View do not use this room.
    match menu {
        Menu::Job => sheet_at_job(p, fonts, "Job menu sheet", "", (top, bottom), MENU_W, scrolled, |c| {
            menu_row(c, fonts, "Import", "Import", "", |doc| {
                doc.glass.menu = Some(Menu::Bring);
                doc.touch();
            });
            menu_row(c, fonts, "Export", "Export", "", |doc| {
                doc.glass.menu = Some(Menu::Write);
                doc.touch();
            });
            menu_row(c, fonts, "Save", "Save", &crate::screen::command_key('s'), |doc| doc.press(KeyCode::F2));
            menu_row(c, fonts, "Save as", "Save as", "", |doc| {
                doc.glass.menu = None;
                crate::tools::ask_layout_name(doc);
                doc.tab = crate::model::Tab::Layouts;
                doc.touch();
            });
            builder_row(c, fonts, doc);
            menu_row(c, fonts, "Activity log", "Activity log", "", |doc| {
                doc.glass.menu = Some(Menu::Messages);
                doc.touch();
            });
            menu_row(c, fonts, "Shortcuts", "Shortcuts", "", |doc| {
                doc.glass.menu = Some(Menu::Keys);
                doc.touch();
            });
            menu_row(c, fonts, "Getting started", "Getting started", "", |doc| {
                doc.glass.menu = Some(Menu::Steps);
                doc.touch();
            });
            c.spawn((Node { height: px(1.0), margin: UiRect::vertical(px(4.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::glass_rule()), Pickable::IGNORE));
            c.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), padding: UiRect::axes(px(6.0), px(2.0)), flex_shrink: 0.0, ..default() }).with_children(|r| {
                r.spawn((text(fonts, crate::screen::lettering_said(doc.fit.shown()), 13.0, Weight::Medium, theme::ink_soft()), Pickable::IGNORE));
                for (label, name, by) in [("Smaller", "Smaller text", -1_i8), ("Larger", "Larger text", 1_i8)] {
                    let mut e = theme::flat_button(r, fonts, label, "", false);
                    e.insert(Named { name: name.to_string(), scrolls: true });
                    on_click(&mut e, move |doc| crate::screen::lettering_step(doc, by));
                }
            });
        }),
        Menu::Bring => sheet_at_job(p, fonts, "Import sheet", "Import", (top, bottom), SHEET_W, scrolled, |c| crate::bring::sheets::import_sheet(c, fonts, doc)),
        Menu::Write => sheet_at_job(p, fonts, "Export sheet", "Export", (top, bottom), SHEET_W, scrolled, |c| crate::bring::sheets::export_sheet(c, fonts, doc)),
        Menu::Steps => sheet_at_job(p, fonts, "Getting started sheet", "Getting started", (top, bottom), SHEET_W + 40.0, scrolled, |c| steps_rows(c, fonts, doc, snap)),
        Menu::Messages => sheet_at_job(p, fonts, "Activity log sheet", ACTIVITY_LOG, (top, bottom), SHEET_W + 40.0, scrolled, |c| {
            if doc.glass.said.is_empty() {
                c.spawn((text(fonts, NO_ACTIVITY, 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
            }
            for said in activity_lines(&doc.glass.said) {
                c.spawn(Node { padding: UiRect::axes(px(6.0), px(4.0)), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, said, 13.0, Weight::Regular, theme::ink()), Pickable::IGNORE));
            }
        }),
        Menu::Levels => sheet_at_view(p, fonts, doc, snap, "Levels sheet", "Levels", if doc.glass.pinned { SHEET_W + 8.0 } else { 0.0 }, SHEET_W, true, scrolled, |c| crate::panels::levels_block(c, fonts, doc, snap)),
        Menu::Layers => layers_sheet(p, fonts, doc, snap, plans, scrolled, true),
        Menu::Legend => sheet_at_view(p, fonts, doc, snap, "Legend sheet", LEGEND, if doc.glass.pinned { SHEET_W + 8.0 } else { 0.0 }, SHEET_W, true, scrolled, |c| crate::legend::block(c, fonts, &doc.glass.legend)),
        Menu::View => sheet_at_view(p, fonts, doc, snap, "View sheet", "View", if doc.glass.pinned { SHEET_W + 8.0 } else { 0.0 }, SHEET_W, true, scrolled, |c| view_rows(c, fonts, doc)),
        Menu::Items => sheet_at_job(p, fonts, "Tool chest sheet", "", (top, bottom), ITEMS_W, scrolled, |c| {
            // The title, and at its right the mark that puts the sheet away, as the message card has (call 267, point 5): no button named Close stands in the list.
            c.spawn(Node { align_items: AlignItems::Center, padding: UiRect { left: px(6.0), right: px(6.0), bottom: px(4.0), top: px(2.0) }, flex_shrink: 0.0, ..default() }).with_children(|h| {
                h.spawn((text(fonts, "Tool chest", 15.0, Weight::Semibold, theme::ink()), Pickable::IGNORE));
                h.spawn(Node { flex_grow: 1.0, ..default() });
                // (On the bench the chest stays beside the item and cannot be put away.)
                if doc.bench.is_none() {
                    let mut away = theme::flat_button(h, fonts, "\u{00D7}", "", false);
                    away.insert(Named { name: "Put the tool chest away".into(), scrolls: true });
                    on_click(&mut away, |doc| {
                        doc.glass.menu = None;
                        doc.touch();
                    });
                }
            });
            crate::panels::chest_block(c, fonts, doc, snap);
        }),
        Menu::Cabinets | Menu::Systems | Menu::More => {}
        Menu::Keys => sheet_at_job(p, fonts, "Shortcuts sheet", "Keyboard shortcuts", (top, bottom), SHEET_W + 40.0, scrolled, |c| {
            for (key, what) in keys_said(std::env::consts::OS) {
                c.spawn(Node { column_gap: px(10.0), padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }).with_children(|r| {
                    r.spawn(Node { width: px(96.0), flex_shrink: 0.0, ..default() }).with_child((text(fonts, key, 13.0, Weight::Medium, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
                    r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child((text(fonts, what, 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
                });
            }
        }),
    }
}

/// The keys as the Keys sheet lists them: Save by the key the job's menu names for it, then "or F2" (call 281).
pub fn keys_said(os: &str) -> Vec<(String, &'static str)> {
    KEYS.iter().map(|(key, what)| (if *key == "F2" { format!("{} or F2", crate::screen::key_said(os, 's')) } else { key.to_string() }, *what)).collect()
}

/// The keys of the model window, as the Keys sheet lists them.
const KEYS: &[(&str, &str)] = &[
    ("1 to 6", "Wall, Door, Window, Floor, Room, Roof"),
    ("7 to 0", "Duct, Pipe, Conduit, Cable"),
    ("P, M and G", "Pitch, eave, gable"),
    ("Delete", "Delete"),
    ("Esc", "Cancel"),
    ("T", "Plan or 3D"),
    ("V", "Walk"),
    ("F", "Zoom to fit"),
    ("X", "See through"),
    ("Drag", "Pan"),
    ("Right-drag", "Orbit"),
    ("Wheel", "Zoom"),
    ("Double-click", "Fly to"),
    ("Tab", "Hide panels"),
    ("Shift+Tab", "Next roof plane"),
    ("Q", "Rotate"),
    ("C", "Assembly"),
    ("U", "Unit cost"),
    ("B", "Allowance"),
    ("F2", "Save"),
    ("Ctrl+Z", "Undo"),
    ("Ctrl+Y", "Redo"),
    ("F12", "Save picture"),
];

/// The nine steps of the first job, each with how it is done where it is the next.
fn steps_rows(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let all = crate::panels::steps_of(snap);
    let next = all.iter().position(|s| !s.done);
    // How a thing is priced is there to read as soon as a line waits for a price, not only once the ducts are run (call 464, C).
    let to_price = snap.estimate.as_ref().is_some_and(|e| !e.job_cost.left_out.is_empty());
    for (i, step) in all.iter().enumerate() {
        let now = next == Some(i);
        let open = now || (to_price && step.what == crate::panels::PRICE_IT);
        // The whole row is pressed: it opens the way to the control the step names (call 487, point 6).
        let mut row = c.spawn((Node { column_gap: px(7.0), padding: UiRect::axes(px(6.0), px(3.0)), min_height: px(24.0), align_items: AlignItems::FlexStart, flex_shrink: 0.0, border_radius: BorderRadius::all(px(6.0)), ..default() }, BackgroundColor(if now { theme::accent_wash() } else { Color::NONE }), theme::Washed, Named { name: format!("Step: {}", step.what), scrolls: true }));
        on_click(&mut row, step_way(doc, snap, step.control));
        row.with_children(|r| {
            r.spawn(Node { margin: UiRect::top(px(3.0)), ..default() }).with_children(|m| crate::panels::step_mark(m, step.done, if step.done { theme::ink_soft() } else if now { theme::accent() } else { theme::ink_faint() }));
            r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_children(|col| {
                col.spawn((text(fonts, step.what, 13.0, if now { Weight::Semibold } else { Weight::Regular }, if step.done { theme::ink_faint() } else { theme::ink() }), Pickable::IGNORE));
                if open {
                    col.spawn((text(fonts, step.how.clone(), 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
                }
            });
        });
    }
}

/// A press on the model, off every sheet, puts a menu away.
pub fn close_on_outside_click(buttons: Res<ButtonInput<MouseButton>>, mut doc: ResMut<Doc>) {
    // The legend is read beside the drawing as it is turned and picked: its own control puts it away (contract 495K).
    if matches!(doc.glass.menu, None | Some(Menu::Legend)) || !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    if crate::scene::OVER_PANEL.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    doc.glass.menu = None;
    doc.touch();
}

// ---------------------------------------------------------------- the view's cluster and its sheets

/// The sheets of the view's cluster open upward from it, at the window's right.
fn sheet_at_view(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, name: &str, title: &str, right_off: f32, width: f32, scrolls: bool, scrolled: f32, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    // The room it has: down to the view's cluster and up to the bars at the top (the price's cluster, at its real height); it scrolls only when what it holds is
    // longer than that (call 267, point 2).
    let top = MARGIN + crate::panels::price_cluster_h(doc, snap.verify.questions.len()) + 8.0;
    p.spawn((Node { position_type: PositionType::Absolute, top: px(top), bottom: px(MARGIN + CLUSTER_H + 8.0), right: px(MARGIN + right_off), width: px(width), flex_direction: FlexDirection::Column, justify_content: JustifyContent::FlexEnd, ..default() }, Pickable::IGNORE)).with_children(|room| {
    room.spawn((glass_card(Node { width: percent(100.0), max_height: percent(100.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(8.0)), ..default() }), named(name))).with_children(|card| {
        if !title.is_empty() {
            card.spawn(Node { padding: UiRect { left: px(14.0), right: px(14.0), bottom: px(6.0), top: px(2.0) }, flex_shrink: 0.0, ..default() }).with_child((text(fonts, title, 15.0, Weight::Semibold, theme::ink()), Pickable::IGNORE));
        }
        let mut area = card.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, min_height: px(0.0), padding: UiRect::axes(px(8.0), px(0.0)), overflow: if scrolls { Overflow::scroll_y() } else { Overflow::clip() }, ..default() });
        if scrolls {
            area.insert((ScrollPosition(Vec2::new(0.0, scrolled)), crate::panels::BrowserScroll));
        }
        area.with_children(|c| {
            if scrolls {
                c.spawn(crate::panels::thumb(2));
            }
            build(c);
        });
        if scrolls {
            crate::panels::more_below(card, fonts, 2);
        }
    });
    });
}

/// The layers' sheet: the presets as one row at the head; Building, Systems and On the model, each layer with its switch; and the plans under the
/// tracing as rows of their own with Set scale and Line up. It can be pinned open (Q37's working assumption: "every layer has a switch that
/// reads on or off at a glance" is the chip's words and this sheet, which stays while it is pinned).
fn layers_sheet(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, plans: &crate::plans::Plans, scrolled: f32, scrolls: bool) {
    sheet_at_view(p, fonts, doc, snap, "Layers sheet", "", 0.0, SHEET_W, scrolls, scrolled, |c| {
        c.spawn(Node { align_items: AlignItems::Center, padding: UiRect { left: px(6.0), right: px(6.0), bottom: px(4.0), top: px(2.0) }, flex_shrink: 0.0, ..default() }).with_children(|h| {
            h.spawn((text(fonts, "Layers", 15.0, Weight::Semibold, theme::ink()), Pickable::IGNORE));
            h.spawn(Node { flex_grow: 1.0, ..default() });
            let mut pin = theme::flat_button(h, fonts, if doc.glass.pinned { "Pinned" } else { "Pin" }, "", doc.glass.pinned);
            pin.insert(Named { name: "Pin".into(), scrolls: true });
            on_click(&mut pin, |doc| {
                doc.glass.pinned = !doc.glass.pinned;
                doc.touch();
            });
        });
        crate::panels::show_block(c, fonts, doc, snap);
        c.spawn(Node { margin: UiRect { top: px(12.0), bottom: px(2.0), ..default() }, padding: UiRect::horizontal(px(6.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, "Plans", 13.0, Weight::Semibold, theme::ink_soft()), Pickable::IGNORE));
        crate::panels::drawings_block(c, fonts, doc, snap, plans);
    });
}

/// What the view's own sheet holds: where the sun is, and whether the view leans over as it dives.
fn view_rows(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    // The cluster folded (call 278): what left its line stands first here, in the order it stood there.
    if crate::panels::view_folds(doc) {
        crate::panels::walk_row(c, fonts, doc);
        crate::panels::whole_row(c, fonts, doc);
        crate::panels::north_row(c, fonts, doc);
    }
    if crate::legend::in_the_list(doc) {
        crate::panels::row(c, false, LEGEND.into(), |doc| toggle(doc, Menu::Legend), |r| {
            r.spawn((text(fonts, LEGEND, 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
        });
    }
    crate::panels::row(c, doc.sun.open, "Sun".into(), |doc| {
        doc.sun.open = !doc.sun.open;
        doc.touch();
    }, |r| {
        r.spawn((text(fonts, "Sun", 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
    });
    crate::panels::sun_card(c, fonts, doc);
    crate::panels::row(c, false, "Tilt on zoom".into(), |doc| {
        doc.tilt_dive = !doc.tilt_dive;
        let said = if doc.tilt_dive { "Tilt on zoom is on: the view leans over as the wheel brings it down, and rights itself going out." } else { "Tilt on zoom is off: the wheel keeps the angle you left the view at." };
        doc.say(Tone::Done, said);
        doc.touch();
    }, |r| {
        r.spawn((text(fonts, "Tilt on zoom", 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
        r.spawn(Node { flex_grow: 1.0, ..default() });
        crate::panels::switch(r, doc.tilt_dive);
    });
}

/// What the Layers chip says: nothing off, or what is off by name (up to two) or by count.
/// What the level control reads, at every size (call 264, point 6): the level's name, "All levels", or "Levels" while there is none.
pub fn level_said(doc: &Doc, snap: &Snapshot) -> String {
    let level = doc.show.storey.as_ref().and_then(|p| snap.storeys.iter().find(|s| &s.path == p)).map(|s| s.name.clone()).or_else(|| if snap.storeys.len() == 1 { snap.storeys.first().map(|s| s.name.clone()) } else { None });
    match (level, snap.storeys.is_empty()) {
        (Some(name), _) => name,
        (None, true) => "Levels".to_string(),
        (None, false) => "All levels".to_string(),
    }
}

pub fn layers_said(doc: &Doc, snap: &Snapshot) -> String {
    // One wording at every size (call 264, point 6): "Layers", or how many are off.
    let off = crate::panels::layers_state(doc, snap).into_iter().filter(|(_, on, _)| !on).count();
    if off == 0 { "Layers".to_string() } else { format!("Layers: {off} off") }
}

/// A chip of the view's cluster that opens a sheet: a word, and an arrowhead that says it opens upward.
fn chip<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, name: &str, label: &str, open: bool) -> EntityCommands<'a> {
    let rest = if open { theme::accent_glass() } else { Color::NONE };
    let ink = if open { theme::accent() } else { theme::ink() };
    let mut e = p.spawn((theme::rounded(Node { align_items: AlignItems::Center, column_gap: px(7.0), padding: UiRect::axes(px(10.0), px(4.0)), min_height: px(28.0), flex_shrink: 0.0, ..default() }, theme::BUTTON_RADIUS), BackgroundColor(rest), theme::Washed, named(name)));
    e.with_children(|b| {
        b.spawn((text(fonts, label, 13.0, Weight::Medium, ink), TextLayout::no_wrap(), Pickable::IGNORE));
        caret(b, true, ink);
    });
    e
}

/// The Legend's control on the view's line, at one width, and what it takes of the line with the gap after it.
const LEGEND_W: f32 = 80.0;
pub const LEGEND_TAKES: f32 = LEGEND_W + 2.0;

/// How much more than the view cluster's real width the dock leaves it, in units: what its line's estimate of the tools' words can fall short by.
pub const DOCK_SLACK: f32 = 20.0;

/// The view's cluster's card, so that its real width can be measured.
#[derive(Component)]
pub struct ViewCluster {
    /// Built folded (call 278): its width is not the full width.
    pub folded: bool,
}

/// Measures the view's cluster as it stands and says so to the layout, which folds the dock against what is really left beside it (call 267, point 1).
pub fn measure_view_cluster(mut doc: ResMut<Doc>, cluster: Query<(&ComputedNode, &ViewCluster)>) {
    let Some((node, built)) = cluster.iter().next() else { return };
    // The node's size over its target's scale (which already holds the lettering's scale) is its width in the panels' own units.
    // What the dock must leave is the cluster's width and DOCK_SLACK more: the dock's line is worked from a letter's width estimated at 6.9, and the
    // widest sets of tools stood up to 15 units wider than that (quietw N7, 2026-12-06).
    // (A card just spawned has no size yet: that is not a width.)
    let width = node.size.x * node.inverse_scale_factor;
    let units = width + DOCK_SLACK;
    if width > 1.0 && (doc.glass.view_real - units).abs() > 0.5 {
        doc.glass.view_real = units;
        doc.touch();
    }
    // Standing in full, it is also the width the fold is worked from (call 278); folded, that width is left as it was. The Legend comes and
    // goes with what is drawn, so its width is not in this one: `view_folds` adds it while it stands.
    let units = units - if doc.glass.legend_on_line { LEGEND_TAKES } else { 0.0 };
    if width > 1.0 && !built.folded && (doc.glass.view_full - units).abs() > 0.5 {
        doc.glass.view_full = units;
        doc.touch();
    }
}

/// The view's cluster, at the window's right foot: the level, the layers, 3D and Plan and Walk, Whole job, the compass, and View. A new job shows the
/// level and 3D and Plan; the layers come with the first thing to show, Walk and the compass with the first wall (call 242, point 6).
pub fn view_cluster(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let open = open_menu(doc);
    // Folded (call 278): Walk, Whole job and the north arrow are rows of the View list.
    let folded = crate::panels::view_folds(doc);
    p.spawn((glass_card(Node { height: px(CLUSTER_H), padding: UiRect::horizontal(px(6.0)), align_items: AlignItems::Center, column_gap: px(2.0), flex_shrink: 0.0, ..default() }), ViewCluster { folded })).with_children(|bar| {
        // First on the line, so that nothing after it moves when it comes and goes: the line is held at its right.
        if doc.glass.legend_on_line && !folded {
            let mut e = chip(bar, fonts, Menu::Legend.opener(), LEGEND, open == Some(Menu::Legend));
            e.entry::<Node>().and_modify(|mut n| {
                n.width = px(LEGEND_W);
                n.justify_content = JustifyContent::Center;
            });
            on_click(&mut e, |doc| toggle(doc, Menu::Legend));
        }
        let said = level_said(doc, snap);
        on_click(&mut chip(bar, fonts, Menu::Levels.opener(), &said, open == Some(Menu::Levels)), |doc| toggle(doc, Menu::Levels));
        if doc.glass.came.layers {
            let said = layers_said(doc, snap);
            on_click(&mut chip(bar, fonts, Menu::Layers.opener(), &said, open == Some(Menu::Layers) || doc.glass.pinned), |doc| toggle(doc, Menu::Layers));
        }
        crate::panels::view_buttons(bar, fonts, doc, doc.glass.came.walk, doc.glass.came.more, folded);
        if doc.glass.came.walk && !folded {
            crate::panels::north_card(bar, fonts, doc);
        }
        // On a job with nothing drawn there is nothing to bring into view and no light to study: View comes with the first thing drawn.
        if doc.glass.came.more {
            on_click(&mut chip(bar, fonts, Menu::View.opener(), "View", open == Some(Menu::View)), |doc| toggle(doc, Menu::View));
        }
    });
}

// ---------------------------------------------------------------- the tools' flyouts

/// The flyout of a group of tools, opening upward over the dock: its tools, and for "Cabinets and items" the foot of it, "All items", which opens
/// the tool chest at the left. On a job with nothing drawn, one flyout holds every tool of both groups.
pub fn flyout(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, menu: Menu) {
    use crate::tools::{self, Tool};
    let in_hand = doc.draw.tool;
    let folded: &[Tool] = &crate::panels::BUILDING_SIX[crate::panels::dock_plan(doc).building..];
    let (zeroth, first, second): (&[Tool], &[Tool], &[Tool]) = match menu {
        Menu::Cabinets => (&[], &ITEMS, &[]),
        Menu::Systems => (&[], &SYSTEMS, &[]),
        _ => (folded, &ITEMS, &SYSTEMS),
    };
    // Open, the list is the nearest thing in its corner: over the job's cluster and the Next chip, and it takes the press (call 280); above every
    // cluster, below the key's tip (60).
    p.spawn((glass_card(Node { flex_direction: FlexDirection::Column, row_gap: px(6.0), padding: UiRect::axes(px(crate::screen::DOCK_PAD_X), px(crate::screen::DOCK_PAD_Y)), align_items: AlignItems::Center, max_width: percent(100.0), ..default() }), GlobalZIndex(30))).with_children(|f| {
        for row in [zeroth, first, second] {
            if row.is_empty() {
                continue;
            }
            f.spawn(Node { column_gap: px(crate::screen::TOOL_GAP), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| {
                for tool in row.iter().copied() {
                    on_click(&mut crate::panels::tool_button(r, fonts, tool.name(), tool.key(), in_hand == Some(tool), "More"), move |doc| tools::start(doc, tool));
                }
            });
        }
        if menu != Menu::Systems {
            let mut all = theme::flat_button(f, fonts, "All items", "", false);
            on_click(&mut all, |doc| {
                doc.glass.menu = Some(Menu::Items);
                doc.touch();
            });
        }
    });
}

/// The Activity log sheet's title, and what it reads with nothing in it (demos/vocab1w.md, line 6).
const ACTIVITY_LOG: &str = "Activity log";
const NO_ACTIVITY: &str = "No activity.";

/// The lines of the Activity log, newest first, in the words shown.
fn activity_lines(said: &[String]) -> Vec<String> {
    said.iter().rev().map(|s| crate::panels::pretty(s)).collect()
}

/// What the Activity log sheet reads, top down: its title, then its lines, or "No activity." with none.
#[cfg(test)]
fn activity_log_reads(said: &[String]) -> Vec<String> {
    let mut out = vec![ACTIVITY_LOG.to_string()];
    if said.is_empty() {
        out.push(NO_ACTIVITY.to_string());
    }
    out.extend(activity_lines(said));
    out
}

#[cfg(test)]
mod activity_log {
    use super::*;

    /// demos/vocab1w.md, line 6: a log with nothing in it reads "Activity log" and "No activity."; one with lines reads them newest first.
    #[test]
    fn an_empty_log_reads_no_activity() {
        assert_eq!(activity_log_reads(&[]), ["Activity log", "No activity."]);
        let said = ["Opened.".to_string(), "Text size: 2 of 4.".to_string()];
        assert_eq!(activity_log_reads(&said), ["Activity log", "Text size: 2 of 4.", "Opened."]);
    }
}

#[cfg(test)]
mod view_words {
    use super::*;

    /// Call 264, point 6: the view cluster's two words are the same at every size of window and of lettering for the same state of the job.
    #[test]
    fn the_level_and_layers_controls_read_the_same_at_every_size() {
        let mut doc = crate::build_doc("/nonexistent/view-words.json".to_string(), None).expect("a new job");
        let snap = Snapshot::default();
        let mut level = Vec::new();
        let mut layers = Vec::new();
        for width in [700.0_f32, 911.0, 1050.0, 1188.0, 1366.0, 1440.0, 1600.0, 2560.0] {
            doc.fit = crate::screen::Fit { width, folded: crate::screen::folded(width), opened: [false; 2], lettering: 0, window: None };
            level.push(level_said(&doc, &snap));
            layers.push(layers_said(&doc, &snap));
        }
        assert!(level.iter().all(|w| w == "Levels"), "no level yet: {level:?}");
        assert!(layers.iter().all(|w| w == "Layers"), "none off: {layers:?}");
    }
}

#[cfg(test)]
mod fold_tests {
    use super::*;
    use crate::panels::{dock_line, dock_plan, opener_word, view_folds, DockPlan};

    fn at(doc: &mut Doc, width: f32, step: u8) {
        doc.fit = crate::screen::Fit { width, folded: crate::screen::folded(width), opened: [false; 2], lettering: step, window: None };
    }

    /// Call 278: the view's cluster folds when the dock could not stand all six building tools by name beside it in full. By hand: a tool is 56 units
    /// (four to six letters at 6.9, 12 of sides and 1, is under 56), so the six are 6 x 56 + 5 x 6 = 366; "More tools" is 10 x 6.9 + 13 = 82, and 20 for
    /// its caret, 102; Move and Delete 56 + 56 + 6 = 118; two joints of 2 x 16 - 15 = 17; the sides 2 x 8 and 2: 366 + 102 + 118 + 34 + 18 = 638, and the
    /// dock keeps 6 more: a room of 644. The room is the window less 2 x 16 of margins, the cluster and 12. The full cluster measured 550 and is taken
    /// with its 20 of slack, 570: the six stand where the window is 644 + 32 + 570 + 12 = 1258 units or more. At 1366 dots the steps x1.00, x1.15,
    /// x1.30, x1.50 give 1366, 1187.83, 1050.77, 910.67 units: full, folded, folded, folded. At 1600: 1600, 1391.30, 1230.77, 1066.67: full, full,
    /// folded, folded (nothing changes at the first step at 1600).
    #[test]
    fn the_view_cluster_folds_where_the_dock_cannot_stand_six_beside_it_in_full() {
        assert_eq!(dock_line(6, false, true), 638.0);
        let mut doc = crate::build_doc("/nonexistent/fold.json".to_string(), None).expect("a new job");
        doc.glass.came.walk = true;
        doc.glass.came.more = true;
        doc.glass.view_full = 570.0;
        for (dots, wanted) in [(1366.0_f32, [false, true, true, true]), (1600.0, [false, false, true, true])] {
            for step in 0..4u8 {
                at(&mut doc, dots / crate::screen::lettering_scale(step), step);
                assert_eq!(view_folds(&doc), wanted[step as usize], "{dots} dots at step {step}");
            }
        }
        // The edge, by hand: 1258 units stands six beside the full cluster; a hundredth less does not.
        at(&mut doc, 1258.0, 0);
        assert!(!view_folds(&doc));
        at(&mut doc, 1257.99, 0);
        assert!(view_folds(&doc));
        // Before View has come (nothing drawn) there is no list to fold into: it never folds.
        doc.glass.came.more = false;
        at(&mut doc, 910.67, 3);
        assert!(!view_folds(&doc));
    }

    /// Call 278: whether it folds is worked from the full width alone, so it cannot flicker: the folded width (view_real, measured as it stands) changes
    /// nothing. Folded at 1366 at x1.15 (1187.83 units), a cluster of 375 with its 20 is 395, and the dock's room is 1187.83 - 32 - 395 - 12 = 748.83: the
    /// six stand (638 + 6 = 644), the two groups do not (they ask 782 + 6). Before it has been measured in full, the estimate stands for it: 540 under
    /// 1440 units, which folds at 910.67 (room 326.67) and not at 1366 (room 782).
    #[test]
    fn folding_does_not_change_whether_it_folds() {
        let mut doc = crate::build_doc("/nonexistent/fold-steady.json".to_string(), None).expect("a new job");
        doc.glass.came.walk = true;
        doc.glass.came.more = true;
        doc.glass.view_full = 570.0;
        at(&mut doc, 1366.0 / 1.15, 1);
        for real in [0.0_f32, 395.0, 570.0, 900.0] {
            doc.glass.view_real = real;
            assert!(view_folds(&doc), "folded whatever the cluster now measures ({real})");
        }
        doc.glass.view_real = 395.0;
        assert_eq!(dock_plan(&doc), DockPlan { building: 6, groups_stand: false, edit: true }, "folded, the six stand by name");
        at(&mut doc, 1366.0, 0);
        for real in [0.0_f32, 395.0, 570.0] {
            doc.glass.view_real = real;
            assert!(!view_folds(&doc), "in full whatever the cluster now measures ({real})");
        }
        doc.glass.view_full = 0.0;
        assert!(!view_folds(&doc), "not yet measured: the estimate, 540, leaves 782 at 1366");
        at(&mut doc, 910.67, 3);
        assert!(view_folds(&doc), "not yet measured: the estimate leaves 326.67 at 910.67");
    }

    /// Call 278: folded, Walk, Whole job and the north arrow are rows of the View list, reached through View (a way row each); in full, none is.
    #[test]
    fn folded_the_three_are_reached_through_view() {
        let mut doc = crate::build_doc("/nonexistent/fold-ways.json".to_string(), None).expect("a new job");
        let snap = Snapshot::default();
        doc.glass.came.walk = true;
        doc.glass.came.more = true;
        doc.glass.view_full = 570.0;
        let through = |doc: &Doc| -> Vec<String> { ways(doc, &snap).into_iter().filter(|(c, o)| o == "View" && matches!(c.as_str(), "Walk" | "Whole job" | "North arrow")).map(|(c, _)| c).collect() };
        at(&mut doc, 910.67, 3);
        assert_eq!(through(&doc), ["Walk", "Whole job", "North arrow"]);
        // On foot there is no north arrow, on the cluster or in the list; Walk stays.
        doc.walk = true;
        assert_eq!(through(&doc), ["Walk", "Whole job"]);
        doc.walk = false;
        // The list open: its rows are in view, no way.
        doc.glass.menu = Some(Menu::View);
        assert!(through(&doc).is_empty());
        doc.glass.menu = None;
        at(&mut doc, 1366.0, 0);
        assert!(through(&doc).is_empty(), "in full: on the cluster's line");
        assert!(!names_in(Menu::View, &doc, &snap).iter().any(|n| n == "Walk"));
    }

    /// Call 278: where the dock holds no building tool by name its opener reads "Tools" (it holds them all); else "More tools". The map's name is
    /// "More tools" either way (`build_bar`).
    #[test]
    fn the_openers_word_is_tools_where_no_building_tool_stands() {
        assert_eq!(opener_word(DockPlan { building: 0, groups_stand: false, edit: true }), "Tools");
        assert_eq!(opener_word(DockPlan { building: 0, groups_stand: false, edit: false }), "Tools");
        for building in 1..=6 {
            assert_eq!(opener_word(DockPlan { building, groups_stand: false, edit: true }), "More tools");
        }
    }
}

/// Contract 452E: while a plan has no scale the line says so and stands, whatever was put away.
#[cfg(test)]
mod w452e_tests {
    use super::*;
    use buildos_world::{editing as ed, plans};

    #[test]
    fn a_plan_with_no_scale_keeps_the_line_that_says_to_set_it() {
        let how = ed::Entered { status: Status::Known, source: "made-up plan" };
        let mut doc = crate::build_doc("/nonexistent/w452e-scale.json".to_string(), None).expect("a new job");
        let ground = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).expect("a level");
        let upper = ed::storey(&mut doc.job, "Upper", "9 ft", "9 ft", how).expect("a level");
        let read = plans::Read { file: "plan.pdf", page: 1, bytes: 1, checksum: "0123456789abcdef", size: [792.0, 612.0] };
        let sheet = plans::add(&mut doc.job, &ground, "plan", read, how).expect("a drawing");
        doc.show.storey = Some(ground);
        doc.glass.guide_away = true;
        let line = |doc: &mut Doc| {
            let mut snap = Snapshot { drawings: crate::plans::laid(&mut doc.job), ..default() };
            snap.storeys = buildos_world::building::storey_totals(&mut doc.job);
            doc.glass.unscaled = unscaled(doc, &snap);
            next_step_text(doc, &snap)
        };
        // One step of nine is done: a level is in.
        assert_eq!(line(&mut doc), Some("Next: Set the drawing's scale \u{b7} 1 of 9".to_string()));
        let ground = doc.show.storey.replace(upper);
        assert_eq!(line(&mut doc), None, "the plan is under the other level");
        doc.show.storey = ground;
        plans::calibrate(&mut doc.job, &sheet, [100.0, 100.0], [640.0, 100.0], "30 ft", how).expect("its scale");
        assert_eq!(line(&mut doc), None, "scaled: put away as it was");
        doc.glass.guide_away = false;
        assert_eq!(line(&mut doc), Some("Next: Draw the walls \u{b7} 2 of 9".to_string()));
    }
}
