//! The sheet: a second window on the same job, laid out as an estimator's sheet. A tab for
//! the roof, one for the building's walls and floors, and one for each discipline's
//! systems. Each is tables of what the world holds, every figure with its flag, and under
//! them the cost lines of whatever is selected, worked out step by step.
//!
//! Click a row and it is selected in the 3D view; pick something in the 3D view and its
//! row lights here. Nothing on the sheet is worked out by the sheet.

use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

use crate::model::{Doc, Entry, Snapshot, Tab, Tone};
use crate::panels::{amount, pretty, shown, tone_ink, total, Cameras, Scrolls};
use crate::theme::{self, rounded, status_chip, swatch, text, Fonts, Weight};
use plumbline_world::value::Status;
use plumbline_world::{units, view, Discipline, Kind};

/// How much of the sheet window its heading and its tabs take at the top, and its line
/// of status at the foot: what scrolls shows between them.
pub const HEAD_H: f32 = 102.0;
pub const FOOT_H: f32 = 42.0;

/// How many lines the estimate's tabs stand on in a window this wide (dots) at a lettering's scale: each tab is its padding, its name and its count
/// (`tabs` is each one's letters and the digits of its count), and the row wraps where the next would not fit (call 224, point 1). The
/// lettering scales everything with it, so the room is the window's width over the scale.
pub fn tab_lines(tabs: &[(usize, usize)], window: f32, scale: f32) -> usize {
    // A tab is its padding (8 each side), the gap to its count (5), the gap to the next (1), and its words at 12 and its count at 11 in the type the program
    // uses (about 7.0 and 6.2 dots a letter and a digit).
    let room = (window / scale.max(0.1) - 24.0).max(1.0);
    let (mut lines, mut used) = (0usize, 0.0_f32);
    for (letters, digits) in tabs {
        let w = 22.0 + *letters as f32 * 7.0 + *digits as f32 * 6.2;
        if lines == 0 || used + w > room {
            lines += 1;
            used = 0.0;
        }
        used += w;
    }
    lines
}

/// The estimate's row of tabs, with each tab's letters and the digits of its count: the map says how many lines the row should stand on.
#[derive(Component)]
pub struct TabRow(pub Vec<(usize, usize)>);

#[derive(Component)]
pub struct SheetWindow;
#[derive(Component)]
pub struct SheetUi;
#[derive(Component)]
pub struct SheetScroll;

fn stat_card(p: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str, value: String, unit: &str, status: Status, under: String) {
    p.spawn(theme::card(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0.0), padding: UiRect::axes(px(16.0), px(13.0)), row_gap: px(4.0), ..default() })).with_children(|c| {
        c.spawn(text(fonts, label.to_uppercase(), 11.0, Weight::Semibold, theme::ink_faint()));
        c.spawn(Node { align_items: AlignItems::Baseline, column_gap: px(5.0), ..default() }).with_children(|v| {
            v.spawn(text(fonts, value, 23.0, Weight::Semibold, theme::status_ink(status)));
            if !unit.is_empty() {
                v.spawn(text(fonts, unit, 12.0, Weight::Medium, theme::ink_soft()));
            }
        });
        c.spawn(text(fonts, under, 11.5, Weight::Regular, if status == Status::Unknown { theme::red() } else { theme::ink_faint() }));
    });
}

/// The first cell of a row that names a thing at length: what it is, on as many lines as
/// it needs, and a small word about it underneath. It takes the room that is left.
fn named(p: &mut ChildSpawnerCommands, fonts: &Fonts, what: String, ink: Color, about: String, about_ink: Color) {
    p.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(5.0)), row_gap: px(1.0), overflow: Overflow::clip(), ..default() }).with_children(|c| {
        c.spawn(text(fonts, what, 12.5, Weight::Regular, ink));
        if !about.is_empty() {
            c.spawn((text(fonts, about, 11.0, Weight::Regular, about_ink), TextLayout::no_wrap()));
        }
    });
}

/// One cell of a table row. A width of 0 takes the room that is left.
fn cell(p: &mut ChildSpawnerCommands, width: f32, right: bool, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    let mut node = Node { align_items: AlignItems::Center, column_gap: px(7.0), overflow: Overflow::clip(), justify_content: if right { JustifyContent::FlexEnd } else { JustifyContent::FlexStart }, ..default() };
    if width > 0.0 {
        node.width = px(width);
        node.flex_shrink = 0.0;
    } else {
        node.flex_grow = 1.0;
        node.flex_basis = px(0.0);
        node.min_width = px(0.0);
    }
    p.spawn(node).with_children(build);
}

/// A figure on the sheet that is changed where it stands: it is drawn as a field, a
/// click on it opens it, and while it is being typed it shows what is typed.
fn editable(c: &mut ChildSpawnerCommands, fonts: &Fonts, name: String, said: String, ink: Color, typed: Option<&str>, open: impl Fn(&mut Doc) + Send + Sync + 'static) {
    let label = name.clone();
    let mut e = c.spawn((
        // A field on the sheet looks like a field in the model window: round-cornered,
        // a little whiter than what it sits on, edged in the accent while it is typed in.
        Node { padding: UiRect::axes(px(7.0), px(2.0)), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(theme::SMALL_RADIUS)), align_items: AlignItems::Center, min_height: px(22.0), flex_shrink: 0.0, ..default() },
        BorderColor::all(if typed.is_some() { theme::accent() } else { theme::control_edge() }),
        BackgroundColor(if typed.is_some() { theme::panel() } else { Color::WHITE }),
        theme::Named { name, scrolls: true },
    ));
    // What could be typed, shown faintly in a field opened empty, as every field of the
    // model window shows it (a production rate's opened with nothing to say what form
    // it wants: J24A-4, J24B-54).
    let like = match () {
        _ if label.starts_with("Production rate") => "like 40 SF/hr",
        _ if label.starts_with("Unit cost") => "like 2.10",
        _ if label.starts_with("Stretch-out") => "like 24 in",
        _ if label.starts_with("Division") => "1 to 16",
        _ if label.ends_with("percent") => "like 10",
        _ => "",
    };
    e.with_children(|f| match typed {
        Some(typed) => {
            f.spawn((theme::typed(fonts, typed, 12.5, Weight::Medium, theme::ink()), TextLayout::no_wrap(), Pickable::IGNORE));
            f.spawn((Node { width: px(1.5), height: px(14.0), margin: UiRect::left(px(1.0)), flex_shrink: 0.0, ..default() }, BackgroundColor(theme::accent()), Pickable::IGNORE));
            if typed.is_empty() && !like.is_empty() {
                f.spawn((Node { margin: UiRect::left(px(3.0)), ..default() }, Pickable::IGNORE)).with_child((text(fonts, like, 12.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap(), Pickable::IGNORE));
            }
        }
        None => {
            f.spawn((text(fonts, said, 12.5, Weight::Regular, ink), TextLayout::no_wrap(), Pickable::IGNORE));
        }
    });
    e.observe(move |mut press: On<PointerClick>, mut doc: ResMut<Doc>| {
        if press.button == PointerButton::Primary {
            // The click is this figure's: the row under it does not also take it.
            press.propagate(false);
            open(&mut doc);
        }
    });
}

fn words(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) {
    p.spawn((text(fonts, s, size, weight, colour), TextLayout::no_wrap()));
}

fn dot(p: &mut ChildSpawnerCommands, status: Status) {
    mark(p, match status {
        Status::Known => Color::NONE,
        other => theme::status_ink(other),
    });
}

fn mark(p: &mut ChildSpawnerCommands, colour: Color) {
    p.spawn((rounded(Node { width: px(7.0), height: px(7.0), flex_shrink: 0.0, ..default() }, 4.0), BackgroundColor(colour)));
}

fn header_row(p: &mut ChildSpawnerCommands, fonts: &Fonts, columns: &[(&str, f32, bool)]) {
    p.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(8.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_children(|r| {
        for (label, width, right) in columns {
            cell(r, *width, *right, |c| words(c, fonts, label.to_uppercase(), 11.0, Weight::Semibold, theme::ink_faint()));
        }
    });
}

fn row(p: &mut ChildSpawnerCommands, selected: bool, select: Option<String>, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    let mut e = p.spawn((
        Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(31.0), border: UiRect::bottom(px(1.0)), ..default() },
        BackgroundColor(if selected { theme::accent_wash() } else { Color::NONE }),
        BorderColor::all(theme::rule()),
    ));
    e.with_children(build);
    if let Some(path) = select {
        // A script calls the row by what the thing is called.
        e.insert(theme::Named { name: theme::spoken(&path), scrolls: true });
        e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
            if press.button == PointerButton::Primary && !doc.field_in_the_way() {
                doc.select(&path);
            }
        });
    }
}

fn table(p: &mut ChildSpawnerCommands, fonts: &Fonts, title: &str, count: String, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    // A table is a sheet of its own, lifted a little off the page: the estimate is dense
    // text and is not glass, but it belongs to the same program (VISUAL.md F4).
    p.spawn((
        Node { flex_direction: FlexDirection::Column, overflow: Overflow::clip(), flex_shrink: 0.0, border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(theme::BUTTON_RADIUS + 4.0)), ..default() },
        BackgroundColor(Color::WHITE),
        BorderColor::all(theme::control_edge()),
        theme::card_shadow(),
    ))
    .with_children(|c| {
        // The table's title and its count are on the map, so that a script (and what is said of
        // the clashes in particular) can read the count the window gives: "Count of In the same
        // space: 3  ·  3 to verify in the field".
        c.spawn((Node { align_items: AlignItems::Baseline, column_gap: px(8.0), padding: UiRect { left: px(16.0), right: px(16.0), top: px(13.0), bottom: px(11.0) }, ..default() }, theme::Named { name: format!("Count of {title}: {count}"), scrolls: true })).with_children(|h| {
            h.spawn(text(fonts, title, 14.0, Weight::Semibold, theme::ink()));
            h.spawn(text(fonts, count, 12.0, Weight::Regular, theme::ink_faint()));
        });
        build(c);
    });
}

fn nothing(p: &mut ChildSpawnerCommands, fonts: &Fonts, what: &str) {
    p.spawn((theme::card(Node { padding: UiRect::axes(px(16.0), px(14.0)), flex_shrink: 0.0, ..default() }), theme::named(what))).with_child(text(fonts, what, 12.5, Weight::Regular, theme::ink_soft()));
}

