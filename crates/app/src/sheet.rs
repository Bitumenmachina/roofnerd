//! The sheet: a second window on the same job, laid out as an estimator's sheet. A tab for
//! the roof, one for the building's walls and floors, and one for each discipline's
//! systems. Each is tables of what the world holds, every figure with its flag, and under
//! them the cost lines of whatever is selected, worked out step by step.
//!
//! Click a row and it is selected in the 3D view; pick something in the 3D view and its
//! row lights here. Nothing on the sheet is worked out by the sheet.

use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

use crate::model::{Doc, Entry, Snapshot, Tab, Tone, PRICED};
use crate::panels::{pretty, row as pick_row, tone_ink, total, Cameras, Scrolls};
use crate::theme::{self, rounded, swatch, text, Fonts, Weight};
use buildos_world::value::Status;
use buildos_world::{units, view, Discipline, Job, Kind};

/// How much of the sheet window its heading and its tabs take at the top, and its line
/// of status at the foot: what scrolls shows between them.
pub const HEAD_H: f32 = 102.0;
pub const FOOT_H: f32 = 42.0;
/// The room each side of a tab's word and count: little enough that the ten tabs of a whole house stand on one line in an 880 window (call 472,
/// point 3; `docs/VISUAL.md` G16). At larger lettering they still wrap: the fewer tabs G16 asks are the estimate window's own redesign (call 243).
pub const TAB_PAD: f32 = 4.0;

/// How many lines the estimate's tabs stand on in a window this wide (dots) at a lettering's scale: each tab is its padding, its name and its count
/// (`tabs` is each one's letters and the digits of its count), and the row wraps where the next would not fit (call 224, point 1). The
/// lettering scales everything with it, so the room is the window's width over the scale.
pub fn tab_lines(tabs: &[(usize, usize)], window: f32, scale: f32) -> usize {
    // A tab is its padding (`TAB_PAD` each side), the gap to its count (5), the gap to the next (1), and its words at 12 and its count at 11 in the type the program
    // uses (about 7.0 and 6.2 dots a letter and a digit).
    let room = (window / scale.max(0.1) - 24.0).max(1.0);
    let (mut lines, mut used) = (0usize, 0.0_f32);
    for (letters, digits) in tabs {
        let w = 2.0 * TAB_PAD + 6.0 + *letters as f32 * 7.0 + *digits as f32 * 6.2;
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

/// A list a button opens under it ("Priced as" and its assemblies): it is brought into view when it opens (call 490, point 1).
#[derive(Component)]
pub struct OpensInView;

/// A line a price list just priced, with the drawing of the sheet it stands on: it is brought into view (contract 490E, call 490 point 10).
#[derive(Component)]
pub struct JustPriced(u64);

/// How far the sheet scrolls to show a line, in its own dots: nothing where the line is whole in view; else as far as puts it under the
/// sheet's head with its division and its column names over it (`HEAD`).
pub fn line_shift(line: (f32, f32), sheet: (f32, f32)) -> f32 {
    const HEAD: f32 = 110.0;
    if line.0 >= sheet.0 && line.1 <= sheet.1 { 0.0 } else { line.0 - HEAD - sheet.0 }
}

/// The estimate window after a price list: on the Estimate, with the first line it priced in view once the sheet has been drawn and laid out.
pub fn priced_line_in_view(
    mut doc: ResMut<Doc>,
    snap: Res<Snapshot>,
    sheet: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform, &ScrollPosition), With<SheetScroll>>,
    lines: Query<(&JustPriced, &ComputedNode, &bevy::ui::UiGlobalTransform)>,
) {
    if doc.show_line.is_none() || snap.revision != doc.revision {
        return;
    }
    let Some((_, line, line_at)) = lines.iter().find(|(drawn, ..)| drawn.0 == snap.revision) else { return };
    let Ok((panel, at, scrolled)) = sheet.single() else { return };
    // Drawn and not laid out yet: asked again on the next frame.
    if panel.size.y <= 0.0 || line.size.y <= 0.0 {
        return;
    }
    let k = panel.inverse_scale_factor;
    let span = |node: &ComputedNode, place: &bevy::ui::UiGlobalTransform| ((place.translation.y - node.size.y / 2.0) * k, (place.translation.y + node.size.y / 2.0) * k);
    let by = line_shift(span(line, line_at), span(panel, at));
    if by != 0.0 {
        crate::panels::set_goal(1, (scrolled.0.y + by).max(0.0));
    }
    doc.show_line = None;
}

/// How far the sheet scrolls on for a list just opened, in the sheet's own dots: far enough that the list's foot is `ROOM` clear of the
/// sheet's foot, and never so far that the line it opened under (`HEAD` above the list's top) leaves the sheet's head. Nothing where the
/// list is already whole in view.
pub fn opened_shift(list: (f32, f32), sheet: (f32, f32)) -> f32 {
    const ROOM: f32 = 12.0;
    const HEAD: f32 = 40.0;
    let below = list.1 + ROOM - sheet.1;
    let spare = list.0 - HEAD - sheet.0;
    below.min(spare).max(0.0)
}

/// "Priced as" opens its list at the foot of the Estimate, and the list of a type's assemblies opens under that: each was below the window's
/// edge, half of it or all, and a person saw a button that did nothing (call 490, point 1; pricedcardw). When either opens, the sheet goes
/// on by `opened_shift` once the list has been laid out.
pub fn opened_list_in_view(
    doc: Res<Doc>,
    sheet: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform, &ScrollPosition), With<SheetScroll>>,
    lists: Query<(Entity, &ComputedNode, &bevy::ui::UiGlobalTransform), With<OpensInView>>,
    mut was: Local<(bool, Option<(Kind, Option<String>)>)>,
    mut owed: Local<bool>,
    mut seen: Local<Option<Entity>>,
    mut old: Local<Option<Entity>>,
) {
    let here = lists.single().ok();
    let now = (doc.pricing_groups, doc.pricing_group.clone());
    if now != *was {
        *owed = now.0 && (!was.0 || now.1.is_some());
        *was = now;
        // The list on the sheet before this change: the sheet is drawn again for the change, and the list to bring into view is the new
        // one. Measured on the old one (still standing in the frame of the click), the sheet did not move (pricedcardw, a second time).
        *old = *seen;
    }
    if !*owed {
        *seen = here.map(|(e, ..)| e);
        return;
    }
    let (Ok((panel, at, scrolled)), Some((entity, list, list_at))) = (sheet.single(), here) else { return };
    // Not drawn again yet, or drawn and not laid out yet: asked again on the next frame.
    if Some(entity) == *old || panel.size.y <= 0.0 || list.size.y <= 0.0 {
        return;
    }
    let k = panel.inverse_scale_factor;
    let span = |node: &ComputedNode, place: &bevy::ui::UiGlobalTransform| ((place.translation.y - node.size.y / 2.0) * k, (place.translation.y + node.size.y / 2.0) * k);
    let by = opened_shift(span(list, list_at), span(panel, at));
    if by > 0.0 {
        crate::panels::set_goal(1, scrolled.0.y + by);
    }
    *owed = false;
    *seen = Some(entity);
}

fn stat_card(p: &mut ChildSpawnerCommands, fonts: &Fonts, label: &str, value: String, unit: &str, status: Status, under: String) {
    p.spawn(theme::card(Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, flex_basis: px(0.0), padding: UiRect::axes(px(16.0), px(13.0)), row_gap: px(4.0), ..default() })).with_children(|c| {
        c.spawn(text(fonts, label.to_uppercase(), 11.0, Weight::Semibold, theme::ink_faint()));
        c.spawn(Node { align_items: AlignItems::Center, column_gap: px(5.0), flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|v| {
            theme::sure_mark(v, status);
            v.spawn(text(fonts, value, 23.0, Weight::Semibold, theme::figure_ink(status)));
            if !unit.is_empty() {
                v.spawn(text(fonts, unit, 12.0, Weight::Medium, theme::ink_soft()));
            }
        });
        c.spawn(text(fonts, under, 11.5, Weight::Regular, theme::ink_faint()));
    });
}

/// The first cell of a row that names a thing at length: what it is, on as many lines as
/// it needs, and a small word about it underneath. It takes the room that is left.
fn named(p: &mut ChildSpawnerCommands, fonts: &Fonts, what: String, ink: Color, about: String, about_ink: Color) {
    p.spawn(Node { flex_grow: 1.0, flex_basis: px(NAME_W), min_width: px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(5.0)), row_gap: px(1.0), overflow: Overflow::clip(), ..default() }).with_children(|c| {
        c.spawn(text(fonts, what, 12.5, Weight::Regular, ink));
        if !about.is_empty() {
            c.spawn(text(fonts, about, 11.0, Weight::Regular, about_ink));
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
        node.flex_basis = px(NAME_W);
        node.min_width = px(0.0);
        node.flex_wrap = FlexWrap::Wrap;
        node.padding = UiRect::vertical(px(3.0));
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
        _ if label.starts_with("Production rate") => "e.g. 40 SF/hr",
        _ if label.starts_with("Unit cost") => "e.g. 2.10",
        _ if label.starts_with("Stretch-out") => "e.g. 24 in",
        _ if label.starts_with("Division") => "1 to 16",
        _ if label.ends_with("percent") => "e.g. 10",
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

/// An empty value's word on this window starts with a capital, as "Not priced" and "Not entered" do (call 332, contract 299V4f point 5):
/// the model window's panels say "unknown" (piece V3's), this window "Unknown".
fn capital_empty(said: String) -> String {
    if said == "unknown" { "Unknown".to_string() } else { said }
}

/// A figure with its unit, as the panels write it (`panels::amount`), its empty value's word with a capital.
fn amount(value: Option<f64>, decimals: usize, unit: &str) -> String {
    capital_empty(crate::panels::amount(value, decimals, unit))
}

/// A row's value as the panels show it (`panels::shown`), its empty value's word with a capital.
fn shown(row: &view::Row) -> String {
    capital_empty(crate::panels::shown(row))
}

/// How many line items a total holds, said one way on every table of the Estimate tab (call 332, contract 299V4f points 1 and 2):
/// all priced, "3 line items"; none priced, "2 not priced"; some of each, "1 priced, 2 not"; none at all, nothing.
fn counted(priced: usize, waits: usize) -> String {
    match (priced, waits) {
        (0, 0) => String::new(),
        (n, 0) => view::so_many(n, "line item"),
        (0, w) => format!("{w} not priced"),
        (n, w) => format!("{n} priced, {w} not"),
    }
}

fn words(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) {
    p.spawn((text(fonts, s, size, weight, colour), TextLayout::no_wrap()));
}

/// Words that may be long: they take the room there is and go on to a next line, so that nothing is cut at a side (G15).
fn long(p: &mut ChildSpawnerCommands, fonts: &Fonts, s: impl Into<String>, size: f32, weight: Weight, colour: Color) {
    p.spawn(Node { min_width: px(0.0), max_width: percent(100.0), flex_shrink: 1.0, ..default() }).with_child(text(fonts, s, size, weight, colour));
}

/// What a total says of its dollars in doubt, Assumed and Unknown apart (call 565): "$19,868.90 of it Assumed", "$165.30 of it Unknown".
fn of_it_said(total: &view::MoneyTotal) -> Vec<(Status, String)> {
    [(Status::Assumed, total.assumed, "Assumed"), (Status::Unknown, total.unknown, "Unknown")].into_iter().filter(|x| x.1 != 0.0).map(|(sure, x, word)| (sure, format!("${} of it {word}", view::figure(x, 2)))).collect()
}

/// Those, one under the other at the cell's right, each behind its mark.
fn of_it(c: &mut ChildSpawnerCommands, fonts: &Fonts, notes: Vec<(Status, String)>) {
    c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, row_gap: px(2.0), min_width: px(0.0), max_width: percent(100.0), ..default() }).with_children(|col| {
        for (sure, note) in notes {
            marked(col, sure, |m| long(m, fonts, note, 11.5, Weight::Regular, theme::ink_soft()));
        }
    });
}

/// How sure what follows is: the model window's own mark before it (none for Known), and what follows in ink (G8).
fn marked(p: &mut ChildSpawnerCommands, status: Status, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(4.0), flex_shrink: 0.0, ..default() }).with_children(|c| {
        theme::sure_mark(c, status);
        build(c);
    });
}

/// A total in its column. One with no figure says why on as many lines as it takes: "no total, 1 of 3 missing" lost its head at the
/// column's left edge (contract 490E point 12).
fn summed(c: &mut ChildSpawnerCommands, fonts: &Fonts, sum: &view::Sum, size: f32, weight: Weight) {
    if sum.value.is_some() || sum.members == 0 {
        return figure(c, fonts, total(sum), size, weight, sum.status);
    }
    theme::sure_mark(c, sum.status);
    c.spawn(Node { min_width: px(0.0), flex_shrink: 1.0, padding: UiRect::vertical(px(4.0)), ..default() })
        .with_child((text(fonts, total(sum), size, weight, theme::figure_ink(sum.status)), TextLayout::justify(Justify::Right)));
}

/// How wide a column of figures is drawn: its own width, or what its longest figure on the page needs with the mark before it and the
/// box round it (contract 490E point 11: ".9374 bundle" was 4.9374 bundle with its head cut off). A letter's width is the typeface's, taken
/// a little over; `a_box_on_a_line_holds_its_whole_figure` holds it to the lettering as it is laid out.
fn column_for(least: f32, figures: impl IntoIterator<Item = String>) -> f32 {
    // The mark and the gap after it, and the box's padding and edge at both sides.
    const ROUND_IT: f32 = 10.0 + 7.0 + 2.0 * (7.0 + 1.0);
    figures.into_iter().map(|f| (lettered(&f) + ROUND_IT).ceil()).fold(least, f32::max)
}

/// How wide a figure is at the sheet's lettering, to within a letter.
fn lettered(figure: &str) -> f32 {
    let wide = |c: char| match c {
        '.' | ',' | ' ' | '/' | '\'' | 'i' | 'l' | 'j' | 't' | 'f' | 'r' | '(' | ')' => 0.4,
        'm' | 'w' | 'M' | 'W' => 0.95,
        c if c.is_ascii_uppercase() => 0.78,
        _ => 0.66,
    };
    figure.chars().map(wide).sum::<f32>() * 12.5
}

#[cfg(test)]
pub(crate) fn money_column_for_test(est: &view::Estimate) -> f32 {
    money_column(est)
}

/// How wide the three money columns of the line items are: 96, and wider where a line's amount with its mark needs it. (A line at
/// $442,800.00, Assumed, crowded its mark to a sliver: call 571.)
fn money_column(est: &view::Estimate) -> f32 {
    // The mark, the gap after it, and the cell's own room.
    const WITH_MARK: f32 = 10.0 + 7.0 + 8.0;
    let marked = est.lines.iter().filter(|l| !l.off && !l.under_allowance && !l.under_bid && l.amount.status != Status::Known);
    marked.filter_map(|l| l.amount.value).map(|x| (lettered(&view::money(x)) + WITH_MARK).ceil()).fold(96.0, f32::max)
}

/// A line's quantity, to the places it is priced at (`SheetLine::priced_places`): hours to two, as a time sheet has them.
fn quantity_said(l: &view::SheetLine) -> String {
    amount(l.priced.value, l.priced_places(2), &l.priced.unit)
}

/// A line's unit cost, or that it has none.
fn unit_cost_said(l: &view::SheetLine) -> (String, Status) {
    match l.unit_cost.as_ref().and_then(|v| v.value.map(|x| (x, v))) {
        Some((x, v)) => (format!("${}/{}", view::rate(x), v.unit.trim_start_matches("$/")), v.status),
        None => ("Not priced".to_string(), Status::Unknown),
    }
}

/// A figure with how sure it is before it.
fn figure(p: &mut ChildSpawnerCommands, fonts: &Fonts, said: impl Into<String>, size: f32, weight: Weight, status: Status) {
    marked(p, status, |c| words(c, fonts, said, size, weight, theme::figure_ink(status)));
}

/// A line under a table that is about something not Known: the mark, and the sentence in ink, wrapped.
fn flagged_line(t: &mut ChildSpawnerCommands, fonts: &Fonts, status: Status, said: String, weight: Weight) {
    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
        theme::sure_mark(u, status);
        u.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, said, 11.5, weight, theme::ink_soft()));
    });
}

/// What is in the price twice, or may be: each in the one sentence every view says it with (call 480 point 6).
fn twice_lines(t: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    for said in snap.pricing.as_ref().map(|p| p.counted_twice_said()).unwrap_or_default() {
        flagged_line(t, fonts, Status::Unknown, format!("{}.", theme::capital(&said)), Weight::Medium);
    }
}

/// The allowances in no total, what comes down or is there already, under the estimate's own heading (call 480 point 2).
fn allowances_out_lines(t: &mut ChildSpawnerCommands, fonts: &Fonts, est: &view::Estimate) {
    if est.allowances_out.is_empty() {
        return;
    }
    flagged_line(t, fonts, Status::Unknown, est.allowances_out_said(), Weight::Medium);
    for (_, _, said) in &est.allowances_out {
        t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_children(|u| long(u, fonts, format!("{}.", theme::capital(said)), 11.5, Weight::Regular, theme::ink_soft()));
    }
}

/// The mark column of a row whose figures each carry their own mark: it keeps the columns in line and says nothing twice.
fn no_mark(p: &mut ChildSpawnerCommands) {
    p.spawn(Node { width: px(MARK_W), flex_shrink: 0.0, ..default() });
}

const MARK_W: f32 = 10.0;

/// The least room a row's name is given before the figure columns after it go on to a second line (G15: a figure is never cut).
const NAME_W: f32 = 120.0;

fn mark(p: &mut ChildSpawnerCommands, colour: Color, word: &'static str) {
    p.spawn((rounded(Node { width: px(7.0), height: px(7.0), flex_shrink: 0.0, ..default() }, 4.0), BackgroundColor(colour), theme::Says(word)));
}

fn header_row(p: &mut ChildSpawnerCommands, fonts: &Fonts, columns: &[(&str, f32, bool)]) {
    p.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(8.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_children(|r| {
        for (label, width, right) in columns {
            // A heading longer than its column (a supplier's name) goes on to a next line.
            let side = if *right { Justify::Right } else { Justify::Left };
            cell(r, *width, *right, |c| {
                c.spawn(Node { min_width: px(0.0), flex_shrink: 1.0, ..default() }).with_child((text(fonts, label.to_uppercase(), 11.0, Weight::Semibold, theme::ink_faint()), TextLayout::justify(side)));
            });
        }
    });
}

fn row(p: &mut ChildSpawnerCommands, selected: bool, select: Option<String>, build: impl FnOnce(&mut ChildSpawnerCommands)) {
    row_of(p, selected, select, build);
}

/// A row, and which it is, for one the sheet has to find again.
fn row_of(p: &mut ChildSpawnerCommands, selected: bool, select: Option<String>, build: impl FnOnce(&mut ChildSpawnerCommands)) -> Entity {
    let mut e = p.spawn((
        Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(31.0), border: UiRect::bottom(px(1.0)), ..default() },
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
    e.id()
}

/// The model's sentence of what nothing is priced on, with "Priced as" beside it and the groups under it when it is open (call 374).
/// False where the model says nothing is unpriced.
fn unpriced_line(t: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) -> bool {
    let Some(said) = snap.pricing.as_ref().and_then(|p| view::not_priced_said(&p.not_priced)) else { return false };
    // The list of what is not priced has no total over it: "in no line and no total" (call 464, C).
    let mut said = said;
    if let Some(first) = said.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    // The sentence is the model's; beside it, "Priced as" opens what it counts by type and by kind (call 374).
    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, column_gap: px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
        // (The sentence is words and no control: it has no name on the map, as before call 374; call 332, point 7, counts on it.)
        r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, format!("{said}."), 11.5, Weight::Medium, theme::ink_soft()));
        if !snap.not_priced_groups.is_empty() {
            let mut e = theme::button(r, fonts, "Assembly", "", doc.pricing_groups);
            e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                if press.button == PointerButton::Primary {
                    doc.pricing_groups = !doc.pricing_groups;
                    doc.pricing_group = None;
                    doc.touch();
                }
            });
        }
    });
    if doc.pricing_groups {
        priced_as_groups(t, fonts, doc, snap);
    }
    true
}

/// What nothing is priced on, by type and by kind (call 374): a group opened lists the assemblies that go on its kind, and one
/// picked is the rule (`editing::type_priced_as`, `editing::kind_priced_as`), said in the model's sentences. A group that
/// already has a rule offers it alone: nothing priced moves from a list of what is not priced. A group no rule can price has
/// no control.
fn priced_as_groups(t: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    t.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect { left: px(29.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, row_gap: px(1.0), ..default() }, OpensInView)).with_children(|c| {
        for g in &snap.not_priced_groups {
            let shown = match &g.type_name {
                Some(name) => format!("{}, {name}", g.kind.so_many(g.count)),
                None => g.kind.so_many(g.count),
            };
            let open = doc.pricing_group.as_ref() == Some(&(g.kind, g.type_path.clone()));
            if !g.can_rule {
                c.spawn(Node { padding: UiRect::axes(px(6.0), px(3.0)), min_height: px(24.0), align_items: AlignItems::Center, ..default() }).with_child(text(fonts, shown, 12.0, Weight::Regular, theme::ink_faint()));
                continue;
            }
            let by = (g.kind, g.type_path.clone());
            pick_row(c, open, shown.clone(), move |doc| {
                doc.pricing_group = if doc.pricing_group.as_ref() == Some(&by) { None } else { Some(by.clone()) };
                doc.touch();
            }, |r| {
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, shown.clone(), 12.0, if open { Weight::Semibold } else { Weight::Regular }, theme::ink()));
                if let Some(rule) = g.rule.as_ref().filter(|_| !open) {
                    r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, format!("Assembly: {rule}"), 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                }
            });
            if !open {
                continue;
            }
            let mut goes: Vec<&String> = snap.assemblies.iter().filter(|a| a.1.contains(&g.kind)).map(|a| &a.0).collect();
            goes.sort();
            let choices: Vec<String> = match &g.rule {
                Some(rule) => vec![rule.clone()],
                None => goes.into_iter().cloned().collect(),
            };
            if choices.is_empty() {
                c.spawn(Node { padding: UiRect { left: px(20.0), top: px(2.0), bottom: px(4.0), ..default() }, ..default() }).with_child(text(fonts, "No assembly goes on these.", 11.5, Weight::Regular, theme::ink_faint()));
            }
            for assembly in choices {
                let (kind, path, pick) = (g.kind, g.type_path.clone(), assembly.clone());
                let lines = snap.assemblies.iter().find(|a| a.0 == assembly).map(|a| a.2);
                c.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect { left: px(20.0), ..default() }, ..default() }).with_children(|i| {
                    pick_row(i, false, format!("Assembly {assembly}"), move |doc| {
                        let before = view::estimate(&mut doc.job);
                        let done = match &path {
                            Some(p) => buildos_world::editing::type_priced_as(&mut doc.job, p, Some(&pick)),
                            None => buildos_world::editing::kind_priced_as(&mut doc.job, kind, Some(&pick)),
                        };
                        match done {
                            Ok(done) => {
                                doc.job.derive();
                                let bare = added_bare_said(&before, &mut doc.job);
                                doc.edit("priced by a rule");
                                doc.pricing_group = None;
                                if view::not_priced_groups(&mut doc.job).is_empty() {
                                    doc.pricing_groups = false;
                                }
                                let tone = if done.left.is_empty() && done.took.is_empty() { Tone::Done } else { Tone::Warned };
                                doc.say(tone, done.said().into_iter().chain(bare).collect::<Vec<_>>().join("\n"));
                            }
                            Err(why) => crate::tools::cant(doc, "price it as that", why),
                        }
                        doc.redraw();
                    }, |r| {
                        // The assembly's name alone, as an item's panel lists them under its "Priced as" (call 376, P15).
                        r.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, assembly.clone(), 12.0, Weight::Regular, theme::ink()));
                        // And its count of line items at its right, as the card of a tool lists them (call 378 point 4).
                        if let Some(n) = lines {
                            r.spawn(Node { flex_shrink: 0.0, ..default() }).with_child((text(fonts, view::so_many(n, "line item"), 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                        }
                    });
                });
            }
        }
    });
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

/// A tab of the estimate window: which page, its word, and how many it holds.
type Page = (Tab, String, usize);

