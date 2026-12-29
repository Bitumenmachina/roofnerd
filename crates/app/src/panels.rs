//! The main window's panels, set round the model the way a building game sets them
//! (DECISIONS.md, call 55): along the top the job, Save, Undo and Redo, the view and the
//! price; down the left what to do next, the levels, the drawings, what is on show and
//! the systems; along the bottom the build bar, with the fields of the tool in hand over
//! it; down the right what is selected, as fields and buttons; and what is written on
//! the model itself.
//!
//! Everything here is drawn from the snapshot. A panel shows what the world holds and how
//! sure it is; it works nothing out.

use buildos_world::name::NAME;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::ui::{ComputedUiTargetCamera, UiGlobalTransform};
use bevy::window::PrimaryWindow;

use crate::model::{to_view, Doc, Entry, Snapshot, Tone};
use crate::scene::{facing, left_of, Left, MainCamera, LEFT_W, RIGHT_W, STATUS_H, TOP_H};
use crate::sheet::SheetScroll;
use crate::theme::{self, button, heading, keycap, named, swatch, text, Fonts, Named, Weight};
use buildos_world::building::{Shape, SystemTakeoff};
use buildos_world::value::Status;
use buildos_world::{units, view, Discipline, Kind};

#[derive(Component)]
pub struct MainUi;
#[derive(Component)]
pub struct PointerText;
/// The chip that says where the pointer is: it stands only while it has a place to say (call 264, point 8).
#[derive(Component)]
pub struct PointerChip;
#[derive(Component)]
pub struct InspectorScroll;

/// Something written over the model, kept at a point of it as the view moves.
#[derive(Component)]
pub struct Label {
    pub at: Vec3,
    /// The way the surface it names faces; the label hides when that is away from the eye.
    pub facing: Option<Vec3>,
    /// Which label gives way when two would overlap: the higher number does.
    pub rank: u8,
}

/// What is written over the model hangs from this, so that a name can be added to it (`pointed`).
#[derive(Component)]
pub struct OverModel;

/// On a label, the one line of it that gives way before the label does: where the whole label has no place to stand, it is tried
/// again without this line (a room keeps its name before its size: call 515).
#[derive(Component)]
pub struct GivesWay(pub Entity);
/// The line a label gives up (`GivesWay`).
#[derive(Component)]
pub struct SpareLine;

/// A thing's own size in feet, on the label that names it: the name is written over the thing only while the thing is big enough
/// on the screen to be what is looked at, and not so big that the window is inside it (call 218, point 2).
#[derive(Component)]
pub struct Detail {
    pub feet: f32,
    /// The name of what is selected is kept in the clear part of the window while the thing is big on the screen.
    pub keep_in_view: bool,
    /// Written because the Sizes layer is on; off, only the selected thing and the one filling the middle are named.
    pub layer: bool,
    /// Half the thing's height, from its top to its middle.
    pub drop: f32,
    /// A size tag (written while the Sizes layer is on) and not a name: it is written from a smaller size on the screen (call 232).
    pub tag: bool,
    /// The thing's section in feet (a run's diameter or wider side): of two tags that would lie over one another the larger thing's is kept.
    pub section: f32,
    /// Other places on its own run, in view coordinates, nearest to where it stands first: where it is moved to when its own place is taken (call 232, point 5a).
    pub alts: Vec<Vec3>,
}

/// The north arrow's needle (turns with the view) and its disc (leans with the tilt) (call 218, point 7).
#[derive(Component)]
pub struct NorthRotor;
#[derive(Component)]
pub struct NorthDisc;

/// A label that is to stay inside a box on the plan (call 169): lettered smaller where
/// its words are wider than the box, and never wider than it. The box's four corners.
#[derive(Component)]
pub struct Fit {
    pub corners: [Vec3; 4],
}

/// A room's size between its walls as a drawing writes it (call 518): `11' 4" × 15' 0"`, each side to the sixteenth, as the dimensions
/// beside it are. In a sentence it is `ClearSize::said`.
fn size_drawn(size: &buildos_world::building::ClearSize) -> String {
    format!("{} × {}", units::feet_as_ft_in(size.width, 16), units::feet_as_ft_in(size.depth, 16))
}

/// What an appliance is called on a plan, as a drawing marks it: DW, REF, RNG, WASH, DRY.
/// Any other name is its own.
pub fn plan_mark(name: &str) -> String {
    let lower = name.to_lowercase();
    let first = lower.split([',', ' ']).next().unwrap_or("");
    match first {
        "dishwasher" => "DW".to_string(),
        "refrigerator" | "fridge" => "REF".to_string(),
        "range" => "RNG".to_string(),
        "washer" => "WASH".to_string(),
        "dryer" => "DRY".to_string(),
        _ => name.to_string(),
    }
}

/// The cameras that draw panels: one over the 3D view, one in the sheet window.
#[derive(Resource)]
pub struct Cameras {
    pub ui: Entity,
    pub sheet: Entity,
}

/// How far each scrolling panel has been scrolled, kept across redraws.
#[derive(Resource, Default)]
pub struct Scrolls {
    pub inspector: f32,
    pub sheet: f32,
    pub browser: f32,
}

/// The left panel: it scrolls when it holds more than fits.
#[derive(Component)]
pub struct BrowserScroll;


/// The wordmark: a plumb line, and the name.
pub fn wordmark(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(9.0), flex_shrink: 0.0, ..default() }).with_children(|m| {
        m.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|bob| {
            bob.spawn((Node { width: px(2.0), height: px(13.0), ..default() }, BackgroundColor(theme::accent())));
            bob.spawn((Node { width: px(8.0), height: px(8.0), border_radius: BorderRadius::all(px(4.0)), ..default() }, BackgroundColor(theme::accent())));
        });
        m.spawn((text(fonts, NAME, 15.0, Weight::Semibold, theme::ink()), TextLayout::no_wrap()));
    });
}

pub fn tally_chips(p: &mut ChildSpawnerCommands, fonts: &Fonts, tally: (usize, usize, usize)) {
    theme::chip(p, fonts, &format!("{} {} known", view::figure(tally.0 as f64, 0), if tally.0 == 1 { "value" } else { "values" }), theme::ink_soft(), theme::panel_alt());
    if tally.1 > 0 {
        theme::chip(p, fonts, &format!("{} assumed", view::figure(tally.1 as f64, 0)), theme::amber(), theme::amber_wash());
    }
    if tally.2 > 0 {
        theme::chip(p, fonts, &format!("{} unknown", view::figure(tally.2 as f64, 0)), theme::red(), theme::red_wash());
    }
}

/// A figure with its unit, or what stands in for one that is not there.
pub fn amount(value: Option<f64>, decimals: usize, unit: &str) -> String {
    match value {
        // Dollars are written with their sign first: $4,732.40, and $4.20/SF (J19-16).
        Some(x) if unit == "$" => format!("${}", view::figure_shown(x, 2)),
        Some(x) if unit.starts_with("$/") => format!("${}{}", view::figure_shown(x, decimals), &unit[1..]),
        Some(x) => format!("{} {unit}", view::figure_shown(x, decimals)).trim().to_string(),
        None => "unknown".into(),
    }
}

/// A total as it is said: the figure, or that there is nothing to total, or what is missing.
/// A total on the Job panel: the same figure, without zeros it does not need (210 LF,
/// not 210.00 LF; 1,793.02 SF as it is). Nothing is rounded: a figure with cents of a
/// foot keeps them. (The takeoff tables keep two places, so a column lines up.)
pub fn total_plain(sum: &view::Sum) -> String {
    let said = total(sum);
    match said.split_once(".00 ") {
        Some((whole, unit)) if !unit.contains(' ') => format!("{whole} {unit}"),
        _ => said,
    }
}

pub fn total(sum: &view::Sum) -> String {
    match (sum.value, sum.members) {
        (_, 0) => "none".into(),
        // A count is a whole number; a length or an area is said to two places.
        (Some(x), _) => amount(Some(x), if sum.unit == "EA" { 0 } else { 2 }, sum.unit),
        (None, n) => format!("no total, {} of {n} missing", sum.missing.len()),
    }
}

pub fn pretty(label: &str) -> String {
    // A file's name is written as the file is named: no capital put on it, and its own marks kept (contract 473M point 5).
    if label.split_once(" written to ").and_then(|(name, _)| name.rsplit_once('.')).is_some_and(|(_, ending)| (2..=6).contains(&ending.len()) && ending.chars().all(|c| c.is_ascii_alphanumeric())) {
        return label.to_string();
    }
    // What a thing's assembly is is kept in the job under its older name.
    // What a thing's lines come to is said as an estimator says it (call 119): the
    // job keeps these under "comes to, ...".
    let s = match label {
        "condition" => "assembly".to_string(),
        "comes to, allowance" => "allowance comes to".to_string(),
        "comes to, detail" => "detail comes to".to_string(),
        "comes to, detail rate" => "detail, all in".to_string(),
        "comes to, under allowance" => "lines under the allowance".to_string(),
        "comes to, difference" => "detail over allowance".to_string(),
        "comes to, difference percent" => "detail over allowance, %".to_string(),
        _ => label.replace('_', " "),
    };
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// A row's value as the panels show it: a dimension in feet and inches, any other figure
/// to two places, a pitch as 6:12.
pub fn shown(row: &view::Row) -> String {
    match row.number {
        // A dimension is written as a tape reads it; a quantity keeps its decimals
        // (call 119).
        Some(x) if row.unit == "ft" => buildos_world::units::feet_as_ft_in(x, 16),
        Some(x) => amount(Some(x), if row.unit == "EA" { 0 } else { 2 }, &row.unit),
        None if row.label == "edge" => edge_said(&row.text).to_string(),
        None => places(&theme::trade(&row.text)),
    }
}

/// A place in a row's words, written the way the read-out under the pointer writes one:
/// "(0, 28) to (0, 0) ft" is "E 0' 0", N 28' 0" to E 0' 0", N 0' 0""; a third figure is the
/// height, H. (J19-16, J19-27: a bracketed pair of decimal feet is not how a builder
/// says where something is, and the window wrote one place two ways.) Words with no
/// such pair in them come back as they were.
/// One figure of a place, in feet: east (0), north (1) or height (2). West and south
/// of the plan's corner are said as that, not as a minus sign before feet and inches
/// (call 122: "E -2' 1"" is W 2' 1").
pub fn compass(feet: f64, way: usize) -> String {
    let said = units::feet_as_ft_in(feet.abs(), 16);
    let back = feet < 0.0 && said != units::feet_as_ft_in(0.0, 16);
    match (way, back) {
        (0, false) => format!("E {said}"),
        (0, true) => format!("W {said}"),
        (1, false) => format!("N {said}"),
        (1, true) => format!("S {said}"),
        _ => format!("H {}", units::feet_as_ft_in(feet, 16)),
    }
}

/// What follows " in" where that is the unit of the figures before it (the end, or a
/// mark), and not the word "in" ("in the wall").
fn inches_after(after: &str) -> Option<&str> {
    after.strip_prefix(" in").filter(|more| more.is_empty() || more.starts_with([',', ';', '.', ':', ')']))
}

pub fn places(words: &str) -> String {
    let mut out = String::new();
    let mut rest = words;
    let mut any = false;
    while let Some(open) = rest.find('(') {
        let Some(close) = rest[open..].find(')').map(|c| open + c) else { break };
        let figures: Vec<Option<f64>> = rest[open + 1..close].split(", ").map(|f| f.parse().ok()).collect();
        out.push_str(&rest[..open]);
        if (2..=3).contains(&figures.len()) && figures.iter().all(Option::is_some) {
            // Figures followed by "in" are inches (a connection's place on a fitting).
            let per = if inches_after(&rest[close + 1..]).is_some() { 12.0 } else { 1.0 };
            let said: Vec<String> = figures.iter().flatten().zip(0..).map(|(f, way)| compass(*f / per, way)).collect();
            out.push_str(&said.join(", "));
            any = true;
        } else {
            out.push_str(&rest[open..=close]);
        }
        rest = &rest[close + 1..];
    }
    // The unit that followed the figures is in the figures now.
    out.push_str(if any { rest.strip_prefix(" ft").or_else(|| inches_after(rest)).unwrap_or(rest) } else { rest });
    out
}

#[cfg(test)]
mod sun_hour_words {
    use super::step_hour;

    #[test]
    fn the_hour_steps_between_six_and_six_and_says_so_past_either() {
        assert_eq!(step_hour(10, true), Ok(11));
        assert_eq!(step_hour(10, false), Ok(9));
        assert_eq!(step_hour(17, true), Ok(18));
        assert_eq!(step_hour(7, false), Ok(6));
        assert_eq!(step_hour(18, true), Err("The sun card goes no later than 6:00 pm."));
        assert_eq!(step_hour(6, false), Err("The sun card goes no earlier than 6:00 am."));
    }
}

#[cfg(test)]
mod place_words {
    use super::places;

    #[test]
    fn a_pair_of_feet_is_said_as_east_and_north() {
        assert_eq!(places("(0, 28) to (0, 0) ft"), "E 0' 0\", N 28' 0\" to E 0' 0\", N 0' 0\"");
        assert_eq!(places("(-13.3475, 8.3125) ft"), "W 13' 4 3/16\", N 8' 3 3/4\"");
        assert_eq!(places("(1, 2, 8.5) ft"), "E 1' 0\", N 2' 0\", H 8' 6\"");
    }

    #[test]
    fn west_and_south_of_the_corner_are_said_so_and_inches_are_inches() {
        assert_eq!(places("(-2.5, -0.5) ft"), "W 2' 6\", S 0' 6\"");
        assert_eq!(places("(0, 0, 3) in"), "E 0' 0\", N 0' 0\", H 0' 3\"");
        assert_eq!(places("(4, 2, -4) ft"), "E 4' 0\", N 2' 0\", H -4' 0\"");
        assert_eq!(places("(1, 2) in the wall"), "E 1' 0\", N 2' 0\" in the wall");
    }

    #[test]
    fn other_words_are_left_alone() {
        for said in ["unknown", "24 ft", "brick (modular)", "(Assumed) 3 ft", "a (b, c) d"] {
            assert_eq!(places(said), said);
        }
    }
}

/// How many letters a message's one line holds: it fits the card and the strip at every step of lettering, in the narrowest window (contract
/// 473M point 3: the card is 640 units at most, and the window is never under 682).
pub const SAID_HOLDS: usize = 78;

/// A message as it is shown: its one line, and what goes under More (contract 473M point 3). The line is as many whole sentences of the
/// message's first line as it holds; a first sentence longer than that (a long name in it) is kept whole and goes on to a second line, and is
/// never cut.
pub fn said_split(message: &str) -> (String, Vec<String>) {
    let mut lines = message.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| pretty(&theme::spoken(l)));
    let Some(first) = lines.next() else { return (String::new(), Vec::new()) };
    let mut head = String::new();
    let mut rest = Vec::new();
    for sentence in sentences(&first) {
        let fits = head.is_empty() || head.chars().count() + 1 + sentence.chars().count() <= SAID_HOLDS;
        if fits && rest.is_empty() {
            head = if head.is_empty() { sentence.to_string() } else { format!("{head} {sentence}") };
        } else {
            rest.push(sentence.to_string());
        }
    }
    let under = if rest.is_empty() { Vec::new() } else { vec![rest.join(" ")] };
    (head, under.into_iter().chain(lines).collect())
}

/// The sentences of a line: each ends at a period, a question or an exclamation mark with a space and a capital or an opening quote after it.
/// (Not after a single letter, "W. 12 in", nor before a figure, "1/2 in. 3 of them".)
fn sentences(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    let marks: Vec<(usize, char)> = line.char_indices().collect();
    for w in marks.windows(3).enumerate() {
        let (i, [(at, end), (space, gap), (next, c)]) = w else { continue };
        let lone = i == 0 || (marks[i - 1].1.is_uppercase() && (i == 1 || marks[i - 2].1 == ' '));
        if matches!(end, '.' | '?' | '!') && *gap == ' ' && (c.is_uppercase() || matches!(c, '"' | '\u{201c}')) && !lone {
            out.push(line[from..*space].trim());
            from = *next;
            let _ = at;
        }
    }
    out.push(line[from..].trim());
    out.retain(|s| !s.is_empty());
    out
}

/// A message cut to what a one-line bar can hold. The whole of it is in the card over
/// the model whenever it is more than a plain "done".
pub fn one_line(message: &str, most: usize) -> String {
    let first = message.lines().next().unwrap_or("");
    if first.chars().count() <= most {
        return first.to_string();
    }
    // Ended at the last whole word, never inside one (call 178).
    let cut: String = first.chars().take(most.saturating_sub(1)).collect();
    let whole = match cut.rfind(' ') {
        Some(at) if at * 2 > cut.len() => cut[..at].to_string(),
        _ => cut,
    };
    format!("{}…", whole.trim_end_matches(|c: char| c.is_whitespace() || c == ',' || c == ';' || c == ':'))
}

/// A message in at most `most` lines of `per_line` letters, broken between words and never ended in dots (call 264, point 9; call 290, point 5:
/// four on the strip). A message that needs more gives its first `most - 1` lines and, as the last, where the rest is: the whole message stays
/// in "What was said".
pub const SAID_REST: &str = "More in Activity log.";
pub fn said_in_lines(message: &str, per_line: usize, most: usize) -> Vec<String> {
    let first = message.lines().next().unwrap_or("").trim();
    let mut lines: Vec<String> = Vec::new();
    let mut now = String::new();
    for word in first.split_whitespace() {
        let grown = if now.is_empty() { word.chars().count() } else { now.chars().count() + 1 + word.chars().count() };
        if grown > per_line && !now.is_empty() {
            lines.push(std::mem::take(&mut now));
        }
        if !now.is_empty() {
            now.push(' ');
        }
        now.push_str(word);
    }
    if !now.is_empty() {
        lines.push(now);
    }
    if most > 0 && lines.len() > most {
        lines.truncate(most - 1);
        lines.push(SAID_REST.to_string());
    }
    lines
}

/// A sheet of the job's menu is open (the menu, Bring in, Write out, the first job, What was said, Keys, the tool chest): they share one place and
/// one room over the tools.
pub fn job_sheet_open(doc: &Doc) -> bool {
    use crate::clusters::Menu;
    matches!(crate::clusters::open_menu(doc), Some(Menu::Job | Menu::Bring | Menu::Write | Menu::Steps | Menu::Messages | Menu::Keys | Menu::Items))
}

/// What was said stands aside while such a sheet is open (call 264, point 4): not drawn, whole in "What was said", and back when the sheet shuts if
/// its time has not run out. The tool chest is the exception (call 472, point 3): Delete item, Rename item, New item and the bench's figures are
/// worked with it open, so what they say is said there, past the sheet (`said_inset`).
pub fn said_aside(doc: &Doc) -> bool {
    job_sheet_open(doc) && crate::clusters::open_menu(doc) != Some(crate::clusters::Menu::Items)
}

/// How far the card of what was said, and its strip, stand in from the foot's left: past the tool chest while it is open, so neither lies on it.
pub fn said_inset(doc: &Doc) -> f32 {
    if crate::clusters::open_menu(doc) == Some(crate::clusters::Menu::Items) { crate::clusters::ITEMS_W + 8.0 } else { 0.0 }
}

/// What the bar along the foot says: nothing while a card says it in full, and nothing once
/// the card has been put away (call 178). A short plain "done" is the bar's alone.
pub fn bar_message(doc: &Doc) -> String {
    // While the card says it, the bar does not say it again; once the card has gone the bar keeps the last message in one line, so that it
    // can be read again (call 240, point 7).
    // An item's price is typed on the sheet itself: why it was refused is said there too, beside the field still open, as well as on the
    // card in the other window (call 464, C).
    let refused_here = doc.tone == Tone::Refused && matches!(doc.entry, Some((Entry::ItemCost, _)));
    if doc.hint_only || (message_card_up(doc) && !refused_here) {
        return String::new();
    }
    // The message's one line, whole: a long name in it goes on to a second line of the bar and is never cut (contract 473M point 3).
    // What is under it is opened beside it, by More (contract 490S point 4).
    said_split(&doc.message).0
}

pub fn tone_ink(tone: Tone) -> (Color, Color) {
    match tone {
        Tone::Done => (theme::ink_soft(), theme::ink_soft()),
        Tone::Warned => (theme::amber(), theme::amber()),
        Tone::Ask => (theme::accent(), theme::accent()),
        Tone::Refused => (theme::red(), theme::red()),
    }
}

/// The middle of a plan outline, for hanging a label on.
fn centroid(points: &[[f64; 2]]) -> [f64; 2] {
    let n = points.len();
    let (mut a, mut cx, mut cy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (p, q) = (points[i], points[(i + 1) % n]);
        let w = p[0] * q[1] - q[0] * p[1];
        a += w;
        cx += (p[0] + q[0]) * w;
        cy += (p[1] + q[1]) * w;
    }
    if a.abs() < 1e-9 {
        let k = n.max(1) as f64;
        return [points.iter().map(|p| p[0]).sum::<f64>() / k, points.iter().map(|p| p[1]).sum::<f64>() / k];
    }
    [cx / (3.0 * a), cy / (3.0 * a)]
}

/// The glass of a floating panel on a node laid out wherever it is put: round corners,
/// a light edge, a shadow, frosted where the scene behind can be had as a picture.
pub(crate) fn glass_card(mut node: Node) -> impl Bundle {
    node.border = UiRect::all(px(1.0));
    node.border_radius = BorderRadius::all(px(theme::PANEL_RADIUS));
    // Frosted where the scene behind can be had as a picture; else tinted.
    // (With no glass made, the material is one that is not there and draws nothing.)
    let (frosted, tinted) = match crate::glass::panel() {
        Some(glass) => (MaterialNode(glass), BackgroundColor(Color::NONE)),
        None => (MaterialNode(Handle::default()), BackgroundColor(theme::frost())),
    };
    // Over the white paper of a plan the white edge and the soft shadow all but vanish (the glass read as grey sheets, finding 11): the edge is a dark
    // hairline there and the near shadow is deeper, so that a panel reads nearer than the drawing.
    let paper = ON_PAPER.load(std::sync::atomic::Ordering::Relaxed);
    let (edge, shadow) = if paper { (Color::srgba(0.07, 0.09, 0.12, 0.24), theme::panel_shadow_on_paper()) } else { (theme::frost_edge(), theme::panel_shadow()) };
    (node, tinted, frosted, BorderColor::all(edge), shadow, theme::Floating)
}

/// Whether the model is drawn as a plan, on paper, as the panels are made.
static ON_PAPER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// What a click with the left button on this does.
pub(crate) fn on_click(e: &mut EntityCommands, act: impl Fn(&mut Doc) + Send + Sync + 'static) {
    e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
        if press.button == PointerButton::Primary {
            act(&mut doc);
        }
    });
}

/// Draw the panels again whenever the snapshot has changed.
#[allow(clippy::too_many_arguments)]
pub fn rebuild(mut commands: Commands, doc: Res<Doc>, snap: Res<Snapshot>, plans: Res<crate::plans::Plans>, fonts: Res<Fonts>, cameras: Res<Cameras>, scrolls: Res<Scrolls>, old: Query<Entity, With<MainUi>>, mut drawn: Local<u64>) {
    if *drawn == snap.revision {
        return;
    }
    *drawn = snap.revision;
    ON_PAPER.store(doc.plan && !doc.walk && doc.bench.is_none(), std::sync::atomic::Ordering::Relaxed);
    for e in &old {
        commands.entity(e).despawn();
    }
    let fonts = &*fonts;
    commands.spawn((Node { width: percent(100.0), height: percent(100.0), ..default() }, UiTargetCamera(cameras.ui), Pickable::IGNORE, MainUi)).with_children(|root| {
        overlay(root, fonts, &doc, &snap);
        // Tab puts every floating thing away: the model has the window (contract 240B1). What is written on the model stays.
        if doc.glass.hidden {
            return;
        }
        recovered_card(root, fonts, &doc);
        let on = panels_on(&doc);
        if on[1] {
            right(root, fonts, &doc, &snap, &plans, scrolls.inspector);
        }
        bottom_stack(root, fonts, &doc, &snap, on[2]);
        crate::clusters::job_cluster(root, fonts, &doc, &snap);
        crate::clusters::price_cluster(root, fonts, &doc, &snap);
        crate::clusters::next_step(root, fonts, &doc, &snap);
        crate::clusters::menus(root, fonts, &doc, &snap, &plans, scrolls.browser);
    });
}

/// Work from before the program stopped, found beside this job and newer than it: said in one sentence with when it was kept, and
/// two answers. Nothing is taken without the click (call 222, point 6).
pub(crate) fn recovered_card(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    let Some(found) = doc.recovered.as_ref() else { return };
    let l = layout(doc);
    // Under the view buttons, between the panels, where the other cards of the model are put.
    p.spawn((Node { position_type: PositionType::Absolute, top: px(TOP_H + 2.0 * theme::GAP + 54.0), left: px(l.left_in + 3.0 * theme::GAP), right: px(l.right_in + 3.0 * theme::GAP), justify_content: JustifyContent::Center, ..default() }, Pickable::IGNORE)).with_children(|row| {
        row.spawn((glass_card(Node { flex_direction: FlexDirection::Column, row_gap: px(8.0), padding: UiRect::all(px(14.0)), max_width: px(520.0), ..default() }), named("Recovered work card"))).with_children(|c| {
            c.spawn(text(fonts, crate::screen::recovered_said(found), 13.0, Weight::Medium, theme::ink()));
            c.spawn(Node { column_gap: px(8.0), ..default() }).with_children(|b| {
                // Each answer by its word, and beside it what it does to the job on screen (contract 490S point 17).
                for (i, (word, does)) in crate::screen::ANSWERS.into_iter().enumerate() {
                    let mut e = button(b, fonts, word, "", i == 0);
                    e.with_child((text(fonts, does, 11.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                    on_click(&mut e, if i == 0 { crate::screen::take } else { crate::screen::leave });
                }
            });
        });
    });
}

/// Which of the three panels are on screen: the job's lists (gone: they are menus and sheets now), what is selected, the tools. The panel for a
/// thing is there when a thing is selected (or the bench is open on one, or something is being typed in it), and goes when nothing is. On the
/// bench (call 195) no tool is offered: the tools are put away and come back with the house.
pub(crate) fn panels_on(doc: &Doc) -> [bool; 3] {
    let typing = doc.entry.as_ref().map(|(field, _)| *field);
    // What is typed in a sheet, or in the tool's strip, is not typed in the panel for a thing.
    let elsewhere = matches!(typing, Some(Entry::Storey | Entry::NewItem | Entry::BringIn(_) | Entry::Drawing | Entry::Settings(_) | Entry::Length | Entry::Distance | Entry::Room | Entry::Cabinets | Entry::LayoutName | Entry::Builder));
    let in_right = typing.is_some() && !elsewhere;
    let a_thing = doc.selected.is_some() || doc.bench.is_some();
    [false, a_thing || in_right, doc.bench.is_none()]
}

/// How tall the price's cluster stands: one line (CLUSTER_H), or, below 1100 units wide with a question to verify, two lines (3 + 28 + 28 + 3 = 62). What
/// stands under it (a thing's panel) begins 8 under its real bottom (call 267, point 1).
pub fn price_cluster_h(doc: &Doc, questions: usize) -> f32 {
    if doc.glass.came.price && bar_width(doc) < 1100.0 && questions > 0 { 62.0 } else { crate::clusters::CLUSTER_H }
}

/// How wide the view's cluster is, in the panels' own units: what the tools leave it at their right.
pub fn view_width(doc: &Doc) -> f32 {
    // As the last layout measured it; before that, a figure for the width of the window.
    if doc.glass.view_real > 0.0 { doc.glass.view_real } else { view_estimate(doc) }
}

/// How wide the view's cluster is taken to be before it has been measured, in units: a figure for the width of the window.
pub fn view_estimate(doc: &Doc) -> f32 {
    if bar_width(doc) < 1440.0 { 540.0 } else { 690.0 }
}

/// The room the dock has beside a view's cluster this wide (units, with its slack): the window less the two margins, the cluster and the 12 kept
/// between them.
pub fn room_beside(doc: &Doc, cluster: f32) -> f32 {
    bar_width(doc) - 2.0 * crate::clusters::MARGIN - cluster - 12.0
}

/// Whether the view's cluster folds (call 278): Walk, Whole job and the north arrow leave its line for the View list when the dock could not stand
/// all six building tools by name beside the cluster as it is in full. Worked from the full width only (measured when the cluster last stood in
/// full, estimated before that), never from the folded width, so that folding cannot change the answer and the cluster cannot flicker. Only once
/// View has come (the first thing drawn): the three have nowhere else to stand before.
pub fn view_folds(doc: &Doc) -> bool {
    if !doc.glass.came.more {
        return false;
    }
    let legend = if doc.glass.legend_on_line { crate::clusters::LEGEND_TAKES } else { 0.0 };
    let full = legend + if doc.glass.view_full > 0.0 { doc.glass.view_full } else { view_estimate(doc) };
    dock_plan_for(room_beside(doc, full), true).building < BUILDING_SIX.len()
}

/// What the dock's opener of the folded tools reads (call 278): "Tools" where no building tool stands by name (it holds them all), else
/// "More tools". Its name on the map is "More tools" either way.
pub fn opener_word(plan: DockPlan) -> &'static str {
    if plan.building == 0 { "Tools" } else { "More tools" }
}

/// What stands on the dock's one line (call 264, point 1): how many of the six building tools stand by name (the rest are in "More tools"), whether
/// "Cabinets and items" and "Systems" stand by name (else they are in "More tools"), and whether Move and Delete stand (they do once the job has
/// something in it). The dock never takes a second line: what does not fit is folded into "More tools".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockPlan {
    pub building: usize,
    pub groups_stand: bool,
    pub edit: bool,
}

/// The six tools of a first takeoff, in the order the dock lays them.
pub const BUILDING_SIX: [crate::tools::Tool; 6] = [crate::tools::Tool::Wall, crate::tools::Tool::Door, crate::tools::Tool::Window, crate::tools::Tool::Floor, crate::tools::Tool::Room, crate::tools::Tool::Roof];

/// What a tool that opens a list is wide: its word, and room for its caret at the word's right (the box stays symmetrical about the word).
pub fn opening_width(label: &str) -> f32 {
    crate::screen::tool_width(label) + 20.0
}

/// How wide the dock's line is with this on it, in the panels' own units.
pub fn dock_line(building: usize, groups_stand: bool, edit: bool) -> f32 {
    use crate::screen::{tool_width as w, TOOL_GAP};
    let mut parts: Vec<f32> = Vec::new();
    if building > 0 {
        parts.push(BUILDING_SIX[..building].iter().map(|t| w(t.name())).sum::<f32>() + (building as f32 - 1.0) * TOOL_GAP);
    }
    parts.push(if groups_stand { opening_width("Cabinets and items") + opening_width("Systems") + TOOL_GAP } else { opening_width("More tools") });
    if edit {
        parts.push(w("Move") + w("Delete") + TOOL_GAP);
    }
    // Between two groups: the gap, the hairline and the gap again.
    parts.iter().sum::<f32>() + (parts.len() as f32 - 1.0) * (2.0 * crate::screen::GROUP_GAP - 15.0) + 2.0 * crate::screen::DOCK_PAD_X + 2.0
}

/// Which tools stand on the dock's line in a room this wide (units), for a job that has or has not come to its first thing drawn. Everything stands if
/// it fits; else "Cabinets and items" and "Systems" go into "More tools"; else the building tools go there from the last, one at a time. Move and
/// Delete stay once they have come.
pub fn dock_plan_for(room: f32, came: bool) -> DockPlan {
    let room = room.max(crate::screen::TOOL_MIN_W) - 6.0;
    if came && dock_line(6, true, true) <= room {
        return DockPlan { building: 6, groups_stand: true, edit: true };
    }
    let mut n = 6;
    while n > 0 && dock_line(n, false, came) > room {
        n -= 1;
    }
    DockPlan { building: n, groups_stand: false, edit: came }
}

/// The dock's plan now.
pub fn dock_plan(doc: &Doc) -> DockPlan {
    dock_plan_for(layout(doc).bar, doc.glass.came.more)
}

/// The dock's own box, in the panels' units, at a step of lettering: one tool's height as written (the tool, the dock's padding over and under it and
/// its two edges: 64 units), taken down to the whole dot under it. A box is laid on whole dots, and 64 units at the first step of lettering is 73.60
/// dots: left to itself the box was laid 74 high, over the figure (quietw N1). It is given 73 (Q38 settled "as written", call 272).
pub fn dock_box(step: u8) -> f32 {
    let k = crate::screen::lettering_scale(step);
    ((crate::screen::TOOL_H + 2.0 * crate::screen::DOCK_PAD_Y + 2.0) * k).floor() / k
}

/// How tall the dock is now: one line, and over it the card of the tool in hand (its fields), which the view keeps clear of too (call 240).
pub fn dock_height(doc: &Doc) -> f32 {
    let strip = if strip_stands(doc) { 46.0 + 8.0 } else { 0.0 };
    crate::screen::TOOL_H + 2.0 * crate::screen::DOCK_PAD_Y + 2.0 + strip
}

/// How the main window is laid out now: which panels are in it, and how wide the room is that the tools have beside the view's cluster.
pub fn layout(doc: &Doc) -> crate::screen::Layout {
    let shown = panels_on(doc);
    let known = doc.fit.width > 0.0;
    let width = if known { doc.fit.width } else { crate::screen::MODEL_FULL.0 as f32 };
    let bar = room_beside(doc, view_width(doc));
    crate::screen::Layout { shown, left_in: 0.0, right_in: 0.0, bar, tight: known && width < crate::screen::TIGHT_BELOW }
}

/// How far in from each edge of the window the glass stands, in the panels' own units: what the view fits a thing into the middle of the rest of
/// (call 248, point 5): `(left, top, right, bottom)`. Nothing at the left; at the top the job's cluster and, while it stands, the next step; at the
/// right nothing (the panel for a thing comes with a selection, and the view does not move for it: a flight to a thing puts it in the middle of
/// what that panel leaves, `Orbit::fly_to_thing`); at the foot the tools and, over them, the card of the tool in hand.
pub fn glass_edges(doc: &Doc) -> (f32, f32, f32, f32) {
    let m = crate::clusters::MARGIN;
    let top = m + crate::clusters::CLUSTER_H + 8.0 + if crate::clusters::next_step_stands(doc) { 40.0 } else { 0.0 };
    let bottom = m + 8.0 + if panels_on(doc)[2] { dock_height(doc) } else { crate::clusters::CLUSTER_H };
    (m, top, m, bottom + card_room_extra(doc))
}

/// The room the panels leave free, in their own units from the window's top left: left, top, right, bottom (contract 498S, point 1). What stands always
/// is what takes it: at the top the clusters and, while it stands, the next step; at the foot the tools, and on a plan the card of a tool's fields,
/// with a tool in hand or not, so that nothing moves when one is taken (call 250, point 3). What was said comes and goes and takes none.
pub fn free_room(doc: &Doc, questions: usize, plan: bool) -> [f32; 4] {
    let m = crate::clusters::MARGIN;
    let step = if crate::clusters::next_step_stands(doc) { crate::clusters::CLUSTER_H + 8.0 + 40.0 } else { 0.0 };
    let top = m + step.max(price_cluster_h(doc, questions) + 8.0);
    let tools = if panels_on(doc)[2] { dock_box(doc.fit.shown()) } else { crate::clusters::CLUSTER_H };
    let foot = m + tools + 8.0 + if plan && panels_on(doc)[2] { CARD_WRAPPED_H + 8.0 } else { 0.0 };
    let high = doc.fit.window.map_or(crate::screen::MODEL_FULL.1 as f32, |w| w.1 * bar_width(doc) / w.0.max(1.0));
    [m, top, bar_width(doc) - m, high - foot]
}

/// Narrower than this, in the panels' units, the card of a tool's fields goes down onto two and three lines.
const CARD_WRAPS_BELOW: f32 = 1100.0;
/// How tall it then stands at its tallest (the Wall card on three lines, 102 by the map), with a little over.
const CARD_WRAPPED_H: f32 = 104.0;

/// The room a plan leaves for the card of a tool's fields over and above its one line (call 473, point 3; `docs/VISUAL.md` G14): on a narrow
/// window the card is two and three lines tall, and framed for one line the south of the house lay under it, where a wall would be drawn. It is
/// the same with or without a tool in hand, so that nothing moves when one is taken (call 250, point 3); and nothing while a sheet of the job's
/// menu or a list is open, which end above the dock as before.
fn card_room_extra(doc: &Doc) -> f32 {
    let narrow = doc.fit.width > 0.0 && doc.fit.width < CARD_WRAPS_BELOW;
    if narrow && doc.plan && doc.bench.is_none() && panels_on(doc)[2] && crate::clusters::open_menu(doc).is_none() {
        CARD_WRAPPED_H - (46.0 + 8.0)
    } else {
        0.0
    }
}

/// Where the top bars end, down from the window's top, in the panels' own units, on the plan.
pub fn views_foot() -> f32 {
    crate::clusters::MARGIN + crate::clusters::CLUSTER_H + 8.0
}

/// The window's width in the panels' own units (the full width until it is known).
pub(crate) fn bar_width(doc: &Doc) -> f32 {
    if doc.fit.width > 0.0 { doc.fit.width } else { crate::screen::MODEL_FULL.0 as f32 }
}

/// The strip of what was said (`toast`, "Last message"): its height for so many lines, in the panels' units. A line of 13-unit lettering is 16
/// units, the strip's padding 4 over and under and its two edges 2; never less than 28 (measured on the map: one line 28, two 42).
pub fn strip_h(lines: usize) -> f32 {
    (10.0 + 16.0 * lines as f32).max(28.0)
}

/// What the strip is at its widest, as the card is; what its mark and its padding take of that; and what "More" and the gap before it do.
const STRIP_MOST: f32 = 640.0;
const STRIP_SIDES: f32 = 44.0;
const STRIP_MORE: f32 = 40.0;

/// How wide the strip can be now: to the window's margin.
fn strip_room(doc: &Doc) -> f32 {
    (bar_width(doc) - 2.0 * crate::clusters::MARGIN - said_inset(doc)).min(STRIP_MOST)
}

/// The strip's lines: the message's one line, and a second only where a long name in it asks one.
fn strip_lines(doc: &Doc) -> Vec<String> {
    // Where the room is less than the strip at its widest (the tool chest open beside it) a line holds what fits with "More" after it, at 6.5 units a
    // letter: "More" was cut to "Mo" (contract 498S).
    let holds = ((strip_room(doc) - STRIP_SIDES - STRIP_MORE) / 6.5).max(20.0) as usize;
    said_in_lines(&said_split(&doc.message).0, SAID_HOLDS.min(holds), 4)
}

/// How much higher the foot of the panel for a thing ends so that it stands clear of the strip of what was said (call 290, point 3): the strip
/// grows upward, to four lines, over the chip of where the pointer is and the card of the tool in hand, and at a window narrow enough for the
/// strip to reach under the panel the panel ends above it. Nothing when no message stands, or when the strip, as wide as its longest line
/// (about 6.5 units a letter at 13, with its mark and padding 44), ends short of the panel. Worked from the job as it is when the panels are
/// made, whether the card or the strip shows then: the one stands where the other does, and nothing moves when the card goes.
pub fn said_clear(doc: &Doc) -> f32 {
    if !message_exists(doc) {
        return 0.0;
    }
    let lines = strip_lines(doc);
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as f32;
    let reach = crate::clusters::MARGIN + said_inset(doc) + (STRIP_SIDES + if said_split(&doc.message).1.is_empty() { 0.0 } else { STRIP_MORE } + 6.5 * longest).min(STRIP_MOST);
    let panel_left = bar_width(doc) - crate::clusters::MARGIN - if bar_width(doc) < 1440.0 { 300.0 } else { RIGHT_W };
    if reach <= panel_left {
        return 0.0;
    }
    // Under the strip, in the foot's column: the chip of where the pointer is (wherever it can stand) and the card of the tool in hand.
    let chip = if doc.plan || doc.draw.tool.is_some() || doc.bench.is_some() || doc.walk { 28.0 + 8.0 } else { 0.0 };
    let card = if strip_stands(doc) { 46.0 + 8.0 } else { 0.0 };
    chip + card + strip_h(lines.len()) + 8.0
}

/// The card of the tool's fields stands over the tools: a tool is in hand, or its fields or a length are being typed.
pub fn strip_stands(doc: &Doc) -> bool {
    tool_asks(doc) && one_card(doc).is_none_or(|c| c == Stands::Tool)
}

/// A tool is in hand, or its fields or a length are being typed: it has a card to stand.
fn tool_asks(doc: &Doc) -> bool {
    doc.draw.tool.is_some() || matches!(doc.entry, Some((Entry::Settings(_) | Entry::Length | Entry::Distance | Entry::Room | Entry::Cabinets, _)))
}

/// Which card stands where only one may.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stands {
    /// What the tool in hand asks.
    Tool,
    /// That the job has no cabinet boxes, and the step that mends it.
    NoBoxes,
    /// What was said.
    Message,
}

/// The card that stands alone over the foot (contract 490S points 1 and 2), or none where both the tool's and the message's have room. With
/// Cabinets in hand and no boxes in the job it is the one that says so. In a window of 1024 by 768 or less, and wherever the two would cover
/// more than a quarter of the model, it is the tool's. What was said is then in the status line, and stands in its place once opened from there
/// or while it has a question on it.
pub fn one_card(doc: &Doc) -> Option<Stands> {
    if !tool_asks(doc) {
        return None;
    }
    // A panel that folds (contract 498S point 2) was measured with the lists of boxes in it, so it is the tool's own.
    let boxes = doc.glass.no_boxes && !tool_folds(doc) && doc.draw.tool == Some(crate::tools::Tool::Cabinets) && !matches!(doc.entry, Some((Entry::Cabinets, _)));
    let (width, height) = doc.fit.window.unwrap_or((crate::screen::MODEL_FULL.0 as f32, crate::screen::MODEL_FULL.1 as f32));
    let k = doc.fit.scale().max(0.1);
    let small = width * height <= 1024.0 * 768.0 || message_up(doc) && (tool_covers(doc, width / k) + message_covers(doc)) * k * k > width * height / 4.0;
    if !boxes && !small {
        return None;
    }
    let asked = message_up(doc) && (doc.card_more || doc.scan_side.as_ref().is_some_and(|(_, _, step)| *step == doc.draw.edits));
    Some(if asked { Stands::Message } else if boxes { Stands::NoBoxes } else { Stands::Tool })
}

/// About how much the tool's card covers, in the panels' own units: its parts on as many lines as the window makes them, 40 a line; and with the
/// list of boxes over them, six lines of 20.
fn tool_covers(doc: &Doc, window: f32) -> f32 {
    use crate::tools::Tool;
    let Some(tool) = doc.draw.tool.or(match doc.entry { Some((Entry::Settings(t), _)) => Some(t), _ => None }) else { return 300.0 * 46.0 };
    let wide = (window - 2.0 * crate::clusters::MARGIN).min(if tool == Tool::Cabinets { 1100.0 } else { 980.0 });
    let asks = 320.0 + 120.0 * tool.fields().len() as f32 + if tool == Tool::Wall { 260.0 } else { 0.0 } + if tool.priced_on_card() { 250.0 } else { 0.0 };
    let list = if tool == Tool::Cabinets { 6.0 * 20.0 } else { 0.0 };
    wide * (12.0 + 40.0 * (asks / wide).ceil() + list)
}

/// About how much the message's card covers: its lines at 6.5 a letter and 18 high, and its row of buttons.
fn message_covers(doc: &Doc) -> f32 {
    let (head, rest) = said_split(&doc.message);
    let shown = if doc.card_more { rest.len() } else { 0 };
    let long = std::iter::once(&head).chain(rest.iter().take(shown)).map(|l| 60.0 + 6.5 * l.chars().count() as f32);
    let lines: f32 = long.clone().map(|l| (l / 640.0).ceil()).sum();
    long.fold(0.0, f32::max).min(640.0) * (22.0 + 18.0 * lines + if rest.is_empty() { 0.0 } else { 30.0 })
}

/// How the model is looked at: 3D, Plan, Walk, and Whole job to bring the whole job back into view, as the buttons of the view's cluster (contract
/// 240B1). Walk comes with the first wall; one already on foot keeps its button. (Tilt as I dive and Sun are in the View sheet.)
/// With the cluster folded (call 278) Walk and Whole job are not on its line: they are rows of the View list (`walk_row`, `whole_row`).
pub(crate) fn view_buttons(bar: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, walk_ok: bool, whole_ok: bool, folded: bool) {
    for (label, key, plan, walk) in [("3D", "", false, false), ("Plan", "T", true, false), ("Walk", "V", false, true)] {
        // The bench is looked at in 3D only: a plan or a walk is for the house (call 195).
        if doc.bench.is_some() && (plan || walk) {
            continue;
        }
        if walk && ((!walk_ok && !doc.walk) || folded) {
            continue;
        }
        let on = doc.plan == plan && doc.walk == walk;
        let mut e = theme::flat_button(bar, fonts, label, key, on);
        on_view(&mut e, plan, walk, false);
    }
    if whole_ok && !folded {
        on_click(&mut theme::flat_button(bar, fonts, "Whole job", "F", false), |doc| doc.press(KeyCode::KeyF));
    }
}

/// What a press on 3D, Plan or Walk does: the view goes there and says where it went. From a row of the View list (`shut`), the list is put away too.
fn on_view(e: &mut EntityCommands, plan: bool, walk: bool, shut: bool) {
    e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>, mut orbit: ResMut<crate::scene::Orbit>, snap: Res<Snapshot>| {
        if press.button == PointerButton::Primary {
            let changed = (doc.plan, doc.walk) != (plan, walk);
            let was_on_foot = doc.walk;
            crate::set_view(&mut doc, &mut orbit, &snap, plan, walk);
            // The view says where it went (VISUAL.md A9; on and off foot say their own).
            if changed && !walk && !was_on_foot {
                let said = crate::view_said(&doc, &snap, plan, false);
                doc.say(Tone::Done, said);
            }
            if shut {
                doc.glass.menu = None;
                doc.touch();
            }
        }
    });
}

/// Walk, the cluster folded (call 278): a row of the View list, under its own name and key, that does what the button does, and puts the list away.
/// There when the button would be: Walk has come, or the view is on foot; never on the bench.
pub(crate) fn walk_row(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    if doc.bench.is_some() || (!doc.glass.came.walk && !doc.walk) {
        return;
    }
    let mut e = row_spawn(p, doc.walk && !doc.plan, "Walk".into(), "V");
    e.with_children(|r| {
        r.spawn((text(fonts, "Walk", 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
    });
    on_view(&mut e, false, true, true);
}

/// Whole job, the cluster folded (call 278): a row of the View list that does what the button does (the key F), and puts the list away.
pub(crate) fn whole_row(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    if !doc.glass.came.more {
        return;
    }
    row_keyed(p, false, "Whole job".into(), "F", |doc| {
        doc.glass.menu = None;
        doc.press(KeyCode::KeyF);
    }, |r| {
        r.spawn((text(fonts, "Whole job", 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
    });
}

/// The north arrow, the cluster folded (call 278): the same disc, doing the same, as a row of the View list, with the words "North up" beside it
/// (what a click does; a plan is "north up"). The row is the thing named "North arrow" and takes the press, on the disc or on the words. The
/// list stays open, so that a second click (straight down) finds it where the first did. There when the disc would be on the cluster.
pub(crate) fn north_row(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    if !doc.glass.came.walk || doc.bench.is_some() || doc.walk {
        return;
    }
    let mut row = p.spawn((Node { align_items: AlignItems::Center, column_gap: px(7.0), padding: UiRect::axes(px(2.0), px(3.0)), min_height: px(24.0), flex_shrink: 0.0, ..default() }, Named { name: "North arrow".into(), scrolls: true }));
    row.with_children(|r| {
        north_disc(r, true);
        r.spawn((text(fonts, "North up", 13.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
    });
    row.observe(north_press);
}

/// The north arrow, a small disc in the view's cluster (call 218, point 7; contract 240B1): it turns as the view turns and leans as it tilts, its
/// red end north. A click turns the view north-up where it stands; a second click straight after looks straight down. Home does the first.
pub(crate) fn north_card(p: &mut ChildSpawnerCommands, _fonts: &Fonts, doc: &Doc) {
    if doc.bench.is_some() || doc.walk {
        return;
    }
    north_disc(p, false);
}

/// A press on the north arrow, on the cluster's disc or on its row in the View list.
/// Told by presses, as the double-click on the model is, and by the program's own clock: a click needs its press and its release on one
/// thing, and the first click draws the panels again, which can put a new disc under the second press before it is let go (the second
/// click was then lost and the view only turned north: the north arrow's double-click, call 222 part C).
fn north_press(press: On<PointerPress>, mut doc: ResMut<Doc>, mut orbit: ResMut<crate::scene::Orbit>, time: Res<Time>) {
    if press.button != PointerButton::Primary || doc.plan {
        return;
    }
    let now = time.elapsed_secs();
    // (Kept in the view's own state: the panels are drawn again after a press, and a note kept in the arrow would be lost.)
    let twice = crate::nav::again(orbit.arrow_click, now, time.delta_secs());
    orbit.arrow_click = now;
    let mut to = orbit.pose();
    to.yaw += crate::nav::turn_between(to.yaw, 0.0);
    if twice {
        to.pitch = crate::nav::STRAIGHT_DOWN;
    }
    orbit.fly(to);
    doc.say(Tone::Done, if twice { "Looking straight down, north up." } else { "North is up." });
    doc.touch();
}

/// The disc itself, on the cluster's line (named "North arrow", and pressed) or (`in_list`) in the View list's row, which is the named thing
/// there and takes the press.
fn north_disc(p: &mut ChildSpawnerCommands, in_list: bool) {
    let mut disc = p.spawn((
        Node { width: px(32.0), height: px(32.0), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(16.0)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_shrink: 0.0, margin: UiRect::horizontal(px(4.0)), ..default() },
        BackgroundColor(theme::control()),
        BorderColor::all(theme::control_edge()),
        UiTransform::default(),
        NorthDisc,
    ));
    if in_list {
        disc.insert(Pickable::IGNORE);
    } else {
        disc.insert(theme::Named { name: "North arrow".into(), scrolls: false });
        disc.observe(north_press);
    }
    disc.with_children(|d| {
        // 29 dots across inside the edge, its middle at 14.5.
        d.spawn((Node { position_type: PositionType::Absolute, width: px(29.0), height: px(29.0), ..default() }, UiTransform::default(), NorthRotor, Pickable::IGNORE)).with_children(|r| {
            // The two halves of the needle, each a diamond: a square turned a corner up and drawn long.
            for (up, colour) in [(-1.0_f32, theme::red()), (1.0_f32, theme::ink_soft())] {
                r.spawn((
                    Node { position_type: PositionType::Absolute, left: px(14.5 - 2.5), top: px(14.5 - 2.5 + up * 5.4), width: px(5.0), height: px(5.0), ..default() },
                    UiTransform { scale: Vec2::new(0.6, 1.5), ..default() },
                    Pickable::IGNORE,
                ))
                .with_child((Node { width: px(5.0), height: px(5.0), ..default() }, BackgroundColor(colour), UiTransform { rotation: Rot2::degrees(45.0), ..default() }, Pickable::IGNORE));
            }
        });
    });
}

/// What the Job panel says under a level's Floor where its figure is not the rooms': the floor was laid out to the
/// walls' center lines, or a slab to their outside face (call 455), and the rooms are measured inside them (call 193, F).
pub fn floor_note(snap: &Snapshot, storey: &buildos_world::building::StoreyTotals) -> Option<&'static str> {
    let differs = matches!((storey.floors.value, storey.rooms.value), (Some(f), Some(r)) if (f - r).abs() > 0.05);
    if !(storey.floors.members > 0 && storey.rooms.members > 0 && differs) {
        return None;
    }
    // A floor goes to the outside face of its walls (call 488), unless a person set it to their center lines.
    if snap.floors_to_outside.contains(&storey.path) {
        Some("to the outside face of the walls")
    } else {
        snap.floors_to_centres.contains(&storey.path).then_some("out to the walls' center lines")
    }
}

/// The sun's hour stepped a whole hour earlier or later, between six in the morning and six at night; or why it
/// stays (call 193, H).
pub fn step_hour(hour: u32, later: bool) -> Result<u32, &'static str> {
    match (later, hour) {
        (true, h) if h >= 18 => Err("The sun card goes no later than 6:00 pm."),
        (false, h) if h <= 6 => Err("The sun card goes no earlier than 6:00 am."),
        (true, h) => Ok(h + 1),
        (false, h) => Ok(h - 1),
    }
}

/// The sun's two settings, under the view buttons: a time of day and a month, each stepped
/// earlier and later, and where the sun then is. It changes the light and nothing else:
/// no figure moves and nothing of it is kept in the job.
pub(crate) fn sun_card(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    if !doc.sun.open {
        return;
    }
    let (toward, height) = crate::scene::sun_at(doc.sun.hour, doc.sun.month);
    let hour = match doc.sun.hour {
        12 => "12:00 noon".to_string(),
        h if h < 12 => format!("{h}:00 am"),
        h => format!("{}:00 pm", h - 12),
    };
    const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
    let bearing = toward.x.atan2(-toward.z).to_degrees().rem_euclid(360.0);
    let point = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"][((bearing + 22.5) / 45.0) as usize % 8];
    let where_it_is = if height > 0.0 { format!("The sun stands {:.0} degrees high, in the {point}.", height) } else { "The sun is below the horizon: no light from it.".to_string() };
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(6.0), padding: UiRect::axes(px(6.0), px(6.0)), flex_shrink: 0.0, ..default() }).with_children(|c| {
        let row = |c: &mut ChildSpawnerCommands, label: &str, before: &str, value: String, after: &str, step: fn(&mut Doc, bool)| {
            c.spawn(Node { align_items: AlignItems::Center, column_gap: px(6.0), ..default() }).with_children(|r| {
                r.spawn(Node { width: px(78.0), ..default() }).with_child(text(fonts, label, 12.0, Weight::Medium, theme::ink_soft()));
                on_click(&mut button(r, fonts, before, "", false), move |doc| step(doc, false));
                r.spawn(Node { width: px(84.0), justify_content: JustifyContent::Center, ..default() }).with_child((text(fonts, value, 12.0, Weight::Semibold, theme::ink()), TextLayout::no_wrap()));
                on_click(&mut button(r, fonts, after, "", false), move |doc| step(doc, true));
            });
        };
        row(c, "Time of day", "Earlier", hour, "Later", |doc, later| {
            match step_hour(doc.sun.hour, later) {
                Ok(hour) => doc.sun.hour = hour,
                // The card runs from six in the morning to six at night (call 193 H): pressed past either, it says so.
                Err(said) => doc.say(Tone::Done, said),
            }
            doc.touch();
        });
        row(c, "Month", "Month before", MONTHS[(doc.sun.month.clamp(1, 12) - 1) as usize].to_string(), "Month after", |doc, later| {
            doc.sun.month = if later { doc.sun.month % 12 + 1 } else { (doc.sun.month + 10) % 12 + 1 };
            doc.touch();
        });
        c.spawn(text(fonts, where_it_is, 11.0, Weight::Regular, theme::ink_soft()));
        c.spawn(text(fonts, format!("Worked for a site {} degrees north: the job holds no site yet.", crate::scene::SITE_LATITUDE as u32), 11.0, Weight::Regular, theme::ink_faint()));
    });
}

/// A row of the left panel that does something when it is clicked.
pub(crate) fn row(p: &mut ChildSpawnerCommands, on: bool, name: String, act: impl Fn(&mut Doc) + Send + Sync + 'static, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    row_keyed(p, on, name, "", act, build)
}

/// The same, with the key that does what a click on it does: held on the row and said when the pointer rests on it, not drawn (call 240, point 3).
pub(crate) fn row_keyed(p: &mut ChildSpawnerCommands, on: bool, name: String, key: &str, act: impl Fn(&mut Doc) + Send + Sync + 'static, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    let mut e = row_spawn(p, on, name, key);
    e.with_children(build);
    on_click(&mut e, act);
}

/// The row itself, with nothing in it and nothing done on a click yet.
pub(crate) fn row_spawn<'a>(p: &'a mut ChildSpawnerCommands, on: bool, name: String, key: &str) -> EntityCommands<'a> {
    let rest = if on { theme::accent_wash() } else { Color::NONE };
    let mut e = p.spawn((Node { align_items: AlignItems::Center, column_gap: px(7.0), padding: UiRect::axes(px(6.0), px(3.0)), min_height: px(24.0), flex_shrink: 0.0, ..default() }, BackgroundColor(rest), theme::Washed, Named { name, scrolls: true }));
    if !key.is_empty() {
        e.insert(theme::Keyed(key.to_string()));
    }
    e
}

/// A switch: a pill with a knob at its right when it is on (in the accent) and at its
/// left when it is off (grey). It reads on or off at a glance, which a small square
/// did not. (About the proportions of the switch everyone knows, at this text's size.)
pub(crate) fn switch(p: &mut ChildSpawnerCommands, on: bool) {
    p.spawn((
        Node { width: px(30.0), height: px(17.0), padding: UiRect::all(px(1.0)), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(9.0)), justify_content: if on { JustifyContent::FlexEnd } else { JustifyContent::FlexStart }, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() },
        BackgroundColor(if on { theme::accent() } else { Color::srgba(0.07, 0.09, 0.12, 0.22) }),
        // An edge that reads on the glass: the off switch is a pill with a line round it, not the absence of blue (call 267, P19).
        BorderColor::all(if on { theme::accent() } else { Color::srgba(0.07, 0.09, 0.12, 0.55) }),
        Pickable::IGNORE,
    ))
    .with_child((Node { width: px(13.0), height: px(13.0), border_radius: BorderRadius::all(px(7.0)), ..default() }, BackgroundColor(Color::WHITE), BoxShadow(vec![ShadowStyle { color: Color::srgba(0.0, 0.0, 0.0, 0.25), x_offset: px(0.0), y_offset: px(1.0), spread_radius: px(0.0), blur_radius: px(2.0) }]), Pickable::IGNORE));
}

/// A switch that is pressed on its own, inside a row that does something else when the
/// row is clicked: the press stops at the switch.
fn switch_of(p: &mut ChildSpawnerCommands, on: bool, name: String, act: impl Fn(&mut Doc) + Send + Sync + 'static) {
    switch_at(p, on, name, true, act)
}

/// A switch, in a panel that scrolls or (`scrolls` false) on a bar that does not.
pub(crate) fn switch_at(p: &mut ChildSpawnerCommands, on: bool, name: String, scrolls: bool, act: impl Fn(&mut Doc) + Send + Sync + 'static) {
    p.spawn((Node { padding: UiRect::axes(px(2.0), px(2.0)), flex_shrink: 0.0, ..default() }, Named { name, scrolls })).with_children(|s| switch(s, on)).observe(move |mut press: On<PointerClick>, mut doc: ResMut<Doc>| {
        press.propagate(false);
        if press.button == PointerButton::Primary {
            act(&mut doc);
        }
    });
}

/// A file's place as it lies from a folder: "plans/a-1.pdf", or "../sheets/vanity.pdf".
fn as_it_lies(from: &std::path::Path, to: &std::path::Path) -> String {
    let (from, to): (Vec<_>, Vec<_>) = (from.components().collect(), to.components().collect());
    let same = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".to_string(); from.len() - same];
    parts.extend(to[same..].iter().map(|c| c.as_os_str().to_string_lossy().to_string()));
    parts.join("/")
}

/// How many pages a plan's file has, when it is a PDF that reads. Kept for the file last
/// asked about: the panel is drawn again at every keystroke and a set of plans is large.
fn pages_of(path: &std::path::Path) -> Option<usize> {
    static LAST: std::sync::Mutex<Option<(std::path::PathBuf, Option<usize>)>> = std::sync::Mutex::new(None);
    let mut last = LAST.lock().ok()?;
    if let Some((was, pages)) = last.as_ref() {
        if was == path {
            return *pages;
        }
    }
    let pages = if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) { std::fs::read(path).ok().and_then(|bytes| buildos_plans::size_of(&bytes, 1).ok()).map(|(_, pages, _)| pages) } else { None };
    *last = Some((path.to_path_buf(), pages));
    pages
}

/// The files that can be picked, listed under the field that asks for one (J18-3: nobody
/// should have to type where a file lies). The folder the job is kept in to begin with;
/// a folder's row goes into it and the first row goes up one. A file's row puts its
/// name in the field, as it lies from the job's folder; Enter then does what Enter does.
/// `kinds` are the endings that can be picked; `then` is what follows the name (a
/// drawing's page).
fn pick_list(f: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, entry: Entry, kinds: &'static [&'static str], then: &'static str, what: &str) {
    let home = crate::plans::folder_of(&doc.path);
    let home = std::fs::canonicalize(&home).unwrap_or(home);
    let here = doc.browse.clone().unwrap_or_else(|| home.clone());
    let mut folders: Vec<String> = Vec::new();
    let mut files: Vec<String> = Vec::new();
    if let Ok(read) = std::fs::read_dir(&here) {
        for e in read.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() => folders.push(name),
                Ok(_) if kinds.iter().any(|k| name.to_lowercase().ends_with(k)) => files.push(name),
                _ => {}
            }
        }
    }
    folders.sort_by_key(|n| n.to_lowercase());
    files.sort_by_key(|n| n.to_lowercase());
    let called = |p: &std::path::Path| p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "this computer".to_string());
    let said = called(&here);
    f.spawn((text(fonts, if here == home { "This job's folder".to_string() } else { format!("In {said}") }, 11.0, Weight::Semibold, theme::ink_faint()), TextLayout::no_wrap()));
    // A row of the list: a mark for what it is (a folder's tab, or nothing), its name as
    // a person reads it, and at the right what kind of thing it is, in a word. A
    // file's name is shown without its ending, and nothing is a path (VISUAL.md A8;
    // J24B-38, -56: "(a folder)", "Up one folder" and file names with their endings
    // were the words that failed the first job's path).
    let line = |f: &mut ChildSpawnerCommands, name: String, folder: bool, shown: String, kind: &str, ink: Color, act: Box<dyn Fn(&mut Doc) + Send + Sync>| {
        let kind = kind.to_string();
        let lit = ink == theme::accent();
        row(f, lit, name, move |doc| act(doc), |r| {
            if folder {
                // A folder, drawn: its tab and its body.
                r.spawn((Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|m| {
                    m.spawn((Node { width: px(6.0), height: px(2.0), border_radius: BorderRadius::top(px(1.0)), ..default() }, BackgroundColor(theme::ink_faint()), Pickable::IGNORE));
                    m.spawn((Node { width: px(13.0), height: px(9.0), border_radius: BorderRadius::all(px(1.5)), ..default() }, BackgroundColor(theme::ink_faint()), Pickable::IGNORE));
                });
            }
            r.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), overflow: Overflow::clip(), ..default() }, Pickable::IGNORE)).with_child((text(fonts, shown, 12.0, Weight::Medium, ink), TextLayout::no_wrap(), Pickable::IGNORE));
            if !kind.is_empty() {
                r.spawn((text(fonts, kind, 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap(), Pickable::IGNORE));
            }
        });
    };
    if let Some(up) = here.parent().map(|p| p.to_path_buf()) {
        // The job's own folder is never named by its place on the computer (call 161): the
        // folder it is kept in is "this job's folder", the one above it "the folder above".
        let back = if up == home { "\u{2039}  Back to this job's folder".to_string() } else if here == home { "\u{2039}  Up to the folder above".to_string() } else { format!("\u{2039}  Back to {}", called(&up)) };
        // With nothing else to pick, the row that goes back is the one thing lit.
        let ink = if files.is_empty() && folders.is_empty() { theme::accent() } else { theme::ink_soft() };
        line(f, "Up one folder".to_string(), false, back, "", ink, Box::new(move |doc| {
            doc.browse = Some(up.clone());
            doc.touch();
        }));
    }
    for name in folders.iter().take(30) {
        let into = here.join(name);
        line(f, format!("Folder {name}"), true, name.clone(), "", theme::ink_soft(), Box::new(move |doc| {
            doc.browse = Some(into.clone());
            doc.touch();
        }));
    }
    for name in files.iter().take(40) {
        let (path, home) = (here.join(name), home.clone());
        let (stem, kind) = plain_name(name);
        let kind = match entry {
            Entry::BringIn(what) => what.file_is(),
            _ => kind,
        };
        line(f, format!("File {name}"), false, stem.clone(), kind, theme::ink(), Box::new(move |doc| {
            let lies = as_it_lies(&home, &path);
            // A click on a row of a Bring in list brings that file in; Enter does the same
            // for a name typed (call 161: the scan list had no way to finish but Enter).
            if let Entry::BringIn(what) = entry {
                doc.entry = None;
                doc.form.clear();
                doc.browse = None;
                set_goal(2, 0.0);
                crate::bring::bring(doc, what, &lies);
                // A maker's sheet that does not say what it is for is asked for the word,
                // with its name kept in the field.
                if what == crate::model::Bring::Sheet && doc.tone == Tone::Refused {
                    let said = doc.message.clone();
                    doc.open(entry, lies.clone());
                    doc.say(Tone::Refused, said);
                }
                doc.touch();
                return;
            }
            // The list goes back to its head: a plan's pages are listed there, and
            // they were left scrolled out of sight above (J24B-57).
            set_goal(2, 0.0);
            // A plan of more than one page has its pages listed to pick from (call 94:
            // the page was typed after a comma, which nobody is told at a counter).
            // One page, or a picture, is picked and that is all there is to say.
            match (entry, pages_of(&path)) {
                (Entry::Drawing, Some(n)) if n > 1 => {
                    doc.open(entry, format!("{lies}{then}"));
                    doc.say(Tone::Done, format!("Picked {stem}: {n} pages. Pick a page."));
                }
                _ => {
                    doc.open(entry, format!("{lies}{then}"));
                    doc.say(Tone::Done, format!("Picked {stem}. Enter imports."));
                }
            }
        }));
    }
    if files.is_empty() {
        f.spawn(text(fonts, nothing_here(what, &if here == home { "This job's folder".to_string() } else { format!("In {said}") }, !folders.is_empty(), here.parent().is_some()), 11.0, Weight::Regular, theme::ink_faint()));
    }
    if files.len() > 40 || folders.len() > 30 {
        f.spawn(text(fonts, "More than fit in this list: type the start of the name, or go into a folder.", 11.0, Weight::Regular, theme::ink_faint()));
    }
}

/// What a list of files says with none of the kind in it: only what can be done from there (contract 490S point 16). With a folder listed, look
/// in one; with a way back, only that there is none (the row that goes back is lit); with neither, where it was looked for, in the head's words.
pub(crate) fn nothing_here(what: &str, head: &str, folders: bool, back: bool) -> String {
    match (folders, back) {
        (true, _) => format!("No {what} here. Look in a folder."),
        (false, true) => format!("No {what} here."),
        (false, false) => format!("No {what} in {}.", head.strip_prefix("In ").map_or_else(|| head.replacen("This", "this", 1), str::to_string)),
    }
}

/// A file's name as a person reads it, without its ending.
pub fn plain_stem(name: &str) -> String {
    plain_name(name).0
}

/// A file's name as a person reads it, and what kind of thing it is in a word: the
/// ending is a computer's way of saying the second, and is not shown.
fn plain_name(name: &str) -> (String, &'static str) {
    let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
    let kind = match ending.to_lowercase().as_str() {
        "pdf" => "PDF",
        "png" | "jpg" | "jpeg" => "Image",
        "csv" => "CSV",
        "xlsx" => "Excel",
        "ifc" => "IFC",
        "ply" => "3D scan",
        _ => "",
    };
    (stem.to_string(), kind)
}

/// The list a file is picked from, at the head of the left panel while a drawing or a
/// table is being brought in. It stood in its own section, which on a job with any
/// size to it is below the foot of the panel: the status line said "pick the file from
/// the list" and no list was on screen (J22B-29, J22A-14).
pub(crate) fn picker(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    // The list comes first: a file is picked. Its name can still be typed, in a field
    // under the list, for whoever would sooner (the field stood first, with a path
    // for its example: J24B-38).
    let type_it = |f: &mut ChildSpawnerCommands, typed: &str, more: &str| {
        f.spawn(Node { height: px(4.0), ..default() });
        theme::field(f, fonts, "Or type its name", typed, "", 1, LEFT_W - 30.0);
        f.spawn(text(fonts, format!("{more}Enter imports. Esc cancels."), 11.0, Weight::Regular, theme::ink_faint()));
    };
    match doc.entry {
        Some((Entry::Drawing, _)) => {
            heading(c, fonts, "Import: Drawing");
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|f| {
                let typed = doc.entry.as_ref().map(|e| e.1.clone()).unwrap_or_default();
                // The plan picked, when it has more than one page: its pages, each a
                // row to click, which adds that page as the drawing.
                let picked = typed.rsplit_once(',').map(|(file, _)| file.trim().to_string()).filter(|file| !file.is_empty());
                let pages = picked.as_ref().and_then(|file| pages_of(&crate::plans::folder_of(&doc.path).join(file)).map(|n| (file.clone(), n))).filter(|(_, n)| *n > 1);
                match pages {
                    Some((file, n)) => {
                        let stem = plain_name(file.rsplit('/').next().unwrap_or(&file)).0;
                        f.spawn(text(fonts, format!("{stem}: {n} pages. Pick one."), 11.0, Weight::Regular, theme::ink_faint()));
                        for page in 1..=n.min(80) {
                            let file = file.clone();
                            row(f, false, format!("Page {page}"), move |doc| {
                                doc.entry = None;
                                crate::plans::add(doc, &format!("{file}, {page}"));
                                doc.redraw();
                            }, |r| {
                                r.spawn((text(fonts, format!("Page {page}"), 12.0, Weight::Medium, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
                            });
                        }
                        if n > 80 {
                            f.spawn(text(fonts, "More pages than fit in this list: type the page's number after the comma in the field below, then Enter.", 11.0, Weight::Regular, theme::ink_faint()));
                        }
                        f.spawn((text(fonts, "OR ANOTHER DRAWING", 11.0, Weight::Semibold, theme::ink_faint()), TextLayout::no_wrap()));
                    }
                    None => {
                        f.spawn(text(fonts, "Pick a drawing (PDF or image), or drop it here.", 11.0, Weight::Regular, theme::ink_faint()));
                    }
                }
                pick_list(f, fonts, doc, Entry::Drawing, &[".pdf", ".png", ".jpg", ".jpeg"], ", 1", "drawing");
                type_it(f, &typed, "");
            });
        }
        Some((Entry::BringIn(what), ref typed)) => {
            heading(c, fonts, &format!("Import: {}", what.said()));
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|f| {
                let hint = match what {
                    crate::model::Bring::Prices => "Click the price list (a table or a workbook) to bring it in, or drop it on this window.",
                    crate::model::Bring::Model => "Click the model to bring it in, or drop it on this window.",
                    crate::model::Bring::Sheet => "Click the spec sheet (a PDF) to make it an item to place, or drop it on this window.",
                    crate::model::Bring::Scan => "Click the scan of the house to bring it in, or drop it on this window. It is laid under the plan on show, to trace over.",
                    _ => "Click it (a table or a workbook) to bring it in, or drop it on this window.",
                };
                f.spawn(text(fonts, hint, 11.0, Weight::Regular, theme::ink_faint()));
                // A scan does not say what it was measured in: two choices at the head of
                // its list, meters to begin with. Which way is up is read from the scan.
                if what == crate::model::Bring::Scan {
                    f.spawn(Node { column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|b| {
                        on_click(&mut button(b, fonts, "Measured in meters", "", !doc.scan_feet), |doc| {
                            doc.scan_feet = false;
                            doc.touch();
                        });
                        on_click(&mut button(b, fonts, "Measured in feet", "", doc.scan_feet), |doc| {
                            doc.scan_feet = true;
                            doc.touch();
                        });
                    });
                }
                let kinds: &'static [&'static str] = match what {
                    crate::model::Bring::Model => &[".ifc"],
                    crate::model::Bring::Sheet => &[".pdf"],
                    crate::model::Bring::Scan => &[".ply"],
                    _ => &[".csv", ".xlsx"],
                };
                pick_list(f, fonts, doc, Entry::BringIn(what), kinds, "", what.said());
                type_it(f, typed, match what {
                    crate::model::Bring::Prices => "A supplier's name can follow a comma. ",
                    crate::model::Bring::Sheet => "If its name does not say what it is, say after a comma: fixture, equipment or furnishing. ",
                    crate::model::Bring::Scan => "",
                    _ => "",
                });
            });
        }
        _ => {}
    }
}

/// A round spot of a layer's colour: what the layer is drawn in.
pub(crate) fn spot(p: &mut ChildSpawnerCommands, colour: Color) {
    p.spawn((Node { width: px(9.0), height: px(9.0), border_radius: BorderRadius::all(px(5.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(colour), Pickable::IGNORE));
}

/// A box that is ticked or not.
/// A step of the first job: done is a tick (a round mark with a check in it); still to do, an open ring (call 267, point 6).
pub(crate) fn step_mark(p: &mut ChildSpawnerCommands, done: bool, colour: Color) {
    if !done {
        tick(p, false, colour);
        return;
    }
    p.spawn((theme::rounded(Node { width: px(13.0), height: px(13.0), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, 7.0), BackgroundColor(colour), Pickable::IGNORE)).with_child((
        Node { width: px(4.0), height: px(8.0), border: UiRect { right: px(1.5), bottom: px(1.5), ..default() }, margin: UiRect::bottom(px(1.5)), ..default() },
        BorderColor::all(Color::WHITE),
        UiTransform { rotation: Rot2::degrees(45.0), ..default() },
        Pickable::IGNORE,
    ));
}

pub(crate) fn tick(p: &mut ChildSpawnerCommands, on: bool, colour: Color) {
    // Round, like everything on the glass (VISUAL.md A4; J22B-1: the marks were square).
    p.spawn((theme::rounded(Node { width: px(11.0), height: px(11.0), border: UiRect::all(px(1.5)), flex_shrink: 0.0, ..default() }, 6.0), BackgroundColor(if on { colour } else { Color::NONE }), BorderColor::all(colour), Pickable::IGNORE));
}

/// One of several fields that go together, as the form being typed has it: the one
/// being typed in shows what is typed and the caret.
pub(crate) fn form_field<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, open: bool, at: usize, label: &str, like: &str, rest: &str, width: f32) -> EntityCommands<'a> {
    let (value, state) = match (&doc.entry, open) {
        (Some((_, typed)), true) if doc.form_at == at => (typed.clone(), if doc.fresh { 3 } else { 1 }),
        (_, true) => (doc.form.get(at).cloned().unwrap_or_default(), 0),
        _ => (rest.to_string(), 0),
    };
    let mut e = theme::field(p, fonts, label, &value, like, state, width);
    e.insert(Named { name: format!("{label} field"), scrolls: false });
    e
}

/// What a job needs next, read from the job itself. Each step is ticked when the job
/// shows it done; the first that is not says how it is done.
pub(crate) struct Step {
    pub done: bool,
    pub what: &'static str,
    pub how: String,
    /// The control the step is done with, by its word on the screen and its name on the map (call 487, point 6).
    pub control: &'static str,
}

/// The step that is open whenever a line is not priced, whatever is still to be drawn (call 464, C).
pub(crate) const PRICE_IT: &str = "Price it";

/// Whether a level is the foundation's: more than 6 in below the ground, as Show has it.
pub(crate) fn below_ground(s: &buildos_world::building::StoreyTotals) -> bool {
    s.elevation.is_some_and(|e| e < -0.5)
}

/// The nine steps, read from the job. Saving is not one: an edit took it back, and the count went down as work was added (call 490).
pub(crate) fn steps_of(snap: &Snapshot) -> Vec<Step> {
    let walls = snap.fabric.iter().any(|(_, el)| el.kind == Kind::Wall);
    let floors = snap.fabric.iter().any(|(_, el)| el.kind == Kind::Floor);
    let rooms = snap.fabric.iter().any(|(_, el)| el.kind == Kind::Room);
    // One door did not tick "doors and windows" for a house with no window in it
    // (J24A-2): the step is done with at least one of each, and until then says which
    // is still to come.
    let doors = snap.storeys.iter().any(|s| s.doors > 0);
    let windows = snap.storeys.iter().any(|s| s.windows > 0);
    // The walls of the house over a foundation: a foundation by itself takes no doors (call 490). A house whose walls all stand on a level
    // below the ground has its doors or windows in them.
    let house = doors || windows || snap.fabric.iter().any(|(on, el)| el.kind == Kind::Wall && !snap.storeys.iter().any(|s| s.path == *on && below_ground(s)));
    let level_over = snap.storeys.iter().any(|s| !below_ground(s));
    let scaled = snap.drawings.iter().any(|l| l.scale_said().is_some());
    let services = snap.counts.iter().any(|(d, n)| *d != Discipline::Architecture && *n > 0);
    // Priced is a figure, not a line with no price on it: the step was ticked the
    // moment an assembly with no prices went on one roof plane, with the top bar
    // still saying "no figure" (J22A-6).
    let lined = snap.pricing.as_ref().is_some_and(|p| !p.elements.is_empty());
    let figure = |d: &Option<buildos_world::Derived>| d.as_ref().and_then(|d| d.value).is_some_and(|x| x > 0.0);
    let priced = snap.pricing.as_ref().is_some_and(|p| p.elements.iter().any(|e| figure(&e.detail) || figure(&e.allowance)));
    let unsure = snap.verify.questions.len();
    // The price is a control while a line waits for one (`clusters::price_cluster`): it opens the list of them.
    let waits = snap.estimate.as_ref().is_some_and(|e| !e.job_cost.left_out.is_empty()) || snap.pricing.as_ref().is_some_and(|p| p.not_priced.iter().any(|x| x.1 > 0));
    vec![
        Step { done: !snap.storeys.is_empty(), what: "Add level", how: "Press Levels, then Add level. Type its name, floor elevation, and floor-to-floor.".into(), control: "Add level" },
        Step {
            // Tracing is the usual way in, not the only one: walls drawn without a drawing count.
            // One brought in after the walls takes nothing back; its scale is asked for on the line by itself.
            done: scaled || walls,
            // Ticked with no drawing added, the step read as a thing done that was
            // not (J22B-47): it says what happened instead.
            what: if walls && !scaled { "Import a drawing (optional: walls are drawn)" } else { "Import a drawing and set its scale" },
            how: if snap.drawings.is_empty() { "In the job's menu press Import, then Drawing, and pick the drawing from the list (PDF, PNG or JPEG), or drop the file on this window.".into() } else { "Click Set scale, beside the next step, then click the two ends of one dimension on the drawing, and type the dimension.".into() },
            control: if snap.drawings.is_empty() { "Drawing" } else { "Set scale" },
        },
        Step {
            done: walls && house,
            what: "Draw the walls",
            how: if walls && !level_over { "The foundation is in. Press Levels, then Add level for the floor over it, then click Wall.".into() } else { "Click Wall in the bar at the bottom, or press 1. Type its thickness and height, then click each corner.".into() },
            control: if walls && !level_over { "Add level" } else { "Wall" },
        },
        Step {
            done: doors && windows,
            what: "Add doors and windows",
            how: match (doors, windows) {
                (true, false) => "A door is in; no window yet. Click Window, then click the place on a wall.".into(),
                (false, true) => "A window is in; no door yet. Click Door, then click the place on a wall.".into(),
                _ => "Click Door or Window, then click the place on a wall.".into(),
            },
            control: if doors { "Window" } else { "Door" },
        },
        Step { done: floors && rooms, what: "Add the floor and name the rooms", how: if floors { "Click Room, click inside a room, and type its name.".into() } else { "Click Floor, then anywhere on the level. Then Room, for each room.".into() }, control: if floors { "Room" } else { "Floor" } },
        Step { done: !snap.planes.is_empty(), what: "Add the roof", how: "Click Roof. Type its pitch and eave height, then click each corner of its outline and the first again.".into(), control: "Roof" },
        Step { done: services, what: "Run the ducts, pipes and wiring", how: "Click Duct, Pipe, Conduit or Cable, then click along its run. Equipment and Fixture stand where you click.".into(), control: "Duct" },
        Step { done: priced, what: PRICE_IT, how: if lined { "Click the price: it lists what is not priced. Type a unit cost there and it goes on every line of the item. Or send the yard its list: Export, Supplier report. When it comes back priced: Import, Price list.".into() } else { "In the job's menu, under Import, Sample assemblies gives the job a set to price with. Then click a wall or a roof plane, Assembly, and pick one; or Allowance for a price per SF. The sheet window shows the estimate.".into() }, control: if lined && waits { "Job price" } else if snap.not_priced_paths.is_empty() || snap.assemblies.is_empty() { "Sample assemblies" } else { "Assembly" } },
        Step { done: priced && unsure == 0, what: "Clear the VIF list", how: format!("{unsure} VIF. Open the VIF list in the Estimate window: sorted by cost impact. Click one, click a value marked Measure, and type what the tape or laser reads."), control: "VIF list" },
    ]
}

// ---------------------------------------------------------------- what the Job panel held, now the rows of the sheets (contract 240B1)

/// The levels rows, as the Job panel held them and as the sheet that holds them now draws them.
pub(crate) fn levels_block(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use crate::tools::{self, Tool};
    let _ = (&tools::start, Tool::Wall);
        if snap.storeys.len() > 1 {
            row(
                c,
                doc.show.storey.is_none(),
                "All levels".into(),
                |doc| {
                    // All of them: a level whose own switch had been put off comes
                    // back too. (It left only the foundation on: J24B-35.)
                    doc.show.storey = None;
                    doc.show.off_levels.clear();
                    doc.redraw();
                },
                |r| {
                    r.spawn((text(fonts, "All levels", 12.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
                },
            );
        }
        // From the top down, as a building section reads.
        let mut levels: Vec<&buildos_world::building::StoreyTotals> = snap.storeys.iter().collect();
        levels.sort_by(|a, b| b.elevation.unwrap_or(f64::MIN).total_cmp(&a.elevation.unwrap_or(f64::MIN)));
        for storey in levels {
            let path = storey.path.clone();
            row(
                c,
                doc.show.storey.as_deref() == Some(storey.path.as_str()),
                format!("Level {}", storey.name),
                move |doc| {
                    // The level is put on show, and selected: its elevation and its
                    // floor-to-floor are in the panel on the right, to be measured.
                    doc.show.storey = Some(path.clone());
                    doc.select(&path);
                    doc.redraw();
                },
                |r| {
                    r.spawn((theme::name(fonts, storey.name.clone(), 12.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
                    r.spawn(Node { flex_grow: 1.0, ..default() });
                    // Its own switch: what stands on it is drawn, or not.
                    let level = storey.path.clone();
                    // It reads on only if what stands on it is drawn: with another level
                    // on show alone, this one is not, whatever its own switch was left at
                    // (J20-8: the others still read on with nothing of them drawn).
                    let shown = !doc.show.off_levels.contains(&storey.path) && doc.show.storey.as_ref().is_none_or(|alone| *alone == storey.path);
                    r.spawn((text(fonts, storey.elevation.map(|e| units::feet_as_ft_in(e, 16)).unwrap_or("no elevation".into()), 11.5, Weight::Regular, if storey.elevation.is_some() { theme::ink_soft() } else { theme::red() }), Pickable::IGNORE));
                    switch_of(r, shown, format!("Show level {}", storey.name), move |doc| {
                        if doc.show.storey.as_ref().is_some_and(|alone| *alone != level) {
                            // Another level is on show alone: this one is switched on
                            // by bringing every level back, with this one among them.
                            doc.show.storey = None;
                            doc.show.off_levels.remove(&level);
                        } else if !doc.show.off_levels.remove(&level) {
                            doc.show.off_levels.insert(level.clone());
                        }
                        doc.redraw();
                    });
                },
            );
        }
        let adding = matches!(doc.entry, Some((Entry::Storey, _)));
        if adding {
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|f| {
                for (i, (label, like)) in [("Name", "Ground"), ("Elevation", "0 ft"), ("Floor-to-floor", "9 ft")].into_iter().enumerate() {
                    on_click(&mut form_field(f, fonts, doc, true, i, label, like, "", LEFT_W - 30.0), move |doc| {
                        if let Some((Entry::Storey, typed)) = doc.entry.clone() {
                            let mut values = doc.form.clone();
                            let at = doc.form_at;
                            values[at] = typed;
                            doc.open_form(Entry::Storey, values, i);
                        }
                    });
                }
                f.spawn(text(fonts, "Tab or Enter to the next. Enter on the last adds it. Esc cancels.", 11.0, Weight::Regular, theme::ink_faint()));
            });
        } else {
            c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }).with_children(|b| {
                on_click(&mut button(b, fonts, "Add level", "", false), |doc| {
                    doc.open_form(Entry::Storey, vec![String::new(); 3], 0);
                    doc.say(Tone::Done, "Add level: type its name, the elevation of its floor, and floor-to-floor.");
                });
            });
        }

}

/// What the Trim switch reads: the pieces the model lays, or, where it lays none, the openings cased by the each, whose casing is drawn all the same
/// (call 193, A). Nothing: the house has no trim and no switch (call 492).
pub(crate) fn trim_shown(snap: &Snapshot) -> usize {
    if snap.trim.pieces.is_empty() { snap.cased.len() } else { snap.trim.pieces.len() }
}

/// The layers this job has, with each one's switch as it reads: the building's (group 0) and the systems' (group 1). A layer a job has nothing of is
/// not offered (the conditions are those `show_block` draws its rows by). The Layers chip counts what is off from this.
pub(crate) fn layers_state(doc: &Doc, snap: &Snapshot) -> Vec<(&'static str, bool, u8)> {
    let mut out: Vec<(&'static str, bool, u8)> = Vec::new();
    if snap.drawn.iter().any(|p| matches!(p.kind, Kind::Footing | Kind::PadFooting)) || snap.storeys.iter().any(|s| s.elevation.is_some_and(|e| e < -0.5)) {
        out.push(("Ground", doc.show.ground, 0));
    }
    let finished = snap.dress.walls.values().filter(|d| d.cladding.is_some() || d.wainscot.is_some() || d.barrier).count() + snap.dress.base.len();
    if finished > 0 {
        out.push(("Finishes", doc.show.finishes, 0));
    }
    if trim_shown(snap) > 0 {
        out.push(("Trim", doc.show.trim, 0));
    }
    if snap.work.values().any(|w| *w == buildos_world::WorkStatus::Existing) {
        out.push(("Existing, shown pale", doc.show.existing, 0));
    }
    if snap.work.values().any(|w| *w == buildos_world::WorkStatus::Demolish) {
        out.push(("Demolition", doc.show.demolition, 0));
    }
    let framed = snap.dress.walls.values().filter(|d| d.framing.is_some()).count() + snap.frames.len() + snap.drawn.iter().filter(|p| matches!(p.kind, Kind::Beam | Kind::Post)).count();
    if framed > 0 {
        out.push(("Framing", doc.show.framing, 0));
    }
    for (i, d) in [Discipline::Architecture, Discipline::Mechanical, Discipline::Electrical, Discipline::Plumbing].into_iter().enumerate() {
        if i == 1 && !snap.planes.is_empty() {
            out.push(("Roof", doc.show.roof, 0));
        }
        if snap.counts.iter().find(|c| c.0 == d).map(|c| c.1).unwrap_or(0) > 0 {
            out.push((theme::discipline_name(d), doc.show.discipline(d), if i == 0 { 0 } else { 1 }));
        }
    }
    out
}

/// The show rows, as the Job panel held them and as the sheet that holds them now draws them.
pub(crate) fn show_block(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    fn group_head(c: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str) {
        c.spawn(Node { margin: UiRect { top: px(12.0), bottom: px(2.0), ..default() }, padding: UiRect::horizontal(px(6.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, label, 13.0, Weight::Semibold, theme::ink_soft()), Pickable::IGNORE));
    }
    use crate::tools::{self, Tool};
    let _ = (&tools::start, Tool::Wall);
        // What is on show comes straight after the levels, where it is seen on opening:
        // the switches are what the model is looked at with. What is brought in and
        // written out is used a few times a job and is below. (J19-2: on the whole house
        // the switches opened below the bottom of the panel.)
        // A trade's view, one click each (call 177): the buttons set the switches below.
        c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|b| {
            for trade in crate::trades::TRADES {
                let on = doc.trade.as_ref().is_some_and(|(t, set)| *t == trade && *set == doc.show);
                let mut e = button(b, fonts, trade, "", on);
                e.insert(Named { name: trade.to_string(), scrolls: true });
                e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>, snap: Res<Snapshot>| {
                    if press.button == PointerButton::Primary {
                        crate::trades::press(&mut doc, &snap, trade);
                    }
                });
            }
        });
        let layer = |c: &mut ChildSpawnerCommands, name: &str, key: &str, colour: Color, on: bool, count: Option<usize>, act: Box<dyn Fn(&mut Doc) + Send + Sync>| {
            // A switch says what it did (VISUAL.md A9; J22B-7: twelve switches pressed and
            // the line along the bottom read "Opened." through all of them).
            let mut said = format!("{name}: switched {}.", if on { "off" } else { "on" });
            // The house is seen through with Clashes (call 490): that is the line said.
            if name == "Clashes" && !on && !doc.show.ghost {
                said = crate::clashmarks::SEEN_THROUGH.to_string();
            }
            // The tags of the work inside a house wait for it to be seen through.
            if name == "Sizes" && !on && !see_in(doc) {
                said.push_str(" The work inside is tagged when the house is seen through (X) or its frame is shown.");
            }
            row_keyed(c, false, format!("Show {name}"), key, move |doc| {
                act(doc);
                doc.say(Tone::Done, said.clone());
            }, |r| {
                if colour.alpha() > 0.0 {
                    spot(r, colour);
                } else {
                    r.spawn((Node { width: px(9.0), flex_shrink: 0.0, ..default() }, Pickable::IGNORE));
                }
                // The key reads with the switch: what the layer is drawn as (call 161).
                let shown = if name == "Demolition" { "Demolition, shown red" } else { name };
                r.spawn((text(fonts, shown, 12.0, Weight::Medium, if on { theme::ink() } else { theme::ink_faint() }), Pickable::IGNORE));
                if let Some(count) = count {
                    r.spawn((text(fonts, count.to_string(), 11.0, Weight::Regular, theme::ink_faint()), Pickable::IGNORE));
                }
                r.spawn(Node { flex_grow: 1.0, ..default() });
                switch(r, on);
            });
        };
        group_head(c, fonts, "Building");
        // The ground has a switch where something is drawn under it: with it off the
        // footings and the foundation walls are seen.
        if snap.drawn.iter().any(|p| matches!(p.kind, Kind::Footing | Kind::PadFooting)) || snap.storeys.iter().any(|s| s.elevation.is_some_and(|e| e < -0.5)) {
            layer(c, "Ground", "", theme::yard(), doc.show.ground, None, Box::new(|doc| {
                doc.show.ground = !doc.show.ground;
                doc.redraw();
            }));
        }
        // The finish on the outside walls: off, it is taken off and the weather barrier
        // and the flashing under it are seen, where they are priced.
        // The base in a room goes off with the finishes too, so a job with base priced
        // and no wall finish still has the switch (J21-11).
        let finished = snap.dress.walls.values().filter(|d| d.cladding.is_some() || d.wainscot.is_some() || d.barrier).count() + snap.dress.base.len();
        if finished > 0 {
            layer(c, "Finishes", "", theme::finish_spot(), doc.show.finishes, Some(finished), Box::new(|doc| {
                doc.show.finishes = !doc.show.finishes;
                doc.redraw();
            }));
        }
        // The outside trim the estimate prices (call 184): fascia, soffit, corner boards and casing, each piece a
        // board where the model lays it. The count is the model's.
        if trim_shown(snap) > 0 {
            layer(c, "Trim", "", theme::trim_spot(), doc.show.trim, Some(trim_shown(snap)), Box::new(|doc| {
                doc.show.trim = !doc.show.trim;
                doc.redraw();
            }));
        }
        // What the work does, with its key (call 161): with anything marked, two rows say
        // what the pale and the red are. Existing work is drawn pale, in its own pattern;
        // what comes down is a faint red ghost where it stood, and off, the house is as
        // the work leaves it.
        let coming_down = snap.work.values().filter(|w| **w == buildos_world::WorkStatus::Demolish).count();
        let standing = snap.work.values().filter(|w| **w == buildos_world::WorkStatus::Existing).count();
        // "Existing, shown pale" is there only where something is marked existing, and the
        // demolition switch only where something comes down (call 169).
        if standing > 0 {
            layer(c, "Existing, shown pale", "", theme::ink_faint(), doc.show.existing, Some(standing), Box::new(|doc| {
                doc.show.existing = !doc.show.existing;
                doc.redraw();
            }));
        }
        if coming_down > 0 {
            layer(c, "Demolition", "", theme::ink_soft(), doc.show.demolition, Some(coming_down), Box::new(|doc| {
                doc.show.demolition = !doc.show.demolition;
                doc.redraw();
            }));
        }
        // The frame of each wall whose framing is priced: on, those walls are drawn as
        // their plates, studs and headers in place of their finished faces.
        // The walls' frames, each floor's joists and each roof plane's rafters, and the beams and
        // posts: the work that carries the building (call 177).
        let framed = snap.dress.walls.values().filter(|d| d.framing.is_some()).count() + snap.frames.len() + snap.drawn.iter().filter(|p| matches!(p.kind, Kind::Beam | Kind::Post)).count();
        if framed > 0 {
            layer(c, "Framing", "", theme::hex(0x8C7B6B), doc.show.framing, Some(framed), Box::new(|doc| {
                doc.show.framing = !doc.show.framing;
                doc.redraw();
            }));
        }
        // The architecture and the roof are the building's; the three trades that run through it are the systems'.
        for (i, d) in [Discipline::Architecture, Discipline::Mechanical, Discipline::Electrical, Discipline::Plumbing].into_iter().enumerate() {
            let count = snap.counts.iter().find(|c| c.0 == d).map(|c| c.1).unwrap_or(0);
            if i == 1 {
                if !snap.planes.is_empty() {
                    // It reads on only when the roof is drawn: with a level on show alone
                    // it is, only over the top level. Pressed then, it brings every level
                    // back with the roof on.
                    let top = snap.storeys.iter().max_by(|a, b| a.elevation.unwrap_or(f64::MIN).total_cmp(&b.elevation.unwrap_or(f64::MIN))).map(|s| s.path.clone());
                    let over = doc.show.storey.is_none() || doc.show.storey == top;
                    layer(c, "Roof", "", theme::roof_bare(), doc.show.roof && over, Some(snap.planes.len()), Box::new(move |doc| {
                        if over {
                            doc.show.roof = !doc.show.roof;
                        } else {
                            doc.show.storey = None;
                            doc.show.roof = true;
                        }
                        doc.redraw();
                    }));
                }
                group_head(c, fonts, "Systems");
            }
            // A job with nothing of a trade does not offer to show it.
            if count == 0 {
                continue;
            }
            layer(c, theme::discipline_name(d), "", theme::discipline_colour(d), doc.show.discipline(d), Some(count), Box::new(move |doc| {
                doc.show.toggle(d);
                doc.redraw();
            }));
        }
        systems_block(c, fonts, doc, snap);
        group_head(c, fonts, "On the model");
        layer(c, "See through", "X", Color::NONE, doc.show.ghost, None, Box::new(|doc| {
            doc.show.ghost = !doc.show.ghost;
            doc.redraw();
        }));
        layer(c, "Sizes", "", Color::NONE, doc.show.sizes, None, Box::new(|doc| {
            doc.show.sizes = !doc.show.sizes;
            doc.redraw();
        }));
        layer(c, "Known, Assumed, Unknown", "", Color::NONE, doc.show.certainty, None, Box::new(|doc| {
            doc.show.certainty = !doc.show.certainty;
            doc.redraw();
        }));
        // What the three colours are, and how much of what is drawn is in each, where
        // they are switched on: a house drawn all pale says "all of it Known" in words.
        if doc.show.certainty {
            let of = |status: Status| snap.drawn.iter().filter(|p| p.status == status).count() + snap.planes.iter().filter(|p| p.worst() == status).count();
            c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), padding: UiRect::new(px(22.0), px(8.0), px(0.0), px(4.0)), ..default() }, Pickable::IGNORE)).with_children(|l| {
                for (status, what) in [(Status::Known, "known"), (Status::Assumed, "assumed"), (Status::Unknown, "unknown")] {
                    l.spawn((Node { column_gap: px(6.0), align_items: AlignItems::Center, ..default() }, Pickable::IGNORE)).with_children(|r| {
                        spot(r, theme::certainty(status));
                        r.spawn((text(fonts, format!("{} drawn from what is {what}", of(status)), 11.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
                    });
                }
                // What is not Known is as often inside the house as on it: said, so a
                // house that is all pale outside is not read as all Known (J22B-9).
                if !doc.show.ghost && of(Status::Assumed) + of(Status::Unknown) > 0 {
                    l.spawn((text(fonts, "Some of it is inside: See through (X) shows it.", 11.0, Weight::Regular, theme::ink_faint()), Pickable::IGNORE));
                }
            });
        }
        let found = snap.clashes.as_ref().and_then(|c| c.as_ref().ok()).map(|c| c.in_the_same_space().len()).unwrap_or(0);
        if found > 0 {
            layer(c, "Clashes", "", Color::NONE, doc.show.clashes || crate::clashmarks::by_tab(doc), Some(found), Box::new(|doc| {
                crate::clashmarks::switch(doc);
            }));
            // What the two colours of mark mean, where the marks are switched on (J19-20).
            if doc.show.clashes || crate::clashmarks::by_tab(doc) {
                let sure = snap.clashes.as_ref().and_then(|c| c.as_ref().ok()).map(|c| c.in_the_same_space().iter().filter(|x| x.status == buildos_world::value::Status::Known).count()).unwrap_or(0);
                // Each on a line of its own: side by side, the second mark was left at
                // the end of the first line with its words below it.
                c.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), padding: UiRect::new(px(22.0), px(8.0), px(0.0), px(4.0)), ..default() }, Pickable::IGNORE)).with_children(|l| {
                    for (colour, n, what) in [(theme::clash(), sure, "Known"), (theme::clash_to_verify(), found - sure, "VIF")] {
                        if n > 0 {
                            l.spawn((Node { column_gap: px(6.0), align_items: AlignItems::Center, ..default() }, Pickable::IGNORE)).with_children(|r| {
                                spot(r, colour);
                                r.spawn((text(fonts, format!("{n} {what}"), 11.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
                            });
                        }
                    }
                });
            }
        }

}

/// The drawings rows, as the Job panel held them and as the sheet that holds them now draws them.
pub(crate) fn drawings_block(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, plans: &crate::plans::Plans) {
    use crate::tools::{self, Tool};
    let _ = (&tools::start, Tool::Wall);
        // The drawings laid under the level on show: what is traced over. Each says its
        // scale, or that it has none yet.
        let on_show: Vec<&crate::plans::Laid> = snap.drawings.iter().filter(|l| doc.show.storey.as_deref().is_none_or(|s| s == l.storey)).collect();
        for l in &on_show {
            let path = l.path.clone();
            let (said, ink) = if plans.is_reading(&l.path) {
                ("reading its page".to_string(), theme::ink_soft())
            } else if plans.faults.contains_key(&l.path) {
                ("its page cannot be shown".to_string(), theme::red())
            } else if plans.read.get(&l.path).is_some_and(|r| r.changed) {
                ("its file has changed since it was added".to_string(), theme::red())
            } else {
                // The scale in the colour of how sure it is, as every figure is.
                match l.scale_said() {
                    Some(said) => (said, theme::figure_ink(l.drawing.status())),
                    None => ("no scale yet".to_string(), theme::red()),
                }
            };
            row(c, doc.selected.as_deref() == Some(l.path.as_str()), format!("Drawing {}", l.name), move |doc| doc.select(&path), |r| {
                r.spawn((Node { flex_direction: FlexDirection::Column, min_width: px(0.0), flex_grow: 1.0, flex_basis: px(0.0), overflow: Overflow::clip(), ..default() }, Pickable::IGNORE)).with_children(|col| {
                    col.spawn((theme::name(fonts, l.name.clone(), 12.0, Weight::Medium, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
                    col.spawn((text(fonts, said.clone(), 11.0, Weight::Regular, ink), TextLayout::no_wrap(), Pickable::IGNORE));
                });
            });
        }
        // Set scale and Line up stand under the plans' rows, once, for the plan in hand: the one selected, else the first (they were beside the
        // Drawing button, which is a way of bringing a plan in and is in the Bring in sheet).
        if on_show.is_empty() {
            // A house built without a drawing is not asked for one (contract 490S point 15).
            let built = snap.drawings.is_empty() && snap.fabric.iter().any(|(_, el)| el.kind == Kind::Wall);
            let words = if built { "No drawing under this level." } else { "No drawing under this level. Import one (Job menu, Import)." };
            c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, words, 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
        } else {
            c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|b| {
                on_click(&mut button(b, fonts, "Set scale", "", doc.draw.tool == Some(Tool::Scale)), |doc| tools::start(doc, Tool::Scale));
                on_click(&mut button(b, fonts, "Line up", "", doc.draw.tool == Some(Tool::LineUp)), |doc| tools::start(doc, Tool::LineUp));
            });
        }

}

/// The files of a kind listed, to click one: from Import, and from the list of what is not priced.
pub(crate) fn ask_file(doc: &mut Doc, what: crate::model::Bring) {
    doc.browse = None;
    doc.open(Entry::BringIn(what), "");
    doc.say(Tone::Done, format!("{}: click the file in the list, or drop it on this window.", what.name()));
    set_goal(2, 0.0);
}

/// The systems rows, as the Job panel held them and as the sheet that holds them now draws them.
pub(crate) fn systems_block(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use crate::tools::{self, Tool};
    let _ = (&tools::start, Tool::Wall);
        // Each system has its own switch. They come after the drawings: a job with
        // eight systems pushed Drawing, the second step of a first job, below the
        // foot of the panel (J22B-29).
        if !snap.systems.is_empty() {
            for system in &snap.systems {
                let t = &system.takeoff;
                let path = t.path.clone();
                // What is on no system, or on one nobody has named, is listed too. It is
                // not a system and cannot be selected as one.
                let act = move |doc: &mut Doc| {
                    if !path.is_empty() {
                        doc.select(&path);
                    }
                };
                row(c, !t.path.is_empty() && doc.selected.as_deref() == Some(t.path.as_str()), format!("System {}", t.name), act, |r| {
                    swatch(r, if t.path.is_empty() { theme::figure_ink(t.flag) } else { theme::system_colour(&t.classification) });
                    // The name takes what room the row has and goes to a second line when
                    // it is long ("Domestic Cold Water" pushed its switch out of the panel).
                    r.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }, Pickable::IGNORE)).with_child((text(fonts, t.name.clone(), 12.0, Weight::Medium, if t.path.is_empty() { theme::figure_ink(t.flag) } else { theme::ink() }), Pickable::IGNORE));
                    r.spawn((text(fonts, total(&t.runs), 11.0, Weight::Regular, if t.runs.members == 0 { theme::ink_faint() } else { theme::figure_ink(t.runs.status) }), TextLayout::no_wrap(), Pickable::IGNORE));
                    // A system has a switch of its own: its runs and what is on it, drawn or not.
                    if !t.path.is_empty() {
                        let system = t.path.clone();
                        // It reads on only if its runs are drawn: with its trade
                        // switched off above they are not, whatever its own switch was
                        // left at (every system read on with Mechanical off and nothing
                        // of them drawn: J24B-37). Switched on then, it brings its
                        // trade back with it.
                        let trade = t.discipline;
                        let trade_on = doc.show.discipline(trade);
                        switch_of(r, trade_on && !doc.show.off_systems.contains(&t.path), format!("Show system {}", t.name), move |doc| {
                            if !doc.show.discipline(trade) {
                                doc.show.toggle(trade);
                                doc.show.off_systems.remove(&system);
                            } else if !doc.show.off_systems.remove(&system) {
                                doc.show.off_systems.insert(system.clone());
                            }
                            doc.redraw();
                        });
                    }
                });
            }
        }

}

/// A count of the tables, said where the tables are shown and never in the heading (call 473 point 5): what is assumed and what
/// has no figure, or nothing to say.
pub(crate) fn tables_said(whose: &str, (_, assumed, unknown): (usize, usize, usize)) -> Option<String> {
    (assumed + unknown > 0).then(|| format!("{whose}: {} assumed, {} unknown", view::figure(assumed as f64, 0), view::figure(unknown as f64, 0)))
}

/// The chest rows, as the Job panel held them and as the sheet that holds them now draws them.
pub(crate) fn chest_block(c: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use crate::tools::{self, Tool};
    let _ = (&tools::start, Tool::Wall);
        // The things to place that were made from makers' sheets: click one, then click
        // where it stands.
        // The job's library of things to place. A new one is added here by hand
        // (it could only come from a written library or a maker's sheet, and a library
        // kept like a database is one a row can be added to: J25A).
        if matches!(doc.entry, Some((Entry::NewItem, _))) {
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|f| {
                for (i, (label, like)) in [("Name", "Wall oven, 27 in"), ("Kind", "fixture or equipment"), ("Width", "27 in"), ("Depth", "24 in"), ("Height", "29 in")].into_iter().enumerate() {
                    on_click(&mut form_field(f, fonts, doc, true, i, label, like, "", LEFT_W - 30.0), move |doc| {
                        if let Some((Entry::NewItem, typed)) = doc.entry.clone() {
                            let mut values = doc.form.clone();
                            let at = doc.form_at;
                            values[at] = typed;
                            doc.open_form(Entry::NewItem, values, i);
                        }
                    });
                }
                f.spawn(text(fonts, "Tab or Enter to the next. Enter on the last adds it. Esc cancels.", 11.0, Weight::Regular, theme::ink_faint()));
            });
        } else {
            c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }).with_children(|b| {
                on_click(&mut button(b, fonts, "New item", "", false), |doc| {
                    doc.open_form(Entry::NewItem, vec![String::new(); 5], 0);
                    doc.say(Tone::Done, "New item: type its name, kind, width, depth and height. A kind is equipment, fixture or furnishing.");
                });
            });
        }
        // The tables' own count (call 473 point 5): the rows nothing of the job uses, which the heading leaves out.
        if let Some(said) = tables_said("Not in the job", snap.tables_tally) {
            c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, said, 11.0, Weight::Regular, theme::ink_soft()));
        }
        if !snap.items.is_empty() {
            let mut trade = None;
            for (path, name, kind, size, division) in &snap.items {
                // Trade by trade, each under its division's name.
                if trade != Some(*division) {
                    trade = Some(*division);
                    let said = buildos_world::Division::of_number(*division).map(|d| format!("{} {}", d.number(), d.title())).unwrap_or_else(|| "No trade said".to_string());
                    c.spawn(Node { padding: UiRect { left: px(6.0), right: px(6.0), top: px(5.0), bottom: px(1.0) }, flex_shrink: 0.0, ..default() }).with_child((text(fonts, said.clone(), 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap()));
                }
                let (item, called) = (path.clone(), name.clone());
                let in_hand = doc.placing.as_deref() == Some(path.as_str());
                row(c, in_hand, format!("Item {name}"), move |doc| {
                    if doc.bench.is_some() {
                        crate::tools::cant(doc, "take it in hand", "this is the bench, where nothing is placed. Back to the house (Esc) first. Change, on the right of its row, puts another item on the bench");
                        doc.touch();
                        return;
                    }
                    if doc.placing.as_deref() == Some(item.as_str()) {
                        doc.placing = None;
                        doc.say(Tone::Done, format!("{called} put away."));
                    } else {
                        doc.placing = Some(item.clone());
                        // A thing is set down on the plan or in 3D, whichever is on
                        // show: taking one in hand on plan threw the view to 3D without a
                        // word (J25A-2). Only a walk is left, by the one road every change
                        // of view takes (R21-16), to the plan or 3D it was entered from.
                        if doc.walk {
                            doc.go = Some((doc.plan, false));
                        }
                        doc.say(Tone::Done, format!("{called} in hand: click where one stands. Click it here again to put it away."));
                    }
                    doc.redraw();
                }, |r| {
                    spot(r, if *kind == Kind::Furnishing { theme::casework() } else if *kind == Kind::Equipment { theme::equipment() } else { theme::porcelain() });
                    r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_children(|t| {
                        t.spawn((text(fonts, name.clone(), 12.0, Weight::Medium, theme::ink()), Pickable::IGNORE));
                        t.spawn((text(fonts, format!("{}, {size}", kind.said()), 11.0, Weight::Regular, theme::ink_faint()), Pickable::IGNORE));
                    });
                    // The item itself, opened on the right to be changed: its sizes,
                    // its trade, what it is drawn as. (The row takes it in hand.)
                    let open = path.clone();
                    r.spawn((theme::rounded(Node { padding: UiRect::axes(px(7.0), px(2.0)), border: UiRect::all(px(1.0)), flex_shrink: 0.0, ..default() }, theme::SMALL_RADIUS), BackgroundColor(theme::control()), BorderColor::all(theme::control_edge()), Named { name: format!("Change item {name}"), scrolls: true }))
                        .with_child((text(fonts, "Change", 11.0, Weight::Medium, theme::ink_soft()), Pickable::IGNORE))
                        .observe(move |mut press: On<PointerClick>, mut doc: ResMut<Doc>| {
                            press.propagate(false);
                            if press.button == PointerButton::Primary {
                                doc.placing = None;
                                if doc.bench.is_some() {
                                    // On the bench, another item's Change puts that item on the bench.
                                    doc.bench_ask = Some(crate::bench::Ask::Enter(open.clone()));
                                    doc.touch();
                                } else {
                                    doc.select(&open);
                                    doc.redraw();
                                }
                            }
                        });
                });
            }
        } else {
            // An empty tool chest says how one is filled (call 281).
            c.spawn(Node { padding: UiRect::axes(px(6.0), px(4.0)), flex_shrink: 0.0, ..default() }).with_child((text(fonts, CHEST_EMPTY, 12.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
        }

}

/// What an empty tool chest says (call 281).
pub const CHEST_EMPTY: &str = "No items yet. Import the Sample catalog (Job menu, Import), or make one with New item.";

/// A tool's mark, drawn the way a plan draws the thing: a wall is a heavy line, a
/// window a line with its glass, a duct two lines. Twenty-four by eighteen.
pub(crate) fn mark(p: &mut ChildSpawnerCommands, what: &str, ink: Color) {
    // Drawn a third larger than the box it is laid in: a tool's picture was about 16 by 10 dots in a dock 66 high (call 257, finding 18).
    p.spawn((Node { width: px(24.0), height: px(18.0), flex_shrink: 0.0, ..default() }, UiTransform::from_scale(Vec2::splat(1.35)), Pickable::IGNORE)).with_children(|m| {
        let mut bar = |x: f32, y: f32, w: f32, h: f32| {
            m.spawn((Node { position_type: PositionType::Absolute, left: px(x), top: px(y), width: px(w), height: px(h), ..default() }, BackgroundColor(ink), Pickable::IGNORE));
        };
        match what {
            "Wall" => bar(2.0, 6.0, 20.0, 6.0),
            "Door" => {
                bar(2.0, 12.0, 6.0, 3.0);
                bar(16.0, 12.0, 6.0, 3.0);
                bar(8.0, 3.0, 1.5, 10.0);
            }
            "Conduit" => {
                bar(2.0, 6.5, 20.0, 1.5);
                bar(2.0, 10.0, 20.0, 1.5);
            }
            "Cable" => {
                bar(2.0, 8.0, 5.0, 2.0);
                bar(9.5, 8.0, 5.0, 2.0);
                bar(17.0, 8.0, 5.0, 2.0);
            }
            "Fitting" => {
                bar(5.0, 3.0, 3.0, 11.0);
                bar(5.0, 11.0, 14.0, 3.0);
            }
            "Move" => {
                bar(11.2, 2.0, 1.5, 14.0);
                bar(4.0, 8.2, 16.0, 1.5);
            }
            // A dashed line standing across the plan.
            "Room line" => {
                bar(11.2, 1.0, 1.5, 4.0);
                bar(11.2, 7.0, 1.5, 4.0);
                bar(11.2, 13.0, 1.5, 4.0);
            }
            // A run of boxes side by side.
            "Cabinets" => {
                bar(2.0, 5.0, 20.0, 1.5);
                bar(2.0, 15.0, 20.0, 1.5);
                bar(2.0, 5.0, 1.5, 11.5);
                bar(8.7, 5.0, 1.5, 11.5);
                bar(15.3, 5.0, 1.5, 11.5);
                bar(20.5, 5.0, 1.5, 11.5);
            }
            "Line up" => {
                bar(4.0, 3.0, 1.5, 12.0);
                bar(4.0, 13.5, 16.0, 1.5);
            }
            _ => {}
        }
        let mut frame = |x: f32, y: f32, w: f32, h: f32, round: f32, fill: Color| {
            m.spawn((Node { position_type: PositionType::Absolute, left: px(x), top: px(y), width: px(w), height: px(h), border: UiRect::all(px(1.5)), border_radius: BorderRadius::all(px(round)), ..default() }, BackgroundColor(fill), BorderColor::all(ink), Pickable::IGNORE));
        };
        match what {
            "Window" => frame(2.0, 6.0, 20.0, 6.0, 0.0, Color::NONE),
            "Floor" => frame(3.0, 3.0, 18.0, 12.0, 0.0, ink.with_alpha(0.22)),
            "Room" => frame(3.0, 3.0, 18.0, 12.0, 0.0, Color::NONE),
            "Duct" => frame(2.0, 5.0, 20.0, 8.0, 0.0, Color::NONE),
            "Pipe" => frame(16.0, 5.0, 8.0, 8.0, 4.0, Color::NONE),
            "Equipment" => frame(5.0, 2.0, 14.0, 14.0, 0.0, Color::NONE),
            "Fixture" => frame(6.0, 3.0, 12.0, 12.0, 6.0, Color::NONE),
            "Connect" => frame(15.0, 4.0, 7.0, 10.0, 0.0, Color::NONE),
            "Set scale" => frame(2.0, 6.0, 20.0, 6.0, 0.0, Color::NONE),
            _ => {}
        }
        let mut more = |x: f32, y: f32, w: f32, h: f32, turn: f32| {
            m.spawn((Node { position_type: PositionType::Absolute, left: px(x), top: px(y), width: px(w), height: px(h), ..default() }, UiTransform::from_rotation(Rot2::degrees(turn)), BackgroundColor(ink), Pickable::IGNORE));
        };
        match what {
            "Window" => more(2.0, 8.4, 20.0, 1.2, 0.0),
            "Room" => more(10.5, 7.5, 3.0, 3.0, 0.0),
            "Pipe" => more(2.0, 8.0, 14.0, 2.0, 0.0),
            "Equipment" => more(8.0, 5.5, 8.0, 1.5, 0.0),
            "Connect" => {
                more(3.0, 7.0, 4.0, 4.0, 0.0);
                more(7.0, 8.4, 8.0, 1.2, 0.0);
            }
            "Roof" => {
                more(1.5, 7.0, 12.5, 1.6, -32.0);
                more(10.0, 7.0, 12.5, 1.6, 32.0);
                more(2.0, 13.5, 20.0, 1.5, 0.0);
            }
            "Delete" => {
                more(4.0, 8.2, 16.0, 1.6, 45.0);
                more(4.0, 8.2, 16.0, 1.6, -45.0);
            }
            _ => {}
        }
    });
}

/// One tool of the dock: its mark and its word at 12, at least 56 by 52, the word whole with six dots clear each side. No outline and no fill at
/// rest; a wash under the pointer; in hand, the accent wash and a bar of two dots under the word. Its number key is held on it and said when the
/// pointer rests on it, not drawn (call 240, points 2 and 3).
pub(crate) fn tool_button<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, key: &str, on: bool, group: &'static str) -> EntityCommands<'a> {
    tool_button_as(p, fonts, label, label, key, on, group, false)
}

/// The same, drawn with the mark of another tool, and with a small arrowhead where it opens a flyout of tools above it: a group of tools shows the
/// tool last used from it (contract 240B1).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tool_button_as<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, mark_of: &str, key: &str, on: bool, group: &'static str, opens: bool) -> EntityCommands<'a> {
    tool_button_named(p, fonts, label, label, mark_of, key, on, group, opens)
}

/// The same, reading `label` on screen under another name on the map (the dock's opener reads "Tools" and is "More tools" on the map: call 278).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tool_button_named<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, name: &str, label: &str, mark_of: &str, key: &str, on: bool, group: &'static str, opens: bool) -> EntityCommands<'a> {
    let ink = if on { theme::accent() } else { theme::ink() };
    let rest = if on { theme::accent_glass() } else { Color::NONE };
    let mut e = p.spawn((
        Node { min_width: px(if opens { opening_width(label) } else { crate::screen::TOOL_MIN_W }), height: px(crate::screen::TOOL_H), padding: UiRect::horizontal(px(6.0)), border_radius: BorderRadius::all(px(theme::BUTTON_RADIUS)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, row_gap: px(4.0), flex_shrink: 0.0, ..default() },
        BackgroundColor(rest),
        theme::Washed,
        named(name),
        theme::ToolMark(group),
    ));
    if !key.is_empty() {
        e.insert(theme::Keyed(format!("{label} \u{b7} {key}")));
    }
    e.with_children(|b| {
        mark(b, mark_of, ink);
        b.spawn((theme::tool_text(fonts, label, ink), Pickable::IGNORE));
        if opens {
            // Beside its word, on the word's line, at its right (the box has room kept for it at both sides of the word).
            let half = label.chars().count() as f32 * 6.9 / 2.0;
            b.spawn(Node { position_type: PositionType::Absolute, left: percent(50.0), margin: UiRect { left: px(half + 6.0), ..default() }, bottom: px(13.0), width: px(8.0), height: px(8.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|c| crate::clusters::caret(c, true, ink));
        }
        if on {
            b.spawn((Node { position_type: PositionType::Absolute, left: px(10.0), right: px(10.0), bottom: px(3.0), height: px(2.0), border_radius: BorderRadius::all(px(1.0)), ..default() }, BackgroundColor(theme::accent()), Pickable::IGNORE));
        }
    });
    e
}

/// What a run's boxes could be, listed under the fields as they are typed (call 156, 161):
/// every box code the job's items have, the corner boxes apart, and the appliances it has,
/// each as it is typed (in square brackets); and one line of key.
/// The width of the card's left column: the longest heading ("Marks on the plan", in capitals) fits in it with room over.
const CARD_HEAD_W: f32 = 140.0;

/// The list is the head of the tool's own card (contract 490S point 2: one card).
fn boxes_rows(c: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    let corner = |c: &&String| c.starts_with("BLB") || c.starts_with("LS");
    let straight: Vec<&String> = snap.boxes.iter().filter(|c| !corner(c)).collect();
    let corners: Vec<&String> = snap.boxes.iter().filter(corner).collect();
    let appliances: Vec<String> = snap.items.iter().filter(|i| i.4 == 11).map(|i| format!("[{}]", i.1)).collect();
    c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), width: percent(100.0), flex_shrink: 0.0, ..default() }).with_children(|c| {
        let line = |c: &mut ChildSpawnerCommands, head: &str, body: String| {
            c.spawn(Node { column_gap: px(8.0), ..default() }).with_children(|r| {
                r.spawn(Node { width: px(CARD_HEAD_W), flex_shrink: 0.0, ..default() }).with_child((text(fonts, head, 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap()));
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, body, 11.0, Weight::Regular, theme::ink()));
            });
        };
        line(c, "Boxes", straight.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "));
        if !corners.is_empty() {
            line(c, "Corner boxes", corners.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" "));
        }
        if !appliances.is_empty() {
            line(c, "Appliances", format!("{}   (type one with its brackets)", appliances.join(" ")));
        }
        line(c, "Marks on the plan", "DW dishwasher \u{b7} REF refrigerator \u{b7} RNG range \u{b7} WASH washer \u{b7} DRY dryer; any other name is written as it is".to_string());
        line(c, "Key", "B base \u{b7} SB sink base \u{b7} DB drawer base \u{b7} W wall (width, then height) \u{b7} T tall \u{b7} F filler \u{b7} BLB blind corner \u{b7} LS turning corner \u{b7} the number is the width in inches".to_string());
    });
}

/// The panel of the tool in hand as it stood with all it has: which tool, the window's width in units and the step of lettering, and how tall it was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolPanel {
    pub tool: &'static str,
    pub width: f32,
    pub step: u8,
    pub tall: f32,
}

/// A card of the panel of the tool in hand (its fields, and over them what it can be typed from): their heights together are the panel's.
#[derive(Component)]
pub struct ToolPart;

/// The name on the map of the control that opens and shuts what the panel of the tool in hand folds away.
pub const TOOL_MORE: &str = "Tool more";

/// The tool whose panel stands: in hand, or its fields being typed.
fn panel_tool(doc: &Doc) -> Option<crate::tools::Tool> {
    match doc.entry {
        Some((Entry::Settings(tool), _)) => Some(tool),
        Some((Entry::Cabinets, _)) => Some(crate::tools::Tool::Cabinets),
        _ => doc.draw.tool,
    }
}

/// The panel in hand as it was measured, where it was measured as it would stand now.
fn tool_measured(doc: &Doc) -> Option<ToolPanel> {
    let tool = panel_tool(doc)?.name();
    doc.glass.tool_panel.filter(|m| m.tool == tool && (m.width - doc.fit.width).abs() <= 0.5 && m.step == doc.fit.shown())
}

/// The window's height in the panels' own units, once it is known.
fn units_high(doc: &Doc) -> Option<f32> {
    doc.fit.window.filter(|w| w.0 > 0.0 && doc.fit.width > 0.0).map(|w| w.1 * doc.fit.width / w.0)
}

/// Whether the panel of the tool in hand folds: with all it has it stood over more than a third of the window's height (contract 498S, point 2). Its
/// head and the fields typed first stand; the rest is one step away, under "More".
pub fn tool_folds(doc: &Doc) -> bool {
    matches!((tool_measured(doc), units_high(doc)), (Some(m), Some(high)) if m.tall > high / 3.0)
}

/// Whether it stands folded now: it folds, and "More" has not been pressed.
pub fn tool_folded(doc: &Doc) -> bool {
    tool_folds(doc) && !doc.glass.tool_more
}

/// A panel is not seen before it has been measured, on a window low enough for one to fold: it would stand for a frame and fold in the next.
fn tool_seen(doc: &Doc) -> Visibility {
    if tool_measured(doc).is_none() && units_high(doc).is_some_and(|h| h < 800.0) { Visibility::Hidden } else { Visibility::Inherited }
}

/// The controls the panel in hand holds under "More" while it is folded: the map's `way` rows.
pub fn tool_ways(doc: &Doc) -> Vec<(String, String)> {
    use crate::tools::Tool;
    let Some(tool) = panel_tool(doc).filter(|_| tool_folded(doc) && strip_stands(doc)) else { return Vec::new() };
    let mut names: Vec<&str> = match tool {
        Tool::Wall => vec!["Centerline", "Face"],
        Tool::Door => vec![theme::FLIP_HINGE, theme::FLIP_SWING],
        Tool::Cabinets => vec!["Countertop"],
        _ => Vec::new(),
    };
    if tool.priced_on_card() {
        names.push("Priced as");
    }
    names.into_iter().map(|n| (n.to_string(), TOOL_MORE.to_string())).collect()
}

/// Measures the panel of the tool in hand as it stands with all it has; its "More" is shut again when the tool is put down or changed.
pub fn measure_tool_panel(mut doc: ResMut<Doc>, parts: Query<&ComputedNode, With<ToolPart>>) {
    let Some(tool) = panel_tool(&doc).map(|t| t.name()) else {
        if doc.glass.tool_panel.is_some() || doc.glass.tool_more {
            doc.glass.tool_panel = None;
            doc.glass.tool_more = false;
        }
        return;
    };
    let mut tall = -8.0;
    for node in &parts {
        // A card just spawned has no size yet: that is not a height.
        if node.size.y <= 0.0 {
            return;
        }
        tall += node.size.y * node.inverse_scale_factor + 8.0;
    }
    if tall <= 0.0 || tool_folded(&doc) {
        return;
    }
    let now = ToolPanel { tool, width: doc.fit.width, step: doc.fit.shown(), tall };
    if tool_measured(&doc).is_none_or(|was| (was.tall - tall).abs() > 0.5) {
        if doc.glass.tool_panel.is_none_or(|was| was.tool != tool) {
            doc.glass.tool_more = false;
        }
        doc.glass.tool_panel = Some(now);
        doc.touch();
    }
}

/// With Cabinets in hand and no boxes in the job: what is missing, and the one step that mends it (contract 490S point 1).
fn no_boxes_card(p: &mut ChildSpawnerCommands, fonts: &Fonts) {
    p.spawn((glass_card(Node { align_items: AlignItems::Center, column_gap: px(12.0), row_gap: px(6.0), flex_wrap: FlexWrap::Wrap, padding: UiRect::axes(px(14.0), px(6.0)), min_height: px(46.0), min_width: px(0.0), max_width: percent(100.0), ..default() }), theme::named("Cabinets card"))).with_children(|c| {
        c.spawn((text(fonts, "No cabinet boxes in this job.", 13.0, Weight::Semibold, theme::ink()), Pickable::IGNORE));
        let mut e = button(c, fonts, "Sample catalog", "", true);
        e.insert(Named { name: "Import sample catalog".to_string(), scrolls: false });
        on_click(&mut e, |doc| crate::bring::starter_items(doc));
        c.spawn((text(fonts, "Imports them. Esc cancels.", 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
    });
}

/// Along the bottom of the model, two lines (call 283, piece C). Above, one column from the left: the message (or the control that brings the last
/// one back), where the pointer is, and the card of the tool in hand, on a line of its own the width of the window. Below, one row, where they
/// stood before: the tools at the left, each as small as what it holds, and the view's cluster at the right. The tools do not move for a selection,
/// a message, typing or a tool taken in hand: the foot is made upward from the window's edge.
pub(crate) fn bottom_stack(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, tools_on: bool) {
    // The lower row stands on the foot by itself and the upper column is kept its height above it: in one column with the card, a card whose height is
    // not whole dots moved the tools by one when it came (cardw K5, contract 498S).
    let under = if tools_on { dock_box(doc.fit.shown()) } else { crate::clusters::CLUSTER_H };
    p.spawn((Node { position_type: PositionType::Absolute, left: px(crate::clusters::MARGIN), right: px(crate::clusters::MARGIN), bottom: px(crate::clusters::MARGIN), padding: UiRect::bottom(px(under + 8.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, row_gap: px(8.0), ..default() }, Pickable::IGNORE)).with_children(|foot| {
        toast(foot, fonts, doc);
        pointer_chip(foot, fonts, doc);
        if tools_on {
            build_bar(foot, fonts, doc, snap, true);
        }
        foot.spawn((Node { position_type: PositionType::Absolute, left: px(0.0), right: px(0.0), bottom: px(0.0), flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, column_gap: px(12.0), ..default() }, Pickable::IGNORE)).with_children(|row| {
            row.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, flex_shrink: 1.0, min_width: px(0.0), max_width: percent(100.0), ..default() }, Pickable::IGNORE)).with_children(|stack| {
                if tools_on {
                    build_bar(stack, fonts, doc, snap, false);
                }
            });
            row.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), ..default() }, Pickable::IGNORE));
            crate::clusters::view_cluster(row, fonts, doc, snap);
        });
    });
}

/// What was said: the card while it is up, and the control that brings it back when it has gone (call 240, point 7; call 255, point 1). Both are
/// spawned whenever there is a message; which shows is set in place by `message_display`.
fn toast(stack: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    if !message_exists(doc) {
        return;
    }
    message_card(stack, fonts, doc);
    // One line, and the rest under More (contract 473M point 3).
    let said = strip_lines(doc);
    let more = !said_split(&doc.message).1.is_empty();
    let mut last = stack.spawn((glass_card(Node { display: if message_card_up(doc) || said_aside(doc) { Display::None } else { Display::Flex }, flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, min_height: px(28.0), padding: UiRect::axes(px(12.0), px(4.0)), align_items: AlignItems::FlexStart, overflow: Overflow::clip(), flex_shrink: 1.0, min_width: px(0.0), max_width: px(strip_room(doc)), margin: UiRect::left(px(said_inset(doc))), ..default() }), named("Last message"), theme::Washed, theme::LastMessage));
    // The same look as the card: the round mark of its tone, then the words (call 267, point 6).
    let ink = match doc.tone {
        Tone::Refused => theme::red(),
        Tone::Done => theme::ink(),
        Tone::Ask => theme::accent(),
        Tone::Warned => theme::amber(),
    };
    last.with_children(|c| {
        c.spawn((Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }, Pickable::IGNORE)).with_children(|r| {
            r.spawn((Node { width: px(10.0), height: px(10.0), flex_shrink: 0.0, border_radius: BorderRadius::all(px(5.0)), ..default() }, BackgroundColor(ink), Pickable::IGNORE));
            r.spawn((Node { flex_direction: FlexDirection::Column, ..default() }, Pickable::IGNORE)).with_children(|l| {
                for line in said {
                    l.spawn((text(fonts, line, 13.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                }
            });
            if more {
                r.spawn((Node { flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_child((text(fonts, "More", 13.0, Weight::Medium, theme::accent()), TextLayout::no_wrap(), Pickable::IGNORE));
            }
        });
    });
    // Pressed, the card comes back with the whole of it.
    on_click(&mut last, move |doc| {
        doc.card_away = false;
        doc.card_more = more;
        doc.touch();
    });
}

/// The chip that reads the pointer stands while it has a place to read and no sheet of the job's menu is over the model.
pub fn chip_stands(doc: &Doc) -> bool {
    doc.pointer.is_some() && !job_sheet_open(doc)
}

/// Where the pointer is on the model, in a small chip over the tools' left, while a tool is in hand or the plan is looked at.
fn pointer_chip(stack: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    if !(doc.plan || doc.draw.tool.is_some() || doc.bench.is_some() || doc.walk) {
        return;
    }
    // It stands only with a place to say: a chip that says only "Plan" is a bar with nothing in it (call 264, point 8).
    stack.spawn((glass_card(Node { display: if chip_stands(doc) { Display::Flex } else { Display::None }, align_self: AlignSelf::FlexStart, height: px(28.0), padding: UiRect::horizontal(px(12.0)), align_items: AlignItems::Center, column_gap: px(9.0), flex_shrink: 0.0, ..default() }), PointerChip)).with_children(|bar| {
        bar.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, if doc.bench.is_some() { "Bench" } else if doc.walk { "On foot" } else if doc.plan { "Plan" } else { "3D" }, 11.0, Weight::Medium, theme::ink_soft()), Pickable::IGNORE));
        // A width of its own, so that the chip does not slide as the pointer comes onto the model and leaves it; wider where its words are.
        bar.spawn(Node { flex_shrink: 0.0, min_width: px(250.0), ..default() }).with_child((text(fonts, "", 11.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), PointerText, Pickable::IGNORE));
    });
}

/// The list the card's "Priced as" opens (call 378 points 3 and 4): the job's assemblies that go on what the tool draws, by
/// name, each with its count of line items at its right, and "Not priced". A pick is kept for the tool (`tools::card_priced_as`);
/// the type is the model's to find or make when the thing is drawn.
fn priced_card_list(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot, tool: crate::tools::Tool) {
    use crate::tools::Tool;
    let kind = match tool {
        Tool::Wall => Kind::Wall,
        Tool::Door => Kind::Door,
        Tool::Window => Kind::Window,
        _ => Kind::Floor,
    };
    let mut goes: Vec<(String, usize)> = snap.assemblies.iter().filter(|a| a.1.contains(&kind)).map(|a| (a.0.clone(), a.2)).collect();
    goes.sort();
    let reads = snap.card_priced.clone();
    p.spawn((Node { align_self: AlignSelf::Stretch, ..default() }, Pickable::IGNORE)).with_children(|line| {
        line.spawn(glass_card(Node { flex_direction: FlexDirection::Column, width: px(440.0), flex_shrink: 1.0, padding: UiRect::axes(px(8.0), px(8.0)), row_gap: px(1.0), ..default() })).with_children(|c| {
            let mut choices: Vec<(String, Option<String>, Option<usize>)> = goes.into_iter().map(|(a, n)| (format!("Priced as {a}"), Some(a), Some(n))).collect();
            choices.push(("Not priced".to_string(), None, None));
            for (name, pick, lines) in choices {
                let mine = reads.as_ref() == Some(&pick);
                let shown = pick.clone().unwrap_or_else(|| "Not priced".to_string());
                row(c, mine, name, move |doc| crate::tools::card_priced_as(doc, tool, pick.clone()), |r| {
                    r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child((text(fonts, shown, 12.0, if mine { Weight::Semibold } else { Weight::Regular }, theme::ink()), TextLayout::no_wrap()));
                    if let Some(n) = lines {
                        r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, view::so_many(n, "line item"), 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                    }
                });
            }
        });
    });
}

/// `above`: what stands on the foot's upper line (call 283, piece C): what the tool in hand asks (its fields, each typed into where it stands) and
/// what to do with it, on a card of its own the width of the window, and a group's list of tools, opening upward over the dock. Else the dock:
/// every tool, in three groups, on one line.
pub(crate) fn build_bar(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, above: bool) {
    use crate::tools::{self, Tool};
    let typing = match doc.entry {
        Some((Entry::Settings(tool), _)) => Some(tool),
        _ => None,
    };
    let in_hand = typing.or(doc.draw.tool);
    let open = crate::clusters::open_menu(doc);
    if above {
        let one = one_card(doc);
        if one == Some(Stands::NoBoxes) {
            no_boxes_card(p, fonts);
        }
        // One card at a time: the tool's gives way to the one that says what is missing, and to a message opened over it.
        let gives_way = matches!(one, Some(Stands::NoBoxes | Stands::Message));
        // On a small window what is over the fields typed first is folded away under "More" (contract 498S, point 2).
        let folded = tool_folded(doc);
        // The boxes a run can be made of, and their key, at the head of the card while Cabinets is in hand.
        let listed = !folded && !snap.boxes.is_empty() && (doc.draw.tool == Some(Tool::Cabinets) || matches!(doc.entry, Some((Entry::Cabinets, _))));
        let faced = doc.draw.faced.as_ref().is_some_and(|run| !run.centre && run.seen.iter().any(|s| matches!(s, crate::plans::Seen::Face { .. } | crate::plans::Seen::Line)) && crate::tools::run_stands_any(snap, run));
        // The card's "Priced as" list, over the card (call 378).
        if let Some(tool) = in_hand.filter(|t| t.priced_on_card() && doc.draw.pricing_open && !gives_way) {
            priced_card_list(p, fonts, snap, tool);
        }
        if (in_hand.is_some() || faced) && !gives_way {
            // The card is as wide as its parts ask, to the window less its margins and to 980 at most; parts that do not fit on one line go down a
            // line whole (call 283, piece C). Its line is the width of the window, so that it is the room, not the dock, that sets how wide it can be.
            // Its least width is none (call 406): the layout takes a card's least width as its parts all on one line, so with "Priced as" the Wall
            // card stood wider than the window; let it be as narrow as its line and its parts go down a line whole instead.
            p.spawn((Node { align_self: AlignSelf::Stretch, ..default() }, Pickable::IGNORE)).with_children(|line| {
                let mut card = line.spawn((glass_card(Node { min_height: px(46.0), min_width: px(0.0), max_width: px(if listed { 1100.0 } else { 980.0 }), flex_shrink: 1.0, padding: UiRect::axes(px(14.0), px(6.0)), align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, column_gap: px(12.0), row_gap: px(6.0), overflow: Overflow::clip(), ..default() }), ToolPart, tool_seen(doc)));
                if listed {
                    card.insert(theme::named("Cabinets card"));
                }
                card.with_children(|strip| {
                    if listed {
                        boxes_rows(strip, fonts, snap);
                    }
                    let Some(tool) = typing.or(doc.draw.tool) else {
                        // The walls last laid by a scan's face can still be turned to the other side with the tool put
                        // down, while they stand as they were laid (call 193, D).
                        if doc.draw.faced.as_ref().is_some_and(|run| !run.centre && run.seen.iter().any(|s| matches!(s, crate::plans::Seen::Face { .. } | crate::plans::Seen::Line)) && crate::tools::run_stands_any(snap, run)) {
                            strip.spawn((text(fonts, "The walls just laid by Face", 12.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap()));
                            on_click(&mut button(strip, fonts, "Other side", "", false), |doc| crate::tools::other_side(doc));
                        }
                        return;
                    };
                    strip.spawn((text(fonts, tool.name(), 13.0, Weight::Semibold, theme::accent()), TextLayout::no_wrap()));
                    let set = doc.draw.settings.get(tool.name());
                    for (i, (label, like)) in tool.fields().iter().enumerate() {
                        let rest = set.and_then(|s| s.get(i)).cloned().unwrap_or_default();
                        // A field is as wide as its example (call 290, point 4): a size 120, a system 180. A door's are 84, so that its card with the two that turn
                        // it keeps to one line (cardw K7, contract 498S).
                        let width = if *label == "System" { 180.0 } else if label.starts_with("What") { 170.0 } else if label.starts_with("Size") { 120.0 } else if tool == Tool::Door { 84.0 } else { 96.0 };
                        on_click(&mut form_field(strip, fonts, doc, typing.is_some(), i, label, like, &rest, width), move |doc| {
                            // What is typed so far stays; the caret moves to the field clicked.
                            let values = match doc.entry.clone() {
                                Some((Entry::Settings(t), typed)) if t == tool => {
                                    let mut values = doc.form.clone();
                                    let at = doc.form_at;
                                    values[at] = typed;
                                    values
                                }
                                _ => doc.draw.settings.get(tool.name()).cloned().unwrap_or_else(|| vec![String::new(); tool.takes()]),
                            };
                            doc.open_form(Entry::Settings(tool), values, i);
                        });
                    }
                    // How a wall is set to the line clicked (call 190): by its face to begin with, and by its center
                    // where it is drawn inside a closed outline (call 487); which side the face is on is said. After
                    // walls were laid by a face, "Other side" lays them on the other.
                    if tool == Tool::Wall && !folded {
                        let ahead = doc.draw.ahead.as_ref();
                        let by_face = doc.draw.face_choice.unwrap_or_else(|| ahead.is_none_or(|a| a.by_face));
                        strip.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_shrink: 0.0, ..default() }).with_children(|c| {
                            c.spawn((text(fonts, "Set by", 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                            c.spawn(Node { column_gap: px(4.0), ..default() }).with_children(|b| {
                                on_click(&mut button(b, fonts, "Centerline", "", !by_face), |doc| crate::tools::set_by(doc, false));
                                on_click(&mut button(b, fonts, "Face", "", by_face), |doc| crate::tools::set_by(doc, true));
                                if doc.draw.faced.as_ref().is_some_and(|run| !run.centre && run.seen.iter().any(|s| matches!(s, crate::plans::Seen::Face { .. } | crate::plans::Seen::Line))) {
                                    on_click(&mut button(b, fonts, "Other side", "", false), |doc| crate::tools::other_side(doc));
                                }
                                if let Some(side) = ahead.and_then(|a| a.side.clone()).filter(|_| by_face) {
                                    b.spawn((text(fonts, side, 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Node { align_self: AlignSelf::Center, ..default() }, Pickable::IGNORE));
                                }
                            });
                        });
                    }
                    // The door in hand is turned here before it is set (contract 485O); it is seen turned where it stands at the pointer.
                    if tool == Tool::Door && !folded {
                        strip.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_shrink: 0.0, ..default() }).with_children(|c| {
                            c.spawn((text(fonts, theme::FLIP, 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                            c.spawn(Node { column_gap: px(4.0), ..default() }).with_children(|b| {
                                // Said once over the two, "Flip": with the word on each the card had no room for its hint beside them (cardw K7,
                                // contract 498S). Each keeps its whole name on the map.
                                for (which, (word, name)) in [(theme::HINGE, theme::FLIP_HINGE), (theme::SWING, theme::FLIP_SWING)].into_iter().enumerate() {
                                    let mut turn = button(b, fonts, word, "", doc.draw.door_flips[which]);
                                    turn.insert(theme::named(name));
                                    on_click(&mut turn, move |doc| crate::tools::flip_ahead(doc, which));
                                }
                            });
                        });
                    }
                    // What it draws is priced as (call 378), a field as the others are (call 381, the judge's C1): its
                    // name above, and under it what the card reads, an assembly's name or "Not priced", in a box that
                    // opens the list over the card. A long name is cut at the box's edge; the list has it whole.
                    if tool.priced_on_card() && !folded {
                        strip.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_shrink: 0.0, ..default() }).with_children(|c| {
                            c.spawn((text(fonts, "Priced as", 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                            let open = doc.draw.pricing_open;
                            let (said, ink) = match &snap.card_priced {
                                Some(Some(a)) => (a.clone(), theme::ink()),
                                _ => ("Not priced".to_string(), theme::ink_soft()),
                            };
                            let mut field = c.spawn((
                                theme::rounded(Node { align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, column_gap: px(8.0), padding: UiRect::axes(px(8.0), px(4.0)), border: UiRect::all(px(1.0)), min_height: px(26.0), width: px(230.0), flex_shrink: 0.0, ..default() }, theme::BUTTON_RADIUS),
                                BackgroundColor(if open { theme::accent_glass() } else { theme::control() }),
                                BorderColor::all(if open { theme::accent() } else { theme::control_edge() }),
                                theme::named("Priced as"),
                                theme::Washed,
                            ));
                            field.with_children(|b| {
                                b.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), overflow: Overflow::clip(), ..default() }).with_child((text(fonts, said, 13.0, Weight::Medium, ink), TextLayout::no_wrap(), Pickable::IGNORE));
                                crate::clusters::caret(b, true, theme::ink_soft());
                            });
                            on_click(&mut field, |doc| {
                                doc.draw.pricing_open = !doc.draw.pricing_open;
                                doc.touch();
                            });
                        });
                    }
                    // A run of cabinet boxes (call 156): where along the wall it starts and the boxes'
                    // codes, typed side by side; and the switch for the countertop over them.
                    if tool == Tool::Cabinets {
                        if matches!(doc.entry, Some((Entry::Cabinets, _))) {
                            for (i, (label, like, width)) in [("Starts at", "1 ft", 96.0), ("Boxes", "B18 SB36 B24", 250.0)].into_iter().enumerate() {
                                on_click(&mut form_field(strip, fonts, doc, true, i, label, like, "", width), move |doc| {
                                    let values = match doc.entry.clone() {
                                        Some((Entry::Cabinets, typed)) => {
                                            let mut values = doc.form.clone();
                                            let at = doc.form_at;
                                            values[at] = typed;
                                            values
                                        }
                                        _ => vec![String::new(); 2],
                                    };
                                    doc.open_form(Entry::Cabinets, values, i);
                                });
                            }
                        }
                        if !folded {
                        strip.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_shrink: 0.0, ..default() }).with_children(|c| {
                            c.spawn((text(fonts, "Countertop", 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                            switch_at(c, !doc.draw.without_top, "Countertop".to_string(), false, |doc| {
                                doc.draw.without_top = !doc.draw.without_top;
                                doc.touch();
                            });
                        });
                        }
                    }
                    // What is typed at the pointer while drawing: a length, a dimension, a name.
                    if let Some((field @ (Entry::Length | Entry::Distance | Entry::Room), typed)) = &doc.entry {
                        let (label, width) = match field {
                            Entry::Length => (if tool == Tool::Move { "How far" } else { "Length" }, 110.0),
                            Entry::Distance => ("Dimension", 110.0),
                            _ => ("Room name", 170.0),
                        };
                        theme::field(strip, fonts, label, typed, "", 1, width);
                    }
                    // Room line is a choice in Room's fields: it parts two rooms where no wall stands (it keeps its name and its key).
                    if matches!(tool, Tool::Room | Tool::RoomLine) {
                        on_click(&mut button(strip, fonts, "Room line", "", tool == Tool::RoomLine), |doc| tools::start(doc, Tool::RoomLine));
                    }
                    if tool_folds(doc) {
                        let mut more = button(strip, fonts, if folded { "More" } else { "Less" }, "", false);
                        more.insert(theme::named(TOOL_MORE));
                        on_click(&mut more, |doc| {
                            doc.glass.tool_more = !doc.glass.tool_more;
                            doc.touch();
                        });
                    }
                    let hint = match &doc.entry {
                        Some((Entry::Settings(_), _)) => "Tab to the next. Enter, then click on the plan. Esc cancels.".to_string(),
                        Some((Entry::Length, _)) => "Toward the pointer, like 24 ft or 12' 6\". Enter sets it.".to_string(),
                        Some((Entry::Distance, _)) => "As the drawing says it, like 41' 3\" or 30 ft. Enter sets it.".to_string(),
                        Some((Entry::Room, _)) => "Like Kitchen. Enter adds the room.".to_string(),
                        Some((Entry::Cabinets, _)) => "A box by its code, an appliance by its name in square brackets. Enter sets the run. Esc cancels.".to_string(),
                        _ => tool.how().to_string(),
                    };
                    // The hint breaks its words beside the other parts, but is never narrower than 240 units, or than its words on one line where they
                    // are less: with less left beside them it goes down a line and takes the card's width (call 283, piece C). Its least width is held
                    // by a copy of its words on one line, out of sight and of no height, that is no wider than 240.
                    strip.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, flex_basis: px(0.0), ..default() }).with_children(|h| {
                        h.spawn(text(fonts, hint.clone(), 13.0, Weight::Regular, theme::ink_soft()));
                        h.spawn((Node { max_width: px(240.0), height: px(0.0), overflow: Overflow::clip(), ..default() }, Visibility::Hidden, Pickable::IGNORE)).with_child((text(fonts, hint, 13.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
                    });
                });
            });
        }
        // A group's list of tools, opening upward over the dock (contract 240B1).
        if matches!(open, Some(crate::clusters::Menu::Cabinets | crate::clusters::Menu::Systems | crate::clusters::Menu::More)) {
            crate::clusters::flyout(p, fonts, doc, open.unwrap_or(crate::clusters::Menu::More));
        }
        return;
    }
    // Every tool, in two levels (contract 240B1): the six of a first takeoff by name, then "Cabinets and items" and "Systems", each opening upward
    // and showing the tool last used from it, then Move and Delete. On a job with nothing drawn there are the six and one "More tools"; the rest
    // comes with the first thing drawn.
    // One line, always (call 264, point 1): what the room does not hold stands in "More tools", which opens upward over the dock.
    let plan = dock_plan(doc);
    p.spawn(glass_card(Node { height: px(dock_box(doc.fit.shown())), padding: UiRect::axes(px(crate::screen::DOCK_PAD_X), px(crate::screen::DOCK_PAD_Y)), column_gap: px(crate::screen::GROUP_GAP), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() })).with_children(|dock| {
        let group = |row: &mut ChildSpawnerCommands, build: &dyn Fn(&mut ChildSpawnerCommands)| {
            row.spawn(Node { column_gap: px(crate::screen::TOOL_GAP), flex_shrink: 0.0, ..default() }).with_children(|r| build(r));
        };
        let hairline = |row: &mut ChildSpawnerCommands| {
            row.spawn((Node { width: px(1.0), height: px(28.0), margin: UiRect::horizontal(px(-8.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::glass_rule()), Pickable::IGNORE));
        };
        if plan.building > 0 {
            group(dock, &|r| {
                for tool in BUILDING_SIX[..plan.building].iter().copied() {
                    // Room line is a choice in Room's fields; the strip says which of the two is in hand, and Room's button is lit for either.
                    let on = in_hand == Some(tool) || (tool == Tool::Room && in_hand == Some(Tool::RoomLine));
                    on_click(&mut tool_button(r, fonts, tool.name(), tool.key(), on, "Building"), move |doc| tools::start(doc, tool));
                }
            });
            hairline(dock);
        }
        if plan.groups_stand {
            group(dock, &|r| {
                use crate::clusters::Menu;
                let (items, systems) = (crate::clusters::ITEMS, crate::clusters::SYSTEMS);
                let last_items = doc.glass.last_items.unwrap_or(Tool::Cabinets);
                let last_systems = doc.glass.last_systems.unwrap_or(Tool::Run(Kind::Duct));
                let on_items = in_hand.is_some_and(|t| items.contains(&t)) || open == Some(Menu::Cabinets);
                let on_systems = in_hand.is_some_and(|t| systems.contains(&t)) || open == Some(Menu::Systems);
                on_click(&mut tool_button_as(r, fonts, "Cabinets and items", last_items.name(), "", on_items, "More", true), |doc| crate::clusters::toggle(doc, Menu::Cabinets));
                on_click(&mut tool_button_as(r, fonts, "Systems", last_systems.name(), "", on_systems, "More", true), |doc| crate::clusters::toggle(doc, Menu::Systems));
            });
        } else {
            group(dock, &|r| {
                let folded = &BUILDING_SIX[plan.building..];
                let on = open == Some(crate::clusters::Menu::More) || in_hand.is_some_and(|t| crate::clusters::ITEMS.contains(&t) || crate::clusters::SYSTEMS.contains(&t) || folded.contains(&t));
                on_click(&mut tool_button_named(r, fonts, "More tools", opener_word(plan), "Cabinets", "", on, "More", true), |doc| crate::clusters::toggle(doc, crate::clusters::Menu::More));
            });
        }
        if plan.edit {
            hairline(dock);
            group(dock, &|r| {
                on_click(&mut tool_button(r, fonts, "Move", "", in_hand == Some(Tool::Move) && !doc.glass.copying, "Edit"), move |doc| {
                    doc.glass.copying = false;
                    tools::start(doc, Tool::Move);
                });
                on_click(&mut tool_button(r, fonts, "Delete", "Del", false, "Edit"), |doc| doc.press(KeyCode::Delete));
            });
        }
    });
}

/// A label's tag: flat, hairline edge, and nothing in it takes the pointer, so a click
/// on a label still lands on the model under it.
pub(crate) fn pill(p: &mut ChildSpawnerCommands, label: Label, selected: bool, build: impl FnOnce(&mut ChildSpawnerCommands)) -> Entity {
    pill_sized(p, label, 0.0, selected, build)
}

/// A pill whose thing is `feet` across: it is written over the thing only while the thing is a fit size on the screen
/// (`Detail`). 0: no rule, as before.
fn pill_sized(p: &mut ChildSpawnerCommands, label: Label, feet: f32, selected: bool, build: impl FnOnce(&mut ChildSpawnerCommands)) -> Entity {
    let mut e = p.spawn((
        // A tag on the model: round, with a little shadow, as everything that floats
        // over it is (it was a square white box with a grey line round it: J22B-19).
        Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(8.0), px(2.0)), column_gap: px(6.0), align_items: AlignItems::Center, border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(10.0)), ..default() },
        UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
        BackgroundColor(if selected { theme::accent() } else { theme::panel().with_alpha(0.90) }),
        BorderColor::all(if selected { theme::accent() } else { theme::frost_edge() }),
        theme::card_shadow(),
        Pickable::IGNORE,
        label,
    ));
    if feet > 0.0 {
        e.insert(Detail { feet, keep_in_view: false, layer: true, drop: 0.0, tag: false, section: 0.0, alts: Vec::new() });
    }
    e.with_children(build);
    e.id()
}

pub(crate) fn quiet(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) {
    p.spawn((text(fonts, s, size, weight, colour), TextLayout::no_wrap(), Pickable::IGNORE));
}

/// What a value being typed is, and what could be typed: for the fields that open in
/// the panel on the right.
fn entry_words(doc: &Doc, snap: &Snapshot, field: Entry) -> (String, String) {
    let name = snap.selected.as_ref().map(|s| s.name.clone()).unwrap_or_default();
    let title = match field {
        Entry::Pitch => format!("Pitch of {name}"),
        Entry::Move => format!("Move the eave of {name}"),
        Entry::Allowance => format!("Allowance for {name}"),
        Entry::UnitCost => format!("Unit cost of {:?}", doc.entry_line.clone().unwrap_or_default()),
        Entry::Quantity => format!("What {:?} is priced by", doc.entry_line.clone().unwrap_or_default()),
        Entry::StretchOut => format!("Stretch-out of {:?}", doc.entry_line.clone().unwrap_or_default()),
        Entry::Rate => format!("Production rate of {:?}", doc.entry_line.clone().unwrap_or_default()),
        Entry::Division => format!("Division of {:?}", doc.entry_line.clone().unwrap_or_default()),
        Entry::Material => format!("Material of {name}"),
        Entry::Overhead => "Overhead on the job".to_string(),
        Entry::Profit => "Profit on the job".to_string(),
        Entry::Measure => match &doc.measuring {
            // A height is to a line: a run's to its centre unless it is held to its
            // bottom or its top, a placed thing's to its underside.
            Some((_, what, true)) if what.starts_with("height above its level") => {
                let to = match snap.selected.as_ref() {
                    Some(el) if el.kind.is_segment() => el.rows.iter().find(|r| r.label == "height is to its").map(|r| r.text.clone()).unwrap_or_else(|| "centre".to_string()),
                    _ => "underside".to_string(),
                };
                format!("Measured on site, to its {to}")
            }
            Some((_, what, _)) if what == "size" && snap.selected.as_ref().is_some_and(|s| s.kind.is_segment()) => format!("Size of {name}"),
            Some((_, _, true)) => "Measured on site".to_string(),
            Some((_, _, false)) => "Checked on site".to_string(),
            None => "Measured on site".to_string(),
        },
        Entry::RenameItem => format!("What {name} is called"),
        Entry::InTheWall => format!("What is in {name}"),
        Entry::KeepShape => "What the new shape is called".to_string(),
        Entry::ShapeBlock => match &doc.shaping {
            Some((_, block, what)) => match what {
                0..=5 => format!("Block {block}, {}", buildos_world::building::shape::FIGURES[*what].to_lowercase()),
                6 => format!("Block {block}, its form"),
                7 => format!("What block {block} is made of"),
                _ => format!("When block {block} is there"),
            },
            None => String::new(),
        },
        _ => String::new(),
    };
    let hint = match field {
        Entry::Pitch => "Rise in 12, like 8:12",
        Entry::Move => "Out is +, like 1' 6\" or -6 in",
        Entry::Allowance if snap.selected.as_ref().and_then(|s| s.kind.allowance_by()).is_some_and(|by| by.0.is_none()) => "Dollars each, like 450",
        Entry::Allowance => "Dollars per SF or LF, like 28 or $28.00",
        Entry::UnitCost => "Dollars for what the line is priced in, like 31.50",
        Entry::Quantity => "A figure of the thing, a number, or the two worked together, like face area x 1.10",
        Entry::StretchOut => "The girth of the piece, like 24 in or 2 ft",
        Entry::Rate => "How fast your crew does it, like 40 SF/hr or 0.5 hr/EA",
        Entry::Division => "Its number, 1 to 16, like 7 for Thermal and Moisture Protection",
        Entry::Material => "A material of the job, by name",
        Entry::Overhead => "A percentage of the job cost, like 12",
        Entry::Profit => "A percentage of cost and overhead, like 8",
        Entry::Measure => match &doc.measuring {
            Some((_, what, true)) if what.starts_with("height above its level") && snap.selected.as_ref().is_some_and(|s| s.kind.is_segment()) => "Like bottom 7' 10 3/4\", or same",
            Some((_, what, _)) if what == "size" && snap.selected.as_ref().is_some_and(|s| s.kind == Kind::Duct) => "Like 8 in round, or 16 x 8 in",
            Some((_, what, _)) if what == "size" && snap.selected.as_ref().is_some_and(|s| s.kind.is_segment()) => "Like 3/4 in",
            Some((_, _, true)) => "As the tape or laser reads, or same",
            _ => "Type same if it is as drawn",
        },
        Entry::RenameItem => "A name of its own, like Wall oven, 27 in",
        Entry::KeepShape => "A name of its own, like vanity with a panel. The item is drawn as it from then on",
        Entry::ShapeBlock => match &doc.shaping {
            Some((shape, _, _)) if buildos_world::building::shape::starter_named(shape).is_some() => "A starter shape is not changed: keep it as a new shape first, then change that",
            Some((_, _, what)) => match what {
                0..=5 => "A length in width, depth and height, like height - 6 in or -width / 2 + 2 in",
                6 => "box or round",
                7 => "lumber, countertop, porcelain, fabric, steel or enamel",
                _ => "A comparison, like width >= 30 in, or none for every size",
            },
            None => "",
        },
        Entry::InTheWall => "In words, like a 2 in drain and two cables, or nothing",
        _ => "",
    };
    // A unit cost says per what (call 487, point 8): in the unit the line it is for is priced in.
    let per = (field == Entry::UnitCost).then(|| priced_in(snap, doc.entry_line.as_deref())).flatten();
    (title, per.map_or_else(|| hint.to_string(), |unit| format!("$ per {unit}, like 31.50")))
}

/// The unit the picked thing's line of this name is priced in, as the estimate has it.
pub(crate) fn priced_in(snap: &Snapshot, line: Option<&str>) -> Option<String> {
    let (el, line) = (snap.selected.as_ref()?, line?);
    let l = snap.estimate.as_ref()?.lines.iter().find(|l| l.path == el.path && l.description == line)?;
    (!l.priced.unit.is_empty()).then(|| l.priced.unit.clone())
}

/// A thing's lines that wait for a price, the last put on first: brick just put on a wall was under its studs, out of sight
/// (call 487, point 8).
pub(crate) fn lines_to_price<'a>(snap: &'a Snapshot, path: &str) -> Vec<&'a view::SheetLine> {
    let mut bare: Vec<&view::SheetLine> = snap.estimate.iter().flat_map(|e| &e.lines).filter(|l| l.path == path && !l.off && crate::sheet::takes_a_price(l)).collect();
    bare.reverse();
    bare
}

/// The value being typed in the panel on the right: what it is, the field, and what
/// could be typed.
fn entry_box(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let Some((field, typed)) = &doc.entry else { return };
    let (title, hint) = entry_words(doc, snap, *field);
    p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::all(px(8.0)), margin: UiRect::vertical(px(6.0)), row_gap: px(5.0), border: UiRect::all(px(1.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::accent_wash()), BorderColor::all(theme::accent()))).with_children(|c| {
        theme::field(c, fonts, &title, typed, "", if doc.fresh { 3 } else { 1 }, RIGHT_W - 48.0);
        c.spawn(Node { align_items: AlignItems::Center, column_gap: px(6.0), ..default() }).with_children(|h| {
            h.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, hint, 11.0, Weight::Regular, theme::ink_soft()));
            keycap(h, fonts, "Enter");
            h.spawn(text(fonts, "sets", 11.0, Weight::Regular, theme::ink_soft()));
            keycap(h, fonts, "Esc");
            h.spawn(text(fonts, "cancels", 11.0, Weight::Regular, theme::ink_soft()));
        });
    });
}

/// The corners of what a label names, in the view: the label stands clear of them on the screen (contract 472F, point 5).
#[derive(Component)]
pub struct ClearOf(pub Vec<Vec3>);

/// A wall's size on a plan (contract 472F, point 8): the wall's own corners, which it does not lie on, and the places along the
/// wall it may stand, each a place on the wall's line and the way off it, the best first.
#[derive(Component, Clone)]
pub struct SizeOf {
    pub corners: Vec<Vec3>,
    pub places: Vec<(Vec3, Vec3)>,
    /// How far off the wall's line its middle stands at the least, and how far off the wall its edge does, in feet (contract 495L).
    pub off: f32,
    pub gap: f32,
}

/// Where a dimension stands, in feet on a plan at 1/4 in to the foot: its line 1/2 in off what it measures, and what is written beside
/// a wall 1/16 in off it (the handouts named in contract 495L's notes: first line 1/2 in from the outline, a gap of 1/16 in).
const DIMENSION_OFF: f32 = 2.0;
const DIMENSION_GAP: f32 = 0.25;

/// The corners of a thing where it stands, in the view. None for a floor: its label is written on it.
fn corners_of(origin: [f64; 3], shape: &Shape) -> Vec<Vec3> {
    let on_plan = |ring: [[f64; 2]; 4], low: f64, high: f64| [low, high].iter().flat_map(|z| ring.map(|q| to_view(origin, [q[0], q[1], *z]))).collect();
    match shape {
        Shape::Wall { a, b, base, height, thickness, .. } => {
            let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            let (nx, ny) = (-(b[1] - a[1]) / long * thickness / 2.0, (b[0] - a[0]) / long * thickness / 2.0);
            on_plan([[a[0] + nx, a[1] + ny], [b[0] + nx, b[1] + ny], [b[0] - nx, b[1] - ny], [a[0] - nx, a[1] - ny]], *base, base + height)
        }
        Shape::Box { at, size, angle } => {
            let (sin, cos) = angle.to_radians().sin_cos();
            on_plan([(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(u, v)| (u * size[0], v * size[1])).map(|(x, y)| [at[0] + x * cos - y * sin, at[1] + x * sin + y * cos]), at[2], at[2] + size[2])
        }
        Shape::Run { a, b, round, rect } => {
            let half = round.or_else(|| rect.map(|(w, d)| w.max(d))).unwrap_or(0.0) / 2.0;
            [a, b].iter().flat_map(|q| [[half, 0.0, 0.0], [-half, 0.0, 0.0], [0.0, half, 0.0], [0.0, -half, 0.0], [0.0, 0.0, half], [0.0, 0.0, -half]].map(|d| to_view(origin, [q[0] + d[0], q[1] + d[1], q[2] + d[2]]))).collect()
        }
        Shape::Floor { .. } => Vec::new(),
    }
}

/// Whether a label (its middle and half its size) lies on what has these corners on the screen: two flat shapes with no bulge
/// inward lie apart where some line parts them, and that line runs along a side of one of them.
fn lies_over(corners: &[Vec2], at: Vec2, half: Vec2) -> bool {
    if corners.is_empty() {
        return false;
    }
    let apart = |way: Vec2| {
        let (lo, hi) = corners.iter().map(|c| c.dot(way)).fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(x), hi.max(x)));
        let (middle, reach) = (at.dot(way), half.dot(way.abs()));
        middle - reach >= hi - 0.01 || middle + reach <= lo + 0.01
    };
    if apart(Vec2::X) || apart(Vec2::Y) {
        return false;
    }
    !(0..corners.len()).any(|i| (i + 1..corners.len()).any(|j| (corners[j] - corners[i]).perp().try_normalize().is_some_and(apart)))
}

/// The nearest place along `way` from `at` where a label is off what has these corners, and a little more.
fn off_along(corners: &[Vec2], at: Vec2, half: Vec2, way: Vec2) -> Vec2 {
    let way = way.normalize_or(Vec2::NEG_Y);
    let far = corners.iter().map(|c| (*c - at).length()).fold(0.0_f32, f32::max) + half.length();
    let mut out = 0.0;
    while out < far && lies_over(corners, at + way * out, half) {
        out += 2.0;
    }
    at + way * (out + 4.0)
}

/// Where the name of a picked thing stands: over it, or beside or under it where that is nearer, or where over it is out of the
/// clear part of the window (`lo` to `hi`, for the label's middle). None where the thing fills that part: there is nowhere clear.
pub(crate) fn clear_of(corners: &[Vec2], at: Vec2, half: Vec2, lo: Vec2, hi: Vec2) -> Option<Vec2> {
    // Over a thing is where its name is looked for: elsewhere has to be half as far to be better.
    [(Vec2::NEG_Y, 0.5), (Vec2::X, 1.0), (Vec2::NEG_X, 1.0), (Vec2::Y, 1.0)]
        .into_iter()
        .map(|(way, weight)| (off_along(corners, at, half, way), weight))
        .filter(|(p, _)| p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y)
        .min_by(|a, b| (a.0.distance(at) * a.1).total_cmp(&(b.0.distance(at) * b.1)))
        .map(|x| x.0)
}

/// Where the name of a thing stands: clear of it, looked for from inside the clear part of the window, since the place over a thing seen
/// close is out of sight. A thing that leaves no room beside it wears its name on itself. Nothing for a thing that is out of sight.
fn stand_clear(corners: &[Vec2], at: Vec2, half: Vec2, lo: Vec2, hi: Vec2) -> Option<Vec2> {
    let (least, most) = corners.iter().fold((Vec2::MAX, Vec2::MIN), |(l, m), c| (l.min(*c), m.max(*c)));
    if least.x > hi.x || least.y > hi.y || most.x < lo.x || most.y < lo.y {
        return None;
    }
    let from = at.max(lo).min(hi);
    Some(clear_of(corners, from, half, lo, hi).unwrap_or(from))
}

/// How far over its crossing a clash's mark stands on a plan: half its height (three lines, `clashmarks`) and room to see the crossing.
pub(crate) const CLASH_OFF: f32 = 40.0;

/// The walls of a level, each by its two ends on plan.
fn walls_on(snap: &Snapshot, level: &str) -> Vec<([f64; 2], [f64; 2])> {
    snap.drawn.iter().filter(|d| d.kind == Kind::Wall && d.storey.as_deref() == Some(level)).filter_map(|d| if let Shape::Wall { a, b, .. } = &d.shape { Some((*a, *b)) } else { None }).collect()
}

/// The way an outside wall looks out, on plan; None for a partition. Outside is the model's word: a wall it reads at its outside face
/// (`building::wall_read`). The way is the face its finish is on; where that is not said, away from the middle of the level's walls.
fn outside_way(snap: &Snapshot, placed: &buildos_world::building::Placement, walls: &[([f64; 2], [f64; 2])]) -> Option<[f64; 2]> {
    snap.wall_reads.get(&placed.path).filter(|read| read.outside)?;
    if let Some(out) = snap.dress.walls.get(&placed.path).and_then(|d| d.out) {
        return Some(out);
    }
    let Shape::Wall { a, b, .. } = &placed.shape else { return None };
    let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
    let left = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
    let n = (2 * walls.len()).max(1) as f64;
    let middle = [walls.iter().map(|w| w.0[0] + w.1[0]).sum::<f64>() / n, walls.iter().map(|w| w.0[1] + w.1[1]).sum::<f64>() / n];
    let toward = (middle[0] - a[0]) * left[0] + (middle[1] - a[1]) * left[1];
    Some(if toward > 0.0 { [-left[0], -left[1]] } else { left })
}

/// Where along a wall its size may be written: at its middle, then nearer its ends; outside an outside wall, on either side of a partition.
fn size_places(origin: [f64; 3], shape: &Shape, out: Option<[f64; 2]>) -> Vec<(Vec3, Vec3)> {
    let Shape::Wall { a, b, base, height, .. } = shape else { return Vec::new() };
    let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
    let left = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
    let ways = out.map_or_else(|| vec![left, [-left[0], -left[1]]], |out| vec![out]);
    [0.5, 0.35, 0.65, 0.2, 0.8]
        .iter()
        .flat_map(|t| ways.iter().map(move |w| (t, w)))
        .map(|(t, w)| (to_view(origin, [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, base + height + 0.2]), Vec3::new(w[0] as f32, 0.0, -w[1] as f32)))
        .collect()
}

/// Where a wall's size stands on the screen, the best first: `seen` gives a place of the view as a dot, `wall` is the wall's own corners there.
/// It is clear of the wall by the gap, and on the dimension line where the wall has one: whichever is further off.
fn size_stands(size: &SizeOf, wall: &[Vec2], half: Vec2, seen: impl Fn(Vec3) -> Option<Vec2>) -> Vec<Vec2> {
    size.places
        .iter()
        .filter_map(|(on, way)| Some((seen(*on)?, seen(*on + *way)?)))
        .map(|(on, off)| {
            let foot = off - on;
            let clear = off_along(wall, on, half + Vec2::splat(foot.length() * size.gap), foot);
            let line = on + foot * size.off;
            if clear.distance(on) > line.distance(on) { clear } else { line }
        })
        .collect()
}

/// The length a wall wears, how sure it is, and whether it is of its outside face: the length its panel leads with (`wall_lead`), so that
/// a wall has one length on one screen (call 504). None where the model gives it none.
pub(crate) fn wall_long(rows: &[view::Row]) -> Option<(f64, Status, bool)> {
    let figure = |name: &str| rows.iter().find(|r| r.label == name);
    let name = wall_lead(figure("outside_net_area").and_then(|r| r.number))[1].0;
    figure(name).and_then(|r| Some((r.number?, r.status, name == "outside_length")))
}

/// A picked wall's length and area on its tag, each the one its panel leads with, as sure as the less sure of the two.
fn wall_figure(rows: &[view::Row]) -> Option<(String, Status)> {
    let (long, sure, outside) = wall_long(rows)?;
    let long = format!("{}{}", units::feet_as_ft_in(long, 16), if outside { " outside" } else { "" });
    let area = rows.iter().find(|r| r.label == if outside { "outside_net_area" } else { "net_area" });
    Some(area.map_or((long.clone(), sure), |a| (format!("{long} \u{b7} {}", shown(a)), sure.max(a.status))))
}

/// Whether what was said names this wall by its number: "along wall 6" names wall 6 and not wall 60, nor wall 1 in "wall 16".
pub(crate) fn names_wall(said: &str, name: &str) -> bool {
    let (said, name) = (said.to_lowercase(), name.to_lowercase());
    let numbered = name.ends_with(|c: char| c.is_ascii_digit());
    numbered && said.match_indices(&name).any(|(i, _)| !said[..i].ends_with(char::is_alphanumeric) && !said[i + name.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

/// Where in its room a room's name may stand when its own place is taken: a foot at a time from the place the room was named,
/// nearest first, with no wall and no room divider between.
fn room_places(snap: &Snapshot, storey: &str, from: [f64; 2]) -> Vec<[f64; 2]> {
    let mut lines = walls_on(snap, storey);
    lines.extend(snap.room_lines.iter().filter(|l| l.1 == storey).map(|l| (l.2[0], l.2[1])));
    let side = |a: [f64; 2], b: [f64; 2], p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
    let crossed = |p: [f64; 2]| lines.iter().any(|(a, b)| side(*a, *b, from) * side(*a, *b, p) <= 0.0 && side(from, p, *a) * side(from, p, *b) <= 0.0);
    let mut places: Vec<[f64; 2]> = (-8..=8).flat_map(|y| (-4..=4).map(move |x| (x, y))).filter(|q| *q != (0, 0)).map(|(x, y)| [from[0] + 1.5 * f64::from(x), from[1] + f64::from(y)]).filter(|p| !crossed(*p)).collect();
    let away = |p: &[f64; 2]| (p[0] - from[0]).hypot(p[1] - from[1]);
    places.sort_by(|a, b| away(a).total_cmp(&away(b)));
    places
}

/// What a picked thing's label says after its name: a thing set down its size, as its item is sized ("22 × 22 × 60 in"), and never
/// the area it covers; a run its length, a floor its area (contract 472F, point 4), a wall its length and its area as its panel has them (contract 495L).
fn picked_figure(snap: &Snapshot, placed: &buildos_world::building::Placement) -> Option<(String, Status)> {
    if let (Kind::Equipment | Kind::Fixture | Kind::Furnishing, Shape::Box { size, .. }) = (placed.kind, &placed.shape) {
        return Some((units::size_said(*size), placed.status));
    }
    if let Some(figure) = snap.selected.as_ref().filter(|el| el.kind == Kind::Wall).and_then(|el| wall_figure(&el.rows)) {
        return Some(figure);
    }
    snap.selected.as_ref().and_then(|el| el.rows.iter().find(|r| r.label == "true_length" || r.label == "net_area" || r.label == "plan_area")).map(|r| (shown(r), r.status))
}

/// Whether the work of a placement is on show now: its trade's switch, its level, its
/// system, and the work that comes down only while that is shown.
pub fn on_show(doc: &Doc, p: &buildos_world::building::Placement) -> bool {
    show_in(&doc.show, p)
}

/// The one rule of what the scene draws of a placement, for a given show: its trade's switch, its level, its level's own switch, its system's. The scene
/// draws by it (`scene::panels_show`) and the let-go of a thing that is not drawn asks it (call 264, point 7).
pub fn show_in(show: &crate::model::Show, p: &buildos_world::building::Placement) -> bool {
    show.discipline(p.discipline)
        && show.storey.as_ref().is_none_or(|s| p.storey.as_ref() == Some(s))
        && !p.storey.as_ref().is_some_and(|s| show.off_levels.contains(s))
        && !p.system.as_ref().is_some_and(|s| show.off_systems.contains(s))
}

/// A thing is selected that is not drawn: the level on show is another, or its trade's, its level's or its system's switch is off (call 264, point 7; the
/// judge's L13: a panel for a thing nobody can see, and a Delete that would take it). Not when the view merely looks away: only when it is not drawn.
pub fn selection_not_drawn(doc: &Doc, snap: &Snapshot, drawing: &crate::scene::Drawing) -> bool {
    let Some(path) = doc.selected.as_ref() else { return false };
    if doc.bench.is_some() {
        return false;
    }
    // A placement is drawn by the scene's own rule. A door or a window is drawn with its wall: it is in the scene's list of openings while the picture
    // is of what is on show now (a picture of something else, not yet redrawn, says nothing).
    if let Some(p) = snap.drawn.iter().find(|p| &p.path == path) {
        return !show_in(&doc.show, p);
    }
    // (The sheet's fabric lists walls, floors and rooms only: a window or a door is known by the job's own record of what it is.)
    let opening = snap.fabric.iter().any(|(_, el)| &el.path == path && matches!(el.kind, Kind::Window | Kind::Door))
        || doc.job.order.iter().any(|&e| doc.job.world.get::<buildos_world::Node>(e).is_some_and(|n| &n.path == path) && doc.job.world.get::<Kind>(e).is_some_and(|k| matches!(k, Kind::Window | Kind::Door)));
    opening && drawing.drawn_for.as_ref().is_some_and(|(show, plan)| *show == doc.show && *plan == doc.plan) && !drawing.openings.iter().any(|(p, _, _)| p == path)
}

/// The thing selected is let go, with its panel, once it is not drawn (call 264, point 7; call 267, point 3). An opening is drawn by its wall and has no
/// placement: it is not drawn when the picture, drawn for this very show, holds no hole of it.
pub fn let_go_of_the_undrawn(mut doc: ResMut<Doc>, snap: Res<Snapshot>, drawing: Res<crate::scene::Drawing>) {
    // Only against a picture of the job as it is now: a thing set down a moment ago is not in the old one.
    if drawing.drawn_geometry != doc.geometry || snap.revision != doc.revision || !selection_not_drawn(&doc, &snap, &drawing) {
        return;
    }
    doc.selected = None;
    doc.together.clear();
    doc.touch();
}

/// Whether what is inside the house can be seen: the house as glass, its frame, or the
/// ground away. A tag on work behind a solid wall would hang in front of the wall.
fn see_in(doc: &Doc) -> bool {
    doc.show.ghost || doc.show.framing || !doc.show.ground
}

/// A thing's shape as it is drawn: a run that rises through the top of the last level on show is cut there (contract 490D,
/// point 8), and its tag stands on what is left of it.
fn as_left(doc: &Doc, snap: &Snapshot, p: &buildos_world::building::Placement) -> Shape {
    match left_of(snap, &doc.show, p) {
        Left::Cut(shape, _) if !doc.plan => shape,
        _ => p.shape.clone(),
    }
}

/// The work wears its size (call 177). Each run of a trade that is shown, each footing,
/// foundation wall, beam, post and pad footing, and each fixture and piece of equipment
/// wears a small tag at its middle: its size and what it carries, in the words the model
/// has for it (`Placement::tag`). Of the pieces of one run end to end only the longest
/// wears it, and a tag that would cover a nearer one is not drawn (`place_labels`).
fn size_tags(o: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use buildos_world::building::Placement;
    // The Sizes layer tags every run and thing; with it off the name and size of a placed thing are still written over the one that
    // is selected and the one that fills the middle of the view (`place_labels` decides which, by size on screen; call 218, round 2).
    let layer = doc.show.sizes;
    if doc.plan || doc.walk || !see_in(doc) {
        return;
    }
    let shown: Vec<&Placement> = snap.drawn.iter().filter(|p| on_show(doc, p)).filter(|p| !(snap.work.get(&p.path) == Some(&buildos_world::WorkStatus::Demolish) && !doc.show.demolition)).filter(|p| !matches!(left_of(snap, &doc.show, p), Left::Nothing)).collect();
    // The pieces of a run, end to end: one tag for them, on the longest. Two pieces are
    // end to end where an end of one is within a foot of an end of the other, they run the
    // same way, and carry the same size of the same system.
    let runs: Vec<(usize, &Placement, [Vec3; 2])> = shown
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match &as_left(doc, snap, p) {
            Shape::Run { a, b, .. } if p.kind.is_segment() && p.tag.is_some() => Some((i, *p, [to_view(doc.origin, *a), to_view(doc.origin, *b)])),
            _ => None,
        })
        .collect();
    let mut group: Vec<usize> = (0..runs.len()).collect();
    fn find(group: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while group[r] != r {
            r = group[r];
        }
        group[i] = r;
        r
    }
    for i in 0..runs.len() {
        for j in (i + 1)..runs.len() {
            let (x, y) = (&runs[i], &runs[j]);
            if x.1.tag != y.1.tag || x.1.system != y.1.system || x.1.storey != y.1.storey {
                continue;
            }
            let (dx, dy) = ((x.2[1] - x.2[0]).normalize_or_zero(), (y.2[1] - y.2[0]).normalize_or_zero());
            if dx.dot(dy).abs() < 0.98 {
                continue;
            }
            let meets = x.2.iter().any(|e| y.2.iter().any(|f| e.distance(*f) < 1.0));
            if meets {
                let (gx, gy) = (find(&mut group, i), find(&mut group, j));
                group[gx] = gy;
            }
        }
    }
    let mut longest: std::collections::HashMap<usize, (f32, usize)> = std::collections::HashMap::new();
    // How long the run is as a person sees it: the pieces end to end taken together, not the longest of them (call 232, point 3).
    let mut whole: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();
    for i in 0..runs.len() {
        let g = find(&mut group, i);
        let length = runs[i].2[0].distance(runs[i].2[1]);
        *whole.entry(g).or_insert(0.0) += length;
        let best = longest.entry(g).or_insert((-1.0, i));
        if length > best.0 {
            *best = (length, i);
        }
    }
    let mut tags: Vec<(String, Vec3, Color, f32, bool, Option<f32>, f32, Vec<Vec3>)> = Vec::new();
    for (g, (_, i)) in &longest {
        let (_, p, [a, b]) = &runs[*i];
        // Its section, the larger thing winning where two tags would lie over one another (call 232, point 2): a round run by its diameter, a duct by its wider side.
        let section = match &p.shape {
            Shape::Run { round, rect, .. } => round.or_else(|| rect.map(|(w, d)| w.max(d))).unwrap_or(0.0) as f32,
            _ => 0.0,
        };
        // The other places on its own run it may be written at: along each piece of the pieces end to end, nearest to where it stands first.
        let here = (*a + *b) / 2.0;
        let mut alts: Vec<Vec3> = Vec::new();
        for j in 0..runs.len() {
            if find(&mut group, j) != *g {
                continue;
            }
            let [c, d] = runs[j].2;
            for t in [0.5_f32, 0.25, 0.75, 0.1, 0.9] {
                alts.push(c.lerp(d, t));
            }
        }
        alts.retain(|q| q.distance(here) > 0.05);
        alts.sort_by(|x, y| x.distance(here).total_cmp(&y.distance(here)));
        tags.push((p.tag.clone().unwrap_or_default(), here, theme::system_colour(snap.classification(p.system.as_ref())), whole.get(g).copied().unwrap_or_else(|| a.distance(*b)), false, None, section, alts));
    }
    // A foundation wall is a wall below the ground or one that is cast; no other wall wears one.
    let below = |p: &Placement| p.storey.as_ref().and_then(|st| snap.storeys.iter().find(|x| &x.path == st)).and_then(|x| x.elevation).is_some_and(|e| e < -0.5);
    for p in &shown {
        let Some(tag) = &p.tag else {
            if matches!(p.kind, Kind::Equipment | Kind::Fixture) && p.discipline != Discipline::Architecture {
                // The one picked wears its name and size on its own label (`overlay`), once.
                if let (Shape::Box { at, size, .. }, false) = (&p.shape, doc.selected.as_deref() == Some(p.path.as_str())) {
                    tags.push((format!("{}, {}", p.name, units::size_said(*size)), to_view(doc.origin, [at[0], at[1], at[2] + size[2]]), theme::system_colour(snap.classification(p.system.as_ref())), size[0].max(size[1]).max(size[2]) as f32, false, Some(size[2] as f32 / 2.0), 0.0, Vec::new()));
                }
            }
            continue;
        };
        // What is under the ground is tagged where the ground is away, and the beams and
        // posts where the frame is shown: a trade's view carries its own tags.
        let under = !doc.show.ground;
        let frame = doc.show.framing;
        match (&p.shape, p.kind) {
            (_, Kind::Footing | Kind::PadFooting | Kind::Wall) if !under => {}
            (_, Kind::Beam | Kind::Post) if !frame => {}
            (Shape::Wall { a, b, base, height, .. }, Kind::Footing) => tags.push((tag.clone(), to_view(doc.origin, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, base + height / 2.0]), theme::concrete(), (b[0] - a[0]).hypot(b[1] - a[1]) as f32, false, None, 0.0, Vec::new())),
            (Shape::Wall { a, b, base, height, .. }, Kind::Wall) if below(p) || snap.dress.walls.get(&p.path).is_some_and(|d| d.concrete) => {
                tags.push((tag.clone(), to_view(doc.origin, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, base + height / 2.0]), theme::concrete(), (b[0] - a[0]).hypot(b[1] - a[1]) as f32, false, None, 0.0, Vec::new()))
            }
            (Shape::Run { a, b, .. }, Kind::Beam | Kind::Post) => tags.push((tag.clone(), (to_view(doc.origin, *a) + to_view(doc.origin, *b)) / 2.0, theme::lumber(), to_view(doc.origin, *a).distance(to_view(doc.origin, *b)), false, None, 0.0, Vec::new())),
            (Shape::Box { at, size, .. }, Kind::PadFooting) => tags.push((tag.clone(), to_view(doc.origin, [at[0], at[1], at[2] + size[2]]), theme::concrete(), size[0].max(size[1]).max(size[2]) as f32, false, None, 0.0, Vec::new())),
            _ => {}
        }
    }
    // The same words from the same place are one tag.
    tags.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.x.total_cmp(&y.1.x)).then(x.1.z.total_cmp(&y.1.z)).then(x.1.y.total_cmp(&y.1.y)));
    tags.dedup_by(|x, y| x.0 == y.0 && x.1.distance(y.1) < 0.2);
    if !layer {
        tags.retain(|t| t.5.is_some());
    }
    for (words, at, colour, feet, chosen, drop, section, alts) in tags {
        o.spawn((
            Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(6.0), px(1.0)), column_gap: px(4.0), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(8.0)), ..default() },
            UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
            BackgroundColor(theme::panel().with_alpha(0.86)),
            Pickable::IGNORE,
            Label { at: at + Vec3::Y * 0.25, facing: None, rank: if chosen { 0 } else { 2 } },
            Detail { feet, keep_in_view: chosen, layer, drop: drop.unwrap_or(0.0), tag: true, section, alts },
            Named { name: format!("Tag {words}"), scrolls: false },
        ))
        .with_children(|l| {
            l.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::all(px(3.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(colour), Pickable::IGNORE));
            quiet(l, fonts, theme::spoken(&words), 11.0, Weight::Medium, theme::ink());
        });
    }
}

pub(crate) fn overlay(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    p.spawn((Node { position_type: PositionType::Absolute, top: px(0.0), left: px(0.0), right: px(0.0), bottom: px(0.0), overflow: Overflow::clip(), ..default() }, Pickable::IGNORE, OverModel)).with_children(|o| {
        // On the bench (call 195) the house is not drawn, and nothing written over it is: only the item's dimensions.
        let house = doc.bench.is_none();
        if let (Some(_), Some(l)) = (&doc.bench, &snap.bench) {
            for dim in &l.dims {
                let off = match dim.what {
                    "width" => Vec3::new(0.0, 0.12, 0.55),
                    "depth" => Vec3::new(-0.6, 0.12, 0.0),
                    _ => Vec3::new(0.6, 0.0, 0.0),
                };
                o.spawn((
                    Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(7.0), px(2.0)), column_gap: px(5.0), align_items: AlignItems::Center, border_radius: BorderRadius::all(px(9.0)), ..default() },
                    UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                    BackgroundColor(theme::panel().with_alpha(0.9)),
                    Pickable::IGNORE,
                    Label { at: (dim.a + dim.b) / 2.0 + off, facing: None, rank: 0 },
                    Named { name: format!("Dimension {} {}", dim.what, dim.words), scrolls: false },
                ))
                .with_children(|t| {
                    theme::sure_mark(t, dim.status);
                    quiet(t, fonts, theme::spoken(&dim.words), 12.0, Weight::Semibold, theme::ink());
                });
            }
        }
        let roof_on_show = house && doc.show.roof && !doc.show.ghost && doc.show.storey.is_none() && !doc.walk;
        // Each roof line's length, for the selected plane's own lines, or for all on plan.
        for line in snap.lines.iter().filter(|_| roof_on_show) {
            let (Some([a, b]), Some(length)) = (line.ends, line.length) else { continue };
            let chosen = doc.selected.as_ref().is_some_and(|s| *s == line.path || line.planes.contains(s));
            if !(doc.plan || chosen) {
                continue;
            }
            let at = (to_view(doc.origin, a) + to_view(doc.origin, b)) / 2.0 + Vec3::Y * 0.1;
            o.spawn((
                Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(6.0), px(1.0)), border_radius: BorderRadius::all(px(8.0)), ..default() },
                UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                BackgroundColor(theme::panel().with_alpha(0.9)),
                Pickable::IGNORE,
                Label { at, facing: None, rank: 2 },
            ))
            .with_children(|l| quiet(l, fonts, units::feet_as_ft_in(length, 16), 11.0, Weight::Medium, if line.status == Status::Known { theme::line_colour(line.kind) } else { theme::figure_ink(line.status) }));
        }
        // On the plan of a level each wall carries its length, as a drawing carries
        // its dimensions (call 117: a plan with no dimension on it cannot be checked
        // against the takeoff): an outside wall its outside length, as a plan's dimension
        // string gives it (contract 495L). In feet and inches, off the wall as a dimension
        // line is; in the colour of how sure the length is. Short returns (under 3 ft) are left bare.
        if doc.plan && doc.show.architecture && !doc.walk {
            if let Some(level) = &doc.show.storey {
                let walls: Vec<([f64; 2], [f64; 2])> = walls_on(snap, level);
                for placed in snap.drawn.iter().filter(|d| d.kind == Kind::Wall && d.storey.as_ref() == Some(level)) {
                    let Shape::Wall { a, b, .. } = &placed.shape else { continue };
                    if (b[0] - a[0]).hypot(b[1] - a[1]) < 3.0 {
                        continue;
                    }
                    let Some((length, sure, _)) = snap.fabric.iter().find(|(_, el)| el.path == placed.path).and_then(|(_, el)| wall_long(&el.rows)) else { continue };
                    let out = outside_way(snap, placed, &walls);
                    let mut places = size_places(doc.origin, &placed.shape, out);
                    // A partition's is looked for away from the rooms' names first: beside one it reads as the room's (contract 495L, point 4).
                    if out.is_none() {
                        let names: Vec<Vec3> = snap.fabric.iter().filter(|(s, el)| el.kind == Kind::Room && s == level).filter_map(|(_, el)| snap.room_points.get(&el.path)).map(|p| to_view(doc.origin, [p[0], p[1], 0.0])).collect();
                        let away = |on: Vec3| names.iter().map(|n| Vec2::new(on.x - n.x, on.z - n.z).length()).fold(f32::MAX, f32::min).round();
                        places.sort_by(|a, b| away(b.0).total_cmp(&away(a.0)));
                    }
                    // An outside wall's size is the house's: outside the house, and the heavier. A partition's lies beside it, in
                    // light lettering, so that neither is read as the other (call 473, point 7).
                    o.spawn((
                        Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(4.0), px(0.0)), border_radius: BorderRadius::all(px(6.0)), ..default() },
                        UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                        BackgroundColor(theme::panel().with_alpha(0.75)),
                        Pickable::IGNORE,
                        Label { at: places[0].0, facing: None, rank: 3 },
                        SizeOf {
                            corners: corners_of(doc.origin, &placed.shape),
                            places,
                            off: if let (Some(_), Shape::Wall { thickness, .. }) = (out, &placed.shape) { *thickness as f32 / 2.0 + DIMENSION_OFF } else { 0.0 },
                            gap: DIMENSION_GAP,
                        },
                    ))
                    .with_children(|l| quiet(l, fonts, units::feet_as_ft_in(length, 16), 11.0, if out.is_some() { Weight::Semibold } else { Weight::Regular }, theme::figure_ink(sure)));
                }
                // A wall the tool in hand or the last message names by its number wears it (contract 472F, point 7): "along wall 6"
                // is no place where no wall is numbered.
                let said = theme::spoken(&doc.message);
                for placed in snap.drawn.iter().filter(|d| d.kind == Kind::Wall && d.storey.as_ref() == Some(level) && doc.selected.as_ref() != Some(&d.path)) {
                    if !(doc.draw.cabinets.as_ref().is_some_and(|c| c.0 == placed.path) || names_wall(&said, &placed.name)) {
                        continue;
                    }
                    let Shape::Wall { a, b, base, height, .. } = &placed.shape else { continue };
                    let at = to_view(doc.origin, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, base + height + 0.2]);
                    let words = pretty(&placed.name);
                    let id = pill(o, Label { at, facing: None, rank: 0 }, false, |l| quiet(l, fonts, words.clone(), 12.0, Weight::Semibold, theme::ink()));
                    o.commands().entity(id).insert((ClearOf(corners_of(doc.origin, &placed.shape)), Named { name: format!("Tag {words}"), scrolls: false }));
                }
            }
        }
        // On plan each box of a run carries its code, and each appliance its name, inside its
        // own box (call 161: a run was an unlabelled strip).
        if doc.plan && !doc.walk && doc.show.architecture {
            if let Some(level) = &doc.show.storey {
                let appliances: Vec<&str> = snap.items.iter().filter(|i| i.4 == 11).map(|i| i.1.as_str()).collect();
                for placed in snap.drawn.iter().filter(|d| d.storey.as_ref() == Some(level) && matches!(d.kind, Kind::Furnishing | Kind::Equipment)) {
                    let Shape::Box { at, size, angle } = &placed.shape else { continue };
                    if !(snap.boxes.contains(&placed.name) || appliances.contains(&placed.name.as_str())) {
                        continue;
                    }
                    let (sin, cos) = angle.to_radians().sin_cos();
                    let z = at[2] + size[2] + 0.1;
                    let corners = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].map(|(u, v)| {
                        let (x, y) = (u * size[0], v * size[1]);
                        to_view(doc.origin, [at[0] + x * cos - y * sin, at[1] + x * sin + y * cos, z])
                    });
                    o.spawn((
                        Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(3.0), px(0.0)), border_radius: BorderRadius::all(px(5.0)), ..default() },
                        UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                        BackgroundColor(theme::panel().with_alpha(0.8)),
                        Pickable::IGNORE,
                        Label { at: to_view(doc.origin, [at[0], at[1], z]), facing: None, rank: 2 },
                        Fit { corners },
                    ))
                    .with_children(|l| quiet(l, fonts, plan_mark(&placed.name), 11.0, Weight::Semibold, theme::ink()));
                }
            }
        }
        // On plan each room carries its name and its floor area, as a drawing does
        // (call 81): written where the room was named, which is always inside it.
        // With the roof on show the roof plan is what is read, and the rooms wait.
        // (A job with no roof has no roof plan to give way to: J21-10, the names went
        // with every level on show whether there was a roof or not.)
        if doc.plan && !doc.walk && doc.show.architecture && !(roof_on_show && !snap.planes.is_empty()) {
            for (storey, el) in snap.fabric.iter().filter(|(_, el)| el.kind == Kind::Room) {
                if doc.show.off_levels.contains(storey) || doc.show.storey.as_deref().is_some_and(|s| s != storey) {
                    continue;
                }
                let Some(point) = snap.room_points.get(&el.path) else { continue };
                let floor = snap.storeys.iter().find(|s| &s.path == storey).and_then(|s| s.elevation).unwrap_or(0.0);
                let area = el.rows.iter().find(|r| r.label == "floor_area");
                // A room keeps its name at any lettering (call 473, point 7): it is placed before the sizes, its area is under it and
                // not beside it, and where it would lie on another it moves within the room.
                let alts = room_places(snap, storey, *point).into_iter().map(|p| to_view(doc.origin, [p[0], p[1], floor + 0.1])).collect();
                // Its size between the walls is the line that gives way: a small room at large lettering keeps its name and area (call 515).
                let mut spare = None;
                let id = pill(o, Label { at: to_view(doc.origin, [point[0], point[1], floor + 0.1]), facing: None, rank: 1 }, false, |l| {
                    l.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, Pickable::IGNORE)).with_children(|l| {
                        quiet(l, fonts, pretty(&el.name), 12.0, Weight::Semibold, theme::ink());
                        if let Some(area) = area.filter(|a| a.number.is_some()) {
                            quiet(l, fonts, amount(area.number, 0, "SF"), 11.5, Weight::Regular, theme::figure_ink(area.status));
                        }
                        if let Some(Ok(size)) = snap.clear_sizes.get(&el.path) {
                            spare = Some(l.spawn((text(fonts, size_drawn(size), 11.0, Weight::Regular, theme::figure_ink(size.status)), TextLayout::no_wrap(), Pickable::IGNORE, SpareLine)).id());
                        }
                    });
                });
                o.commands().entity(id).insert(Detail { feet: 0.0, keep_in_view: false, layer: true, drop: 0.0, tag: true, section: 0.0, alts });
                if let Some(line) = spare {
                    o.commands().entity(id).insert(GivesWay(line));
                }
            }
        }
        // Each facet: its number, its area, its pitch, and its flag. Over a roof dressed
        // as it will be built they wait, as its coloured lines do (call 96), until the
        // roof or something of it is selected, or the view is a plan: number tags on
        // the shingles made the opening view a diagram (J24B-4, D8).
        let roof_dressed = !doc.show.certainty && !snap.planes.is_empty() && snap.planes.iter().all(|p| p.area.is_some() && snap.dress.roofs.contains_key(&p.path));
        let of_the_roof = doc.selected.as_ref().is_some_and(|s| snap.planes.iter().any(|p| p.path == *s) || snap.lines.iter().any(|l| l.path == *s) || snap.roof_path == *s);
        let tags = doc.plan || !roof_dressed || of_the_roof;
        for plane in snap.planes.iter().filter(|_| roof_on_show && tags) {
            let Some(solid) = &plane.solid else { continue };
            let c = centroid(&solid.points);
            let at = to_view(doc.origin, [c[0], c[1], solid.height_at(c)]);
            let positions: Vec<Vec3> = solid.points.iter().map(|q| to_view(doc.origin, [q[0], q[1], solid.height_at(*q)])).collect();
            let normal = facing(&positions);
            let selected = doc.selected.as_deref() == Some(plane.path.as_str());
            let (main, soft) = if selected { (Color::WHITE, Color::WHITE.with_alpha(0.82)) } else { (theme::ink(), theme::ink_soft()) };
            let across = positions.iter().fold(0.0_f32, |m, q| m.max(q.distance(at)));
            // Call 279: "Plane 4", then "97 SF", then "8:12", standing apart (it read "4 97 SF", so "497 SF"); and named
            // on the map as the size tags are, so a script can find it and read it.
            let name = plane.tag_name();
            let area = plane.area.map(|a| amount(Some(a), 0, "SF")).unwrap_or_else(|| "no area".to_string());
            let pitch = plane.pitch.map(theme::pitch_text);
            let words = [Some(name.clone()), Some(area.clone()), pitch.clone()].into_iter().flatten().collect::<Vec<_>>().join(", ");
            let mut tag = o.spawn((
                Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(8.0), px(2.0)), column_gap: px(10.0), align_items: AlignItems::Center, border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(10.0)), ..default() },
                UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                BackgroundColor(if selected { theme::accent() } else { theme::panel().with_alpha(0.90) }),
                BorderColor::all(if selected { theme::accent() } else { theme::frost_edge() }),
                theme::card_shadow(),
                Pickable::IGNORE,
                Label { at: at + normal * 0.15, facing: Some(normal), rank: if selected { 0 } else { 1 } },
                Named { name: format!("Tag {words}"), scrolls: false },
            ));
            if !selected {
                tag.insert(Detail { feet: across * 2.0, keep_in_view: false, layer: true, drop: 0.0, tag: false, section: 0.0, alts: Vec::new() });
            }
            tag.with_children(|l| {
                quiet(l, fonts, name, 12.0, Weight::Semibold, main);
                // The mark every figure has, before the figure: a small dark square read as "known" (call 549, N4).
                if !selected {
                    theme::sure_mark(l, plane.worst());
                }
                match plane.area {
                    Some(_) => quiet(l, fonts, area, 12.0, Weight::Medium, if selected || plane.area_status == Status::Known { main } else { theme::figure_ink(plane.area_status) }),
                    None => quiet(l, fonts, area, 12.0, Weight::Medium, if selected { main } else { theme::red() }),
                }
                if let Some(pitch) = pitch {
                    quiet(l, fonts, pitch, 11.5, Weight::Regular, soft);
                }
                // The flag stays on a selected facet too: a light mark on the blue.
                if selected && plane.worst() != Status::Known {
                    l.spawn((Node { width: px(6.0), height: px(6.0), border_radius: BorderRadius::all(px(3.0)), ..default() }, BackgroundColor(if plane.worst() == Status::Unknown { theme::red_wash() } else { theme::amber_wash() }), Pickable::IGNORE));
                }
            });
        }
        if house {
            size_tags(o, fonts, doc, snap);
        }
        // (Each clash's mark is `clashmarks::draw`'s, call 490: which marks are one changes as the view moves.)
        // A floor whose joists are named and whose joists' direction is not said has none
        // drawn, and says why (call 177).
        if house && doc.show.framing && doc.show.architecture && !doc.plan && !doc.walk {
            for frame in snap.frames.iter().filter(|f| f.kind == Kind::Floor && !f.said) {
                let Some(floor) = snap.drawn.iter().find(|p| p.path == frame.path) else { continue };
                let Shape::Floor { boundary, top, .. } = &floor.shape else { continue };
                if !on_show(doc, floor) {
                    continue;
                }
                let c = centroid(boundary);
                let words = "joists: direction not said";
                o.spawn((
                    Node { position_type: PositionType::Absolute, left: px(-2000.0), top: px(-2000.0), padding: UiRect::axes(px(7.0), px(2.0)), border_radius: BorderRadius::all(px(8.0)), ..default() },
                    UiTransform { translation: Val2::percent(-50.0, -50.0), ..default() },
                    BackgroundColor(theme::panel().with_alpha(0.88)),
                    Pickable::IGNORE,
                    Label { at: to_view(doc.origin, [c[0], c[1], *top + 0.2]), facing: None, rank: 1 },
                    Named { name: format!("Tag {words}"), scrolls: false },
                ))
                .with_children(|l| quiet(l, fonts, words, 11.0, Weight::Medium, theme::amber()));
            }
        }
        // The selected element of the rest of the building: its name on it.
        if let Some(placed) = doc.selected.as_ref().and_then(|s| snap.drawn.iter().find(|p| p.path == *s)) {
            let at = match &as_left(doc, snap, placed) {
                Shape::Wall { a, b, base, height, .. } => to_view(doc.origin, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, base + height]),
                Shape::Floor { boundary, top, .. } => {
                    let c = centroid(boundary);
                    to_view(doc.origin, [c[0], c[1], *top])
                }
                Shape::Run { a, b, .. } => (to_view(doc.origin, *a) + to_view(doc.origin, *b)) / 2.0,
                Shape::Box { at, size, .. } => to_view(doc.origin, [at[0], at[1], at[2] + size[2]]),
            };
            let figure = picked_figure(snap, placed);
            // What comes down says so on its tag (contract 490D, point 7).
            let down = crate::pointed::coming_down(snap, &placed.path);
            let id = pill(o, Label { at: at + Vec3::Y * 0.6, facing: None, rank: 0 }, true, |l| {
                quiet(l, fonts, placed.name.clone(), 12.0, Weight::Semibold, Color::WHITE);
                if let Some(down) = down {
                    quiet(l, fonts, down, 12.0, Weight::Semibold, Color::WHITE);
                }
                if let Some((figure, status)) = figure {
                    // The same mark as in the panels, before the figure it is of (call 257, point 7).
                    theme::sure_mark(l, status);
                    quiet(l, fonts, figure, 12.0, Weight::Medium, Color::WHITE.with_alpha(0.9));
                }
            });
            // It stands clear of the thing it names (contract 472F, point 5). A floor's is written on the floor.
            let corners = corners_of(doc.origin, &as_left(doc, snap, placed));
            if !corners.is_empty() {
                o.commands().entity(id).insert(ClearOf(corners));
            }
            // A thing set down that is picked is on the map by its name, as the one pointed at is (contract 490D).
            if placed.kind.is_placed() || down.is_some() {
                let words = down.map_or_else(|| placed.name.clone(), |d| pretty(&format!("{} · {d}", placed.name)));
                o.commands().entity(id).insert(Named { name: format!("Tag {words}"), scrolls: false });
            }
        }

        // Anything the last action needs said in full: over the model, where it is seen.
        // A card of the same frosted glass as the panels, nearer than they are (a deeper
        // shadow), under the view buttons and never behind them. How it went is a bar
        // of the tone's colour down its left edge and the colour of its first line.
        // (It was a flat square bar of red, cut off where it ran under the buttons.)
        // What went well is said in full too when the bar cannot hold it: the bar cut
        // "Brought in 30 starter assemblies ... then Assembl" at its edge, and the
        // rest could be read nowhere (J22A-4, J22B-30).
    });
}

/// What the last action said, on a card of the same glass, centred above the tools: never over what is selected (the selection is in the
/// middle of the window, this is at its foot). It goes by itself after a few seconds and the last message is read again from the status line
/// (call 240, point 7). How it went is a bar of the tone's colour down its left edge and the colour of its first line.
pub(crate) fn message_card(mid: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    {
                let ink = match doc.tone {
                    Tone::Refused => theme::red(),
                    Tone::Done => theme::ink(),
                    Tone::Ask => theme::accent(),
                    Tone::Warned => theme::amber(),
                };
                let (frosted, tinted) = match crate::glass::panel() {
                    Some(glass) => (MaterialNode(glass), BackgroundColor(Color::NONE)),
                    None => (MaterialNode(Handle::default()), BackgroundColor(theme::frost())),
                };
                mid.spawn((
                    Node { display: if message_card_up(doc) && !said_aside(doc) { Display::Flex } else { Display::None }, max_width: px(640.0), margin: UiRect::left(px(said_inset(doc))), column_gap: px(10.0), padding: UiRect::axes(px(12.0), px(10.0)), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(theme::PANEL_RADIUS - 4.0)), ..default() },
                    tinted,
                    frosted,
                    BorderColor::all(theme::frost_edge()),
                    theme::message_shadow(),
                    theme::Floating,
                    theme::MessageCard,
                    Pickable::IGNORE,
                ))
                .with_children(|card| {
                    // The mark of its tone is a small round dot (an upright bar read as a text cursor: the judge's L11).
                    card.spawn((Node { width: px(10.0), height: px(10.0), margin: UiRect::top(px(4.0)), align_self: AlignSelf::FlexStart, flex_shrink: 0.0, border_radius: BorderRadius::all(px(5.0)), ..default() }, BackgroundColor(ink), Pickable::IGNORE));
                    card.spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(3.0), flex_shrink: 1.0, ..default() }, Pickable::IGNORE)).with_children(|c| {
                        // One line, being what happened; More opens the rest (contract 473M point 3).
                        let (head, rest) = said_split(&doc.message);
                        c.spawn((text(fonts, head, 12.5, Weight::Semibold, ink), Pickable::IGNORE));
                        if doc.card_more {
                            for line in &rest {
                                c.spawn((text(fonts, line.clone(), 12.5, Weight::Regular, theme::ink()), Pickable::IGNORE));
                            }
                        }
                        let earlier = doc.glass.waiting;
                        if !rest.is_empty() || earlier > 0 {
                            c.spawn(Node { column_gap: px(4.0), ..default() }).with_children(|row| {
                                if !rest.is_empty() {
                                    let word = if doc.card_more { "Less" } else { "More" };
                                    let mut e = button(row, fonts, word, "", false);
                                    e.insert((Named { name: format!("Card {word}"), scrolls: false }, BackgroundColor(theme::accent_glass()), BorderColor::all(theme::accent())));
                                    on_click(&mut e, |doc| {
                                        doc.card_more = !doc.card_more;
                                        doc.touch();
                                    });
                                }
                                // The messages this one took the place of before they were put away: how many, and the way to them (point 2).
                                if earlier > 0 {
                                    let mut e = button(row, fonts, &earlier_said(earlier), "", false);
                                    e.insert(Named { name: "Earlier messages".to_string(), scrolls: false });
                                    on_click(&mut e, |doc| {
                                        doc.glass.waiting = 0;
                                        doc.glass.menu = Some(crate::clusters::Menu::Messages);
                                        doc.touch();
                                    });
                                }
                            });
                        }
                        // A scan that came in with its way up in doubt: one button, under the
                        // message, brings it in again turned (call 161).
                        if doc.scan_side.as_ref().is_some_and(|(_, _, step)| *step == doc.draw.edits) {
                            c.spawn(Node::default()).with_children(|row| {
                                let mut e = button(row, fonts, "It is lying on its side: stand it up", "", false);
                                e.insert((Named { name: "It is lying on its side: stand it up".to_string(), scrolls: false }, BackgroundColor(theme::accent_glass()), BorderColor::all(theme::accent())));
                                on_click(&mut e, crate::bring::stand_it_up);
                            });
                        }
                    });
                    // The mark at the card's corner that puts it away (call 169).
                    card.spawn(Node { align_self: AlignSelf::FlexStart, flex_shrink: 0.0, ..default() }).with_children(|corner| {
                        let mut e = theme::flat_button(corner, fonts, "\u{00D7}", "", false);
                        e.insert(Named { name: "Put the message away".to_string(), scrolls: false });
                        on_click(&mut e, |doc| {
                            doc.card_away = true;
                            doc.glass.waiting = 0;
                            doc.touch();
                        });
                    });
                });
    }
}

/// The card over the model that says in full what the bar cannot hold, and anything that
/// went wrong. It can be put away by its mark or by Esc (call 169, the fixed rule).
/// There is a message to say (its card is spawned, and the status line's control for it, and `message_display` shows the one or the other).
pub fn message_exists(doc: &Doc) -> bool {
    !doc.hint_only && !doc.message.trim().is_empty()
}

/// A box on the model window in the panels' own units: left, top, width, height.
pub type Spot = [f32; 4];

/// How many square units of `a` lie on `b` (nothing for less than a unit each way).
fn lies_on(a: Spot, b: Spot) -> f32 {
    let w = (a[0] + a[2]).min(b[0] + b[2]) - a[0].max(b[0]);
    let h = (a[1] + a[3]).min(b[1] + b[3]) - a[1].max(b[1]);
    if w > 1.0 && h > 1.0 { w * h } else { 0.0 }
}

/// Where what was said stands (call 472, point 3): at the foot, where the layout puts it (`None`), unless that lies on the thing picked; then at
/// whichever edge lies on it least, then on the least of the other floating things, then on the least of what is drawn. `home` is the card's box at
/// the foot, `window` the window's size.
pub fn said_place(home: Spot, window: [f32; 2], picked: Option<Spot>, drawn: Option<Spot>, floats: &[Spot]) -> Option<[f32; 2]> {
    let (w, h) = (home[2], home[3]);
    let m = crate::clusters::MARGIN;
    let under = m + crate::clusters::CLUSTER_H + 8.0;
    let [ww, wh] = window;
    let places = [
        [home[0], home[1]],
        [(ww - w) / 2.0, under],
        [(ww - w) / 2.0, m],
        [home[0], under + 48.0],
        [ww - m - w, wh - m - crate::clusters::CLUSTER_H - 8.0 - h],
        [ww - m - w, home[1]],
    ];
    // Least on the picked thing first: nothing else is weighed against it; then the other floating things; then what is drawn. A card that lies
    // on none of the three at the foot stays there, and one that no other place betters stays there too.
    let weigh = |at: [f32; 2]| {
        let spot = [at[0], at[1], w, h];
        (picked.map_or(0.0, |p| lies_on(spot, p)), floats.iter().map(|f| lies_on(spot, *f)).sum::<f32>(), drawn.map_or(0.0, |d| lies_on(spot, d)))
    };
    let mut best = (weigh(places[0]), 0);
    for (i, at) in places.iter().enumerate().skip(1) {
        let fits = at[0] >= m - 0.5 && at[1] >= m - 0.5 && at[0] + w <= ww - m + 0.5 && at[1] + h <= wh - m + 0.5;
        if fits && weigh(*at) < best.0 {
            best = (weigh(*at), i);
        }
    }
    (best.1 != 0).then(|| places[best.1])
}

/// The box round some points of the model as the window shows them, in the panels' own units.
fn on_screen(camera: &Camera, eye: &GlobalTransform, points: &[Vec3], scale: f32) -> Option<Spot> {
    let mut seen = points.iter().filter_map(|p| camera.world_to_viewport(eye, *p).ok()).map(|q| q / scale);
    let first = seen.next()?;
    let (lo, hi) = seen.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p)));
    Some([lo.x, lo.y, hi.x - lo.x, hi.y - lo.y])
}

/// The corners of what is drawn of the job: its walls, floors and things set down (a run is thin and a roof is over them).
fn drawn_corners(doc: &Doc, snap: &Snapshot) -> Vec<Vec3> {
    let mut out = Vec::new();
    for p in &snap.drawn {
        match &p.shape {
            // To a wall's faces, not its centerline: a footing, which is held as a wall is, stands well out past it.
            Shape::Wall { a, b, base, height, thickness, .. } => {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let long = dx.hypot(dy).max(1e-9);
                let (nx, ny) = (-dy / long * thickness / 2.0, dx / long * thickness / 2.0);
                for q in [a, b] {
                    for side in [-1.0, 1.0] {
                        out.extend([*base, base + height].map(|z| to_view(doc.origin, [q[0] + nx * side, q[1] + ny * side, z])));
                    }
                }
            }
            Shape::Floor { boundary, top, .. } => out.extend(boundary.iter().map(|q| to_view(doc.origin, [q[0], q[1], *top]))),
            Shape::Box { at, size, .. } => out.extend([0.0, size[2]].map(|z| to_view(doc.origin, [at[0], at[1], at[2] + z]))),
            Shape::Run { .. } => {}
        }
    }
    out
}

/// Where the card or the strip stands, set on its node in place.
fn stand(node: &mut Mut<Node>, at: Option<[f32; 2]>, inset: f32, size: [f32; 2], window: [f32; 2]) {
    let m = crate::clusters::MARGIN;
    // In the foot's column, which begins a margin in and ends a margin above the window's foot.
    let (kind, left, bottom, margin) = match at {
        Some([x, y]) => (PositionType::Absolute, px(x - m), px(window[1] - m - (y + size[1])), px(0.0)),
        None => (PositionType::Relative, Val::Auto, Val::Auto, px(inset)),
    };
    if node.position_type != kind || node.left != left || node.bottom != bottom || node.margin.left != margin {
        node.position_type = kind;
        node.left = left;
        node.bottom = bottom;
        node.margin.left = margin;
    }
}

/// Which of the two shows: the card above the tools while it is up, else the status line's control. Set on the nodes in place, with nothing taken
/// down (call 255, point 1). Where it stands is set in place too: clear of the thing being worked (call 472, point 3; `said_place`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn message_display(
    doc: Res<Doc>,
    mut cards: Query<(Entity, &mut Node, &ComputedNode, &UiGlobalTransform), (With<theme::MessageCard>, Without<theme::LastMessage>)>,
    mut last: Query<(Entity, &mut Node, &ComputedNode, &UiGlobalTransform), (With<theme::LastMessage>, Without<theme::MessageCard>)>,
    floats: Query<(Entity, &ComputedNode, &UiGlobalTransform, &ComputedUiTargetCamera, &InheritedVisibility), With<theme::Floating>>,
    cameras: Option<Res<Cameras>>,
    snap: Option<Res<Snapshot>>,
    scene: Query<(&Camera, &GlobalTransform), With<MainCamera>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Option<Res<UiScale>>,
    mut home: Local<Vec<(Entity, Spot)>>,
) {
    let up = message_card_up(&doc);
    let aside = said_aside(&doc);
    let scale = ui.map_or(1.0, |u| u.0).max(0.1);
    let window = windows.single().map(|w| [w.width() / scale, w.height() / scale]).ok();
    let shown: Vec<Entity> = cards.iter().map(|c| c.0).chain(last.iter().map(|c| c.0)).collect();
    home.retain(|(e, _)| shown.contains(e));
    // What is picked and what is drawn, where the view shows them now, and the other floating things' boxes.
    let (mut picked, mut drawn) = (None, None);
    if let (Some(snap), Ok((camera, eye))) = (snap.as_deref(), scene.single()) {
        if let Some(path) = &doc.selected {
            picked = on_screen(camera, eye, &crate::scene::corners_of(&doc, snap, path), scale);
        }
        drawn = on_screen(camera, eye, &drawn_corners(&doc, snap), scale);
    }
    let boxes: Vec<Spot> = floats
        .iter()
        .filter(|(e, node, _, target, visible)| !shown.contains(e) && visible.get() && node.size.x > 0.0 && cameras.as_ref().is_some_and(|c| target.get() == Some(c.ui)))
        .map(|(_, node, place, _, _)| {
            let (c, size) = (place.translation * node.inverse_scale_factor, node.size * node.inverse_scale_factor);
            [c.x - size.x / 2.0, c.y - size.y / 2.0, size.x, size.y]
        })
        .collect();
    let inset = said_inset(&doc);
    let mut set = |entity: Entity, mut node: Mut<Node>, computed: &ComputedNode, place: &UiGlobalTransform, want: Display| {
        if node.display != want {
            node.display = want;
        }
        let size = computed.size * computed.inverse_scale_factor;
        if want == Display::None || size.x <= 0.0 {
            return;
        }
        let c = place.translation * computed.inverse_scale_factor;
        let here = [c.x - size.x / 2.0, c.y - size.y / 2.0, size.x, size.y];
        // Where the layout put it at the foot is read while it stands there.
        if node.position_type == PositionType::Relative {
            match home.iter_mut().find(|(e, _)| *e == entity) {
                Some(h) => h.1 = here,
                None => home.push((entity, here)),
            }
        }
        let Some(window) = window else { return };
        let Some(at_foot) = home.iter().find(|(e, _)| *e == entity).map(|(_, h)| [h[0], h[1], size.x, size.y]) else { return };
        stand(&mut node, said_place(at_foot, window, picked, drawn, &boxes), inset, [size.x, size.y], window);
    };
    for (e, node, computed, place) in &mut cards {
        set(e, node, computed, place, if up && !aside { Display::Flex } else { Display::None });
    }
    for (e, node, computed, place) in &mut last {
        // A message that is gone (one that named a view the view has left: call 487 point 3) leaves no empty line at the foot.
        set(e, node, computed, place, if up || aside || !message_exists(&doc) { Display::None } else { Display::Flex });
    }
}

pub fn message_card_up(doc: &Doc) -> bool {
    message_up(doc) && one_card(doc).is_none_or(|c| c == Stands::Message)
}

/// A message is up: on its card, or in the status line where another card has the room (contract 490S point 2).
fn message_up(doc: &Doc) -> bool {
    // Every message is said once, on the card, and goes by itself (call 240, point 7); a card put away, or one that has gone, is read again
    // from the status line.
    // With a drawing tool in hand a plain confirmation does not stand over the drawing: it is in the status line (call 250, tracew).
    !doc.card_away && !doc.hint_only && !doc.message.trim().is_empty() && !(doc.draw.tool.is_some() && plain(doc))
}

/// A plain confirmation ("Saved.", "Opened.") goes by itself after a few seconds; a message that refuses, asks, or says something was left out
/// or not read stays until its mark or Esc puts it away or the person's next act on the model does (call 248, point 4: import loss is
/// reported, never silent, and a card that leaves is silent to a person who looked away).
fn plain(doc: &Doc) -> bool {
    let said = doc.message.to_lowercase();
    doc.tone == Tone::Done && doc.message.lines().count() <= 1 && !["left out", "not read", "not been read", "could not", "cannot", "lost", "missing"].iter().any(|w| said.contains(w))
}

/// What stood when a message was said, for telling when what it names no longer does (contract 473M point 1).
#[derive(Clone, Debug, PartialEq)]
pub struct About {
    picked: Vec<String>,
    tool: Option<crate::tools::Tool>,
    entry: Option<Entry>,
    choosing: bool,
    marking: bool,
    /// On plan, on foot, on the bench.
    looking: (bool, bool, bool),
    edits: u64,
    edited: bool,
    guide_away: bool,
    /// Where the view stands, or is going: read each frame until it has come to rest.
    view: Option<crate::nav::Pose>,
}

impl About {
    pub fn of(doc: &Doc, view: Option<crate::nav::Pose>) -> About {
        About {
            picked: doc.all_selected(),
            tool: doc.draw.tool,
            entry: doc.entry.as_ref().map(|e| e.0),
            choosing: doc.choosing,
            marking: doc.marking.is_some(),
            looking: (doc.plan, doc.walk, doc.bench.is_some()),
            edits: doc.draw.edits as u64,
            edited: doc.edited,
            guide_away: doc.glass.guide_away,
            view,
        }
    }
}

/// Whether a name stands in a text whole: "wall 1" is not in "wall 12".
fn holds_word(text: &str, name: &str) -> bool {
    let (text, name) = (text.to_lowercase(), name.to_lowercase());
    !name.is_empty() && text.match_indices(&name).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(char::is_alphanumeric) && !text[at + name.len()..].chars().next().is_some_and(char::is_alphanumeric)
    })
}

/// Two poses a person would call the same view.
fn same_view(a: &crate::nav::Pose, b: &crate::nav::Pose) -> bool {
    let far = a.distance.max(1.0);
    a.target.distance(b.target) < far * 0.02 && (a.yaw - b.yaw).abs() < 0.03 && (a.pitch - b.pitch).abs() < 0.03 && (a.distance / b.distance.max(0.01) - 1.0).abs() < 0.03
}

/// A message that says what to do next ("Click the wall's face ...", "Press Enter ..."), and not only what was done.
fn says_what_to_do(doc: &Doc) -> bool {
    doc.tone == Tone::Ask || doc.message.split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w.to_lowercase().as_str(), "click" | "press" | "type" | "pick" | "next"))
}

/// Whether the message names the view ("The whole job, in view.", "North is up.", "On plan: ...").
fn of_the_view(message: &str) -> bool {
    let first = message.lines().next().unwrap_or("");
    first.ends_with("in view.") || first == "North is up."
}

/// Whether what the message names is no longer so: the thing it names is unpicked, the tool or the field it speaks of is put away, the step it
/// asks for is done, the view it names has moved (contract 473M point 1). What was done stays said, until something else is.
pub fn no_longer_so(doc: &Doc, was: &About, now: &About) -> bool {
    let said = &doc.message;
    if of_the_view(said) {
        return was.looking != now.looking || matches!((&was.view, &now.view), (Some(a), Some(b)) if !same_view(a, b));
    }
    if (said.starts_with("On plan") || said.starts_with("In 3D") || said.starts_with("On foot")) && was.looking != now.looking {
        return true;
    }
    // A thing by its name, or by its place in the job (which the screen says as its name).
    let names = |path: &String| holds_word(said, path) || holds_word(&theme::spoken(said), &theme::spoken(path));
    if was.picked.iter().any(|p| !now.picked.contains(p) && names(p)) {
        return true;
    }
    let asks = doc.tone == Tone::Ask || doc.tone == Tone::Refused;
    if (asks || says_what_to_do(doc)) && ((was.tool.is_some() && was.tool != now.tool) || (was.entry.is_some() && was.entry != now.entry) || (was.choosing && !now.choosing) || (was.marking && !now.marking)) {
        return true;
    }
    // A step done, or the line that says it put away; a job saved since it was said not to be.
    (says_what_to_do(doc) && (was.edits != now.edits || (!was.guide_away && now.guide_away))) || (asks && was.edited && !now.edited)
}

/// Where a slab's edge is measured to: the word on its button, and the word the model has for it.
pub const EDGES: [(&str, &str); 2] = [("Outside face", "outside face"), ("Centerline", "center lines")];

/// The slab's edge picked on its panel, as `set <floor> edge` does it: Assumed, as every value entered on screen is.
fn floor_edge(doc: &mut Doc, word: &str) {
    let Some(sel) = doc.selected.clone() else { return };
    match buildos_world::editing::floor_edge(&mut doc.job, &sel, word, buildos_world::editing::Entered { status: Status::Assumed, source: crate::model::PRICED }) {
        Ok(said) => {
            doc.job.derive();
            doc.edit("moved the slab's edge");
            doc.say(Tone::Done, format!("Slab edge to the {}.\n{}", edge_said(word), said.join("\n")));
        }
        Err(why) => crate::tools::cant(doc, "move the slab's edge", why),
    }
    doc.redraw();
}

/// How many messages gave way to the one that is up, as the card says it.
fn earlier_said(n: usize) -> String {
    format!("{n} earlier")
}

/// The message that is up gives way to a newer one (contract 473M point 2: one card at a time). One that would have stayed until it was put
/// away is counted, unless what it named was no longer so or the person has acted since, which puts it away.
pub fn giving_way(doc: &mut Doc, newer: &str) {
    let up = message_up(doc);
    let now = About::of(doc, None);
    let acted = doc.glass.about.as_ref().is_some_and(|was| was.edits != now.edits || was.picked != now.picked || was.tool.is_some() != now.tool.is_some() || no_longer_so(doc, was, &now));
    let first = doc.message.lines().next().unwrap_or("").trim();
    let same = !first.is_empty() && newer.contains(first);
    if !up || acted {
        doc.glass.waiting = 0;
    } else if !plain(doc) && !same {
        doc.glass.waiting += 1;
    }
    doc.glass.about = None;
}

/// A message is up for a few seconds and then goes by itself, kept in the status line (call 240, point 7). One with a button on it (a scan
/// lying on its side) or opened to its last lines stays until it is answered or put away. Card or strip, one whose words have stopped being so
/// is taken down whole: it is in the Activity log.
pub fn message_goes(mut doc: ResMut<Doc>, buttons: Res<ButtonInput<MouseButton>>, orbit: Option<Res<crate::scene::Orbit>>, mut seen: Local<(String, Option<std::time::Instant>, (u64, Option<String>, bool))>) {
    let held = buttons.any_pressed([MouseButton::Left, MouseButton::Right, MouseButton::Middle]);
    if message_exists(&doc) {
        let now = About::of(&doc, orbit.as_ref().map(|o| o.pose()));
        // The view goes on to where the message says it went: until the flight ends it is read again.
        let flying = orbit.as_ref().is_some_and(|o| o.flight.is_some());
        match doc.glass.about.clone() {
            // (Read from the frame it comes to rest: a slow machine carries a whole flight in one frame.)
            None if flying && of_the_view(&doc.message) => {}
            None => doc.bypass_change_detection().glass.about = Some(now),
            Some(was) if flying && of_the_view(&doc.message) => doc.bypass_change_detection().glass.about = Some(About { view: now.view, ..was }),
            // Not while a button is held: the panels are made again, and a press that spans that is lost (call 255, point 1).
            Some(was) if !held && no_longer_so(&doc, &was, &now) => {
                doc.message.clear();
                doc.card_away = true;
                doc.card_more = false;
                doc.glass.waiting = 0;
                doc.glass.about = None;
                doc.touch();
            }
            _ => {}
        }
    }
    if doc.card_away || doc.message.trim().is_empty() || doc.hint_only {
        seen.1 = None;
        return;
    }
    let acts = (doc.draw.edits as u64, doc.selected.clone(), doc.draw.tool.is_some());
    if seen.0 != doc.message || seen.1.is_none() {
        seen.0 = doc.message.clone();
        seen.1 = Some(std::time::Instant::now());
        seen.2 = acts;
        return;
    }
    // Anything that has a button on it, or is opened to its last lines, stays until it is answered or put away.
    if doc.card_more || doc.scan_side.is_some() {
        return;
    }
    let by_itself = plain(&doc) && seen.1.is_some_and(|at| at.elapsed().as_secs_f32() > 8.0) && !held;
    // The person's next act on the model puts a message that stayed away: an edit, another thing picked, a tool taken or put down.
    let next_act = seen.2 != acts;
    if by_itself || next_act {
        // What goes by itself changes only itself (call 255, point 1): the flag is set and `message_display` hides the card and shows the status
        // line's control; no panel is taken down, so a press that spans the moment is not lost.
        let doc = doc.bypass_change_detection();
        doc.card_away = true;
        doc.glass.waiting = 0;
        seen.1 = None;
    }
}

/// What a wall's panel says of its gable, where the model gives it one: the figure as written, its unit and its status (call 192).
pub fn gable_stat<'a>(snap: &'a Snapshot, el: &view::ElementRows) -> Option<(String, &'a str, Status)> {
    let g = snap.gables.get(&el.path).filter(|_| el.kind == Kind::Wall)?;
    Some(match g.area.value {
        Some(x) => (view::figure_shown(x, 2), g.area.unit.as_str(), g.area.status),
        None => ("unknown".into(), "", Status::Unknown),
    })
}

/// A floor's edge as a builder says it: the model's "center lines" is the Wall tool's one word.
pub(crate) fn edge_said(line: &str) -> &str {
    if line == buildos_world::building::CENTER_LINES {
        "centerline"
    } else {
        line
    }
}

/// The two figures a wall's panel leads with (call 493, point 4). An outside wall leads with the face that is priced, its
/// outside, and that face's length: siding and sheathing are priced on it, and the panel once led with the smaller figure
/// on the wall's line while the sheet priced this one. A wall with no outside (a partition) leads with its face on its line.
pub(crate) fn wall_lead(outside_net_area: Option<f64>) -> &'static [(&'static str, &'static str)] {
    if outside_net_area.is_some_and(|x| x > 0.0) {
        &[("outside_net_area", "Outside face"), ("outside_length", "Length")]
    } else {
        &[("net_area", "One face"), ("plan_length", "Length")]
    }
}

/// A roof's overhang and its height above plate where it holds none of its own yet (call 505), each to be typed: what it is read
/// as until then. One it holds is a row as any other length is.
fn roof_lengths(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, el: &view::ElementRows) {
    let world = &doc.job.world;
    let its = doc.job.order.iter().find(|e| world.get::<buildos_world::Node>(**e).is_some_and(|n| n.path == el.path));
    let Some(f) = its.and_then(|e| world.get::<buildos_world::Footprint>(*e)) else { return };
    let plate = buildos_world::building::plate_of(f);
    for (what, held, read) in [("overhang", &f.overhang, buildos_world::building::overhang_of(f)), ("height above plate", &f.height_above_plate, Some(plate))] {
        if held.is_some() {
            continue;
        }
        let (said, status, source) = match read.and_then(|v| v.feet().map(|x| (units::length_said(x), v.status, v.source))) {
            Some(read) => read,
            None => ("none said".to_string(), Status::Unknown, String::new()),
        };
        let path = el.path.clone();
        on_click(&mut property(p, fonts, &pretty(what), said, status, &source, "", "Measure"), move |doc| {
            doc.open(Entry::Measure, "");
            doc.measuring = Some((path.clone(), what.to_string(), true));
        });
        if matches!(doc.entry, Some((Entry::Measure, _))) && doc.measuring.as_ref().is_some_and(|m| m.0 == el.path && m.1 == what) {
            entry_box(p, fonts, doc, snap);
        }
    }
}

/// One figure of a picked thing's panel: its word, the figure as written, its unit, and how sure it is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Fig {
    pub label: &'static str,
    pub value: String,
    pub unit: String,
    pub status: Status,
}

/// The two figures a footing leads with, and a whole roof its one: each a figure the model works out (contract 472F).
pub(crate) const FOOTING_LEAD: &[(&str, &str)] = &[("plan_length", "Length"), ("volume", "Concrete")];
pub(crate) const ROOF_LEAD: &[(&str, &str)] = &[("squares", "Squares")];

/// The figures under the ones a picked thing leads with (contract 472F, points 1 to 3): a footing's width and depth, a pad's
/// sides and thickness, a wall's height and thickness, a roof's edges by kind, a run's size and system. All are the model's:
/// its figures by name, a run's size in the words of its tag. A figure it has none for says "unknown", and never goes missing.
pub(crate) fn side_figures(snap: &Snapshot, el: &view::ElementRows) -> Vec<Fig> {
    let find = |name: &str| el.rows.iter().find(|r| r.derived && r.label == name);
    let feet = |label: &'static str, name: &str| match find(name).and_then(|r| Some((r.number?, r.status))) {
        // Under a foot it is inches alone, as a footing's depth is said: 10", not 0' 10".
        Some((x, status)) => Fig { label, value: units::feet_as_ft_in(x, 16).trim_start_matches("0' ").to_string(), unit: String::new(), status },
        None => Fig { label, value: "unknown".into(), unit: String::new(), status: Status::Unknown },
    };
    let edge = |label: &'static str, name: &str| match find(name).and_then(|r| Some((r.number?, r.unit.clone(), r.status))) {
        // A roof with no valley has none of it, and says so.
        Some((x, _, status)) if x == 0.0 => Fig { label, value: "none".into(), unit: String::new(), status },
        Some((x, unit, status)) => Fig { label, value: view::figure_shown(x, 2), unit, status },
        None => Fig { label, value: "unknown".into(), unit: String::new(), status: Status::Unknown },
    };
    match el.kind {
        Kind::Footing => vec![feet("Width", "width"), feet("Depth", "depth")],
        Kind::PadFooting => vec![feet("Width", "width"), feet("Length", "length"), feet("Thickness", "thickness")],
        Kind::Wall => vec![feet("Height", "height"), feet("Thickness", "thickness")],
        // A door's and an opening's are its type's, each as sure as it is there. (The model holds no rough opening.)
        Kind::Door | Kind::Opening => vec![feet("Width", "width"), feet("Height", "height")],
        Kind::Roof => vec![edge("Eave", "eave_length"), edge("Ridge", "ridge_length"), edge("Hip", "hip_length"), edge("Valley", "valley_length"), edge("Rake", "rake_length")],
        k if k.is_segment() => {
            let Some(p) = snap.drawn.iter().find(|p| p.path == el.path) else { return Vec::new() };
            // As sure as the type it is of: its type is what gives its size.
            let sure = el.rows.iter().find(|r| r.label == "type").map_or(p.status, |r| r.status);
            let (size, status) = match &p.shape {
                Shape::Run { round, rect, .. } if round.is_some() || rect.is_some() => (buildos_world::building::run_tag(None, *round, *rect, None).unwrap_or_default(), sure),
                _ => ("unknown".to_string(), Status::Unknown),
            };
            let system = match p.system.as_ref().and_then(|s| snap.system(s)) {
                Some(s) => (pretty(&s.name), Status::Known),
                None => ("none".to_string(), Status::Known),
            };
            vec![Fig { label: "Size", value: size, unit: String::new(), status }, Fig { label: "System", value: system.0, unit: String::new(), status: system.1 }]
        }
        _ => Vec::new(),
    }
}

/// A whole roof's pitch: its planes' own, each once, the steepest first ("8:12, 4:12"). A plane with none entered says so.
pub(crate) fn roof_pitch(snap: &Snapshot, el: &view::ElementRows) -> Fig {
    let mut found: Vec<(Option<f64>, Status)> = Vec::new();
    if snap.roof_path == el.path {
        found.extend(snap.planes.iter().map(|p| (p.pitch, p.pitch_status)));
    } else {
        // A roof the window does not hold the planes of: as its edges are entered. A gable end has no pitch of its own.
        for r in el.rows.iter().filter(|r| r.label.starts_with("edge ") && r.text != "gable") {
            found.push((theme::trade(&r.text).strip_suffix(":12").and_then(|x| x.parse().ok()), r.status));
        }
    }
    let status = found.iter().map(|f| if f.0.is_none() { Status::Unknown } else { f.1 }).max().unwrap_or(Status::Unknown);
    let mut rises: Vec<f64> = found.iter().filter_map(|f| f.0).collect();
    rises.sort_by(|a, b| b.total_cmp(a));
    rises.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    let mut said: Vec<String> = rises.iter().map(|r| theme::pitch_text(*r)).collect();
    if found.is_empty() || found.iter().any(|f| f.0.is_none()) {
        said.push("not entered".into());
    }
    Fig { label: "Pitch", value: said.join(", "), unit: String::new(), status }
}

/// What a run is in the same space as, a line for each, in the clash list's words, and how sure that is (contract 472F, point 3).
pub(crate) fn in_a_clash(snap: &Snapshot, path: &str) -> Vec<(String, Status)> {
    let Some(Ok(found)) = &snap.clashes else { return Vec::new() };
    let here = found.in_the_same_space();
    found
        .found
        .iter()
        .enumerate()
        .filter(|(_, c)| (c.a == path || c.b == path) && here.iter().any(|h| std::ptr::eq(*h, *c)))
        .map(|(i, c)| (snap.clash_pairs.get(i).cloned().unwrap_or_else(|| format!("{} and {}", c.a_name, c.b_name)), c.status))
        .collect()
}

pub fn stat(p: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str, value: String, unit: &str, status: Status) {
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_grow: 1.0, flex_basis: px(0.0), ..default() }).with_children(|s| {
        s.spawn(text(fonts, label, 11.0, Weight::Medium, theme::ink_soft()));
        s.spawn(Node { align_items: AlignItems::Center, column_gap: px(6.0), ..default() }).with_children(|v| {
            theme::sure_mark(v, status);
            v.spawn(text(fonts, value, 15.0, Weight::Semibold, theme::figure_ink(status)));
            if !unit.is_empty() {
                v.spawn(text(fonts, unit, 11.0, Weight::Medium, theme::ink_soft()));
            }
        });
    });
}

/// A small figure under a label, three to a row: what the price is made of.
pub(crate) fn small_stat(p: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str, value: String, status: Status) {
    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(1.0), flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_children(|s| {
        s.spawn((text(fonts, label, 11.0, Weight::Medium, theme::ink_soft()), TextLayout::no_wrap()));
        s.spawn(Node { align_items: AlignItems::Center, column_gap: px(5.0), ..default() }).with_children(|v| {
            theme::sure_mark(v, status);
            v.spawn((text(fonts, value, 13.0, Weight::Semibold, theme::figure_ink(status)), TextLayout::no_wrap()));
        });
    });
}

/// One value: its name, its flag, what it is, and under it where it came from, or for a
/// worked-out figure, how. A long value takes its own line. `act`, when there is one,
/// is what a click on the row does ("Measure"), said at the row's foot.
pub(crate) fn property<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, value: String, status: Status, basis: &str, note: &str, act: &str) -> EntityCommands<'a> {
    // A value that is not known says why once: "Cost code  Unknown  not coded", not
    // "Unknown ... unknown" with the reason in small type under it (J22B-26).
    let (value, basis) = if status == Status::Unknown && value.eq_ignore_ascii_case("unknown") && !basis.is_empty() && basis.chars().count() <= 24 { (basis.to_string(), "") } else { (value, basis) };
    // How an edge of a roof rises is its pitch, and says so: "Edge 1  5:12" left a
    // builder to guess what 5:12 was of (call 96).
    let value = if label.to_lowercase().starts_with("edge ") && value.ends_with(":12") { format!("{value} pitch") } else { value };
    let long = value.chars().count() > 24;
    // "The line "..." " says in words what the cost line below it says: said once (call 248, M5).
    let basis = if basis.to_lowercase().starts_with("the line \"") { "its line item, below" } else { basis };
    // A cost code not set is how the job is filed, not a doubt about the building: it
    // is said in quiet ink with no mark (call 118). Its status in the job is as it was.
    let quiet = status == Status::Unknown && label.eq_ignore_ascii_case("cost code");
    let ink = if quiet { theme::ink_faint() } else { theme::figure_ink(status) };
    let mut row = p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(4.0)), row_gap: px(2.0), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(theme::rule())));
    if !act.is_empty() {
        row.insert(Named { name: theme::spoken(label), scrolls: true });
    }
    row.with_children(|r| {
        r.spawn((Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }, Pickable::IGNORE)).with_children(|top| {
            top.spawn((text(fonts, label, 12.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap(), Pickable::IGNORE));
            top.spawn(Node { flex_grow: 1.0, ..default() });
            // The mark of how sure stands right before the figure it is of (call 248, point 2).
            if !quiet && !long {
                theme::sure_mark(top, status);
            }
            if !long {
                top.spawn((text(fonts, value.clone(), 12.0, if quiet { Weight::Regular } else { Weight::Medium }, ink), TextLayout::no_wrap(), Pickable::IGNORE));
            }
        });
        if long {
            r.spawn((Node { align_items: AlignItems::Center, column_gap: px(6.0), ..default() }, Pickable::IGNORE)).with_children(|v| {
                if !quiet {
                    theme::sure_mark(v, status);
                }
                v.spawn((text(fonts, value, 12.0, Weight::Medium, ink), Pickable::IGNORE));
            });
        }
        if !basis.is_empty() || !act.is_empty() {
            r.spawn((Node { align_items: AlignItems::FlexStart, column_gap: px(8.0), ..default() }, Pickable::IGNORE)).with_children(|foot| {
                foot.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child((text(fonts, basis, 11.0, Weight::Regular, theme::ink_faint()), Pickable::IGNORE));
                if !act.is_empty() {
                    // A small round button, washed in the accent: not a hard hairline box
                    // (VISUAL.md A4; J22B-1).
                    foot.spawn((theme::rounded(Node { flex_shrink: 0.0, padding: UiRect::axes(px(8.0), px(1.5)), ..default() }, 9.0), BackgroundColor(theme::accent_wash()), Pickable::IGNORE)).with_child((text(fonts, act, 11.0, Weight::Semibold, theme::accent()), TextLayout::no_wrap(), Pickable::IGNORE));
                }
            });
        }
        if !note.is_empty() {
            r.spawn((text(fonts, note, 13.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
        }
    });
    row
}

/// Whether the Work row of `actions` has anything in it for a thing of this kind: what `actions` puts there, in its order.
fn work_row_holds(snap: &Snapshot, kind: Kind) -> bool {
    snap.rises_from.is_some() || matches!(kind, Kind::Wall | Kind::Door | Kind::Window | Kind::Floor | Kind::Footing) || buildos_world::check::takes_work(kind)
}

/// What can be done to what is selected, as buttons: each says the key that does the same.
/// Move and Delete are on the build bar, once, for everything.
/// `part` 0 is what prices the thing (the Price row), 1 is what is done to it (the Work row).
pub(crate) fn actions(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, el: &view::ElementRows, part: u8) {
    let line = |p: &mut ChildSpawnerCommands, build: &dyn Fn(&mut ChildSpawnerCommands)| {
        p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| build(r));
    };
    let press = |r: &mut ChildSpawnerCommands, label: &str, key: &str, code: KeyCode| {
        on_click(&mut button(r, fonts, label, key, false), move |doc| doc.press(code));
    };
    // A roof plane worked out from its roof's outline: its pitch, its eave, its gable.
    if part == 1 && snap.rises_from.is_some() {
        line(p, &|r| {
            press(r, "Pitch", "P", KeyCode::KeyP);
            press(r, "Steeper", "=", KeyCode::Equal);
            press(r, "Flatter", "-", KeyCode::Minus);
            press(r, "Move eave", "M", KeyCode::KeyM);
            press(r, "Eave out 6 in", "]", KeyCode::BracketRight);
            press(r, "Eave in 6 in", "[", KeyCode::BracketLeft);
            press(r, "Gable", "G", KeyCode::KeyG);
            // The roof the plane is part of, to have it in hand (to delete it, to
            // measure its eave height): nothing on the model picked it (J27A-20).
            if !snap.roof_path.is_empty() {
                let roof = snap.roof_path.clone();
                on_click(&mut button(r, fonts, "Whole roof", "", false), move |doc| doc.select(&roof));
            }
        });
    }
    // A thing set down is turned a quarter at a time, to face the room.
    if part == 1 && matches!(el.kind, Kind::Fixture | Kind::Equipment | Kind::Furnishing) {
        line(p, &|r| press(r, "Turn a quarter", "Q", KeyCode::KeyQ));
    }
    // What the work does to a thing that is built: stays, comes down, or is new (call 149).
    // The one that holds is lit. A thing that carries cost lines is asked what is to
    // become of them, in the row's place.
    if part == 1 && matches!(el.kind, Kind::Wall | Kind::Door | Kind::Window | Kind::Floor | Kind::Footing) {
        line(p, &|r| {
            let (path, kind) = (el.path.clone(), el.kind);
            on_click(&mut button(r, fonts, "Select all on this level", "", false), move |doc| crate::tools::select_all_on_level(doc, &path, kind));
        });
    }
    if part == 1 && buildos_world::check::takes_work(el.kind) {
        use buildos_world::{editing::ItsLines, WorkStatus};
        let now = snap.work.get(&el.path).copied().unwrap_or(WorkStatus::New);
        let asked = doc.marking.as_ref().filter(|(path, _)| *path == el.path).map(|(_, status)| *status);
        p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|r| {
            match asked {
                Some(status) => {
                    on_click(&mut button(r, fonts, "Take its lines off", "", false), move |doc| crate::tools::mark_work(doc, status, ItsLines::Clear));
                    on_click(&mut button(r, fonts, "Keep its lines", "", false), move |doc| crate::tools::mark_work(doc, status, ItsLines::Keep));
                }
                None => {
                    for (label, status) in [("Existing", WorkStatus::Existing), ("To demolish", WorkStatus::Demolish), ("New work", WorkStatus::New)] {
                        on_click(&mut button(r, fonts, label, "", now == status), move |doc| crate::tools::mark_work(doc, status, ItsLines::Ask));
                    }
                }
            }
        });
    }
    if part == 1 {
        return;
    }
    // A drawing is a sheet under the tracing: it has no condition, no price and no
    // material, and is offered none.
    // Nor does a level, a system, a type, a material or a condition: lines are priced
    // on what is built, and on the job itself (its general conditions).
    let made = !matches!(el.kind, Kind::Drawing | Kind::Prior | Kind::Bid | Kind::Job | Kind::Condition | Kind::Material | Kind::Type | Kind::System | Kind::Storey);
    let built = made || el.kind == Kind::Job;
    line(p, &|r| {
        if built {
            press(r, "Assembly", "C", KeyCode::KeyC);
        }
        // Only what can carry an allowance is offered one, in the unit it is priced by.
        if let Some((_, unit)) = el.kind.allowance_by() {
            press(r, &format!("Allowance, $/{unit}"), "B", KeyCode::KeyB);
        }
        if built {
            press(r, "Unit cost", "U", KeyCode::KeyU);
            on_click(&mut button(r, fonts, "Add line item", "", matches!(doc.entry, Some((Entry::Line, _)))), |doc| {
                doc.open_form(Entry::Line, vec![String::new(); 3], 0);
                doc.say(Tone::Done, "Line item: type what it is, what it is priced by, and its cost type. Enter on the last adds it.");
            });
        }
        // Only what is built is made of a material, and carries labor of its own.
        if made {
            press(r, "Material", "N", KeyCode::KeyN);
            press(r, "Labor on or off", "L", KeyCode::KeyL);
        }
    });
    if matches!(doc.entry, Some((Entry::Pitch | Entry::Move | Entry::Allowance | Entry::UnitCost | Entry::Quantity | Entry::StretchOut | Entry::Rate | Entry::Division | Entry::Material, _))) {
        entry_box(p, fonts, doc, snap);
    }
    // The thing's lines with no price, to pick the one the price is for: the field opens on the first of them, and brick just put on
    // a wall was behind its studs (call 464, C). What is typed so far goes with the pick.
    if matches!(doc.entry, Some((Entry::UnitCost, _))) {
        let bare = lines_to_price(snap, &el.path);
        if bare.len() > 1 {
            heading(p, fonts, "Not priced");
            for l in bare {
                let line = l.description.clone();
                row(p, doc.entry_line.as_deref() == Some(line.as_str()), format!("Price {line}"), move |doc| {
                    let typed = match &doc.entry {
                        Some((Entry::UnitCost, typed)) => typed.clone(),
                        _ => String::new(),
                    };
                    doc.open(Entry::UnitCost, typed);
                    doc.entry_line = Some(line.clone());
                }, |r| {
                    r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, l.description.clone(), 12.0, Weight::Regular, theme::ink()));
                });
            }
        }
    }
    // A cost line being added to this thing: three fields, and under them the thing's
    // own takeoff figures to price it by, each a click.
    if matches!(doc.entry, Some((Entry::Line, _))) {
        let figures: Vec<&view::Row> = el.rows.iter().filter(|r| r.derived && r.number.is_some() && !r.unit.starts_with('$') && r.unit != "$").collect();
        let by = figures.first().map(|r| pretty(&r.label).to_lowercase()).unwrap_or_else(|| "1".to_string());
        heading(p, fonts, &format!("A line item on {}", el.name));
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4.0), padding: UiRect::vertical(px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|f| {
            for (i, (label, like)) in [("What it is", "Siding labor"), ("Priced by", by.as_str()), ("Cost type", "labor at 40 SF/hr")].into_iter().enumerate() {
                on_click(&mut form_field(f, fonts, doc, true, i, label, like, "", RIGHT_W - 40.0), move |doc| {
                    if let Some((Entry::Line, typed)) = doc.entry.clone() {
                        let mut values = doc.form.clone();
                        let at = doc.form_at;
                        values[at] = typed;
                        doc.open_form(Entry::Line, values, i);
                    }
                });
            }
            f.spawn(text(fonts, "Priced by is one of its own figures (below), a formula, or a measure you type, like 60 SF, which is Assumed until it is measured. A cost type is material, subcontract or general; or in-house work with how fast it goes: labor at 40 SF/hr, fabrication, supervision. Tab or Enter to the next; Enter on the last adds the line. Esc cancels.", 11.0, Weight::Regular, theme::ink_faint()));
        });
        if !figures.is_empty() {
            heading(p, fonts, "Priced by: its own takeoff");
            for r in figures {
                let (label, said) = (pretty(&r.label).to_lowercase(), shown(r));
                let pick = label.clone();
                row(p, false, format!("Priced by {label}"), move |doc| {
                    if let Some((Entry::Line, typed)) = doc.entry.clone() {
                        let mut values = doc.form.clone();
                        let at = doc.form_at;
                        values[at] = typed;
                        values[1] = pick.clone();
                        // On to the cost type, or back to the name if that is still empty.
                        let next = if values[0].trim().is_empty() { 0 } else { 2 };
                        doc.open_form(Entry::Line, values, next);
                    }
                }, |x| {
                    x.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, label.clone(), 12.0, Weight::Regular, theme::ink()));
                    x.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, said, 11.5, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap()));
                });
            }
        }
    }
    // The job's materials, to pick one from: the field asked for "a material of the
    // job, by name" and showed no names (judge 22A, s34). A click puts the name in the
    // field; Enter sets it.
    if matches!(doc.entry, Some((Entry::Material, _))) {
        heading(p, fonts, "Materials of the job");
        if snap.materials.is_empty() {
            p.spawn(Node { padding: UiRect::bottom(px(4.0)), ..default() }).with_child(text(fonts, "This job has no materials yet. Import, Price list brings a supplier's, each with its price.", 11.0, Weight::Regular, theme::ink_faint()));
        }
        for name in snap.materials.iter().take(60) {
            let pick = name.clone();
            row(p, false, format!("Material {name}"), move |doc| {
                doc.open(Entry::Material, pick.clone());
                doc.say(Tone::Done, format!("{pick}: Enter makes it of this."));
            }, |r| {
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, name.clone(), 12.0, Weight::Regular, theme::ink()));
            });
        }
    }
    // The assemblies that go on this kind of thing, to pick one from: each by its name
    // and how many lines it brings. The one the thing has is marked.
    if doc.choosing && built {
        let has = el.rows.iter().find(|r| r.label == "condition").map(|r| r.text.clone());
        let fit: Vec<&(String, Vec<Kind>, usize)> = snap.assemblies.iter().filter(|a| a.1.contains(&el.kind)).collect();
        heading(p, fonts, &format!("Assemblies for a {}", theme::kind_name(el.kind).to_lowercase()));
        p.spawn(Node { padding: UiRect::bottom(px(4.0)), ..default() }).with_child(text(
            fonts,
            if has.is_some() { "Click one to change to it. Lines the two share keep their prices; the rest of the old one's come off." } else { "Click one. Its line items go on, each to be priced on the sheet." },
            11.0,
            Weight::Regular,
            theme::ink_faint(),
        ));
        for (name, _, lines) in fit {
            let mine = has.as_deref() == Some(name.as_str());
            let pick = name.clone();
            row(p, mine, format!("Assembly {name}"), move |doc| {
                doc.give = Some(pick.clone());
                doc.touch();
            }, |r| {
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, name.clone(), 12.0, if mine { Weight::Semibold } else { Weight::Regular }, theme::ink()));
                r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, if mine { "on it now".to_string() } else if *lines == 1 { "1 line".to_string() } else { format!("{lines} lines") }, 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
            });
        }
    }
}

/// A door's two hands, hardware's first, each on its own line with whose it is and how it is read (contract 500W). False where
/// the door has none to say.
fn two_hands(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) -> bool {
    use buildos_world::building::hand::Opens;
    let Some(Opens::Swings(h)) = snap.door.as_ref().map(|d| &d.opens) else { return false };
    property(p, fonts, theme::HARDWARE_HAND, h.hardware().to_string(), h.status, &h.hardware_read(), "", "");
    property(p, fonts, theme::YARD_HAND, h.yard().to_string(), h.status, h.yard_read(), "", "");
    true
}

/// A door's hinge or its swing in the words said at the door, where it is one of the two and somebody has said it.
fn door_fact<'a>(snap: &'a Snapshot, label: &str) -> Option<&'a str> {
    let door = snap.door.as_ref()?;
    match label {
        "hinge" => door.hinge.as_deref(),
        "swing" => door.swing.as_deref(),
        _ => None,
    }
}

/// A door's hand on its panel (contract 485O): both ways the trade says it, then the two facts it is worked from as `show`
/// has them, each turned or marked Known here. A door that does not swing says how it opens, and has neither.
fn door_hand(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot, el: &view::ElementRows) {
    use buildos_world::building::hand::{HAND, OPENS};
    let find = |label: &str| el.rows.iter().find(|r| r.label == label);
    if let Some(row) = find(OPENS) {
        property(p, fonts, "Opens", row.text.clone(), row.status, &row.basis, "", "");
        return;
    }
    let Some(hand) = find(HAND) else { return };
    if !two_hands(p, fonts, snap) {
        property(p, fonts, theme::HAND, hand.text.clone(), hand.status, &hand.basis, "", "");
    }
    for (what, word, flip, set, named_flip, named_known) in [
        ("hinge", "Hinge", theme::FLIP_HINGE, "Set hinge", "Flip its hinge", "Mark hinge Known"),
        ("swing", "Swing", theme::FLIP_SWING, "Set swing", "Flip its swing", "Mark swing Known"),
    ] {
        let fact = find(what);
        // A swing left unsaid can only be told of the wall's line; the row says what is not said and the button sets it.
        let (said, status) = fact.map_or(("not said".to_string(), Status::Unknown), |r| (door_fact(snap, what).map_or_else(|| r.text.clone(), str::to_string), r.status));
        property(p, fonts, word, said, status, fact.map_or("", |r| r.basis.as_str()), "", "");
        p.spawn(Node { margin: UiRect::vertical(px(4.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| {
            let of = el.path.clone();
            let mut turn = button(r, fonts, if status == Status::Unknown { set } else { flip }, "", false);
            turn.insert(Named { name: named_flip.into(), scrolls: true });
            on_click(&mut turn, move |doc| crate::tools::flip_door(doc, &of, what));
            if status == Status::Assumed {
                let of = el.path.clone();
                let mut known = button(r, fonts, "Mark Known", "", false);
                known.insert(Named { name: named_known.into(), scrolls: true });
                on_click(&mut known, move |doc| crate::tools::door_fact_known(doc, &of, what));
            }
        });
    }
}

/// Down the right: what is selected, as fields and buttons; with nothing selected, the job.
pub(crate) fn right(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, plans: &crate::plans::Plans, scrolled: f32) {
    // The panel for a thing begins under the price's cluster and ends above the tools, as tall as its content and no taller (call 240): the outer
    // box only says how much room there is, and takes no press. It does not end higher for the tool's fields: nothing moves for a tool in hand.
    // It ends above the strip of what was said where the strip would reach under it (call 290, point 3: the strip covers nothing).
    let tools_room = (if panels_on(doc)[2] { crate::screen::TOOL_H + 2.0 * crate::screen::DOCK_PAD_Y + 2.0 } else { crate::clusters::CLUSTER_H }) + said_clear(doc);
    p.spawn((Node { position_type: PositionType::Absolute, top: px(crate::clusters::MARGIN + price_cluster_h(doc, snap.verify.questions.len()) + 8.0), bottom: px(crate::clusters::MARGIN + 8.0 + tools_room), right: px(crate::clusters::MARGIN), width: px(if bar_width(doc) < 1440.0 { 300.0 } else { RIGHT_W }), flex_direction: FlexDirection::Column, ..default() }, Pickable::IGNORE)).with_children(|outer| {
    outer.spawn(glass_card(Node { max_height: percent(100.0), width: percent(100.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(6.0)), ..default() })).with_children(|card| {
    card.spawn((
        Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_shrink: 1.0, min_height: px(0.0), padding: UiRect::axes(px(14.0), px(4.0)), overflow: Overflow::scroll_y(), ..default() },
        ScrollPosition(Vec2::new(0.0, scrolled)),
        InspectorScroll,
    ))
    .with_children(|c| {
        c.spawn(thumb(0));
        // The job's overhead or profit, typed while something is selected: its field is
        // here, since the job's own values are not on show.
        if snap.selected.is_some() && matches!(doc.entry, Some((Entry::Overhead | Entry::Profit, _))) {
            entry_box(c, fonts, doc, snap);
        }
        match &snap.selected {
            Some(el) if el.kind == Kind::System => system(c, fonts, snap, el),
            Some(el) if el.kind == Kind::Drawing => {
                selection(c, fonts, doc, snap, el);
                drawing(c, fonts, snap, plans, el);
            }
            Some(el) => {
                selection(c, fonts, doc, snap, el);
                // An item opened to be changed: what it is drawn as and whose trade
                // it is, each picked with a click. (Its sizes are changed on their
                // own rows above.)
                if el.rows.iter().any(|r| r.label == "drawn as") {
                    item_bench(c, fonts, doc, snap, el);
                }
            }
            None => summary(c, fonts, doc, snap),
        }
    });
    more_below(card, fonts, 0);
    });
    });
}

/// The bench an item is changed on: what one of it is drawn as, and which trade's item
/// it is. Each choice is a row; the one it has is marked. A change is the item's, so
/// every one of it already placed follows.
pub(crate) fn item_bench(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, el: &view::ElementRows) {
    use buildos_world::building::forms::{Form, BOX};
    let said = |label: &str| el.rows.iter().find(|r| r.label == label).map(|r| r.text.clone()).unwrap_or_default();
    let (drawn, trade) = (said("drawn as"), said("trade"));
    let hint = |p: &mut ChildSpawnerCommands, words: &str| {
        p.spawn(Node { padding: UiRect::bottom(px(4.0)), ..default() }).with_child(text(fonts, words, 11.0, Weight::Regular, theme::ink_faint()));
    };
    // The bench (call 195): the item looked at alone, on a floor of its own; and the way back to the house.
    let on_the_bench = doc.bench.as_ref().is_some_and(|b| b.item == el.path);
    p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| {
        let at = el.path.clone();
        if on_the_bench {
            on_click(&mut button(r, fonts, "Back to the house", "Esc", false), |doc| {
                doc.bench_ask = Some(crate::bench::Ask::Leave);
                doc.touch();
            });
        } else {
            on_click(&mut button(r, fonts, "Bench", "", false), move |doc| {
                doc.bench_ask = Some(crate::bench::Ask::Enter(at.clone()));
                doc.touch();
            });
        }
    });
    // What it is drawn as, block by block, and how to change it (call 205): on the bench only.
    if on_the_bench {
        if let Some(said) = tables_said("This item", view::tally(std::slice::from_ref(el))) {
            p.spawn(Node { margin: UiRect::top(px(6.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, said, 11.0, Weight::Regular, theme::ink_soft()));
        }
        shape_card(p, fonts, doc, snap);
    }
    // The item itself: called something else, or taken out of the job's library.
    p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| {
        let called = el.name.clone();
        on_click(&mut button(r, fonts, "Rename item", "", false), move |doc| {
            doc.open(Entry::RenameItem, called.clone());
            doc.fresh = true;
            doc.say(Tone::Done, "Rename: type what the item is called. Enter sets it.");
        });
        let (path, called) = (el.path.clone(), el.name.clone());
        on_click(&mut button(r, fonts, "Delete item", "", false), move |doc| {
            match buildos_world::editing::remove(&mut doc.job, &path) {
                Ok(_) => {
                    doc.job.derive();
                    doc.edit("deleted an item");
                    doc.selected = None;
                    doc.say(Tone::Warned, format!("Took the item {called:?} out of the job. Undo brings it back."));
                }
                Err(why) => crate::tools::cant(doc, "delete the item", why),
            }
            doc.redraw();
        });
    });
    if matches!(doc.entry, Some((Entry::RenameItem, _))) {
        entry_box(p, fonts, doc, snap);
    }
    // What the item is priced as (call 196; call 197 point 18): the assembly each of it set down takes, or that it is priced
    // as nothing. A click lists what goes on its kind; picking one is the model's change (`editing::item_priced_as`).
    let priced = el.rows.iter().find(|r| r.label == "priced as").map(|r| r.text.clone());
    let kind = snap.items.iter().find(|i| i.0 == el.path).map(|i| i.2);
    p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::bottom(px(4.0)), margin: UiRect::top(px(12.0)), flex_shrink: 0.0, ..default() }, Named { name: "Priced as row".to_string(), scrolls: true })).with_children(|c| {
        match &priced {
            Some(a) => c.spawn(text(fonts, format!("Each one placed takes the lines of {a:?}."), 12.0, Weight::Medium, theme::ink())),
            None => c.spawn(text(fonts, "Not priced: what is placed from it is in no line and no total until it is priced as an assembly.", 12.0, Weight::Medium, theme::ink_soft())),
        };
    });
    let open = doc.pricing_item.as_deref() == Some(el.path.as_str());
    p.spawn(Node { margin: UiRect::bottom(px(6.0)), flex_shrink: 0.0, ..default() }).with_children(|r| {
        let at = el.path.clone();
        on_click(&mut button(r, fonts, "Priced as", "", open), move |doc| {
            doc.pricing_item = if doc.pricing_item.as_deref() == Some(at.as_str()) { None } else { Some(at.clone()) };
            doc.touch();
        });
    });
    if open {
        let mut goes: Vec<&String> = snap.assemblies.iter().filter(|a| kind.is_some_and(|k| a.1.contains(&k))).map(|a| &a.0).collect();
        goes.sort();
        if goes.is_empty() {
            hint(p, "This job has no assembly that goes on this kind of thing. In the job's menu, under Import, Sample assemblies imports a set.");
        } else {
            hint(p, "Click one: each one placed takes its lines.");
        }
        let mut choices: Vec<(String, Option<String>)> = goes.into_iter().map(|a| (a.clone(), Some(a.clone()))).collect();
        if priced.is_some() {
            choices.push(("Not priced".to_string(), None));
        }
        for (shown, pick) in choices {
            let mine = pick.is_some() && pick == priced;
            let path = el.path.clone();
            row(p, mine, format!("Priced as {shown}"), move |doc| {
                let before = view::estimate(&mut doc.job);
                match buildos_world::editing::item_priced_as(&mut doc.job, &path, pick.as_deref()) {
                    Ok(done) => {
                        doc.job.derive();
                        let bare = crate::sheet::added_bare_said(&before, &mut doc.job);
                        doc.edit("priced an item");
                        doc.pricing_item = None;
                        let tone = if done.left.is_empty() && done.took.is_empty() { Tone::Done } else { Tone::Warned };
                        doc.say(tone, done.said().into_iter().chain(bare).collect::<Vec<_>>().join("\n"));
                    }
                    Err(why) => crate::tools::cant(doc, "price it as that", why),
                }
                doc.redraw();
            }, |r| {
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, shown.clone(), 12.0, if mine { Weight::Semibold } else { Weight::Regular }, theme::ink()));
                if mine {
                    r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, "as it is now", 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                }
            });
        }
    }
    heading(p, fonts, "Drawn as");
    hint(p, "Click one. Every one of this item already placed is drawn that way, inside the box of its sizes.");
    let by_name = drawn.contains("by its name") || drawn.contains("its name saying");
    let cap = |name: &str| theme::capital(name);
    // The job's own shapes first, marked as the job's (call 205), then what the program has.
    let mut choices: Vec<(String, Option<String>, bool)> = doc.job.shapes.iter().map(|s| (cap(&s.name), Some(s.name.clone()), true)).collect();
    choices.push(("What its name says".to_string(), None, false));
    choices.push(("Box".to_string(), Some(BOX.to_string()), false));
    choices.extend(Form::ALL.iter().map(|f| (cap(f.name()), Some(f.name().to_string()), false)));
    for (shown, form, own) in choices {
        let mine = match &form {
            None => by_name,
            Some(name) => !by_name && drawn.eq_ignore_ascii_case(name),
        };
        let (path, called, pick) = (el.path.clone(), el.name.clone(), form.clone());
        row(p, mine, format!("Drawn as {shown}"), move |doc| {
            match buildos_world::editing::item_drawn_as(&mut doc.job, &path, pick.as_deref()) {
                Ok(()) => {
                    doc.job.derive();
                    doc.edit("changed how it is drawn");
                    doc.say(Tone::Done, match &pick {
                        Some(name) if own => format!("{called} is drawn as {name}, the job's own shape, wherever one stands."),
                        Some(name) => format!("{called} is drawn as a {name}, wherever one stands."),
                        None => format!("{called} is drawn as its name says, wherever one stands."),
                    });
                }
                Err(why) => crate::tools::cant(doc, "change what it is drawn as", why),
            }
            doc.redraw();
        }, |r| {
            r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, shown.clone(), 12.0, if mine { Weight::Semibold } else { Weight::Regular }, theme::ink()));
            if own {
                r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, "the job's own", 11.0, Weight::Regular, theme::accent()), TextLayout::no_wrap()));
            }
            if mine {
                r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, "as it is now", 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
            }
        });
    }
    heading(p, fonts, "Trade");
    hint(p, "Which trade's item it is: where it is listed, and in a tool chest written out.");
    for d in buildos_world::Division::ALL {
        let shown = format!("{} {}", d.number(), d.title());
        let mine = trade == format!("Division {shown}");
        let (path, called, at) = (el.path.clone(), el.name.clone(), shown.clone());
        row(p, mine, format!("Trade {}", d.number()), move |doc| {
            match buildos_world::editing::item_trade(&mut doc.job, &path, Some(d)) {
                Ok(()) => {
                    doc.job.derive();
                    doc.edit("changed its trade");
                    doc.say(Tone::Done, format!("{called} is an item of Division {at}."));
                }
                Err(why) => crate::tools::cant(doc, "change its trade", why),
            }
            doc.redraw();
        }, |r| {
            r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, shown.clone(), 12.0, if mine { Weight::Semibold } else { Weight::Regular }, theme::ink()));
        });
    }
}

/// The bench's "Shape" (call 205): the blocks of what the item is drawn as, each a row by its material and its form, numbered; a
/// click on one picks it (it is outlined on the bench) and its six figures, its form, what it is made of and when it is there
/// stand under the list as rows, each read as the table writes it and typed like any value. A starter shape is shown and not
/// changed: "Keep as a new shape" is what is offered. On the job's own shape, "Add block" and "Take block away".
fn shape_card(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use buildos_world::building::shape::FIGURES;
    heading(p, fonts, "Shape");
    let hint = |p: &mut ChildSpawnerCommands, words: String| {
        p.spawn(Node { padding: UiRect::bottom(px(4.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, words, 11.0, Weight::Regular, theme::ink_faint()));
    };
    let Some(shape) = &snap.bench_shape else {
        hint(p, "It is drawn as a plain box of its sizes: nothing to change here. Under Drawn as, below, a shape can be picked for it.".to_string());
        return;
    };
    let n = shape.pieces.len();
    hint(p, format!("Drawn as {}, {}: {}.", shape.name, if shape.own { "the job's own shape" } else { "a starter shape" }, if n == 1 { "1 block".to_string() } else { format!("{n} blocks") }));
    let picked = crate::tools::picked_block(doc, n);
    for (i, piece) in shape.pieces.iter().enumerate() {
        let number = i + 1;
        let there = shape.worked.get(i).is_some_and(Option::is_some);
        let mine = picked == Some(number);
        row(p, mine, format!("Shape block {number}"), move |doc| {
            doc.shape_block = if doc.shape_block == Some(number) { None } else { Some(number) };
            doc.entry = None;
            doc.shaping = None;
            doc.touch();
        }, |r| {
            r.spawn(Node { width: px(18.0), flex_shrink: 0.0, ..default() }).with_child(text(fonts, number.to_string(), 12.0, Weight::Semibold, theme::ink_faint()));
            r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, format!("{}, {}", piece.made.word(), if piece.round { "round" } else { "box" }), 12.0, if mine { Weight::Semibold } else { Weight::Regular }, theme::ink()));
            if !there {
                r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, "not there at this size", 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
            }
        });
    }
    // What can be done to the list.
    p.spawn(Node { margin: UiRect::vertical(px(6.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| {
        if shape.own {
            let name = shape.name.clone();
            on_click(&mut button(r, fonts, "Add block", "", false), move |doc| crate::tools::shape_add(doc, &name));
            if let Some(block) = picked {
                let name = shape.name.clone();
                on_click(&mut button(r, fonts, "Take block away", "", false), move |doc| crate::tools::shape_take(doc, &name, block));
            }
        } else {
            on_click(&mut button(r, fonts, "Keep as a new shape", "", matches!(doc.entry, Some((Entry::KeepShape, _)))), |doc| {
                doc.open(Entry::KeepShape, "");
                doc.fresh = true;
                doc.say(Tone::Done, "Keep as a new shape: type what it is called. The item is drawn as the copy, and the copy is the job's own to change. Enter sets it.");
            });
        }
    });
    if !shape.own {
        hint(p, "A starter shape is kept as the job's own before it is changed: its figures are shown here and not typed.".to_string());
    }
    if matches!(doc.entry, Some((Entry::KeepShape, _))) {
        entry_box(p, fonts, doc, snap);
    }
    let Some(number) = picked else {
        if n > 0 {
            hint(p, "Click a block to outline it on the bench and read its figures.".to_string());
        }
        return;
    };
    let piece = &shape.pieces[number - 1];
    p.spawn(Node { margin: UiRect::top(px(4.0)), ..default() }).with_child(text(fonts, format!("BLOCK {number}"), 11.0, Weight::Semibold, theme::ink_faint()));
    // What is being typed stands right under the block's name, where it is in view whichever row it is for.
    if matches!(doc.entry, Some((Entry::ShapeBlock, _))) {
        entry_box(p, fonts, doc, snap);
    }
    let mut values: Vec<(String, String)> = FIGURES.iter().zip(piece.figures()).map(|(label, figure)| (label.to_string(), figure.to_string())).collect();
    values.push(("Form".to_string(), if piece.round { "round" } else { "box" }.to_string()));
    values.push(("Made of".to_string(), piece.made.word().to_string()));
    values.push(("There when".to_string(), piece.when.clone().unwrap_or_else(|| "always".to_string())));
    for (what, (label, value)) in values.into_iter().enumerate() {
        let name = shape.name.clone();
        let open = matches!(doc.entry, Some((Entry::ShapeBlock, _))) && doc.shaping.as_ref().is_some_and(|s| s.1 == number && s.2 == what);
        let typed = if what == 8 && piece.when.is_none() { String::new() } else { value.clone() };
        row(p, open, label.clone(), move |doc| {
            doc.open(Entry::ShapeBlock, typed.clone());
            doc.shaping = Some((name.clone(), number, what));
            doc.fresh = true;
        }, |r| {
            r.spawn(Node { width: px(78.0), flex_shrink: 0.0, ..default() }).with_child((text(fonts, label.clone(), 12.0, Weight::Regular, theme::ink_soft()), TextLayout::no_wrap()));
            r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), justify_content: JustifyContent::FlexEnd, ..default() }).with_child(text(fonts, value.clone(), 12.0, Weight::Medium, theme::ink()));
        });
    }
    if let Some(Some(block)) = shape.worked.get(number - 1) {
        hint(p, format!("At its sizes: {}.", buildos_world::editing::shapes::block_said(block, shape.size)));
    }
}

/// What a wall the work opens may be hiding (call 160): the two questions, each reading
/// unknown with its reason until it is said; bearing is said with a click, what is in the
/// wall in words; and what a bearing wall that is opened needs is a card.
fn behind_the_wall(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, el: &view::ElementRows, own: &[&view::Row]) {
    heading(p, fonts, "Behind the wall");
    let find = |label: &str| own.iter().find(|r| r.label == label).copied();
    if let Some(row) = find(buildos_world::hidden::BEARING) {
        property(p, fonts, "Bearing", shown(row), row.status, &row.basis, "", "");
        p.spawn(Node { margin: UiRect::vertical(px(4.0)), column_gap: px(4.0), row_gap: px(4.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|r| {
            for (label, word) in [("Bearing", "bearing"), ("Not bearing", "not bearing")] {
                let lit = row.number.is_none() && row.text == word;
                on_click(&mut button(r, fonts, label, "", lit), move |doc| crate::tools::said_of_wall(doc, "bearing", word));
            }
        });
    }
    if let Some(row) = find(buildos_world::hidden::IN_THE_WALL) {
        property(p, fonts, "In the wall", shown(row), row.status, &row.basis, "", "");
        let now = if row.status == Status::Unknown { String::new() } else { row.text.clone() };
        p.spawn(Node { margin: UiRect::vertical(px(4.0)), flex_shrink: 0.0, ..default() }).with_children(|r| {
            on_click(&mut button(r, fonts, "In the wall", "", matches!(doc.entry, Some((Entry::InTheWall, _)))), move |doc| {
                doc.open(Entry::InTheWall, now.clone());
                doc.fresh = true;
                doc.say(Tone::Done, "In the wall: type what runs inside it, like a 2 in drain, or nothing. Enter sets it.");
            });
        });
        if matches!(doc.entry, Some((Entry::InTheWall, _))) {
            entry_box(p, fonts, doc, snap);
        }
    }
    // What a bearing wall that is opened needs, and that it is not in the price.
    for note in el.notes.iter().filter_map(|n| n.strip_prefix("! ")) {
        p.spawn((Node { padding: UiRect::all(px(8.0)), margin: UiRect::vertical(px(4.0)), border: UiRect::left(px(3.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::amber()))).with_child(text(fonts, note.to_string(), 11.5, Weight::Regular, theme::ink()));
    }
}

/// A selected drawing: its scale, how big its sheet is on the ground, what there is on
/// it to snap to, and everything its file could not give.
pub(crate) fn drawing(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot, plans: &crate::plans::Plans, el: &view::ElementRows) {
    let Some(l) = snap.drawings.iter().find(|l| l.path == el.path) else { return };
    let line = |p: &mut ChildSpawnerCommands, said: String, ink: Color| {
        p.spawn(Node { margin: UiRect::top(px(4.0)), ..default() }).with_child(text(fonts, said, 12.0, Weight::Regular, ink));
    };
    heading(p, fonts, "Scale");
    match l.scale_said() {
        Some(said) => line(p, said, theme::figure_ink(l.drawing.status())),
        None => line(p, "No scale yet. Click Set scale, then the two ends of one dimension on it. Nothing is traced over this drawing until then.".to_string(), theme::red()),
    }
    if let Some(s) = &l.drawing.scale {
        line(p, format!("from a dimension of {} ({})", s.distance.value.as_ref().map(|d| units::show_length(d, &s.distance.unit)).unwrap_or_default(), s.distance.source), theme::ink_soft());
    }
    heading(p, fonts, "File");
    line(p, format!("{}, page {}", plain_stem(&l.drawing.file.value.clone().unwrap_or_default()), l.drawing.page), theme::ink_soft());
    if plans.is_reading(&l.path) {
        line(p, "Its page is being read.".to_string(), theme::ink_soft());
    }
    if let Some((_, why)) = plans.faults.get(&l.path) {
        line(p, format!("Its page cannot be shown: {why}"), theme::red());
    }
    if let Some(read) = plans.read.get(&l.path) {
        if read.changed {
            line(p, "The file has changed since this drawing was added. What was traced over it may no longer lie on it.".to_string(), theme::red());
        }
        line(p, match read.lines.len() { 0 => "Nothing on it to snap to.".to_string(), 1 => "1 straight line to snap to.".to_string(), n => format!("{n} straight lines to snap to.") }, theme::ink_soft());
        if !read.lost.is_empty() {
            heading(p, fonts, "Not read from it");
            for lost in &read.lost {
                line(p, lost.clone(), theme::ink_soft());
            }
        }
    }
}

pub(crate) fn title_block(p: &mut ChildSpawnerCommands, fonts: &Fonts, kind: &str, name: &str, under: String) {
    p.spawn(text(fonts, kind, 11.0, Weight::Medium, theme::ink_soft()));
    p.spawn(Node { margin: UiRect::top(px(2.0)), ..default() }).with_child(theme::name(fonts, name, 17.0, Weight::Semibold, theme::ink()));
    if !under.is_empty() {
        p.spawn(Node { margin: UiRect::top(px(2.0)), ..default() }).with_child(text(fonts, under, 11.5, Weight::Regular, theme::ink_faint()));
    }
}

/// The head of the panel for a thing: what kind of thing it is and its name, and at the right Move, Copy and Delete by word (contract 240B1).
/// Their names on the map say what they are done to: the dock's Move and Delete are the tools, these are for the thing in hand.
fn thing_header(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, el: &view::ElementRows, kind: &str, under: String) {
    let made = !matches!(el.kind, Kind::Drawing | Kind::Prior | Kind::Bid | Kind::Job | Kind::Condition | Kind::Material | Kind::Type | Kind::System | Kind::Storey);
    p.spawn(Node { align_items: AlignItems::FlexStart, column_gap: px(6.0), flex_shrink: 0.0, ..default() }).with_children(|h| {
        h.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_children(|t| title_block(t, fonts, kind, &el.name, under));
        if made && doc.bench.is_none() {
            h.spawn(Node { column_gap: px(0.0), flex_shrink: 0.0, ..default() }).with_children(|b| {
                on_click(&mut named_flat(b, fonts, "Move", "Move it"), |doc| {
                    doc.glass.copying = false;
                    crate::tools::start(doc, crate::tools::Tool::Move);
                });
                on_click(&mut named_flat(b, fonts, "Copy", "Copy it"), |doc| {
                    doc.glass.copying = true;
                    crate::tools::start(doc, crate::tools::Tool::Move);
                });
                on_click(&mut named_flat(b, fonts, "Delete", "Delete it"), |doc| doc.press(KeyCode::Delete));
            });
        }
    });
}

/// A word that does something, with no box at rest, whose name on the map is not its word.
fn named_flat<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, label: &str, name: &str) -> EntityCommands<'a> {
    let mut e = theme::flat_button(p, fonts, label, "", false);
    e.insert(Named { name: name.to_string(), scrolls: true });
    e
}

/// A row that opens: its word, what it comes to at the right, and an arrowhead; closed at first. What is under it is drawn while it is open (or
/// while something is being typed that belongs to it). The row's name on the map is its word.
fn disclosure(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, which: usize, word: &str, said: Option<(String, Status)>, forced: bool, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    disclosure_noted(p, fonts, doc, which, word, word, said, None, forced, build)
}

/// What the header over a thing's cost lines says: "Cost lines: 3", or "Cost lines" with none (the allowance stands in the row above). It is cost, with no
/// overhead or profit in it, so it is never "Price" (call 264, L9; the control's name on the map is still "Price").
pub fn cost_lines_said(lines: usize) -> String {
    if lines == 0 { "Line items".to_string() } else { format!("Line items: {lines}") }
}

/// The first words of a line, up to `most` letters, ended between words and never with dots: what a row says of what it holds when it is shut (call 264,
/// point 10, L10). The whole of it is in the sheet the row opens.
pub fn first_words(line: &str, most: usize) -> String {
    let mut out = String::new();
    for word in line.split_whitespace() {
        let grown = if out.is_empty() { word.chars().count() } else { out.chars().count() + 1 + word.chars().count() };
        if grown > most {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// What a shut row says of what it opens to (call 267, point 4): the first line of it, cut at the first comma or full stop (a stop is one followed by a space
/// or the end, so "3.5 in" stays whole), and, where that is still longer than `most` letters, cut between words. Never dots.
pub fn first_line(line: &str, most: usize) -> String {
    let chars: Vec<char> = line.trim().chars().collect();
    let mut end = chars.len();
    for (i, c) in chars.iter().enumerate() {
        if *c == ',' || (*c == '.' && chars.get(i + 1).is_none_or(|n| n.is_whitespace())) {
            end = i;
            break;
        }
    }
    first_words(&chars[..end].iter().collect::<String>(), most)
}

/// A row that opens, with a figure (`said`) or the first words of what it holds (`note`) beside its caret.
fn disclosure_noted(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, which: usize, word: &str, name: &str, said: Option<(String, Status)>, note: Option<String>, forced: bool, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    let open = doc.glass.rows_open[which] || forced;
    let mut head = p.spawn((Node { align_items: AlignItems::Center, column_gap: px(8.0), min_height: px(36.0), margin: UiRect::top(px(6.0)), padding: UiRect::axes(px(6.0), px(4.0)), border: UiRect::top(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(theme::glass_rule()), BackgroundColor(Color::NONE), theme::Washed, Named { name: name.to_string(), scrolls: true }));
    head.with_children(|r| {
        r.spawn((text(fonts, word, 13.0, Weight::Semibold, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
        r.spawn((Node { flex_grow: 1.0, ..default() }, Pickable::IGNORE));
        if let Some((figure, status)) = said {
            theme::sure_mark(r, status);
            r.spawn((text(fonts, figure, 13.0, Weight::Medium, theme::figure_ink(status)), TextLayout::no_wrap(), Pickable::IGNORE));
        }
        // Shut, the row says what is in it, in its first words (the sheet it opens holds the whole).
        if let Some(note) = note.filter(|n| !n.is_empty() && !open) {
            // Words longer than the room beside the row's own go to a second line inside the panel, and never past its edge (contract 500W).
            r.spawn((Node { min_width: px(0.0), flex_shrink: 1.0, ..default() }, Pickable::IGNORE)).with_child((text(fonts, note, 12.0, Weight::Regular, theme::ink_soft()), Pickable::IGNORE));
        }
        crate::clusters::caret(r, open, theme::ink_soft());
    });
    on_click(&mut head, move |doc| {
        doc.glass.rows_open[which] = !doc.glass.rows_open[which];
        doc.touch();
    });
    if open {
        p.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 0.0, padding: UiRect::bottom(px(4.0)), ..default() }).with_children(build);
    }
}

/// A line of a list: something on the left, a figure on the right.
fn listed(p: &mut ChildSpawnerCommands, fonts: &Fonts, colour: Option<Color>, name: &str, count: String, figure: String, status: Status) {
    p.spawn((Node { align_items: AlignItems::Center, column_gap: px(8.0), padding: UiRect::vertical(px(4.0)), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(theme::rule()))).with_children(|r| {
        if let Some(colour) = colour {
            swatch(r, colour);
        }
        // A long name wraps; the figure beside it keeps its place.
        r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), column_gap: px(7.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Baseline, ..default() }).with_children(|n| {
            n.spawn(text(fonts, name, 12.5, Weight::Medium, theme::ink()));
            if !count.is_empty() {
                n.spawn((text(fonts, count, 12.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
            }
        });
        theme::sure_mark(r, status);
        r.spawn((text(fonts, figure, 12.5, Weight::Medium, theme::figure_ink(status)), TextLayout::no_wrap()));
    });
}

/// Nothing selected: what the job comes to.
pub(crate) fn summary(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    title_block(p, fonts, "Job", &snap.title, String::new());
    if snap.storeys.is_empty() && snap.totals.is_none() {
        p.spawn(Node { margin: UiRect::top(px(10.0)), ..default() }).with_child(text(fonts, if doc.glass.guide_away { "Nothing is drawn yet. Getting started, in the job's menu, says where to start." } else { "Nothing is drawn yet. Next, at the top left, says where to start." }, 12.0, Weight::Regular, theme::ink_soft()));
    }
    // What the job comes to, first: the price, what it is made of, and the job cost
    // division by division (call 118). Every figure is the estimate's own.
    if let Some(est) = snap.estimate.as_ref().filter(|e| !e.lines.is_empty() || !e.allowance_on.is_empty()) {
        let (price, status) = crate::sheet::price_said(est, false);
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(1.0), margin: UiRect::top(px(10.0)), flex_shrink: 0.0, ..default() }).with_children(|s| {
            s.spawn(text(fonts, crate::sheet::price_label(est, snap), 11.0, Weight::Medium, theme::ink_soft()));
            s.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }).with_children(|v| {
                theme::sure_mark(v, status);
                v.spawn((text(fonts, price, 20.0, Weight::Semibold, theme::figure_ink(status)), TextLayout::no_wrap()));
            });
        });
        let part = |d: &buildos_world::Derived| crate::sheet::dollars(Some(d));
        let job_cost = match est.job_cost.value {
            Some(x) => (view::money(x), est.job_cost.status),
            None => ("Unknown".to_string(), Status::Unknown),
        };
        p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(10.0), flex_shrink: 0.0, ..default() }).with_children(|r| {
            small_stat(r, fonts, "Job cost", job_cost.0, job_cost.1);
            let (s, st) = part(&est.overhead);
            small_stat(r, fonts, "Overhead", s, st);
            let (s, st) = part(&est.profit);
            small_stat(r, fonts, "Profit", s, st);
        });
        heading(p, fonts, "By division");
        let said = |t: &view::MoneyTotal| t.value.map(view::money).unwrap_or_else(|| "Unknown".to_string());
        for d in est.divisions.iter().filter(|d| d.total.members > 0 || !d.total.left_out.is_empty()) {
            let status = if d.total.value.is_some() { d.total.status } else { Status::Unknown };
            listed(p, fonts, None, &format!("{}  {}", d.division.number(), d.division.title()), String::new(), said(&d.total), status);
        }
        if est.no_division.members > 0 {
            listed(p, fonts, None, "In no division", String::new(), said(&est.no_division), if est.no_division.value.is_some() { est.no_division.status } else { Status::Unknown });
        }
        // What is carried as an allowance, named as one (call 123).
        if !est.allowance_on.is_empty() {
            listed(p, fonts, None, "Allowances", est.allowance_on.len().to_string(), said(&est.allowances), if est.allowances.value.is_some() { est.allowances.status } else { Status::Unknown });
        }
    }
    // The job's markup: each is typed into here.
    if let Some(est) = &snap.estimate {
        heading(p, fonts, "Markup");
        for (label, key, code, field, d) in [("Overhead", "O", KeyCode::KeyO, Entry::Overhead, est.markup.as_ref().map(|m| &m.overhead)), ("Profit", "R", KeyCode::KeyR, Entry::Profit, est.markup.as_ref().map(|m| &m.profit))] {
            let (said, status) = match d.and_then(|v| v.value.map(|x| (x, v.status))) {
                Some((x, status)) => (format!("{} %", view::figure(x, 2)), status),
                None => ("not set".to_string(), Status::Unknown),
            };
            on_click(&mut property(p, fonts, label, said, status, d.map(|v| v.source.as_str()).unwrap_or(""), "", "Set"), move |doc| doc.press(code));
            let _ = key;
            if matches!(doc.entry, Some((f, _)) if f == field) {
                entry_box(p, fonts, doc, snap);
            }
        }
    }
    for storey in &snap.storeys {
        heading(p, fonts, &format!("Level: {}", storey.name));
        listed(p, fonts, None, "Walls", storey.walls.members.to_string(), total_plain(&storey.walls), if storey.walls.members == 0 { Status::Known } else { storey.walls.status });
        listed(p, fonts, None, "Wall face, less openings", String::new(), total_plain(&storey.wall_net), if storey.wall_net.members == 0 { Status::Known } else { storey.wall_net.status });
        for (label, sum) in [("Outside face, less openings", &storey.wall_outside_net), ("Inside faces, less openings", &storey.wall_inside_net)] {
            if sum.members > 0 {
                listed(p, fonts, None, label, String::new(), total_plain(sum), sum.status);
            }
        }
        // A level's footings, where it has any: their length, and the concrete in them.
        if storey.footings.members > 0 {
            listed(p, fonts, None, "Footings", storey.footings.members.to_string(), total_plain(&storey.footings), storey.footings.status);
            listed(p, fonts, None, "Footing concrete", String::new(), total_plain(&storey.footing_volume), storey.footing_volume.status);
        }
        listed(p, fonts, None, "Floor", storey.floors.members.to_string(), total_plain(&storey.floors), if storey.floors.members == 0 { Status::Known } else { storey.floors.status });
        // A floor laid out to the walls' center lines is more than the rooms inside the walls: said, beside
        // the figures that differ (call 193, F).
        if let Some(said) = floor_note(snap, storey) {
            p.spawn(Node { padding: UiRect::bottom(px(3.0)), ..default() }).with_child(text(fonts, said, 11.0, Weight::Regular, theme::ink_faint()));
        }
        if storey.rooms.members > 0 {
            listed(p, fonts, None, "Rooms", storey.rooms.members.to_string(), total_plain(&storey.rooms), storey.rooms.status);
            p.spawn(Node { padding: UiRect::bottom(px(3.0)), ..default() }).with_child(text(fonts, "measured inside their walls", 11.0, Weight::Regular, theme::ink_faint()));
        }
        // Each counted with its own word: "1 and 0" left the reader to work out which.
        let some = view::so_many;
        listed(p, fonts, None, "Doors and windows", String::new(), format!("{}, {}", some(storey.doors, "door"), some(storey.windows, "window")), Status::Known);
    }
    if let Some(totals) = &snap.totals {
        // A roof nobody has named is "Roof", not "Roof: roof".
        heading(p, fonts, &if snap.roof_name.trim().eq_ignore_ascii_case("roof") || snap.roof_name.trim().is_empty() { "Roof".to_string() } else { format!("Roof: {}", snap.roof_name) });
        let squares = view::in_squares(&totals.surface);
        let big = |sum: &view::Sum| match (sum.value, sum.members) {
            (_, 0) => ("none".to_string(), ""),
            (Some(x), _) => (view::figure_shown(x, 2), sum.unit),
            (None, _) => ("no total".to_string(), ""),
        };
        p.spawn(Node { margin: UiRect::top(px(6.0)), column_gap: px(12.0), ..default() }).with_children(|r| {
            let (s, u) = big(&totals.surface);
            stat(r, fonts, "Surface", s, u, totals.surface.status);
            let (s, u) = big(&squares);
            stat(r, fonts, "Squares", s, u, squares.status);
        });
        p.spawn(Node { margin: UiRect::top(px(12.0)), column_gap: px(12.0), ..default() }).with_children(|r| {
            match totals.predominant_pitch {
                Some((pitch, status)) => stat(r, fonts, "Predominant pitch", theme::pitch_text(pitch), "", status),
                None => stat(r, fonts, "Predominant pitch", "not said".into(), "", Status::Unknown),
            }
            stat(r, fonts, "Roof planes", totals.facets.to_string(), "", Status::Known);
        });
        if totals.predominant_pitch.is_none() {
            p.spawn(Node { margin: UiRect::top(px(6.0)), ..default() }).with_child(text(fonts, format!("No predominant pitch: {}.", totals.pitch_note), 11.5, Weight::Regular, theme::red()));
        }
        if !totals.surface.missing.is_empty() {
            p.spawn(Node { margin: UiRect::top(px(6.0)), ..default() }).with_child(text(fonts, format!("No surface total: {} of {} planes have no area.", totals.surface.missing.len(), totals.surface.members), 11.5, Weight::Regular, theme::red()));
        }
        for (kind, sum) in &totals.lines {
            listed(p, fonts, Some(theme::line_colour(*kind)), theme::kind_name(*kind), sum.members.to_string(), total(sum), sum.status);
        }
        if snap.lines.iter().any(|l| l.length.is_none()) {
            listed(p, fonts, Some(theme::red()), "No length worked out", String::new(), "drawn broken".into(), Status::Unknown);
        }
    }
    let open = crate::sheet::open_items(snap).0;
    if !open.is_empty() {
        // Everything not yet Known: what is assumed, what has no figure. Not all of it
        // is for the field (a price, a cost code): the field's list is the Verify in
        // field tab, and this is headed as what it is (J21-15).
        heading(p, fonts, "Open items");
        for (status, what, why) in &open {
            p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(5.0)), row_gap: px(2.0), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(theme::rule()))).with_children(|r| {
                r.spawn(Node { ..default() }).with_children(|c| theme::sure_mark(c, *status));
                // The mark says how sure; the words are in ink. (In the mark's colour
                // the list was a column of red and amber sentences: J24B-22, A6.)
                r.spawn(text(fonts, what.clone(), 12.0, Weight::Medium, theme::ink()));
                r.spawn(text(fonts, why.clone(), 11.0, Weight::Regular, theme::ink_faint()));
            });
        }
    }
}

/// A selected system: what it is and what it comes to.
pub(crate) fn system(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot, el: &view::ElementRows) {
    let Some(t) = snap.system(&el.path) else { return };
    title_block(p, fonts, &format!("{} system", theme::discipline_name(t.discipline)), &t.name, t.classification.clone());
    p.spawn(Node { margin: UiRect::top(px(16.0)), column_gap: px(12.0), ..default() }).with_children(|r| {
        match (t.runs.value, t.runs.members) {
            (_, 0) => stat(r, fonts, "Runs", "none".into(), "", Status::Known),
            (Some(x), _) => stat(r, fonts, "Runs", view::figure_shown(x, 2), "LF", t.runs.status),
            (None, _) => stat(r, fonts, "Runs", "no total".into(), "", Status::Unknown),
        }
        stat(r, fonts, "Pieces", t.runs.members.to_string(), "", Status::Known);
    });
    takeoff(p, fonts, t);
}

/// A system's takeoff: its runs by kind and size, its fittings, then what is set on it.
pub fn takeoff(p: &mut ChildSpawnerCommands, fonts: &Fonts, t: &SystemTakeoff) {
    if !t.lines.is_empty() {
        heading(p, fonts, "Runs by size");
        for line in &t.lines {
            p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(6.0)), row_gap: px(2.0), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()))).with_children(|r| {
                r.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }).with_children(|top| {
                    swatch(top, theme::system_colour(&t.classification));
                    top.spawn((text(fonts, format!("{}, {}", theme::kind_name(line.kind), line.size), 12.5, Weight::Medium, theme::figure_ink(line.size_status)), TextLayout::no_wrap()));
                    top.spawn(Node { flex_grow: 1.0, ..default() });
                    top.spawn((text(fonts, total(&line.length), 12.5, Weight::Medium, theme::figure_ink(line.length.status)), TextLayout::no_wrap()));
                });
                r.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }).with_children(|under| {
                    under.spawn(text(fonts, format!("{} straight pieces", line.length.members), 11.0, Weight::Regular, theme::ink_faint()));
                    under.spawn(Node { flex_grow: 1.0, ..default() });
                    theme::sure_mark(under, line.size_status.max(line.length.status));
                });
            });
        }
    }
    // How it hangs together: what is joined, what is open, where a tee is not entered.
    // Each is a fact about the job as entered, so none is flagged as a doubtful value;
    // only what could not be checked is flagged, as not known.
    if t.runs.members > 0 {
        let j = &t.joined;
        heading(p, fonts, "Connections");
        let plural = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        listed(p, fonts, None, &plural(j.networks, "joined length", "joined lengths"), "each is runs joined end to end, through fittings".into(), String::new(), buildos_world::Status::Known);
        if !j.no_fitting.is_empty() {
            listed(p, fonts, None, &plural(j.no_fitting.len(), "join with no fitting", "joins with no fitting"), "a run meets another along its length".into(), String::new(), buildos_world::Status::Known);
        }
        for o in &j.open {
            listed(p, fonts, None, &o.said, "open end".into(), format!("{}, {}, {}", compass(o.at[0], 0), compass(o.at[1], 1), compass(o.at[2], 2)), buildos_world::Status::Known);
        }
        for warning in &j.warnings {
            listed(p, fonts, None, warning, "to look at".into(), String::new(), buildos_world::Status::Known);
        }
        for (path, why) in &j.left_out {
            listed(p, fonts, None, &format!("{path}: {why}"), "not checked".into(), String::new(), buildos_world::Status::Unknown);
        }
    }
    if !t.fittings.is_empty() {
        heading(p, fonts, "Fittings");
        for (kind, what, count, status) in &t.fittings {
            listed(p, fonts, None, what, kind.map(|k| k.title()).unwrap_or("fitting").to_lowercase(), format!("{count} EA"), *status);
        }
    }
    if !t.placed.is_empty() {
        heading(p, fonts, "Equipment and fixtures");
        for (kind, what, count, status) in &t.placed {
            listed(p, fonts, None, what, theme::kind_name(*kind).to_lowercase(), format!("{count} EA"), *status);
        }
    }
}

pub(crate) fn selection(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, el: &view::ElementRows) {
    let mut under = match &snap.rises_from {
        Some((_, edge)) => format!("rises from edge {edge} of {}", snap.roof_name),
        None => String::new(),
    };
    // Several picked with Shift (call 169): this is the last one's panel.
    if !doc.together.is_empty() {
        let more = doc.together.len();
        under = format!("{}and {more} more", if under.is_empty() { String::new() } else { format!("{under}, ") });
    }
    // An item is kept with the job's types; to a person it is an item.
    let kind = if el.rows.iter().any(|r| r.label == "drawn as") { "Item" } else { theme::kind_name(el.kind) };
    thing_header(p, fonts, doc, el, kind, under);
    if !doc.together.is_empty() {
        p.spawn(Node { margin: UiRect::top(px(6.0)), ..default() }).with_child(text(fonts, "Work (Existing, To demolish, New work) and Delete act on all that are selected. Every other button acts on this one only. Esc lets go of them all.", 11.5, Weight::Regular, theme::ink_soft()));
    }
    if el.kind == Kind::RoomLine {
        p.spawn(Node { margin: UiRect::top(px(6.0)), ..default() }).with_child(text(fonts, "Parts two rooms where no wall stands. It is not built and not priced.", 12.0, Weight::Regular, theme::ink_soft()));
    }
    let find = |label: &str| el.rows.iter().find(|r| r.label == label);
    // The two figures that matter most for this kind of element, large.
    let lead: &[(&str, &str)] = match el.kind {
        k if k.is_area() => &[("surface_area", "Surface")],
        Kind::Parapet => &[("plan_length", "Length"), ("face_area", "Face")],
        k if k.is_run() => &[("true_length", "Length")],
        // The model says which face a wall is read by (call 505), whether or not that face has a figure.
        Kind::Wall => wall_lead(snap.wall_reads.get(&el.path).filter(|read| read.outside).map(|read| read.net.value.unwrap_or(f64::INFINITY))),
        Kind::Door | Kind::Window => &[("opening_area", "Opening")],
        Kind::Floor => &[("plan_area", "Area")],
        Kind::Room => &[("floor_area", "Floor area"), ("perimeter", "Perimeter")],
        Kind::Duct => &[("true_length", "Length"), ("surface_area", "Duct surface")],
        Kind::Beam => &[("length", "Length"), ("weight", "Weight")],
        Kind::Post => &[("height", "Height")],
        Kind::Footing => FOOTING_LEAD,
        Kind::Roof => ROOF_LEAD,
        Kind::PadFooting => &[("volume", "Concrete"), ("form_area", "Forms")],
        k if k.is_segment() => &[("true_length", "Length")],
        _ => &[],
    };
    if !lead.is_empty() {
        p.spawn(Node { margin: UiRect::top(px(10.0)), column_gap: px(12.0), flex_shrink: 0.0, ..default() }).with_children(|r| {
            for (measure, label) in lead {
                match find(measure) {
                    Some(row) => stat(r, fonts, label, row.number.map(|x| view::figure_shown(x, if row.unit == "EA" { 0 } else { 2 })).unwrap_or("unknown".into()), if row.number.is_some() { &row.unit } else { "" }, row.status),
                    None => stat(r, fonts, label, "unknown".into(), "", Status::Unknown),
                }
            }
            // A wall that rises to a roof's rake or high edge says how much of it there is above its top (call 192): the model's
            // figure, as sure as what it rests on. A wall with none shows nothing new.
            if let Some((value, unit, status)) = gable_stat(snap, el) {
                stat(r, fonts, "Gable", value, unit, status);
            }
            // A room's width and depth between its walls' faces (call 505).
            if let Some(Ok(size)) = snap.clear_sizes.get(&el.path) {
                stat(r, fonts, "Clear size", size_drawn(size), "", size.status);
            }
            // The line of its walls a floor is measured to (calls 476 and 487), in the word the Wall tool has for it (call 465).
            if let (Kind::Floor, Some(row)) = (el.kind, find("edge")) {
                stat(r, fonts, "Edge", edge_said(&row.text).to_string(), "", row.status);
            }
            if el.kind == Kind::Roof {
                let pitch = roof_pitch(snap, el);
                stat(r, fonts, pitch.label, pitch.value, "", pitch.status);
            }
            if el.kind.is_area() {
                match find("pitch") {
                    Some(row) => stat(r, fonts, "Pitch", theme::trade(&row.text), "", row.status),
                    // A plane with no pitch has none entered, not a pitch Known to be none (call 292, point 4).
                    None => stat(r, fonts, "Pitch", "not entered".into(), "", Status::Unknown),
                }
            } else if lead.len() == 1 && el.kind.is_run() {
                let row = find("true_length");
                stat(r, fonts, "On the tape", row.and_then(|r| r.number).map(|x| units::feet_as_ft_in(x, 16)).unwrap_or("unknown".into()), "", row.map(|r| r.status).unwrap_or(Status::Unknown));
            }
        });
    }
    // Its sizes, under what it leads with: three to a row.
    for three in side_figures(snap, el).chunks(3) {
        p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(12.0), flex_shrink: 0.0, ..default() }).with_children(|r| {
            for f in three {
                small_stat(r, fonts, f.label, format!("{} {}", f.value, f.unit).trim_end().to_string(), f.status);
            }
        });
    }
    // A run in the same space as another thing says so, and as what (contract 472F, point 3): red where both are Known, amber where
    // it is a question for the field, as its mark on the model is.
    if el.kind.is_segment() {
        let with = in_a_clash(snap, &el.path);
        for (pair, status) in with.iter().take(3) {
            let (word, ink) = if *status == Status::Known { ("Clash", theme::red()) } else { ("Clash, VIF", theme::amber()) };
            p.spawn(Node { margin: UiRect::top(px(8.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, format!("{word}: {pair}"), 12.0, Weight::Medium, ink));
        }
        if with.len() > 3 {
            p.spawn(Node { margin: UiRect::top(px(4.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, format!("and {} more on Clashes", with.len() - 3), 12.0, Weight::Regular, theme::ink_soft()));
        }
    }
    // A room with no one width and depth says why (call 505).
    if let Some(Err(why)) = snap.clear_sizes.get(&el.path) {
        p.spawn(Node { margin: UiRect::top(px(8.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, format!("No clear size, {why}"), 12.0, Weight::Regular, theme::ink_soft()));
    }
    // A roof that does not meet its walls says so (contract 487R2, call 505): the model's one sentence, as the list to verify has it.
    if let Some(off) = snap.verify.eave_off_on(&el.path) {
        p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(6.0), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|r| {
            theme::sure_mark(r, off.status);
            r.spawn(text(fonts, theme::capital(&off.said()), 12.0, Weight::Regular, theme::ink()));
        });
    }
    // What it costs, where the eye already is (call 117: a wall's panel led with its
    // area and length, and its cost was under "more below"). Its cost lines added up,
    // with what that is for each SF or LF of it; or its allowance, named as one,
    // where it has no cost line or the allowance is what carries it (call 480 point 9).
    // The figures are the model's (`view::pricing`).
    if let Some(priced) = snap.pricing.as_ref().and_then(|p| p.elements.iter().find(|e| e.path == el.path)) {
        let allowance = priced.allowance.as_ref().map(|a| ("Allowance", a, None));
        let cost = allowance.filter(|_| priced.allowance_stands()).or(priced.detail.as_ref().map(|d| ("Cost", d, priced.detail_rate.as_ref()))).or(allowance);
        let each = if el.kind.allowance_by().is_some_and(|by| by.0.is_none()) { "each" } else { "" };
        if let Some((label, d, rate)) = cost {
            p.spawn(Node { margin: UiRect::top(px(8.0)), column_gap: px(12.0), flex_shrink: 0.0, ..default() }).with_children(|r| {
                match d.value {
                    Some(x) => stat(r, fonts, label, view::money(x), if label == "Allowance" { each } else { "" }, d.status),
                    // Some of its lines have no figure: what of it is priced, and how many are not (contract 495N, point 4).
                    None => match priced.priced_so_far().filter(|_| label == "Cost") {
                        Some((sum, status, left)) => {
                            stat(r, fonts, label, sum.map_or("Unknown".into(), view::money), "", status);
                            r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), align_self: AlignSelf::FlexEnd, ..default() }).with_child(text(fonts, left, 12.0, Weight::Medium, theme::ink_soft()));
                        }
                        None => stat(r, fonts, label, "Unknown".into(), "", Status::Unknown),
                    },
                }
                if let Some((x, rate)) = rate.and_then(|rate| rate.value.map(|x| (x, rate))) {
                    stat(r, fonts, "All in", view::money(x), rate.unit.trim_start_matches('$'), rate.status);
                }
            });
        }
        // Which carries it, what each comes to and the difference, in the estimate's sentence, and the one control that
        // switches it (calls 462 and 480 point 9). An allowance alone is said by its figure above; one in no total says why.
        let over_lines = priced.live + priced.off > 0 || priced.beside.is_some() || !priced.allowance_stands();
        if let Some(said) = priced.carry_said().filter(|_| over_lines || priced.not_new.is_some()) {
            p.spawn(Node { margin: UiRect::top(px(6.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, format!("{}.", theme::capital(&said)), 12.0, Weight::Regular, theme::ink_soft()));
            if over_lines {
                use buildos_world::components::Carry;
                let (label, by) = if priced.allowance_stands() { ("Carry lines", Carry::Lines) } else { ("Carry allowance", Carry::Allowance) };
                let path = el.path.clone();
                p.spawn(Node { margin: UiRect::top(px(6.0)), flex_shrink: 0.0, ..default() }).with_children(|r| {
                    let mut e = button(r, fonts, label, "", false);
                    e.insert(Named { name: label.into(), scrolls: true });
                    on_click(&mut e, move |doc| doc.carry_by(&path, by));
                });
            }
        }
    }
    if el.kind == Kind::Door {
        door_hand(p, fonts, snap, el);
    }
    // The main button, one at most, chosen by the thing's state (contract 240B1): Measure while its key figure is Assumed or Unknown, Price it when
    // nothing prices it; none when it is Known and priced.
    let made = !matches!(el.kind, Kind::Drawing | Kind::Prior | Kind::Bid | Kind::Job | Kind::Condition | Kind::Material | Kind::Type | Kind::System | Kind::Storey);
    let key_status = lead.iter().filter_map(|(measure, _)| find(measure).map(|r| r.status)).next();
    let target = snap.takes.iter().find(|(what, _)| el.rows.iter().any(|r| &r.label == what && r.status != Status::Known)).or(snap.takes.first()).cloned();
    let priced_now = snap.pricing.as_ref().is_some_and(|pr| pr.elements.iter().any(|e| e.path == el.path && (e.detail.is_some() || e.allowance.is_some())));
    match (key_status, &target) {
        (Some(status), Some((what, length))) if status != Status::Known => {
            let (path, what, length) = (el.path.clone(), what.clone(), *length);
            let mut main = button(p, fonts, "Measure", "", true);
            main.insert(Named { name: "Measure".into(), scrolls: true });
            main.insert(Node { margin: UiRect::top(px(10.0)), justify_content: JustifyContent::Center, padding: UiRect::axes(px(10.0), px(7.0)), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(theme::BUTTON_RADIUS)), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() });
            on_click(&mut main, move |doc| {
                doc.glass.rows_open[1] = true;
                doc.open(Entry::Measure, "");
                doc.measuring = Some((path.clone(), what.clone(), length));
            });
        }
        _ if made && !priced_now && el.kind != Kind::Job => {
            let mut main = button(p, fonts, "Price it", "C", true);
            main.insert(Named { name: "Price it".into(), scrolls: true });
            main.insert(Node { margin: UiRect::top(px(10.0)), justify_content: JustifyContent::Center, padding: UiRect::axes(px(10.0), px(7.0)), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(theme::BUTTON_RADIUS)), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() });
            on_click(&mut main, |doc| doc.press(KeyCode::KeyC));
        }
        _ => {}
    }
    // What is below is in rows that open, closed at first. A value being typed, or a list being picked from, opens the row it belongs to, so that
    // nothing is typed out of sight.
    let (own, costed): (Vec<&view::Row>, Vec<&view::Row>) = el.rows.iter().partition(|r| !r.label.contains(": "));
    let behind = |r: &&&view::Row| r.label == buildos_world::hidden::BEARING || r.label == buildos_world::hidden::IN_THE_WALL;
    let typing = doc.entry.as_ref().map(|e| e.0);
    let price_typing = doc.choosing || matches!(typing, Some(Entry::Pitch | Entry::Move | Entry::Allowance | Entry::UnitCost | Entry::Quantity | Entry::StretchOut | Entry::Rate | Entry::Division | Entry::Material | Entry::Line));
    let where_typing = matches!(typing, Some(Entry::Measure));
    // The thing's money is said once, in the row above (Cost or Allowance): this header names the lines under it, and says no figure (call 264, L9).
    let cost_lines = costed.iter().filter_map(|r| r.label.split_once(": ").map(|x| x.1)).collect::<std::collections::BTreeSet<_>>().len();
    let header = cost_lines_said(cost_lines);
    disclosure_noted(p, fonts, doc, 0, &header, "Price", None, None, price_typing, |p| {
        actions(p, fonts, doc, snap, el, 0);
        if !costed.is_empty() {
            heading(p, fonts, "Line items");
            let mut lines: Vec<&str> = Vec::new();
            for row in &costed {
                let line = row.label.split_once(": ").map(|x| x.1).unwrap_or("");
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
            for line in lines {
                p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(px(8.0), px(6.0)), margin: UiRect::bottom(px(6.0)), row_gap: px(4.0), border: UiRect::all(px(1.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::rule()))).with_children(|c| {
                    // The line's name, and at the end of its row "Remove line item" (call 178; call 281: it was "Take off"; call 332: "Remove line").
                    let (path, name, description) = (el.path.clone(), el.name.clone(), line.to_string());
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), margin: UiRect::bottom(px(2.0)), ..default() }).with_children(|head| {
                        head.spawn((text(fonts, line, 12.5, Weight::Semibold, theme::ink()), Node { flex_grow: 1.0, flex_shrink: 1.0, ..default() }));
                        let mut e = button(head, fonts, "Remove line item", "", false);
                        e.insert(Named { name: format!("Remove line item: {line}"), scrolls: true });
                        on_click(&mut e, move |doc| crate::tools::take_line_off(doc, &path, &name, &description));
                    });
                    for row in costed.iter().filter(|r| r.label.split_once(": ").is_some_and(|x| x.1 == line)) {
                        let what = row.label.split_once(": ").map(|x| x.0).unwrap_or("");
                        // Each step keeps its flag, and under it what it rests on.
                        c.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }).with_children(|r| {
                            r.spawn(text(fonts, pretty(what), 12.0, if row.derived { Weight::Medium } else { Weight::Regular }, if row.derived { theme::ink() } else { theme::ink_soft() }));
                            r.spawn(Node { flex_grow: 1.0, ..default() });
                            // The mark of how sure stands before the figure it is of, as everywhere else (call 257, point 7).
                            theme::sure_mark(r, row.status);
                            // A quantity is shown to the places it is priced at: 2.9630 CY
                            // at $450.00 is $1,333.35, and 2.96 is not (J21-18).
                            let said = match row.number {
                                Some(x) if view::priced_places(x, &row.unit) == 4 => format!("{} {}", view::figure(x, 4), row.unit),
                                _ => shown(row),
                            };
                            r.spawn(text(fonts, said, 12.0, Weight::Medium, theme::figure_ink(row.status)));
                        });
                        let basis = if row.note.is_empty() { row.basis.clone() } else { format!("{}  ({})", row.basis, row.note) };
                        // The extension of a cost line is the plain product of the quantity and the unit cost shown above it: its basis says so again
                        // in words under each line, and is not written (call 254, point 2). Any other basis is written as before. (The words are
                        // compared here because the row carries no kind of its own for it.)
                        let is_the_plain_product = pretty(what).to_lowercase() == "extension" && row.note.is_empty() && theme::spoken(&row.basis).to_lowercase() == "quantity \u{d7} unit cost";
                        if !basis.is_empty() && !is_the_plain_product {
                            c.spawn(text(fonts, basis, 11.0, Weight::Regular, theme::ink_faint()));
                        }
                    }
                });
            }
        }
    });
    let finish = buildos_world::finish::said_of(&snap.dress, &el.path, el.kind);
    let first = finish.first().map(|(what, _)| first_line(&pretty(what), 28));
    disclosure_noted(p, fonts, doc, 1, "Where it came from", "Where it came from", None, first, where_typing, |p| {
        // What it is dressed in, and what priced on it says so (call 58).
        if !finish.is_empty() {
            heading(p, fonts, "Finish");
            for (what, why) in finish {
                p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(4.0)), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()))).with_children(|r| {
                    r.spawn(text(fonts, what, 12.5, Weight::Medium, theme::ink()));
                    // "The line "..."" says again in words what the cost line below says: said once, there (call 248, M5).
                    let why = if why.to_lowercase().starts_with("the line \"") { "Priced on its line item, below.".to_string() } else { why };
                    r.spawn(text(fonts, why, 13.0, Weight::Regular, theme::ink_soft()));
                });
            }
        }
        // The plane's corners, from the model, to the sixteenth of an inch.
        if !snap.corners.is_empty() {
            heading(p, fonts, "Corners");
            let column = |r: &mut ChildSpawnerCommands, s: String, width: f32, weight: Weight, colour: Color| {
                r.spawn(Node { width: px(width), justify_content: if width > 30.0 { JustifyContent::FlexEnd } else { JustifyContent::FlexStart }, ..default() }).with_child((text(fonts, s, 12.0, weight, colour), TextLayout::no_wrap()));
            };
            p.spawn(Node { padding: UiRect::bottom(px(3.0)), ..default() }).with_children(|r| {
                column(r, String::new(), 22.0, Weight::Regular, theme::ink_faint());
                for name in ["East", "North", "Height"] {
                    column(r, name.into(), 96.0, Weight::Semibold, theme::ink_faint());
                }
            });
            for (i, c) in snap.corners.iter().enumerate() {
                p.spawn((Node { padding: UiRect::vertical(px(4.0)), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()))).with_children(|r| {
                    column(r, format!("{}", i + 1), 22.0, Weight::Regular, theme::ink_faint());
                    for v in c {
                        column(r, units::feet_as_ft_in(*v, 16), 96.0, Weight::Medium, theme::ink());
                    }
                });
            }
        }
        // A wall the work opens: whether it is bearing and what is in it, asked here, with
        // what a bearing wall needs (call 160).
        if el.kind == Kind::Wall && own.iter().any(|r| behind(&r)) {
            behind_the_wall(p, fonts, doc, snap, el, &own);
        }
        if own.iter().any(|r| !r.derived && !behind(&r)) {
            heading(p, fonts, "As drawn");
            // A duct's, a pipe's or a conduit's size, and a click on it to type another (contract 496T).
            if let Some((size, status, source)) = buildos_world::editing::run_size_now(&doc.job, &el.path) {
                let path = el.path.clone();
                on_click(&mut property(p, fonts, "Size", size, status, &source, "", "Change"), move |doc| {
                    doc.open(Entry::Measure, "");
                    doc.measuring = Some((path.clone(), "size".to_string(), true));
                });
                if matches!(doc.entry, Some((Entry::Measure, _))) && doc.measuring.as_ref().is_some_and(|m| m.0 == el.path && m.1 == "size") {
                    entry_box(p, fonts, doc, snap);
                }
            }
            roof_lengths(p, fonts, doc, snap, el);
            for row in own.iter().filter(|r| !r.derived && !behind(r)) {
                // A value a measurement can be put on says so, and a click on it asks for
                // what was read: a length is measured, anything else is checked.
                match snap.takes.iter().find(|t| t.0 == row.label) {
                    None => {
                        // A price is not typed here yet: it is the price list's, and is changed by bringing a price list in (call 209 point 10).
                        let note = if row.label == "price" || row.label.starts_with("quote: ") { "Not typed here: it is what the price list says. To change it, import a price list with the new price (Import, Price list)." } else { "" };
                        property(p, fonts, &pretty(&row.label), shown(row), row.status, &row.basis, note, "");
                    }
                    Some((what, length)) => {
                        let (path, what, length) = (el.path.clone(), what.clone(), *length);
                        let open = matches!(doc.entry, Some((Entry::Measure, _))) && doc.measuring.as_ref().is_some_and(|m| m.0 == path && m.1 == what);
                        let value = door_fact(snap, &row.label).map_or_else(|| shown(row), str::to_string);
                        on_click(&mut property(p, fonts, &pretty(&row.label), value, row.status, &row.basis, "", if length { "Measure" } else { "Check" }), move |doc| {
                            doc.open(Entry::Measure, "");
                            doc.measuring = Some((path.clone(), what.clone(), length));
                        });
                        // What is read is typed right under the value it is read for.
                        if open {
                            entry_box(p, fonts, doc, snap);
                        }
                    }
                }
                // Which face of its walls a slab is measured to is picked, the one it has lit (contract 473M point 7).
                if el.kind == Kind::Floor && row.label == "edge" {
                    p.spawn(Node { column_gap: px(4.0), padding: UiRect::axes(px(6.0), px(2.0)), flex_shrink: 0.0, ..default() }).with_children(|r| {
                        for (label, word) in EDGES {
                            on_click(&mut button(r, fonts, label, "", row.text == word), move |doc| floor_edge(doc, word));
                        }
                    });
                }
            }
        }
        if own.iter().any(|r| r.derived) {
            heading(p, fonts, "Takeoff");
            for row in own.iter().filter(|r| r.derived) {
                if row.label == buildos_world::building::hand::HAND && two_hands(p, fonts, snap) {
                    continue;
                }
                property(p, fonts, &pretty(&row.label), shown(row), row.status, &row.basis, &row.note, "");
            }
        }
    });
    let work_said = buildos_world::check::takes_work(el.kind).then(|| snap.work.get(&el.path).copied().unwrap_or(buildos_world::WorkStatus::New)).map(|w| (w.said().to_string(), Status::Known));
    // A fold is not shown over nothing (call 519): a room, a level or a sheet has nothing done to it here.
    if work_row_holds(snap, el.kind) {
        disclosure(p, fonts, doc, 2, "Work", work_said, doc.marking.is_some(), |p| {
            actions(p, fonts, doc, snap, el, 1);
        });
    }
}

/// Keep each label at its point of the model as the view moves. Where two would lie over
/// each other, the one nearer the eye stays and the other waits until there is room.
#[allow(clippy::type_complexity)]
pub fn place_labels(doc: Res<Doc>, snap: Res<Snapshot>, camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>, mut labels: Query<(Entity, &Label, &mut Node, &mut Visibility, &ComputedNode, Option<&Detail>, Option<&ClearOf>, Option<&SizeOf>, Has<crate::clashmarks::Mark>)>, window: Query<&Window, With<PrimaryWindow>>, mut fitted: Query<(&Fit, &ComputedNode, &mut UiTransform)>, ui: Res<UiScale>, gives: Query<&GivesWay>, mut spare: Query<&mut Node, (With<SpareLine>, Without<Label>)>, mut whole: Local<std::collections::HashMap<Entity, Vec2>>) {
    let Ok((camera, eye)) = camera.single() else { return };
    // A label that has to stay inside its box is lettered smaller where its words are
    // wider than the box is on the screen (call 169).
    for (fit, computed, mut transform) in &mut fitted {
        let xs: Vec<f32> = fit.corners.iter().filter_map(|c| camera.world_to_viewport(eye, *c).ok()).map(|p| p.x).collect();
        if xs.len() < 4 || computed.size.x <= 0.0 {
            continue;
        }
        let (lo, hi) = xs.iter().fold((f32::MAX, f32::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
        let wide = computed.size.x * computed.inverse_scale_factor;
        let k = if wide > 0.0 { ((hi - lo) * 0.92 / wide).clamp(0.92, 1.0) } else { 1.0 };
        if (transform.scale.x - k).abs() > 0.01 {
            transform.scale = Vec2::splat(k);
        }
    }
    let mut wanted: Vec<(Entity, u8, f32, Vec2, Vec2, f32, f32, Vec<Vec2>)> = Vec::new();
    let mut smaller: std::collections::HashMap<Entity, Vec2> = std::collections::HashMap::new();
    whole.retain(|e, _| labels.contains(*e));
    // The window's own dots, and the panels' edges in them: the panels are drawn in units that the lettering's step scales (call 222).
    let (width, height) = window.single().map(|w| (w.width(), w.height())).unwrap_or((1600.0, 900.0));
    let (k, lay) = (ui.0.max(0.1), layout(&doc));
    let (left_px, right_px, bar_px) = (lay.left_in * k, lay.right_in * k, dock_height(&doc) * k);
    // The clear part of the window, and what is set down on the plan, in the panels' units.
    let (clear_lo, clear_hi) = (Vec2::new(lay.left_in + 20.0, TOP_H + 70.0), Vec2::new(width / k - lay.right_in - 20.0, height / k - dock_height(&doc) - STATUS_H - 20.0));
    let seen = |corners: &[Vec3]| -> Option<Vec<Vec2>> { corners.iter().map(|c| camera.world_to_viewport(eye, *c).ok().map(|p| p / k)).collect() };
    let sized = doc.plan && labels.iter().any(|l| l.7.is_some());
    let on_this_plan = |of: fn(Kind) -> bool| -> Vec<Vec<Vec2>> { snap.drawn.iter().filter(|p| sized && of(p.kind) && p.storey == doc.show.storey && on_show(&doc, p)).filter_map(|p| seen(&corners_of(doc.origin, &p.shape))).collect() };
    let (things, runs, walls) = (on_this_plan(Kind::is_placed), on_this_plan(Kind::is_segment), on_this_plan(|k| k == Kind::Wall));
    for (entity, label, _, _, computed, detail, clear, size, clash) in &labels {
        // A thing's name is written over it only while it is a fit size on the screen (call 218, point 2). On plan the drawing
        // keeps its words as it always did.
        if let Some(d) = detail.filter(|_| !doc.plan) {
            let away = eye.translation().distance(label.at);
            let shown = if d.layer {
                if d.tag { crate::nav::tag_shown(d.feet, away, height) } else { crate::nav::label_shown(d.feet, away, height) }
            } else {
                // No layer on: the selected thing, or the one that fills the middle of the clear part of the window.
                let middle = Vec2::new((left_px + width - right_px) / 2.0, (TOP_H * k + 70.0 * k + height - bar_px - STATUS_H * k) / 2.0);
                let centre = camera.world_to_viewport(eye, label.at - Vec3::Y * (0.25 + d.drop)).ok();
                centre.is_some_and(|c| crate::nav::name_without_layer(d.keep_in_view, crate::nav::dots_across(d.feet, away, height), c.distance(middle), height))
            };
            if !shown {
                continue;
            }
        }
        let towards = if doc.plan { Vec3::Y } else { eye.translation() - label.at };
        if label.facing.is_some_and(|n| n.dot(towards) <= 0.0) {
            continue;
        }
        let Ok(at) = camera.world_to_viewport(eye, label.at) else { continue };
        // From here the place is in the panels' units.
        let at = at / k;
        let (width, height_ui) = (width / k, height / k);
        let half = computed.size * computed.inverse_scale_factor / 2.0 + Vec2::splat(2.0);
        // A label with a line that gives way (`GivesWay`): whole, its size is kept; its line put away, it asks first for the room it had
        // whole, and failing that stands as it is.
        let half = match gives.get(entity).ok().and_then(|g| spare.get(g.0).ok()).map(|line| line.display == Display::None) {
            Some(false) if computed.size.x > 0.0 => {
                whole.insert(entity, half);
                half
            }
            Some(true) => {
                smaller.insert(entity, half);
                whole.get(&entity).copied().unwrap_or(half)
            }
            _ => half,
        };
        // A wall's size on a plan: off the wall, and at the first place along it where it lies on nothing set down.
        if let Some(size) = size {
            let Some(wall) = seen(&size.corners) else { continue };
            let mut places = size_stands(size, &wall, half, |at| camera.world_to_viewport(eye, at).ok().map(|p| p / k));
            places.retain(|p| !things.iter().chain(&walls).any(|t| lies_over(t, *p, half)));
            // A place clear of every run comes before one over a run, each in its order.
            places.sort_by_key(|p| runs.iter().any(|r| lies_over(r, *p, half)));
            if !places.is_empty() {
                let first = places.remove(0);
                wanted.push((entity, label.rank, eye.translation().distance(label.at), first, half, 0.0, 0.0, places));
            }
            continue;
        }
        // The name written on the thing selected stands clear above it, so that it does not lie over the thing (call 257, finding 17).
        // A thing with a shape has it clear of the thing, wherever the thing lies on the screen (contract 472F, point 5).
        let stood = clear.and_then(|c| seen(&c.0)).and_then(|corners| stand_clear(&corners, at, half, clear_lo + half, clear_hi - half));
        let at = if let Some(stood) = stood { stood } else if label.rank == 0 && label.facing.is_none() && detail.is_none() && doc.bench.is_none() { at - Vec2::new(0.0, half.y + 12.0) } else { at };
        // Seen from straight above, a clash's mark stands on the crossing it is of (the foot it stands over it is toward the eye): off it by the
        // same for every mark, so that no two that stood apart come together (contract 472F, point 5).
        let of_a_clash = clash && doc.plan && label.rank > 0;
        let at = if of_a_clash { at - Vec2::new(0.0, CLASH_OFF) } else { at };
        // A thing that fills the window has its name written above it, out of sight: the name is kept in the clear part of the window.
        let at = match detail.filter(|d| (d.keep_in_view || !d.layer) && !doc.plan) {
            Some(d) => {
                let dots = crate::nav::dots_across(d.feet, eye.translation().distance(label.at), height) / k;
                let lo = Vec2::new(lay.left_in + 20.0, TOP_H + 70.0) + half;
                let hi = Vec2::new(width - lay.right_in - 20.0, height_ui - dock_height(&doc) - STATUS_H - 20.0) - half;
                // The name stands a quarter foot above the thing: it is the thing's size plus that gap that may lie out of the window.
                let reach = dots * (1.0 + 0.25 / d.feet.max(0.01));
                crate::nav::pull_in(at, reach, lo, hi)
            }
            None => at,
        };
        // A tag's other places on its own run, as the window has them (the panels' units), for when its own is taken.
        let alts: Vec<Vec2> = detail.filter(|d| d.tag).map(|d| d.alts.iter().filter_map(|w| camera.world_to_viewport(eye, *w + Vec3::Y * 0.25).ok()).map(|p| p / k).collect()).unwrap_or_default();
        wanted.push((entity, label.rank, eye.translation().distance(label.at), at, half, if of_a_clash { f32::MAX } else { detail.map_or(0.0, |d| d.section) }, detail.map_or(0.0, |d| d.feet), alts));
    }
    // Of two that would lie over one another, at the same rank, the larger thing's is kept: by its section, then its length, then the nearer.
    wanted.sort_by(|a, b| a.1.cmp(&b.1).then(crate::nav::larger_first((a.5, a.6, a.2), (b.5, b.6, b.2))));
    // Those that would lie over one another are settled: the one first in the order keeps its place; another that is covered moves along its own run to the
    // nearest place where it lies over none that is kept, and is dropped only when its run has no such place (call 232, point 5a).
    let (lo, hi) = (clear_lo, clear_hi);
    let wants: Vec<(Vec2, Vec2, Vec<Vec2>)> = wanted.iter().map(|w| (w.3, w.4, w.7.clone())).collect();
    let less: Vec<Option<Vec2>> = wanted.iter().map(|w| smaller.get(&w.0).copied()).collect();
    let placed = crate::nav::settle_giving(&wants, &less, lo, hi);
    let mut kept: Vec<(Entity, Vec2, Vec2)> = Vec::new();
    for (w, p) in wanted.iter().zip(placed) {
        if let Some((at, _)) = p {
            kept.push((w.0, at, w.4));
        }
        // The line that gives way: put away where the whole label had no place, and back where it has one again.
        if let Some(mut line) = gives.get(w.0).ok().and_then(|g| spare.get_mut(g.0).ok()) {
            let away = !matches!(p, Some((_, false)));
            let display = if away { Display::None } else { Display::Flex };
            if line.display != display {
                line.display = display;
            }
        }
    }
    for (entity, _, mut node, mut visibility, ..) in &mut labels {
        match kept.iter().find(|k| k.0 == entity) {
            Some((_, at, _)) => {
                let (left, top) = (px(at.x.round()), px(at.y.round()));
                if node.left != left || node.top != top {
                    node.left = left;
                    node.top = top;
                }
                if *visibility != Visibility::Inherited {
                    *visibility = Visibility::Inherited;
                }
            }
            None => {
                if *visibility != Visibility::Hidden {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }
}

/// The wall being drawn: as long as the line the person is on (call 487), or as long as is being typed, and the face it is by: the
/// house's outside, or its own where it is inside the house or by a scan's face (contract 495L, point 5).
fn wall_so_far(doc: &Doc, snap: &Snapshot) -> Option<String> {
    let ahead = doc.draw.ahead.as_ref().filter(|_| doc.draw.tool == Some(crate::tools::Tool::Wall) && doc.draw.found.is_some())?;
    let typed = match &doc.entry {
        Some((Entry::Length, text)) => units::parse_length(text.trim()).ok().and_then(|(long, unit)| long.feet(unit).ok()).filter(|x| *x > 0.0),
        _ => None,
    };
    let over_a_scan = || doc.pointer.is_some_and(|p| snap.drawings.iter().any(|l| crate::plans::is_scan(l) && Some(&l.storey) == doc.show.storey.as_ref() && l.holds([p[0], p[1]])));
    let by = match ahead.side {
        None => "",
        Some(_) if ahead.inside || over_a_scan() => " on its face",
        Some(_) => " outside",
    };
    typed.or(ahead.length).map(|x| format!("{}{by}", units::feet_as_ft_in(x, 16)))
}

/// Where the pointer is on the model, to the sixteenth, in the status bar.
pub fn write_pointer(doc: Res<Doc>, snap: Res<Snapshot>, mut out: Query<&mut Text, With<PointerText>>, mut chip: Query<&mut Node, With<PointerChip>>) {
    let want = if chip_stands(&doc) { Display::Flex } else { Display::None };
    for mut node in &mut chip {
        if node.display != want {
            node.display = want;
        }
    }
    let Ok(mut text) = out.single_mut() else { return };
    // With a tool in hand, what the next pick would snap to is said beside where it is.
    let snapped = doc.draw.found.as_ref().map(|f| f.kind.name()).filter(|n| !n.is_empty()).map(|n| format!("     {n}")).unwrap_or_default();
    let long = wall_so_far(&doc, &snap).map(|l| format!("{l}     ")).unwrap_or_default();
    let s = match doc.pointer {
        Some(p) => format!("{long}{}     {}     {}{snapped}", compass(p[0], 0), compass(p[1], 1), compass(p[2], 2)),
        None => String::new(),
    };
    // Through the one place every word on screen is said, as all other text is.
    let s = theme::spoken(&s);
    if text.0 != s {
        text.0 = s;
    }
}

/// The mark at a scrolling panel's right edge that shows where in its length it is: as
/// long, against the panel, as what is seen is against the whole.
#[derive(Component, Clone, Copy)]
pub struct Thumb(pub usize);

/// A panel's thumb, to be the first child of the panel that scrolls. It stays where it
/// is while what is in the panel goes by.
pub fn thumb(which: usize) -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, right: px(3.0), top: px(6.0), width: px(4.0), height: px(0.0), border_radius: BorderRadius::all(px(2.0)), ..default() },
        BackgroundColor(Color::NONE),
        IgnoreScroll(BVec2::new(false, true)),
        GlobalZIndex(5),
        Pickable::IGNORE,
        Thumb(which),
    )
}

/// The word at a scrolling panel's foot while more of it lies below: a panel that ends
/// part way through a row, with only a thin thumb to say so, read as all there was
/// (J22B-10). It goes when the foot is reached.
#[derive(Component, Clone, Copy)]
pub struct More(pub usize);

/// A panel's "more below": a strip of its own under what scrolls, in the card that holds
/// both. It was a pill laid over the foot of the panel, and it lay on the words there
/// on nearly every screen (J24B-2). A click on it goes a screenful down.
pub fn more_below(card: &mut ChildSpawnerCommands, fonts: &Fonts, which: usize) {
    let mut strip = card.spawn((
        Node { display: Display::None, flex_shrink: 0.0, height: px(22.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: px(5.0), border: UiRect::top(px(1.0)), margin: UiRect::horizontal(px(10.0)), ..default() },
        BorderColor::all(theme::glass_rule()),
        More(which),
        Named { name: "More below".to_string(), scrolls: false },
    ));
    strip.with_children(|m| {
        m.spawn((text(fonts, "more below", 13.0, Weight::Medium, theme::ink_soft()), Pickable::IGNORE));
        // A small arrowhead, drawn: two strokes.
        m.spawn((Node { width: px(6.0), height: px(6.0), border: UiRect { right: px(1.5), bottom: px(1.5), ..default() }, margin: UiRect::bottom(px(3.0)), ..default() }, BorderColor::all(theme::ink_soft()), UiTransform { rotation: Rot2::degrees(45.0), ..default() }, Pickable::IGNORE));
    });
    strip.observe(move |press: On<PointerClick>| {
        if press.button == PointerButton::Primary {
            scrolls_to(which, -320.0, f32::MAX);
        }
    });
}

/// Where the panels that scroll are, as they are laid out now.
#[derive(bevy::ecs::system::SystemParam)]
pub struct PanelBoxes<'w, 's> {
    browser: Query<'w, 's, (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform), With<BrowserScroll>>,
    inspector: Query<'w, 's, (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform), With<InspectorScroll>>,
}

/// The wheel scrolls the panel the pointer is over, and only that: smoothly (it eases to
/// where the wheel sent it), with a thumb at its edge that shows where it is.
#[allow(clippy::type_complexity)]
pub fn scroll_panels(
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    windows: Query<(&Window, Has<PrimaryWindow>)>,
    mut scrolls: ResMut<Scrolls>,
    mut inspector: Query<(&mut ScrollPosition, &ComputedNode), (With<InspectorScroll>, Without<SheetScroll>, Without<BrowserScroll>)>,
    mut sheet: Query<(&mut ScrollPosition, &ComputedNode), (With<SheetScroll>, Without<InspectorScroll>, Without<BrowserScroll>)>,
    mut browser: Query<(&mut ScrollPosition, &ComputedNode), (With<BrowserScroll>, Without<InspectorScroll>, Without<SheetScroll>)>,
    mut thumbs: Query<(&mut Node, &mut BackgroundColor, &Thumb), Without<More>>,
    mut mores: Query<(&mut Node, &More), Without<Thumb>>,
    doc: Res<Doc>,
    boxes: PanelBoxes,
    mut shown: Local<(Option<String>, Option<crate::model::Tab>)>,
) {
    // A panel opens at its head. The right panel kept the place of what it showed
    // before, and a thing just selected opened part way down with its name out of
    // sight; a tab of the sheet opened where the last one had been left (J24B-23, -30).
    let (was_selected, was_tab) = &mut *shown;
    if *was_selected != doc.selected {
        *was_selected = doc.selected.clone();
        set_goal(0, 0.0);
        scrolls.inspector = 0.0;
    }
    if *was_tab != Some(doc.tab) {
        if was_tab.is_some() {
            set_goal(1, 0.0);
            scrolls.sheet = 0.0;
        }
        *was_tab = Some(doc.tab);
    }
    // Which panel the wheel is over: 0 the panel for a thing, 1 the estimate window's sheet, 2 the open sheet of the model window (the job's menus,
    // the layers, the levels, the tool chest). The pointer is asked of each panel's own box, not of a place in the window.
    let mut over = None;
    for (window, primary) in &windows {
        let Some(at) = window.cursor_position() else { continue };
        let on_panel = crate::scene::OVER_PANEL.load(std::sync::atomic::Ordering::Relaxed);
        let within = |node: &ComputedNode, place: &bevy::ui::UiGlobalTransform| {
            let (c, half) = (place.translation, node.size / 2.0);
            let p = at * window.scale_factor();
            p.x >= c.x - half.x && p.x <= c.x + half.x && p.y >= c.y - half.y && p.y <= c.y + half.y
        };
        over = match primary {
            true if on_panel && boxes.browser.iter().any(|(n, t)| within(n, t)) => Some(2),
            true if on_panel && boxes.inspector.iter().any(|(n, t)| within(n, t)) => Some(0),
            true => None,
            false => Some(1),
        };
    }
    // A line of the wheel is 48 dots of a panel; a touchpad's dots are dots.
    let by = if scroll.unit == MouseScrollUnit::Pixel { scroll.delta.y } else { scroll.delta.y * 48.0 };
    // It closes most of the way each frame at sixty frames a second, and all of the way
    // in one frame where frames are slow: a panel never lags a slow machine's wheel.
    let ease = 1.0 - (-time.delta_secs().min(1.0) * 18.0).exp();
    let mut each = |which: usize, now: &mut f32, panel: Option<(Mut<ScrollPosition>, &ComputedNode)>| {
        let Some((mut position, node)) = panel else { return };
        let k = node.inverse_scale_factor;
        let (seen, whole) = (node.size.y * k, node.content_size.y * k);
        // A panel just redrawn has not been laid out yet and has no size: it is left
        // where it was put. Read as "nothing to scroll", that frame sent the panel
        // back to its top for good: a click on a line of the estimate redrew the
        // sheet, and the line just clicked went out of sight (J22A-7).
        if seen <= 0.0 || whole <= 0.0 {
            return;
        }
        let limit = (whole - seen).max(0.0);
        if over == Some(which) && by != 0.0 {
            scrolls_to(which, by, limit);
        }
        let to = goal(which).clamp(0.0, limit);
        set_goal(which, to);
        let next = if (to - *now).abs() < 0.5 { to } else { *now + (to - *now) * ease };
        if next != *now || position.0.y != next {
            *now = next;
            position.0.y = next;
        }
        // The thumb: as long against the panel as what is seen is against the whole,
        // and nothing at all when the whole is seen.
        for (mut thumb, mut ink, Thumb(of)) in &mut thumbs {
            if *of != which {
                continue;
            }
            let (top, tall, shown) = if limit < 1.0 { (0.0, 0.0, Color::NONE) } else {
                let tall = (seen * seen / whole).max(28.0).min(seen - 12.0);
                (6.0 + (seen - 12.0 - tall) * (*now / limit), tall, Color::srgba(0.07, 0.09, 0.12, 0.28))
            };
            if thumb.height != px(tall) || thumb.top != px(top) {
                thumb.height = px(tall);
                thumb.top = px(top);
            }
            if ink.0 != shown {
                ink.0 = shown;
            }
        }
        // The strip takes its own room when it is shown, so what is seen shrinks by
        // its height and there is that much more below: it stays until the foot.
        for (mut strip, More(of)) in &mut mores {
            let want = if *of == which && limit - *now > 12.0 { Display::Flex } else { Display::None };
            if *of == which && strip.display != want {
                strip.display = want;
            }
        }
    };
    let s = &mut *scrolls;
    each(0, &mut s.inspector, inspector.single_mut().ok());
    each(1, &mut s.sheet, sheet.single_mut().ok());
    each(2, &mut s.browser, browser.single_mut().ok());
}

/// A panel with more below ends its rows at a whole row (call 257, point 3). The scroll area ends where the card's room leaves it, part way
/// through a row, and the row there was cut across its letters. While more lies below, the area is made no taller than the foot of the last
/// row that fits above the "more below" strip; at the foot of the panel, or where all of it fits, it has its full room.
#[allow(clippy::type_complexity)]
pub fn whole_rows(
    windows: Query<&Window, With<PrimaryWindow>>,
    ui: Res<UiScale>,
    mut areas: Query<(Entity, &mut Node, &ComputedNode, &bevy::ui::UiGlobalTransform, &ScrollPosition, Option<&Children>), Or<(With<BrowserScroll>, With<InspectorScroll>)>>,
    boxes: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform, Option<&Children>), Without<Thumb>>,
    mut room: Local<(std::collections::HashMap<Entity, f32>, (f32, f32))>,
) {
    // Where the room is measured from: the window's height and the lettering's step. When either changes, what was measured is let go.
    let sign = windows.single().map(|w| (w.height(), ui.0)).unwrap_or((0.0, 1.0));
    if room.1 != sign {
        room.1 = sign;
        room.0.clear();
    }
    let live: Vec<Entity> = areas.iter().map(|a| a.0).collect();
    room.0.retain(|e, _| live.contains(e));
    // The foot of every row of the panel, down from the top of the area, as the panel is laid out now.
    fn feet(children: &Children, boxes: &Query<(&ComputedNode, &bevy::ui::UiGlobalTransform, Option<&Children>), Without<Thumb>>, top: f32, out: &mut Vec<f32>) {
        for child in children.iter() {
            let Ok((node, place, below)) = boxes.get(child) else { continue };
            let k = node.inverse_scale_factor;
            let tall = node.size.y * k;
            if tall <= 0.0 {
                continue;
            }
            match below {
                Some(inner) if tall > 110.0 => feet(inner, boxes, top, out),
                _ => out.push((place.translation.y + node.size.y / 2.0) * k - top),
            }
        }
    }
    for (entity, mut node, computed, place, scroll, children) in &mut areas {
        let k = computed.inverse_scale_factor;
        let (seen, whole) = (computed.size.y * k, computed.content_size.y * k);
        if seen <= 0.0 || whole <= 0.0 {
            continue;
        }
        let cut = node.max_height != Val::Auto;
        // Its full room is what it measures when it is not held in: it overflows, and nothing has been cut from it.
        if !cut && whole > seen + 0.5 && !room.0.contains_key(&entity) {
            room.0.insert(entity, seen);
        }
        let Some(full) = room.0.get(&entity).copied() else { continue };
        let more = whole - full - scroll.0.y > 12.0;
        let want = if more {
            let mut at = Vec::new();
            if let Some(children) = children {
                feet(children, &boxes, (place.translation.y - computed.size.y / 2.0) * k, &mut at);
            }
            // The strip under it takes its own 22.
            let room_here = full - 22.0;
            at.into_iter().filter(|f| *f <= room_here).fold(None, |most: Option<f32>, f| Some(most.map_or(f, |m| m.max(f)))).map(|f| (f + 2.0).min(room_here))
        } else {
            None
        };
        let wanted = want.map_or(Val::Auto, Val::Px);
        let same = match (node.max_height, wanted) {
            (Val::Px(a), Val::Px(b)) => (a - b).abs() < 0.5,
            (a, b) => a == b,
        };
        if !same {
            node.max_height = wanted;
        }
    }
}

/// Where each panel's scrolling is going (the wheel sets it; the panel eases to it).
static GOALS: std::sync::Mutex<[f32; 3]> = std::sync::Mutex::new([0.0; 3]);
fn goal(which: usize) -> f32 {
    GOALS.lock().map(|g| g[which]).unwrap_or(0.0)
}
pub(crate) fn set_goal(which: usize, to: f32) {
    if let Ok(mut g) = GOALS.lock() {
        g[which] = to;
    }
}
fn scrolls_to(which: usize, by: f32, limit: f32) {
    if let Ok(mut g) = GOALS.lock() {
        g[which] = (g[which] - by).clamp(0.0, limit);
    }
}

#[cfg(test)]
mod bar_tests {
    use super::*;

    /// Call 248, point 5: the view fits into the window less the glass standing at its edges: the Job panel at the left while it stands, the
    /// panel for a thing at the right while one is selected, the top bars, and the tools with the card of the tool in hand.
    #[test]
    fn the_glass_at_the_edges_is_what_the_view_is_fitted_inside() {
        let mut doc = crate::build_doc("/nonexistent/glass-edges.json".to_string(), None).expect("a new job");
        doc.fit = crate::screen::Fit { width: 1600.0, folded: crate::screen::folded(1600.0), opened: [false; 2], lettering: 0, window: None };
        let m = crate::clusters::MARGIN;
        let (l, t, r, b) = glass_edges(&doc);
        assert_eq!((l, r), (m, m), "nothing selected: the margin at the left and the right, no panel");
        // The job's cluster, and the next-step line while it stands, are at the top.
        assert_eq!(t, m + crate::clusters::CLUSTER_H + 8.0 + 40.0, "the cluster and the next-step line at the top");
        assert!(b >= m + crate::screen::TOOL_H, "the dock is at the foot: {b}");
        doc.glass.guide_away = true;
        assert_eq!(glass_edges(&doc).1, m + crate::clusters::CLUSTER_H + 8.0, "the next step put away: the cluster alone");
        doc.selected = Some("wall-0001".to_string());
        assert_eq!(glass_edges(&doc).2, m, "a thing selected: the view does not move for its panel");
        let before = glass_edges(&doc).3;
        doc.draw.tool = Some(crate::tools::Tool::Wall);
        assert!(glass_edges(&doc).3 > before, "a tool in hand: its card stands over the dock");
    }

    /// Call 264, point 7: a thing selected on a level is let go when the level on show is another, and not before; nothing selected, nothing to let go.
    #[test]
    fn a_thing_that_is_not_drawn_is_not_selected() {
        let mut doc = crate::build_doc("/nonexistent/let-go.json".to_string(), None).expect("a new job");
        let at = buildos_world::building::Shape::Box { at: [0.0, 0.0, 0.0], size: [3.0, 0.1, 2.0], angle: 0.0 };
        let window = buildos_world::building::Placement { path: "window-0001".into(), name: "west window".into(), kind: Kind::Window, storey: Some("storey-ground".into()), system: None, discipline: Kind::Window.discipline(), shape: at, status: buildos_world::value::Status::Assumed, form: None, tag: None, stack: false };
        let mut snap = Snapshot::default();
        let mut drawing = crate::scene::Drawing::default();
        snap.drawn.push(window);
        assert!(!selection_not_drawn(&doc, &snap, &drawing), "nothing selected: nothing to let go");
        doc.selected = Some("window-0001".to_string());
        assert!(!selection_not_drawn(&doc, &snap, &drawing), "all levels on show: drawn");
        doc.show.storey = Some("storey-ground".to_string());
        assert!(!selection_not_drawn(&doc, &snap, &drawing), "its own level on show: drawn");
        doc.show.storey = Some("storey-foundation".to_string());
        assert!(selection_not_drawn(&doc, &snap, &drawing), "another level on show: not drawn");
        doc.show.storey = None;
        doc.show.off_levels.insert("storey-ground".to_string());
        assert!(selection_not_drawn(&doc, &snap, &drawing), "its level's switch off: not drawn");
        doc.show.off_levels.clear();
        doc.selected = Some("not-there".to_string());
        doc.show.storey = Some("storey-foundation".to_string());
        assert!(!selection_not_drawn(&doc, &snap, &drawing), "a thing the drawing does not hold is left as it is");
        // A window is drawn with its wall: in the scene's list of openings while the picture is of what is on show now; a picture of something else says nothing.
        snap.fabric.push(("opening".into(), buildos_world::view::ElementRows { path: "window-0002".into(), name: "east window".into(), kind: Kind::Window, depth: 0, rows: vec![], notes: vec![] }));
        doc.selected = Some("window-0002".to_string());
        doc.show.storey = Some("storey-foundation".to_string());
        assert!(!selection_not_drawn(&doc, &snap, &drawing), "no picture yet of what is on show: nothing said");
        drawing.drawn_for = Some((doc.show.clone(), doc.plan));
        assert!(selection_not_drawn(&doc, &snap, &drawing), "the picture is of what is on show and the window is not in it");
        drawing.openings.push(("window-0002".into(), Kind::Window, [Vec3::ZERO; 4]));
        assert!(!selection_not_drawn(&doc, &snap, &drawing), "in the picture: drawn");
    }

    /// Call 264, point 10: the top of a sheet follows the next-step line's real height. The line "Next: Add the floor and name the rooms \u{b7} 3 of 10" (call
    /// 281 added "done"; call 299 took it off) is 48 letters, about 331.2 dots at 6.9 a letter. In a window 1366 wide the room is 1366 x 0.6 - 56 = 763: one line. In one 400 wide it is
    /// 240 - 56 = 184 and 331.2 / 184 = 1.8 rounds up to two. One line stands 32 high; two stand 32 + 17 = 49; the sheet's top is 8 under the line: 17 lower with two.
    #[test]
    fn the_top_of_a_sheet_follows_the_next_step_lines_real_height() {
        let words = "Next: Add the floor and name the rooms \u{b7} 3 of 10";
        assert_eq!(crate::clusters::next_said("Add the floor and name the rooms", 3, 10), words);
        assert_eq!(words.chars().count(), 48);
        assert_eq!(crate::clusters::next_step_lines(words, 1366.0), 1);
        assert_eq!(crate::clusters::next_step_lines(words, 400.0), 2);
        assert_eq!(crate::clusters::next_step_height(1), 32.0);
        assert_eq!(crate::clusters::next_step_height(2), 49.0);
        let mut doc = crate::build_doc("/nonexistent/next-top.json".to_string(), None).expect("a new job");
        doc.fit = crate::screen::Fit { width: 1366.0, folded: crate::screen::folded(1366.0), opened: [false; 2], lettering: 0, window: None };
        let (one, _) = crate::clusters::sheet_room_for(&doc, 1);
        let (two, _) = crate::clusters::sheet_room_for(&doc, 2);
        assert_eq!(one, crate::clusters::MARGIN + crate::clusters::CLUSTER_H + 8.0 + 32.0 + 8.0);
        assert_eq!(two - one, 17.0, "a second line moves the sheet down by its height");
        assert_eq!(crate::clusters::sheet_room(&doc).0, one, "the old room is the one-line room");
        doc.glass.guide_away = true;
        assert_eq!(crate::clusters::sheet_room_for(&doc, 2).0, crate::clusters::MARGIN + crate::clusters::CLUSTER_H + 8.0, "put away: no line to lie under");
    }

    /// Call 264, point 10 (L10): a row says its first words, ended between words and never with dots: "Lap siding, painted white" at 22 letters is "Lap siding, painted" (19).
    #[test]
    fn a_shut_row_says_the_first_words_of_what_it_holds_cut_at_a_word() {
        assert_eq!(first_words("Lap siding, painted white", 22), "Lap siding, painted");
        assert_eq!(first_words("Siding", 22), "Siding");
        assert_eq!(first_words("", 22), "");
        assert_eq!(first_words("Extraordinarilylongwordthatcannotfit here", 10), "");
    }

    /// Call 267, point 4: a shut row says the first line of what it opens to, cut at the first comma or full stop, and between words if still too long (here 28
    /// letters). By hand: "Lap siding, cedar, on 7 in exposure" has its comma after "Lap siding" (10 letters): "Lap siding". "Cedar shakes. Stained two coats"
    /// has its stop after "Cedar shakes" (12): "Cedar shakes". "Brick" has neither and is 5 letters: "Brick". "" is nothing, and the row shows no words, as it shows
    /// none today for a value with no source. And "Standing seam metal roof panels in two colours" has neither, is 45 letters: cut between words at 28 it is
    /// "Standing seam metal roof" (24; adding " panels" makes 31). A figure's stop is not a stop: "Siding 3.5 in, cedar" is "Siding 3.5 in".
    #[test]
    fn a_shut_row_says_the_first_line_cut_at_a_comma_or_a_stop() {
        assert_eq!(first_line("Lap siding, cedar, on 7 in exposure", 28), "Lap siding");
        assert_eq!(first_line("Cedar shakes. Stained two coats", 28), "Cedar shakes");
        assert_eq!(first_line("Brick", 28), "Brick");
        assert_eq!(first_line("", 28), "");
        assert_eq!(first_line("Standing seam metal roof panels in two colours", 28), "Standing seam metal roof");
        assert_eq!(first_line("Siding 3.5 in, cedar", 28), "Siding 3.5 in");
    }

    /// Call 267, point 1: the dock folds against the room it really has beside the view's cluster, at every step of lettering, keeping 12 between them. At 1366
    /// dots wide, the steps x1.00, x1.15, x1.30, x1.50 give windows 1366, 1188, 1051 and 911 units wide; the view's cluster measured 580 units; the room is the
    /// window less 2 x 16 for the margins, less 580, less 12: 742, 564, 427, 287; whatever tools stand, the dock's line is within that room less the 6 kept, and
    /// the dock and the cluster are 12 apart at the least.
    #[test]
    fn the_dock_folds_against_the_view_clusters_real_width_at_every_step_of_lettering() {
        let mut doc = crate::build_doc("/nonexistent/dock-room.json".to_string(), None).expect("a new job");
        doc.glass.came.more = true;
        doc.glass.view_real = 580.0;
        let mut last_room = f32::MAX;
        for step in 0..4u8 {
            let k = crate::screen::lettering_scale(step);
            doc.fit = crate::screen::Fit { width: 1366.0 / k, folded: crate::screen::folded(1366.0 / k), opened: [false; 2], lettering: step, window: None };
            let room = layout(&doc).bar;
            assert_eq!(room, 1366.0 / k - 2.0 * crate::clusters::MARGIN - 580.0 - 12.0, "step {step}: the room beside the cluster, less the 12 kept");
            assert!(room < last_room, "step {step}: larger text leaves less room");
            last_room = room;
            let plan = dock_plan(&doc);
            let line = dock_line(plan.building, plan.groups_stand, plan.edit);
            if plan.building > 0 || plan.groups_stand {
                assert!(line <= room, "step {step}: the dock's line {line} is within the room {room}");
            }
        }
        // The measured width is what folds it: a wider cluster leaves less.
        doc.fit = crate::screen::Fit { width: 1051.0, folded: crate::screen::folded(1051.0), opened: [false; 2], lettering: 2, window: None };
        let narrow = layout(&doc).bar;
        doc.glass.view_real = 640.0;
        assert_eq!(narrow - layout(&doc).bar, 60.0, "60 more units of cluster take 60 from the dock's room");
    }

    /// Call 267, point 1: a thing's panel begins 8 under the price's cluster's real bottom. One line: 16 + 40 + 8 = 64; on two lines (below 1100 units wide, with a
    /// question to verify): 16 + 62 + 8 = 86.
    #[test]
    fn a_things_panel_begins_under_the_price_clusters_real_bottom() {
        let mut doc = crate::build_doc("/nonexistent/panel-top.json".to_string(), None).expect("a new job");
        doc.glass.came.price = true;
        let mut questions = 0;
        doc.fit = crate::screen::Fit { width: 1600.0, folded: crate::screen::folded(1600.0), opened: [false; 2], lettering: 0, window: None };
        assert_eq!(crate::clusters::MARGIN + price_cluster_h(&doc, questions) + 8.0, 64.0, "one line");
        doc.fit = crate::screen::Fit { width: 911.0, folded: crate::screen::folded(911.0), opened: [false; 2], lettering: 3, window: None };
        assert_eq!(crate::clusters::MARGIN + price_cluster_h(&doc, questions) + 8.0, 64.0, "narrow, no VIF: the cluster has one row");
        questions = 3;
        assert_eq!(crate::clusters::MARGIN + price_cluster_h(&doc, questions) + 8.0, 86.0, "two lines: under the second");
        doc.fit = crate::screen::Fit { width: 1100.0, folded: crate::screen::folded(1100.0), opened: [false; 2], lettering: 0, window: None };
        assert_eq!(crate::clusters::MARGIN + price_cluster_h(&doc, questions) + 8.0, 64.0, "1100 units: one line again");
    }

    /// Call 281: the words of the Next chip, of the price's two counts, of the Lettering row and of Save on the Keys sheet; and the empty tool chest's.
    #[test]
    fn the_words_of_call_281_as_a_person_reads_them() {
        assert_eq!(crate::clusters::next_said("Clear the VIF list", 9, 10), "Next: Clear the VIF list \u{b7} 9 of 10");
        assert_eq!(buildos_world::view::no_line_said(1), "1 drawn, no line");
        assert_eq!(buildos_world::view::no_line_said(3), "3 drawn, no line");
        assert_eq!(buildos_world::view::no_price_said(1), "1 line, no price");
        assert_eq!(buildos_world::view::no_price_said(2), "2 lines, no price");
        let steps: Vec<&str> = (0..4).map(crate::screen::lettering_said).collect();
        assert_eq!(steps, ["Text size: 1 of 4", "Text size: 2 of 4", "Text size: 3 of 4", "Text size: 4 of 4"]);
        assert_eq!(crate::screen::lettering_said(9), "Text size: 4 of 4", "a step past the last is the last");
        let save = |os| crate::clusters::keys_said(os).into_iter().find(|k| k.1 == "Save").map(|k| k.0);
        assert_eq!(save("linux").as_deref(), Some("Ctrl+S or F2"));
        assert_eq!(save("macos").as_deref(), Some("Cmd+S or F2"));
        assert_eq!(crate::clusters::keys_said("linux").len(), 23, "every key is still listed");
        assert!(CHEST_EMPTY.starts_with("No items yet."));
    }

    /// Call 290, point 1, and call 292, points 2 and 3: with overhead and profit never typed the price says what it needs, in full over the model and on
    /// the price's card, "needs both" in the recap's cell; the rows' dollars read "no figure".
    #[test]
    fn a_percentage_never_entered_and_the_price_that_needs_it() {
        use buildos_world::{Markup, Status as S};
        let mut job = buildos_world::sample::house_priced();
        let est = view::estimate(&mut job);
        for short in [false, true] {
            assert_eq!(crate::sheet::price_said(&est, short).0, crate::sheet::dollars(Some(&est.price)).0, "a price with a figure is said as before");
        }
        let root = job.root();
        job.world.entity_mut(root).remove::<Markup>();
        let est = view::estimate(&mut job);
        assert_eq!(crate::sheet::price_said(&est, false).0, "needs overhead and profit");
        assert_eq!(crate::sheet::price_said(&est, true).0, "needs both");
        assert_eq!(crate::sheet::dollars(Some(&est.overhead)).0, "Unknown");
        let path = job.world.get::<buildos_world::Node>(root).map(|n| n.path.clone()).unwrap();
        job.set(&path, "overhead", Some("10"), S::Known, "made-up").unwrap();
        let est = view::estimate(&mut job);
        assert_eq!(crate::sheet::price_said(&est, false).0, "needs profit");
        assert_eq!(crate::sheet::price_said(&est, true).0, "needs profit");
        assert_eq!(crate::sheet::dollars(Some(&est.profit)).0, "Unknown");
        // Profit entered as not known: it is not a box left empty, and the price has no figure.
        job.set(&path, "profit", None, S::Unknown, "the owner has not said").unwrap();
        let est = view::estimate(&mut job);
        assert_eq!(crate::sheet::price_said(&est, false).0, "Unknown");
        // No job cost: the price has no figure, whatever is entered.
        let mut none = buildos_world::sample::sample();
        let est = view::estimate(&mut none);
        assert!(est.job_cost.value.is_none());
        assert_eq!(crate::sheet::price_said(&est, false).0, "Unknown");
    }

    /// Call 264, L9: the header over a thing's cost lines says how many there are, and no figure: three lines, none, and none with an allowance standing.
    #[test]
    fn the_header_over_the_cost_lines_says_their_count_and_no_price() {
        assert_eq!(cost_lines_said(3), "Line items: 3");
        assert_eq!(cost_lines_said(1), "Line items: 1");
        assert_eq!(cost_lines_said(0), "Line items", "none, the allowance stands in the row above");
        assert!(!cost_lines_said(3).contains("Price") && !cost_lines_said(3).contains('$'));
    }

    /// Call 272, by hand: 64 units at the four steps of lettering (1, 1.15, 1.3, 1.5) is 64, 73.60, 83.20 and 96 dots; the dock's box is 64, 73, 83
    /// and 96: a whole dot, and never over the figure as written.
    #[test]
    fn the_docks_box_is_a_whole_dot_and_never_over_one_tool_as_written() {
        for (step, dots) in [(0u8, 64.0f32), (1, 73.0), (2, 83.0), (3, 96.0)] {
            let k = crate::screen::lettering_scale(step);
            let laid = dock_box(step) * k;
            assert!((laid - dots).abs() < 0.001, "step {step}: {laid} dots, not {dots}");
            assert!(laid <= 64.0 * k + 0.001, "step {step}: {laid} is over {}", 64.0 * k);
        }
    }

    /// Call 264, points 4, 8 and 9, figures by hand. The sheet's room: the window's foot less the dock (TOOL_H + 2 x DOCK_PAD_Y + 2) less the margin and 8
    /// is where it ends, with the card of what was said up or not: the same number. A bare chip does not stand without a place; a word is broken
    /// Call 473, point 3: a narrow plan leaves room for the tool's card at its two and three lines, the same with or without a tool; a wide one,
    /// a sheet open and the 3D view are as they were. By hand: 104 for the card less the 54 always left is 50 more at the foot.
    #[test]
    fn a_narrow_plan_leaves_room_for_the_tools_card_on_three_lines() {
        let mut doc = crate::build_doc("/nonexistent/narrow.json".to_string(), None).expect("a new job");
        let fit = |width: f32| crate::screen::Fit { width, folded: crate::screen::folded(width), opened: [false; 2], lettering: 0, window: None };
        doc.fit = fit(1600.0);
        doc.plan = true;
        let wide = glass_edges(&doc).3;
        doc.fit = fit(720.0);
        assert_eq!(glass_edges(&doc).3, wide + 50.0, "narrow, on the plan");
        doc.plan = false;
        assert_eq!(glass_edges(&doc).3, wide, "the 3D view is as it was");
        doc.plan = true;
        doc.glass.menu = Some(crate::clusters::Menu::Job);
        assert_eq!(glass_edges(&doc).3, wide, "a sheet open ends above the dock as before");
    }

    /// Call 472, point 3: the card keeps to the foot until it would lie on the thing picked; then it goes where it lies on nothing picked. The
    /// figures by hand: a window 1600 by 960, a card 540 by 125 at the foot (left 16, top 712, so to 837 down), a wall picked from 640 to 670
    /// across the card's foot; the first place clear of it is the middle under the top bars, (1600 - 540) / 2 = 530 across, 16 + 40 + 8 = 64 down.
    #[test]
    fn what_was_said_keeps_clear_of_the_thing_picked() {
        let home = [16.0, 712.0, 540.0, 125.0];
        let window = [1600.0, 960.0];
        assert_eq!(said_place(home, window, None, None, &[]), None, "nothing picked: it stays at the foot");
        assert_eq!(said_place(home, window, Some([1117.0, 215.0, 13.0, 490.0]), None, &[]), None, "a wall away to the east: it stays");
        let south_wall = [273.0, 640.0, 710.0, 105.0];
        assert_eq!(said_place(home, window, Some(south_wall), None, &[]), Some([530.0, 64.0]), "over the wall: under the top bars");
        // Where that lies on another floating thing, the very top is tried before anything that lies on the picked wall.
        let other = [520.0, 72.0, 200.0, 40.0];
        let at = said_place(home, window, Some(south_wall), None, &[other]).expect("it goes somewhere");
        let spot = [at[0], at[1], home[2], home[3]];
        assert_eq!((lies_on(spot, south_wall), lies_on(spot, other)), (0.0, 0.0), "clear of both at {at:?}");
    }

    /// between words, in two lines, never with dots; the tool's card stands only with a tool or a typed value in hand.
    #[test]
    fn what_was_said_stands_aside_for_the_job_sheets_and_a_bare_strip_is_not_drawn() {
        let mut doc = crate::build_doc("/nonexistent/aside.json".to_string(), None).expect("a new job");
        doc.fit = crate::screen::Fit { width: 1366.0, folded: crate::screen::folded(1366.0), opened: [false; 2], lettering: 0, window: None };
        doc.say(Tone::Warned, "Something was not in the file, and the card has to say what.");
        assert!(message_card_up(&doc), "a warning stands on the card");
        let without = crate::clusters::sheet_room(&doc);
        assert!(!said_aside(&doc), "no sheet: the card is drawn");
        doc.glass.menu = Some(crate::clusters::Menu::Job);
        assert!(said_aside(&doc) && job_sheet_open(&doc), "the job's menu open: the card stands aside");
        assert_eq!(crate::clusters::sheet_room(&doc), without, "the room is the same with the card up or not: nothing is reserved for it");
        assert_eq!(without.1, glass_edges(&doc).3 + 8.0, "ends 8 above the dock");
        assert!(message_exists(&doc), "it is still there to come back, and in Activity log");
        for menu in [crate::clusters::Menu::Bring, crate::clusters::Menu::Write, crate::clusters::Menu::Steps, crate::clusters::Menu::Messages, crate::clusters::Menu::Keys] {
            doc.glass.menu = Some(menu);
            assert!(said_aside(&doc), "{menu:?} shares the place");
        }
        // (Call 472, point 3: the tool chest is where Delete item, Rename item, New item and the bench are worked, so what they say is said
        // with it open, past the sheet.)
        doc.glass.menu = Some(crate::clusters::Menu::Items);
        assert!(job_sheet_open(&doc) && !said_aside(&doc), "the tool chest open: what is said is seen");
        assert_eq!(said_inset(&doc), crate::clusters::ITEMS_W + 8.0, "and past the sheet, not on it");
        doc.glass.menu = Some(crate::clusters::Menu::Job);
        assert_eq!(said_inset(&doc), 0.0, "no sheet of that kind: the card is at the foot's left");
        doc.glass.menu = Some(crate::clusters::Menu::View);
        assert!(!said_aside(&doc), "the view's sheets are another place");
        doc.glass.menu = None;
        assert!(!said_aside(&doc), "the menu shut: it comes back");
        // The chip that reads the pointer holds nothing without a place.
        doc.plan = true;
        doc.pointer = None;
        assert!(!chip_stands(&doc), "no place to read: no bar saying only Plan");
        doc.pointer = Some([1.0, 2.0, 0.0]);
        assert!(chip_stands(&doc));
        doc.glass.menu = Some(crate::clusters::Menu::Job);
        assert!(!chip_stands(&doc), "a sheet open: it stands aside");
        // The strip over the dock: only with a tool in hand or a value being typed; the dock's height agrees.
        doc.glass.menu = None;
        doc.draw.tool = None;
        doc.entry = None;
        assert!(!strip_stands(&doc));
        let bare = dock_height(&doc);
        assert_eq!(bare, crate::screen::TOOL_H + 2.0 * crate::screen::DOCK_PAD_Y + 2.0);
        doc.draw.tool = Some(crate::tools::Tool::Wall);
        assert!(strip_stands(&doc));
        assert_eq!(dock_height(&doc), bare + 54.0);
    }

    /// The first words of a new job are 69 letters: one line of 78; at 40 the break falls after "at the" (38 letters), the rest is the second line (30); at 20
    /// four lines (call 290, point 5): "A new job, not yet" (18), "saved. Next, at the" (19), "top left, says where" (20), "to start." (9). A message four
    /// lines do not hold gives its first three and, as the fourth, "The rest is under What was said." (the whole of it is there): 80 times "word " at 78
    /// is three lines of fifteen "word"s (74 letters) and that line. No line ends in dots.
    #[test]
    fn a_message_is_broken_between_words_in_four_lines_and_never_cut_with_dots() {
        let said = "A new job, not yet saved. Next, at the top left, says where to start.";
        assert_eq!(said.chars().count(), 69);
        assert_eq!(said_in_lines(said, 78, 4), vec![said.to_string()], "it fits one line of 78: one line");
        let two = said_in_lines(said, 40, 4);
        assert_eq!(two, vec!["A new job, not yet saved. Next, at the".to_string(), "top left, says where to start.".to_string()]);
        let four = said_in_lines(said, 20, 4);
        assert_eq!(four, vec!["A new job, not yet".to_string(), "saved. Next, at the".to_string(), "top left, says where".to_string(), "to start.".to_string()], "four lines at 20");
        let long = said_in_lines(&"word ".repeat(80), 78, 4);
        let fifteen = vec!["word"; 15].join(" ");
        assert_eq!(fifteen.chars().count(), 74);
        assert_eq!(long, vec![fifteen.clone(), fifteen.clone(), fifteen, "More in Activity log.".to_string()], "three lines of fifteen, then where the rest is");
        for l in long.iter().chain(four.iter()) {
            assert!(!l.ends_with("...") && !l.ends_with('\u{2026}'));
        }
        assert!(said_in_lines("", 78, 4).is_empty());
        let doc = crate::build_doc("/nonexistent/first-words.json".to_string(), None).expect("a new job");
        assert_eq!(doc.message, "A new job, not yet saved. Next, at the top left, says where to start.", "a new job's first words");
    }

    /// Call 264, point 1, the figures worked by hand (tool widths: a word of n letters is n x 6.9 + 13 dots, at least 56, and a tool that opens a list
    /// 20 more for its caret; between groups 17 dots; 8 each side and 2 for the dock's edge): the six building tools 6 x 56 + 5 x 6 = 366; Cabinets
    /// and items 158, Systems 82, and 6 between = 246; More tools 102; Move and Delete 56 + 56 + 6 = 118. All of it: 366 + 246 + 118 + 2 x 17 + 18 = 782.
    /// More tools in place of the two: 366 + 102 + 118 + 34 + 18 = 638. With one building tool (56) in all: 56 + 102 + 118 + 34 + 18 = 328.
    #[test]
    fn the_dock_folds_what_the_room_does_not_hold_into_more_tools_and_keeps_move_and_delete() {
        assert_eq!(dock_line(6, true, true), 782.0);
        assert_eq!(dock_line(6, false, true), 638.0);
        assert_eq!(dock_line(1, false, true), 328.0);
        // Room six short of the line is what the plan asks for.
        assert_eq!(dock_plan_for(788.0, true), DockPlan { building: 6, groups_stand: true, edit: true });
        assert_eq!(dock_plan_for(787.0, true), DockPlan { building: 6, groups_stand: false, edit: true }, "one short: the two groups go into More tools");
        assert_eq!(dock_plan_for(644.0, true), DockPlan { building: 6, groups_stand: false, edit: true });
        assert_eq!(dock_plan_for(640.0, true), DockPlan { building: 5, groups_stand: false, edit: true }, "304 + 102 + 118 + 34 + 18 = 576 fits; six do not");
        assert_eq!(dock_plan_for(334.0, true), DockPlan { building: 1, groups_stand: false, edit: true });
        assert_eq!(dock_plan_for(327.0, true), DockPlan { building: 0, groups_stand: false, edit: true }, "Wall alone would be 328 + 6 over");
        // A job with nothing drawn: the six and More tools, no Move and Delete; narrower, the six fold from the last.
        assert_eq!(dock_plan_for(782.0, false), DockPlan { building: 6, groups_stand: false, edit: false });
        // Never a second line, and Move and Delete are never folded away once they have come.
        for room in (100..=1600).step_by(7) {
            let plan = dock_plan_for(room as f32, true);
            assert!(plan.edit, "room {room}");
            assert!(plan.building == 6 || !plan.groups_stand, "room {room}: {plan:?}");
            let line = dock_line(plan.building, plan.groups_stand, plan.edit);
            assert!(line <= room as f32 - 6.0 || (plan.building == 0 && !plan.groups_stand), "room {room}: the line {line} is wider than the room");
        }
    }
}

// ---------------------------------------------------------------- what the pointer is over (call 240, points 2 and 3)

/// What is under the pointer, with everything it lies in: a control's box is under the pointer when any of its pieces are.
pub(crate) fn under_the_pointer(hover: &bevy::picking::hover::HoverMap, parents: &Query<&ChildOf>) -> std::collections::HashSet<Entity> {
    let mut set = std::collections::HashSet::new();
    for hit in hover.values().flat_map(|m| m.keys()) {
        let mut at = *hit;
        set.insert(at);
        while let Ok(up) = parents.get(at) {
            at = up.parent();
            set.insert(at);
        }
    }
    set
}

/// Under the pointer a wash lies on a control that has no box of its own (a little ink), or a little deeper on one that has a fill; the moment
/// the pointer leaves, the control is as it was. Only a control that was under the pointer is touched.
pub fn hover_wash(hover: Res<bevy::picking::hover::HoverMap>, parents: Query<&ChildOf>, mut washed: Query<&mut BackgroundColor, With<theme::Washed>>, mut was: Local<std::collections::HashMap<Entity, Color>>) {
    let under = under_the_pointer(&hover, &parents);
    was.retain(|entity, original| {
        if under.contains(entity) {
            return true;
        }
        if let Ok(mut background) = washed.get_mut(*entity) {
            background.0 = *original;
        }
        false
    });
    for entity in &under {
        if was.contains_key(entity) {
            continue;
        }
        if let Ok(mut background) = washed.get_mut(*entity) {
            let original = background.0;
            was.insert(*entity, original);
            background.0 = if original.alpha() == 0.0 { theme::hover_wash() } else { original.with_alpha((original.alpha() + 0.14).min(1.0)) };
        }
    }
}

/// The small label of a key, by its control, said when the pointer has rested on the control for half a second (call 240, point 3).
#[derive(Component)]
pub struct KeyTip;

/// What a key's label says: "Key ]", never a bare letter, which over a button reads as a control of its own ("X" as a close
/// button: runners, 2026-12-26). What is more than a key (a tool's name and its key, the job's whole name) is said as it is.
pub(crate) fn key_said(key: &str) -> String {
    let bare = key.chars().count() == 1 || matches!(key, "Del" | "Esc" | "Tab" | "Home" | "Enter" | "Space") || key.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok());
    if bare { format!("Key {key}") } else { key.to_string() }
}

/// Where the key's label stands (its top left corner), so that it covers no control (contract 472F, point 10): under the control
/// it is of, over it, or beside it, the nearest that is clear of every control and inside the window. None where nowhere near is.
/// `controls` are the boxes of what can be pressed, the control's own among them.
pub(crate) fn tip_place(own: Rect, tip: Vec2, controls: &[Rect], window: Vec2) -> Option<Vec2> {
    const GAP: f32 = 6.0;
    let clear = |at: &Vec2| {
        let (lo, hi) = (*at, *at + tip);
        lo.x >= 4.0 && lo.y >= 4.0 && hi.x <= window.x - 4.0 && hi.y <= window.y - 4.0 && controls.iter().all(|c| hi.x <= c.min.x || lo.x >= c.max.x || hi.y <= c.min.y || lo.y >= c.max.y)
    };
    let middle = own.center().y - tip.y / 2.0;
    let mut places = Vec::new();
    for x in [own.min.x, own.max.x - tip.x] {
        places.extend([Vec2::new(x, own.max.y + GAP), Vec2::new(x, own.min.y - GAP - tip.y)]);
    }
    places.extend([Vec2::new(own.max.x + GAP, middle), Vec2::new(own.min.x - GAP - tip.x, middle)]);
    // Then past its neighbours, a step at a time, the nearest first.
    for step in 1..=60 {
        let out = GAP + 4.0 * step as f32;
        places.extend([Vec2::new(own.min.x, own.max.y + out), Vec2::new(own.min.x, own.min.y - out - tip.y), Vec2::new(own.max.x + out, middle), Vec2::new(own.min.x - out - tip.x, middle)]);
    }
    places.into_iter().find(clear)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn key_tip(
    mut commands: Commands,
    cameras: Option<Res<Cameras>>,
    fonts: Res<Fonts>,
    hover: Res<bevy::picking::hover::HoverMap>,
    parents: Query<&ChildOf>,
    keyed: Query<(Entity, &theme::Keyed, &ComputedNode, &UiGlobalTransform, &ComputedUiTargetCamera)>,
    controls: Query<(&Named, &ComputedNode, &UiGlobalTransform, &ComputedUiTargetCamera, &InheritedVisibility, Option<&CalculatedClip>)>,
    window: Query<&Window, With<PrimaryWindow>>,
    ui: Res<UiScale>,
    mut tip: Query<(Entity, &mut Node, &mut Visibility, &Children), With<KeyTip>>,
    mut words: Query<&mut Text>,
    mut resting: Local<(Option<Entity>, Option<std::time::Instant>)>,
) {
    let Some(cameras) = cameras else { return };
    let Ok((_, mut node, mut shown, kids)) = tip.single_mut() else {
        commands.spawn((Node { position_type: PositionType::Absolute, padding: UiRect::axes(px(8.0), px(4.0)), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(theme::SMALL_RADIUS)), ..default() }, BackgroundColor(theme::hex(0x16191D)), BorderColor::all(Color::NONE), Visibility::Hidden, GlobalZIndex(60), UiTargetCamera(cameras.ui), Pickable::IGNORE, KeyTip)).with_child((text(&fonts, "", 11.0, Weight::Medium, Color::WHITE), Pickable::IGNORE));
        return;
    };
    let under = under_the_pointer(&hover, &parents);
    let boxed = |n: &ComputedNode, t: &UiGlobalTransform| Rect::from_center_size(t.translation * n.inverse_scale_factor, n.size() * n.inverse_scale_factor);
    // The label is drawn on this window: a control of the other one has none here.
    let over = keyed.iter().filter(|(e, .., on)| under.contains(e) && on.get() == Some(cameras.ui)).map(|(e, k, n, t, _)| (e, key_said(&k.0), boxed(n, t))).next();
    match over {
        Some((entity, key, own)) => {
            if resting.0 != Some(entity) {
                *resting = (Some(entity), Some(std::time::Instant::now()));
            }
            if resting.1.is_some_and(|since| since.elapsed().as_secs_f32() >= 0.5) {
                for i in 0..kids.len() {
                    if let Ok(mut t) = words.get_mut(kids[i]) {
                        if t.0 != key {
                            t.0 = key.clone();
                        }
                    }
                }
                // Every control in sight. What holds the control whole (its card) is what it stands on, and a tag on the model is no control.
                let all: Vec<Rect> = controls
                    .iter()
                    .filter(|(name, n, t, on, seen, clip)| on.get() == Some(cameras.ui) && seen.get() && n.size().x > 0.0 && !name.name.starts_with("Tag ") && clip.is_none_or(|c| c.contains_point(t.translation)))
                    .map(|(_, n, t, ..)| boxed(n, t))
                    .filter(|c| *c == own || !(c.contains(own.min) && c.contains(own.max)))
                    .collect();
                let size = window.single().map(|w| Vec2::new(w.width(), w.height()) / ui.0.max(0.1)).unwrap_or(Vec2::new(1600.0, 900.0));
                // The words at 11, a little over their width, and the box round them.
                let place = tip_place(own, Vec2::new(key.chars().count() as f32 * 6.6 + 18.0, 25.0), &all, size);
                if let Some(at) = place {
                    node.left = px(at.x);
                    node.top = px(at.y);
                }
                *shown = if place.is_some() { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
        None => {
            *resting = (None, None);
            if *shown != Visibility::Hidden {
                *shown = Visibility::Hidden;
            }
        }
    }
}

#[cfg(test)]
mod trim_switch_tests {
    use super::*;
    use buildos_world::trim::{Piece, PieceKind};

    fn casing(of: &str) -> Piece {
        Piece { kind: PieceKind::Casing, of: of.into(), line: "Exterior casing".into(), from: [0.0; 3], to: [0.0, 0.0, 5.0], face: [0.0, -1.0, 0.0], width: 3.5 / 12.0, thickness: 1.0 / 12.0, sized_from: String::new(), status: buildos_world::value::Status::Assumed }
    }
    fn offered(doc: &Doc, snap: &Snapshot) -> bool {
        layers_state(doc, snap).iter().any(|(name, on, _)| *name == "Trim" && *on)
    }

    /// Call 492, contract 490T2 point 6: whatever trim the house is drawn with has its switch. Casing priced by the each has no pieces and is drawn
    /// all the same (call 193 A). A house with no trim has no switch, and where the model lays pieces the figure is theirs, as it was.
    #[test]
    fn a_house_cased_only_by_the_each_has_its_trim_switch() {
        let doc = crate::build_doc("/nonexistent/trim-switch.json".to_string(), None).expect("a new job");
        let mut snap = Snapshot::default();
        assert!(!offered(&doc, &snap), "no trim: no switch");
        snap.cased.insert("window-0001".to_string());
        assert!(offered(&doc, &snap), "a window cased by the each: the switch");
        assert_eq!(trim_shown(&snap), 1, "one opening cased");
        snap.trim.pieces.push(casing("door-0001"));
        assert!(offered(&doc, &snap), "and with a door cased by its length");
        assert_eq!(trim_shown(&snap), 1, "the model's one piece, as before");
    }
}

#[cfg(test)]
mod wall_lead_tests {
    use super::*;

    /// Call 493, point 4: the figure a wall's panel leads with is the one its finish is priced on.
    #[test]
    fn an_outside_wall_leads_with_its_outside_face_and_a_partition_with_its_face() {
        // A made-up outside wall, 40 ft on its line and 6 in thick: 40.5 ft outside, and the sheet prices that face.
        assert_eq!(wall_lead(Some(334.99)), &[("outside_net_area", "Outside face"), ("outside_length", "Length")]);
        // A partition has no outside: the model gives it 0 SF there, or no figure at all.
        assert_eq!(wall_lead(Some(0.0)), &[("net_area", "One face"), ("plan_length", "Length")]);
        assert_eq!(wall_lead(None), &[("net_area", "One face"), ("plan_length", "Length")]);
    }

    /// The figures named are ones the model gives a wall: a name it does not have would lead the panel with "unknown".
    #[test]
    fn every_figure_the_lead_names_is_one_the_model_works_out_for_a_wall() {
        let source = include_str!("../../world/src/building/figures.rs");
        for lead in [wall_lead(Some(1.0)), wall_lead(None)] {
            for (measure, _) in lead {
                assert!(source.contains(&format!("\"{measure}\"")), "{measure} is not a figure of the model's");
            }
        }
    }
}

/// Contract 487R2: the window's Roof tool and the command line's `roof` are one roof on the same walls, and a roof whose eave is not
/// at its walls' tops has the model's sentence for its panel.
#[cfg(test)]
mod roof_meets_tests {
    use super::*;
    use crate::tools::{pick, settings_entered, Tool};
    use buildos_world::{building, editing as ed, solve, Footprint, Measure, Rise, Val};

    const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

    /// 6 in walls 9 ft high along this ring, drawn on it.
    fn walled(ring: &[[f64; 2]], location: buildos_world::Location) -> Doc {
        let mut doc = crate::build_doc("/nonexistent/roof-meets-test.json".to_string(), None).expect("a new job");
        doc.draw.priced.clear();
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
        let of = ed::wall_type_for(&mut doc.job, "6 in", HOW).expect("a wall type");
        ed::walls(&mut doc.job, &level, &of, ring, true, ed::Top::Height("9 ft"), HOW).expect("the walls");
        for e in doc.job.order.clone() {
            if let Some(mut w) = doc.job.world.get_mut::<buildos_world::Wall>(e) {
                w.location = location;
            }
        }
        doc.job.derive();
        doc.show.storey = Some(level);
        doc
    }

    /// The eave line, and each figure of the roof, by the name of the thing it is of.
    fn roof_of(job: &mut buildos_world::Job) -> (Vec<[f64; 2]>, std::collections::BTreeMap<String, f64>) {
        job.derive();
        let points = job.world.query::<&Footprint>().iter(&job.world).next().and_then(|f| f.points.value.clone()).expect("an outline");
        let mut figures = std::collections::BTreeMap::new();
        let mut q = job.world.query::<(&buildos_world::Node, &Kind, &Measure, &buildos_world::Solved)>();
        for (node, kind, m, _) in q.iter(&job.world) {
            for name in ["plan_area", "surface_area", "true_length"] {
                if let Some(x) = m.0.get(name).and_then(|d| d.value) {
                    figures.insert(format!("{kind:?} {} {name}", node.name), x);
                }
            }
        }
        (points, figures)
    }

    #[test]
    fn the_window_and_the_command_line_draw_one_roof_on_the_same_walls() {
        use buildos_world::Location;
        let ell = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 14.0], [24.0, 14.0], [24.0, 26.0], [0.0, 26.0]];
        let rect = vec![[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
        let partway = vec![[0.0, 0.0], [10.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
        let porch = vec![[0.0, 0.0], [32.0, 0.0], [32.0, 16.0], [0.0, 16.0]];
        for (ring, clicked, location, over) in [
            (&rect, &rect, Location::Centre, "1 ft"),
            (&rect, &rect, Location::ExteriorFinish, "1 ft"),
            (&rect, &partway, Location::Centre, "16 in"),
            (&rect, &porch, Location::Centre, "1 ft"),
            (&ell, &ell, Location::Centre, "0"),
            (&ell, &ell, Location::ExteriorCore, "2 ft"),
        ] {
            let mut window = walled(ring, location);
            settings_entered(&mut window, Tool::Roof, &["6:12", "9 ft", over].map(str::to_string));
            for at in clicked.iter().chain(clicked.first()) {
                pick(&mut window, *at, None);
                assert!(!window.message.starts_with("Can't"), "{}", window.message);
            }
            // As the verb does it (`crates/cli/src/drawing.rs`): the model's eave line, and the model's roof on it.
            let mut verb = walled(ring, location);
            let out = units::parse_length(over).and_then(|(len, unit)| len.feet(unit)).expect("a length");
            let line = building::eave_line(&mut verb.job, clicked, out).expect("an eave line");
            let known = |x| Val { value: Some(x), unit: units::PITCH.into(), status: Status::Assumed, source: "made-up plan".to_string() };
            let footprint = Footprint {
                overhang: None,
                height_above_plate: None,
                edges: line.points.iter().map(|_| known(Rise::Pitch(6.0))).collect(),
                points: Val { value: Some(line.points), unit: units::FT.into(), status: Status::Assumed, source: "made-up plan".to_string() },
                eave_height: Val { value: Some(units::Len::One(9.0)), unit: units::FT.into(), status: Status::Assumed, source: "made-up plan".to_string() },
            };
            solve::new_roof(&mut verb.job, "roof", footprint).expect("a roof");
            let (drawn, typed) = (roof_of(&mut window.job), roof_of(&mut verb.job));
            assert!(!drawn.1.is_empty());
            assert_eq!(drawn, typed, "{clicked:?} {location:?} {over}");
        }
    }

    #[test]
    fn a_roof_off_its_walls_tops_has_a_line_for_its_panel_and_one_on_them_has_none() {
        let rect = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
        for (eave, said) in [
            ("8 ft 6 in", None),
            ("10 ft 2 in", Some("roof 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft")),
            ("8 ft", Some("roof 6 in below the walls' top: 8 ft 6 in at the outside face, top at 9 ft")),
        ] {
            let mut doc = walled(&rect, buildos_world::Location::Centre);
            settings_entered(&mut doc, Tool::Roof, &["6:12", eave, "1 ft"].map(str::to_string));
            for at in rect.iter().chain(rect.first()) {
                pick(&mut doc, *at, None);
            }
            let roof = doc.roof.clone().expect("a roof");
            let list = buildos_world::vif::vif(&mut doc.job);
            assert_eq!(list.eave_off_on(&roof).map(|off| off.said()).as_deref(), said);
            assert!(list.eave_off_on(&roof).is_none_or(|off| off.status == Status::Assumed));
        }
    }
}

#[cfg(test)]
#[path = "panels_473m.rs"]
mod w473m_tests;

#[cfg(test)]
#[path = "panels_500wa.rs"]
mod w500wa_tests;

#[cfg(test)]
#[path = "panels_495l.rs"]
mod w495l_tests;

/// Contract 472F: what a thing's panel and its label hold, read back from what the panels put on the screen, with no window.
#[cfg(test)]
mod picked_thing_tests {
    use super::*;
    mod call488f1_tests {
        include!("panels_488f1.rs");
    }
    use bevy::ecs::system::RunSystemOnce;
    use buildos_world::editing::{self as ed, Entered};
    use buildos_world::{sample, Job};

    /// The job opened and worked, as the program does it (`model::refresh`), with the view set as `set` leaves it.
    struct Shown(World);

    fn opened(job: &mut Job, set: impl FnOnce(&mut Doc)) -> Shown {
        let text = buildos_world::file::save(job);
        let mut doc = crate::build_doc_with("/nonexistent/picked.json".to_string(), None, Some(text)).expect("the job opens");
        set(&mut doc);
        let mut world = World::new();
        world.insert_resource(doc);
        world.init_resource::<Snapshot>();
        world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
        world.run_system_once(crate::model::refresh).expect("worked");
        Shown(world)
    }

    impl Shown {
        fn snap(&self) -> &Snapshot {
            self.0.resource::<Snapshot>()
        }
        /// The words on the screen of what `draw` puts there, in order.
        fn words(&mut self, draw: impl Fn(&mut ChildSpawnerCommands, &Fonts, &Doc, &Snapshot) + Send + Sync + 'static) -> Vec<String> {
            let root = self
                .0
                .run_system_once(move |mut commands: Commands, fonts: Res<Fonts>, doc: Res<Doc>, snap: Res<Snapshot>| commands.spawn(Node::default()).with_children(|p| draw(p, &fonts, &doc, &snap)).id())
                .expect("drawn");
            let mut out = Vec::new();
            self.gather(root, &mut out);
            out
        }
        fn gather(&self, e: Entity, out: &mut Vec<String>) {
            if let Some(t) = self.0.get::<Text>(e) {
                out.push(t.0.clone());
            }
            if let Some(children) = self.0.get::<Children>(e) {
                children.iter().for_each(|c| self.gather(c, out));
            }
        }
        fn panel(&mut self) -> Vec<String> {
            self.words(|p, fonts, doc, snap| selection(p, fonts, doc, snap, snap.selected.as_ref().expect("a thing picked")))
        }
        fn over_the_model(&mut self) -> Vec<String> {
            self.words(overlay)
        }
    }

    fn how() -> Entered<'static> {
        Entered { status: Status::Known, source: "made-up plan" }
    }

    /// What stands right after a label in the panel: its figure.
    fn after<'a>(words: &'a [String], label: &str) -> Option<&'a str> {
        words.iter().position(|w| w == label).and_then(|i| words.get(i + 1)).map(String::as_str)
    }

    fn path_of(job: &mut Job, kind: Kind, name: &str) -> String {
        view::elements(job).into_iter().find(|e| e.kind == kind && e.name.contains(name)).unwrap_or_else(|| panic!("no {name}")).path
    }

    /// Point 1. A strip footing 40 ft long, 20 in by 10 in: 40 x 20/12 x 10/12 = 55.56 cu ft, over 27 is 2.06 CY. And the runners'
    /// of 2026-12-26: a wall 24 ft long, 9 ft high and 6 in thick says its height and its thickness.
    #[test]
    fn a_footing_shows_its_sizes_and_its_concrete_and_a_wall_its_height_and_thickness() {
        let mut job = Job::new("footing", "made-up", "2026-12-26");
        let level = ed::storey(&mut job, "Foundation", "-4 ft", "4 ft", how()).expect("a level");
        let t = ed::footing_type(&mut job, "footing 20 x 10", "20 in", how()).expect("a type");
        let footing = ed::footings(&mut job, &level, &t, &[[0.0, 0.0], [40.0, 0.0]], false, "10 in", how()).expect("a footing").remove(0);
        let words = opened(&mut job, |doc| doc.selected = Some(footing)).panel();
        assert_eq!(after(&words, "Length"), Some("40.00"), "{words:?}");
        assert_eq!(after(&words, "Concrete"), Some("2.06"), "{words:?}");
        assert_eq!(after(&words, "Width"), Some("1' 8\""), "{words:?}");
        assert_eq!(after(&words, "Depth"), Some("10\""), "{words:?}");

        let mut job = Job::new("wall", "made-up", "2026-12-26");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        let t = ed::wall_type(&mut job, "wall 6 in", "6 in", how()).expect("a type");
        let wall = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0]], false, ed::Top::Height("9 ft"), how()).expect("a wall").remove(0);
        let words = opened(&mut job, |doc| doc.selected = Some(wall)).panel();
        assert_eq!(after(&words, "Height"), Some("9' 0\""), "{words:?}");
        assert_eq!(after(&words, "Thickness"), Some("6\""), "{words:?}");
    }

    /// Point 2. The figures are the model's, each under its trade's word: checked on the made-up whole house against `show`'s rows, and
    /// by hand on a hip roof in demos/shinglew.sh.
    #[test]
    fn a_whole_roof_shows_its_squares_its_pitch_and_its_edges() {
        let mut job = sample::house_priced();
        let roof = view::elements(&mut job).into_iter().find(|e| e.kind == Kind::Roof).expect("a roof");
        let figure = |name: &str| roof.rows.iter().find(|r| r.label == name).and_then(|r| r.number).unwrap_or_else(|| panic!("the model gives no {name}"));
        let path = roof.path.clone();
        let words = opened(&mut job, |doc| doc.selected = Some(path)).panel();
        assert_eq!(after(&words, "Squares"), Some(view::figure_shown(figure("squares"), 2).as_str()), "{words:?}");
        assert!(after(&words, "Pitch").is_some_and(|p| p.contains(":12")), "{words:?}");
        for (label, name) in [("Eave", "eave_length"), ("Ridge", "ridge_length"), ("Hip", "hip_length"), ("Valley", "valley_length"), ("Rake", "rake_length")] {
            let x = figure(name);
            let wanted = if x == 0.0 { "none".to_string() } else { format!("{} LF", view::figure_shown(x, 2)) };
            assert_eq!(after(&words, label), Some(wanted.as_str()), "{label}: {words:?}");
        }
    }

    /// A 6 in duct along 2 ft north and a 1 in pipe across it, both 8 ft up: they cross at (4, 2, 8).
    fn crossing() -> (Job, String, String) {
        let mut job = Job::new("crossing", "made-up", "2026-12-26");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        let air = ed::system(&mut job, "Supply air", "Supply Air").expect("a system");
        let cold = ed::system(&mut job, "Cold water", "Domestic Cold Water").expect("a system");
        let duct = ed::segment_type(&mut job, "6 in round", Kind::Duct, "6 in", None, how()).expect("a type");
        let pipe = ed::segment_type(&mut job, "1 in copper", Kind::Pipe, "1 in", None, how()).expect("a type");
        let d = ed::runs(&mut job, &level, Kind::Duct, &duct, &[[2.0, 2.0], [10.0, 2.0]], "8 ft", Some(&air), how()).expect("a duct").remove(0);
        let p = ed::runs(&mut job, &level, Kind::Pipe, &pipe, &[[4.0, 1.0], [4.0, 15.0]], "8 ft", Some(&cold), how()).expect("a pipe").remove(0);
        (job, d, p)
    }

    /// Point 3. The pipe is 1 in of cold water and 14 ft long, and it is in the same space as the duct: a finding, both being Known.
    #[test]
    fn a_run_shows_its_size_its_system_and_its_clash() {
        let (mut job, _, pipe) = crossing();
        let mut shown = opened(&mut job, |doc| doc.selected = Some(pipe));
        let words = shown.panel();
        assert_eq!(after(&words, "Length"), Some("14.00"), "{words:?}");
        assert_eq!(after(&words, "Size"), Some("1 in"), "{words:?}");
        assert_eq!(after(&words, "System").map(str::to_lowercase).as_deref(), Some("cold water"), "{words:?}");
        let pair = shown.snap().clash_pairs.first().cloned().expect("the two clash");
        assert!(words.iter().any(|w| w.starts_with("Clash: ") && w.to_lowercase().contains(&theme::spoken(&pair).to_lowercase())), "{pair}: {words:?}");
        // The same duct moved clear of it says nothing of a clash.
        let mut job = crossing().0;
        let pipe = path_of(&mut job, Kind::Pipe, "");
        let duct = path_of(&mut job, Kind::Duct, "");
        ed::remove(&mut job, &duct).expect("taken away");
        let words = opened(&mut job, |doc| doc.selected = Some(pipe)).panel();
        assert!(!words.iter().any(|w| w.starts_with("Clash")), "{words:?}");
    }

    /// Point 4. A panelboard 15 in by 4 in by 30 in: its label says so, and never the 0.42 SF it covers.
    #[test]
    fn a_placed_things_label_is_its_name_and_its_size() {
        let mut job = sample::house_priced();
        let placed: Vec<_> = opened(&mut job, |_| {}).snap().drawn.iter().filter(|p| matches!(p.kind, Kind::Equipment | Kind::Fixture | Kind::Furnishing)).map(|p| (p.path.clone(), p.name.clone(), p.shape.clone())).collect();
        assert!(placed.len() > 5, "the house has things placed: {}", placed.len());
        for (path, name, shape) in placed.into_iter().step_by(4) {
            let Shape::Box { size, .. } = shape else { continue };
            let words = opened(&mut job, |doc| doc.selected = Some(path)).over_the_model();
            let size = theme::spoken(&units::size_said(size));
            assert!(words.iter().any(|w| w.contains(&size)), "{name}: no {size}: {words:?}");
            assert!(!words.iter().any(|w| w.ends_with(" SF") && !w.starts_with(char::is_numeric) && w.contains(&name)), "{name}: {words:?}");
            let at = words.iter().position(|w| w.eq_ignore_ascii_case(&theme::spoken(&name))).unwrap_or_else(|| panic!("{name} is not named: {words:?}"));
            assert!(!words[at + 1].ends_with("SF"), "{name}: {words:?}");
        }
    }

    /// Point 5. A label 80 by 20 over a thing that fills 200 by 100 dots stands off it, over it by choice; where over it is out of the
    /// clear part it goes to another side; and where the thing fills the window it has nowhere to go.
    #[test]
    fn a_label_stands_clear_of_what_it_names() {
        let thing = [Vec2::new(300.0, 300.0), Vec2::new(500.0, 300.0), Vec2::new(500.0, 400.0), Vec2::new(300.0, 400.0)];
        let (at, half) = (Vec2::new(400.0, 310.0), Vec2::new(40.0, 10.0));
        assert!(lies_over(&thing, at, half));
        let over = clear_of(&thing, at, half, Vec2::ZERO, Vec2::new(1000.0, 800.0)).expect("room for it");
        assert!(over.x == 400.0 && over.y + half.y <= 300.0 && over.y > 270.0, "{over}");
        let low = clear_of(&thing, at, half, Vec2::new(0.0, 295.0), Vec2::new(1000.0, 800.0)).expect("room for it");
        assert!(!lies_over(&thing, low, half) && low.y >= 295.0, "{low}");
        assert_eq!(clear_of(&thing, at, half, Vec2::new(310.0, 310.0), Vec2::new(490.0, 390.0)), None);
        // A clash's mark is 48 high, three lines of 14 and the room round them: 40 up, its foot is 16 clear of the crossing.
        assert!(CLASH_OFF - 48.0 / 2.0 >= 12.0);
        // A long thin run lying aslant is a line, not the box round it: a label in the corner of that box is clear of it.
        let run = [Vec2::new(0.0, 0.0), Vec2::new(400.0, 400.0), Vec2::new(402.0, 398.0), Vec2::new(2.0, -2.0)];
        assert!(!lies_over(&run, Vec2::new(300.0, 100.0), half) && lies_over(&run, Vec2::new(200.0, 200.0), half));
    }

    /// Point 7. "Along wall 6" names wall 6, and no other.
    #[test]
    fn a_wall_named_by_its_number_is_numbered_on_the_plan() {
        assert!(names_wall("Set 6 boxes along wall 6 in Kitchen", "wall 6"));
        assert!(names_wall("In the same space as Wall 2 (4 in into each other).", "wall 2"));
        assert!(!names_wall("along wall 16", "wall 1") && !names_wall("along wall 16", "wall 6"));
        assert!(!names_wall("the kitchen wall stands", "wall"));
        let mut job = Job::new("walls", "made-up", "2026-12-26");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        let t = ed::wall_type(&mut job, "wall 6 in", "6 in", how()).expect("a type");
        let walls = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), how()).expect("walls");
        let name = view::elements(&mut job).into_iter().find(|e| e.path == walls[1]).expect("the east wall").name;
        let (storey, said) = (level.clone(), format!("Set 6 boxes along {name}."));
        let numbered = |words: Vec<String>| words.into_iter().filter(|w| w.to_lowercase().starts_with("wall ")).map(|w| w.to_lowercase()).collect::<Vec<_>>();
        let words = opened(&mut job, |doc| (doc.plan, doc.show.storey, doc.message) = (true, Some(storey), said)).over_the_model();
        assert_eq!(numbered(words), [theme::spoken(&name).to_lowercase()]);
        let words = opened(&mut job, |doc| (doc.plan, doc.show.storey) = (true, Some(level))).over_the_model();
        assert!(numbered(words).is_empty(), "no wall named: none numbered");
    }

    /// Point 8. A room is placed before any size, has other places of its own to stand at, and keeps to its own side of a wall; an
    /// outside wall's size goes outside the house, a partition's beside it.
    #[test]
    fn a_room_keeps_its_name_and_a_walls_size_its_own_side() {
        let mut job = Job::new("two rooms", "made-up", "2026-12-26");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        let t = ed::wall_type(&mut job, "wall 6 in", "6 in", how()).expect("a type");
        let outside = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), how()).expect("walls");
        let partition = ed::walls(&mut job, &level, &t, &[[12.0, 0.0], [12.0, 16.0]], false, ed::Top::Height("9 ft"), how()).expect("a partition").remove(0);
        ed::room(&mut job, &level, "Living", [6.0, 8.0], how()).expect("a room");
        ed::room(&mut job, &level, "Kitchen", [18.0, 8.0], how()).expect("a room");
        let storey = level.clone();
        let mut shown = opened(&mut job, |doc| (doc.plan, doc.show.storey) = (true, Some(storey)));
        let words = shown.over_the_model();
        assert!(words.iter().any(|w| w == "Living") && words.iter().any(|w| w == "Kitchen"), "{words:?}");
        let mut labels = shown.0.query::<(&Label, Option<&Detail>, Has<SizeOf>)>();
        let (mut rooms, mut sizes) = (0, 0);
        for (label, detail, size) in labels.iter(&shown.0) {
            if size {
                sizes += 1;
                assert_eq!(label.rank, 3, "a wall's size gives way to every name");
            } else {
                rooms += 1;
                assert_eq!(label.rank, 1);
                assert!(detail.is_some_and(|d| d.alts.len() > 10), "a room has other places to stand at");
            }
        }
        assert_eq!((rooms, sizes), (2, 5));
        let snap = shown.snap();
        let walls = walls_on(snap, &level);
        assert!(room_places(snap, &level, [6.0, 8.0]).iter().all(|p| p[0] > 0.0 && p[0] < 12.0 && p[1] > 0.0 && p[1] < 16.0));
        let way = |path: &str| outside_way(snap, snap.drawn.iter().find(|p| p.path == path).expect("drawn"), &walls);
        let out: Vec<_> = outside.iter().map(|p| way(p).expect("an outside wall")).collect();
        for (got, wanted) in out.iter().zip([[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]]) {
            assert!((got[0] - wanted[0]).abs() < 1e-9 && (got[1] - wanted[1]).abs() < 1e-9, "{got:?} {wanted:?}");
        }
        assert_eq!(way(&partition), None);
    }

    /// Point 10. A key's label says it is a key, and crosses no control: under its own, else over it, else past its neighbours.
    #[test]
    fn a_keys_label_says_key_and_covers_no_control() {
        assert_eq!((key_said("X").as_str(), key_said("]").as_str(), key_said("Del").as_str(), key_said("F2").as_str()), ("Key X", "Key ]", "Key Del", "Key F2"));
        assert_eq!((key_said("Wall \u{b7} W").as_str(), key_said("Field").as_str()), ("Wall \u{b7} W", "Field"));
        // Three rows of a panel, 6 dots apart, three to a row, as the Work buttons stand.
        let controls: Vec<Rect> = (0..9).map(|i| Rect::from_corners(Vec2::new(100.0 + (i % 3) as f32 * 86.0, 100.0 + (i / 3) as f32 * 36.0), Vec2::new(180.0 + (i % 3) as f32 * 86.0, 130.0 + (i / 3) as f32 * 36.0))).collect();
        let (tip, window) = (Vec2::new(51.0, 25.0), Vec2::new(1600.0, 900.0));
        for own in &controls {
            let at = tip_place(*own, tip, &controls, window).expect("room for it");
            let tip = Rect::from_corners(at, at + tip);
            assert!(controls.iter().all(|c| tip.intersect(*c).is_empty()), "{own:?}: {tip:?}");
        }
        // The window all controls: no label, sooner than one over a control.
        assert_eq!(tip_place(controls[4], tip, &[Rect::from_corners(Vec2::ZERO, window)], window), None);
    }

    /// Point 12. A line just put on the wall, with no price, is the first the list names; and the field says it is dollars a SF.
    #[test]
    fn the_unit_cost_list_leads_with_the_line_just_added_and_says_per_what() {
        let mut job = Job::new("brick", "made-up", "2026-12-26");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how()).expect("a level");
        let t = ed::wall_type(&mut job, "wall 6 in", "6 in", how()).expect("a type");
        let wall = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0]], false, ed::Top::Height("9 ft"), how()).expect("a wall").remove(0);
        for name in ["Studs", "Brick"] {
            job.add_line(&wall, name, "net_area", Some(buildos_world::components::Class::Material), false).expect("a line");
        }
        let path = wall.clone();
        let mut shown = opened(&mut job, move |doc| {
            doc.selected = Some(wall);
            doc.entry_line = Some("Brick".into());
            doc.entry = Some((Entry::UnitCost, String::new()));
        });
        let to_price: Vec<String> = lines_to_price(shown.snap(), &path).iter().map(|l| l.description.clone()).collect();
        assert_eq!(to_price, ["Brick", "Studs"]);
        let words = shown.panel();
        assert!(words.iter().any(|w| w.starts_with("$ per SF")), "{words:?}");
        assert!(!words.iter().any(|w| w.contains("what the line is priced in")), "{words:?}");
    }

    #[test]
    fn a_thing_seen_close_keeps_its_name_in_the_window() {
        // A receptacle 302 by 480 dots in the middle of a window 1600 by 960, as `navw` ends its dive. The place over it is 200 dots out of the top.
        let (lo, hi, half) = (Vec2::new(140.0, 150.0), Vec2::new(1460.0, 780.0), Vec2::new(120.0, 12.0));
        let near = [Vec2::new(649.0, 240.0), Vec2::new(951.0, 240.0), Vec2::new(951.0, 720.0), Vec2::new(649.0, 720.0)];
        let p = stand_clear(&near, Vec2::new(800.0, -200.0), half, lo, hi).expect("its name stands in the window");
        assert!(p.cmpge(lo).all() && p.cmple(hi).all() && !lies_over(&near, p, half), "{p:?}");
        // It fills the window: its name is on it, in the window.
        let full = [Vec2::new(-200.0, -200.0), Vec2::new(1800.0, -200.0), Vec2::new(1800.0, 1200.0), Vec2::new(-200.0, 1200.0)];
        let p = stand_clear(&full, Vec2::new(800.0, -300.0), half, lo, hi).expect("its name stands in the window");
        assert!(p.cmpge(lo).all() && p.cmple(hi).all(), "{p:?}");
        // Out of sight, it has no name at the window's edge.
        assert!(stand_clear(&near.map(|c| c + Vec2::new(0.0, 2000.0)), Vec2::new(800.0, 1800.0), half, lo, hi).is_none());
    }
}

#[cfg(test)]
#[path = "panels_498s.rs"]
mod panels_498s;

#[cfg(test)]
#[path = "panels_490s.rs"]
mod s490_tests;