/// Draw the sheet again whenever the snapshot has changed.
#[allow(clippy::too_many_arguments)]
pub fn rebuild(mut commands: Commands, doc: Res<Doc>, snap: Res<Snapshot>, fonts: Res<Fonts>, cameras: Res<Cameras>, scrolls: Res<Scrolls>, old: Query<Entity, With<SheetUi>>, mut drawn: Local<u64>) {
    if *drawn == snap.revision {
        return;
    }
    *drawn = snap.revision;
    for e in &old {
        commands.entity(e).despawn();
    }
    let fonts = &*fonts;
    // As a plan the window is its plans and the controls over them.
    if doc.second.mode != crate::second::Mode::Estimate {
        crate::second::spawn_ui(&mut commands, &doc, &snap, fonts, &cameras);
        return;
    }
    // `min_width` 0: the sheet is as wide as its window and no wider, however long a line
    // of text in it is. Without it the window's own layout lets the sheet grow to fit its
    // longest line, and the right-hand columns fall off the edge.
    commands.spawn((Node { width: percent(100.0), max_width: percent(100.0), min_width: px(0.0), height: percent(100.0), flex_direction: FlexDirection::Column, overflow: Overflow::clip(), ..default() }, BackgroundColor(theme::canvas()), UiTargetCamera(cameras.sheet), SheetUi)).with_children(|root| {
        crate::second::title_card(root, fonts, &doc, &snap);
        // The tabs.
        // The tabs lie on the page itself, under the card: no strip behind them.
        // The row wraps onto a second line where a tab would not fit: a tab out of sight is a tab nobody finds (call 224, point 1).
        root.spawn((TabRow(Vec::new()), Node { flex_shrink: 0.0, flex_wrap: FlexWrap::Wrap, padding: UiRect::axes(px(12.0), px(8.0)), column_gap: px(1.0), row_gap: px(2.0), ..default() }, BackgroundColor(Color::NONE))).with_children(|tabs| {
            // The estimate first: it is what the job is for. Then what is to verify and
            // what clashes; then the takeoff, by what was taken off.
            // (An allowance carried in the price is on the estimate too: a job priced only by
            // allowances had no Estimate tab, and so nowhere to read its price. Call 114.)
            let mut all = vec![(Tab::Estimate, "Estimate".to_string(), snap.estimate.as_ref().map(|e| e.lines.len() + e.allowance_on.len()).unwrap_or(0))];
            // The budget: the job priced from its allowances and from its lines, compared.
            all.push((Tab::Money, "Budget".to_string(), snap.pricing.as_ref().map(|p| p.elements.len()).unwrap_or(0)));
            all.push((Tab::Verify, "Verify in field".to_string(), snap.verify.questions.len()));
            // The count is of what is in the same space, the same count the model window's
            // Clashes switch gives (J19-20: one said 87 and the other 21, with nothing to
            // say that 66 of the 87 were holes to cut, which the tab lists apart).
            all.push((Tab::Clashes, "Clashes".to_string(), snap.clashes.as_ref().and_then(|c| c.as_ref().ok()).map(|c| c.in_the_same_space().len()).unwrap_or(0)));
            // Layouts: this job beside others of it. Always offered, with how many are set.
            all.push((Tab::Layouts, "Layouts".to_string(), doc.beside.len()));
            // What is set down is listed under Building too (call 197, point 10): a job with only things set down has the tab.
            all.push((Tab::Building, "Building".to_string(), snap.fabric.len() + snap.storeys.iter().map(|s| s.set_down.count()).sum::<usize>()));
            all.push((Tab::Roof, "Roof".to_string(), snap.planes.len()));
            for d in [Discipline::Mechanical, Discipline::Electrical, Discipline::Plumbing] {
                all.push((Tab::Of(d), theme::discipline_name(d).to_string(), snap.counts.iter().find(|c| c.0 == d).map(|c| c.1).unwrap_or(0)));
            }
            // What the row will hold, for the map to say how many lines it should stand on.
            let mut held: Vec<(usize, usize)> = Vec::new();
            for (tab, name, count) in &all {
                let unpriced = *tab == Tab::Estimate && snap.pricing.as_ref().is_some_and(|p| p.not_priced.iter().any(|(k, n)| k.is_placed() && *n > 0));
                if *count == 0 && doc.tab != *tab && *tab != Tab::Layouts && !unpriced {
                    continue;
                }
                held.push((name.chars().count(), count.to_string().len()));
            }
            let row = tabs.target_entity();
            tabs.commands_mut().entity(row).insert(TabRow(held));
            for (tab, name, count) in all {
                let on = doc.tab == tab;
                // A job with nothing under a tab does not offer it.
                // (The Estimate says what is set down and not priced, so it is offered while something is.)
                let unpriced = tab == Tab::Estimate && snap.pricing.as_ref().is_some_and(|p| p.not_priced.iter().any(|(k, n)| k.is_placed() && *n > 0));
                if count == 0 && !on && tab != Tab::Layouts && !unpriced {
                    continue;
                }
                tabs.spawn((rounded(Node { padding: UiRect::axes(px(8.0), px(6.0)), column_gap: px(5.0), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }, 8.0), BackgroundColor(if on { theme::accent_wash() } else { Color::NONE }), theme::named(name.clone())))
                    .with_children(|t| {
                        t.spawn((text(fonts, name, 12.0, Weight::Medium, if on { theme::accent() } else { theme::ink_soft() }), TextLayout::no_wrap()));
                        t.spawn((text(fonts, count.to_string(), 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                    })
                    .observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                        if press.button == PointerButton::Primary && doc.tab != tab {
                            doc.tab = tab;
                            doc.touch();
                        }
                    });
            }
        });
        root.spawn((Node { flex_grow: 1.0, flex_basis: px(0.0), min_height: px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::all(px(18.0)), row_gap: px(14.0), overflow: Overflow::scroll_y(), ..default() }, ScrollPosition(Vec2::new(0.0, scrolls.sheet)), SheetScroll)).with_children(|body| {
            body.spawn(crate::panels::thumb(1));
            match doc.tab {
                Tab::Roof => {
                    if snap.totals.is_none() {
                        nothing(body, fonts, "This job has no roof.");
                    }
                    roof_summary(body, fonts, &snap);
                    planes(body, fonts, &doc, &snap);
                    lines(body, fonts, &doc, &snap);
                }
                Tab::Building => building(body, fonts, &doc, &snap),
                Tab::Of(discipline) => systems(body, fonts, &doc, &snap, discipline),
                Tab::Money => money(body, fonts, &doc, &snap),
                Tab::Estimate => estimate(body, fonts, &doc, &snap),
                Tab::Clashes => clashes(body, fonts, &doc, &snap),
                Tab::Verify => verify(body, fonts, &doc, &snap),
                Tab::Layouts => layouts(body, fonts, &doc, &snap),
            }
            notes(body, fonts, &snap);
            cost_lines(body, fonts, &snap);
        });
        foot(root, fonts, &doc);
    });
}

/// The last thing that happened, along the foot of the window. It cannot push the sheet wider than its window.
pub fn foot(root: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    // The last thing that happened. It cannot push the sheet wider than its window.
    // Written as the model window writes it, with its first letter a capital.
    let first = crate::panels::bar_message(doc, crate::panels::BAR_HOLDS);
    let (tone_dot, ink) = if first.is_empty() { (theme::ink_faint(), theme::ink_soft()) } else { tone_ink(doc.tone) };
    root.spawn((rounded(Node { height: px(28.0), flex_shrink: 0.0, margin: UiRect { left: px(theme::GAP), right: px(theme::GAP), top: px(4.0), bottom: px(theme::GAP) }, padding: UiRect::horizontal(px(14.0)), align_items: AlignItems::Center, column_gap: px(9.0), border: UiRect::all(px(1.0)), overflow: Overflow::clip(), ..default() }, theme::BUTTON_RADIUS + 6.0), BackgroundColor(theme::panel()), BorderColor::all(theme::hairline()), theme::card_shadow())).with_children(|bar| {
        bar.spawn((rounded(Node { width: px(7.0), height: px(7.0), flex_shrink: 0.0, ..default() }, 4.0), BackgroundColor(tone_dot)));
        bar.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), overflow: Overflow::clip(), ..default() }).with_children(|m| words(m, fonts, first, 12.0, Weight::Regular, ink));
    });
}

fn roof_summary(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    let Some(totals) = &snap.totals else { return };
    let squares = view::in_squares(&totals.surface);
    let card = |r: &mut ChildSpawnerCommands, label: &str, sum: &view::Sum, under: &str| match (sum.value, sum.members) {
        (_, 0) => stat_card(r, fonts, label, "none".into(), "", Status::Unknown, "the roof has no planes".into()),
        (Some(x), _) => stat_card(r, fonts, label, view::figure_shown(x, 2), sum.unit, sum.status, under.into()),
        (None, n) if sum.missing.is_empty() => stat_card(r, fonts, label, "no figure".into(), "", Status::Unknown, format!("too small to say in {} ({n} planes)", sum.unit)),
        (None, n) => stat_card(r, fonts, label, "no total".into(), "", Status::Unknown, format!("{} of {n} have no figure", sum.missing.len())),
    };
    p.spawn(Node { column_gap: px(14.0), flex_shrink: 0.0, ..default() }).with_children(|r| {
        card(r, "Surface", &totals.surface, "on the slope");
        card(r, "Squares", &squares, "100 SF each");
        match totals.predominant_pitch {
            Some((pitch, status)) => stat_card(r, fonts, "Predominant pitch", theme::pitch_text(pitch), "", status, "most of the surface".into()),
            None => stat_card(r, fonts, "Predominant pitch", "not said".into(), "", Status::Unknown, totals.pitch_note.clone()),
        }
        stat_card(r, fonts, "Roof planes", totals.facets.to_string(), "", Status::Known, String::new());
    });
    if totals.lines.is_empty() {
        return;
    }
    p.spawn(theme::card(Node { flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, padding: UiRect::axes(px(16.0), px(12.0)), column_gap: px(26.0), row_gap: px(10.0), ..default() })).with_children(|c| {
        for (kind, sum) in &totals.lines {
            c.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(3.0), ..default() }).with_children(|k| {
                k.spawn(Node { align_items: AlignItems::Center, column_gap: px(7.0), ..default() }).with_children(|t| {
                    swatch(t, theme::line_colour(*kind));
                    t.spawn(text(fonts, format!("{}  ·  {}", theme::kind_name(*kind), sum.members), 11.5, Weight::Medium, theme::ink_soft()));
                });
                k.spawn(text(fonts, total(sum), 14.5, Weight::Semibold, theme::status_ink(sum.status)));
            });
        }
    });
}

/// What in this job is not yet Known, and what each rests on.
fn notes(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    if snap.notes.is_empty() {
        return;
    }
    table(p, fonts, "Open items", format!("{}", snap.notes.len()), |t| {
        for (status, what, why) in &snap.notes {
            t.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(px(16.0), px(7.0)), row_gap: px(2.0), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()))).with_children(|r| {
                r.spawn(Node { align_items: AlignItems::Center, column_gap: px(9.0), ..default() }).with_children(|top| {
                    dot(top, *status);
                    top.spawn(text(fonts, what.clone(), 12.5, Weight::Medium, theme::ink()));
                });
                r.spawn(Node { padding: UiRect::left(px(16.0)), ..default() }).with_child(text(fonts, why.clone(), 11.5, Weight::Regular, theme::ink_faint()));
            });
        }
    });
}

fn planes(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    if snap.planes.is_empty() {
        return;
    }
    table(p, fonts, "Planes", format!("{}", snap.planes.len()), |t| {
        header_row(t, fonts, &[("", 7.0, false), ("Plane", 0.0, false), ("Pitch", 80.0, true), ("Surface", 120.0, true), ("Roofing", 250.0, false)]);
        for plane in &snap.planes {
            let selected = doc.selected.as_deref() == Some(plane.path.as_str());
            row(t, selected, Some(plane.path.clone()), |r| {
                cell(r, 7.0, false, |c| dot(c, plane.worst()));
                cell(r, 0.0, false, |c| {
                    words(c, fonts, plane.name.clone(), 12.5, Weight::Medium, theme::ink());
                });
                cell(r, 80.0, true, |c| match plane.pitch {
                    Some(x) => words(c, fonts, theme::pitch_text(x), 12.5, Weight::Regular, theme::status_ink(plane.pitch_status)),
                    None => words(c, fonts, "unknown", 12.5, Weight::Regular, theme::red()),
                });
                cell(r, 120.0, true, |c| words(c, fonts, amount(plane.area, 2, "SF"), 12.5, Weight::Medium, theme::status_ink(plane.area_status)));
                cell(r, 250.0, false, |c| match &plane.condition {
                    Some(name) => {
                        let colour = if name.to_lowercase().contains("copper") { theme::roof_copper() } else { theme::roof_other() };
                        c.spawn((rounded(Node { width: px(10.0), height: px(10.0), flex_shrink: 0.0, ..default() }, 3.0), BackgroundColor(colour)));
                        words(c, fonts, name.clone(), 12.5, Weight::Regular, theme::ink());
                    }
                    // No condition on the plane: what is priced on it still names its
                    // roofing (the same reading the model is dressed from).
                    None => match snap.dress.roofs.get(&plane.path) {
                        Some(said) => {
                            let name = said.what.said();
                            words(c, fonts, theme::capital(name), 12.5, Weight::Regular, theme::ink());
                        }
                        None => words(c, fonts, "none priced yet", 12.5, Weight::Regular, theme::ink_faint()),
                    },
                });
            });
        }
        if let Some(totals) = &snap.totals {
            t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                cell(r, 7.0, false, |c| dot(c, totals.surface.status));
                cell(r, 0.0, false, |c| words(c, fonts, "Total", 12.5, Weight::Semibold, theme::ink()));
                cell(r, 80.0, true, |_| {});
                cell(r, 120.0, true, |c| words(c, fonts, if totals.surface.value.is_some() { amount(totals.surface.value, 2, "SF") } else { "no total".into() }, 12.5, Weight::Semibold, theme::status_ink(totals.surface.status)));
                cell(r, 250.0, false, |c| {
                    if !totals.surface.missing.is_empty() {
                        words(c, fonts, format!("{} of {} have no area", totals.surface.missing.len(), totals.surface.members), 12.0, Weight::Regular, theme::red());
                    }
                });
            });
        }
    });
}

fn lines(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    if snap.lines.is_empty() {
        return;
    }
    // Named by what is in it: "Eaves, hips and ridges". It read "Lines", which on the
    // estimate is a cost line (J22A-16, call 91).
    let mut kinds: Vec<String> = Vec::new();
    for line in &snap.lines {
        let name = format!("{}s", theme::kind_name(line.kind).to_lowercase());
        if !kinds.contains(&name) {
            kinds.push(name);
        }
    }
    let title = match kinds.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        Some((only, _)) => only.clone(),
        None => String::new(),
    };
    let title = theme::capital(&title);
    table(p, fonts, &title, format!("{}", snap.lines.len()), |t| {
        header_row(t, fonts, &[("", 7.0, false), ("Name", 0.0, false), ("Kind", 130.0, false), ("On the tape", 120.0, true), ("Length", 110.0, true)]);
        for line in &snap.lines {
            let selected = doc.selected.as_deref() == Some(line.path.as_str());
            // A plane's own lines are marked while the plane is selected.
            let touched = doc.selected.as_ref().is_some_and(|s| line.planes.contains(s));
            row(t, selected, Some(line.path.clone()), |r| {
                cell(r, 7.0, false, |c| dot(c, line.status));
                cell(r, 0.0, false, |c| {
                    words(c, fonts, line.name.clone(), 12.5, if touched { Weight::Semibold } else { Weight::Medium }, if touched { theme::accent() } else { theme::ink() });
                });
                cell(r, 130.0, false, |c| {
                    swatch(c, theme::line_colour(line.kind));
                    words(c, fonts, theme::kind_name(line.kind), 12.5, Weight::Regular, theme::ink_soft());
                });
                cell(r, 120.0, true, |c| words(c, fonts, line.length.map(|x| units::feet_as_ft_in(x, 16)).unwrap_or_default(), 12.0, Weight::Regular, theme::ink_soft()));
                cell(r, 110.0, true, |c| words(c, fonts, amount(line.length, 2, "LF"), 12.5, Weight::Medium, theme::status_ink(line.status)));
            });
        }
    });
}