/// The estimate window's pages: the four on the row, and the ones under its "More" tab (call 487, point 5). A page with nothing on it is not
/// offered, but for the one that is shown, Alternates, and the Estimate while something is not priced. Where the file is a copy sent to a party,
/// that party's own page is first under More.
fn pages(doc: &Doc, snap: &Snapshot) -> (Vec<Page>, Vec<Page>) {
    // The estimate first: it is what the job is for. Then what is to verify and what clashes.
    // (An allowance carried in the price is on the estimate too: a job priced only by allowances had no Estimate tab, and so nowhere to read
    // its price. Call 114.)
    let row = vec![
        (Tab::Estimate, "Estimate".to_string(), snap.estimate.as_ref().map(|e| e.lines.len() + e.allowance_on.len()).unwrap_or(0)),
        // The budget: the job priced from its allowances and from its lines, compared.
        (Tab::Money, "Budget".to_string(), snap.pricing.as_ref().map(|p| p.elements.len()).unwrap_or(0)),
        (Tab::Verify, "VIF list".to_string(), snap.verify.questions.len()),
        // The count is of what is in the same space, the same count the model window's Clashes switch gives (J19-20: one said 87 and the other
        // 21, with nothing to say that 66 of the 87 were holes to cut, which the tab lists apart).
        (Tab::Clashes, "Clashes".to_string(), snap.clashes.as_ref().and_then(|c| c.as_ref().ok()).map(|c| c.in_the_same_space().len()).unwrap_or(0)),
    ];
    // Alternates: this job beside others of it. Always offered, with how many are set. Then the takeoff, by what was taken off.
    let mut rest = vec![
        (Tab::Layouts, "Alternates".to_string(), doc.beside.len()),
        // What is set down is listed under Takeoff too (call 197, point 10): a job with only things set down has the page.
        (Tab::Building, "Takeoff".to_string(), snap.fabric.len() + snap.storeys.iter().map(|s| s.set_down.count()).sum::<usize>()),
        (Tab::Roof, "Roof".to_string(), snap.planes.len()),
    ];
    for d in [Discipline::Mechanical, Discipline::Electrical, Discipline::Plumbing] {
        rest.push((Tab::Of(d), theme::discipline_name(d).to_string(), snap.counts.iter().find(|c| c.0 == d).map(|c| c.1).unwrap_or(0)));
    }
    let unpriced = snap.pricing.as_ref().is_some_and(|p| p.not_priced.iter().any(|(_, n)| *n > 0));
    let offered = |(tab, _, count): &Page| *count > 0 || doc.tab == *tab || *tab == Tab::Layouts || (*tab == Tab::Estimate && unpriced);
    let row: Vec<Page> = row.into_iter().filter(|p| offered(p)).collect();
    let mut rest: Vec<Page> = rest.into_iter().filter(|p| offered(p)).collect();
    if let Some(own) = own_page(&doc.job) {
        if let Some(at) = rest.iter().position(|p| p.0 == own && p.2 > 0) {
            let mine = rest.remove(at);
            rest.insert(0, mine);
        }
    }
    (row, rest)
}

/// The page of the trade a copy of the job was sent to, by the words that say whom it is for.
fn own_page(job: &Job) -> Option<Tab> {
    let party = buildos_world::copyback::copied_from(job).ok().flatten()?.party;
    let low = party.to_lowercase();
    let starts = |stem: &str| low.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(stem));
    if starts("plumb") || starts("pipefit") {
        Some(Tab::Of(Discipline::Plumbing))
    } else if starts("hvac") || starts("heating") || starts("mechanical") {
        Some(Tab::Of(Discipline::Mechanical))
    } else if starts("electric") {
        Some(Tab::Of(Discipline::Electrical))
    } else if starts("roof") {
        Some(Tab::Roof)
    } else {
        buildos_world::copyback::division_of_words(&party).map(|_| Tab::Building)
    }
}

/// The pages reached through "More" while its list is shut, each with what opens it: the map's `way` rows. Each is called "sheet" and its name,
/// so that it is not taken for the model window's tool of the same name.
pub fn ways(doc: &Doc, snap: &Snapshot) -> Vec<(String, String)> {
    if doc.second.mode != crate::second::Mode::Estimate || doc.sheet_more {
        return Vec::new();
    }
    pages(doc, snap).1.into_iter().map(|p| (format!("sheet {}", p.1), "More".to_string())).collect()
}

/// Go to a page: it shows all of itself, and the list of pages is shut.
fn go(doc: &mut Doc, tab: Tab) {
    if doc.tab != tab || doc.not_priced_list || doc.sheet_more {
        doc.tab = tab;
        // A tab shows all of its page: the list of what is not priced is put away.
        doc.not_priced_list = false;
        doc.sheet_more = false;
        doc.touch();
    }
}

/// One tab, or one row of the list under "More".
fn tab_at<'a>(p: &'a mut ChildSpawnerCommands, fonts: &Fonts, said: &str, count: Option<usize>, name: &str, on: bool) -> EntityCommands<'a> {
    let mut e = p.spawn((rounded(Node { padding: UiRect::axes(px(TAB_PAD), px(6.0)), column_gap: px(5.0), align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }, 8.0), BackgroundColor(if on { theme::accent_wash() } else { Color::NONE }), theme::named(name)));
    e.with_children(|t| {
        t.spawn((text(fonts, said, 12.0, Weight::Medium, if on { theme::accent() } else { theme::ink_soft() }), TextLayout::no_wrap()));
        if let Some(count) = count {
            t.spawn((text(fonts, count.to_string(), 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
        }
    });
    e
}

/// The row of tabs: four pages and "More", which opens to the rest. While a page under More is shown its name stands on the fifth tab after
/// "More:", and a caret beside it opens the list. While no line is priced yet (a first takeoff) the Takeoff is named there too, one press away.
fn tab_row(tabs: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let (row, rest) = pages(doc, snap);
    let shown = rest.iter().find(|p| p.0 == doc.tab).cloned();
    let priced = snap.estimate.as_ref().is_some_and(|e| !e.allowance_on.is_empty() || e.lines.iter().any(|l| !l.off && l.amount.value.is_some()));
    let named = shown.clone().or_else(|| rest.iter().find(|p| p.0 == Tab::Building && p.2 > 0 && !priced).cloned());
    // What the row will hold, for the map to say how many lines it should stand on. The caret takes the room of two letters.
    let mut held: Vec<(usize, usize)> = row.iter().map(|p| (p.1.chars().count(), p.2.to_string().len())).collect();
    held.push(match &named {
        // "More: " and the caret take the room of about nine letters.
        Some(p) => (p.1.chars().count() + 9, p.2.to_string().len()),
        None => (6, 0),
    });
    let at = tabs.target_entity();
    tabs.commands_mut().entity(at).insert(TabRow(held));
    for (tab, name, count) in row {
        tab_at(tabs, fonts, &name, Some(count), &name, doc.tab == tab).observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
            if press.button == PointerButton::Primary {
                go(&mut doc, tab);
            }
        });
    }
    let open = |press: On<PointerClick>, mut doc: ResMut<Doc>| {
        if press.button == PointerButton::Primary {
            doc.sheet_more = !doc.sheet_more;
            doc.touch();
        }
    };
    // The name and the caret are one tab: the wash of a chosen tab lies under both.
    let wash = if shown.is_some() { theme::accent_wash() } else { Color::NONE };
    let on = shown.is_some();
    tabs.spawn((rounded(Node { align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }, 8.0), BackgroundColor(wash))).with_children(|fifth| {
        match &named {
            Some((tab, name, count)) => {
                let tab = *tab;
                let mut page = tab_at(fifth, fonts, "More:", None, name, on);
                page.insert(BackgroundColor(Color::NONE)).with_children(|t| {
                    t.spawn((text(fonts, name.clone(), 12.0, Weight::Medium, if on { theme::accent() } else { theme::ink_soft() }), TextLayout::no_wrap()));
                    t.spawn((text(fonts, count.to_string(), 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                });
                page.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary {
                        go(&mut doc, tab);
                    }
                });
                fifth.spawn((Node { min_width: px(22.0), min_height: px(26.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, flex_shrink: 0.0, ..default() }, theme::named("More"))).with_children(|c| crate::clusters::caret(c, false, if on { theme::accent() } else { theme::ink_soft() })).observe(open);
            }
            None => {
                let mut b = tab_at(fifth, fonts, "More", None, "More", doc.sheet_more);
                b.with_children(|c| crate::clusters::caret(c, false, theme::ink_soft()));
                b.observe(open);
            }
        }
        if doc.sheet_more {
            fifth.spawn((theme::card(Node { position_type: PositionType::Absolute, top: px(32.0), right: px(0.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Stretch, row_gap: px(2.0), padding: UiRect::all(px(6.0)), min_width: px(170.0), ..default() }), theme::card_shadow(), GlobalZIndex(20), theme::named("More list")))
                // Solid, as a table is: nothing of the page shows through the rows.
                .insert(BackgroundColor(Color::WHITE)).with_children(|list| {
                for (tab, name, count) in rest.clone() {
                    tab_at(list, fonts, &name, Some(count), &name, doc.tab == tab).observe(move |mut press: On<PointerClick>, mut doc: ResMut<Doc>| {
                        press.propagate(false);
                        if press.button == PointerButton::Primary {
                            go(&mut doc, tab);
                        }
                    });
                }
            });
        }
    });
}

/// Draw the sheet again whenever the snapshot has changed.
#[allow(clippy::too_many_arguments)]
pub fn rebuild(mut commands: Commands, mut doc: ResMut<Doc>, snap: Res<Snapshot>, fonts: Res<Fonts>, cameras: Res<Cameras>, scrolls: Res<Scrolls>, old: Query<Entity, With<SheetUi>>, mut drawn: Local<u64>) {
    if *drawn == snap.revision {
        return;
    }
    *drawn = snap.revision;
    for e in &old {
        commands.entity(e).despawn();
    }
    // How many things have nothing priced on them in each job compared: the model's count, the one the top bar gives.
    let bare: Vec<usize> = if doc.tab == Tab::Layouts && !doc.beside.is_empty() {
        let doc = doc.bypass_change_detection();
        std::iter::once(&mut doc.job).chain(doc.beside.iter_mut().map(|b| &mut b.job)).map(|job| view::pricing(job).not_priced.iter().map(|x| x.1).sum()).collect()
    } else {
        Vec::new()
    };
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
        root.spawn((TabRow(Vec::new()), Node { flex_shrink: 0.0, flex_wrap: FlexWrap::Wrap, padding: UiRect::axes(px(12.0), px(8.0)), column_gap: px(1.0), row_gap: px(2.0), ..default() }, BackgroundColor(Color::NONE))).with_children(|tabs| tab_row(tabs, fonts, &doc, &snap));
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
                Tab::Building => {
                    building(body, fonts, &doc, &snap);
                    beyond_the_levels(body, fonts, &snap);
                }
                Tab::Of(discipline) => systems(body, fonts, &doc, &snap, discipline),
                Tab::Money => money(body, fonts, &doc, &snap),
                Tab::Estimate => estimate(body, fonts, &doc, &snap),
                Tab::Clashes => clashes(body, fonts, &doc, &snap),
                Tab::Verify => verify(body, fonts, &doc, &snap),
                Tab::Layouts => layouts(body, fonts, &doc, &snap, &bare),
            }
            notes(body, fonts, &doc, &snap);
            cost_lines(body, fonts, &snap);
        });
        price_foot(root, fonts, &doc, &snap);
        foot(root, fonts, &doc);
    });
}

/// How tall the line of the price at the foot of the recap is, in units, with the gap over it.
const PRICE_FOOT_H: f32 = 32.0;
const PRICE_FOOT_GAP: f32 = 4.0;

/// The recap's own Price line, and the line that stands for it at the foot of the sheet while it is out of sight below (contract 498S, point 4).
#[derive(Component)]
pub struct PriceRow;
#[derive(Component)]
pub struct PriceFoot;

/// The price at the foot of the recap: on a low window, or at a large lettering, the recap ended at Overhead and the price was a scroll away. It is a
/// strip of its own under what scrolls, never over it, and says the recap's own words and figure. `price_foot_shown` shows it.
fn price_foot(root: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let Some(est) = snap.estimate.as_ref().filter(|e| doc.tab == Tab::Estimate && !(e.lines.is_empty() && e.allowance_on.is_empty())) else { return };
    let (said, status) = price_said(est, true);
    let node = Node { height: px(0.0), flex_shrink: 0.0, margin: UiRect::horizontal(px(18.0)), padding: UiRect::horizontal(px(17.0)), align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, column_gap: px(12.0), overflow: Overflow::clip(), ..default() };
    root.spawn((rounded(node, theme::BUTTON_RADIUS + 2.0), BackgroundColor(theme::control()), Visibility::Hidden, PriceFoot)).with_children(|r| {
        words(r, fonts, price_label(est, snap), 12.5, Weight::Semibold, theme::ink());
        r.spawn(Node { align_items: AlignItems::Center, flex_shrink: 0.0, ..default() }).with_children(|c| figure(c, fonts, said, 13.5, Weight::Semibold, status));
    });
}

/// Whether the line at the foot is wanted: the recap's own ends below what is seen of the sheet with nothing at its foot. `row` is the bottom of the
/// recap's Price line, `seen` the bottom of the sheet as it stands, `shown` whether the line stands now (all in units). Asked of the sheet as it is
/// without the line, so that showing it cannot change the answer, and the price is not written twice where the recap's own has room.
pub fn price_foot_wanted(row: f32, seen: f32, shown: bool) -> bool {
    let without = if shown { seen + PRICE_FOOT_H + PRICE_FOOT_GAP } else { seen };
    row > without + 0.5
}

/// Shows the price at the foot of the sheet while the recap's own is below it, and puts it away (no height, and not seen) when that comes into view.
pub fn price_foot_shown(
    sheet: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform), With<SheetScroll>>,
    rows: Query<(&ComputedNode, &bevy::ui::UiGlobalTransform), With<PriceRow>>,
    mut feet: Query<(&mut Node, &mut Visibility), With<PriceFoot>>,
) {
    let (Ok((body, body_at)), Ok((row, row_at)), Ok((mut foot, mut seen))) = (sheet.single(), rows.single(), feet.single_mut()) else { return };
    if body.size.y <= 0.0 || row.size.y <= 0.0 {
        return;
    }
    let end = |node: &ComputedNode, at: &bevy::ui::UiGlobalTransform| (at.translation.y + node.size.y / 2.0) * node.inverse_scale_factor;
    let shown = *seen != Visibility::Hidden;
    let want = price_foot_wanted(end(row, row_at), end(body, body_at), shown);
    if want != shown {
        *seen = if want { Visibility::Inherited } else { Visibility::Hidden };
        foot.height = px(if want { PRICE_FOOT_H } else { 0.0 });
        foot.margin.top = px(if want { PRICE_FOOT_GAP } else { 0.0 });
    }
}

/// The last thing that happened, along the foot of the window. It cannot push the sheet wider than its window.
pub fn foot(root: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc) {
    // The last thing that happened. It cannot push the sheet wider than its window.
    // Written as the model window writes it, with its first letter a capital.
    let first = crate::panels::bar_message(doc);
    let height = Node { min_height: px(28.0), flex_shrink: 0.0, margin: UiRect { left: px(theme::GAP), right: px(theme::GAP), top: px(4.0), bottom: px(theme::GAP) }, ..default() };
    // With nothing to say there is no box and no dot, only the room it takes, so that nothing above it moves when a message comes (call 472).
    if first.is_empty() {
        root.spawn(height);
        return;
    }
    let rest = crate::panels::said_split(&doc.message).1;
    let (tone_dot, ink) = tone_ink(doc.tone);
    root.spawn((rounded(Node { padding: UiRect::axes(px(14.0), px(2.0)), align_items: AlignItems::Center, column_gap: px(9.0), border: UiRect::all(px(1.0)), overflow: Overflow::clip(), ..height }, theme::BUTTON_RADIUS + 6.0), BackgroundColor(theme::panel()), BorderColor::all(theme::hairline()), theme::card_shadow())).with_children(|bar| {
        bar.spawn((rounded(Node { width: px(7.0), height: px(7.0), flex_shrink: 0.0, ..default() }, 4.0), BackgroundColor(tone_dot)));
        bar.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0), flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), overflow: Overflow::clip(), ..default() }).with_children(|m| {
            long(m, fonts, first, 12.0, Weight::Regular, ink);
            if doc.glass.foot_open {
                for line in &rest {
                    long(m, fonts, line.clone(), 12.0, Weight::Regular, theme::ink());
                }
            }
        });
        // What the line does not hold is opened here, where it is read (contract 490S point 4).
        if !rest.is_empty() {
            let word = if doc.glass.foot_open { "Less" } else { "More" };
            let mut e = theme::button(bar, fonts, word, "", false);
            e.insert(theme::Named { name: format!("Message {word}"), scrolls: false });
            crate::panels::on_click(&mut e, |doc| {
                doc.glass.foot_open = !doc.glass.foot_open;
                doc.touch();
            });
        }
    });
}

fn roof_summary(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    let Some(totals) = &snap.totals else { return };
    let squares = view::in_squares(&totals.surface);
    let card = |r: &mut ChildSpawnerCommands, label: &str, sum: &view::Sum, under: &str| match (sum.value, sum.members) {
        (_, 0) => stat_card(r, fonts, label, "none".into(), "", Status::Unknown, "the roof has no planes".into()),
        (Some(x), _) => stat_card(r, fonts, label, view::figure_shown(x, 2), sum.unit, sum.status, under.into()),
        (None, n) if sum.missing.is_empty() => stat_card(r, fonts, label, "Unknown".into(), "", Status::Unknown, format!("too small to say in {} ({n} planes)", sum.unit)),
        (None, n) => stat_card(r, fonts, label, "no total".into(), "", Status::Unknown, format!("{} of {n} Unknown", sum.missing.len())),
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
                figure(k, fonts, total(sum), 14.5, Weight::Semibold, sum.status);
            });
        }
    });
}

/// One line of Open items: the items that share one reason (call 487, point 4), by their places in the list.
struct Fold {
    key: String,
    said: String,
    status: Status,
    items: Vec<usize>,
}

/// A reason this long or longer is cut to one line, with the rest one step away.
const LONG_REASON: usize = 70;

/// The open items folded: those with no price are one line, and then those of one reason are one line. Not priced comes first, then what is
/// unknown (the most first), then the rest as they were.
fn folds(notes: &[(Status, String, String)]) -> Vec<Fold> {
    let mut all: Vec<Fold> = Vec::new();
    for (at, (status, _, why)) in notes.iter().enumerate() {
        let key = if why.contains("has no price") { "price".to_string() } else { format!("{status:?} {why}") };
        match all.iter_mut().find(|f| f.key == key) {
            Some(f) => f.items.push(at),
            None => all.push(Fold { key, said: String::new(), status: *status, items: vec![at] }),
        }
    }
    for f in &mut all {
        let n = f.items.len();
        f.said = if f.key == "price" && n > 1 {
            let lines = f.items.iter().all(|i| notes[*i].1.starts_with("Extension:"));
            // In the price bar's words (contract 490E, call 490 point 9).
            if lines { view::no_price_said(n) } else { format!("{n} not priced") }
        } else if n > 1 {
            // The first item and how many stand with it, as the list has said it (the reason goes under).
            format!("{}, and {} more", notes[f.items[0]].1, n - 1)
        } else {
            notes[f.items[0]].1.clone()
        };
    }
    all.sort_by_key(|f| (f.key != "price", f.status != Status::Unknown, if f.status == Status::Unknown { usize::MAX - f.items.len() } else { 0 }));
    all
}

/// The one line of Open items for all that the price leaves out.
const LEFT_OUT: &str = "lines left out";

/// What is not yet Known, for both windows: first the lines the price leaves out, by name and with why (how many of them it gives: the
/// model's list, `Estimate::lines_left_out`, contract 495N), then what the job's things rest on.
pub(crate) fn open_items(snap: &Snapshot) -> (Vec<(Status, String, String)>, usize) {
    let mut all: Vec<(Status, String, String)> = snap.estimate.iter().flat_map(|e| e.lines_left_out()).map(|(l, why)| (Status::Unknown, format!("{} on {}", l.description, l.element), why.to_string())).collect();
    let lines = all.len();
    all.extend(snap.notes.iter().cloned());
    (all, lines)
}

/// Those folded: the lines left out are one line, in the price's own words, and the rest as `folds` has them.
fn open_folds(snap: &Snapshot, items: &[(Status, String, String)], lines: usize) -> Vec<Fold> {
    let mut rest = folds(&items[lines..]);
    for f in &mut rest {
        f.items.iter_mut().for_each(|i| *i += lines);
        // A line in no total (off, or under an allowance) can want a price too: the price does not wait for it, and it is not in its count.
        if f.key == "price" && f.items.len() > 1 && snap.estimate.as_ref().is_some_and(|e| !e.lines.is_empty()) {
            f.said = format!("{} in no total and not priced", f.items.len());
        }
    }
    let said = snap.estimate.as_ref().and_then(|e| e.lines_left_out_said());
    said.map(|said| Fold { key: LEFT_OUT.to_string(), said, status: Status::Unknown, items: (0..lines).collect() }).into_iter().chain(rest).collect()
}

/// Whether a line of Open items opens to anything.
fn opens(f: &Fold, notes: &[(Status, String, String)]) -> bool {
    f.key == LEFT_OUT || f.items.len() > 1 || notes[f.items[0]].2.chars().count() > LONG_REASON
}

/// What in this job is not yet Known, and what each rests on: a reason once, with how many it is the reason of.
fn notes(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let (items, lines) = open_items(snap);
    if items.is_empty() {
        return;
    }
    let all = open_folds(snap, &items, lines);
    // No more than two unknown marks stand in the card with everything shut (VISUAL.md G12): the rest of the unknown are one line that opens.
    let unknown = all.iter().filter(|f| f.status == Status::Unknown).count();
    let (mut shown, mut more): (Vec<&Fold>, Vec<&Fold>) = (Vec::new(), Vec::new());
    let mut seen = 0;
    for f in &all {
        if f.status == Status::Unknown {
            seen += 1;
            if unknown > 2 && seen > 1 {
                more.push(f);
                continue;
            }
        }
        shown.push(f);
    }
    table(p, fonts, "Open items", format!("{}", items.len()), |t| {
        let after = shown.iter().position(|f| f.status != Status::Unknown).unwrap_or(shown.len());
        for f in &shown[..after] {
            fold_row(t, fonts, doc, &items, f);
        }
        if !more.is_empty() {
            let unknown: usize = more.iter().map(|f| f.items.len()).sum();
            let open = doc.open_folds.contains("more");
            line_of(t, fonts, Status::Unknown, format!("{unknown} more unknown"), String::new(), Some(("more".to_string(), open)), 16.0);
            if open {
                for f in &more {
                    fold_row(t, fonts, doc, &items, f);
                }
            }
        }
        for f in &shown[after..] {
            fold_row(t, fonts, doc, &items, f);
        }
    });
}

/// A line of Open items, and under it, when it is open, each reason once with the items it is the reason of.
fn fold_row(t: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, notes: &[(Status, String, String)], f: &Fold) {
    let opens = opens(f, notes);
    let open = opens && doc.open_folds.contains(&f.key);
    let toggle = opens.then(|| (f.key.clone(), open));
    // While it is shut a line says its reason under it: the whole of a short one, the start of a long one. The items with no price have a
    // reason each, so their line says none.
    let under = if open || f.key == LEFT_OUT || (f.key == "price" && f.items.len() > 1) { String::new() } else { crate::panels::one_line(&notes[f.items[0]].2, LONG_REASON) };
    line_of(t, fonts, f.status, f.said.clone(), under, toggle, 16.0);
    if !open {
        return;
    }
    let mut whys: Vec<&str> = Vec::new();
    for i in &f.items {
        let why = notes[*i].2.as_str();
        if !whys.contains(&why) {
            whys.push(why);
        }
    }
    for why in whys {
        t.spawn(Node { padding: UiRect { left: px(32.0), right: px(16.0), top: px(6.0), bottom: px(2.0) }, ..default() }).with_child(text(fonts, why, 11.5, Weight::Regular, theme::ink_faint()));
        if f.key == LEFT_OUT || f.items.len() > 1 {
            for i in f.items.iter().filter(|i| notes[**i].2 == why) {
                let (status, what, _) = &notes[*i];
                line_of(t, fonts, *status, what.clone(), String::new(), None, 32.0);
            }
        }
    }
}

/// One line with its mark; where it opens, a caret, and a press that opens and shuts it.
fn line_of(t: &mut ChildSpawnerCommands, fonts: &Fonts, status: Status, said: String, under: String, toggle: Option<(String, bool)>, left: f32) {
    let mut row = t.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect { left: px(left), right: px(16.0), top: px(7.0), bottom: px(7.0) }, row_gap: px(2.0), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule())));
    row.with_children(|r| {
        r.spawn(Node { align_items: AlignItems::Center, column_gap: px(9.0), ..default() }).with_children(|top| {
            theme::sure_mark(top, status);
            long(top, fonts, said.clone(), 12.5, Weight::Medium, theme::ink());
            if let Some((_, open)) = &toggle {
                crate::clusters::caret(top, *open, theme::ink_soft());
            }
        });
        if !under.is_empty() {
            r.spawn(Node { padding: UiRect::left(px(16.0)), ..default() }).with_child(text(fonts, under, 11.5, Weight::Regular, theme::ink_faint()));
        }
    });
    if let Some((key, _)) = toggle {
        row.insert(theme::Named { name: format!("Open items: {said}"), scrolls: true });
        row.observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
            if press.button == PointerButton::Primary {
                if !doc.open_folds.remove(&key) {
                    doc.open_folds.insert(key.clone());
                }
                doc.touch();
            }
        });
    }
}

