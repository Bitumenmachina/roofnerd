//! Where each button is on screen, written out for a script that drives the window.
//!
//! The demonstrations move the real pointer and press the real button. Where to click
//! used to be copied into each script as a pair of numbers, and every change to the
//! layout broke every script. With `BUILDOS_MAP=<file>` the program writes, whenever
//! it changes, one line for everything on screen that can be clicked:
//!
//!   model<TAB>Wall<TAB>312<TAB>905
//!   sheet<TAB>Estimate<TAB>2044<TAB>73
//!   plan<TAB>640.0<TAB>455.0<TAB>11.25
//!
//! The numbers are places on the whole screen, in pixels. The `plan` line is there on
//! the plan view once it has come to rest: where the plan's zero is on screen, and how
//! many pixels a foot is. Two things with one name are told apart as "Height" and
//! "Height #2", from the top of the screen down. Without the variable nothing is written.
//!
//! Also: `state<TAB>Ground<TAB>off`, one line for each switch of the Show list (and `state<TAB>Level<TAB>all`).
//!
//! Beside it, in `<file>.said`, is every message the window gave, one to a line in the
//! order given, in the words on the screen: a demonstration checks what a person was
//! told, and not only what the saved job holds.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{ComputedUiTargetCamera, UiGlobalTransform};
use bevy::camera::RenderTarget;
use bevy::window::PrimaryWindow;

use buildos_world::building::Shape;
use crate::model::{to_view, Doc, Snapshot};
use crate::panels::Cameras;
use crate::scene::MainCamera;
use crate::theme::Named;

/// One more frame drawn: the count goes up, and with a map asked for it is written whole beside it (`<file>.frames`), so that a script waits for
/// the window to have drawn, not for the clock (call 237: a press that begins and ends inside one slow frame is lost).
fn count_frame(file: Option<&str>, n: &mut u64) {
    *n += 1;
    let Some(file) = file else { return };
    let part = format!("{file}.frames.part");
    if std::fs::write(&part, format!("{n}\n")).is_ok() {
        let _ = std::fs::rename(&part, format!("{file}.frames"));
    }
}

/// Every frame, last of all: the frames drawn so far, for a script that drives the window. Nothing is written unless `BUILDOS_MAP` is set.
pub fn frames(mut n: Local<u64>, mut file: Local<Option<Option<String>>>) {
    let file = file.get_or_insert_with(|| std::env::var("BUILDOS_MAP").ok());
    count_frame(file.as_deref(), &mut n);
}

/// What the window says of how it is laid out (call 240): the boxes of what floats over the model, the size and colour of every
/// piece of lettering, which controls are tools and in which group, and the keys.
#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub struct Quiet<'w, 's> {
    floats: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera, &'static InheritedVisibility), With<crate::theme::Floating>>,
    tools: Query<'w, 's, (&'static Named, &'static crate::theme::ToolMark, &'static InheritedVisibility)>,
    words: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera, &'static InheritedVisibility, &'static ChildOf), With<crate::theme::ToolWord>>,
    parents: Query<'w, 's, &'static Named>,
    keyed: Query<'w, 's, (&'static Named, &'static crate::theme::Keyed)>,
    key_labels: Query<'w, 's, (&'static Text, &'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera, &'static InheritedVisibility), With<crate::theme::KeyLabel>>,
    marks: Query<'w, 's, (&'static crate::theme::SureMark, &'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera, &'static InheritedVisibility)>,
    cards: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera, &'static InheritedVisibility), With<crate::theme::MessageCard>>,
    scrolls: Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera), Or<(With<crate::panels::BrowserScroll>, With<crate::panels::InspectorScroll>)>>,
    texts: Query<'w, 's, (&'static Text, &'static ComputedNode, &'static UiGlobalTransform, &'static ComputedUiTargetCamera, &'static InheritedVisibility, Option<&'static CalculatedClip>, &'static TextFont, &'static TextColor)>,
}