/// The walls and floors, storey by storey.
fn building(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    if snap.storeys.is_empty() {
        nothing(p, fonts, "This job has no levels: no walls or floors are entered.");
    }
    for storey in &snap.storeys {
        let figure = |el: &view::ElementRows, name: &str| el.rows.iter().find(|r| r.label == name).map(|r| (r.number, r.status)).unwrap_or((None, Status::Unknown));
        let here: Vec<&view::ElementRows> = snap.fabric.iter().filter(|(s, _)| *s == storey.path).map(|(_, el)| el).collect();
        let at = storey.elevation.map(|e| format!("floor at {}", units::feet_as_ft_in(e, 16))).unwrap_or("height unknown".into());
        let some = view::so_many;
        table(p, fonts, &pretty(&storey.name), format!("{at}  ·  {}, {}", some(storey.doors, "door"), some(storey.windows, "window")), |t| {
            // A level with nothing on it yet (the level a roof sits on, a level just
            // added) says so in one line: a table of "none" in the colour of something
            // not known read as a fault.
            if here.is_empty() && storey.footings.members == 0 {
                t.spawn(Node { padding: UiRect::axes(px(16.0), px(10.0)), ..default() }).with_child(text(fonts, "No walls, floors or rooms are drawn on this level.", 12.5, Weight::Regular, theme::ink_soft()));
                set_down(t, fonts, snap, &storey.path, &pretty(&storey.name));
                return;
            }
            header_row(t, fonts, &[("", 7.0, false), ("Wall or floor, and its type", 0.0, false), ("Length", 100.0, true), ("Face, one side", 110.0, true), ("Openings", 100.0, true), ("Net, one side", 110.0, true)]);
            let rooms: Vec<&view::ElementRows> = here.iter().copied().filter(|el| el.kind == Kind::Room).collect();
            for el in here.iter().copied().filter(|el| el.kind != Kind::Room) {
                let selected = doc.selected.as_deref() == Some(el.path.as_str());
                let worst = el.rows.iter().filter(|r| r.derived).map(|r| r.status).max().unwrap_or(Status::Unknown);
                row(t, selected, Some(el.path.clone()), |r| {
                    cell(r, 7.0, false, |c| dot(c, worst));
                    cell(r, 0.0, false, |c| {
                        words(c, fonts, el.name.clone(), 12.5, Weight::Medium, theme::ink());
                        // What kind of wall or floor it is: its type, by name (J18-8: ten
                        // walls in a list could not be told a 6 in wall from a 4 in one).
                        if let Some(kind) = el.rows.iter().find(|r| r.label == "type").map(|r| r.text.split(" (").next().unwrap_or("").to_string()).filter(|k| !k.is_empty()) {
                            words(c, fonts, kind, 11.0, Weight::Regular, theme::ink_faint());
                        }
                    });
                    if el.kind == Kind::Wall {
                        for (name, unit, width) in [("plan_length", "LF", 100.0), ("face_area", "SF", 110.0), ("opening_area", "SF", 100.0), ("net_area", "SF", 110.0)] {
                            let (value, status) = figure(el, name);
                            cell(r, width, true, |c| words(c, fonts, amount(value, 2, unit), 12.5, if name == "net_area" { Weight::Medium } else { Weight::Regular }, theme::status_ink(status)));
                        }
                    } else {
                        let (value, status) = figure(el, "plan_area");
                        cell(r, 100.0, true, |_| {});
                        cell(r, 110.0, true, |_| {});
                        cell(r, 100.0, true, |_| {});
                        cell(r, 110.0, true, |c| words(c, fonts, amount(value, 2, "SF"), 12.5, Weight::Medium, theme::status_ink(status)));
                    }
                });
            }
            // The walls' total, where the level has a wall: a level with a floor and no
            // wall has nothing to total, and three "none" in the colour of something
            // not known read as a fault.
            let walled = here.iter().any(|el| el.kind == Kind::Wall);
            t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), display: if walled { Display::Flex } else { Display::None }, ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                cell(r, 7.0, false, |c| dot(c, storey.wall_net.status.max(storey.walls.status)));
                cell(r, 0.0, false, |c| words(c, fonts, "Walls, total", 12.5, Weight::Semibold, theme::ink()));
                cell(r, 100.0, true, |c| words(c, fonts, total(&storey.walls), 12.5, Weight::Semibold, theme::status_ink(storey.walls.status)));
                cell(r, 110.0, true, |c| words(c, fonts, total(&storey.wall_face), 12.5, Weight::Semibold, theme::status_ink(storey.wall_face.status)));
                cell(r, 100.0, true, |_| {});
                cell(r, 110.0, true, |c| words(c, fonts, total(&storey.wall_net), 12.5, Weight::Semibold, theme::status_ink(storey.wall_net.status)));
            });
            // The level's strip footings, where it has any: their length and, in the
            // last column, the concrete in them. They are never in the walls above.
            if storey.footings.members > 0 {
                t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                    cell(r, 7.0, false, |c| dot(c, storey.footing_volume.status.max(storey.footings.status)));
                    cell(r, 0.0, false, |c| words(c, fonts, format!("Footings, {}: their length, and their concrete", storey.footings.members), 12.5, Weight::Semibold, theme::ink()));
                    cell(r, 100.0, true, |c| words(c, fonts, total(&storey.footings), 12.5, Weight::Semibold, theme::status_ink(storey.footings.status)));
                    cell(r, 110.0, true, |_| {});
                    cell(r, 100.0, true, |_| {});
                    cell(r, 110.0, true, |c| words(c, fonts, total(&storey.footing_volume), 12.5, Weight::Semibold, theme::status_ink(storey.footing_volume.status)));
                });
            }
            // The same walls by their type, where the level has more than one: the
            // model's own sums, not the window's.
            if storey.walls_by_type.len() > 1 {
                for of in &storey.walls_by_type {
                    t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(28.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                        cell(r, 7.0, false, |c| dot(c, of.net.status.max(of.length.status)));
                        cell(r, 0.0, false, |c| words(c, fonts, format!("{}, all of that type", of.name), 12.0, Weight::Medium, theme::ink_soft()));
                        cell(r, 100.0, true, |c| words(c, fonts, total(&of.length), 12.0, Weight::Medium, theme::status_ink(of.length.status)));
                        cell(r, 110.0, true, |c| words(c, fonts, total(&of.face), 12.0, Weight::Medium, theme::status_ink(of.face.status)));
                        cell(r, 100.0, true, |_| {});
                        cell(r, 110.0, true, |c| words(c, fonts, total(&of.net), 12.0, Weight::Medium, theme::status_ink(of.net.status)));
                    });
                }
            }
            // The storey's rooms: how far round each is, its area to the centre lines of
            // its walls, and the floor inside them.
            if !rooms.is_empty() {
                header_row(t, fonts, &[("", 7.0, false), ("Room", 0.0, false), ("Perimeter", 100.0, true), ("To wall centers", 110.0, true), ("", 100.0, true), ("Inside the walls", 110.0, true)]);
                for el in rooms {
                    let selected = doc.selected.as_deref() == Some(el.path.as_str());
                    let worst = el.rows.iter().filter(|r| r.derived).map(|r| r.status).max().unwrap_or(Status::Unknown);
                    row(t, selected, Some(el.path.clone()), |r| {
                        cell(r, 7.0, false, |c| dot(c, worst));
                        cell(r, 0.0, false, |c| {
                            words(c, fonts, el.name.clone(), 12.5, Weight::Medium, theme::ink());
                            });
                        for (name, unit, width) in [("perimeter", "LF", 100.0), ("gross_area", "SF", 110.0), ("", "", 100.0), ("floor_area", "SF", 110.0)] {
                            if name.is_empty() {
                                cell(r, width, true, |_| {});
                                continue;
                            }
                            let (value, status) = figure(el, name);
                            cell(r, width, true, |c| words(c, fonts, amount(value, 2, unit), 12.5, if name == "floor_area" { Weight::Medium } else { Weight::Regular }, theme::status_ink(status)));
                        }
                    });
                }
                t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                    cell(r, 7.0, false, |c| dot(c, storey.rooms.status));
                    cell(r, 0.0, false, |c| words(c, fonts, "Rooms, total", 12.5, Weight::Semibold, theme::ink()));
                    cell(r, 100.0, true, |_| {});
                    cell(r, 110.0, true, |_| {});
                    cell(r, 100.0, true, |_| {});
                    cell(r, 110.0, true, |c| words(c, fonts, total(&storey.rooms), 12.5, Weight::Semibold, theme::status_ink(storey.rooms.status)));
                });
            }
            set_down(t, fonts, snap, &storey.path, &pretty(&storey.name));
        });
    }
}

/// What is set down on a level (call 197, point 10; call 209 point 1): equipment, fixtures and furnishings by kind, with what each
/// is called. Their count is the model's (`StoreyTotals::set_down`, said as `takeoff` says it): a thing with no size is counted and said
/// not to be drawn, and a fitting is not a thing set down (it is counted with its run). What is priced on them is the estimate's, and
/// what is not is said under the list as the model says it.
fn set_down(t: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot, level: &str, level_name: &str) {
    let Some(set) = snap.storeys.iter().find(|s| s.path == level).map(|s| &s.set_down) else { return };
    if set.kinds.is_empty() {
        return;
    }
    header_row(t, fonts, &[("", 7.0, false), ("Set down on this level", 0.0, false)]);
    for k in &set.kinds {
        let said = k.kind.so_many(k.count);
        let names = k.names.join(", ");
        t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(6.0)), min_height: px(31.0), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()), theme::named(format!("Set down on {level_name}: {said}")))).with_children(|r| {
            cell(r, 7.0, false, |c| dot(c, k.status));
            r.spawn(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_children(|c| {
                c.spawn(text(fonts, said, 12.5, Weight::Medium, theme::ink()));
                c.spawn(text(fonts, names, 11.0, Weight::Regular, theme::ink_faint()));
            });
        });
    }
    // What the model says besides the kinds: what is not priced, and what cannot be drawn for want of a size.
    for line in set.said().into_iter().skip(set.kinds.len()) {
        t.spawn((Node { padding: UiRect::axes(px(16.0), px(5.0)), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()))).with_child(text(fonts, line, 11.5, Weight::Regular, theme::ink_soft()));
    }
}

/// What is in the same space as what, then what passes through a wall or a floor, then
/// what was not tested. A row selects the second of its two elements, which is the run or
/// the thing rather than the wall, so the model shows where.
fn clashes(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use plumbline_world::building::clash::{Clash, NEVER_TESTED};
    let found = match &snap.clashes {
        Some(Ok(found)) => found,
        Some(Err(why)) => return nothing(p, fonts, &format!("Clashes could not be worked out: {why}")),
        None => return nothing(p, fonts, "Clashes have not been worked out."),
    };
    // Where each is, to the room, first (call 177): the model's own, `clash::rooms_of`.
    let room_of = |c: &Clash| found.found.iter().position(|x| std::ptr::eq(x, c)).and_then(|i| snap.clash_rooms.0.get(i)).cloned().unwrap_or_default();
    let where_said = |room: &str, at: [f64; 3]| format!("{room}: {}, {}, {}", units::feet_as_ft_in(at[0], 16), units::feet_as_ft_in(at[1], 16), units::feet_as_ft_in(at[2], 16));
    let list = |p: &mut ChildSpawnerCommands, title: &str, rows: Vec<&Clash>, depth: Option<&str>| {
        // Between things that are Known a clash is a finding; where either rests on
        // something assumed it is a question for the field.
        let field = rows.iter().filter(|c| c.status != Status::Known).count();
        let found = rows.len() - field;
        let mut parts = vec![rows.len().to_string()];
        if found > 0 {
            parts.push(format!("{found} {}", if found == 1 { "finding" } else { "findings" }));
        }
        if field > 0 {
            parts.push(format!("{field} to verify in the field"));
        }
        let count = parts.join("  ·  ");
        table(p, fonts, title, count, |t| {
            let mut columns = vec![("", 7.0, false), ("What", 0.0, false)];
            if let Some(by) = depth {
                columns.push((by, 120.0, true));
            }
            columns.push(("Where: room; east, north, up", 290.0, true));
            header_row(t, fonts, &columns);
            for c in rows {
                let selected = doc.selected.as_deref() == Some(c.b.as_str()) || doc.selected.as_deref() == Some(c.a.as_str());
                row(t, selected, Some(c.b.clone()), |r| {
                    // A finding (both Known) is marked red here as it is on the model;
                    // a question for the field keeps its own colour (J22B-17).
                    cell(r, 7.0, false, |x| if c.status == Status::Known { mark(x, theme::red()) } else { dot(x, c.status) });
                    cell(r, 0.0, false, |x| named(x, fonts, format!("{} and {}", c.a_name, c.b_name), theme::ink(), format!("{} and {}", theme::kind_name(c.a_kind).to_lowercase(), theme::kind_name(c.b_kind).to_lowercase()), theme::ink_faint()));
                    if depth.is_some() {
                        let by = c.by.map(|by| format!("{:.2} in", by * 12.0 + 0.0)).unwrap_or("not worked out".into());
                        cell(r, 120.0, true, |x| words(x, fonts, by, 12.5, Weight::Medium, theme::status_ink(c.status)));
                    }
                    cell(r, 290.0, true, |x| words(x, fonts, where_said(&room_of(c), c.at), 12.0, Weight::Regular, theme::ink_soft()));
                });
            }
        });
    };
    // What the model counts (call 175), and no more: two things in the same space; what is set
    // against a wall, which is not a clash and is listed apart; and each hole to cut once.
    let hard = found.in_the_same_space();
    let against = found.set_against();
    let holes = found.hole_rows();
    // A run laid in a floor or a wall along its length is no hole and no clash, and is said
    // apart (call 179, C5; the command line's "Laid in a floor or a wall").
    let laid = found.laid_in();
    if hard.is_empty() && holes.is_empty() {
        nothing(p, fonts, &format!("Nothing is in the same space as anything else: {} things tested.", found.tested));
    }
    if !hard.is_empty() {
        list(p, "In the same space", hard, Some("In each other by"));
    }
    if !against.is_empty() {
        list(p, "Set against: not clashes", against, Some("Set into it by"));
    }
    if !holes.is_empty() {
        let field = holes.iter().filter(|c| c.status != Status::Known).count();
        let count = if field == 0 { holes.len().to_string() } else { format!("{}  ·  {field} to verify in the field", holes.len()) };
        table(p, fonts, "Through a wall or a floor: holes to cut", count, |t| {
            header_row(t, fonts, &[("", 7.0, false), ("What", 0.0, false), ("Where: room; east, north, up", 290.0, true)]);
            for c in holes {
                let hole = c.hole.and_then(|h| found.holes.get(h).map(|hole| (h, hole)));
                let go = hole.and_then(|(_, h)| h.pieces.first().map(|p| p.0.clone())).unwrap_or_else(|| c.b.clone());
                let selected = doc.selected.as_deref() == Some(go.as_str());
                row(t, selected, Some(go), |r| {
                    cell(r, 7.0, false, |x| dot(x, c.status));
                    // One hole: the run's pieces that pass through it, and what it is cut in.
                    cell(r, 0.0, false, |x| match hole {
                        Some((_, h)) => {
                            let mut names: Vec<&str> = h.pieces.iter().take(3).map(|p| p.1.as_str()).collect();
                            if h.pieces.len() > 3 {
                                names.push("more");
                            }
                            let size = if h.size.is_empty() { String::new() } else { format!("{}, ", h.size) };
                            let of = if h.pieces.len() > 1 { format!(", through {} pieces of the run", h.pieces.len()) } else { String::new() };
                            named(x, fonts, format!("{} and {}", names.join(", "), h.through_name), theme::ink(), format!("1 hole, {size}{}{of}", theme::kind_name(h.through_kind).to_lowercase()), theme::ink_faint())
                        }
                        None => named(x, fonts, format!("{} and {}", c.a_name, c.b_name), theme::ink(), "a hole to cut".to_string(), theme::ink_faint()),
                    });
                    let room = c.hole.and_then(|h| snap.clash_rooms.1.get(h)).cloned().unwrap_or_else(|| room_of(c));
                    cell(r, 290.0, true, |x| words(x, fonts, where_said(&room, c.at), 12.0, Weight::Regular, theme::ink_soft()));
                });
            }
        });
    }
    if !laid.is_empty() {
        list(p, "Laid in a floor or a wall: no hole to cut", laid, None);
    }
    let count = match found.left_out.len() {
        0 => "everything with a shape was; what follows never is".to_string(),
        n => format!("{n} with no shape; and what follows never is"),
    };
    table(p, fonts, "Not tested", count, |t| {
        for (path, why) in &found.left_out {
            row(t, doc.selected.as_deref() == Some(path.as_str()), Some(path.clone()), |r| {
                cell(r, 7.0, false, |x| dot(x, Status::Unknown));
                cell(r, 0.0, false, |x| named(x, fonts, path.clone(), theme::ink(), why.clone(), theme::ink_soft()));
            });
        }
        for note in NEVER_TESTED {
            // A sentence, so it wraps: it ran off the card's edge on one line (J22B-16).
            t.spawn((Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(7.0), bottom: px(7.0) }, border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule())))
                .with_child(text(fonts, note, 12.0, Weight::Regular, theme::ink_soft()));
        }
    });
}