fn planes(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    if snap.planes.is_empty() {
        return;
    }
    table(p, fonts, "Planes", format!("{}", snap.planes.len()), |t| {
        header_row(t, fonts, &[("", MARK_W, false), ("Plane", 0.0, false), ("Pitch", 80.0, true), ("Surface", 120.0, true), ("Roofing", 250.0, false)]);
        for plane in &snap.planes {
            let selected = doc.selected.as_deref() == Some(plane.path.as_str());
            row(t, selected, Some(plane.path.clone()), |r| {
                no_mark(r);
                cell(r, 0.0, false, |c| {
                    long(c, fonts, plane.name.clone(), 12.5, Weight::Medium, theme::ink());
                });
                cell(r, 80.0, true, |c| match plane.pitch {
                    Some(x) => figure(c, fonts, theme::pitch_text(x), 12.5, Weight::Regular, plane.pitch_status),
                    None => figure(c, fonts, "Unknown", 12.5, Weight::Regular, Status::Unknown),
                });
                cell(r, 120.0, true, |c| figure(c, fonts, amount(plane.area, 2, "SF"), 12.5, Weight::Medium, plane.area_status));
                cell(r, 250.0, false, |c| match &plane.condition {
                    Some(name) => {
                        let colour = if name.to_lowercase().contains("copper") { theme::roof_copper() } else { theme::roof_other() };
                        c.spawn((rounded(Node { width: px(10.0), height: px(10.0), flex_shrink: 0.0, ..default() }, 3.0), BackgroundColor(colour)));
                        long(c, fonts, name.clone(), 12.5, Weight::Regular, theme::ink());
                    }
                    // No condition on the plane: what is priced on it still names its
                    // roofing (the same reading the model is dressed from).
                    None => match snap.dress.roofs.get(&plane.path) {
                        Some(said) => {
                            let name = said.what.said();
                            long(c, fonts, theme::capital(name), 12.5, Weight::Regular, theme::ink());
                        }
                        // An allowance the price carries on the plane is what it is priced by: said with its amount and its mark, never
                        // "Not priced" (call 549).
                        None => match snap.estimate.as_ref().and_then(|e| e.allowance_on.iter().find(|a| a.0 == plane.path)) {
                            Some((_, _, d)) => {
                                let (sum, status) = dollars(Some(d));
                                figure(c, fonts, format!("Allowance {sum}"), 12.5, Weight::Regular, status);
                            }
                            None => words(c, fonts, "Not priced", 12.5, Weight::Regular, theme::ink_faint()),
                        },
                    },
                });
            });
        }
        if let Some(totals) = &snap.totals {
            t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                no_mark(r);
                cell(r, 0.0, false, |c| words(c, fonts, "Total", 12.5, Weight::Semibold, theme::ink()));
                cell(r, 80.0, true, |_| {});
                cell(r, 120.0, true, |c| figure(c, fonts, if totals.surface.value.is_some() { amount(totals.surface.value, 2, "SF") } else { "no total".into() }, 12.5, Weight::Semibold, totals.surface.status));
                cell(r, 250.0, false, |c| {
                    if !totals.surface.missing.is_empty() {
                        marked(c, Status::Unknown, |m| long(m, fonts, format!("{} of {} have no area", totals.surface.missing.len(), totals.surface.members), 12.0, Weight::Regular, theme::ink()));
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
        header_row(t, fonts, &[("", MARK_W, false), ("Name", 0.0, false), ("Kind", 130.0, false), ("On the tape", 120.0, true), ("Length", 110.0, true)]);
        for line in &snap.lines {
            let selected = doc.selected.as_deref() == Some(line.path.as_str());
            // A plane's own lines are marked while the plane is selected.
            let touched = doc.selected.as_ref().is_some_and(|s| line.planes.contains(s));
            row(t, selected, Some(line.path.clone()), |r| {
                no_mark(r);
                cell(r, 0.0, false, |c| {
                    long(c, fonts, line.name.clone(), 12.5, if touched { Weight::Semibold } else { Weight::Medium }, if touched { theme::accent() } else { theme::ink() });
                });
                cell(r, 130.0, false, |c| {
                    swatch(c, theme::line_colour(line.kind));
                    words(c, fonts, theme::kind_name(line.kind), 12.5, Weight::Regular, theme::ink_soft());
                });
                cell(r, 120.0, true, |c| words(c, fonts, line.length.map(|x| units::feet_as_ft_in(x, 16)).unwrap_or_default(), 12.0, Weight::Regular, theme::ink_soft()));
                cell(r, 110.0, true, |c| figure(c, fonts, amount(line.length, 2, "LF"), 12.5, Weight::Medium, line.status));
            });
        }
    });
}

/// On the Takeoff, what a takeoff lists after the levels (call 575, contract 545N point 7): the roof's surface, squares and the
/// length of its eaves, hips and ridges, and each system's straight pieces by size. Fittings and what is set on a system are on
/// its own tab.
fn beyond_the_levels(p: &mut ChildSpawnerCommands, fonts: &Fonts, snap: &Snapshot) {
    if snap.totals.as_ref().is_some_and(|t| t.facets > 0) {
        // Named: under a level's table "Surface" alone read as that level's.
        p.spawn(Node { padding: UiRect::left(px(4.0)), flex_shrink: 0.0, ..default() }).with_child(text(fonts, "Roof", 14.0, Weight::Semibold, theme::ink()));
        roof_summary(p, fonts, snap);
    }
    let runs: Vec<_> = snap.systems.iter().map(|s| &s.takeoff).filter(|t| !t.lines.is_empty()).collect();
    if runs.is_empty() {
        return;
    }
    let pieces: usize = runs.iter().map(|t| t.runs.members).sum();
    table(p, fonts, "Ducts, pipes and wire", view::so_many(pieces, "straight piece"), |t| {
        header_row(t, fonts, &[("", MARK_W, false), ("System", 0.0, false), ("Run", 70.0, false), ("Size", 150.0, false), ("Pieces", 50.0, true), ("Length", 110.0, true)]);
        for system in runs {
            for line in &system.lines {
                row(t, false, None, |r| {
                    cell(r, MARK_W, false, |d| theme::sure_mark(d, line.size_status));
                    cell(r, 0.0, false, |d| long(d, fonts, system.name.clone(), 12.5, Weight::Regular, theme::ink_soft()));
                    cell(r, 70.0, false, |d| words(d, fonts, theme::kind_name(line.kind), 12.5, Weight::Medium, theme::ink()));
                    cell(r, 150.0, false, |d| long(d, fonts, line.size.clone(), 12.5, Weight::Regular, theme::ink()));
                    cell(r, 50.0, true, |d| words(d, fonts, line.length.members.to_string(), 12.5, Weight::Regular, theme::ink_soft()));
                    cell(r, 110.0, true, |d| summed(d, fonts, &line.length, 12.5, Weight::Medium));
                });
            }
        }
    });
}

/// How wide the walls' length is drawn: the word for which length it is, and the figure.
const LONG_W: f32 = 170.0;

/// The walls and floors, storey by storey.
fn building(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    if snap.storeys.is_empty() {
        nothing(p, fonts, "No levels.");
    }
    for storey in &snap.storeys {
        let of_row = |el: &view::ElementRows, name: &str| el.rows.iter().find(|r| r.label == name).map(|r| (r.number, r.status)).unwrap_or((None, Status::Unknown));
        let here: Vec<&view::ElementRows> = snap.fabric.iter().filter(|(s, _)| *s == storey.path).map(|(_, el)| el).collect();
        let at = storey.elevation.map(|e| format!("floor at {}", units::feet_as_ft_in(e, 16))).unwrap_or("height Unknown".into());
        let some = view::so_many;
        table(p, fonts, &pretty(&storey.name), format!("{at}  ·  {}, {}", some(storey.doors, "door"), some(storey.windows, "window")), |t| {
            // A level with nothing on it yet (the level a roof sits on, a level just
            // added) says so in one line: a table of "none" in the colour of something
            // not known read as a fault.
            if here.is_empty() && storey.footings.members == 0 {
                // Not over a list of what is placed on it (contract 490E, call 490 point 11).
                if storey.set_down.kinds.is_empty() {
                    t.spawn(Node { padding: UiRect::axes(px(16.0), px(10.0)), ..default() }).with_child(text(fonts, "Nothing drawn on this level.", 12.5, Weight::Regular, theme::ink_soft()));
                }
                set_down(t, fonts, snap, &storey.path, &pretty(&storey.name));
                return;
            }
            // Each kind of thing under a heading of its own, naming its own figures: a floor's area stood under a wall's "Net, one side", and a
            // footing's concrete with it (contract 490E, call 490 point 8).
            let rooms: Vec<&view::ElementRows> = here.iter().copied().filter(|el| el.kind == Kind::Room).collect();
            let element = |t: &mut ChildSpawnerCommands, el: &view::ElementRows| {
                let selected = doc.selected.as_deref() == Some(el.path.as_str());
                let worst = el.rows.iter().filter(|r| r.derived).map(|r| r.status).max().unwrap_or(Status::Unknown);
                // A thing in no line of the estimate says so on its row, with the mark of what is not known (call 381, the
                // judge's C4: beside walls priced and waiting for a price, the wall in no total read as the surest).
                let not_priced = snap.not_priced_paths.contains(&el.path);
                row(t, selected, Some(el.path.clone()), |r| {
                    let _ = worst;
                    no_mark(r);
                    cell(r, 0.0, false, |c| {
                        long(c, fonts, el.name.clone(), 12.5, Weight::Medium, theme::ink());
                        if not_priced {
                            figure(c, fonts, "Not priced", 11.0, Weight::Medium, Status::Unknown);
                        }
                        // What kind of wall or floor it is: its type, by name (J18-8: ten
                        // walls in a list could not be told a 6 in wall from a 4 in one).
                        if let Some(kind) = el.rows.iter().find(|r| r.label == "type").map(|r| r.text.split(" (").next().unwrap_or("").to_string()).filter(|k| !k.is_empty()) {
                            // A wall says which face its figures are of (call 505).
                            let kind = match snap.wall_reads.get(&el.path) {
                                Some(read) => format!("{kind}, {}", read.face_said()),
                                None => kind,
                            };
                            words(c, fonts, kind, 11.0, Weight::Regular, theme::ink_faint());
                        }
                    });
                    if el.kind == Kind::Wall {
                        // One reading of a wall (call 505): its length, its face and its net, all of the face its name's line says (call 511:
                        // said once, there, and not again before the length as contract 495L had it).
                        let read = snap.wall_reads.get(&el.path).map(|r| [&r.length, &r.face, &r.net].map(|d| (d.value, d.status)));
                        let [length, face, net] = read.unwrap_or([(None, Status::Unknown); 3]);
                        for (name, unit, width, (value, status)) in [("length", "LF", LONG_W, length), ("face", "SF", 110.0, face), ("opening", "SF", 100.0, of_row(el, "opening_area")), ("net", "SF", 110.0, net)] {
                            cell(r, width, true, |c| figure(c, fonts, amount(value, 2, unit), 12.5, if name == "net" { Weight::Medium } else { Weight::Regular }, status));
                        }
                    } else {
                        let (value, status) = of_row(el, "plan_area");
                        cell(r, 110.0, true, |c| figure(c, fonts, amount(value, 2, "SF"), 12.5, Weight::Medium, status));
                    }
                });
            };
            // The walls and their total, where the level has a wall: a level with a floor and no wall has nothing to total, and three "none" in
            // the colour of something not known read as a fault.
            if here.iter().any(|el| el.kind == Kind::Wall) {
                header_row(t, fonts, &[("", MARK_W, false), ("Wall", 0.0, false), ("Length", LONG_W, true), ("Face, one side", 110.0, true), ("Openings", 100.0, true), ("Net, one side", 110.0, true)]);
                for el in here.iter().copied().filter(|el| el.kind == Kind::Wall) {
                    element(t, el);
                }
                t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c| {
                        words(c, fonts, "Walls, total", 12.5, Weight::Semibold, theme::ink());
                        long(c, fonts, buildos_world::building::faces_said(storey.walls_read), 11.0, Weight::Regular, theme::ink_faint());
                    });
                    cell(r, LONG_W, true, |c| summed(c, fonts, &storey.walls, 12.5, Weight::Semibold));
                    cell(r, 110.0, true, |c| summed(c, fonts, &storey.wall_face, 12.5, Weight::Semibold));
                    cell(r, 100.0, true, |_| {});
                    cell(r, 110.0, true, |c| summed(c, fonts, &storey.wall_net, 12.5, Weight::Semibold));
                });
                // The same walls by their type, where the level has more than one: the
                // model's own sums, not the window's.
                if storey.walls_by_type.len() > 1 {
                    for of in &storey.walls_by_type {
                        t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(28.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                            no_mark(r);
                            cell(r, 0.0, false, |c| {
                                long(c, fonts, format!("{}, total", of.name), 12.0, Weight::Medium, theme::ink_soft());
                                long(c, fonts, of.face_said(), 11.0, Weight::Regular, theme::ink_faint());
                            });
                            cell(r, LONG_W, true, |c| summed(c, fonts, &of.length, 12.0, Weight::Medium));
                            cell(r, 110.0, true, |c| summed(c, fonts, &of.face, 12.0, Weight::Medium));
                            cell(r, 100.0, true, |_| {});
                            cell(r, 110.0, true, |c| summed(c, fonts, &of.net, 12.0, Weight::Medium));
                        });
                    }
                }
            }
            if here.iter().any(|el| el.kind == Kind::Floor) {
                header_row(t, fonts, &[("", MARK_W, false), ("Floor", 0.0, false), ("Area", 110.0, true)]);
                for el in here.iter().copied().filter(|el| el.kind == Kind::Floor) {
                    element(t, el);
                }
            }
            // The level's strip footings, where it has any: their length and, in the
            // last column, the concrete in them. They are never in the walls above.
            if storey.footings.members > 0 {
                header_row(t, fonts, &[("", MARK_W, false), ("Footings", 0.0, false), ("Length", 100.0, true), ("Concrete", 110.0, true)]);
                t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c| words(c, fonts, view::so_many(storey.footings.members, "footing"), 12.5, Weight::Semibold, theme::ink()));
                    cell(r, 100.0, true, |c| summed(c, fonts, &storey.footings, 12.5, Weight::Semibold));
                    cell(r, 110.0, true, |c| summed(c, fonts, &storey.footing_volume, 12.5, Weight::Semibold));
                });
            }
            // The storey's rooms: how far round each is, its area to the centre lines of
            // its walls, and the floor inside them.
            if !rooms.is_empty() {
                header_row(t, fonts, &[("", MARK_W, false), ("Room", 0.0, false), ("Perimeter", 100.0, true), ("To wall centers", 110.0, true), ("", 100.0, true), ("Inside the walls", 110.0, true)]);
                for el in rooms {
                    let selected = doc.selected.as_deref() == Some(el.path.as_str());
                    let worst = el.rows.iter().filter(|r| r.derived).map(|r| r.status).max().unwrap_or(Status::Unknown);
                    row(t, selected, Some(el.path.clone()), |r| {
                        let _ = worst;
                        no_mark(r);
                        cell(r, 0.0, false, |c| {
                            long(c, fonts, el.name.clone(), 12.5, Weight::Medium, theme::ink());
                            });
                        for (name, unit, width) in [("perimeter", "LF", 100.0), ("gross_area", "SF", 110.0), ("", "", 100.0), ("floor_area", "SF", 110.0)] {
                            if name.is_empty() {
                                cell(r, width, true, |_| {});
                                continue;
                            }
                            let (value, status) = of_row(el, name);
                            cell(r, width, true, |c| figure(c, fonts, amount(value, 2, unit), 12.5, if name == "floor_area" { Weight::Medium } else { Weight::Regular }, status));
                        }
                    });
                }
                t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(34.0), ..default() }, BackgroundColor(theme::panel_alt()))).with_children(|r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c| words(c, fonts, "Rooms, total", 12.5, Weight::Semibold, theme::ink()));
                    cell(r, 100.0, true, |_| {});
                    cell(r, 110.0, true, |_| {});
                    cell(r, 100.0, true, |_| {});
                    cell(r, 110.0, true, |c| summed(c, fonts, &storey.rooms, 12.5, Weight::Semibold));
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
    header_row(t, fonts, &[("", MARK_W, false), ("Placed on this level", 0.0, false)]);
    for k in &set.kinds {
        let said = k.counted();
        let names = k.names.join(", ");
        t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(6.0)), min_height: px(31.0), border: UiRect::bottom(px(1.0)), ..default() }, BorderColor::all(theme::rule()), theme::named(format!("Placed on {level_name}: {said}")))).with_children(|r| {
            cell(r, MARK_W, false, |c| theme::sure_mark(c, k.status));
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
    use buildos_world::building::clash::{Clash, Whereabouts, NEVER_TESTED};
    /// Room for the place on its one line.
    const WHERE_W: f32 = 280.0;
    let found = match &snap.clashes {
        Some(Ok(found)) => found,
        Some(Err(why)) => return nothing(p, fonts, &format!("Clashes not run: {why}")),
        None => return nothing(p, fonts, "Clashes not run yet."),
    };
    // Where each is, the level and the room first (calls 177 and 490): the model's own, `clash::places_of`.
    let where_of = |c: &Clash| found.found.iter().position(|x| std::ptr::eq(x, c)).and_then(|i| snap.clash_at.0.get(i)).cloned().unwrap_or_default();
    // The room, and under it the place in it (call 348: on one line a long room was cut off at its left edge).
    let located = |x: &mut ChildSpawnerCommands, at: &Whereabouts| {
        x.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, padding: UiRect::vertical(px(5.0)), row_gap: px(1.0), ..default() }).with_children(|l| {
            words(l, fonts, at.level_and_room(), 12.0, Weight::Regular, theme::ink_soft());
            words(l, fonts, at.place.clone(), 11.0, Weight::Regular, theme::ink_faint());
        });
    };
    // `finding`: the table of clashes themselves, where a row between Known things is marked red. In a table of what is not a clash a Known row has no mark (call 350).
    let list = |p: &mut ChildSpawnerCommands, title: &str, rows: Vec<&Clash>, depth: Option<&str>, finding: bool| {
        // Between things that are Known a clash is a finding; where either rests on
        // something assumed it is a question for the field.
        let field = rows.iter().filter(|c| c.status != Status::Known).count();
        let found = rows.len() - field;
        let mut parts = vec![rows.len().to_string()];
        if found > 0 {
            parts.push(format!("{found} Known"));
        }
        if field > 0 {
            parts.push(format!("{field} VIF"));
        }
        let count = parts.join("  ·  ");
        table(p, fonts, title, count, |t| {
            let mut columns = vec![("", MARK_W, false), ("Items", 0.0, false)];
            if let Some(by) = depth {
                columns.push((by, 120.0, true));
            }
            columns.push(("Location (E, N, up)", WHERE_W, true));
            header_row(t, fonts, &columns);
            for c in rows {
                let selected = doc.selected.as_deref() == Some(c.b.as_str()) || doc.selected.as_deref() == Some(c.a.as_str());
                row(t, selected, Some(c.b.clone()), |r| {
                    // A finding (both Known) is marked red here as it is on the model;
                    // a question for the field keeps its own colour (J22B-17).
                    cell(r, MARK_W, false, |x| if finding && c.status == Status::Known { mark(x, theme::red(), "Clash") } else { theme::sure_mark(x, c.status) });
                    cell(r, 0.0, false, |x| named(x, fonts, format!("{} and {}", c.a_name, c.b_name), theme::ink(), theme::clash_pair(c.a_kind, c.b_kind), theme::ink_faint()));
                    if depth.is_some() {
                        let by = c.by.map(|by| format!("{:.2} in", by * 12.0 + 0.0)).unwrap_or("Unknown".into());
                        cell(r, 120.0, true, |x| words(x, fonts, by, 12.5, Weight::Medium, theme::ink()));
                    }
                    cell(r, WHERE_W, true, |x| located(x, &where_of(c)));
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
    // What is in a door's way, listed apart (call 462, E).
    let ways = found.in_a_door_way();
    if hard.is_empty() && holes.is_empty() && ways.is_empty() {
        nothing(p, fonts, &format!("No hard clashes or penetrations: {} things tested.", found.tested));
    }
    if !hard.is_empty() {
        list(p, "Hard clashes", hard, Some("Overlap"), true);
    }
    if !ways.is_empty() {
        let field = ways.iter().filter(|c| c.status != Status::Known).count();
        let mut parts = vec![ways.len().to_string()];
        if ways.len() > field {
            parts.push(format!("{} Known", ways.len() - field));
        }
        if field > 0 {
            parts.push(format!("{field} VIF"));
        }
        table(p, fonts, "In a door's way", parts.join("  ·  "), |t| {
            header_row(t, fonts, &[("", MARK_W, false), ("Items", 0.0, false), ("Location (E, N, up)", WHERE_W, true)]);
            for c in ways {
                let selected = doc.selected.as_deref() == Some(c.a.as_str());
                row(t, selected, Some(c.a.clone()), |r| {
                    cell(r, MARK_W, false, |x| if c.status == Status::Known { mark(x, theme::red(), "Clash") } else { theme::sure_mark(x, c.status) });
                    cell(r, 0.0, false, |x| named(x, fonts, format!("{} and {}", c.a_name, c.b_name), theme::ink(), c.door_way.as_ref().map(|w| w.said()).unwrap_or_default(), theme::ink_faint()));
                    cell(r, WHERE_W, true, |x| located(x, &where_of(c)));
                });
            }
        });
    }
    if !against.is_empty() {
        list(p, "Within tolerance, not clashes", against, Some("Overlap"), false);
    }
    if !holes.is_empty() {
        // A run across a floor's joists is a hole in each (call 462, E).
        let all = found.holes_to_cut();
        let field: usize = holes.iter().filter(|c| c.status != Status::Known).map(|c| found.holes_at(c)).sum();
        // Said as the other tables say it: the count, how many are Known, how many are VIF (call 350).
        let mut parts = vec![all.to_string()];
        if all > field {
            parts.push(format!("{} Known", all - field));
        }
        if field > 0 {
            parts.push(format!("{field} VIF"));
        }
        let count = parts.join("  ·  ");
        table(p, fonts, "Penetrations", count, |t| {
            header_row(t, fonts, &[("", MARK_W, false), ("Items", 0.0, false), ("Location (E, N, up)", WHERE_W, true)]);
            for c in holes {
                let hole = c.hole.and_then(|h| found.holes.get(h).map(|hole| (h, hole)));
                let go = hole.and_then(|(_, h)| h.pieces.first().map(|p| p.0.clone())).unwrap_or_else(|| c.b.clone());
                let selected = doc.selected.as_deref() == Some(go.as_str());
                row(t, selected, Some(go), |r| {
                    cell(r, MARK_W, false, |x| theme::sure_mark(x, c.status));
                    // One hole: the run's pieces that pass through it, and what it is cut in.
                    cell(r, 0.0, false, |x| match hole {
                        Some((_, h)) => {
                            let mut names: Vec<&str> = h.pieces.iter().take(3).map(|p| p.1.as_str()).collect();
                            if h.pieces.len() > 3 {
                                names.push("more");
                            }
                            let size = if h.size.is_empty() { String::new() } else { format!("{}, ", h.size) };
                            let of = if h.pieces.len() > 1 { format!(", through {} pieces of the run", h.pieces.len()) } else { String::new() };
                            let under = if h.joists.is_some() { format!("{}{of}", h.said()) } else { format!("1 hole, {size}{}{of}", theme::kind_name(h.through_kind).to_lowercase()) };
                            named(x, fonts, format!("{} and {}", names.join(", "), h.through_name), theme::ink(), under, theme::ink_faint())
                        }
                        None => named(x, fonts, format!("{} and {}", c.a_name, c.b_name), theme::ink(), "a hole to cut".to_string(), theme::ink_faint()),
                    });
                    let at = c.hole.and_then(|h| snap.clash_at.1.get(h)).cloned().unwrap_or_else(|| where_of(c));
                    cell(r, WHERE_W, true, |x| located(x, &at));
                });
            }
        });
    }
    if !laid.is_empty() {
        list(p, "Embedded, no hole", laid, None, false);
    }
    let count = match found.left_out.len() {
        0 => "all shapes tested".to_string(),
        n => format!("{n} with no shape"),
    };
    table(p, fonts, "Not tested", count, |t| {
        for (path, why) in &found.left_out {
            row(t, doc.selected.as_deref() == Some(path.as_str()), Some(path.clone()), |r| {
                cell(r, MARK_W, false, |x| theme::sure_mark(x, Status::Unknown));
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
        return nothing(p, fonts, "No VIF: every value that can be measured is Known, and no clash is a question.");
    }
    let impact = match list.riding {
        Some(x) => format!("{} cost impact  ·  {} of the estimate, each counted once", money(x), lines(list.riding_lines)),
        None if list.riding_unpriced > 0 => "cost impact not worked out".to_string(),
        None => "no cost impact yet: nothing here is priced".to_string(),
    };
    // What rides on a question and has no price yet is in no figure here, and is said.
    let impact = if list.riding_unpriced == 0 { impact } else { format!("{impact}  ·  {} more with no price yet", lines(list.riding_unpriced)) };
    // The Location column: wide enough for "first floor, utility," on one line and the place on the next.
    const WHERE_W: f32 = 220.0;
    table(p, fonts, "VIF list", format!("{}  ·  {impact}", list.questions.len()), |t| {
        header_row(t, fonts, &[("", MARK_W, false), ("Cost impact", 118.0, true), ("Item", 0.0, false), ("Location", WHERE_W, false)]);
        for q in &list.questions {
            // A clash's row goes to the run or the thing in it, not to the wall.
            let go = q.clash.as_ref().map(|c| c.other.clone()).unwrap_or_else(|| q.path.clone());
            let selected = doc.selected.as_deref() == Some(go.as_str());
            let mut e = t.spawn((
                Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(3.0)), min_height: px(38.0), border: UiRect::bottom(px(1.0)), ..default() },
                BackgroundColor(if selected { theme::accent_wash() } else { Color::NONE }),
                BorderColor::all(theme::rule()),
                theme::Named { name: format!("Verify {}", theme::spoken(&go)), scrolls: true },
            ));
            e.with_children(|r| {
                let worst = q.values.iter().map(|v| v.1).max().unwrap_or(Status::Assumed);
                cell(r, MARK_W, false, |x| theme::sure_mark(x, worst));
                cell(r, 118.0, true, |x| match q.dollars {
                    // Dollars already on a row above are that row's, and are not said again as if they were more (contract 490E, point 5).
                    Some(_) if q.with.is_some() => long(x, fonts, q.with_said().unwrap_or_default(), 12.0, Weight::Regular, theme::ink_soft()),
                    Some(d) => {
                        theme::sure_mark(x, q.dollars_status);
                        named(x, fonts, money(d), theme::ink(), lines(q.lines), theme::ink_faint())
                    }
                    None => words(x, fonts, if q.not_worked_said().is_some() { "not worked out" } else { "no dollars" }, 12.0, Weight::Regular, theme::ink_faint()),
                });
                // What it is and what to do about it: the model's one wording, the same
                // on the sheet that is written out for the field.
                cell(r, 0.0, false, |x| {
                    let what = if q.clash.is_some() { q.what() } else { format!("{} ({})", q.what(), theme::kind_name(q.kind).to_lowercase()) };
                    named(x, fonts, what, theme::ink(), crate::panels::places(&theme::trade(&q.to_do())), theme::ink_soft());
                });
                // Where, whole, as the written list says it (calls 566, 572): the level, the room and the place in it; on a type's
                // row the things it stands for. It goes on to a next line in its column.
                cell(r, WHERE_W, false, |x| long(x, fonts, q.where_whole(), 12.0, Weight::Regular, theme::ink_soft()));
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
/// words `buildos options` gives; nothing is worked out here and nothing is written to
/// any file.
fn layouts(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, bare: &[usize]) {
    p.spawn(theme::card(Node { flex_direction: FlexDirection::Column, padding: UiRect::axes(px(16.0), px(14.0)), row_gap: px(10.0), flex_shrink: 0.0, ..default() })).with_children(|c| {
        c.spawn(text(fonts, "Alternates", 14.0, Weight::Semibold, theme::ink()));
        c.spawn(Node { column_gap: px(8.0), row_gap: px(6.0), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, ..default() }).with_children(|b| {
            let mut e = theme::button(b, fonts, "Save as alternate", "", matches!(doc.entry, Some((Entry::LayoutName, _))));
            e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                if press.button == PointerButton::Primary {
                    crate::tools::ask_layout_name(&mut doc);
                }
            });
            if doc.beside.len() < 2 {
                let mut e = theme::button(b, fonts, "Compare", "", doc.choosing_layout);
                e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary {
                        crate::tools::choose_layout(&mut doc, false);
                    }
                });
            } else {
                b.spawn(text(fonts, "This job and 2 alternates is the most. Remove one first.", 12.0, Weight::Regular, theme::ink_faint()));
            }
            let mut e = theme::button(b, fonts, "Open alternate", "", doc.opening_layout);
            e.observe(|press: On<PointerClick>, mut doc: ResMut<Doc>| {
                if press.button == PointerButton::Primary {
                    crate::tools::choose_layout(&mut doc, true);
                }
            });
        });
        // The title a kept layout is given, typed here: this job's title and "B" offered.
        if let Some((Entry::LayoutName, typed)) = &doc.entry {
            c.spawn(text(fonts, "ALTERNATE TITLE", 11.0, Weight::Semibold, theme::ink_faint()));
            theme::field(c, fonts, "Title", typed, "", if doc.fresh { 3 } else { 1 }, 360.0);
            c.spawn(text(fonts, "Enter saves. Esc cancels.", 11.0, Weight::Regular, theme::ink_faint()));
        }
        // Each layout set beside this job, with its own way to take it away.
        for (i, beside) in doc.beside.iter().enumerate() {
            let title = snap.layouts.as_ref().and_then(|t| t.titles.get(i + 1)).cloned().unwrap_or_default();
            // A job is named by its title; by its file's name as well only where two
            // titles are alike (call 169).
            let alike = snap.layouts.as_ref().is_some_and(|t| t.titles.iter().enumerate().any(|(j, other)| j != i + 1 && *other == title));
            c.spawn(Node { column_gap: px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn(text(fonts, format!("Compared: {title}"), 12.5, Weight::Medium, theme::ink()));
                if alike {
                    r.spawn(text(fonts, crate::panels::plain_stem(&beside.file), 11.0, Weight::Regular, theme::ink_faint()));
                }
                let mut e = theme::button(r, fonts, "Remove", "", false);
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
            c.spawn(text(fonts, "PICK AN ALTERNATE", 11.0, Weight::Semibold, theme::ink_faint()));
            if doc.opening_layout && doc.edited {
                c.spawn(text(fonts, format!("Unsaved changes. Save first ({}).", crate::screen::command_key('s')), 12.0, Weight::Regular, theme::ink()));
            }
            if files.is_empty() {
                c.spawn(text(fonts, "No alternates here. Save as alternate first.", 12.0, Weight::Regular, theme::ink_faint()));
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
                    theme::Named { name: format!("Alternate {stem}"), scrolls: true },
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
        return nothing(p, fonts, "No alternates compared. Save as alternate, or Compare.");
    };
    let last = options.titles.len().saturating_sub(1);
    // Where two layouts have one title, each column is headed by its title and its file's
    // name, as `buildos options` heads them (call 157): two job costs are not set side by
    // side under the same words.
    let files: Vec<String> = std::iter::once(doc.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).chain(doc.beside.iter().map(|b| b.file.clone())).collect();
    let one_title = options.titles.iter().enumerate().any(|(i, t)| options.titles[..i].contains(t));
    let heads: Vec<String> = options.titles.iter().zip(&files).map(|(t, f)| if one_title { format!("{t} ({})", crate::panels::plain_stem(f)) } else { t.clone() }).collect();
    // Three layouts side by side are narrower each, to leave the row names their room.
    let (col_w, diff_w) = if options.titles.len() >= 3 { (148.0, 140.0) } else { (150.0, 190.0) };
    let diff_head = format!("{} less {}", heads.get(last).cloned().unwrap_or_default(), heads.first().cloned().unwrap_or_default());
    // The key: the two marks the figures below carry, the model window's; a figure with none is Known.
    p.spawn(Node { align_items: AlignItems::Center, column_gap: px(14.0), flex_wrap: FlexWrap::Wrap, flex_shrink: 0.0, ..default() }).with_children(|k| {
        figure_key(k, fonts, Status::Assumed, "Assumed");
        figure_key(k, fonts, Status::Unknown, "Unknown");
        words(k, fonts, "(no mark) Known", 11.0, Weight::Regular, theme::ink_faint());
    });
    table(p, fonts, "Compare alternates", format!("this job and {}", view::so_many(options.titles.len().saturating_sub(1), "alternate")), |t| {
        // The heading: each layout under its job's title, and the last less the first.
        let mut head = format!("Alternates heading | {}", heads.join(" | "));
        head.push_str(&format!(" | {diff_head}"));
        let mut e = t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(8.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()), theme::Named { name: head, scrolls: true }));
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
            // A cell is 130 or 150 units wide and "needs overhead and profit" is wider than both: what a price waits on is said in a cell's words.
            let narrow: Vec<Option<&str>> = r.figures.iter().map(|f| match f { view::OptionFigure::Needs(n) => Some(n.said_in_a_cell()), _ => None }).collect();
            let mut diff = r.difference_said();
            let name = format!("Alternates row | {} | {} | {diff}", r.label.trim(), figures.join(" | "));
            // "Left out: None" never stands beside "2 drawn, no line": where no line is left out and things have no line at all, the
            // cell says what the top bar says, and the difference is not one the rows of lines can give.
            let things = |i: usize| if r.group == view::OptionGroup::Cost && r.unit == "lines" { bare.get(i).copied().unwrap_or(0) } else { 0 };
            let bare_here: Vec<usize> = (0..r.figures.len()).map(things).collect();
            if bare_here.iter().any(|n| *n != bare_here[0]) {
                diff = "not worked".to_string();
            }
            let mut e = t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(0.0)), min_height: px(29.0), border: UiRect::bottom(px(1.0)), flex_shrink: 0.0, ..default() }, BorderColor::all(theme::rule()), theme::Named { name, scrolls: true }));
            e.with_children(|row| {
                let bold = matches!(r.label.as_str(), "job cost" | "all rooms" | "price");
                cell(row, 0.0, false, |c| long(c, fonts, r.label.trim(), 12.5, if bold { Weight::Semibold } else { Weight::Regular }, theme::ink()));
                for (i, ((f, figure_of), narrow)) in figures.iter().zip(&r.figures).zip(&narrow).enumerate() {
                    // The model's words for an empty figure, in the vocabulary's (VOCABULARY.md rule 5); the row's name on the map keeps the model's.
                    // The model's two words are asked of the model (`OptionFigure::said`), and the ink follows the words shown (contract 299V4d).
                    let (none, no_figure) = (view::OptionFigure::None.said(r.unit), view::OptionFigure::NoFigure.said(r.unit));
                    let mut shown = match narrow { Some(short) => short.to_string(), None if *f == none => "None".to_string(), None if *f == no_figure => "Unknown".to_string(), None => f.clone() };
                    // How sure it is is the mark before it, not a sign in the words (the model's "~" and "?").
                    let status = match figure_of {
                        view::OptionFigure::Is(_, status) => *status,
                        view::OptionFigure::NoFigure | view::OptionFigure::Needs(_) => Status::Unknown,
                        view::OptionFigure::None => Status::Known,
                    };
                    if matches!(figure_of, view::OptionFigure::Is(..)) {
                        shown = shown.trim_start_matches(['~', '?']).to_string();
                    }
                    let mut ink = if status == Status::Known && (shown == "None" || shown == "Unknown") { theme::ink_faint() } else { theme::ink() };
                    let mut status = status;
                    if bare_here[i] > 0 && shown == "None" {
                        shown = view::no_line_said(bare_here[i]);
                        (status, ink) = (Status::Unknown, theme::ink());
                    }
                    cell(row, col_w, true, |c| {
                        theme::sure_mark(c, status);
                        words(c, fonts, shown, 12.5, Weight::Regular, ink);
                    });
                }
                let ink = if diff == "same" || diff == "not worked" { theme::ink_faint() } else { theme::ink() };
                cell(row, diff_w, true, |c| words(c, fonts, diff.clone(), 12.5, Weight::Medium, ink));
            });
        }
    });
}

/// One entry of the key above the alternates: a mark and its word.
fn figure_key(p: &mut ChildSpawnerCommands, fonts: &Fonts, status: Status, word: &str) {
    marked(p, status, |c| words(c, fonts, word, 11.0, Weight::Regular, theme::ink_faint()));
}

/// A figure of money as the sheet says it: the amount, or that there is none.
pub fn dollars(d: Option<&buildos_world::Derived>) -> (String, Status) {
    match d {
        None => ("Not entered".into(), Status::Known),
        Some(d) => match d.value {
            Some(x) if d.unit == "%" => (format!("{} %", view::figure(x, 2)), d.status),
            Some(x) => (view::money(x), d.status),
            None => ("Unknown".into(), Status::Unknown),
        },
    }
}

/// The price as it is said in each place it stands (call 290, point 1): its figure; over a job cost, where what it lacks is a percentage never entered,
/// what it needs ("needs overhead and profit", "needs overhead", "needs profit"); else "no figure". `short`: the recap's cell of 130 units, under the two
/// rows that name them, says "needs both" (call 292, point 2).
pub fn price_said(est: &view::Estimate, short: bool) -> (String, Status) {
    // What it waits on is the model's to say (`view::price_needs`, call 318).
    if let Some(n) = view::price_needs(est) {
        return (n.said(short).into(), Status::Unknown);
    }
    dollars(Some(&est.price))
}

/// How many things are set down and have nothing priced on them, from the model's own count of what is not priced
/// (`Pricing::not_priced`, the figure the top bar gives): "2 furnishings placed, not priced."
fn set_down_said(snap: &Snapshot) -> Option<String> {
    let p = snap.pricing.as_ref()?;
    let set: Vec<&(Kind, usize)> = p.not_priced.iter().filter(|(k, _)| k.is_placed()).collect();
    let n: usize = set.iter().map(|x| x.1).sum();
    if n == 0 {
        return None;
    }
    let kinds: Vec<String> = set.iter().map(|(k, n)| k.so_many(*n)).collect();
    Some(format!("{} placed, not priced.", kinds.join(", ")))
}

/// What the price is called: over a job cost that leaves lines or things out for want of a price it is the price so far (call 464, C).
pub fn price_label(est: &view::Estimate, snap: &Snapshot) -> &'static str {
    let waits = !est.job_cost.left_out.is_empty() || snap.pricing.as_ref().is_some_and(|p| p.not_priced.iter().any(|(_, n)| *n > 0));
    if est.price.value.is_some() && waits { "Price so far" } else { "Price" }
}

/// An item of the estimate, by what its lines have in common (`Estimate::by_item`).
#[derive(Clone, Debug, PartialEq)]
pub struct ItemKey {
    division: Option<buildos_world::Division>,
    description: String,
    unit: String,
    class: Option<buildos_world::Class>,
}

impl ItemKey {
    fn of(it: &view::ItemTotal) -> Self {
        ItemKey { division: it.division, description: it.description.clone(), unit: it.unit.clone(), class: it.class }
    }
    /// Whether a line is one of the item's: switched off it is not.
    fn holds(&self, l: &view::SheetLine) -> bool {
        !l.off && l.division == self.division && l.class == self.class && l.priced.unit == self.unit && l.description == self.description
    }
}

/// Whether a line waits for a unit cost that can be typed: one made of its thing's material, with no material entered, has none to price.
pub fn takes_a_price(l: &view::SheetLine) -> bool {
    l.unit_cost.as_ref().is_none_or(|v| v.value.is_none()) && l.material.as_deref() != Some("")
}

/// What a unit cost typed on an item did.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemCosted {
    /// The price as the sheet writes it: "$4.00/SF".
    pub at: String,
    /// How many of the item's lines took it.
    pub took: usize,
    /// How many had a price of their own, and keep it.
    pub kept: usize,
    /// How many lines of other items took it with them, being made of the same material.
    pub others: usize,
    /// How many of the item's lines are in hours with no production rate yet, so with no figure.
    pub no_rate: usize,
}

impl ItemCosted {
    fn said(&self, item: &str) -> String {
        let mut said = format!("{item}: {} on {}.", self.at, view::so_many(self.took, "line"));
        if self.kept > 0 {
            said.push_str(&format!(" {} had a price and {} it.", self.kept, if self.kept == 1 { "keeps" } else { "keep" }));
        }
        if self.others > 0 {
            said.push_str(&format!(" {} of the same material {} it too.", view::so_many(self.others, "other line"), if self.others == 1 { "takes" } else { "take" }));
        }
        if self.no_rate > 0 {
            said.push_str(&format!(" {} still {} a production rate.", self.no_rate, if self.no_rate == 1 { "needs" } else { "need" }));
        }
        said
    }
}

/// A unit cost put on every line of an item that has none (call 464, C), by the one road a line's own field takes
/// (`Job::set_on_line_priced`): a line made of a material prices the material, once. All of them or none.
pub fn price_item(job: &mut Job, item: &ItemKey, typed: &str) -> Result<ItemCosted, String> {
    use buildos_world::check::same_name;
    buildos_world::editing::all_or_nothing(job, |job| {
        let before = view::estimate(job);
        let bare: Vec<&view::SheetLine> = before.lines.iter().filter(|l| item.holds(l) && takes_a_price(l)).collect();
        if bare.is_empty() {
            return Err(format!("no line of {} waits for a price", item.description));
        }
        let mut priced: Vec<&str> = Vec::new();
        for l in &bare {
            match (&l.material, &l.made_of) {
                (Some(m), _) if priced.iter().any(|p| same_name(p, m)) => {}
                // Made of its thing's material: the price is the material's.
                (Some(m), None) => {
                    buildos_world::pricelist::set_price(job, m, None, Some(typed), buildos_world::editing::Entered { status: Status::Assumed, source: PRICED })?;
                    priced.push(m);
                }
                _ => {
                    if job.set_on_line_priced(&l.path, "unit_cost", Some(&l.description), Some(typed), Status::Assumed, PRICED)?.is_some() {
                        priced.extend(l.material.as_deref());
                    }
                }
            }
        }
        job.derive();
        let after = view::estimate(job);
        let cost = |l: &view::SheetLine| l.unit_cost.as_ref().and_then(|v| v.value.map(|x| format!("${}/{}", view::rate(x), v.unit.trim_start_matches("$/"))));
        // The lines stand in the same order before and after: a price adds none and takes none off.
        let newly: Vec<&view::SheetLine> = before.lines.iter().zip(&after.lines).filter(|(b, a)| !a.off && cost(b).is_none() && cost(a).is_some()).map(|(_, a)| a).collect();
        let (its, others): (Vec<&view::SheetLine>, Vec<&view::SheetLine>) = newly.into_iter().partition(|l| item.holds(l));
        Ok(ItemCosted {
            at: its.first().and_then(|l| cost(l)).unwrap_or_default(),
            took: its.len(),
            kept: before.lines.iter().filter(|l| item.holds(l) && cost(l).is_some()).count(),
            others: others.len(),
            no_rate: its.iter().filter(|l| l.rate.as_ref().is_some_and(|r| r.value.is_none())).count(),
        })
    })
}

/// Enter on an item's unit cost. Refused, the field stays open with what was typed, as a line's own does.
pub fn item_cost_entered(doc: &mut Doc, typed: &str) {
    if let Some(item) = doc.item_typed.take() {
        match price_item(&mut doc.job, &item, typed.trim()) {
            Ok(done) => {
                doc.job.derive();
                doc.edit("Unit cost");
                doc.say(Tone::Done, done.said(&item.description));
            }
            Err(why) => {
                crate::tools::cant(doc, "set that price", why);
                doc.open(Entry::ItemCost, typed.trim());
                doc.fresh = true;
                doc.item_typed = Some(item);
            }
        }
    }
    doc.redraw();
}

/// How many lines a change put on that the price leaves out: on the estimate now, and not before it (the model's rule, `left_out_why`).
pub fn added_bare(before: &view::Estimate, job: &mut Job) -> usize {
    let had: std::collections::HashSet<(&str, &str)> = before.lines.iter().map(|l| (l.path.as_str(), l.description.as_str())).collect();
    view::estimate(job).lines.iter().filter(|l| l.left_out_why().is_some() && !had.contains(&(l.path.as_str(), l.description.as_str()))).count()
}

/// The same as a line of what is said. None where every line it brought is priced.
pub fn added_bare_said(before: &view::Estimate, job: &mut Job) -> Option<String> {
    let n = added_bare(before, job);
    (n > 0).then(|| format!("{} added, not priced.", view::so_many(n, "line item")))
}

/// The price pressed: the estimate window turns to what is not priced (call 464, C).
pub fn open_not_priced(doc: &mut Doc) {
    crate::second::set_mode(doc, crate::second::Mode::Estimate);
    doc.tab = Tab::Estimate;
    doc.not_priced_list = true;
    crate::panels::set_goal(1, 0.0);
    doc.redraw();
}

/// What is not priced, alone: each item with a line that has no figure, its unit cost a field, where it is, and the yard's road to
/// the same prices. The count is the one the price gives (`lines_left_out`).
fn not_priced(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot, est: &view::Estimate) {
    let items: Vec<view::ItemTotal> = est.by_item().into_iter().filter(|it| {
        let key = ItemKey::of(it);
        est.lines.iter().any(|l| key.holds(l) && l.left_out_why().is_some())
    }).collect();
    table(p, fonts, "Not priced", if items.is_empty() { String::new() } else { format!("{} in {}", view::so_many(est.lines_left_out().count(), "line"), view::so_many(items.len(), "item")) }, |t| {
        t.spawn(Node { padding: UiRect { left: px(16.0), right: px(16.0), top: px(0.0), bottom: px(10.0) }, column_gap: px(6.0), row_gap: px(6.0), align_items: AlignItems::Center, flex_wrap: FlexWrap::Wrap, ..default() }).with_children(|r| {
            // (With no line waiting there is no unit cost to type and no list to send: only the way back.)
            if !items.is_empty() {
            long(r, fonts, "Type a unit cost, or send the yard its list and bring it back priced:", 12.0, Weight::Regular, theme::ink_soft());
            crate::panels::on_click(&mut theme::button(r, fonts, "Supplier report", "", false), |doc| {
                crate::bring::write_out(doc, crate::model::WriteOut::Supplier);
                doc.touch();
            });
            crate::panels::on_click(&mut theme::button(r, fonts, "Price list", "", false), |doc| {
                doc.glass.menu = Some(crate::clusters::Menu::Bring);
                crate::panels::ask_file(doc, crate::model::Bring::Prices);
            });
            }
            r.spawn(Node { flex_grow: 1.0, ..default() });
            crate::panels::on_click(&mut theme::button(r, fonts, "Whole estimate", "", false), |doc| {
                doc.not_priced_list = false;
                crate::panels::set_goal(1, 0.0);
                doc.touch();
            });
        });
        twice_lines(t, fonts, snap);
        allowances_out_lines(t, fonts, est);
        unpriced_line(t, fonts, doc, snap);
        item_rows(t, fonts, doc, est, &items, true);
    });
}

/// The estimate sheet: every cost line under its element with its amount in one of three
/// columns, the recap, and the suppliers side by side. Every figure is the world's
/// (`view::estimate`); nothing is added up here.
fn estimate(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    use buildos_world::{Class, Column};
    let Some(est) = &snap.estimate else { return };
    if est.lines.is_empty() && est.allowance_on.is_empty() {
        // An allowance that is in no total is said where nothing else is either (call 480 points 2 and 11).
        let out: Vec<String> = est.carried_rows().chain(est.allowances_out.iter().map(|out| &out.2)).map(|s| format!("{}.", theme::capital(s))).collect();
        nothing(p, fonts, if out.is_empty() { "No line items or allowances in this job." } else { "Nothing in this job is in the price." });
        for said in &out {
            nothing(p, fonts, said);
        }
        // What is set down and not priced is said here too (call 197, point 10): it is in no line and no total.
        // Where the model names things a rule can price (walls, roofs, rooms), its sentence stands here with "Priced as" (call 374);
        // else what is set down is said as it was.
        if snap.not_priced_groups.iter().any(|g| g.can_rule) {
            p.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
                unpriced_line(t, fonts, doc, snap);
            });
        } else if let Some(said) = set_down_said(snap) {
            nothing(p, fonts, &said);
        }
        return;
    }
    let waits = !est.job_cost.left_out.is_empty() || !snap.not_priced_groups.is_empty() || snap.pricing.as_ref().is_some_and(|p| !p.counted_twice_said().is_empty());
    if doc.not_priced_list && waits {
        return not_priced(p, fonts, doc, snap, est);
    }
    let money = |d: &buildos_world::Derived| dollars(Some(d));
    // The recap first: what the job comes to and how the price is built is what the
    // sheet is opened for. Then the same cost by division, then every line.
    table(p, fonts, "Recap", String::new(), |t| {
        // The row last written: the Price line is marked by it (`PriceRow`).
        let last = std::cell::Cell::new(None);
        let line = |t: &mut ChildSpawnerCommands, name: String, about: String, notes: Vec<(Status, String)>, said: String, status: Status, strong: bool| {
            let written = row_of(t, false, None, |r| {
                no_mark(r);
                cell(r, 0.0, false, |c| {
                    long(c, fonts, name, 12.5, if strong { Weight::Semibold } else { Weight::Medium }, theme::ink());
                    long(c, fonts, about, 11.5, Weight::Regular, theme::ink_faint());
                });
                // No note, no column for it: the figure stands at the row's right edge either way.
                if !notes.is_empty() {
                    cell(r, 200.0, true, |c| of_it(c, fonts, notes));
                }
                cell(r, 130.0, true, |c| figure(c, fonts, said, if strong { 13.5 } else { 12.5 }, Weight::Semibold, status));
            });
            last.set(Some(written));
        };
        let lines_of = |n: usize| view::so_many(n, "line item");
        let rests = of_it_said;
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
                    // Some of its line items priced and some not: said as By division says it (call 332, point 1), not as if the row were whole.
                    line(t, c.class.title().to_string(), format!("{}{hours}", counted(c.total.members, c.total.left_out.len())), rests(&c.total), view::money(x), c.total.status, false);
                }
                None => row(t, false, None, |r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c2| {
                        words(c2, fonts, c.class.title(), 12.5, Weight::Medium, theme::ink_soft());
                        if let Some(more) = c.hours_unpriced_said() {
                            long(c2, fonts, more, 11.5, Weight::Regular, theme::ink_soft());
                        }
                    });
                    // Lines of this cost type with no figure are not "no lines" (J23-4; call 290: it read "none").
                    if c.total.left_out.is_empty() {
                        cell(r, 130.0, true, |c2| words(c2, fonts, "None", 12.5, Weight::Regular, theme::ink_faint()));
                    } else {
                        cell(r, 118.0, true, |c2| words(c2, fonts, counted(0, c.total.left_out.len()), 11.5, Weight::Regular, theme::ink_faint()));
                        cell(r, 130.0, true, |c2| figure(c2, fonts, "Unknown", 12.5, Weight::Medium, Status::Unknown));
                    }
                }),
            }
        }
        // Allowances carried in the price, on a row of their own and named as that
        // (call 114): what is priced by an allowance and by no cost line.
        if !est.allowance_on.is_empty() {
            let things = view::so_many(est.allowance_on.len(), "thing");
            match est.allowances.value {
                Some(x) => line(t, "Allowances".to_string(), if est.allowances_standing.is_empty() { format!("{things}, no line items yet") } else { things }, rests(&est.allowances), view::money(x), est.allowances.status, false),
                None => line(t, "Allowances".to_string(), format!("{things}, none priced"), Vec::new(), "Unknown".to_string(), Status::Unknown, false),
            }
        }
        match est.job_cost.value {
            Some(x) => line(t, "Job cost".to_string(), match (est.allowance_on.is_empty(), est.job_cost.members - est.allowances.members) { (true, n) => lines_of(n), (false, 0) => "allowances only".to_string(), (false, n) => format!("{} and allowances", lines_of(n)) }, rests(&est.job_cost), view::money(x), est.job_cost.status, true),
            None => line(t, "Job cost".to_string(), "no line item with a cost type is priced".to_string(), Vec::new(), "Unknown".to_string(), Status::Unknown, true),
        }
        // The reason a figure is missing is said once in the card, however many rows rest on it (G12).
        let mut said_why: Vec<String> = Vec::new();
        let rate = |v: Option<&buildos_world::Val<f64>>| v.and_then(|v| v.value.map(|x| format!("at {} %", view::rate(x)))).unwrap_or_default();
        for (name, d, at, strong) in [("Overhead", &est.overhead, rate(est.markup.as_ref().map(|m| &m.overhead)), false), ("Profit", &est.profit, rate(est.markup.as_ref().map(|m| &m.profit)), false), ("Price", &est.price, String::new(), true)] {
            let (said, status) = if name == "Price" { price_said(est, true) } else { money(d) };
            // The box where the percentage is typed says it has not been entered (call 292, point 3); the row's dollars say "Unknown".
            // A percentage never entered and one not set read alike: "Not entered" (VOCABULARY.md rule 5; contract 299V4d).
            let unset = "Not entered";
            let field = match name {
                "Overhead" => Some((Entry::Overhead, KeyCode::KeyO)),
                "Profit" => Some((Entry::Profit, KeyCode::KeyR)),
                _ => None,
            };
            match field {
                None => line(t, if name == "Price" { price_label(est, snap) } else { name }.to_string(), at, Vec::new(), said, status, strong),
                // Overhead and profit are each a percentage, changed here.
                Some((field, key)) => row(t, false, None, |r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c| {
                        words(c, fonts, name, 12.5, Weight::Medium, theme::ink());
                        let typed = match &doc.entry {
                            Some((f, typed)) if *f == field => Some(typed.as_str()),
                            _ => None,
                        };
                        let entered = if at.is_empty() { Status::Unknown } else { Status::Known };
                        marked(c, entered, |c| editable(c, fonts, format!("{name} percent"), if at.is_empty() { unset.to_string() } else { at.clone() }, if at.is_empty() { theme::ink() } else { theme::ink_soft() }, typed, move |doc| doc.press(key)));
                        // What the percentage is taken on, said where it is read:
                        // profit is on the job cost and the overhead together, and an
                        // estimator who takes it on cost alone expects another figure
                        // (seen by the twenty-second judgment).
                        words(c, fonts, if name == "Overhead" { "of the job cost" } else { "of the job cost and overhead" }, 11.5, Weight::Regular, theme::ink_faint());
                    });
                    cell(r, 130.0, true, |c| figure(c, fonts, said.clone(), 12.5, Weight::Semibold, status));
                }),
            }
            if let (true, Some(written)) = (name == "Price", last.get()) {
                t.commands().entity(written).insert(PriceRow);
            }
            // Why there is no figure; or, on a price over a job cost that leaves lines
            // out, that it is the price of what is in it and not of the job.
            if (d.value.is_none() || !d.note.is_empty()) && !said_why.contains(&d.note) {
                said_why.push(d.note.clone());
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(6.0) }, ..default() }).with_child(text(fonts, theme::capital(&d.note), 11.5, Weight::Regular, theme::ink_soft()));
            }
            // Under the price: what is built and is in no line of it. The price is not
            // the price of the building until this is gone, and it is said here, where
            // the price is read (J19-48: two doors and a window were drawn, the price
            // went DOWN by the wall they cut out, and only the command line said why).
            if name == "Price" {
                if let Some(said) = est.empty_divisions_said().filter(|_| d.value.is_some()) {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, said, 11.5, Weight::Medium, theme::ink_soft()));
                }
                // A roof priced whole and plane by plane is in the price twice (call 136).
                // And a room priced by its wall area whose walls carry board (call 146), and an
                // allowance over another or over lines (call 462).
                twice_lines(t, fonts, snap);
                // What is placed and not priced is named once (call 332, point 7). Two lines named it: the window's own ("2 furnishings
                // placed, not priced.", `set_down_said`) and the model's ("Nothing is priced on 2 things that could be (2 furnishings) ...",
                // `view::not_priced_said`). Where the model's line stands it names them, and the window's is not shown above it.
                let model_names_them = snap.pricing.as_ref().and_then(|p| view::not_priced_said(&p.not_priced)).is_some();
                if let Some(said) = set_down_said(snap).filter(|_| !model_names_them) {
                    t.spawn((Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }, theme::named(said.clone()))).with_child(text(fonts, said, 11.5, Weight::Medium, theme::ink_soft()));
                }
                // And what is priced by an allowance alone: carried in this price,
                // and noted as an allowance (call 114).
                if let Some(said) = snap.pricing.as_ref().and_then(|p| p.allowances_alone_said()) {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, format!("{said}."), 11.5, Weight::Medium, theme::ink_soft()));
                }
                // Each awarded bid, in the price or beside it (call 538).
                for said in est.awards.iter().map(|a| format!("{}.", a.said())) {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, said, 11.5, Weight::Medium, theme::ink_soft()));
                }
                // Each allowance that stands over line items not all priced yet, by name: the
                // first three, then how many more (call 452, W1).
                let standing = &est.allowances_standing;
                let more = standing.len().saturating_sub(3);
                let more = (more > 0).then(|| format!("and {more} more, each marked below"));
                for said in standing.iter().take(3).map(|s| format!("{s}.")).chain(more) {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(8.0) }, ..default() }).with_child(text(fonts, said, 11.5, Weight::Medium, theme::ink_soft()));
                }
            }
        }
        // What buying whole adds, in no figure above, as the workbook's recap has it (call 464 part D).
        // Its dollars stand under a name of their own: they are what rounding up to whole ones adds (contract 490E, call 490 point 7).
        let whole = bought_whole_rows(&buildos_world::export::whole_adds(est).recap());
        if !whole.is_empty() {
            header_row(t, fonts, &[("", MARK_W, false), ("", 0.0, false), (buildos_world::export::ROUNDING_UP, 130.0, true)]);
        }
        for (name, about, dollars, status) in whole {
            line(t, name, about, Vec::new(), dollars, status, false);
        }
        // What the job cost leaves out: the first three by name, then how many more.
        // Each is marked on its own line below. (Every one was a red sentence here: a
        // wall of them over the estimate, J24B-52.)
        let left = &est.job_cost.left_out;
        for (i, (who, why)) in left.iter().enumerate().take(if left.len() > 4 { 3 } else { 4 }) {
            t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
                theme::sure_mark(u, Status::Unknown);
                u.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, format!("{}{who}: {why}", if i == 0 { "Not in job cost: " } else { "" }), 11.5, Weight::Regular, theme::ink_soft()));
            });
        }
        if left.len() > 4 {
            t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
                theme::sure_mark(u, Status::Unknown);
                long(u, fonts, format!("and {} more, each marked below", left.len() - 3), 11.5, Weight::Medium, theme::ink_soft());
            });
        }
        allowances_out_lines(t, fonts, est);
        // What is built and in no line, with "Priced as" and its list: last under the price, so that the list opens below what
        // the price says of itself and not in the middle of it (call 376, P23).
        unpriced_line(t, fonts, doc, snap);
        for l in est.lines.iter().filter(|l| l.off) {
            t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, ..default() }).with_child(text(fonts, format!("Off, not in any total: {}: {:?} ({})", l.path, l.description, money(&l.amount).0), 11.5, Weight::Regular, theme::ink_soft()));
        }
    });
    // The job cost, division by division: all sixteen, and what is in none.
    // What is in none of the sixteen is said at the head, where the count is read: the
    // row that carries it is the seventeenth and can be below the bottom of the window.
    // Every line item in no division, priced or not (call 332, point 2: it counted the priced ones only).
    let undivided = est.no_division.members + est.no_division.left_out.len();
    // Lines all under an allowance are in no total: a heading, or a division's row, has what they come to, in brackets as each of them does, and says so, with
    // how many of them have no price (contract 495N, point 6). One over nothing that waits for a figure is not "Unknown".
    let in_no_total = |of: &dyn Fn(&view::SheetLine) -> bool| -> (String, String, Status) {
        let Some(said) = est.under_allowance_said(of) else { return (String::new(), "None".to_string(), Status::Known) };
        let sum = est.under_allowance(of);
        let bare = (!sum.left_out.is_empty()).then(|| format!("; {}", view::no_price_said(sum.left_out.len()))).unwrap_or_default();
        match sum.value {
            Some(x) => (format!("{said}{bare}"), format!("({})", view::money(x)), sum.status),
            None if bare.is_empty() => (said, "None".to_string(), Status::Known),
            None => (format!("{said}{bare}"), "Unknown".to_string(), Status::Unknown),
        }
    };
    table(p, fonts, "By division", est.divisions_said(), |t| {
        for d in &est.divisions {
            row(t, false, None, |r| {
                // "no lines" is no work in it; "no figure" is work in it and none of it priced
                // yet, with how many lines wait for a price (the same two words as the
                // command line, the workbook and the PM's lens).
                let (waits, has_work) = (d.total.left_out.len(), d.total.members > 0 || !d.total.left_out.is_empty());
                no_mark(r);
                cell(r, 24.0, true, |c| words(c, fonts, d.division.number().to_string(), 12.5, Weight::Medium, theme::ink_soft()));
                cell(r, 0.0, false, |c| long(c, fonts, d.division.title(), 12.5, if has_work { Weight::Medium } else { Weight::Regular }, if has_work { theme::ink() } else { theme::ink_faint() }));
                let (under, sum, sure) = in_no_total(&|l| l.division == Some(d.division));
                cell(r, if has_work || under.is_empty() { 118.0 } else { 230.0 }, true, |c| match (has_work, under.is_empty()) {
                    (true, _) => words(c, fonts, counted(d.total.members, waits), 11.5, Weight::Regular, theme::ink_faint()),
                    (false, true) => words(c, fonts, "No line items", 11.5, Weight::Regular, theme::ink_faint()),
                    (false, false) => long(c, fonts, under.clone(), 11.5, Weight::Regular, theme::ink_faint()),
                });
                cell(r, 130.0, true, |c| match d.total.value {
                    Some(x) => figure(c, fonts, view::money(x), 12.5, Weight::Semibold, d.total.status),
                    None if waits > 0 => figure(c, fonts, "Unknown", 12.5, Weight::Medium, Status::Unknown),
                    None if !under.is_empty() => figure(c, fonts, sum.clone(), 12.5, Weight::Medium, sure),
                    None => words(c, fonts, "None", 12.5, Weight::Regular, theme::ink_faint()),
                });
            });
        }
        if undivided > 0 {
            row(t, false, None, |r| {
                no_mark(r);
                cell(r, 24.0, true, |_| {});
                cell(r, 0.0, false, |c| words(c, fonts, "No division", 12.5, Weight::Medium, theme::ink()));
                cell(r, 118.0, true, |c| words(c, fonts, counted(est.no_division.members, est.no_division.left_out.len()), 11.5, Weight::Regular, theme::ink_faint()));
                cell(r, 130.0, true, |c| figure(c, fonts, est.no_division.value.map(view::money).unwrap_or_else(|| "Unknown".to_string()), 12.5, Weight::Semibold, Status::Unknown));
            });
        }
        // What is carried as an allowance, on a row of its own and named as one: the
        // sixteen, what is in no division and this come to the job cost (call 123).
        if !est.allowance_on.is_empty() {
            let status = if est.allowances.value.is_some() { est.allowances.status } else { Status::Unknown };
            row(t, false, None, |r| {
                no_mark(r);
                cell(r, 24.0, true, |_| {});
                cell(r, 0.0, false, |c| words(c, fonts, "Allowances, no division", 12.5, Weight::Medium, theme::ink()));
                cell(r, 80.0, true, |c| words(c, fonts, view::so_many(est.allowance_on.len(), "allowance"), 11.5, Weight::Regular, theme::ink_faint()));
                cell(r, 130.0, true, |c| figure(c, fonts, est.allowances.value.map(view::money).unwrap_or_else(|| "Unknown".to_string()), 12.5, Weight::Semibold, status));
            });
        }
    });
    // The estimate as an estimator writes it: one line an item, however many pieces of
    // the house it is on. (The sheet below is every piece on its own, which is where a
    // price is typed; read alone it was a list of the model: four footings, four lines.)
    let items = est.by_item();
    if !items.is_empty() {
        table(p, fonts, "By item", format!("{} from {}", view::so_many(items.len(), "item"), view::so_many(est.lines.iter().filter(|l| l.counts()).count(), "line item")), |t| {
            item_rows(t, fonts, doc, est, &items, false);
        });
    }
    // The two boxes on a line hold the longest figure of the whole sheet, so that every division's columns stand in line.
    let quantity_w = column_for(96.0, est.lines.iter().map(quantity_said));
    let unit_w = column_for(108.0, est.lines.iter().map(|l| unit_cost_said(l).0));
    let money_w = money_column(est);
    table(p, fonts, "Line items", view::so_many(est.lines.len(), "line item"), |t| {
        // The lines, division by division; then those in no division. Each division
        // names the columns under its own heading, so there is no row of them up here.
        // Each heading: the division, how many of its line items are priced where only some are (call 332, point 1), what it comes to.
        let mut ordered: Vec<(String, String, String, Status, Vec<&view::SheetLine>)> = Vec::new();
        let part = |t: &view::MoneyTotal| if t.members > 0 && !t.left_out.is_empty() { counted(t.members, t.left_out.len()) } else { String::new() };
        for d in &est.divisions {
            let its: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.division == Some(d.division)).collect();
            if !its.is_empty() {
                let (count, said, status) = match d.total.value {
                    Some(x) => (part(&d.total), view::money(x), d.total.status),
                    None if d.total.left_out.is_empty() => in_no_total(&|l| l.division == Some(d.division)),
                    // It has lines and none of them comes to a figure: "no figure", in
                    // the colour of something not known, as By division above and the
                    // command line say it (R21-11: it read "none", as if it had no work).
                    None => (part(&d.total), "Unknown".to_string(), Status::Unknown),
                };
                ordered.push((format!("Division {}  {}", d.division.number(), d.division.title()), count, said, status, its));
            }
        }
        let undivided: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.division.is_none()).collect();
        if !undivided.is_empty() {
            let (count, said, status) = match est.no_division.value {
                Some(x) => (part(&est.no_division), view::money(x), Status::Unknown),
                None if est.no_division.left_out.is_empty() => in_no_total(&|l| l.division.is_none()),
                None => (part(&est.no_division), "Unknown".to_string(), Status::Unknown),
            };
            ordered.push(("No division".to_string(), count, said, status, undivided));
        }
        for (heading, count, said, status, its) in &ordered {
        // The division and what it comes to, on a row of their own: beside the column
        // names the two were cut short ("THERMAL AND MOISTURE PROT", the total gone;
        // seen in the pictures of 2e6e56f).
        t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(6.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_children(|r| {
            no_mark(r);
            cell(r, 0.0, false, |c| long(c, fonts, heading.to_uppercase(), 11.0, Weight::Semibold, theme::ink()));
            if !count.is_empty() {
                cell(r, if count.len() > 24 { 230.0 } else { 118.0 }, true, |c| long(c, fonts, count.clone(), 11.5, Weight::Regular, theme::ink_faint()));
            }
            cell(r, 130.0, true, |c| figure(c, fonts, said.clone(), 12.5, Weight::Semibold, *status));
        });
        // The name of each column, under every division: the top of the sheet is out
        // of sight once it is scrolled, and a figure with no column named over it
        // could be any of the three (J22B-13).
        header_row(t, fonts, &[("", MARK_W, false), ("Item", 0.0, false), ("Quantity", quantity_w, true), ("Unit cost", unit_w, true), ("Material", money_w, true), ("Labor", money_w, true), ("Sub, general", money_w, true)]);
        let mut last = String::new();
        for l in its.iter().copied() {
            let selected = doc.selected.as_deref() == Some(l.path.as_str());
            if l.path != last {
                last = l.path.clone();
                row(t, selected, Some(l.path.clone()), |r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c| {
                        long(c, fonts, l.element.clone(), 12.5, Weight::Semibold, theme::ink());
                    });
                });
            }
            // An awarded bid's amount is the bid's: nothing of it is typed here (call 538).
            let bid = l.kind == buildos_world::Kind::Bid;
            let priced_row = row_of(t, selected, Some(l.path.clone()), |r| {
                no_mark(r);
                let tag = match (l.class, &l.material) {
                    (_, Some(m)) if !m.is_empty() => format!("made of {m}"),
                    (_, Some(_)) => "Material not entered".to_string(),
                    (Some(c), None) if !matches!(c, Class::Material | Class::Labor) => c.title().to_string(),
                    (None, None) => "Cost type not entered".to_string(),
                    _ => String::new(),
                };
                // What is being typed on this line, if anything is.
                let typing = |field: Entry| match &doc.entry {
                    Some((f, typed)) if *f == field && selected && doc.entry_line.as_deref() == Some(l.description.as_str()) => Some(typed.as_str()),
                    _ => None,
                };
                let (path, line) = (l.path.clone(), l.description.clone());
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(NAME_W), min_width: px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(4.0)), row_gap: px(2.0), overflow: Overflow::clip(), ..default() }).with_children(|c| {
                    c.spawn(text(fonts, l.description.clone(), 12.5, Weight::Regular, if l.off { theme::ink_faint() } else { theme::ink() }));
                    c.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), flex_wrap: FlexWrap::Wrap, row_gap: px(2.0), ..default() }).with_children(|under| {
                        if !tag.is_empty() {
                            under.spawn(Node { align_items: AlignItems::Center, column_gap: px(4.0), min_width: px(0.0), max_width: percent(100.0), ..default() }).with_children(|u| {
                                theme::sure_mark(u, if l.class.is_none() { Status::Unknown } else { Status::Known });
                                long(u, fonts, tag.clone(), 11.0, Weight::Regular, if l.class.is_none() { theme::ink() } else { theme::ink_faint() });
                            });
                        }
                        // Its division, said and changed here. A line with none says so.
                        if bid {
                            words(under, fonts, l.division.map(|d| format!("Div {}", d.number())).unwrap_or_default(), 11.0, Weight::Regular, theme::ink_faint());
                        } else {
                            let (path, line) = (path.clone(), line.clone());
                            // Not entered, it names what is not (call 332, point 3).
                            let said = l.division.map(|d| format!("Div {}", d.number())).unwrap_or_else(|| "Division not entered".to_string());
                            let entered = if l.division.is_some() { Status::Known } else { Status::Unknown };
                            marked(under, entered, |u| editable(u, fonts, format!("Division of {} on {}", l.description, l.element), said, if l.division.is_some() { theme::ink_soft() } else { theme::ink() }, typing(Entry::Division), move |doc| {
                                doc.select(&path);
                                doc.open(Entry::Division, "");
                                doc.entry_line = Some(line.clone());
                            }));
                        }
                        // Its stretch-out, changed here: it belongs to the line.
                        if let Some(so) = &l.stretch_out {
                            under.spawn((text(fonts, "stretch-out", 11.0, Weight::Regular, theme::ink_faint()), TextLayout::no_wrap()));
                            let said = so.value.as_ref().map(|v| units::show_length(v, &so.unit)).unwrap_or_else(|| "Not entered".to_string());
                            let (path, line) = (path.clone(), line.clone());
                            marked(under, so.status, |u| editable(u, fonts, format!("Stretch-out of {} on {}", l.description, l.element), said, theme::ink(), typing(Entry::StretchOut), move |doc| {
                                doc.select(&path);
                                doc.open(Entry::StretchOut, "");
                                doc.entry_line = Some(line.clone());
                            }));
                        }
                        // How fast in-house work goes, said and changed here: hours are
                        // the quantity over it, and a line a library brought has none
                        // until the estimator gives his crew's (call 92).
                        if let Some(rate) = &l.rate {
                            let said = l.rate_said().map(|r| format!("at {r}")).unwrap_or_else(|| "Rate not entered".to_string());
                            let (path, line) = (path.clone(), line.clone());
                            let how = if rate.value.is_some() { rate.status } else { Status::Unknown };
                            marked(under, how, |u| editable(u, fonts, format!("Production rate of {} on {}", l.description, l.element), said, theme::ink(), typing(Entry::Rate), move |doc| {
                                doc.select(&path);
                                doc.open(Entry::Rate, "");
                                doc.entry_line = Some(line.clone());
                            }));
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
                cell(r, quantity_w, true, |c| {
                    // What the line is priced by is changed here, as its price is
                    // beside it (call 125): the field opens with what it is priced by
                    // now, in words.
                    let (path, line) = (l.path.clone(), l.description.clone());
                    theme::sure_mark(c, l.priced.status);
                    if bid {
                        words(c, fonts, quantity_said(l), 12.5, Weight::Regular, theme::ink());
                        return;
                    }
                    editable(c, fonts, format!("Quantity of {} on {}", l.description, l.element), quantity_said(l), theme::ink(), typing(Entry::Quantity), move |doc| {
                        doc.select(&path);
                        let now = doc.job.find(&path).and_then(|e| doc.job.world.get::<buildos_world::Cost>(e)).and_then(|c| c.lines.iter().find(|x| x.description == line).map(|x| x.quantity.replace('_', " "))).unwrap_or_default();
                        doc.open(Entry::Quantity, &now);
                        // It opens holding what the line is priced by now: the first
                        // key typed replaces that, as typing over a filled field does.
                        doc.fresh = true;
                        doc.entry_line = Some(line.clone());
                    });
                });
                cell(r, unit_w, true, |c| {
                    let (said, how) = unit_cost_said(l);
                    theme::sure_mark(c, how);
                    let ink = theme::ink();
                    // A line with a price of its own is priced here. One made of its thing's
                    // material takes its material's price, which is the price list's. One made
                    // of a named material is priced here too: a price typed on it is the line's
                    // own (call 385).
                    if !bid && (l.material.is_none() || l.made_of.is_some()) {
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
                let (said, ink, how) = match (l.off, l.amount.value) {
                    (true, _) => (format!("Off ({})", money(&l.amount).0), theme::ink_faint(), Status::Known),
                    // Under an allowance that stands: what it comes to, in no total.
                    (false, Some(_)) if l.under_allowance || l.under_bid => (format!("({})", money(&l.amount).0), theme::ink_faint(), Status::Known),
                    (false, Some(_)) => (money(&l.amount).0, theme::ink(), l.amount.status),
                    (false, None) => ("Unknown".to_string(), theme::ink(), Status::Unknown),
                };
                for col in [Column::Material, Column::Labor, Column::General] {
                    // A line with no class stands in no column: its amount is said under it.
                    let here = l.class.map(Class::column) == Some(col);
                    cell(r, money_w, true, |c| {
                        if here {
                            theme::sure_mark(c, how);
                            words(c, fonts, said.clone(), 12.5, Weight::Regular, ink);
                        }
                    });
                }
            });
            // The line a price list just priced is the one the sheet goes to.
            if doc.show_line.as_ref().is_some_and(|(path, line)| *path == l.path && *line == l.description) {
                t.commands_mut().entity(priced_row).insert(JustPriced(snap.revision));
            }
            let mut under: Vec<(String, Status)> = Vec::new();
            // What the line itself already says in a field ("no price", "no production
            // rate") is not said again under it: a sheet of nine lines to price was
            // nine lines each red twice (J24B-53).
            let said_on_it = l.amount.value.is_none() && (l.unit_cost.as_ref().is_none_or(|v| v.value.is_none()) || l.rate.as_ref().is_some_and(|r| r.value.is_none()));
            if (l.amount.value.is_none() || !l.amount.note.is_empty()) && !said_on_it {
                under.push((l.amount.note.clone(), if l.amount.value.is_none() { Status::Unknown } else { Status::Assumed }));
            }
            if let Some(said) = l.under_allowance_said() {
                under.push((said.to_string(), Status::Assumed));
            }
            if l.class.is_none() && !l.off {
                under.push((format!("Cost type not entered: not in the recap{}", l.amount.value.map(|_| format!(" ({})", money(&l.amount).0)).unwrap_or_default()), Status::Unknown));
            }
            if !l.quantity.note.is_empty() && l.quantity.value.is_some() {
                under.push((format!("its quantity: {}", l.quantity.note), Status::Assumed));
            }
            for (said, status) in under {
                // A mark for how sure, and the words in ink (A6).
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(7.0) }, column_gap: px(7.0), align_items: AlignItems::Center, ..default() }).with_children(|u| {
                    theme::sure_mark(u, status);
                    u.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), ..default() }).with_child(text(fonts, said, 11.5, Weight::Regular, theme::ink_soft()));
                });
            }
        }
        }
        row(t, false, None, |r| {
            no_mark(r);
            // What each column holds is said: the recap has a row for each cost type,
            // and "Labor none" stood over a LABOR column of supervision's money (J24B-32).
            cell(r, 0.0, false, |c| {
                c.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(5.0)), row_gap: px(1.0), ..default() }).with_children(|c| {
                    words(c, fonts, "Totals", 12.5, Weight::Semibold, theme::ink());
                    c.spawn(text(fonts, "Labor: labor, fabrication and supervision. Sub, general: subcontract and general conditions.", 11.0, Weight::Regular, theme::ink_faint()));
                });
            });
            cell(r, 96.0, true, |_| {});
            cell(r, 108.0, true, |_| {});
            for col in [Column::Material, Column::Labor, Column::General] {
                let total = est.columns.iter().find(|x| x.0 == col).map(|x| &x.1);
                cell(r, money_w, true, |c| {
                    c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, padding: UiRect::axes(px(0.0), px(5.0)), ..default() }).with_children(|c| {
                        words(c, fonts, match col { Column::Material => "MATERIAL", Column::Labor => "LABOR", Column::General => "SUB, GENERAL" }, 11.0, Weight::Semibold, theme::ink_faint());
                        match total.and_then(|t| t.value.map(|x| (x, t.status))) {
                            Some((x, status)) => figure(c, fonts, view::money(x), 12.5, Weight::Semibold, status),
                            None => words(c, fonts, if total.is_some_and(|t| !t.left_out.is_empty()) { "Unknown" } else { "None" }, 12.5, Weight::Semibold, theme::ink_faint()),
                        }
                    });
                });
            }
        });
    });
    let made: Vec<&view::SheetLine> = est.lines.iter().filter(|l| l.material.is_some() && l.counts()).collect();
    if !made.is_empty() && !est.suppliers.is_empty() {
        table(p, fonts, "Quotes", format!("{} with material", view::so_many(made.len(), "line item")), |t| {
            let width = if est.suppliers.len() > 3 { 96.0 } else { 118.0 };
            let mut columns: Vec<(&str, f32, bool)> = vec![("", MARK_W, false), ("Item", 0.0, false), ("Ours", width, true)];
            columns.extend(est.suppliers.iter().map(|s| (s.as_str(), width, true)));
            header_row(t, fonts, &columns);
            for l in &made {
                row(t, doc.selected.as_deref() == Some(l.path.as_str()), Some(l.path.clone()), |r| {
                    no_mark(r);
                    named(r, fonts, format!("{}: {}", l.element, l.description), theme::ink(), l.material.clone().unwrap_or_default(), theme::ink_faint());
                    let (said, status) = money(&l.amount);
                    cell(r, width, true, |c| figure(c, fonts, said, 12.5, Weight::Medium, status));
                    for s in &est.suppliers {
                        cell(r, width, true, |c| match l.quotes.get(s) {
                            // In no total (call 538).
                            Some(d) if view::held(d) => figure(c, fonts, "Held", 12.5, Weight::Regular, Status::Unknown),
                            Some(d) => {
                                let (said, status) = money(d);
                                figure(c, fonts, said, 12.5, Weight::Regular, status)
                            }
                            None => figure(c, fonts, "No quote", 12.5, Weight::Regular, Status::Unknown),
                        });
                    }
                });
            }
            let totals: Vec<&view::MoneyTotal> = std::iter::once(&est.at_generic).chain(est.at_supplier.iter().map(|x| &x.1)).collect();
            // What takes each yard's lines to the whole sheets and rolls it bills (call 538).
            if est.suppliers.iter().any(|s| view::to_whole(est, s, false).is_some()) {
                row(t, false, None, |r| {
                    no_mark(r);
                    cell(r, 0.0, false, |c| words(c, fonts, buildos_world::export::TO_WHOLE, 11.5, Weight::Regular, theme::ink_soft()));
                    cell(r, width, true, |_| {});
                    for s in &est.suppliers {
                        let to = view::to_whole(est, s, false).map(view::money).unwrap_or_default();
                        cell(r, width, true, |c| words(c, fonts, to, 11.5, Weight::Regular, theme::ink_soft()));
                    }
                });
            }
            row(t, false, None, |r| {
                no_mark(r);
                cell(r, 0.0, false, |c| words(c, fonts, "Total", 12.5, Weight::Semibold, theme::ink()));
                for (i, total) in totals.iter().enumerate() {
                    // A supplier who has quoted none of these reads "No quote"; one who quoted and whose total cannot be worked, "Unknown"
                    // (call 332, point 10); our own column, as every column of money (call 290).
                    let quoted = i > 0 && est.suppliers.get(i - 1).is_some_and(|s| made.iter().any(|l| l.quotes.get(s).is_some_and(|d| !view::held(d))));
                    let none = if i > 0 { if quoted { "Unknown" } else { "No quote" } } else if total.left_out.is_empty() { "None" } else { "Unknown" };
                    cell(r, width, true, |c| match total.value {
                        Some(x) => figure(c, fonts, view::money(x), 12.5, Weight::Semibold, total.status),
                        None => words(c, fonts, none, 12.5, Weight::Semibold, theme::ink_faint()),
                    });
                }
            });
            // A total over fewer lines is not the same job: each says how many it is over.
            row(t, false, None, |r| {
                no_mark(r);
                cell(r, 0.0, false, |c| words(c, fonts, "Line items in total", 11.5, Weight::Regular, theme::ink_soft()));
                for total in &totals {
                    let short = total.members < made.len();
                    cell(r, width, true, |c| figure(c, fonts, format!("{} of {}", total.members, made.len()), 11.5, Weight::Regular, if short { Status::Unknown } else { Status::Known }));
                }
            });
            // What a column's total does not hold, said as the Recap says it, with the total's name (call 345: it read "{supplier} excludes").
            for (s, total) in std::iter::once(("Ours", &est.at_generic)).chain(est.at_supplier.iter().map(|(s, t)| (s.as_str(), t))) {
                for (who, why) in &total.left_out {
                    t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(2.0), bottom: px(4.0) }, ..default() }).with_child(text(fonts, format!("Not in {s} total: {who}: {why}"), 11.5, Weight::Regular, theme::ink_soft()));
                }
            }
        });
    }
}