/// The lines of the map that say how the window is laid out: `float`, `type`, `tool`, `toolword`, `keyof` and `keylabel` (call 240).
fn quiet_lines(q: &Quiet, ui_camera: Entity, corner: IVec2, s: f32) -> String {
    let mut out = String::new();
    let place = |node: &ComputedNode, at: &UiGlobalTransform| {
        let (c, size) = (at.translation * node.inverse_scale_factor * s, node.size * node.inverse_scale_factor * s);
        (c.x - size.x / 2.0 + corner.x as f32, c.y - size.y / 2.0 + corner.y as f32, size.x, size.y)
    };
    for (node, at, target, visible) in &q.floats {
        if visible.get() && node.size.x > 0.0 && target.get() == Some(ui_camera) {
            let (x, y, w, h) = place(node, at);
            out.push_str(&format!("float\tmodel\t{x:.2}\t{y:.2}\t{w:.2}\t{h:.2}\n"));
        }
    }
    for (named, tool, visible) in &q.tools {
        if visible.get() {
            out.push_str(&format!("tool\t{}\t{}\n", named.name, tool.0));
        }
    }
    for (node, at, target, visible, parent) in &q.words {
        if visible.get() && node.size.x > 0.0 && target.get() == Some(ui_camera) {
            if let Ok(name) = q.parents.get(parent.parent()) {
                let (x, y, w, h) = place(node, at);
                out.push_str(&format!("toolword\t{}\t{x:.2}\t{y:.2}\t{w:.2}\t{h:.2}\n", name.name));
            }
        }
    }
    for (named, key) in &q.keyed {
        out.push_str(&format!("keyof\t{}\t{}\n", named.name, key.0));
    }
    for (text, node, at, target, visible) in &q.key_labels {
        if visible.get() && node.size.x > 0.0 && target.get() == Some(ui_camera) {
            let (x, y, w, h) = place(node, at);
            out.push_str(&format!("keylabel\t{}\t{x:.2}\t{y:.2}\t{w:.2}\t{h:.2}\n", text.0));
        }
    }
    for (mark, node, at, target, visible) in &q.marks {
        if visible.get() && node.size.x > 0.0 && target.get() == Some(ui_camera) {
            let (x, y, w, h) = place(node, at);
            out.push_str(&format!("mark\tmodel\t{:?}\t{x:.2}\t{y:.2}\t{w:.2}\t{h:.2}\n", mark.0));
        }
    }
    for (node, at, target, visible) in &q.cards {
        if visible.get() && node.size.x > 0.0 && target.get() == Some(ui_camera) {
            let (x, y, w, h) = place(node, at);
            out.push_str(&format!("message\tmodel\t{x:.0}\t{y:.0}\t{w:.0}\t{h:.0}\n"));
        }
    }
    for (words, node, at, target, visible, clip, font, colour) in &q.texts {
        if !visible.get() || node.size.x <= 0.0 || words.0.trim().is_empty() || clip.is_some_and(|c| !c.contains_point(at.translation)) || target.get() != Some(ui_camera) {
            continue;
        }
        let (x, y, w, h) = place(node, at);
        let size = match font.font_size {
            FontSize::Px(px) => px,
            _ => 0.0,
        };
        let c = colour.0.to_srgba();
        let hex = format!("{:02X}{:02X}{:02X}", (c.red * 255.0).round() as u8, (c.green * 255.0).round() as u8, (c.blue * 255.0).round() as u8);
        out.push_str(&format!("type\tmodel\t{size}\t{hex}\t{x:.2}\t{y:.2}\t{w:.2}\t{h:.2}\t{}\n", words.0.replace(['\t', '\n'], " ")));
    }
    out
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn write(
    doc: Res<Doc>,
    orbit: Res<crate::scene::Orbit>,
    snap: Res<Snapshot>,
    cameras: Option<Res<Cameras>>,
    named: Query<(&Named, &ComputedNode, &UiGlobalTransform, &ComputedUiTargetCamera, &InheritedVisibility, Option<&CalculatedClip>)>,
    windows: Query<(&Window, Has<PrimaryWindow>)>,
    ui: Res<UiScale>,
    kept: Res<crate::screen::Kept>,
    tab_row: Query<&crate::sheet::TabRow>,
    glass_pictures: Query<&RenderTarget, With<crate::glass::Behind>>,
    images: Res<Assets<Image>>,
    camera: Query<(&Camera, &GlobalTransform, &Projection), With<MainCamera>>,
    quiet: Quiet,
    mut last: Local<String>,
    mut file: Local<Option<Option<String>>>,
    mut said: Local<String>,
) {
    let file = file.get_or_insert_with(|| std::env::var("BUILDOS_MAP").ok());
    let (Some(file), Some(cameras)) = (file.as_ref(), cameras) else { return };
    // What the window said, each message once as it changes, as a person reads it: a
    // script that checks the words a person was given reads them from `<file>.said`.
    if *said != doc.message {
        *said = doc.message.clone();
        use std::io::Write;
        // (One taken down because it is no longer so leaves nothing to write.)
        if doc.message.is_empty() {
        } else if let Ok(mut log) = std::fs::OpenOptions::new().create(true).append(true).open(format!("{file}.said")) {
            // Line by line, as the screen writes it: a name at the head of a second
            // line was left as the job keeps it ("fixture-0030 is one of it") where
            // the screen read "Lavatory is one of it" (J25A, minor).
            let lines: Vec<String> = doc.message.lines().map(crate::theme::spoken).collect();
            let _ = writeln!(log, "{}", crate::panels::pretty(&lines.join(" | ")));
        }
    }
    let mut model = (IVec2::ZERO, Vec2::ZERO);
    let mut sheet = (IVec2::ZERO, Vec2::ZERO);
    for (window, primary) in &windows {
        let at = match window.position {
            WindowPosition::At(at) => at,
            _ => IVec2::ZERO,
        };
        if primary {
            model = (at, Vec2::new(window.width(), window.height()));
        } else {
            sheet = (at, Vec2::new(window.width(), window.height()));
        }
    }
    // The panels are drawn in units the lettering's step scales: a place on the screen is those units times the scale.
    let s = ui.0.max(0.1);
    let mut found: Vec<(&str, String, f32, f32, f32, f32)> = Vec::new();
    let mut away: Vec<(String, &str, f32, f32)> = Vec::new();
    for (name, node, place, target, visible, clip) in &named {
        if !visible.get() || node.size.x <= 0.0 {
            continue;
        }
        // What a panel has scrolled out of sight, or cut off at its edge, is not on
        // screen: a click there reaches nothing, and a script must not be told it would
        // (J19-37: buttons below the left panel's bottom edge were listed).
        if let Some(c) = clip.filter(|c| !c.contains_point(place.translation)) {
            // Where it has gone is said apart, so that a script can do what a person
            // does: turn the wheel over the panel, the way it lies, until it shows.
            // The sheet or the panel for a thing that clips it says where the wheel is turned (call 254): the middle of the scrolling panel whose
            // box holds the control across the window.
            let held = place.translation.x * node.inverse_scale_factor * s;
            let panel = quiet.scrolls.iter().find(|(pn, pt, ptarget)| ptarget.get() == Some(cameras.ui) && {
                let (c, half) = (pt.translation * pn.inverse_scale_factor * s, pn.size * pn.inverse_scale_factor * s / 2.0);
                held >= c.x - half.x && held <= c.x + half.x
            });
            if let (true, Some((pn, pt, _))) = (target.get() == Some(cameras.ui), panel) {
                // Below the bottom of what cuts it off, it is further down; else further up.
                let below = match c {
                    CalculatedClip::Rects(rects) => rects.iter().any(|r| r.world_to_clip_local.transform_point2(place.translation).y > r.rect.max.y),
                    _ => true,
                };
                let centre = pt.translation * pn.inverse_scale_factor * s;
                away.push((name.name.clone(), if below { "down" } else { "up" }, centre.x + model.0.x as f32, centre.y + model.0.y as f32));
            }
            continue;
        }
        let in_units = place.translation * node.inverse_scale_factor;
        let at = in_units * s;
        let on_model = target.get() == Some(cameras.ui);
        // What has scrolled off its panel is not on screen.
        if name.scrolls && on_model && (in_units.y < 8.0 || in_units.y > model.1.y / s - 8.0) {
            continue;
        }
        // The sheet's tables scroll under its heading and its tabs, over its foot.
        if name.scrolls && !on_model && (in_units.y < crate::sheet::HEAD_H || in_units.y > sheet.1.y / s - crate::sheet::FOOT_H) {
            continue;
        }
        let (window, corner) = if on_model { ("model", model.0) } else { ("sheet", sheet.0) };
        found.push((window, name.name.clone(), at.x + corner.x as f32, at.y + corner.y as f32, node.size.x * node.inverse_scale_factor * s, node.size.y * node.inverse_scale_factor * s));
    }
    // The words on both windows that are in sight, as they read: `text<TAB>model or sheet<TAB>the words<TAB>x<TAB>y`. A demonstration that counts what a
    // panel says (a word that stood twice, a line that is there) reads these.
    // And the words that are cut at the left or the right edge of what holds them: `cut<TAB>model or sheet<TAB>the words<TAB>x<TAB>y`. A list cuts a
    // row at its top or foot as it scrolls, and that is no fault; nothing is meant to cut a word or a figure at its side (calls 313 and 318).
    let mut words: Vec<(&str, String, f32, f32, bool)> = Vec::new();
    for (words_of, node, place, target, visible, clip, _, _) in &quiet.texts {
        if !visible.get() || node.size.x <= 0.0 || words_of.0.trim().is_empty() {
            continue;
        }
        if clip.is_some_and(|c| !c.contains_point(place.translation)) {
            continue;
        }
        let on_model = target.get() == Some(cameras.ui);
        let at = place.translation * node.inverse_scale_factor * s;
        let corner = if on_model { model.0 } else { sheet.0 };
        let half = node.size.x / 2.0;
        // Its middle is in sight (above); it is cut where a point one dot inside its left or its right end is not.
        let end = |sign: f32| place.translation + Vec2::new(sign * (half - 1.0).max(0.0), 0.0);
        let cut = clip.is_some_and(|c| !c.contains_point(end(-1.0)) || !c.contains_point(end(1.0)));
        words.push((if on_model { "model" } else { "sheet" }, words_of.0.replace(['\t', '\n'], " "), at.x + corner.x as f32, at.y + corner.y as f32, cut));
    }
    words.sort_by(|a, b| a.0.cmp(b.0).then(a.3.total_cmp(&b.3)).then(a.2.total_cmp(&b.2)).then(a.1.cmp(&b.1)));
    let mut spoken = String::new();
    for (window, w, x, y, _) in &words {
        spoken.push_str(&format!("text\t{window}\t{w}\t{}\t{}\n", x.round(), y.round()));
    }
    for (window, w, x, y, _) in words.iter().filter(|w| w.4) {
        spoken.push_str(&format!("cut\t{window}\t{w}\t{}\t{}\n", x.round(), y.round()));
    }
    // The box of a card laid over the model (the Cabinets card): `box<TAB>name<TAB>left<TAB>top<TAB>right<TAB>bottom`, so that a script
    // can ask whether it lies over what is drawn (call 197, point 11).
    let mut boxes = String::new();
    for (name, node, place, target, visible, _) in &named {
        if visible.get() && node.size.x > 0.0 && name.name.ends_with(" card") && target.get() == Some(cameras.ui) {
            let (c, half) = (place.translation * node.inverse_scale_factor * s, node.size * node.inverse_scale_factor * s / 2.0);
            boxes.push_str(&format!("box\t{}\t{}\t{}\t{}\t{}\n", name.name, (c.x - half.x + model.0.x as f32).round(), (c.y - half.y + model.0.y as f32).round(), (c.x + half.x + model.0.x as f32).round(), (c.y + half.y + model.0.y as f32).round()));
        }
    }
    found.sort_by(|a, b| a.0.cmp(b.0).then(a.1.cmp(&b.1)).then(a.3.total_cmp(&b.3)).then(a.2.total_cmp(&b.2)));
    let mut out = String::new();
    let mut before: Option<(&str, String)> = None;
    let mut count = 1;
    let mut sizes = String::new();
    for (window, name, x, y, w, h) in &found {
        if before.as_ref().is_some_and(|b| b.0 == *window && b.1 == *name) {
            count += 1;
        } else {
            count = 1;
        }
        before = Some((window, name.clone()));
        let called = if count == 1 { name.clone() } else { format!("{name} #{count}") };
        out.push_str(&format!("{window}\t{called}\t{}\t{}\n", x.round(), y.round()));
        sizes.push_str(&format!("size\t{window}\t{called}\t{}\t{}\n", w.round(), h.round()));
        // The same control's box as it is laid out, to a hundredth of a dot: `rect<TAB>window<TAB>name<TAB>left<TAB>top<TAB>width<TAB>height`.
        // A centre and a size each rounded to a whole dot put an edge half a dot off, and a check of a gap or of what is cut
        // then needed an allowance; it reads this row and needs none (call 263).
        sizes.push_str(&format!("rect\t{window}\t{called}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\n", x - w / 2.0, y - h / 2.0, w, h));
    }
    // What each switch of the Show list reads, so that a script can check what a button of
    // a trade set (call 177): `state<TAB>Ground<TAB>off`. And the level on show alone.
    {
        let show = &doc.show;
        let level = show.storey.as_ref().and_then(|s| snap.storeys.iter().find(|x| &x.path == s)).map(|s| s.name.clone()).unwrap_or_else(|| "all".to_string());
        for (name, on) in [
            ("Ground", show.ground),
            ("Finishes", show.finishes),
            ("Framing", show.framing),
            ("Trim", show.trim),
            ("Architectural", show.architecture),
            ("Roof", show.roof),
            ("Mechanical", show.mechanical),
            ("Electrical", show.electrical),
            ("Plumbing", show.plumbing),
            ("See through", show.ghost),
            ("Dimensions", show.sizes),
            ("Known, Assumed, Unknown", show.certainty),
            ("Clashes", show.clashes),
        ] {
            out.push_str(&format!("state\t{name}\t{}\n", if on { "on" } else { "off" }));
        }
        out.push_str(&format!("state\tLevel\t{level}\n"));
    }
    out.push_str(&boxes);
    // The controls that are in a menu that is shut, and the control that opens it (call 242, point 3): `way<TAB>Larger lettering<TAB>Job menu`.
    for (control, opener) in crate::clusters::ways(&doc, &snap) {
        out.push_str(&format!("way\t{control}\t{opener}\n"));
    }
    away.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(b.1)));
    away.dedup_by(|a, b| a.0 == b.0);
    for (name, way, x, y) in &away {
        out.push_str(&format!("away\t{name}\t{way}\t{x:.0}\t{y:.0}\n"));
    }
    // The plan, once the view is straight down: its zero, and pixels to the foot.
    if let (true, Ok((camera, eye, Projection::Orthographic(_)))) = (doc.plan, camera.single()) {
        let floor = doc.show.storey.as_ref().and_then(|s| snap.storeys.iter().find(|x| x.path == *s)).and_then(|s| s.elevation).unwrap_or(0.0);
        if let (Ok(zero), Ok(one)) = (camera.world_to_viewport(eye, to_view(doc.origin, [0.0, 0.0, floor])), camera.world_to_viewport(eye, to_view(doc.origin, [1.0, 0.0, floor]))) {
            out.push_str(&format!("plan\t{:.2}\t{:.2}\t{:.4}\n", zero.x + model.0.x as f32, zero.y + model.0.y as f32, one.x - zero.x));
        }
    }
    // What the Job panel says under a level's Floor where its figure is not the rooms' (call 193, F):
    // `note<TAB>Floor<TAB>out to the walls' center lines`.
    for storey in &snap.storeys {
        if let Some(said) = crate::panels::floor_note(&snap, storey) {
            out.push_str(&format!("note\tFloor\t{said}\n"));
        }
    }
    // The count the Trim switch reads (the model's): `count<TAB>Trim<TAB>27`.
    if crate::panels::trim_shown(&snap) > 0 {
        out.push_str(&format!("count\tTrim\t{}\n", crate::panels::trim_shown(&snap)));
    }
    // Where each piece of outside trim the model lays is on screen, at its two ends (call 184), in 3D with the Trim switch on:
    // `trim<TAB>kind<TAB>the thing it trims<TAB>x1<TAB>y1<TAB>x2<TAB>y2<TAB>its width in pixels`. A demonstration measures a picture against these.
    if let (true, Ok((camera, eye, _))) = (doc.show.trim && !doc.plan && !snap.trim.pieces.is_empty(), camera.single()) {
        for p in &snap.trim.pieces {
            let at = |q: [f64; 3]| camera.world_to_viewport(eye, to_view(doc.origin, q)).ok();
            let (a, b) = (at(p.from), at(p.to));
            // How wide it looks: the board's width carried across the way its face lies, at the middle.
            let mid = [(p.from[0] + p.to[0]) / 2.0, (p.from[1] + p.to[1]) / 2.0, (p.from[2] + p.to[2]) / 2.0];
            let run = [p.to[0] - p.from[0], p.to[1] - p.from[1], p.to[2] - p.from[2]];
            let across = [p.face[1] * run[2] - p.face[2] * run[1], p.face[2] * run[0] - p.face[0] * run[2], p.face[0] * run[1] - p.face[1] * run[0]];
            let long = (across[0] * across[0] + across[1] * across[1] + across[2] * across[2]).sqrt().max(1e-12);
            let side = [mid[0] + across[0] / long * p.width, mid[1] + across[1] / long * p.width, mid[2] + across[2] / long * p.width];
            let wide = match (at(mid), at(side)) {
                (Some(m), Some(n)) => m.distance(n),
                _ => 0.0,
            };
            if let (Some(a), Some(b)) = (a, b) {
                out.push_str(&format!("trim\t{}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.1}\n", p.kind.words(), p.of, a.x + model.0.x as f32, a.y + model.0.y as f32, b.x + model.0.x as f32, b.y + model.0.y as f32, wide));
            }
        }
    }
    // The bench (call 195): where the item's own width, depth and height run on screen, along its middle (so that they are
    // the same wherever its sides go when a size is typed), and where the house's south-west corner stood on the ground
    // when the house is in view. `bench<TAB>width<TAB>x1<TAB>y1<TAB>x2<TAB>y2` and `house<TAB>x<TAB>y`. A demonstration measures a
    // picture against these.
    if let Ok((camera, eye, _)) = camera.single() {
        let at = |q: Vec3| camera.world_to_viewport(eye, q).ok().map(|p| (p.x + model.0.x as f32, p.y + model.0.y as f32));
        match (&doc.bench, &snap.bench) {
            (Some(_), Some(l)) => {
                let (w, d, h) = (l.size[0] as f32, l.size[1] as f32, l.size[2] as f32);
                for (what, a, b) in [("width", Vec3::new(-w / 2.0, 0.0, 0.0), Vec3::new(w / 2.0, 0.0, 0.0)), ("depth", Vec3::new(0.0, 0.0, -d / 2.0), Vec3::new(0.0, 0.0, d / 2.0)), ("height", Vec3::ZERO, Vec3::new(0.0, h, 0.0))] {
                    if let (Some(a), Some(b)) = (at(a), at(b)) {
                        out.push_str(&format!("bench\t{what}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\n", a.0, a.1, b.0, b.1));
                    }
                }
                // The block of the shape that is picked (call 205): its front edge at its foot, and the item's own at the floor, on
                // screen, so that a demonstration measures one against the other in the picture.
                // `edge<TAB>block<TAB>x1<TAB>y1<TAB>x2<TAB>y2` and `edge<TAB>item<TAB>...`.
                // What the picked block's rows read, as the table writes them: `shape<TAB>block<TAB>N<TAB>made of<TAB>form<TAB>there when<TAB>the six figures`.
                if let Some((s, n)) = snap.bench_shape.as_ref().zip(doc.shape_block).filter(|(s, n)| (1..=s.pieces.len()).contains(n)) {
                    let piece = &s.pieces[n - 1];
                    out.push_str(&format!("shape\tblock\t{n}\t{}\t{}\t{}\t{}\n", piece.made.word(), if piece.round { "round" } else { "box" }, piece.when.clone().unwrap_or_else(|| "always".to_string()), piece.figures().join("\t")));
                }
                if let Some(Some(block)) = snap.bench_shape.as_ref().zip(doc.shape_block).and_then(|(s, n)| s.worked.get(n.wrapping_sub(1))) {
                    for (what, x, y, z) in [("block", (block.lo[0], block.hi[0]), block.lo[1], block.lo[2]), ("item", (-(w as f64) / 2.0, w as f64 / 2.0), -(d as f64) / 2.0, 0.0)] {
                        let end = |x: f64| at(Vec3::new(x as f32, z as f32, -y as f32));
                        if let (Some(a), Some(b)) = (end(x.0), end(x.1)) {
                            out.push_str(&format!("edge\t{what}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\n", a.0, a.1, b.0, b.1));
                        }
                    }
                }
            }
            (None, _) if !doc.plan => {
                if let Some(p) = snap.extent.and_then(|(lo, _, _)| at(to_view(doc.origin, [lo[0], lo[1], 0.0]))) {
                    out.push_str(&format!("house\t{:.1}\t{:.1}\n", p.0, p.1));
                }
                // The middle of what is drawn: what a swing begun off the model turns about (call 197, point 14).
                if let Some(p) = snap.extent.and_then(|(lo, hi, top)| at(to_view(doc.origin, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, top / 2.0]))) {
                    out.push_str(&format!("middle\t{:.1}\t{:.1}\n", p.0, p.1));
                }
            }
            _ => {}
        }
    }
    // Each piece of a run that has no size, where it is drawn as its dashed centerline (call 209 point 6): `unsized<TAB>path<TAB>x1<TAB>y1<TAB>x2<TAB>y2`,
    // its two ends on screen. A demonstration reads the colour of the picture along it.
    if let (None, Ok((camera, eye, _))) = (&doc.bench, camera.single()) {
        for p in &snap.drawn {
            if let (Shape::Run { a, b, round: None, rect: None }, true) = (&p.shape, p.kind.is_segment()) {
                if let (Ok(q), Ok(r)) = (camera.world_to_viewport(eye, to_view(doc.origin, *a)), camera.world_to_viewport(eye, to_view(doc.origin, *b))) {
                    out.push_str(&format!("unsized\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\n", p.path, q.x + model.0.x as f32, q.y + model.0.y as f32, r.x + model.0.x as f32, r.y + model.0.y as f32));
                }
            }
        }
    }
    // Where a place in the middle of each wall's gable is on screen, in 3D (call 192): halfway up between the wall's top and the roof's
    // surface over the middle of the wall (the model's top line), and the apex of that line:
    // `gable<TAB>the wall<TAB>x<TAB>y<TAB>apex x<TAB>apex y<TAB>feet along<TAB>feet up<TAB>wall x<TAB>wall y` (the last two: the wall's own face, halfway up). A demonstration reads the picture there.
    if let (false, Ok((camera, eye, _))) = (doc.plan, camera.single()) {
        for p in &snap.drawn {
            let (Shape::Wall { a, b, base, height, .. }, Some(g)) = (&p.shape, snap.gables.get(&p.path)) else { continue };
            if g.top.len() < 2 {
                continue;
            }
            let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
            let (s0, s1) = (g.top[0].0, g.top[g.top.len() - 1].0);
            let mid = (s0 + s1) / 2.0;
            let roof = g.top.windows(2).find(|w| mid >= w[0].0 && mid <= w[1].0).map(|w| w[0].1 + (w[1].1 - w[0].1) * (mid - w[0].0) / (w[1].0 - w[0].0).max(1e-9)).unwrap_or(g.top[0].1);
            let up = base + height + (roof - (base + height)) / 2.0;
            let apex = g.top.iter().copied().fold(g.top[0], |m, q| if q.1 > m.1 { q } else { m });
            let place = |s: f64, z: f64| camera.world_to_viewport(eye, to_view(doc.origin, [a[0] + (b[0] - a[0]) * s / long, a[1] + (b[1] - a[1]) * s / long, z])).ok();
            if let (Some(m), Some(t), Some(w)) = (place(mid, up), place(apex.0, apex.1), place(mid, base + height / 2.0)) {
                out.push_str(&format!("gable\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\t{:.2}\t{:.2}\t{:.0}\t{:.0}\n", p.path, m.x + model.0.x as f32, m.y + model.0.y as f32, t.x + model.0.x as f32, t.y + model.0.y as f32, mid, up, w.x + model.0.x as f32, w.y + model.0.y as f32));
            }
        }
    }
    // What the selected wall's panel says of its gable (call 192): `gable_panel<TAB>the wall<TAB>40.00 SF<TAB>Assumed`.
    if let Some(el) = &snap.selected {
        if let Some((value, unit, status)) = crate::panels::gable_stat(&snap, el) {
            out.push_str(&format!("gable_panel\t{}\t{} {}\t{:?}\n", el.path, value, unit, status));
        }
    }
    // The north arrow: how far its needle is turned (degrees clockwise from up) and how flat the disc lies (call 218, point 7).
    {
        let a = crate::nav::north_arrow(orbit.now.1, orbit.now.2);
        let across = named.iter().find(|(n, _, _, _, v, _)| n.name == "North arrow" && v.get()).map(|(_, node, ..)| node.size.x * node.inverse_scale_factor * s).unwrap_or(0.0);
        out.push_str(&format!("arrow\t{:.1}\t{:.2}\t{:.0}\n", a.needle.to_degrees().rem_euclid(360.0), a.flat, across));
    }
    // The selected thing as it lies on the screen: its name, the middle of its box, and its width and height in dots
    // (call 218, point 10): a demonstration follows a receptacle or a door down a dive by it.
    if let (Some(path), Ok((camera, eye, _))) = (&doc.selected, camera.single()) {
        let shown: Vec<Vec2> = crate::scene::corners_of(&doc, &snap, path).iter().filter_map(|c| camera.world_to_viewport(eye, *c).ok()).collect();
        if let Some(first) = shown.first() {
            let (lo, hi) = shown.iter().fold((*first, *first), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
            let name = snap.selected.as_ref().map(|e| e.name.clone()).unwrap_or_else(|| path.clone());
            out.push_str(&format!("selected\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.0}\n", name, (lo.x + hi.x) / 2.0 + model.0.x as f32, (lo.y + hi.y) / 2.0 + model.0.y as f32, hi.x - lo.x, hi.y - lo.y));
        }
    }
    // Where the two windows stand, the screen they are on, which panels are in the model window and why, the lettering, and the size
    // of every control on both (call 222): `window<TAB>model<TAB>x<TAB>y<TAB>width<TAB>height`, `screen<TAB>width<TAB>height`,
    // `panel<TAB>Job<TAB>shown`, `size<TAB>model<TAB>Wall<TAB>52<TAB>44`.
    out.push_str(&format!("window\tmodel\t{}\t{}\t{}\t{}\n", model.0.x, model.0.y, model.1.x.round(), model.1.y.round()));
    out.push_str(&format!("window\tsheet\t{}\t{}\t{}\t{}\n", sheet.0.x, sheet.0.y, sheet.1.x.round(), sheet.1.y.round()));
    if let Some(screen) = kept.screen {
        out.push_str(&format!("screen\t{}\t{}\n", screen.0, screen.1));
    }
    let lay = crate::panels::layout(&doc);
    for (i, name) in ["Job", "Details", "Tools"].into_iter().enumerate() {
        let why = if lay.shown[i] { "shown" } else if i < 2 && doc.fit.folded[i] && !doc.show.away[i] { "folded" } else { "away" };
        out.push_str(&format!("panel\t{name}\t{why}\n"));
    }
    // The dock is one line always (call 264); the row keeps its shape for the scripts that read it, and says 0 as it did for one line (call 276).
    out.push_str(&format!("tools\tlines\t0\t{}\n", lay.bar.round()));
    // The step shown and its scale, as scripts read them, then the step chosen (call 283).
    out.push_str(&format!("lettering\t{}\t{:.2}\t{}\n", doc.fit.shown(), s, doc.fit.lettering));
    // The picture behind the glass, against the window's own size: it is the window's size over six, each way.
    if let (Ok(RenderTarget::Image(behind)), Some((window, _))) = (glass_pictures.single(), windows.iter().find(|(_, primary)| *primary)) {
        if let Some(picture) = images.get(&behind.handle) {
            out.push_str(&format!("glass\t{}\t{}\t{}\t{}\n", picture.width(), picture.height(), window.physical_width(), window.physical_height()));
        }
    }
    out.push_str(&crate::second::map_lines(&doc, &snap, sheet.0));
    // How many lines the estimate's row of tabs should stand on at this width and lettering (call 224, point 1).
    if let Ok(row) = tab_row.single() {
        out.push_str(&format!("tabs\t{}\t{}\n", row.0.len(), crate::sheet::tab_lines(&row.0, sheet.1.x, s)));
    }
    out.push_str(&sizes);
    out.push_str(&quiet_lines(&quiet, cameras.ui, model.0, s));
    out.push_str(&spoken);
    if out != *last {
        // Written whole, then put in place, so a script never reads half of it.
        let part = format!("{file}.part");
        if std::fs::write(&part, &out).is_ok() && std::fs::rename(&part, file).is_ok() {
            *last = out;
        }
    }
}

#[cfg(test)]
mod frame_count_tests {
    use super::*;
    use buildos_world::name::WORD;

    /// A script waits on frames drawn, not on the clock: each frame the count beside the map goes up by one, and only when the map is asked for.
    #[test]
    fn the_count_of_frames_is_written_beside_the_map_once_a_frame_and_only_when_asked() {
        let dir = std::env::temp_dir().join(format!("{WORD}-frames-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let map = dir.join("map.txt").to_string_lossy().to_string();
        let mut n = 0u64;
        for want in 1..=3u64 {
            count_frame(Some(&map), &mut n);
            assert_eq!(std::fs::read_to_string(format!("{map}.frames")).unwrap().trim(), want.to_string(), "after frame {want}");
        }
        assert!(!std::path::Path::new(&map).exists(), "the map itself is not touched by the count");
        let none = dir.join("none.txt").to_string_lossy().to_string();
        count_frame(None, &mut n);
        assert_eq!(n, 4, "the count goes on without a file");
        assert!(!std::path::Path::new(&format!("{none}.frames")).exists(), "with no map asked for, nothing is written");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