/// The verify-in-field list: each question, what to measure or check to settle it, and
/// the dollars riding on it, largest first (`vif::vif`; nothing is added up here). A
/// click on a row selects the thing in the model window and takes the view to it.
fn verify(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let list = &snap.verify;
    let money = view::money;
    let lines = |n: usize| view::so_many(n, "line");
    if list.questions.is_empty() {
        return nothing(p, fonts, "Nothing to verify: every value that can be measured is Known, and no clash is a question.");
    }
    let riding = match list.riding {
        Some(x) => format!("{} riding  ·  {} of the estimate, each counted once", money(x), lines(list.riding_lines)),
        None => "nothing priced rides on these yet".to_string(),
    };
    // What rides on a question and has no price yet is in no figure here, and is said.
    let riding = if list.riding_unpriced == 0 { riding } else { format!("{riding}  ·  {} more with no price yet", lines(list.riding_unpriced)) };
    table(p, fonts, "Verify in field", format!("{}  ·  {riding}", list.questions.len()), |t| {
        header_row(t, fonts, &[("", 7.0, false), ("Riding on it", 118.0, true), ("What", 0.0, false), ("Where", 150.0, false)]);
        for q in &list.questions {
            // A clash's row goes to the run or the thing in it, not to the wall.
            let go = q.clash.as_ref().map(|c| c.other.clone()).unwrap_or_else(|| q.path.clone());
            let selected = doc.selected.as_deref() == Some(go.as_str());
            let mut e = t.spawn((
                Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(3.0)), min_height: px(38.0), border: UiRect::bottom(px(1.0)), ..default() },
                BackgroundColor(if selected { theme::accent_wash() } else { Color::NONE }),
                BorderColor::all(theme::rule()),
                theme::Named { name: format!("Verify {}", theme::spoken(&go)), scrolls: true },
            ));
            e.with_children(|r| {
                let worst = q.values.iter().map(|v| v.1).max().unwrap_or(Status::Assumed);
                cell(r, 7.0, false, |x| dot(x, worst));
                cell(r, 118.0, true, |x| match q.dollars {
                    Some(d) => named(x, fonts, money(d), theme::status_ink(q.dollars_status), lines(q.lines), theme::ink_faint()),
                    None => words(x, fonts, "no dollars", 12.0, Weight::Regular, theme::ink_faint()),
                });
                // What it is and what to do about it: the model's one wording, the same
                // on the sheet that is written out for the field.
                cell(r, 0.0, false, |x| {
                    let what = if q.clash.is_some() { q.what() } else { format!("{} ({})", q.what(), theme::kind_name(q.kind).to_lowercase()) };
                    named(x, fonts, what, theme::ink(), crate::panels::places(&theme::trade(&q.to_do())), theme::ink_soft());
                });
                // Where: the level, and the room where it is in one.
                cell(r, 150.0, false, |x| words(x, fonts, q.where_said(), 12.0, Weight::Regular, theme::ink_soft()));
            });
            e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                if press.button == PointerButton::Primary && !doc.field_in_the_way() {
                    doc.select(&go);
                    doc.look_at = Some(go.clone());
                }
            });
        }
    });
    if let Some(why) = &list.clashes_not_tested {
        nothing(p, fonts, &format!("The clashes are not on this list: they could not be worked out ({why})."));
    }
}

/// This job set beside one or two other layouts of it (call 154): each a job file kept in
/// the same folder, picked from a list. The table is `view::options`, in the rows and the
/// words `plumbline options` gives; nothing is worked out here and nothing is written to
/// any file.
fn layouts(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    p.spawn(theme::card(Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(px(16.0), px(14.0)), row_gap: px(10.0), flex_shrink: 0.0, ..default() })).with_children(|c| {
        c.spawn(text(fonts, "Layouts", 14.0, Weight::Semibold, theme::ink()));
        c.spawn(text(fonts, "Try a job two ways and set the layouts side by side. Keep this job as another layout, change either one, and set them side by side: each is a job kept in this job's folder. Rooms are matched by name. Setting side by side writes nothing; keeping a layout writes only the new one.", 12.0, Weight::Regular, theme::ink_soft()));
        c.spawn(Node { column_gap: px(8.0), row_gap: px(6.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, ..default() }).with_children(|b| {
            let mut e = theme::button(b, fonts, "Keep this as another layout", "", matches!(doc.entry, Some((Entry::LayoutName, _))));
            e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                if press.button == PointerButton::Primary {
                    crate::tools::ask_layout_name(&mut doc);
                }
            });
            if doc.beside.len() < 2 {
                let mut e = theme::button(b, fonts, "Set beside another layout", "", doc.choosing_layout);
                e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary {
                        crate::tools::choose_layout(&mut doc, false);
                    }
                });
            } else {
                b.spawn(text(fonts, "Two other layouts are set beside this one, which is the most. Take one away to set another.", 12.0, Weight::Regular, theme::ink_faint()));
            }
            let mut e = theme::button(b, fonts, "Open another layout", "", doc.opening_layout);
            e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                if press.button == PointerButton::Primary {
                    crate::tools::choose_layout(&mut doc, true);
                }
            });
        });
        // The title a kept layout is given, typed here: this job's title and "B" offered.
        if let Some((Entry::LayoutName, typed)) = &doc.entry {
            c.spawn(text(fonts, "ITS TITLE (A COPY OF THIS JOB IS KEPT UNDER IT, BESIDE THIS ONE)", 11.0, Weight::Semibold, theme::ink_faint()));
            theme::field(c, fonts, "Layout title", typed, "", if doc.fresh { 3 } else { 1 }, 360.0);
            c.spawn(text(fonts, "Enter keeps it and sets it beside this job. Esc lets go.", 11.0, Weight::Regular, theme::ink_faint()));
        }
        // Each layout set beside this job, with its own way to take it away.
        for (i, beside) in doc.beside.iter().enumerate() {
            let title = snap.layouts.as_ref().and_then(|t| t.titles.get(i + 1)).cloned().unwrap_or_default();
            // A job is named by its title; by its file's name as well only where two
            // titles are alike (call 169).
            let alike = snap.layouts.as_ref().is_some_and(|t| t.titles.iter().enumerate().any(|(j, other)| j != i + 1 && *other == title));
            c.spawn(Node { column_gap: px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn(text(fonts, format!("Beside this one: {title}"), 12.5, Weight::Medium, theme::ink()));
                if alike {
                    r.spawn(text(fonts, crate::panels::plain_stem(&beside.file), 11.0, Weight::Regular, theme::ink_faint()));
                }
                let mut e = theme::button(r, fonts, "Take it away", "", false);
                e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary {
                        crate::tools::take_layout_away(&mut doc, i);
                    }
                });
            });
        }
        // The jobs in this job's folder, by their titles (only files that are jobs): one is
        // picked from the list, to be set beside this job or to be opened in its place.
        let setting = doc.choosing_layout && doc.beside.len() < 2;
        if setting || doc.opening_layout {
            let files: Vec<&(String, String)> = doc.jobs_here.iter().filter(|(n, _)| setting && !doc.beside.iter().any(|b| b.file == *n) || doc.opening_layout).collect();
            c.spawn(text(fonts, if setting { "PICK THE LAYOUT, FROM THIS JOB'S FOLDER" } else { "PICK THE JOB TO OPEN, FROM THIS JOB'S FOLDER" }, 11.0, Weight::Semibold, theme::ink_faint()));
            if doc.opening_layout && doc.edited {
                c.spawn(text(fonts, format!("This job has changes that are not saved: Save first ({}), then pick.", crate::screen::command_key('s')), 12.0, Weight::Regular, theme::amber()));
            }
            if files.is_empty() {
                c.spawn(text(fonts, "No other job is kept here. Keep this one as another layout, then pick it.", 12.0, Weight::Regular, theme::ink_faint()));
            }
            // With changes not saved nothing in the list can be opened: it is grey.
            let grey = doc.opening_layout && doc.edited;
            let titles: Vec<&str> = files.iter().map(|(_, t)| t.as_str()).collect();
            let own = snap.title.as_str();
            for (name, title) in files.iter().copied().take(40) {
                let stem = crate::panels::plain_stem(name);
                let alike = titles.iter().filter(|t| **t == title.as_str()).count() > 1 || (setting && own == title.as_str());
                let name = name.clone();
                let mut e = c.spawn((
                    Node { align_items: AlignItems::Center, column_gap: px(8.0), padding: UiRect::axes(px(8.0), px(4.0)), min_height: px(26.0), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() },
                    BorderColor::all(theme::rule()),
                    theme::Named { name: format!("Layout {stem}"), scrolls: true },
                ));
                let (title, from) = (title.clone(), stem.clone());
                e.with_children(|r| {
                    r.spawn((text(fonts, title, 12.5, Weight::Medium, if grey { theme::ink_disabled() } else { theme::ink() }), Pickable::IGNORE));
                    if alike {
                        r.spawn((text(fonts, from, 11.0, Weight::Regular, theme::ink_faint()), Pickable::IGNORE));
                    }
                });
                let open = !setting;
                e.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary {
                        if open {
                            crate::tools::open_layout(&mut doc, &name);
                        } else {
                            crate::tools::set_beside(&mut doc, &name);
                        }
                    }
                });
            }
        }
    });
    let Some(options) = snap.layouts.as_ref().filter(|_| !doc.beside.is_empty()) else {
        return nothing(p, fonts, "No other layout is set beside this one. Press Keep this as another layout, or Set beside another layout and pick a job.");
    };
    let last = options.titles.len().saturating_sub(1);
    // Where two layouts have one title, each column is headed by its title and its file's
    // name, as `plumbline options` heads them (call 157): two job costs are not set side by
    // side under the same words.
    let files: Vec<String> = std::iter::once(doc.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).chain(doc.beside.iter().map(|b| b.file.clone())).collect();
    let one_title = options.titles.iter().enumerate().any(|(i, t)| options.titles[..i].contains(t));
    let heads: Vec<String> = options.titles.iter().zip(&files).map(|(t, f)| if one_title { format!("{t} ({})", crate::panels::plain_stem(f)) } else { t.clone() }).collect();
    // Three layouts side by side are narrower each, to leave the row names their room.
    let (col_w, diff_w) = if options.titles.len() >= 3 { (130.0, 170.0) } else { (150.0, 190.0) };
    let diff_head = format!("{} less {}", heads.get(last).cloned().unwrap_or_default(), heads.first().cloned().unwrap_or_default());
    let flagged = "~ Assumed   ? Unknown   (no mark) Known";
    p.spawn(text(fonts, format!("Flags: {flagged}. A figure a layout has none of reads none; one with no value reads no figure, and its difference is not worked."), 11.0, Weight::Regular, theme::ink_faint()));
    table(p, fonts, "This job and the layouts beside it", format!("{} layouts", options.titles.len()), |t| {
        // The heading: each layout under its job's title, and the last less the first.
        let mut head = format!("Layouts heading | {}", heads.join(" | "));
        head.push_str(&format!(" | {diff_head}"));
        let mut e = t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(8.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()), theme::Named { name: head, scrolls: true }));
        e.with_children(|r| {
            cell(r, 0.0, false, |c| words(c, fonts, "", 11.0, Weight::Semibold, theme::ink_faint()));
            // A title and, where two layouts have one title, its file's name under it.
            for title in &heads {
                cell(r, col_w, true, |c| {
                    let (first, file) = match title.rsplit_once(" (") {
                        Some((t, f)) => (t.to_string(), Some(format!("({f}"))),
                        None => (title.clone(), None),
                    };
                    c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() }).with_children(|col| {
                        words(col, fonts, first, 12.0, Weight::Semibold, theme::ink());
                        if let Some(file) = file {
                            words(col, fonts, file, 11.0, Weight::Regular, theme::ink_faint());
                        }
                    });
                });
            }
            // "the last less the first", wrapped where it is long.
            cell(r, diff_w, true, |c| {
                c.spawn(Node { max_width: px(diff_w), ..default() }).with_child(text(fonts, diff_head.clone(), 11.0, Weight::Semibold, theme::ink_soft()));
            });
        });
        let mut group = None;
        for r in &options.rows {
            if group.is_some() && group != Some(r.group) {
                t.spawn(Node { height: px(8.0), flex_shrink: 0.0, ..default() });
            }
            group = Some(r.group);
            let figures: Vec<String> = r.figures.iter().map(|f| f.said(r.unit)).collect();
            let diff = r.difference_said();
            let name = format!("Layouts row | {} | {} | {diff}", r.label.trim(), figures.join(" | "));
            let mut e = t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(29.0), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(theme::rule()), theme::Named { name, scrolls: true }));
            e.with_children(|row| {
                let bold = matches!(r.label.as_str(), "job cost" | "all rooms");
                cell(row, 0.0, false, |c| words(c, fonts, r.label.trim(), 12.5, if bold { Weight::Semibold } else { Weight::Regular }, theme::ink()));
                for f in &figures {
                    let ink = if f == "none" || f == "no figure" { theme::ink_faint() } else { theme::ink() };
                    cell(row, col_w, true, |c| words(c, fonts, f.clone(), 12.5, Weight::Regular, ink));
                }
                let ink = if diff == "same" || diff == "not worked" { theme::ink_faint() } else { theme::ink() };
                cell(row, diff_w, true, |c| words(c, fonts, diff.clone(), 12.5, Weight::Medium, ink));
            });
        }
    });
}