/// Where an item with no figure is, and what it waits for besides a unit cost: "wall 1, wall 2, wall 3 and 1 more. Production rate not entered."
fn waits_said(est: &view::Estimate, item: &ItemKey) -> String {
    let its: Vec<&view::SheetLine> = est.lines.iter().filter(|l| item.holds(l) && l.counts() && (l.amount.value.is_none() || l.class.is_none())).collect();
    let mut on: Vec<&str> = Vec::new();
    for l in &its {
        if !on.contains(&l.element.as_str()) {
            on.push(&l.element);
        }
    }
    let more = on.len().saturating_sub(3);
    let mut said = on.iter().take(3).copied().collect::<Vec<_>>().join(", ");
    if more > 0 {
        said.push_str(&format!(" and {more} more"));
    }
    for (what, waits) in [
        ("Production rate not entered", its.iter().any(|l| l.rate.as_ref().is_some_and(|r| r.value.is_none()))),
        ("Cost type not entered", its.iter().any(|l| l.class.is_none())),
        ("Material not entered", its.iter().any(|l| l.material.as_deref() == Some(""))),
    ] {
        if waits {
            said.push_str(&format!(". {what}"));
        }
    }
    said
}

/// The rows of By item, division by division; `waiting`: of the list of what is not priced, where each says where it is.
fn item_rows(t: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, est: &view::Estimate, items: &[view::ItemTotal], waiting: bool) {
    let quantity_w = column_for(104.0, items.iter().filter_map(|it| Some(format!("{} {}", it.quantity_said()?, it.unit))));
    let mut division: Option<Option<u8>> = None;
    for it in items {
        let d = it.division.map(|d| d.number());
        if division != Some(d) {
            division = Some(d);
            let heading = it.division.map(|d| format!("Division {}  {}", d.number(), d.title())).unwrap_or_else(|| "No division".to_string());
            t.spawn((Node { align_items: AlignItems::Center, column_gap: px(12.0), flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::FlexEnd, padding: UiRect::axes(px(16.0), px(6.0)), border: UiRect::bottom(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_children(|r| {
                no_mark(r);
                cell(r, 0.0, false, |c| long(c, fonts, heading.to_uppercase(), 11.0, Weight::Semibold, theme::ink()));
                // What the division comes to, as By division above has it.
                let total = match it.division {
                    Some(d) => est.divisions.iter().find(|x| x.division == d).map(|x| &x.total),
                    None => Some(&est.no_division),
                };
                if let Some((x, status)) = total.and_then(|t| t.value.map(|x| (x, t.status))) {
                    cell(r, 130.0, true, |c| figure(c, fonts, view::money(x), 12.5, Weight::Semibold, status));
                }
            });
            // The name of each column, under every division, as Line items has them (call 332, point 4: "$0.50", "2 places" and
            // "180.00 SF" stood unnamed).
            header_row(t, fonts, &[("", MARK_W, false), ("Item", 0.0, false), ("Places", 62.0, true), ("Quantity", quantity_w, true), ("Unit cost", 108.0, true), ("Total", 112.0, true)]);
        }
        let key = ItemKey::of(it);
        row(t, false, None, |r| {
            no_mark(r);
            if waiting {
                // Where it is, and what else it waits for: the lines themselves are on the whole estimate.
                r.spawn(Node { flex_grow: 1.0, flex_basis: px(NAME_W), min_width: px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(5.0)), row_gap: px(1.0), overflow: Overflow::clip(), ..default() }).with_children(|c| {
                    c.spawn(text(fonts, it.description.clone(), 12.5, Weight::Medium, theme::ink()));
                    c.spawn(text(fonts, waits_said(est, &key), 11.0, Weight::Regular, theme::ink_faint()));
                });
            } else {
                cell(r, 0.0, false, |c| long(c, fonts, it.description.clone(), 12.5, Weight::Medium, theme::ink()));
            }
            cell(r, 62.0, true, |c| words(c, fonts, if it.places == 1 { String::new() } else { format!("{} places", it.places) }, 11.0, Weight::Regular, theme::ink_faint()));
            cell(r, quantity_w, true, |c| match it.quantity_said() {
                // A count of whole things is written whole: 9 EA, not 9.00 EA;
                // the rest to the places it needs (`ItemTotal::quantity_said`).
                Some(q) => figure(c, fonts, format!("{q} {}", it.unit), 12.5, Weight::Regular, it.quantity_status),
                None => figure(c, fonts, "Unknown", 11.5, Weight::Regular, Status::Unknown),
            });
            cell(r, 108.0, true, |c| {
                let none = it.priced_places == 0;
                // No place of it priced: the line item's own words, "Not priced" (call 345: the model's "no price" stood here).
                let said = if none { "Not priced".to_string() } else { it.no_one_price_said() };
                let ink = if none { theme::figure_ink(Status::Unknown) } else { theme::ink_faint() };
                if let Some(x) = it.unit_cost {
                    words(c, fonts, format!("${}", view::rate(x)), 12.5, Weight::Regular, theme::ink_soft());
                } else if est.lines.iter().any(|l| key.holds(l) && takes_a_price(l)) {
                    // Typed here, it is the price of the item on every line that has none (call 464, C).
                    let typed = match &doc.entry {
                        Some((Entry::ItemCost, typed)) if doc.item_typed.as_ref() == Some(&key) => Some(typed.as_str()),
                        _ => None,
                    };
                    let key = key.clone();
                    let name = format!("Unit cost on every line: {}", it.description);
                    let field = |c: &mut ChildSpawnerCommands| {
                        editable(c, fonts, name, said, ink, typed, move |doc| {
                            // Another item's price half typed is said to be let go.
                            if doc.item_typed.as_ref() != Some(&key) {
                                doc.letting_go(None);
                            }
                            doc.open(Entry::ItemCost, "");
                            doc.item_typed = Some(key.clone());
                        });
                    };
                    if none {
                        marked(c, Status::Unknown, field);
                    } else {
                        field(c);
                    }
                } else if none {
                    figure(c, fonts, said, 11.0, Weight::Regular, Status::Unknown);
                } else {
                    long(c, fonts, said, 11.0, Weight::Regular, ink);
                }
            });
            cell(r, 112.0, true, |c| match it.amount.value {
                Some(x) => figure(c, fonts, view::money(x), 12.5, Weight::Semibold, it.amount.status),
                None => figure(c, fonts, "Unknown", 12.5, Weight::Medium, Status::Unknown),
            });
        });
    }
}

/// The job priced both ways. Every figure is the world's (`view::pricing`); nothing is
/// added up here.
fn money(p: &mut ChildSpawnerCommands, fonts: &Fonts, doc: &Doc, snap: &Snapshot) {
    let Some(pricing) = &snap.pricing else { return };
    if pricing.elements.is_empty() {
        nothing(p, fonts, "Nothing in this job has an allowance or a line item. Select something in the model and press B to give it an allowance.");
        return;
    }
    table(p, fonts, "Allowance against detail", view::so_many(pricing.elements.len(), "item"), |t| {
        header_row(t, fonts, &[("", MARK_W, false), ("Item", 0.0, false), ("Unit", 110.0, true), ("Allowance", 110.0, true), ("Detail", 110.0, true), ("Total", 90.0, true), ("Difference", 170.0, true)]);
        for e in &pricing.elements {
            let selected = doc.selected.as_deref() == Some(e.path.as_str());
            let worst = [&e.allowance, &e.detail].iter().filter_map(|d| d.as_ref()).map(|d| d.status).max().unwrap_or(Status::Unknown);
            row(t, selected, Some(e.path.clone()), |r| {
                if e.allowance.is_none() && e.detail.is_none() {
                    cell(r, MARK_W, false, |c| theme::sure_mark(c, worst));
                } else {
                    no_mark(r);
                }
                cell(r, 0.0, false, |c| {
                    long(c, fonts, e.name.clone(), 12.5, Weight::Medium, theme::ink());
                    // Its second name only where it has one that is not the first
                    // again (J22B-15: every row read "south wall  south wall", cut short).
                    if theme::spoken(&e.path) != e.name {
                        long(c, fonts, e.path.clone(), 11.0, Weight::Regular, theme::ink_faint());
                    }
                });
                cell(r, 110.0, true, |c| match &e.figure {
                    Some((_, unit, d)) => figure(c, fonts, amount(d.value, 2, unit), 12.5, Weight::Regular, d.status),
                    None => words(c, fonts, "nothing", 12.5, Weight::Regular, theme::ink_faint()),
                });
                for (d, width, weight) in [(&e.allowance, 110.0, Weight::Regular), (&e.detail, 110.0, Weight::Medium)] {
                    let (said, status) = dollars(d.as_ref());
                    cell(r, width, true, |c| match d {
                        None => words(c, fonts, said, 12.5, weight, theme::ink_faint()),
                        Some(_) => figure(c, fonts, said, 12.5, weight, status),
                    });
                }
                cell(r, 90.0, true, |c| match e.detail_rate.as_ref().and_then(|d| d.value.map(|x| (x, d))) {
                    Some((x, d)) => figure(c, fonts, format!("${} / {}", view::figure(x, 2), d.unit.trim_start_matches("$/")), 12.5, Weight::Regular, d.status),
                    None => words(c, fonts, "", 12.5, Weight::Regular, theme::ink_faint()),
                });
                cell(r, 170.0, true, |c| match (e.difference.as_ref().and_then(|d| d.value.map(|x| (x, d.status))), e.difference_percent.as_ref().and_then(|d| d.value)) {
                    (Some((x, status)), pct) => {
                        let word = if x > 0.0 { "over" } else if x < 0.0 { "under" } else { "even" };
                        figure(c, fonts, format!("${} {word}{}", view::figure(x.abs(), 2), pct.map(|v| format!("  {} %", view::figure(v, 2))).unwrap_or_default()), 12.5, Weight::Regular, status)
                    }
                    _ => words(c, fonts, "", 12.5, Weight::Regular, theme::ink_faint()),
                });
            });
            // A room's lines that its allowance does not stand in for are in its detail and not in its difference (call 539).
            if let Some(said) = e.beside_said() {
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(7.0) }, ..default() }).with_child(text(fonts, theme::capital(&said), 11.5, Weight::Regular, theme::ink_soft()));
            }
            // Why a figure is missing is said under the element, not left for a tooltip.
            for d in [&e.allowance, &e.detail].iter().filter_map(|d| d.as_ref()).filter(|d| d.value.is_none()) {
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(7.0) }, ..default() }).with_child(text(fonts, d.note.clone(), 11.5, Weight::Regular, theme::ink_soft()));
            }
        }
    });
    table(p, fonts, "The job", String::new(), |t| {
        let line = |t: &mut ChildSpawnerCommands, name: &str, total: &view::MoneyTotal, none: &str| {
            row(t, false, None, |r| {
                no_mark(r);
                cell(r, 0.0, false, |c| {
                    words(c, fonts, name, 12.5, Weight::Semibold, theme::ink());
                    words(c, fonts, match total.value { Some(_) => format!("over {} item{}", total.members, if total.members == 1 { "" } else { "s" }), None => none.to_string() }, 11.5, Weight::Regular, theme::ink_faint());
                });
                cell(r, 260.0, true, |c| of_it(c, fonts, of_it_said(total)));
                cell(r, 130.0, true, |c| match total.value {
                    Some(x) => figure(c, fonts, view::money(x), 13.5, Weight::Semibold, total.status),
                    None if total.left_out.is_empty() => words(c, fonts, "None", 13.5, Weight::Semibold, theme::ink_faint()),
                    None => figure(c, fonts, "Unknown", 13.5, Weight::Semibold, Status::Unknown),
                });
            });
            for (path, why) in &total.left_out {
                t.spawn(Node { padding: UiRect { left: px(35.0), right: px(16.0), top: px(0.0), bottom: px(6.0) }, ..default() }).with_child(text(fonts, format!("Not in {}: {path}: {why}", name.to_lowercase()), 11.5, Weight::Regular, theme::ink_soft()));
            }
        };
        line(t, "Allowances", &pricing.allowance, "no allowance is priced");
        line(t, "Detail", &pricing.detail, "nothing has a detail that is whole");
        row(t, false, None, |r| {
            cell(r, MARK_W, false, |c| theme::sure_mark(c, pricing.both.map(|b| b.2).unwrap_or(Status::Unknown)));
            cell(r, 0.0, false, |c| match pricing.both {
                None => words(c, fonts, "Like for like: nothing has both an allowance and a whole detail", 12.5, Weight::Regular, theme::ink_soft()),
                Some(((a, _), (d, _), _, n)) => {
                    // The difference and the percentage are the model's (`like_for_like`).
                    let (diff, percent) = pricing.like_for_like().unwrap_or((0.0, None));
                    let said = if diff == 0.0 {
                        "the detail is the same".to_string()
                    } else {
                        let pct = percent.map(|p| format!(" ({} %)", view::figure(p, 2))).unwrap_or_default();
                        format!("the detail is ${} {}{pct}", view::figure(diff.abs(), 2), if diff > 0.0 { "over" } else { "under" })
                    };
                    long(c, fonts, format!("Like for like, over the {n} with both: allowances ${}, detail ${}: {said}", view::figure(a, 2), view::figure(d, 2)), 12.5, Weight::Medium, theme::ink())
                }
            });
        });
        if !pricing.not_priced.is_empty() {
            let n: usize = pricing.not_priced.iter().map(|x| x.1).sum();
            // Counted as the Estimate tab counts them: "5 eaves", not "5 eave".
            let kinds: Vec<String> = pricing.not_priced.iter().map(|(k, n)| k.so_many(*n)).collect();
            t.spawn(Node { padding: UiRect::axes(px(16.0), px(9.0)), ..default() }).with_child(text(fonts, format!("{n} with no line items ({})", kinds.join(", ")), 11.5, Weight::Regular, theme::ink_faint()));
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
                    theme::sure_mark(h, t.flag);
                    long(h, fonts, t.name.clone(), 14.0, Weight::Semibold, theme::ink());
                    // What kind of system it is, unless its name already says so.
                    if !t.classification.eq_ignore_ascii_case(&t.name) {
                        h.spawn(text(fonts, t.classification.clone(), 12.0, Weight::Regular, theme::ink_faint()));
                    }
                    h.spawn(Node { flex_grow: 1.0, ..default() });
                    h.spawn(text(fonts, format!("{} straight pieces", t.runs.members), 12.0, Weight::Regular, theme::ink_faint()));
                    if t.runs.members == 0 {
                        h.spawn(text(fonts, total(&t.runs), 13.0, Weight::Semibold, theme::ink_faint()));
                    } else {
                        figure(h, fonts, total(&t.runs), 13.0, Weight::Semibold, t.runs.status);
                    }
                })
                .observe(move |press: On<PointerClick>, mut doc: ResMut<Doc>| {
                    if press.button == PointerButton::Primary && !path.is_empty() && !doc.field_in_the_way() {
                        doc.select(&path);
                    }
                });
            if !t.lines.is_empty() {
                header_row(c, fonts, &[("", MARK_W, false), ("Run", 0.0, false), ("Size", 170.0, false), ("Pieces", 50.0, true), ("", 80.0, true), ("Length", 120.0, true)]);
                for line in &t.lines {
                    row(c, false, None, |r| {
                        no_mark(r);
                        cell(r, 0.0, false, |d| words(d, fonts, theme::kind_name(line.kind), 12.5, Weight::Medium, theme::ink()));
                        cell(r, 170.0, false, |d| {
                            theme::sure_mark(d, line.size_status);
                            long(d, fonts, line.size.clone(), 12.5, Weight::Regular, theme::ink());
                        });
                        cell(r, 50.0, true, |d| words(d, fonts, line.length.members.to_string(), 12.5, Weight::Regular, theme::ink_soft()));
                        cell(r, 80.0, true, |_| {});
                        cell(r, 120.0, true, |d| summed(d, fonts, &line.length, 12.5, Weight::Medium));
                    });
                }
            }
            for (kind, what, count, status) in &t.fittings {
                row(c, false, None, |r| {
                    cell(r, MARK_W, false, |d| theme::sure_mark(d, *status));
                    cell(r, 0.0, false, |d| long(d, fonts, what.clone(), 12.5, Weight::Medium, theme::ink()));
                    cell(r, 170.0, false, |d| words(d, fonts, kind.map(|k| k.title()).unwrap_or("Fitting"), 12.5, Weight::Regular, theme::ink_soft()));
                    cell(r, 50.0, true, |_| {});
                    cell(r, 80.0, true, |_| {});
                    cell(r, 120.0, true, |d| words(d, fonts, format!("{count} EA"), 12.5, Weight::Medium, theme::ink()));
                });
            }
            for (kind, what, count, status) in &t.placed {
                row(c, false, None, |r| {
                    cell(r, MARK_W, false, |d| theme::sure_mark(d, *status));
                    cell(r, 0.0, false, |d| long(d, fonts, what.clone(), 12.5, Weight::Medium, theme::ink()));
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
    table(p, fonts, "Line items", format!("on {}", el.name), |t| {
        for name in names {
            t.spawn((Node { padding: UiRect::axes(px(16.0), px(8.0)), border: UiRect::vertical(px(1.0)), ..default() }, BackgroundColor(theme::panel_alt()), BorderColor::all(theme::hairline()))).with_child(text(fonts, name, 12.5, Weight::Semibold, theme::ink()));
            for r in costed.iter().filter(|r| r.label.split_once(": ").is_some_and(|x| x.1 == name)) {
                let what = r.label.split_once(": ").map(|x| x.0).unwrap_or("");
                row(t, false, None, |c| {
                    no_mark(c);
                    cell(c, 110.0, false, |d| words(d, fonts, what, 12.5, if r.derived { Weight::Medium } else { Weight::Regular }, if r.derived { theme::ink() } else { theme::ink_soft() }));
                    cell(c, 120.0, true, |d| figure(d, fonts, shown(r), 12.5, Weight::Medium, r.status));
                    cell(c, 0.0, false, |d| {
                        // The reason wraps within the panel and is never cut at its right edge (call 332, point 11).
                        d.spawn(Node { flex_grow: 1.0, flex_basis: px(0.0), min_width: px(0.0), padding: UiRect::vertical(px(4.0)), ..default() }).with_child(text(fonts, if r.note.is_empty() { r.basis.clone() } else { format!("{}  ({})", r.basis, r.note) }, 11.5, Weight::Regular, theme::ink_faint()));
                    });
                });
            }
        }
    });
}

/// What is bought whole, as the Recap's rows (call 464 part D): the sum and what it is of, then the first three materials
/// and how many more. Each: what it is, the words beside it, its dollars, how sure.
fn bought_whole_rows(recap: &[(String, Option<f64>, Status, String)]) -> Vec<(String, String, String, Status)> {
    let mut rows: Vec<(String, String, String, Status)> = recap
        .iter()
        .take(4)
        .map(|(what, dollars, status, said)| (what.clone(), said.clone(), dollars.map(view::money).unwrap_or_else(|| "Unknown".to_string()), if dollars.is_some() { *status } else { Status::Unknown }))
        .collect();
    if let (Some(more @ 1..), Some(last)) = (recap.len().checked_sub(4), rows.last_mut()) {
        last.1 = format!("{}; and {more} more", last.1);
    }
    rows
}

#[cfg(test)]
#[path = "sheet_495l.rs"]
mod w495l_tests;

#[cfg(test)]
mod tests {
    /// Call 490, point 1 (pricedcardw): "Priced as" opened its list at the foot of the Estimate with half of it under the window's edge. The
    /// sheet goes on far enough to show the list's foot, and never so far that the line it opened under is lost.
    #[test]
    fn a_list_just_opened_is_brought_into_view() {
        // The picture that failed: the sheet from 117 to 920 dots, the list from 781 to 1,112 (thirteen assemblies under one group).
        // Its foot is 192 below the sheet's, and 12 of room: 204. The line it opened under stays: 781 - 40 - 117 = 624 to spare.
        assert_eq!(super::opened_shift((781.0, 1112.0), (117.0, 920.0)), 204.0);
        // Whole in view already: the sheet does not move.
        assert_eq!(super::opened_shift((300.0, 620.0), (117.0, 920.0)), 0.0);
        // A list longer than the sheet: it goes on only until the line it opened under is at the head (781 - 40 - 117).
        assert_eq!(super::opened_shift((781.0, 1900.0), (117.0, 920.0)), 624.0);
        // Opened right at the head with its foot below: nothing to spare above, so it stays.
        assert_eq!(super::opened_shift((140.0, 1000.0), (117.0, 920.0)), 0.0);
    }

    use super::*;

    /// Call 464 part D: what is bought whole is on the screen's recap as the workbook has it, the first three materials by name.
    #[test]
    fn what_is_bought_whole_is_on_the_recap() {
        assert!(bought_whole_rows(&[]).is_empty(), "nothing bought whole, no row");
        let of = |what: &str, dollars: Option<f64>, status: Status, said: &str| (what.to_string(), dollars, status, said.to_string());
        let recap = [
            of("Bought whole", Some(61.9), Status::Assumed, "4 materials sold whole; not in the price"),
            of("Vapor barrier", Some(40.0), Status::Assumed, "1 roll, 0.381 worked out"),
            of("Paint", Some(12.5), Status::Known, "3 gal, 2.4 worked out"),
            of("Joint compound", None, Status::Known, "2 box, 1.1 worked out"),
            of("Nails", Some(9.4), Status::Known, "1 box, 0.5 worked out"),
        ];
        let rows = bought_whole_rows(&recap);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0], ("Bought whole".into(), "4 materials sold whole; not in the price".into(), "$61.90".into(), Status::Assumed));
        assert_eq!(rows[3], ("Joint compound".into(), "2 box, 1.1 worked out; and 1 more".into(), "Unknown".into(), Status::Unknown));
        assert_eq!(bought_whole_rows(&recap[..4])[3].1, "2 box, 1.1 worked out");
    }

    /// The sample house's tabs: Estimate 4 digits, Budget, Verify in field, Clashes, Layouts, Building, Roof, Mechanical, Electrical, Plumbing.
    fn sample() -> Vec<(usize, usize)> {
        vec![(8, 3), (6, 2), (15, 2), (7, 2), (7, 1), (8, 2), (4, 2), (10, 2), (10, 2), (8, 2)]
    }

    /// Call 332, points 1, 2 and 5: one count of line items on every table of the Estimate tab, and an empty value's word with a capital.
    /// The dampproofing of the assembled sample's foundation walls marked with no price, but on the first of them.
    fn dampproofing_priced_once() -> (Job, ItemKey, usize) {
        let mut job = buildos_world::sample::house_assembled();
        job.derive();
        let lines: Vec<(String, bool)> = view::estimate(&mut job).lines.iter().filter(|l| l.description == "Dampproofing, outside face" && !l.off).map(|l| (l.path.clone(), l.material.is_some())).collect();
        assert!(lines.len() > 2 && lines.iter().all(|l| !l.1), "the sample's dampproofing is on several walls, each priced on its own line: {lines:?}");
        for (path, _) in &lines[1..] {
            job.set_on_line(path, "unit_cost", Some("Dampproofing, outside face"), None, Status::Unknown, "a test").unwrap();
        }
        job.set_on_line(&lines[0].0, "unit_cost", Some("Dampproofing, outside face"), Some("9.99"), Status::Known, "a test").unwrap();
        job.derive();
        let it = view::estimate(&mut job).by_item().into_iter().find(|i| i.description == "Dampproofing, outside face").unwrap();
        (job, ItemKey::of(&it), lines.len())
    }

    #[test]
    fn a_price_typed_on_an_item_goes_on_every_line_with_none_and_leaves_one_that_has_its_own() {
        let (mut job, item, n) = dampproofing_priced_once();
        let done = price_item(&mut job, &item, "4").unwrap();
        assert_eq!((done.took, done.kept, done.others, done.no_rate, done.at.as_str()), (n - 1, 1, 0, 0, "$4.00/SF"));
        assert_eq!(done.said("Dampproofing, outside face"), format!("Dampproofing, outside face: $4.00/SF on {}. 1 had a price and keeps it.", view::so_many(n - 1, "line")));
        let costs: Vec<(f64, Status)> = view::estimate(&mut job).lines.iter().filter(|l| l.description == "Dampproofing, outside face").filter_map(|l| l.unit_cost.as_ref()).filter_map(|v| v.value.map(|x| (x, v.status))).collect();
        assert_eq!(costs.iter().filter(|c| **c == (4.0, Status::Assumed)).count(), n - 1, "typed, so Assumed: {costs:?}");
        assert_eq!(costs.iter().filter(|c| **c == (9.99, Status::Known)).count(), 1);
        // Nothing waits any more: said, and nothing is changed.
        assert!(price_item(&mut job, &item, "5").is_err());
    }

    /// Lines made of a material that has no price: the price is the material's, set once, and every line made of it takes it.
    #[test]
    fn a_price_typed_on_an_item_made_of_a_material_prices_the_material() {
        let mut job = buildos_world::sample::house_assembled();
        let siding = |job: &mut Job| view::estimate(job).lines.into_iter().filter(|l| l.description == "Lap siding" && !l.off).collect::<Vec<_>>();
        let material = siding(&mut job)[0].material.clone().unwrap();
        buildos_world::pricelist::set_price(&mut job, &material, None, None, buildos_world::editing::Entered { status: Status::Unknown, source: "a test" }).unwrap();
        job.derive();
        let bare = siding(&mut job);
        assert!(bare.len() > 2 && bare.iter().all(|l| takes_a_price(l) && l.material.as_deref() == Some(material.as_str())));
        let it = view::estimate(&mut job).by_item().into_iter().find(|i| i.description == "Lap siding").unwrap();
        let done = price_item(&mut job, &ItemKey::of(&it), "4").unwrap();
        assert_eq!((done.took, done.kept, done.at.as_str()), (bare.len(), 0, "$4.00/SF"));
        let now = siding(&mut job);
        assert!(now.iter().all(|l| l.unit_cost.as_ref().and_then(|v| v.value) == Some(4.0) && l.material == bare[0].material), "each follows the material still");
    }

    #[test]
    fn a_price_that_cannot_be_read_changes_no_line() {
        let (mut job, item, _) = dampproofing_priced_once();
        let was = buildos_world::file::save(&mut job);
        for typed in ["four", "", "4/LF"] {
            assert!(price_item(&mut job, &item, typed).is_err(), "{typed:?}");
        }
        assert!(buildos_world::file::save(&mut job) == was, "the job is as it was");
    }

    #[test]
    fn a_price_is_so_far_only_with_a_figure_and_something_left_out_and_lines_put_on_bare_are_counted() {
        let (mut job, _, n) = dampproofing_priced_once();
        let est = view::estimate(&mut job);
        assert_eq!(est.job_cost.left_out.iter().filter(|l| l.0.contains("Dampproofing, outside face")).count(), n - 1);
        assert_eq!(price_label(&est, &Snapshot::default()), if est.price.value.is_some() { "Price so far" } else { "Price" });
        // No line is new: none is counted as put on, though some have no price.
        assert_eq!(added_bare_said(&est, &mut job), None);
        let bare = view::estimate(&mut Job::new("empty", "a test", "2026-12-25"));
        assert_eq!(added_bare(&bare, &mut job), est.lines.iter().filter(|l| !l.off && l.amount.value.is_none()).count());
    }

    /// Contract 498S, point 4. By hand, a sheet that ends at 372: the line at the foot takes 32 and 4 over it, so a Price line that ends at 336 is seen
    /// with it there and is not said twice; one that ends at 337 is not. Asked with the line standing, the sheet ends at 336 and the answers are the same.
    #[test]
    fn the_price_stands_at_the_foot_while_its_own_line_is_below() {
        for (row, want) in [(300.0, false), (336.0, false), (372.0, false), (373.0, true), (900.0, true)] {
            assert_eq!(price_foot_wanted(row, 372.0, false), want, "{row}");
            assert_eq!(price_foot_wanted(row, 336.0, true), want, "{row}, with the line standing");
        }
    }

    /// The line at the foot is on the Estimate alone, with the recap's own word and figure.
    #[test]
    fn the_line_at_the_foot_says_the_recaps_price() {
        let mut world = drawn(buildos_world::sample::house_priced(), Tab::Estimate, Vec::new());
        let own = world.query_filtered::<Entity, With<PriceRow>>().single(&world).expect("the recap's Price line");
        let foot = world.query_filtered::<Entity, With<PriceFoot>>().single(&world).expect("the line at the foot");
        let said = |world: &mut World, e: Entity| lettering(world, e).into_iter().filter(|(t, _)| !t.is_empty()).collect::<Vec<_>>();
        let (own, foot) = (said(&mut world, own), said(&mut world, foot));
        assert_eq!(foot, own);
        let mut world = drawn(buildos_world::sample::house_priced(), Tab::Building, Vec::new());
        assert_eq!(world.query_filtered::<Entity, With<PriceFoot>>().iter(&world).count(), 0);
    }

    #[test]
    fn a_count_of_line_items_reads_one_way_and_an_empty_value_starts_with_a_capital() {
        assert_eq!(counted(3, 0), "3 line items");
        assert_eq!(counted(1, 0), "1 line item");
        assert_eq!(counted(0, 2), "2 not priced");
        assert_eq!(counted(1, 2), "1 priced, 2 not");
        assert_eq!(counted(0, 0), "", "no line items: nothing is said");
        assert_eq!(amount(None, 2, "SF"), "Unknown");
        assert_eq!(amount(Some(180.0), 2, "SF"), "180.00 SF");
        assert_eq!(capital_empty("unknown hr".to_string()), "unknown hr", "only the empty value's word alone is changed");
    }

    /// Call 472, point 3 (G16): the ten tabs stand on one line at 880. By hand: each tab is 8 of padding, 6 of gaps, 7 a letter and 6.2 a digit;
    /// the sample's 83 letters and 20 digits come to 140 + 581 + 124 = 845 against 880 - 24 = 856. (At 8 of padding each side, 925: two lines.)
    #[test]
    fn the_tabs_of_the_sample_house_wrap_onto_a_second_line_at_880_and_stand_on_one_in_a_wide_window() {
        assert_eq!(tab_lines(&sample(), 880.0, 1.0), 1, "ten tabs fit in 880");
        assert_eq!(tab_lines(&sample(), 2000.0, 1.0), 1);
        assert_eq!(tab_lines(&[], 880.0, 1.0), 0, "no tabs, no line");
        assert_eq!(tab_lines(&[(8, 3)], 880.0, 1.0), 1);
    }

    #[test]
    fn larger_lettering_wraps_the_tabs_onto_more_lines_and_none_is_ever_cut_off() {
        let mut last = 0;
        for scale in [1.0, 1.15, 1.3, 1.5] {
            let n = tab_lines(&sample(), 880.0, scale);
            assert!(n >= last && n >= if scale > 1.0 { 2 } else { 1 }, "scale {scale}: {n} lines after {last}");
            last = n;
        }
        // (Worked by hand: at the largest step the room is 880 / 1.5 - 24 = 562 units; the tabs come to 845, which lie in two lines.)
        assert_eq!(last, 2, "at the largest lettering the row is still two lines");
        // A window only as wide as the least one still lays every tab on some line: a line is at least one tab.
        assert!(tab_lines(&sample(), 880.0, 1.5) <= sample().len());
    }

    // ---- Contract 473L (call 473, point 2): the sheet drawn from a made-up job, read as the entities a person sees. ----

    /// The sheet's entities for a made-up job, on one tab, drawn by the systems the window runs.
    fn drawn(job: buildos_world::Job, tab: Tab, beside: Vec<buildos_world::Job>) -> World {
        let mut doc = crate::build_doc("/nonexistent/473l.json".to_string(), None).expect("a new job");
        doc.job = job;
        doc.job.derive();
        doc.tab = tab;
        doc.beside = beside.into_iter().map(|job| crate::model::Beside { file: "other.json".to_string(), job }).collect();
        doc.revision += 1;
        let mut world = World::new();
        let ui = world.spawn_empty().id();
        let sheet = world.spawn_empty().id();
        world.insert_resource(doc);
        world.insert_resource(Snapshot::default());
        world.insert_resource(Fonts { regular: Handle::default(), medium: Handle::default(), semibold: Handle::default() });
        world.insert_resource(Cameras { ui, sheet });
        world.insert_resource(Scrolls::default());
        world.run_system_cached(crate::model::refresh).expect("the job is read");
        world.run_system_cached(rebuild).expect("the sheet is drawn");
        world
    }

    fn under(world: &mut World, root: Entity) -> Vec<Entity> {
        let mut all = vec![root];
        let mut i = 0;
        while i < all.len() {
            if let Some(children) = world.get::<Children>(all[i]) {
                all.extend(children.iter());
            }
            i += 1;
        }
        all
    }

    /// Every piece of lettering below an entity, with its colour, in the order it is drawn.
    fn lettering(world: &mut World, root: Entity) -> Vec<(String, Color)> {
        under(world, root).into_iter().filter_map(|e| Some((world.get::<Text>(e)?.0.clone(), world.get::<TextColor>(e)?.0))).collect()
    }

    fn root(world: &mut World) -> Entity {
        world.query_filtered::<(Entity, Option<&ChildOf>), With<SheetUi>>().iter(world).find(|(_, p)| p.is_none()).map(|(e, _)| e).expect("a sheet")
    }

    /// The card of the table titled so: the parent of the row the map calls "Count of <title>: ...".
    fn card(world: &mut World, title: &str) -> Entity {
        let start = format!("Count of {title}:");
        let head = world.query::<(Entity, &theme::Named)>().iter(world).find(|(_, n)| n.name.starts_with(&start)).map(|(e, _)| e).expect("the card");
        world.get::<ChildOf>(head).expect("in a card").parent()
    }

    fn red_words(said: &[(String, Color)]) -> Vec<String> {
        said.iter().filter(|(_, c)| *c == theme::red()).flat_map(|(t, _)| t.split_whitespace().map(String::from)).collect()
    }

    /// G12: a recap card says what is missing once. A made-up house with no overhead or profit entered had eight red words here.
    #[test]
    fn the_recap_card_has_two_red_words_at_most() {
        for job in [buildos_world::sample::house_priced(), buildos_world::sample::sample()] {
            let mut world = drawn(job, Tab::Estimate, Vec::new());
            let card = card(&mut world, "Recap");
            let said = lettering(&mut world, card);
            let red = red_words(&said);
            assert!(red.len() <= 2, "{} red words in the recap: {red:?}", red.len());
        }
    }

    /// Why a figure is missing is one sentence in the card, not the same sentence under each row that rests on it.
    #[test]
    fn the_recap_card_says_a_missing_thing_once() {
        // The priced made-up house with its overhead and profit taken out: nothing was entered for either.
        let mut job = buildos_world::sample::house_priced();
        let root = job.root();
        job.world.entity_mut(job.order[0]).remove::<buildos_world::components::Markup>();
        job.world.entity_mut(root).remove::<buildos_world::components::Markup>();
        let mut world = drawn(job, Tab::Estimate, Vec::new());
        let card = card(&mut world, "Recap");
        let mut sentences: Vec<String> = lettering(&mut world, card).into_iter().map(|(t, _)| t).filter(|t| t.len() > 25).collect();
        let all = sentences.len();
        sentences.sort();
        sentences.dedup();
        assert_eq!(all, sentences.len(), "a sentence stands twice in the recap: {sentences:?}");
    }

    /// A reason is said once on the sheet: the model's doubled words are tidied where they are shown.
    #[test]
    fn a_reason_is_said_once() {
        for tab in [Tab::Estimate, Tab::Money, Tab::Roof] {
            let mut world = drawn(buildos_world::sample::sample(), tab, Vec::new());
            let root = root(&mut world);
            let doubled: Vec<String> = lettering(&mut world, root).into_iter().map(|(t, _)| t).filter(|t| t.contains(" price entered)") || t.contains(" rate entered)")).collect();
            assert!(doubled.is_empty(), "{doubled:?}");
        }
    }

    /// One mark before a figure, one set of colours (G8): figures and words are in ink, how sure they are is the mark the model
    /// window puts before them, and no tab, Alternates included, letters in the Assumed brown or the Unknown red or with "~" and "?".
    #[test]
    fn how_sure_a_figure_is_is_the_models_mark_on_every_tab() {
        for (at, tab) in [("Estimate", Tab::Estimate), ("Budget", Tab::Money), ("Roof", Tab::Roof), ("Takeoff", Tab::Building), ("VIF list", Tab::Verify), ("Clashes", Tab::Clashes), ("Alternates", Tab::Layouts), ("Plumbing", Tab::Of(buildos_world::Discipline::Plumbing)), ("Electrical", Tab::Of(buildos_world::Discipline::Electrical))] {
            let beside = if tab == Tab::Layouts { vec![buildos_world::sample::house_priced()] } else { Vec::new() };
            let mut world = drawn(buildos_world::sample::house_priced(), tab, beside);
            let root = root(&mut world);
            let said = lettering(&mut world, root);
            let coloured: Vec<&String> = said.iter().filter(|(_, c)| *c == theme::amber() || *c == theme::red()).map(|(t, _)| t).collect();
            assert!(coloured.is_empty(), "{at} letters in a certainty colour: {coloured:?}");
            let flagged: Vec<&String> = said.iter().filter(|(t, _)| t.starts_with('~') || t.starts_with('?')).map(|(t, _)| t).collect();
            assert!(flagged.is_empty(), "{at} flags a figure with its own sign: {flagged:?}");
        }
        let mut world = drawn(buildos_world::sample::house_priced(), Tab::Estimate, Vec::new());
        assert!(world.query::<&theme::SureMark>().iter(&world).count() > 0, "the sheet draws the model window's mark");
    }

    /// The model window says "N drawn, no line"; the Alternates tab never says "None" left out beside it.
    #[test]
    fn left_out_is_never_none_where_things_are_not_priced() {
        let mut job = buildos_world::sample::house();
        job.derive();
        let n: usize = view::pricing(&mut job).not_priced.iter().map(|x| x.1).sum();
        assert!(n > 0, "the made-up house has things with no line");
        let mut world = drawn(buildos_world::sample::house(), Tab::Layouts, vec![buildos_world::sample::house()]);
        let row = world.query::<(Entity, &theme::Named)>().iter(&world).find(|(_, n)| n.name.starts_with("Alternates row | left out")).map(|(e, _)| e).expect("the row");
        let said: Vec<String> = lettering(&mut world, row).into_iter().map(|(t, _)| t).collect();
        let want = view::no_line_said(n);
        assert_eq!(said.iter().filter(|t| **t == want).count(), 2, "both layouts say what the model window says: {said:?}");
        assert!(!said.iter().any(|t| t == "None"), "{said:?}");
    }

    // ---- Contract 473L2 (call 487, points 4 and 5): five tabs on one line; open items of one reason fold to one line. ----

    /// Section G line 16: five tabs at most on one line at 880 wide, at the ordinary and at the largest lettering, on the made-up whole house.
    #[test]
    fn the_whole_house_has_five_tabs_at_most_on_one_line() {
        let mut world = opened(buildos_world::sample::house_priced());
        let held = world.query::<&TabRow>().single(&world).expect("a row of tabs").0.clone();
        assert!(held.len() <= 5, "{} tabs", held.len());
        for scale in [1.0, 1.15, 1.3, 1.5] {
            assert_eq!(tab_lines(&held, 880.0, scale), 1, "at x{scale}: {held:?}");
        }
    }

    /// A first job's open items, made up: eight walls each with ten line items whose materials have no price, and the ground's height taken on screen.
    fn first_job_notes() -> Vec<(Status, String, String)> {
        let mut notes = Vec::new();
        for wall in 1..=8 {
            for m in 1..=10 {
                notes.push((Status::Unknown, format!("Extension: line item {m} of wall {wall} is Unknown"), format!("its material, \"Made-up material {m}\", has no price")));
            }
        }
        notes.push((Status::Assumed, "Ground, elevation: 0 ft".to_string(), "entered on screen; not yet checked against a drawing".to_string()));
        notes
    }

    /// The sheet drawn again on the Takeoff tab with these open items.
    fn drawn_with(notes: Vec<(Status, String, String)>) -> World {
        let mut world = drawn(buildos_world::sample::house(), Tab::Building, Vec::new());
        let mut snap = world.resource_mut::<Snapshot>();
        snap.notes = notes;
        snap.revision += 1;
        world.run_system_cached(rebuild).expect("the sheet is drawn");
        world
    }

    /// Call 487 point 4: items of one reason are one line with their count; the count on the card is the count of items as before.
    #[test]
    fn open_items_of_one_reason_are_one_line_with_their_count() {
        let mut world = drawn_with(first_job_notes());
        let card = card(&mut world, "Open items");
        let said: Vec<String> = lettering(&mut world, card).into_iter().map(|(t, _)| t).collect();
        assert!(said.iter().any(|t| t == "81"), "the count of items: {said:?}");
        assert!(said.iter().any(|t| t == "80 lines, no price"), "{said:?}");
        assert!(!said.iter().any(|t| t.starts_with("Extension:")), "shut, the list is not shown: {} rows", said.len());
        assert!(said.len() <= 8, "with the fold shut the card is a few lines: {said:?}");
    }

    /// A long note (a code's paragraph) is one line, and is never twice.
    #[test]
    fn a_long_reason_is_one_line_and_is_never_twice() {
        let mut world = drawn(buildos_world::sample::house_priced(), Tab::Building, Vec::new());
        let card = card(&mut world, "Open items");
        let long: Vec<String> = lettering(&mut world, card).into_iter().map(|(t, _)| t).filter(|t| t.contains("for the rooms NEC")).collect();
        assert_eq!(long.len(), 1, "{long:?}");
        assert!(long[0].chars().count() <= 80, "{} letters", long[0].chars().count());
    }

    /// The names on the map's controls below an entity, in the order they are drawn.
    fn names(world: &mut World, root: Entity) -> Vec<String> {
        under(world, root).into_iter().filter_map(|e| Some(world.get::<theme::Named>(e)?.name.clone())).collect()
    }

    fn redrawn(world: &mut World, change: impl FnOnce(&mut Doc)) {
        {
            let mut doc = world.resource_mut::<Doc>();
            change(&mut doc);
            doc.revision += 1;
        }
        world.run_system_cached(crate::model::refresh).expect("the job is read");
        world.run_system_cached(rebuild).expect("the sheet is drawn");
    }

    /// The sheet with the job's roof on show, as opening a job puts it.
    fn opened(job: buildos_world::Job) -> World {
        let mut world = drawn(job, Tab::Estimate, Vec::new());
        redrawn(&mut world, |doc| doc.roof = doc.job.order.iter().find(|e| doc.job.world.get::<Kind>(**e) == Some(&Kind::Roof)).and_then(|e| doc.job.world.get::<buildos_world::Node>(*e)).map(|n| n.path.clone()));
        world
    }

    /// The list under "More": its rows' names, top to bottom.
    fn more_list(world: &mut World) -> Vec<String> {
        let list = world.query::<(Entity, &theme::Named)>().iter(world).find(|(_, n)| n.name == "More list").map(|(e, _)| e).expect("the list");
        names(world, list).split_off(1)
    }

    /// Call 487 point 5: the four on the row, and every other page by name under More; the map's way to each is "sheet <name>" through More.
    #[test]
    fn every_other_page_is_under_more_by_its_name() {
        let mut world = opened(buildos_world::sample::house_priced());
        let root_ = root(&mut world);
        let shut = names(&mut world, root_);
        for n in ["Estimate", "Budget", "VIF list", "Clashes", "More"] {
            assert!(shut.iter().any(|x| x == n), "{n}: {shut:?}");
        }
        let rest = ["Alternates", "Takeoff", "Roof", "Mechanical", "Electrical", "Plumbing"];
        assert!(rest.iter().all(|n| !shut.iter().any(|x| x == n)), "shut: {shut:?}");
        let snap = world.resource::<Snapshot>();
        let ways_ = ways(world.resource::<Doc>(), snap);
        assert_eq!(ways_, rest.map(|n| (format!("sheet {n}"), "More".to_string())).to_vec());
        redrawn(&mut world, |doc| doc.sheet_more = true);
        assert_eq!(more_list(&mut world), rest.map(String::from).to_vec());
        // On a page under More its name stands on the fifth tab, with More beside it to open the list again; still five on one line.
        redrawn(&mut world, |doc| go(doc, Tab::Of(buildos_world::Discipline::Mechanical)));
        let root_ = root(&mut world);
        let now = names(&mut world, root_);
        assert!(now.iter().any(|x| x == "Mechanical") && now.iter().any(|x| x == "More") && !now.iter().any(|x| x == "More list"), "{now:?}");
        let held = world.query::<&TabRow>().single(&world).expect("tabs").0.clone();
        assert_eq!((held.len(), tab_lines(&held, 880.0, 1.5)), (5, 1), "{held:?}");
    }

    /// A copy sent to a party: that party's own page is first under More.
    #[test]
    fn a_partys_own_page_is_first_under_more() {
        for (party, first) in [("Reyes Plumbing", "Plumbing"), ("Cole electric", "Electrical"), ("Vale HVAC", "Mechanical"), ("Orr roofing", "Roof"), ("Dunn framing", "Takeoff"), ("the owner", "Alternates")] {
            let mut job = buildos_world::sample::house_priced();
            let copy = buildos_world::copyback::copy_for(&mut job, party).expect("a copy");
            let copy = buildos_world::file::load(&copy).expect("read").0;
            let mut world = opened(copy);
            redrawn(&mut world, |doc| doc.sheet_more = true);
            assert_eq!(more_list(&mut world)[0], first, "{party}");
        }
    }

    /// Nothing is dropped: with every fold open each item the list held is in it, once, and each reason once.
    #[test]
    fn with_every_fold_open_each_item_is_there_once() {
        let mut notes = first_job_notes();
        notes.push((Status::Unknown, "Job, cost code: unknown".to_string(), "not coded".to_string()));
        notes.push((Status::Unknown, "Pipe 1, size: unknown".to_string(), "drawn with no size".to_string()));
        notes.push((Status::Unknown, "Pipe 2, size: unknown".to_string(), "drawn with no size".to_string()));
        let mut world = drawn_with(notes.clone());
        let shut = card(&mut world, "Open items");
        // Three reasons are unknown: not priced stands, and the other three items are one line. Two unknown marks, as G12 allows.
        let said: Vec<String> = lettering(&mut world, shut).into_iter().map(|(t, _)| t).collect();
        assert!(said.iter().any(|t| t == "80 lines, no price") && said.iter().any(|t| t == "3 more unknown"), "{said:?}");
        let marks = |world: &mut World, root: Entity| under(world, root).into_iter().filter(|e| world.get::<theme::SureMark>(*e).is_some()).count();
        assert_eq!(marks(&mut world, shut), 3, "not priced, more unknown and the one assumed");
        let keys: Vec<String> = folds(&notes).into_iter().map(|f| f.key).chain(["more".to_string()]).collect();
        world.resource_mut::<Doc>().open_folds = keys.into_iter().collect();
        world.resource_mut::<Snapshot>().revision += 1;
        world.run_system_cached(rebuild).expect("the sheet is drawn");
        let open = card(&mut world, "Open items");
        let said: Vec<String> = lettering(&mut world, open).into_iter().map(|(t, _)| t).collect();
        assert!(said.iter().any(|t| t == "84"), "the count is the count of items");
        for (_, what, why) in &notes {
            assert_eq!(said.iter().filter(|t| *t == what).count(), 1, "{what}");
            assert_eq!(said.iter().filter(|t| *t == why).count(), 1, "{why}: {said:?}");
        }
    }

    /// The lead's point on call 487 point 5: on a job with no line priced yet (a first takeoff) the fifth tab is the Takeoff by name, one press away.
    #[test]
    fn a_first_takeoff_names_takeoff_on_the_fifth_tab() {
        let mut world = opened(buildos_world::sample::house());
        let root_ = root(&mut world);
        let named = names(&mut world, root_);
        assert!(named.iter().any(|n| n == "Takeoff") && named.iter().any(|n| n == "More"), "{named:?}");
        let said: Vec<String> = lettering(&mut world, root_).into_iter().map(|(t, _)| t).collect();
        assert!(said.iter().any(|t| t == "More:") && said.iter().any(|t| t == "Takeoff"), "{said:?}");
        // With lines priced the fifth tab is More alone.
        let mut priced = opened(buildos_world::sample::house_priced());
        let root_ = root(&mut priced);
        assert!(!names(&mut priced, root_).iter().any(|n| n == "Takeoff"));
    }

    // ---- Contract 490E (call 490, points 4 to 11): figures a reader can trust. The sentences are the model's; here each is on the sheet. ----

    const DRAWN: buildos_world::editing::Entered = buildos_world::editing::Entered { status: Status::Assumed, source: "a made-up plan" };

    /// A first job: four walls round 24 ft by 30 ft, 9 ft high, a line at $10.00 on each, by its length.
    fn four_walls() -> Job {
        use buildos_world::editing as ed;
        let mut job = Job::new("A first job (not a real job)", "test", "test");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", DRAWN).unwrap();
        let t = ed::wall_type(&mut job, "Outside, 6 in", "6 in", DRAWN).unwrap();
        let walls = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 30.0], [0.0, 30.0]], true, ed::Top::Height("9 ft"), DRAWN).unwrap();
        for w in &walls {
            job.add_line(w, "Plate", "plan_length", Some(buildos_world::Class::Material), false).unwrap();
            job.set_on_line(w, "unit_cost", Some("Plate"), Some("$10.00/LF"), Status::Known, "a made-up price").unwrap();
        }
        job.derive();
        job
    }

    /// The lettering below an entity as it is read: row by row, each from its left (`lettering` goes by how deep a thing lies).
    fn said_on(world: &mut World, at: Entity) -> Vec<String> {
        let mut said: Vec<String> = world.get::<Text>(at).map(|t| t.0.clone()).into_iter().collect();
        let below: Vec<Entity> = world.get::<Children>(at).map(|c| c.iter().collect()).unwrap_or_default();
        for e in below {
            said.extend(said_on(world, e));
        }
        said
    }

    /// Point 8: under a level each kind has its own headings, and no figure of one stands under another's.
    #[test]
    fn each_kind_on_the_takeoff_has_its_own_headings() {
        let mut world = drawn(buildos_world::sample::house_priced(), Tab::Building, Vec::new());
        let levels: Vec<String> = world.resource::<Snapshot>().storeys.iter().map(|s| pretty(&s.name)).collect();
        let mut footed = 0;
        for level in levels {
            let card = card(&mut world, &level);
            let said = said_on(&mut world, card);
            assert!(!said.iter().any(|t| t == "WALL OR FLOOR"), "{level}: {said:?}");
            // The heading over a figure is the last one above it: a footing's concrete (CY) is never under a wall's or a floor's.
            let mut over = String::new();
            for t in &said {
                if ["WALL", "FLOOR", "FOOTINGS", "ROOM", "PLACED ON THIS LEVEL"].contains(&t.as_str()) {
                    over = t.clone();
                }
                if t.ends_with(" CY") {
                    footed += 1;
                    assert_eq!(over, "FOOTINGS", "{level}: {t} stands under {over}");
                }
                if t.starts_with("Walls, total") {
                    assert_eq!(over, "WALL", "{level}");
                }
            }
            for (heading, its) in [("WALL", "NET, ONE SIDE"), ("FLOOR", "AREA"), ("FOOTINGS", "CONCRETE")] {
                if let Some(at) = said.iter().position(|t| t == heading) {
                    assert!(said[at..].iter().take(5).any(|t| t == its), "{level}: {heading} names {its}: {:?}", &said[at..(at + 5).min(said.len())]);
                }
            }
        }
        assert!(footed > 0, "the sample has a footing with its concrete");
    }

    /// Point 11: a level with a thing placed on it and nothing drawn does not say that nothing is drawn over the list of what is placed.
    #[test]
    fn nothing_drawn_is_not_said_over_a_list_of_placed_things() {
        for (at, mut job) in [("the made-up house", buildos_world::sample::house()), ("the priced one", buildos_world::sample::house_priced())] {
            // A level above the others with nothing on it, to have the sentence somewhere.
            buildos_world::editing::storey(&mut job, "Loft", "30 ft", "8 ft", DRAWN).unwrap();
            let mut world = drawn(job, Tab::Building, Vec::new());
            let levels: Vec<(String, bool, bool)> = world.resource::<Snapshot>().storeys.iter().map(|s| (pretty(&s.name), s.set_down.kinds.is_empty(), s.footings.members == 0)).collect();
            let mut empty = 0;
            for (level, none_placed, _) in levels {
                let card = card(&mut world, &level);
                let said = said_on(&mut world, card);
                let nothing = said.iter().any(|t| t == "Nothing drawn on this level.");
                empty += usize::from(nothing);
                assert!(!(nothing && !none_placed), "{at}, {level}: {said:?}");
            }
            assert!(empty > 0, "{at}: the loft has nothing on it and says so");
        }
        // A level with a placed thing alone: its list, and not the sentence.
        let mut job = Job::new("A level with a tub (not a real job)", "test", "test");
        let level = buildos_world::editing::storey(&mut job, "Ground", "0 ft", "9 ft", DRAWN).unwrap();
        buildos_world::editing::place(&mut job, &level, Kind::Fixture, "Tub", [4.0, 4.0], "0 ft", None, None, DRAWN).unwrap();
        let mut world = drawn(job, Tab::Building, Vec::new());
        let card = card(&mut world, "Ground");
        let said = said_on(&mut world, card);
        assert!(said.iter().any(|t| t == "PLACED ON THIS LEVEL") && !said.iter().any(|t| t == "Nothing drawn on this level."), "{said:?}");
    }

    /// Points 7 and 11: the recap counts the divisions with no line and leaves their names to the table; what rounding up adds is headed so.
    #[test]
    fn the_recap_counts_the_empty_divisions_and_heads_what_rounding_up_adds() {
        let mut job = four_walls();
        let root = job.world.get::<buildos_world::Node>(job.root()).unwrap().path.clone();
        for what in ["overhead", "profit"] {
            job.set(&root, what, Some("10"), Status::Known, "a made-up rate").unwrap();
        }
        let mut world = drawn(job, Tab::Estimate, Vec::new());
        let recap = card(&mut world, "Recap");
        let said = said_on(&mut world, recap);
        // Four plates in no division: all sixteen have no line.
        assert!(said.iter().any(|t| t == "16 divisions with no line"), "{said:?}");
        assert!(!said.iter().any(|t| t.starts_with("No line items in")), "{said:?}");
        assert!(!said.iter().any(|t| t == "ROUNDING UP"), "nothing is bought whole: {said:?}");
        let mut world = drawn(buildos_world::sample::house_assembled(), Tab::Estimate, Vec::new());
        let recap = card(&mut world, "Recap");
        let said = said_on(&mut world, recap);
        let (over, whole) = (said.iter().position(|t| t == "ROUNDING UP").expect("the heading"), said.iter().position(|t| t == "Bought whole").expect("the row"));
        assert_eq!(over + 1, whole, "{said:?}");
        assert!(!said.iter().any(|t| t.contains(" sheet, ") && !t.starts_with("1 ")), "a count over one is plural: {said:?}");
    }

    /// Point 5: a row whose dollars are another's says whose, and not the dollars again.
    #[test]
    fn a_row_whose_dollars_are_anothers_says_with() {
        // A wall as high as its level, 24 ft by 9 ft at $10.00/SF: its own row and the level's are of the one line.
        use buildos_world::editing as ed;
        let mut job = Job::new("One wall (not a real job)", "test", "test");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", DRAWN).unwrap();
        let upper = ed::storey(&mut job, "Upper", "9 ft", "8 ft", DRAWN).unwrap();
        let t = ed::wall_type(&mut job, "Outside, 6 in", "6 in", DRAWN).unwrap();
        let wall = ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0]], false, ed::Top::Level(&upper), DRAWN).unwrap().remove(0);
        job.add_line(&wall, "Siding", "face_area", Some(buildos_world::Class::Material), false).unwrap();
        job.set_on_line(&wall, "unit_cost", Some("Siding"), Some("$10.00/SF"), Status::Known, "a made-up price").unwrap();
        job.derive();
        let mut world = drawn(job, Tab::Verify, Vec::new());
        let list: Vec<(Option<String>, Option<f64>)> = world.resource::<Snapshot>().verify.questions.iter().map(|q| (q.with_said(), q.dollars)).collect();
        let withs = list.iter().filter_map(|(w, _)| w.clone()).collect::<Vec<_>>();
        assert!(!withs.is_empty(), "the rows of one line: {list:?}");
        let table = card(&mut world, "VIF list");
        let said = said_on(&mut world, table);
        assert_eq!(said.iter().filter(|t| t.starts_with("with ")).cloned().collect::<Vec<_>>(), withs);
        let own: Vec<String> = list.iter().filter(|(w, d)| w.is_none() && d.is_some()).map(|(_, d)| view::money(d.unwrap())).collect();
        assert_eq!(said.iter().filter(|t| t.starts_with('$') && !t.contains(' ')).cloned().collect::<Vec<_>>(), own);
    }

    /// Call 575 (545N point 7): the Takeoff lists the roof and the straight pieces of every system, as the command line's takeoff does.
    #[test]
    fn the_takeoff_lists_the_roof_and_the_runs() {
        let mut job = buildos_world::sample::house_priced();
        job.derive();
        let mut world = drawn(job, Tab::Building, Vec::new());
        // The roof the window is on, as it is when a job is opened.
        redrawn(&mut world, |doc| doc.roof = doc.job.order.iter().find(|e| doc.job.world.get::<Kind>(**e) == Some(&Kind::Roof)).and_then(|e| doc.job.world.get::<buildos_world::Node>(*e)).map(|n| n.path.clone()));
        let runs = card(&mut world, "Ducts, pipes and wire");
        let said = said_on(&mut world, runs);
        for want in ["Supply air", "Return air", "Cold water", "20 in × 10 in"] {
            assert!(said.iter().any(|t| t.contains(want)), "{want} is on the Takeoff: {said:?}");
        }
        let all: Vec<String> = { let mut q = world.query::<&Text>(); q.iter(&world).map(|t| t.0.clone()).collect() };
        for want in ["SQUARES", "SURFACE", "14.09"] {
            assert!(all.iter().any(|t| t.contains(want)), "the roof's {want} is on the Takeoff");
        }
    }

    /// Call 572: the window's VIF list says where each thing is, whole, as the written list does (call 566).
    #[test]
    fn the_vif_list_says_where_each_thing_is_whole() {
        let mut job = buildos_world::sample::house_priced();
        job.derive();
        let mut world = drawn(job, Tab::Verify, Vec::new());
        let wheres: Vec<String> = world.resource::<Snapshot>().verify.questions.iter().map(|q| q.where_whole()).collect();
        let placed = wheres.iter().filter(|w| w.contains("of the SW corner")).count();
        assert!(placed > 10, "the sample's things have places: {wheres:?}");
        let table = card(&mut world, "VIF list");
        let said = said_on(&mut world, table);
        assert_eq!(said.iter().filter(|t| t.contains("of the SW corner")).count(), placed, "each is said on its row");
    }

    /// Point 10: the sheet goes on to a line that is out of view, with its headings over it, and stays where the line is seen.
    #[test]
    fn a_line_just_priced_is_brought_into_view() {
        // The sheet from 117 to 920; the line's top at 1,500: 1,500 - 110 - 117 = 1,273 on.
        assert_eq!(super::line_shift((1500.0, 1531.0), (117.0, 920.0)), 1273.0);
        assert_eq!(super::line_shift((400.0, 431.0), (117.0, 920.0)), 0.0);
        // Above the sheet's head (the sheet had been scrolled past it): back by 117 + 110 + 83 = 310.
        assert_eq!(super::line_shift((-83.0, -52.0), (117.0, 920.0)), -310.0);
    }

    /// Point 10: after a price list the estimate window is on the Estimate and the line it priced is the one marked; the price's bar is up
    /// from the first line on, priced or not, and stays up.
    #[test]
    fn after_a_price_list_the_estimate_shows_a_line_it_priced() {
        let mut job = four_walls();
        let walls: Vec<String> = view::estimate(&mut job).lines.iter().map(|l| l.path.clone()).collect();
        job.add_line(&walls[2], "Felt", "face_area", Some(buildos_world::Class::Material), false).unwrap();
        let folder = std::env::temp_dir().join(format!("first-job-490e-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let list = folder.join("prices.csv");
        std::fs::write(&list, "Material,Unit,Price\nFelt,SF,0.20\n").unwrap();
        let mut world = drawn(job, Tab::Building, Vec::new());
        {
            let mut doc = world.resource_mut::<Doc>();
            doc.second.mode = crate::second::Mode::Plan;
            doc.not_priced_list = true;
            crate::bring::bring(&mut doc, crate::model::Bring::Prices, list.to_str().unwrap());
            assert!(doc.message.contains("1 row read, 1 set"), "{}", doc.message);
            assert!(doc.second.mode == crate::second::Mode::Estimate && doc.tab == Tab::Estimate && !doc.not_priced_list);
            assert_eq!(doc.show_line, Some((walls[2].clone(), "Felt".to_string())));
        }
        world.run_system_cached(crate::model::refresh).unwrap();
        world.run_system_cached(rebuild).unwrap();
        let marked: Vec<Entity> = world.query_filtered::<Entity, With<JustPriced>>().iter(&world).collect();
        assert_eq!(marked.len(), 1);
        assert!(said_on(&mut world, marked[0]).iter().any(|t| t == "Felt"));
        world.run_system_cached(crate::clusters::grow).unwrap();
        assert!(world.resource::<Doc>().glass.came.price, "the price's bar is up once the job has a line");
        std::fs::remove_file(&list).unwrap();
        std::fs::remove_dir(&folder).unwrap();
    }

    // ---- Contract 490E, points 11 and 12 the lead added: no figure is cut by the box it stands in. ----

    /// The sheet of a made-up job laid out in a window this wide, by the engine's own layout and the program's own typeface.
    fn laid_out(job: buildos_world::Job, tab: Tab, width: u32) -> World {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            (bevy::image::ImagePlugin::default(), bevy::image::TextureAtlasPlugin),
            bevy::window::WindowPlugin::default(),
            bevy::input::InputPlugin,
            bevy::transform::TransformPlugin,
            bevy::text::TextPlugin,
            (bevy::a11y::AccessibilityPlugin, bevy::picking::PickingPlugin, bevy::picking::InteractionPlugin),
            bevy::ui::UiPlugin,
        ));
        app.finish();
        app.cleanup();
        let mut doc = crate::build_doc("/nonexistent/490e.json".to_string(), None).expect("a new job");
        doc.job = job;
        doc.job.derive();
        doc.tab = tab;
        doc.revision += 1;
        let world = app.world_mut();
        let of = RenderTargetInfo { physical_size: UVec2::new(width, 960), scale_factor: 1.0 };
        let sheet = world.spawn((Camera2d, Camera { computed: ComputedCameraValues { target_info: Some(of), ..default() }, ..default() })).id();
        let fonts = theme::load_fonts(&mut world.resource_mut::<Assets<Font>>());
        world.insert_resource(doc);
        world.insert_resource(Snapshot::default());
        world.insert_resource(fonts);
        world.insert_resource(Cameras { ui: sheet, sheet });
        world.insert_resource(Scrolls::default());
        world.run_system_cached(crate::model::refresh).expect("the job is read");
        world.run_system_cached(rebuild).expect("the sheet is drawn");
        for _ in 0..4 {
            app.update();
        }
        std::mem::take(app.world_mut())
    }

    /// Every piece of lettering on the sheet some of which cannot be seen at a side: what it says, and how many dots are cut.
    fn cut(world: &mut World) -> Vec<(String, f32)> {
        use bevy::ui::UiGlobalTransform;
        let across = |world: &World, e: Entity| -> (f32, f32) {
            let (node, at) = (world.get::<ComputedNode>(e).expect("laid out"), world.get::<UiGlobalTransform>(e).expect("laid out"));
            (at.translation.x - node.size.x / 2.0, at.translation.x + node.size.x / 2.0)
        };
        let root = root(world);
        let mut out = Vec::new();
        for e in under(world, root) {
            let Some(said) = world.get::<Text>(e).map(|t| t.0.clone()).filter(|t| !t.is_empty()) else { continue };
            let laid = world.get::<bevy::text::TextLayoutInfo>(e).expect("its lettering is set").size.x;
            assert!(laid > 0.0, "{said:?} was given no width: the typeface is not read");
            let (left, right) = across(world, e);
            // Lettering that goes on to a next line is measured with the space it broke at.
            let one_line = world.get::<TextLayout>(e).is_some_and(|t| t.linebreak == bevy::text::LineBreak::NoWrap);
            let mut worst = laid - (right - left) - if one_line { 0.0 } else { 4.5 };
            let mut up = world.get::<ChildOf>(e).map(ChildOf::parent);
            while let Some(p) = up {
                if world.get::<Node>(p).is_some_and(|n| n.overflow.x != OverflowAxis::Visible) {
                    let (from, to) = across(world, p);
                    worst = worst.max(from - left).max(right - to);
                }
                up = world.get::<ChildOf>(p).map(ChildOf::parent);
            }
            if worst > 0.5 && !out.iter().any(|(had, _)| *had == said) {
                out.push((said, worst));
            }
        }
        out
    }

    /// The longest figures the starter gives: shingles bought by the bundle, to four places, at a price that comes to four places
    /// (gablew's roof: 143.1084 SF, 1.4311 SQ x 1.15 x 3 = 4.9374 bundles, and $100.00/SQ is $33.3333/bundle).
    fn shingled() -> Job {
        use buildos_world::components::{Footprint, Rise};
        use buildos_world::value::Val;
        let mut job = Job::new("Shingles (not a real job)", "test", "test");
        buildos_world::starter::start(&mut job).expect("the starter's assemblies");
        fn of<T>(value: T, unit: &str) -> Val<T> {
            Val { value: Some(value), unit: unit.to_string(), status: Status::Assumed, source: "a made-up plan".to_string() }
        }
        let footprint = Footprint { overhang: None, height_above_plate: None, points: of(vec![[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], "ft"), eave_height: of(units::Len::One(9.0), "ft"), edges: (0..4).map(|_| of(Rise::Pitch(6.0), "in/12")).collect() };
        buildos_world::solve::new_roof(&mut job, "Main roof", footprint).unwrap();
        let planes: Vec<String> = job.world.query::<(&buildos_world::Node, &buildos_world::Solved)>().iter(&job.world).filter(|(_, s)| s.edge.is_some()).map(|(n, _)| n.path.clone()).filter(|p| p.contains("plane")).collect();
        assert_eq!(planes.len(), 4);
        for p in &planes {
            job.apply(p, "Asphalt shingle roof", "the starter").unwrap();
            job.set_on_line(p, "unit_cost", Some("Asphalt shingles"), Some("$100.00/SQ"), Status::Assumed, "a made-up price").unwrap();
        }
        job
    }

    /// Point 11: a quantity and a unit cost are read whole in their boxes, at the sheet's own width.
    #[test]
    fn a_box_on_a_line_holds_its_whole_figure() {
        let mut world = laid_out(shingled(), Tab::Estimate, 880);
        let root = root(&mut world);
        let said = said_on(&mut world, root);
        for want in ["4.9374 bundles", "$33.3333/bundle"] {
            assert!(said.iter().any(|t| t == want), "{want} is on the sheet: {said:?}");
        }
        assert_eq!(cut(&mut world), Vec::new());
    }

    /// What the price leaves out is a sentence under it on the Recap, and starts as one.
    #[test]
    fn a_sentence_under_the_recaps_price_starts_with_a_capital() {
        let mut world = laid_out(shingled(), Tab::Estimate, 880);
        let card = card(&mut world, "Recap");
        let said = said_on(&mut world, card);
        for t in said.iter().filter(|t| t.ends_with('.') || t.contains("named below") || t.contains(": enter a %") || t.contains("no job cost")) {
            assert!(!t.starts_with(char::is_lowercase), "{t:?}");
        }
        assert!(said.iter().any(|t| t.starts_with("Overhead not entered")), "{said:?}");
    }

    /// Point 12: a total that has no figure says so whole, on the level's rooms as on its walls. One room of three is on a side with no wall.
    #[test]
    fn a_total_says_what_it_says_whole() {
        use buildos_world::editing::{self as ed, Entered};
        let how = Entered { status: Status::Assumed, source: "a made-up plan" };
        let mut job = Job::new("Rooms (not a real job)", "test", "test");
        let level = ed::storey(&mut job, "Ground", "0 ft", "9 ft", how).unwrap();
        let t = ed::wall_type(&mut job, "Wall, 6 in", "6 in", how).unwrap();
        ed::walls(&mut job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), how).unwrap();
        ed::walls(&mut job, &level, &t, &[[12.0, 0.0], [12.0, 16.0]], false, ed::Top::Height("9 ft"), how).unwrap();
        ed::room(&mut job, &level, "Living", [6.0, 8.0], how).unwrap();
        ed::room(&mut job, &level, "Kitchen", [18.0, 8.0], how).unwrap();
        ed::room(&mut job, &level, "Porch", [40.0, 8.0], how).unwrap();
        let mut world = laid_out(job, Tab::Building, 880);
        let root = root(&mut world);
        let said = said_on(&mut world, root);
        assert!(said.iter().any(|t| t == "no total, 1 of 3 missing"), "{said:?}");
        assert_eq!(cut(&mut world), Vec::new());
    }

    /// The assembled sample house, every page a figure is read on: nothing is cut at a side.
    #[test]
    fn nothing_on_the_samples_estimate_or_takeoff_is_cut_at_a_side() {
        for (job, tab) in [(buildos_world::sample::house_assembled(), Tab::Estimate), (buildos_world::sample::house_priced(), Tab::Building)] {
            assert_eq!(cut(&mut laid_out(job, tab, 880)), Vec::new());
        }
    }
}

#[cfg(test)]
#[path = "sheet_495n.rs"]
mod w495n_tests;