/// A figure of money as the sheet says it: the amount, or that there is none.
pub fn dollars(d: Option<&plumbline_world::Derived>) -> (String, Status) {
    match d {
        None => ("none entered".into(), Status::Known),
        Some(d) => match d.value {
            Some(x) if d.unit == "%" => (format!("{} %", view::figure(x, 2)), d.status),
            Some(x) => (view::money(x), d.status),
            None => ("no figure".into(), Status::Unknown),
        },
    }
}

/// Overhead or profit as it is said: "not entered" where the person has never typed it (call 290, point 1; asked of the model, `view::percent_not_entered`),
/// else its dollars as `dollars` says them.
pub fn percent_said(d: &plumbline_world::Derived, never_entered: bool) -> (String, Status) {
    if never_entered && d.value.is_none() { ("not entered".into(), Status::Unknown) } else { dollars(Some(d)) }
}

/// The price as it is said in each place it stands (call 290, point 1): its figure; over a job cost, where what it lacks is a percentage never entered,
/// what it needs ("needs overhead and profit", "needs overhead", "needs profit"); else "no figure".
pub fn price_said(est: &view::Estimate) -> (String, Status) {
    if est.price.value.is_none() && est.job_cost.value.is_some() {
        let (overhead, profit) = view::percent_not_entered(est.markup.as_ref());
        let lacks = |v: Option<&plumbline_world::Val<f64>>| v.is_none_or(|v| v.value.is_none());
        let (no_overhead, no_profit) = (lacks(est.markup.as_ref().map(|m| &m.overhead)), lacks(est.markup.as_ref().map(|m| &m.profit)));
        // Only where every percentage that has no figure is one never entered: one entered as not known is not a box left empty.
        if (!no_overhead || overhead) && (!no_profit || profit) {
            match (no_overhead, no_profit) {
                (true, true) => return ("needs overhead and profit".into(), Status::Unknown),
                (true, false) => return ("needs overhead".into(), Status::Unknown),
                (false, true) => return ("needs profit".into(), Status::Unknown),
                (false, false) => {}
            }
        }
    }
    dollars(Some(&est.price))
}

/// How many things are set down and have nothing priced on them, from the model's own count of what is not priced
/// (`Pricing::not_priced`, the figure the top bar gives): "2 furnishings are set down and not priced."
fn set_down_said(snap: &Snapshot) -> Option<String> {
    let p = snap.pricing.as_ref()?;
    let set: Vec<&(Kind, usize)> = p.not_priced.iter().filter(|(k, _)| k.is_placed()).collect();
    let n: usize = set.iter().map(|x| x.1).sum();
    if n == 0 {
        return None;
    }
    let kinds: Vec<String> = set.iter().map(|(k, n)| k.so_many(*n)).collect();
    Some(format!("{} {} set down and not priced.", kinds.join(", "), if n == 1 { "is" } else { "are" }))
}

/// The estimate sheet: every cost line under its element with its amount in one of three
/// columns, the recap, and the suppliers side by side. Every figure is the world's
/// (`view::estimate`); nothing is added up here.
fn estimate(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use plumbline_world::{Class, Column};
    let Some(est) = &snap.estimate else { return };
    if est.lines.is_empty() && est.allowance_on.is_empty() {
        nothing(p, fonts, "Nothing in this job has a cost line or an allowance.");
        // What is set down and not priced is said here too (call 197, point 10): it is in no line and no total.
        if let Some(said) = set_down_said(snap) {
            nothing(p, fonts, &said);
        }
        return;
    }
    let money = |d: &plumbline_world::Derived| dollars(Some(d));
    // The recap first: what the job comes to and how the price is built is what the
    // sheet is opened for. Then the same cost by division, then every line.
    table(p, fonts, "The recap", String::new(), |t| {
        let line = |t: &mut ChildSpawnerCommands, name: String, about: String, note: String, said: String, status: Status, strong: bool| {
            row(t, false, None, |r| {
                cell(r, 7.0, false, |c| dot(c, status));
                cell(r, 0.0, false, |c| {
                    words(c, fonts, name, 12.5, if strong { Weight::Semibold } else { Weight::Medium }, theme::ink());
                    words(c, fonts, about, 11.5, Weight::Regular, theme::ink_faint());
                });
                cell(r, 250.0, true, |c| words(c, fonts, note, 11.5, Weight::Regular, theme::status_ink(Status::Assumed)));
                cell(r, 130.0, true, |c| words(c, fonts, said, if strong { 13.5 } else { 12.5 }, Weight::Semibold, theme::status_ink(status)));
            });
        };
        let lines_of = |n: usize| format!("{n} line{}", if n == 1 { "" } else { "s" });
        let rests = |assumed: f64| if assumed != 0.0 { format!("${} of it rests on something assumed", view::figure(assumed, 2)) } else { String::new() };
        for c in &est.classes {
            match c.total.value {
                Some(x) => {
                    // Hours are held and added to four places and shown to two, as a time sheet has
                    // them (J19-4: "480.0000 hr").
                    let hours = c.hours.map(|(h, _)| format!("  {} hr", view::figure(h, 2))).unwrap_or_default();
                    let hours = match c.hours_unpriced_said() {
                        Some(more) => format!("{hours}, and {more}"),
                        None => hours,
                    };
                    line(t, c.class.title().to_string(), format!("{}{hours}", lines_of(c.total.members)), rests(c.total.assumed), view::money(x), c.total.status, false);
                }
                None => row(t, false, None, |r| {
                    cell(r, 7.0, false, |_| {});
                    cell(r, 0.0, false, |c2| {
                        words(c2, fonts, c.class.title(), 12.5, Weight::Medium, theme::ink_soft());
                        if let Some(more) = c.hours_unpriced_said() {
                            words(c2, fonts, more, 11.5, Weight::Regular, theme::status_ink(Status::Unknown));
                        }
                    });
                    // Lines of this cost type with no figure are not "no lines" (J23-4; call 290: it read "none").
                    if c.total.left_out.is_empty() {
                        cell(r, 130.0, true, |c2| words(c2, fonts, "no lines", 12.5, Weight::Regular, theme::ink_faint()));
                    } else {
                        cell(r, 118.0, true, |c2| words(c2, fonts, format!("{} to price", view::so_many(c.total.left_out.len(), "line")), 11.5, Weight::Regular, theme::ink_faint()));
                        cell(r, 130.0, true, |c2| words(c2, fonts, "no figure", 12.5, Weight::Medium, theme::status_ink(Status::Unknown)));
                    }
                }),
            }
        }
        // Allowances carried in the price, on a row of their own and named as that
        // (call 114): what is priced by an allowance and by no cost line.
        if !est.allowance_on.is_empty() {
            let things = view::so_many(est.allowance_on.len(), "thing");
            match est.allowances.value {
                Some(x) => line(t, "Allowances".to_string(), format!("{things}, no cost lines yet"), rests(est.allowances.assumed), view::money(x), est.allowances.status, false),
                None => line(t, "Allowances".to_string(), format!("{things}, none with a figure"), String::new(), "no figure".to_string(), Status::Unknown, false),
            }
        }
        match est.job_cost.value {
            Some(x) => line(t, "Job cost".to_string(), match (est.allowance_on.is_empty(), est.job_cost.members - est.allowances.members) { (true, n) => lines_of(n), (false, 0) => "allowances only".to_string(), (false, n) => format!("{} and allowances", lines_of(n)) }, rests(est.job_cost.assumed), view::money(x), est.job_cost.status, true),
            None => line(t, "Job cost".to_string(), "no line with a cost type comes to a figure".to_string(), String::new(), "no figure".to_string(), Status::Unknown, true),
        }
        let rate = |v: Option<&plumbline_world::Val<f64>>| v.and_then(|v| v.value.map(|x| format!("at {} %", view::rate(x)))).unwrap_or_default();
        let never = view::percent_not_entered(est.markup.as_ref());
        for (name, d, at, strong) in [("Overhead", &est.overhead, rate(est.markup.as_ref().map(|m| &m.overhead)), false), ("Profit", &est.profit, rate(est.markup.as_ref().map(|m| &m.profit)), false), ("Price", &est.price, String::new(), true)] {
            let (said, status) = match name {
                "Overhead" => percent_said(d, never.0),
                "Profit" => percent_said(d, never.1),
                _ => price_said(est),
            };
            let field = match name {
                "Overhead" => Some((Entry::Overhead, KeyCode::KeyO)),
                "Profit" => Some((Entry::Profit, KeyCode::KeyR)),
                _ => None,
            };
            match field {
                None => line(t, name.to_string(), at, String::new(), said, status, strong),
                // Overhead and profit are each a percentage, changed here.
                Some((field, key)) => row(t, false, None, |r| {
                    cell(r, 7.0, false, |c| dot(c, status));
                    cell(r, 0.0, false, |c| {
                        words(c, fonts, name, 12.5, Weight::Medium, theme::ink());
                        let typed = match &doc.entry {
                            Some((f, typed)) if *f == field => Some(typed.as_str()),
                            _ => None,
                        };
                        editable(c, fonts, format!("{name} percent"), if at.is_empty() { "not set".to_string() } else { at.clone() }, if at.is_empty() { theme::status_ink(Status::Unknown) } else { theme::ink_soft() }, typed, move |doc| doc.press(key));
                        // What the percentage is taken on, said where it is read:
                        // profit is on the job cost and the overhead together, and an
                        // estimator who takes it on cost alone expects another figure
                        // (seen by the twenty-second judgment).
                        words(c, fonts, if name == "Overhead" { "of the job cost" } else { "of the job cost and overhead" }, 11.5, Weight::Regular, theme::ink_faint());
                    });
                    cell(r, 130.0, true, |c| words(c, fonts, said.clone(), 12.5, Weight::Semibold, theme::status_ink(status)));
                }),
            }
            // Why there is no figure; or, on a price over a job cost that leaves lines
            // out, that it is the price of what is in it and not of the job.
            if d.value.is_none() || !d.note.is_empty() {
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(6.0) }, ..default() }).with_child(text(fonts, d.note.clone(), 11.5, Weight::Regular, theme::ink_soft()));
            }
            // Under the price: what is built and is in no line of it. The price is not
            // the price of the building until this is gone, and it is said here, where
            // the price is read (J19-48: two doors and a window were drawn, the price
            // went DOWN by the wall they cut out, and only the command line said why).
            if name == "Price" {
                // A roof priced whole and plane by plane is in the price twice (call 136).
                // And a room priced by its wall area whose walls carry board (call 146).
                for said in snap.pricing.as_ref().map(|p| [view::twice_said(&p.twice), view::board_twice_said(&p.board_twice)]).into_iter().flatten().flatten() {
                    let mut said = said;
                    if let Some(first) = said.get_mut(0..1) {
                        first.make_ascii_uppercase();
                    }
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, format!("{said}."), 11.5, Weight::Medium, theme::red()));
                }
                if let Some(said) = set_down_said(snap) {
                    t.spawn((Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }, theme::named(said.clone()))).with_child(text(fonts, said, 11.5, Weight::Medium, theme::ink_soft()));
                }
                if let Some(said) = snap.pricing.as_ref().and_then(|p| view::not_priced_said(&p.not_priced)) {
                    let mut said = said;
                    if let Some(first) = said.get_mut(0..1) {
                        first.make_ascii_uppercase();
                    }
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, format!("{said}."), 11.5, Weight::Medium, theme::ink_soft()));
                }
                // And what is priced by an allowance alone: carried in this price,
                // and noted as an allowance (call 114).
                if let Some(said) = snap.pricing.as_ref().and_then(|p| p.allowances_alone_said()) {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, format!("{said}."), 11.5, Weight::Medium, theme::ink_soft()));
                }
            }
        }
        // What the job cost leaves out: the first three by name, then how many more.
        // Each is marked on its own line below. (Every one was a red sentence here: a
        // wall of them over the estimate, J24B-52.)
        let left = &est.job_cost.left_out;
        for (i, (who, why)) in left.iter().enumerate().take(if left.len() > 4 { 3 } else { 4 }) {
            t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
                dot(u, Status::Unknown);
                u.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, format!("{}{who}: {why}", if i == 0 { "Left out of the job cost: " } else { "" }), 11.5, Weight::Regular, theme::ink_soft()));
            });
        }
        if left.len() > 4 {
            t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
                dot(u, Status::Unknown);
                u.spawn(text(fonts, format!("and {} more left out of the job cost, each marked on its line below", left.len() - 3), 11.5, Weight::Medium, theme::ink_soft()));
            });
        }
        for l in est.lines.iter().filter(|l| l.off) {
            t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, ..default() }).with_child(text(fonts, format!("switched off, out of every total: {}: {:?} ({})", l.path, l.description, money(&l.amount).0), 11.5, Weight::Regular, theme::ink_soft()));
        }
    });
    // The job cost, division by division: all sixteen, and what is in none.
    // What is in none of the sixteen is said at the head, where the count is read: the
    // row that carries it is the seventeenth and can be below the bottom of the window.
    let with_work = est.divisions.iter().filter(|d| d.total.members > 0 || !d.total.left_out.is_empty()).count();
    let aside = match est.no_division.members {
        0 => String::new(),
        1 => "; 1 line of the job cost is in no division".to_string(),
        n => format!("; {n} lines of the job cost are in no division"),
    };
    table(p, fonts, "By division", format!("{with_work} of 16 with work in them{aside}"), |t| {
        for d in &est.divisions {
            row(t, false, None, |r| {
                // "no lines" is no work in it; "no figure" is work in it and none of it priced
                // yet, with how many lines wait for a price (the same two words as the
                // command line, the workbook and the PM's lens).
                let (waits, has_work) = (d.total.left_out.len(), d.total.members > 0 || !d.total.left_out.is_empty());
                cell(r, 7.0, false, |c| dot(c, if d.total.members > 0 { d.total.status } else if waits > 0 { Status::Unknown } else { Status::Known }));
                cell(r, 24.0, true, |c| words(c, fonts, d.division.number().to_string(), 12.5, Weight::Medium, theme::ink_soft()));
                cell(r, 0.0, false, |c| words(c, fonts, d.division.title(), 12.5, if has_work { Weight::Medium } else { Weight::Regular }, if has_work { theme::ink() } else { theme::ink_faint() }));
                let lines = |n: usize| view::so_many(n, "line");
                let counted = match (d.total.members, waits) {
                    (0, 0) => String::new(),
                    (n, 0) => lines(n),
                    (0, w) => format!("{} to price", lines(w)),
                    (n, w) => format!("{}, {w} to price", lines(n)),
                };
                cell(r, 118.0, true, |c| words(c, fonts, counted, 11.5, Weight::Regular, theme::ink_faint()));
                cell(r, 130.0, true, |c| match d.total.value {
                    Some(x) => words(c, fonts, view::money(x), 12.5, Weight::Semibold, theme::status_ink(d.total.status)),
                    None if waits > 0 => words(c, fonts, "no figure", 12.5, Weight::Medium, theme::status_ink(Status::Unknown)),
                    None => words(c, fonts, "no lines", 12.5, Weight::Regular, theme::ink_faint()),
                });
            });
        }
        if est.no_division.members > 0 {
            row(t, false, None, |r| {
                cell(r, 7.0, false, |c| dot(c, Status::Unknown));
                cell(r, 24.0, true, |_| {});
                cell(r, 0.0, false, |c| words(c, fonts, "In no division: in the job cost, and in none of the sixteen", 12.5, Weight::Medium, theme::status_ink(Status::Unknown)));
                cell(r, 80.0, true, |c| words(c, fonts, if est.no_division.members == 1 { "1 line".to_string() } else { format!("{} lines", est.no_division.members) }, 11.5, Weight::Regular, theme::ink_faint()));
                cell(r, 130.0, true, |c| words(c, fonts, est.no_division.value.map(view::money).unwrap_or_else(|| "no figure".to_string()), 12.5, Weight::Semibold, theme::status_ink(Status::Unknown)));
            });
        }
        // What is carried as an allowance, on a row of its own and named as one: the
        // sixteen, what is in no division and this come to the job cost (call 123).
        if !est.allowance_on.is_empty() {
            let status = if est.allowances.value.is_some() { est.allowances.status } else { Status::Unknown };
            row(t, false, None, |r| {
                cell(r, 7.0, false, |c| dot(c, status));
                cell(r, 24.0, true, |_| {});
                cell(r, 0.0, false, |c| words(c, fonts, "Allowances: carried in the job cost as allowances, in none of the sixteen", 12.5, Weight::Medium, theme::ink()));
                cell(r, 80.0, true, |c| words(c, fonts, view::so_many(est.allowance_on.len(), "allowance"), 11.5, Weight::Regular, theme::ink_faint()));
                cell(r, 130.0, true, |c| words(c, fonts, est.allowances.value.map(view::money).unwrap_or_else(|| "no figure".to_string()), 12.5, Weight::Semibold, theme::status_ink(status)));
            });
        }
    });
    // The estimate as an estimator writes it: one line an item, however many pieces of
    // the house it is on. (The sheet below is every piece on its own, which is where a
    // price is typed; read alone it was a list of the model: four footings, four lines.)
    let items = est.by_item();
    if !items.is_empty() {
        table(p, fonts, "The estimate, by item", format!("{}, added up from the {} below", view::so_many(items.len(), "item"), view::so_many(est.lines.iter().filter(|l| !l.off).count(), "line")), |t| {
            let mut division: Option<Option<u8>> = None;
            for it in &items {
                let d = it.division.map(|d| d.number());
                if division != Some(d) {
                    division = Some(d);
                    let heading = it.division.map(|d| format!("Division {}  {}", d.number(), d.title())).unwrap_or_else(|| "No division".to_string());
                    t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(6.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_children(|r| {
                        cell(r, 7.0, false, |_| {});
                        cell(r, 0.0, false, |c| words(c, fonts, heading.to_uppercase(), 11.0, Weight::Semibold, theme::ink()));
                        // What the division comes to, as By division above has it.
                        let total = match it.division {
                            Some(d) => est.divisions.iter().find(|x| x.division == d).map(|x| &x.total),
                            None => Some(&est.no_division),
                        };
                        if let Some((x, status)) = total.and_then(|t| t.value.map(|x| (x, t.status))) {
                            cell(r, 130.0, true, |c| words(c, fonts, view::money(x), 12.5, Weight::Semibold, theme::status_ink(status)));
                        }
                    });
                }
                row(t, false, None, |r| {
                    cell(r, 7.0, false, |c| dot(c, if it.amount.value.is_some() { it.amount.status } else { Status::Unknown }));
                    cell(r, 0.0, false, |c| words(c, fonts, it.description.clone(), 12.5, Weight::Medium, theme::ink()));
                    cell(r, 62.0, true, |c| words(c, fonts, if it.places == 1 { String::new() } else { format!("{} places", it.places) }, 11.0, Weight::Regular, theme::ink_faint()));
                    cell(r, 104.0, true, |c| match it.quantity_said() {
                        // A count of whole things is written whole: 9 EA, not 9.00 EA;
                        // the rest to the places it needs (`ItemTotal::quantity_said`).
                        Some(q) => words(c, fonts, format!("{q} {}", it.unit), 12.5, Weight::Regular, theme::status_ink(it.quantity_status)),
                        None => words(c, fonts, "no quantity", 11.5, Weight::Regular, theme::status_ink(Status::Unknown)),
                    });
                    cell(r, 92.0, true, |c| match it.unit_cost {
                        Some(x) => words(c, fonts, format!("${}", view::rate(x)), 12.5, Weight::Regular, theme::ink_soft()),
                        None => words(c, fonts, it.no_one_price_said(), 11.0, Weight::Regular, if it.priced_places == 0 { theme::status_ink(Status::Unknown) } else { theme::ink_faint() }),
                    });
                    cell(r, 112.0, true, |c| match it.amount.value {
                        Some(x) => words(c, fonts, view::money(x), 12.5, Weight::Semibold, theme::status_ink(it.amount.status)),
                        None => words(c, fonts, "no figure", 12.5, Weight::Medium, theme::status_ink(Status::Unknown)),
                    });
                });
            }
        });
    }
    table(p, fonts, "The sheet", format!("{} lines", est.lines.len()), |t| {
        // The lines, division by division; then those in no division. Each division
        // names the columns under its own heading, so there is no row of them up here.
        let mut ordered: Vec<(String, String, Status, Vec<&view::SheetLine>)> = Vec::new();
        for d in &est.divisions {
            let its: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.division == Some(d.division)).collect();
            if !its.is_empty() {
                let (said, status) = match d.total.value {
                    Some(x) => (view::money(x), d.total.status),
                    // It has lines and none of them comes to a figure: "no figure", in
                    // the colour of something not known, as By division above and the
                    // command line say it (R21-11: it read "none", as if it had no work).
                    None => ("no figure".to_string(), Status::Unknown),
                };
                ordered.push((format!("Division {}  {}", d.division.number(), d.division.title()), said, status, its));
            }
        }
        let undivided: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.division.is_none()).collect();
        if !undivided.is_empty() {
            ordered.push(("No division".to_string(), est.no_division.value.map(view::money).unwrap_or_else(|| "no figure".to_string()), Status::Unknown, undivided));
        }
        for (heading, said, status, its) in &ordered {
        // The division and what it comes to, on a row of their own: beside the column
        // names the two were cut short ("THERMAL AND MOISTURE PROT", the total gone;
        // seen in the pictures of 2e6e56f).
        t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), padding: UiRect::axes(px(16.0), px(6.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_children(|r| {
            cell(r, 7.0, false, |_| {});
            cell(r, 0.0, false, |c| words(c, fonts, heading.to_uppercase(), 11.0, Weight::Semibold, if heading == "No division" { theme::status_ink(Status::Unknown) } else { theme::ink() }));
            cell(r, 130.0, true, |c| words(c, fonts, said.clone(), 12.5, Weight::Semibold, theme::status_ink(*status)));
        });
        // The name of each column, under every division: the top of the sheet is out
        // of sight once it is scrolled, and a figure with no column named over it
        // could be any of the three (J22B-13).
        header_row(t, fonts, &[("", 7.0, false), ("Line", 0.0, false), ("Quantity", 96.0, true), ("Unit cost", 108.0, true), ("Material", 96.0, true), ("Labor", 96.0, true), ("Sub, general", 96.0, true)]);
        let mut last = String::new();
        for l in its.iter().copied() {
            let selected = doc.selected.as_deref() == Some(l.path.as_str());
            if l.path != last {
                last = l.path.clone();
                row(t, selected, Some(l.path.clone()), |r| {
                    cell(r, 7.0, false, |_| {});
                    cell(r, 0.0, false, |c| {
                        words(c, fonts, l.element.clone(), 12.5, Weight::Semibold, theme::ink());
                    });
                });
            }
            let status = if l.amount.value.is_some() { l.amount.status } else { Status::Unknown };
            row(t, selected, Some(l.path.clone()), |r| {
                cell(r, 7.0, false, |c| dot(c, if l.off { Status::Known } else { status }));
                let tag = match (l.class, &l.material) {
                    (_, Some(m)) if !m.is_empty() => format!("made of {m}"),
                    (_, Some(_)) => "material not said".to_string(),
                    (Some(c), None) if !matches!(c, Class::Material | Class::Labor) => c.title().to_string(),
                    (None, None) => "no cost type".to_string(),
                    _ => String::new(),
                };
                // What is being typed on this line, if anything is.
                let typing = |field: Entry| match &doc.entry {
                    Some((f, typed)) if *f == field && selected && doc.entry_line.as_deref() == Some(l.description.as_str()) => Some(typed.as_str()),
                    _ => None,
                };
                let (path, line) = (l.path.clone(), l.description.clone());
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(4.0)), row_gap: px(2.0), overflow: Overflow::clip(), ..default() }).with_children(|c| {
                    c.spawn(text(fonts, l.description.clone(), 12.5, Weight::Regular, if l.off { theme::ink_faint() } else { theme::ink() }));
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), flex_wrap: FlexWrap::Wrap, row_gap: px(2.0), ..default() }).with_children(|under| {
                        if !tag.is_empty() {
                            under.spawn((text(fonts, tag.clone(), 11.0, Weight::Regular, if l.class.is_none() { theme::status_ink(Status::Unknown) } else { theme::ink_faint() }), TextLayout::no_wrap()));
                        }
                        // Its division, said and changed here. A line with none says so.
                        {
                            let (path, line) = (path.clone(), line.clone());
                            let said = l.division.map(|d| format!("Div {}", d.number())).unwrap_or_else(|| "no division".to_string());
                            editable(under, fonts, format!("Division of {} on {}", l.description, l.element), said, if l.division.is_some() { theme::ink_soft() } else { theme::status_ink(Status::Unknown) }, typing(Entry::Division), move |doc| {
                                doc.select(&path);
                                doc.open(Entry::Division, "");
                                doc.entry_line = Some(line.clone());
                            });
                        }
                        // Its stretch-out, changed here: it belongs to the line.
                        if let Some(so) = &l.stretch_out {
                            under.spawn((text(fonts, "stretch-out", 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                            let said = so.value.as_ref().map(|v| units::show_length(v, &so.unit)).unwrap_or_else(|| "not set".to_string());
                            let (path, line) = (path.clone(), line.clone());
                            editable(under, fonts, format!("Stretch-out of {} on {}", l.description, l.element), said, theme::status_ink(so.status), typing(Entry::StretchOut), move |doc| {
                                doc.select(&path);
                                doc.open(Entry::StretchOut, "");
                                doc.entry_line = Some(line.clone());
                            });
                        }
                        // How fast in-house work goes, said and changed here: hours are
                        // the quantity over it, and a line a library brought has none
                        // until the estimator gives his crew's (call 92).
                        if let Some(rate) = &l.rate {
                            let said = l.rate_said().map(|r| format!("at {r}")).unwrap_or_else(|| "no production rate".to_string());
                            let (path, line) = (path.clone(), line.clone());
                            editable(under, fonts, format!("Production rate of {} on {}", l.description, l.element), said, if rate.value.is_some() { theme::status_ink(rate.status) } else { theme::status_ink(Status::Unknown) }, typing(Entry::Rate), move |doc| {
                                doc.select(&path);
                                doc.open(Entry::Rate, "");
                                doc.entry_line = Some(line.clone());
                            });
                        }
                        // In-house labor is switched off or on, line by line.
                        if l.class == Some(Class::Labor) {
                            let (path, line, off) = (path.clone(), line.clone(), l.off);
                            editable(under, fonts, format!("Labor of {} on {}", l.description, l.element), if off { "Labor off".to_string() } else { "Labor on".to_string() }, if off { theme::ink_faint() } else { theme::ink_soft() }, None, move |doc| {
                                match doc.job.set_off(&path, Some(&line), !off) {
                                    Ok(()) => {
                                        doc.job.derive();
                                        doc.edit("switched labor");
                                        doc.say(Tone::Done, format!("{path}: {line:?} switched {}.", if off { "on" } else { "off" }));
                                    }
                                    Err(why) => crate::tools::cant(doc, "switch labor", why),
                                }
                                doc.redraw();
                            });
                        }
                    });
                });
                // To the places it is priced at (`SheetLine::priced_places`): hours to two,
                // as a time sheet has them.
                let places = l.priced_places(2);
                cell(r, 96.0, true, |c| {
                    // What the line is priced by is changed here, as its price is
                    // beside it (call 125): the field opens with what it is priced by
                    // now, in words.
                    let (path, line) = (l.path.clone(), l.description.clone());
                    editable(c, fonts, format!("Quantity of {} on {}", l.description, l.element), amount(l.priced.value, places, &l.priced.unit), theme::status_ink(l.priced.status), typing(Entry::Quantity), move |doc| {
                        doc.select(&path);
                        let now = doc.job.find(&path).and_then(|e| doc.job.world.get::<plumbline_world::Cost>(e)).and_then(|c| c.lines.iter().find(|x| x.description == line).map(|x| x.quantity.replace('_', " "))).unwrap_or_default();
                        doc.open(Entry::Quantity, &now);
                        // It opens holding what the line is priced by now: the first
                        // key typed replaces that, as typing over a filled field does.
                        doc.fresh = true;
                        doc.entry_line = Some(line.clone());
                    });
                });
                cell(r, 108.0, true, |c| {
                    let (said, ink) = match l.unit_cost.as_ref().and_then(|v| v.value.map(|x| (x, v))) {
                        Some((x, v)) => (format!("${}/{}", view::rate(x), v.unit.trim_start_matches("$/")), theme::status_ink(v.status)),
                        None => ("no price".to_string(), theme::status_ink(Status::Unknown)),
                    };
                    // A line with a price of its own is priced here. One made of a
                    // material takes its material's price, which is the price list's.
                    if l.material.is_none() {
                        let (path, line) = (l.path.clone(), l.description.clone());
                        editable(c, fonts, format!("Unit cost of {} on {}", l.description, l.element), said, ink, typing(Entry::UnitCost), move |doc| {
                            doc.select(&path);
                            doc.open(Entry::UnitCost, "");
                            doc.entry_line = Some(line.clone());
                        });
                    } else {
                        words(c, fonts, said, 12.5, Weight::Regular, ink);
                    }
                });
                let (said, ink) = match (l.off, l.amount.value) {
                    (true, _) => (format!("off ({})", money(&l.amount).0), theme::ink_faint()),
                    (false, Some(_)) => (money(&l.amount).0, theme::status_ink(l.amount.status)),
                    (false, None) => ("no figure".to_string(), theme::status_ink(Status::Unknown)),
                };
                for col in [Column::Material, Column::Labor, Column::General] {
                    // A line with no class stands in no column: its amount is said under it.
                    let here = l.class.map(Class::column) == Some(col);
                    cell(r, 96.0, true, |c| words(c, fonts, if here { said.clone() } else { String::new() }, 12.5, Weight::Regular, ink));
                }
            });
            let mut under: Vec<(String, Status)> = Vec::new();
            // What the line itself already says in a field ("no price", "no production
            // rate") is not said again under it: a sheet of nine lines to price was
            // nine lines each red twice (J24B-53).
            let said_on_it = l.amount.value.is_none() && (l.unit_cost.as_ref().is_none_or(|v| v.value.is_none()) || l.rate.as_ref().is_some_and(|r| r.value.is_none()));
            if (l.amount.value.is_none() || !l.amount.note.is_empty()) && !said_on_it {
                under.push((l.amount.note.clone(), if l.amount.value.is_none() { Status::Unknown } else { Status::Assumed }));
            }
            if l.class.is_none() && !l.off {
                under.push((format!("no cost type: it is in no column and no row of the recap{}", l.amount.value.map(|_| format!(" (it comes to {})", money(&l.amount).0)).unwrap_or_default()), Status::Unknown));
            }
            if !l.quantity.note.is_empty() && l.quantity.value.is_some() {
                under.push((format!("its quantity: {}", l.quantity.note), Status::Assumed));
            }
            for (said, status) in under {
                // A mark for how sure, and the words in ink (A6).
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(7.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
                    dot(u, status);
                    u.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, said, 11.5, Weight::Regular, theme::ink_soft()));
                });
            }
        }
        }
        row(t, false, None, |r| {
            cell(r, 7.0, false, |_| {});
            // What each column holds is said: the recap has a row for each cost type,
            // and "Labor none" stood over a LABOR column of supervision's money (J24B-32).
            cell(r, 0.0, false, |c| {
                c.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(5.0)), row_gap: px(1.0), ..default() }).with_children(|c| {
                    words(c, fonts, "Column totals", 12.5, Weight::Semibold, theme::ink());
                    c.spawn(text(fonts, "Labor: labor, fabrication and supervision. Sub, general: subcontract and general conditions.", 11.0, Weight::Regular, theme::ink_faint()));
                });
            });
            cell(r, 96.0, true, |_| {});
            cell(r, 108.0, true, |_| {});
            for col in [Column::Material, Column::Labor, Column::General] {
                let total = est.columns.iter().find(|x| x.0 == col).map(|x| &x.1);
                cell(r, 96.0, true, |c| {
                    c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, padding: UiRect::axes(px(0.0), px(5.0)), ..default() }).with_children(|c| {
                        words(c, fonts, match col { Column::Material => "MATERIAL", Column::Labor => "LABOR", Column::General => "SUB, GENERAL" }, 11.0, Weight::Semibold, theme::ink_faint());
                        match total.and_then(|t| t.value.map(|x| (x, t.status))) {
                            Some((x, status)) => words(c, fonts, view::money(x), 12.5, Weight::Semibold, theme::status_ink(status)),
                            None => words(c, fonts, if total.is_some_and(|t| !t.left_out.is_empty()) { "no figure" } else { "no lines" }, 12.5, Weight::Semibold, theme::ink_faint()),
                        }
                    });
                });
            }
        });
    });
    let made: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.material.is_some() && !l.off).collect();
    if !made.is_empty() {
        table(p, fonts, "Suppliers, side by side", format!("{} lines made of a material", made.len()), |t| {
            let width = if est.suppliers.len() > 3 { 96.0 } else { 118.0 };
            let mut columns: Vec<(&str, f32, bool)> = vec![("", 7.0, false), ("Line", 0.0, false), ("Generic", width, true)];
            columns.extend(est.suppliers.iter().map(|s| (s.as_str(), width, true)));
            header_row(t, fonts, &columns);
            for l in &made {
                row(t, doc.selected.as_deref() == Some(l.path.as_str()), Some(l.path.clone()), |r| {
                    cell(r, 7.0, false, |c| dot(c, if l.amount.value.is_some() { l.amount.status } else { Status::Unknown }));
                    named(r, fonts, format!("{}: {}", l.element, l.description), theme::ink(), l.material.clone().unwrap_or_default(), theme::ink_faint());
                    let (said, status) = money(&l.amount);
                    cell(r, width, true, |c| words(c, fonts, said, 12.5, Weight::Medium, theme::status_ink(status)));
                    for s in &est.suppliers {
                        cell(r, width, true, |c| match l.quotes.get(s) {
                            Some(d) => {
                                let (said, status) = money(d);
                                words(c, fonts, said, 12.5, Weight::Regular, theme::status_ink(status))
                            }
                            None => words(c, fonts, "no quote", 12.5, Weight::Regular, theme::status_ink(Status::Unknown)),
                        });
                    }
                });
            }
            let totals: Vec<&view::MoneyTotal> = std::iter::once(&est.at_generic).chain(est.at_supplier.iter().map(|x| &x.1)).collect();
            row(t, false, None, |r| {
                cell(r, 7.0, false, |_| {});
                cell(r, 0.0, false, |c| words(c, fonts, "Total", 12.5, Weight::Semibold, theme::ink()));
                for (i, total) in totals.iter().enumerate() {
                    // A supplier with nothing quoted reads "no quote"; the generic column, as every column of money (call 290).
                    let none = if i > 0 { "no quote" } else if total.left_out.is_empty() { "no lines" } else { "no figure" };
                    cell(r, width, true, |c| match total.value {
                        Some(x) => words(c, fonts, view::money(x), 12.5, Weight::Semibold, theme::status_ink(total.status)),
                        None => words(c, fonts, none, 12.5, Weight::Semibold, theme::ink_faint()),
                    });
                }
            });
            // A total over fewer lines is not the same job: each says how many it is over.
            row(t, false, None, |r| {
                cell(r, 7.0, false, |_| {});
                cell(r, 0.0, false, |c| words(c, fonts, "Lines in the total", 11.5, Weight::Regular, theme::ink_soft()));
                for total in &totals {
                    let short = total.members < made.len();
                    cell(r, width, true, |c| words(c, fonts, format!("{} of {}", total.members, made.len()), 11.5, Weight::Regular, if short { theme::status_ink(Status::Unknown) } else { theme::ink_soft() }));
                }
            });
            for (s, total) in std::iter::once(("generic", &est.at_generic)).chain(est.at_supplier.iter().map(|(s, t)| (s.as_str(), t))) {
                for (who, why) in &total.left_out {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, ..default() }).with_child(text(fonts, format!("{s} leaves out {who}: {why}"), 11.5, Weight::Regular, theme::ink_soft()));
                }
            }
        });
    }
}

/// The job priced both ways. Every figure is the world's (`view::pricing`); nothing is
/// added up here.
fn money(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let Some(pricing) = &snap.pricing else { return };
    if pricing.elements.is_empty() {
        nothing(p, fonts, "Nothing in this job has an allowance or a cost line. Select something in the model and press B to give it an allowance.");
        return;
    }
    table(p, fonts, "Allowance against detail", format!("{} items", pricing.elements.len()), |t| {
        header_row(t, fonts, &[("", 7.0, false), ("What", 0.0, false), ("Priced by", 110.0, true), ("Allowance", 110.0, true), ("Detail", 110.0, true), ("Comes to", 90.0, true), ("Difference", 170.0, true)]);
        for e in &pricing.elements {
            let selected = doc.selected.as_deref() == Some(e.path.as_str());
            let worst = [&e.allowance, &e.detail].iter().filter_map(|d| d.as_ref()).map(|d| d.status).max().unwrap_or(Status::Unknown);
            row(t, selected, Some(e.path.clone()), |r| {
                cell(r, 7.0, false, |c| dot(c, worst));
                cell(r, 0.0, false, |c| {
                    words(c, fonts, e.name.clone(), 12.5, Weight::Medium, theme::ink());
                    // Its second name only where it has one that is not the first
                    // again (J22B-15: every row read "south wall  south wall", cut short).
                    if theme::spoken(&e.path) != e.name {
                        words(c, fonts, e.path.clone(), 11.0, Weight::Regular, theme::ink_faint());
                    }
                });
                cell(r, 110.0, true, |c| match &e.figure {
                    Some((_, unit, d)) => words(c, fonts, amount(d.value, 2, unit), 12.5, Weight::Regular, theme::status_ink(d.status)),
                    None => words(c, fonts, "nothing", 12.5, Weight::Regular, theme::ink_faint()),
                });
                for (d, width, weight) in [(&e.allowance, 110.0, Weight::Regular), (&e.detail, 110.0, Weight::Medium)] {
                    let (said, status) = dollars(d.as_ref());
                    cell(r, width, true, |c| words(c, fonts, said, 12.5, weight, if d.is_none() { theme::ink_faint() } else { theme::status_ink(status) }));
                }
                cell(r, 90.0, true, |c| match e.detail_rate.as_ref().and_then(|d| d.value.map(|x| (x, d))) {
                    Some((x, d)) => words(c, fonts, format!("${} / {}", view::figure(x, 2), d.unit.trim_start_matches("$/")), 12.5, Weight::Regular, theme::status_ink(d.status)),
                    None => words(c, fonts, "", 12.5, Weight::Regular, theme::ink_faint()),
                });
                cell(r, 170.0, true, |c| match (e.difference.as_ref().and_then(|d| d.value.map(|x| (x, d.status))), e.difference_percent.as_ref().and_then(|d| d.value)) {
                    (Some((x, status)), pct) => {
                        let word = if x > 0.0 { "over" } else if x < 0.0 { "under" } else { "even" };
                        words(c, fonts, format!("${} {word}{}", view::figure(x.abs(), 2), pct.map(|v| format!("  {} %", view::figure(v, 2))).unwrap_or_default()), 12.5, Weight::Regular, theme::status_ink(status))
                    }
                    _ => words(c, fonts, "", 12.5, Weight::Regular, theme::ink_faint()),
                });
            });
            // Why a figure is missing is said under the element, not left for a tooltip.
            for d in [&e.allowance, &e.detail].iter().filter_map(|d| d.as_ref()).filter(|d| d.value.is_none()) {
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(7.0) }, ..default() }).with_child(text(fonts, d.note.clone(), 11.5, Weight::Regular, theme::ink_soft()));
            }
        }
    });
    table(p, fonts, "The job", String::new(), |t| {
        let line = |t: &mut ChildSpawnerCommands, name: &str, total: &view::MoneyTotal, none: &str| {
            row(t, false, None, |r| {
                cell(r, 7.0, false, |c| dot(c, if total.value.is_some() { total.status } else { Status::Unknown }));
                cell(r, 0.0, false, |c| {
                    words(c, fonts, name, 12.5, Weight::Semibold, theme::ink());
                    words(c, fonts, match total.value { Some(_) => format!("over {} item{}", total.members, if total.members == 1 { "" } else { "s" }), None => none.to_string() }, 11.5, Weight::Regular, theme::ink_faint());
                });
                cell(r, 260.0, true, |c| {
                    if total.assumed != 0.0 {
                        words(c, fonts, format!("${} of it rests on something assumed", view::figure(total.assumed, 2)), 11.5, Weight::Regular, theme::status_ink(Status::Assumed));
                    }
                });
                cell(r, 130.0, true, |c| match total.value {
                    Some(x) => words(c, fonts, view::money(x), 13.5, Weight::Semibold, theme::status_ink(total.status)),
                    None => words(c, fonts, if total.left_out.is_empty() { "no lines" } else { "no figure" }, 13.5, Weight::Semibold, theme::ink_faint()),
                });
            });
            for (path, why) in &total.left_out {
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(6.0) }, ..default() }).with_child(text(fonts, format!("left out: {path}: {why}"), 11.5, Weight::Regular, theme::ink_soft()));
            }
        };
        line(t, "Allowances", &pricing.allowance, "nothing has an allowance that comes to a figure");
        line(t, "Detail", &pricing.detail, "nothing has a detail that is whole");
        row(t, false, None, |r| {
            cell(r, 7.0, false, |c| dot(c, pricing.both.map(|b| b.2).unwrap_or(Status::Unknown)));
            cell(r, 0.0, false, |c| match pricing.both {
                None => words(c, fonts, "Like for like: nothing has both an allowance and a whole detail", 12.5, Weight::Regular, theme::ink_soft()),
                Some(((a, _), (d, _), status, n)) => {
                    // The difference and the percentage are the model's (`like_for_like`).
                    let (diff, percent) = pricing.like_for_like().unwrap_or((0.0, None));
                    let said = if diff == 0.0 {
                        "the detail is the same".to_string()
                    } else {
                        let pct = percent.map(|p| format!(" ({} %)", view::figure(p, 2))).unwrap_or_default();
                        format!("the detail is ${} {}{pct}", view::figure(diff.abs(), 2), if diff > 0.0 { "over" } else { "under" })
                    };
                    words(c, fonts, format!("Like for like, over the {n} with both: allowances ${}, detail ${}: {said}", view::figure(a, 2), view::figure(d, 2)), 12.5, Weight::Medium, theme::status_ink(status))
                }
            });
        });
        if !pricing.not_priced.is_empty() {
            let n: usize = pricing.not_priced.iter().map(|x| x.1).sum();
            // Counted as the Estimate tab counts them: "5 eaves", not "5 eave".
            let kinds: Vec<String> = pricing.not_priced.iter().map(|(k, n)| k.so_many(*n)).collect();
            t.spawn(Node { padding: UiRect::axes(px(16.0), px(9.0)), ..default() }).with_child(text(fonts, format!("Not priced at all: {n} that could be ({})", kinds.join(", ")), 11.5, Weight::Regular, theme::ink_faint()));
        }
    });
}

/// One discipline's systems: each one's runs by kind and size, and what is set on it.
fn systems(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, discipline: Discipline) {
    // The two groups that are not systems (on none, or on one that is not known) belong
    // to no discipline, so every discipline's tab lists them: they are somebody's.
    let mine: Vec<_> = snap.systems.iter().map(|s| &s.takeoff).filter(|t| t.discipline == discipline || t.path.is_empty()).collect();
    if mine.is_empty() {
        nothing(p, fonts, &format!("This job has no {} systems.", theme::discipline_name(discipline).to_lowercase()));
    }
    for t in mine {
        let selected = doc.selected.as_deref() == Some(t.path.as_str());
        let path = t.path.clone();
        p.spawn(theme::card(Node { flex_direction: FlexDirection::Column, overflow: Overflow::clip(), flex_shrink: 0.0, ..default() })).with_children(|c| {
            c.spawn((Node { align_items: AlignItems::Center, column_gap: px(9.0), padding: UiRect { left: px(16.0), right: px(16.0), top: px(12.0), bottom: px(11.0) }, ..default() }, BackgroundColor(if selected { theme::accent_wash() } else { Color::NONE })))
                .with_children(|h| {
                    swatch(h, if t.path.is_empty() { theme::status_ink(t.flag) } else { theme::system_colour(&t.classification) });
                    h.spawn(text(fonts, t.name.clone(), 14.0, Weight::Semibold, if t.path.is_empty() { theme::status_ink(t.flag) } else { theme::ink() }));
                    // What kind of system it is, unless its name already says so.
                    if !t.classification.eq_ignore_ascii_case(&t.name) {
                        h.spawn(text(fonts, t.classification.clone(), 12.0, Weight::Regular, theme::ink_faint()));
                    }
                    status_chip(h, fonts, t.flag);
                    h.spawn(Node { flex_grow: 1.0, ..default() });
                    h.spawn(text(fonts, format!("{} straight pieces", t.runs.members), 12.0, Weight::Regular, theme::ink_faint()));
                    h.spawn(text(fonts, total(&t.runs), 13.0, Weight::Semibold, if t.runs.members == 0 { theme::ink_faint() } else { theme::status_ink(t.runs.status) }));
                })
                .observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary && !path.is_empty() && !doc.field_in_the_way() {
                        doc.select(&path);
                    }
                });
            if !t.lines.is_empty() {
                header_row(c, fonts, &[("", 7.0, false), ("Run", 0.0, false), ("Size", 170.0, false), ("Pieces", 50.0, true), ("", 80.0, true), ("Length", 120.0, true)]);
                for line in &t.lines {
                    row(c, false, None, |r| {
                        cell(r, 7.0, false, |d| dot(d, line.size_status.max(line.length.status)));
                        cell(r, 0.0, false, |d| words(d, fonts, theme::kind_name(line.kind), 12.5, Weight::Medium, theme::ink()));
                        cell(r, 170.0, false, |d| {
                            words(d, fonts, line.size.clone(), 12.5, Weight::Regular, theme::status_ink(line.size_status));
                            status_chip(d, fonts, line.size_status);
                        });
                        cell(r, 50.0, true, |d| words(d, fonts, line.length.members.to_string(), 12.5, Weight::Regular, theme::ink_soft()));
                        cell(r, 80.0, true, |_| {});
                        cell(r, 120.0, true, |d| words(d, fonts, total(&line.length), 12.5, Weight::Medium, theme::status_ink(line.length.status)));
                    });
                }
            }
            for (kind, what, count, status) in &t.fittings {
                row(c, false, None, |r| {
                    cell(r, 7.0, false, |d| dot(d, *status));
                    cell(r, 0.0, false, |d| {
                        words(d, fonts, what.clone(), 12.5, Weight::Medium, theme::status_ink(*status));
                        status_chip(d, fonts, *status);
                    });
                    cell(r, 170.0, false, |d| words(d, fonts, kind.map(|k| k.title()).unwrap_or("Fitting"), 12.5, Weight::Regular, theme::ink_soft()));
                    cell(r, 50.0, true, |_| {});
                    cell(r, 80.0, true, |_| {});
                    cell(r, 120.0, true, |d| words(d, fonts, format!("{count} EA"), 12.5, Weight::Medium, theme::ink()));
                });
            }
            for (kind, what, count, status) in &t.placed {
                row(c, false, None, |r| {
                    cell(r, 7.0, false, |d| dot(d, *status));
                    cell(r, 0.0, false, |d| {
                        words(d, fonts, what.clone(), 12.5, Weight::Medium, theme::status_ink(*status));
                        status_chip(d, fonts, *status);
                    });
                    cell(r, 170.0, false, |d| words(d, fonts, theme::kind_name(*kind), 12.5, Weight::Regular, theme::ink_soft()));
                    cell(r, 50.0, true, |_| {});
                    cell(r, 80.0, true, |_| {});
                    cell(r, 120.0, true, |d| words(d, fonts, format!("{count} EA"), 12.5, Weight::Medium, theme::ink()));
                });
            }
        });
    }
}

/// The selected element's cost lines: each one's inputs, then quantity, waste and order.
fn cost_lines(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    let Some(el) = &snap.selected else { return };
    let costed: Vec<&view::Row> = el.rows.iter().filter(|r| r.label.contains(": ")).collect();
    if costed.is_empty() {
        return;
    }
    let mut names: Vec<&str> = Vec::new();
    for r in &costed {
        let name = r.label.split_once(": ").map(|x| x.1).unwrap_or("");
        if !names.contains(&name) {
            names.push(name);
        }
    }
    table(p, fonts, "Cost lines", format!("on {}", el.name), |t| {
        for name in names {
            t.spawn((Node { padding: UiRect::axes(px(16.0), px(8.0)), border: UiRect::vertical(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_child(text(fonts, name, 12.5, Weight::Semibold, theme::ink()));
            for r in costed.iter().filter(|r| r.label.split_once(": ").is_some_and(|x| x.1 == name)) {
                let what = r.label.split_once(": ").map(|x| x.0).unwrap_or("");
                row(t, false, None, |c| {
                    cell(c, 7.0, false, |d| dot(d, r.status));
                    cell(c, 110.0, false, |d| words(d, fonts, what, 12.5, if r.derived { Weight::Medium } else { Weight::Regular }, if r.derived { theme::ink() } else { theme::ink_soft() }));
                    cell(c, 120.0, true, |d| words(d, fonts, shown(r), 12.5, Weight::Medium, theme::status_ink(r.status)));
                    cell(c, 0.0, false, |d| {
                        status_chip(d, fonts, r.status);
                        words(d, fonts, if r.note.is_empty() { r.basis.clone() } else { format!("{}  ({})", r.basis, r.note) }, 11.5, Weight::Regular, theme::ink_faint());
                    });
                });
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sample house's tabs: Estimate 4 digits, Budget, Verify in field, Clashes, Layouts, Building, Roof, Mechanical, Electrical, Plumbing.
    fn sample() -> Vec<(usize, usize)> {
        vec![(8, 3), (6, 2), (15, 2), (7, 2), (7, 1), (8, 2), (4, 2), (10, 2), (10, 2), (8, 2)]
    }

    #[test]
    fn the_tabs_of_the_sample_house_wrap_onto_a_second_line_at_880_and_stand_on_one_in_a_wide_window() {
        assert_eq!(tab_lines(&sample(), 880.0, 1.0), 2, "ten tabs do not fit in 880");
        assert_eq!(tab_lines(&sample(), 2000.0, 1.0), 1);
        assert_eq!(tab_lines(&[], 880.0, 1.0), 0, "no tabs, no line");
        assert_eq!(tab_lines(&[(8, 3)], 880.0, 1.0), 1);
    }

    #[test]
    fn larger_lettering_wraps_the_tabs_onto_more_lines_and_none_is_ever_cut_off() {
        let mut last = 0;
        for scale in [1.0, 1.15, 1.3, 1.5] {
            let n = tab_lines(&sample(), 880.0, scale);
            assert!(n >= last && n >= 2, "scale {scale}: {n} lines after {last}");
            last = n;
        }
        // (Worked by hand: at the largest step the room is 880 / 1.5 - 24 = 562 units; the tabs come to 931, which lay in two lines of 473 and 452.)
        assert_eq!(last, 2, "at the largest lettering the row is still two lines");
        // A window only as wide as the least one still lays every tab on some line: a line is at least one tab.
        assert!(tab_lines(&sample(), 880.0, 1.5) <= sample().len());
    }
}
