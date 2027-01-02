//! The 3D window and the sheet window.
//!
//! Both are views over one job world (`buildos-world`). Nothing here works out a
//! quantity: the windows draw what the world holds, send the estimator's edits to it,
//! and draw again. The sheet is a second operating-system window on the same world, so
//! it can sit on another monitor and it follows every edit as it is made.
//!
//!   buildos-app [job file] [roof path]
//!
//! A job file that is not there yet is a new job, written when it is first saved; with
//! no file named, the job is `job.json` in the folder the program was started in.
//!
//! The whole building is drawn: walls, floors, doors and windows, the roof, and the ducts,
//! pipes, conduit, cable, equipment and fixtures in it. Click anything to select it; click
//! the ground to let go. Click a row of the sheet to select it in the 3D view.
//!
//! The screen is laid out the way a building game's is (DECISIONS.md, call 55): the
//! price and Save, Undo, Redo along the top; levels, drawings and what is on show down
//! the left; the build bar along the bottom, with the fields of the tool in hand over
//! it; what is selected, as fields and buttons, down the right. Every button says the
//! key that does the same.
//!
//! Moving: drag with the right button to turn, with the middle button to pan; scroll to
//! zoom; W A S D move over the ground, Q and E go down and up.
//!   1 to 9, 0  take a build tool in hand            Esc      let go
//!   T          plan view or 3D                     V        go in on foot, or come out
//!   F          frame the building                  X        see through the building
//!   Ctrl+S, F2 save      Ctrl+Z, Z undo      Ctrl+Y, Y redo      Delete  delete
//!   F12        save a picture of both windows      PgUp/PgDn  one level at a time
//!
//! A value set here is entered as Assumed, with its source saying it was set in the
//! window: the estimator chose it, and nobody has yet said where it comes from.
//!
//! BUILDOS_GRAPHICS=plain draws without ambient occlusion, for a machine with no
//! graphics card. BUILDOS_MAP=<file> writes where each button is on screen, for a
//! script that drives the real pointer (`map`).
//!
//! * `model`: the open job, and the one reading of it every window draws.
//! * `theme`: the palette, the typeface, and what panels are made of.
//! * `scene`: the building in space.
//! * `panels`: the main window's panels, and what is written on the model.
//! * `plans`: the drawings laid under the storeys, read off their files.
//! * `sheet`: the sheet window.
//! * `map`: where each button is, written out for a script.

mod bench;
mod bring;
mod clashmarks;
mod clusters;
mod dress;
mod legend;
mod map;
mod model;
mod nav;
mod panels;
mod pointed;
mod plans;
mod glass;
mod scene;
mod screen;
mod second;
mod sheet;
mod skylight;
mod theme;
mod trades;
mod tools;

use buildos_world::name::{NAME, WORD};
use std::path::PathBuf;

use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{PrimaryWindow, WindowPosition, WindowRef};

use model::{Doc, Entry, Show, Snapshot, Tab, Tone, PRICED, SOURCE};
use buildos_world::value::Status;
use buildos_world::{file, solve, units, Footprint, Kind, Recipe, Rise, Solved, Val};
use scene::Orbit;

fn main() {
    let mut args = std::env::args().skip(1);
    // With no job named, the job is `job.json` in the folder the program was started in.
    let path = args.next().unwrap_or_else(|| "job.json".to_string());
    let roof_arg = args.next();
    let doc = match build_doc(path.clone(), roof_arg) {
        Ok(doc) => doc,
        Err(why) => {
            eprintln!("{WORD}-app: {why}");
            std::process::exit(1);
        }
    };
    let graphics = scene::Graphics { full: std::env::var("BUILDOS_GRAPHICS").map(|v| v != "plain").unwrap_or(true) };
    // What a person set on this computer, and how the two windows open (call 222). A demonstration that names no settings opens them
    // as the program always did.
    let kept = screen::Kept::start();
    let (model_size, _) = screen::opening(&kept);
    let least = screen::MODEL_LEAST;
    let resize_constraints = bevy::window::WindowResizeConstraints { min_width: least.0 as f32, min_height: least.1 as f32, ..default() };

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window { title: format!("{NAME}: model"), resolution: model_size.into(), position: WindowPosition::At(IVec2::new(0, 0)), resize_constraints, visible: screen::may_be_seen(kept.old_ways, false), ..default() }),
            // Closing is ours to answer: work not saved is never dropped without a word.
            close_when_requested: false,
            ..default()
        }))
        .add_plugins(MeshPickingPlugin)
        .init_gizmo_group::<scene::RoofLines>()
        .init_gizmo_group::<scene::BrokenLines>()
        .init_gizmo_group::<scene::RunLines>()
        .init_gizmo_group::<scene::GridLines>()
        .init_gizmo_group::<scene::Highlight>()
        .init_gizmo_group::<scene::RoomLines>()
        .insert_resource(ClearColor(theme::canvas()))
        .insert_resource(doc)
        .insert_resource(kept)
        .insert_resource(graphics)
        .init_resource::<Snapshot>()
        .init_resource::<scene::Drawing>()
        .init_resource::<dress::Patterns>()
        .init_resource::<plans::Plans>()
        .init_resource::<panels::Scrolls>()
        .insert_resource(Orbit::new())
        .init_resource::<scene::Feel>()
        .init_resource::<scene::Carry>()
        .add_plugins(glass::GlassPlugin)
        .add_observer(scene::pressed)
        .add_observer(scene::dragging)
        .add_systems(Startup, (scene::setup, glass::setup, setup).chain())
        .add_systems(Startup, game_time)
        .add_systems(Last, closing)
        .add_systems(Update, (glass::resize, scene::track_view))
        .init_gizmo_group::<scene::Pen<0, 0>>()
        .init_gizmo_group::<scene::Pen<1, 0>>()
        .init_gizmo_group::<scene::Pen<2, 0>>()
        .init_gizmo_group::<scene::Pen<3, 0>>()
        .init_gizmo_group::<scene::Pen<4, 0>>()
        .init_gizmo_group::<scene::Pen<5, 0>>()
        .init_gizmo_group::<scene::Pen<0, 1>>()
        .init_gizmo_group::<scene::Pen<1, 1>>()
        .init_gizmo_group::<scene::Pen<2, 1>>()
        .init_gizmo_group::<scene::Pen<3, 1>>()
        .init_gizmo_group::<scene::Pen<4, 1>>()
        .init_gizmo_group::<scene::Pen<5, 1>>()
        .add_systems(Update, (second::step, second::rebuild, second::cameras, second::draw::<0>, second::draw::<1>, second::captions).chain().after(panels::place_labels).before(map::write))
        .add_systems(Update, (screen::track, screen::put_windows, screen::keep_least, screen::follow, screen::recover, screen::keep).chain().before(model::refresh))
        .add_systems(
            Update,
            ((tools::frame_begins, keys).chain(), plans::dropped, plans::read, tools::clicks, scene::carry, tools::record, (scene::orbit_input, scene::room_for_card).chain(), model::refresh, scene::rebuild, scene::tint, panels::rebuild, sheet::rebuild, (scene::sun_study, scene::place_camera, scene::widen_runs, scene::ground_tone, glass::follow, scene::trace_view, scene::pivot_mark, scene::north_follow).chain(), tools::pointer, scene::draw_lines, tools::preview, panels::place_labels, panels::write_pointer, (panels::scroll_panels, panels::whole_rows).chain(), map::write).chain(),
        )
        // The frames drawn, beside the map, for a script that waits on the window and not on the clock (call 237).
        .add_systems(Update, map::frames.after(map::write))
        // The clashes' marks (call 490): after the panels, and before what puts each label at its place.
        .init_resource::<clashmarks::Marks>()
        .add_systems(Update, (clashmarks::with_the_tab.after(tools::clicks).before(model::refresh), clashmarks::draw.after(scene::place_camera).after(panels::rebuild).before(panels::place_labels)))
        .add_systems(Update, panels::let_go_of_the_undrawn.after(scene::rebuild))
        // A list a button opens on the sheet is brought into view (call 490, point 1), before the panels ease to where they are going.
        .add_systems(Update, (sheet::opened_list_in_view, sheet::priced_line_in_view).before(panels::scroll_panels))
        // The price stands at the foot of the recap while its own line is below what is seen (contract 498S, point 4).
        .add_systems(Update, sheet::price_foot_shown.after(sheet::rebuild))
        .add_systems(Update, pointed::name_pointed.after(sheet::rebuild).before(panels::place_labels))
        // The legend's rows are what the scene has just drawn, kept for the panels drawn after it; a mark's word, once the panels stand (contract 495K).
        .add_systems(Update, (legend::keep.after(scene::rebuild).before(panels::rebuild), pointed::mark_said.after(sheet::rebuild).after(scene::place_camera)))
        .add_systems(Update, (panels::hover_wash, panels::key_tip, panels::message_goes, panels::message_display, clusters::measure_view_cluster, panels::measure_tool_panel).after(panels::rebuild))
        .add_systems(Update, (clusters::close_on_outside_click.after(scene::orbit_input), clusters::grow.after(model::refresh)).before(panels::rebuild))
        .run();
}

/// With BUILDOS_FRAME=<seconds> set, no frame counts for more than that much of the program's own time, however long it took
/// to draw: on a slow renderer a flight of a second is then made of many frames, and a demonstration can read its curve. (Without
/// it the longest a frame counts for is a quarter of a second, as the engine has it.)
fn game_time(mut time: ResMut<Time<Virtual>>) {
    if let Some(max) = std::env::var("BUILDOS_FRAME").ok().and_then(|v| v.parse::<f64>().ok()).filter(|v| *v > 0.0) {
        time.set_max_delta(std::time::Duration::from_secs_f64(max));
    }
}

/// A job opened as a window holds it: read from its file (or new, where there is none yet).
pub fn build_doc(path: String, roof_arg: Option<String>) -> Result<Doc, String> {
    build_doc_with(path, roof_arg, None)
}

/// The same, with the job's text given where it was taken from a recovery copy: it is the job, not yet saved.
pub fn build_doc_with(path: String, roof_arg: Option<String>, taken: Option<String>) -> Result<Doc, String> {
    // A job file that is not there yet is a new job: it is written when it is first saved.
    let fresh = taken.is_none() && !std::path::Path::new(&path).exists();
    let (mut job, report) = if fresh {
        let title = std::path::Path::new(&path).file_stem().and_then(|s| s.to_str()).unwrap_or("job").replace(['-', '_'], " ");
        (buildos_world::Job::new(&title, WORD, &buildos_world::job::now()[..10]), file::LoadReport::default())
    } else {
        let text = match (&taken, std::fs::read_to_string(&path)) {
            (Some(t), _) => t.clone(),
            (None, Ok(t)) => t,
            (None, Err(e)) => {
                return Err(format!("cannot read {path}: {e}"));
            }
        };
        match file::open(&text) {
            Ok(x) => x,
            Err(e) => {
                return Err(format!("{path}: {e}"));
            }
        }
    };
    // A roof named on the command line has to be a roof in the job.
    if let Some(named) = &roof_arg {
        if job.kind(named) != Some(Kind::Roof) {
            return Err(format!("{named} is not a roof in {path}"));
        }
    }
    // The roof on show: the one named, else the first solved from a footprint, else the first.
    let roof = roof_arg.or_else(|| solve::roofs(&mut job).into_iter().next()).or_else(|| job.order.iter().find_map(|e| (job.world.get::<Kind>(*e) == Some(&Kind::Roof)).then(|| job.world.get::<buildos_world::Node>(*e).map(|n| n.path.clone())).flatten()));
    // A new job starts with the starter's assemblies in, every room and every roof priced by its kind, and each card on its
    // first pick (call 400): one function of the model holds it. A job read from a file, or taken from a recovery copy, is as it was.
    let started = fresh.then(|| buildos_world::starter::start(&mut job));
    if fresh {
        job.derive();
    }
    let carried = buildos_world::view::carried_now(&mut job);
    let (tone, message) = if taken.is_some() {
        (Tone::Done, "Took the recovered work. It is not saved yet: Save keeps it.".to_string())
    } else if let Some(Err(why)) = &started {
        (Tone::Warned, format!("A new job, not yet saved. The sample assemblies did not come in: {why}."))
    } else if fresh {
        (Tone::Done, "A new job, not yet saved. Next, at the top left, says where to start.".to_string())
    } else if let Some(gone) = report.list_gone_said() {
        (Tone::Warned, format!("Opened. {}{}.", gone[..1].to_uppercase(), &gone[1..]))
    } else if report.stale.is_empty() {
        (Tone::Done, "Opened.".to_string())
    } else { (Tone::Warned, format!("Opened. Figures in the file did not match its geometry for {} and were worked out again.", report.stale.join(", "))) };
    let has_roof = roof.is_some();
    let has_lines = job.order.iter().any(|e| job.world.get::<buildos_world::Cost>(*e).is_some_and(|c| !c.lines.is_empty()));
    // The job as it was opened: what the first step undone goes back to.
    let mut draw = tools::Draw { last_text: file::save(&mut job), ..default() };
    if let Some(Ok(start)) = &started {
        for (tool, pick) in &start.picks {
            draw.priced.insert(*tool, Some(pick.clone()));
        }
    }
    // Work from before the program stopped, beside this job and newer than it (call 222, point 6).
    let recovered = if taken.is_none() && !screen::old_ways() { screen::find_recovery(std::path::Path::new(&path)) } else { None };
    let mut doc = Doc {
        job,
        path: PathBuf::from(path),
        roof,
        selected: None,
        together: Vec::new(),
        card_away: false,
        card_more: false,
        hint_only: false,
        hover: None,
        message,
        tone,
        revision: 1,
        geometry: 1,
        entry: None,
        form: Vec::new(),
        form_at: 0,
        pressed: Vec::new(),
        go: None,
        // A job that is already priced opens with the checklist folded to its one
        // next step: nine ticks out of ten took the head of the panel (call 117).
        steps_open: !has_lines,
        look_at: None,
        bench: None,
        bench_ask: None,
        shape_block: None,
        shaping: None,
        dropped: None,
        choosing: false,
        pricing_item: None,
        pricing_groups: false,
        pricing_group: None,
        not_priced_list: false,
        show_line: None,
        sheet_more: false,
        open_folds: Default::default(),
        item_typed: None,
        give: None,
        placing: None,
        lost: None,
        browse: None,
        fresh: false,
        entry_line: None,
        held_far: None,
        measuring: None,
        origin: [0.0; 3],
        framed: false,
        frame_on: None,
        pointer: None,
        shots: 0,
        edited: fresh || taken.is_some(),
        plan: false,
        plan_level: None,
        carried,
        trade: None,
        before_trade: None,
        also: None,
        twice: Vec::new(),
        walk: false,
        sun: model::SunStudy::default(),
        tilt_dive: true,
        show: Show { architecture: true, roof: true, mechanical: true, electrical: true, plumbing: true, ghost: false, storey: None, certainty: false, clashes: false, clash_glass: None, ground: true, framing: false, trim: true, finishes: true, demolition: true, existing: true, off_levels: Default::default(), off_systems: Default::default(), away: [false; 3], sizes: false },
        // The sheet opens on the estimate once anything is priced; before that, on what
        // has been taken off.
        tab: if has_lines { Tab::Estimate } else if has_roof { Tab::Roof } else { Tab::Building },
        draw,
        marking: None,
        beside: Vec::new(),
        choosing_layout: false,
        keeping_layout: None,
        opening_layout: false,
        jobs_here: Vec::new(),
        scan_feet: false,
        scan_side: None,
        fit: screen::Fit::default(),
        second: second::Second::default(),
        recovered,
        glass: Default::default(),
    };
    // What the program said on opening is the first of what was said.
    let first = doc.message.clone();
    doc.glass.keep(&first);
    Ok(doc)
}

fn setup(mut commands: Commands, mut fonts: ResMut<Assets<Font>>, camera: Query<Entity, With<scene::MainCamera>>, kept: Res<screen::Kept>) {
    commands.insert_resource(theme::load_fonts(&mut fonts));
    // The main window's panels are drawn by the 3D camera itself, over the finished picture.
    let ui = camera.single().expect("the 3D camera is there");
    // The sheet: a second window on the same world. Its camera looks at a layer nothing
    // 3D is on, so the model's lines are not drawn over the sheet.
    let (_, sheet_size) = screen::opening(&kept);
    let least = screen::SHEET_LEAST;
    let resize_constraints = bevy::window::WindowResizeConstraints { min_width: least.0 as f32, min_height: least.1 as f32, ..default() };
    let window = commands.spawn((Window { title: format!("{NAME}: estimate"), resolution: sheet_size.into(), position: WindowPosition::At(IVec2::new(1610, 0)), resize_constraints, visible: screen::may_be_seen(kept.old_ways, false), ..default() }, sheet::SheetWindow)).id();
    // The controls' camera is drawn last, over the plans a half may show (call 222, part C): order 5, clearing nothing while a plan is under it.
    let sheet = commands.spawn((Camera2d, Camera { order: 5, ..default() }, Msaa::Off, RenderLayers::layer(1), RenderTarget::Window(WindowRef::Entity(window)), second::UiCamera)).id();
    second::spawn_cameras(&mut commands, window);
    commands.insert_resource(panels::Cameras { ui, sheet });
}

/// Change between 3D, plan and on foot. Going in on foot puts the eye at standing height
/// on the storey on show, in the middle of the building; coming out puts the view back.
pub fn set_view(doc: &mut Doc, orbit: &mut Orbit, snap: &Snapshot, plan: bool, walk: bool) {
    if doc.plan == plan && doc.walk == walk {
        return;
    }
    // The bench (call 195) is looked at in 3D from outside: a plan or a walk is for the house.
    if doc.bench.is_some() && (plan || walk) {
        doc.say(Tone::Refused, format!("No {} while editing an item. Esc first.", if walk { "walk" } else { "plan" }));
        doc.touch();
        return;
    }
    if walk && !doc.walk {
        let floor = doc.show.storey.as_ref().and_then(|s| snap.storeys.iter().find(|x| x.path == *s)).or(snap.storeys.first()).and_then(|s| s.elevation).unwrap_or(0.0) as f32;
        orbit.target = Vec3::new(0.0, floor + scene::EYE_FT, 0.0);
        orbit.pitch = 0.04;
        orbit.yaw = 1.9;
        doc.say(Tone::Done, "Walk: W A S D to move, right-drag to look, V to leave.");
    } else if !walk && doc.walk {
        orbit.go_home();
        doc.say(Tone::Done, "Back outside.");
    }
    // A plan is of one level. Asked for with every level on show, on a job with a
    // roof or more than one level, it put the roof, solid, over everything: a finished
    // house on plan was a dark slab with no floor plan under it (J25B-3, the finding
    // that failed the look a third time). The plan puts one level on show: the lowest
    // with a door or a window in it, else the lowest. Leaving the plan puts every
    // level back, unless another was chosen meanwhile.
    if plan && !doc.plan && doc.show.storey.is_none() && (snap.storeys.len() > 1 || (!snap.storeys.is_empty() && !snap.planes.is_empty())) {
        let by_height = |a: &&buildos_world::building::StoreyTotals, b: &&buildos_world::building::StoreyTotals| a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX));
        let level = snap.storeys.iter().filter(|s| s.doors + s.windows > 0).min_by(by_height).or_else(|| snap.storeys.iter().min_by(by_height));
        if let Some(level) = level {
            doc.show.storey = Some(level.path.clone());
            doc.plan_level = Some(level.path.clone());
        }
    } else if !plan && doc.plan {
        if doc.plan_level.is_some() && doc.show.storey == doc.plan_level {
            doc.show.storey = None;
        }
        doc.plan_level = None;
    }
    // Leaving the plan takes back what the plan was carried over by.
    if !plan && doc.plan && !orbit.leave_plan(walk) {
        let back = orbit.plan_delta;
        orbit.target -= back;
        orbit.plan_delta = Vec3::ZERO;
    }
    doc.plan = plan;
    doc.walk = walk;
    // Coming onto the plan, the house is brought to the middle of the part of the window the glass leaves free (call 248, point 5), where the view
    // was still on the house; a view a hand has taken elsewhere is left where it is.
    if plan && !walk {
        let centre = match snap.extent {
            Some((lo, hi, _)) => Some(model::to_view(doc.origin, [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, 0.0])),
            // A job with a scan or a sheet under it and nothing built yet: what the view framed.
            None => Some(orbit.fit_centre),
        };
        if let Some(centre) = centre {
            let near = (orbit.target.x - centre.x).abs() + (orbit.target.z - centre.z).abs() < orbit.home.1 * 0.5;
            // On a small window the house is fitted to the room the panels leave the plan, both ways (contract 498S, point 1).
            let fit = near.then(|| scene::small_fit(doc, snap, orbit.pose(), true)).flatten();
            if let Some(fit) = fit {
                orbit.set_plan(orbit.pose(), fit);
            } else if near {
                scene::plan_back_off(doc, orbit, snap);
                let off = scene::free_offset(doc, orbit.k, true);
                let at = scene::shift_pose(nav::Pose { target: Vec3::new(centre.x, orbit.target.y, centre.z), yaw: 0.0, pitch: nav::STRAIGHT_DOWN, distance: orbit.distance }, off, orbit.view_h, true);
                let moved = at.target - orbit.target;
                orbit.plan_delta += moved;
                orbit.target = at.target;
            }
        }
    }
    // A drawing under the plan lies over the floor on plan and under it in 3D.
    doc.redraw();
}

/// What the window says on going to the plan or back to 3D (VISUAL.md A9). Where the
/// plan put one level on show by itself, it says which and how to see the others.
pub fn view_said(doc: &Doc, snap: &Snapshot, plan: bool, key: bool) -> String {
    let level = doc.plan_level.as_ref().filter(|_| plan).and_then(|l| snap.storeys.iter().find(|s| s.path == *l));
    match (plan, level) {
        (true, Some(level)) => format!("On plan: {}, north is up. A plan is of one level: Page Up and Page Down go to the others, and All levels shows the roof from above.{}", panels::pretty(&level.name), if key { " T again for 3D." } else { "" }),
        (true, None) => format!("On plan: north is up.{}", if key { " T again for 3D." } else { "" }),
        (false, _) => format!("In 3D.{}", if key { " T for the plan." } else { "" }),
    }
}

/// The selected plane's roof and the edge of the footprint it rises from.
fn selected_edge(doc: &mut Doc) -> Result<(String, usize), String> {
    let sel = doc.selected.clone().ok_or("no roof plane is selected. Click one, or press Shift and Tab.")?;
    let e = doc.job.find(&sel).ok_or("the selection is no longer in the job")?;
    let kind = doc.job.kind(&sel);
    if !kind.is_some_and(|k| k.is_area() || k.is_run()) {
        return Err(format!("{sel} is a {}; pitch and eave are changed on a roof plane", kind.map(|k| theme::kind_name(k).to_lowercase()).unwrap_or_default()));
    }
    let solved = doc.job.world.get::<Solved>(e).ok_or_else(|| format!("{sel} was drawn by its own outline, not worked out from a roof's footprint: its pitch and its eave are not changed in this window yet"))?;
    let edge = solved.edge.ok_or_else(|| format!("{sel} is a line; select the plane whose pitch or eave is to change"))?;
    Ok((solved.from.clone(), edge))
}

fn change(doc: &mut Doc, what: &str, change: impl FnOnce(&mut Doc, &str, usize) -> Result<solve::Change, String>) {
    // What is priced before the change, so that what a plane takes with it when it
    // goes can be said to the cent (J23-3).
    let priced_before = buildos_world::view::estimate(&mut doc.job);
    // What everything is called before the change: what goes with it is said by its
    // name ("plane 2", "hip 1-2"), not by the name it was kept under (J24A-16: the
    // message read "gone: plane-0028, hip-0037").
    let called: std::collections::HashMap<String, String> = {
        let mut q = doc.job.world.query::<&buildos_world::Node>();
        q.iter(&doc.job.world).map(|n| (n.path.clone(), if n.name.is_empty() { n.path.clone() } else { n.name.clone() })).collect()
    };
    let name = |path: &String| called.get(path).cloned().unwrap_or_else(|| path.clone());
    // And how sure the roof's own values were: a change made here is Assumed, and one
    // that takes the place of a measurement has to say so (J24A-15: Steeper replaced a
    // pitch measured on site and the window said only "Pitch changed").
    let sure_before = selected_edge(doc).ok().and_then(|(roof_path, edge)| {
        let e = doc.job.find(&roof_path)?;
        let f = doc.job.world.get::<Footprint>(e)?;
        Some((f.edges.get(edge.wrapping_sub(1)).cloned(), f.points.status, f.points.source.clone()))
    });
    let result = selected_edge(doc).and_then(|(roof_path, edge)| {
        let c = change(doc, &roof_path, edge)?;
        solve::edit(&mut doc.job, &roof_path, c).map(|report| (roof_path, edge, report))
    });
    match result {
        Ok((roof_path, edge, report)) => {
            // The plane on that edge keeps its path through a solve; if the edge is now a
            // gable its plane is gone and so is the selection.
            if doc.selected.as_ref().is_some_and(|s| doc.job.find(s).is_none()) {
                doc.selected = None;
            }
            let lost: Vec<String> = report.removed.iter().filter(|r| r.1).map(|r| name(&r.0)).collect();
            let mut more = if report.removed.is_empty() { String::new() } else { format!("; gone: {}", report.removed.iter().map(|r| name(&r.0)).collect::<Vec<_>>().join(", ")) };
            // A measurement this change took the place of.
            let mut unmeasured = false;
            if let (Some((edge_was, points_was, points_from)), Some(f)) = (sure_before, doc.job.find(&roof_path).and_then(|e| doc.job.world.get::<Footprint>(e)).cloned()) {
                let rise_said = |v: &Val<Rise>| match v.value {
                    Some(Rise::Pitch(p)) => buildos_world::view::pitch_said(p),
                    Some(Rise::Gable) => "a gable".to_string(),
                    None => "not known".to_string(),
                };
                if let (Some(was), Some(is)) = (edge_was, f.edges.get(edge.wrapping_sub(1))) {
                    if was.status == Status::Known && is.status != Status::Known {
                        more.push_str(&format!("\nEdge {edge} was {}, Known ({}). It is now {}, Assumed: what was measured is no longer what is drawn. Measure it again, or undo.", rise_said(&was), was.source, rise_said(is)));
                        unmeasured = true;
                    }
                }
                if points_was == Status::Known && f.points.status != Status::Known {
                    more.push_str(&format!("\nThe roof's footprint was Known ({points_from}). With an edge moved here it is Assumed: what was measured is no longer what is drawn. Measure it again, or undo."));
                    unmeasured = true;
                }
            }
            if !lost.is_empty() {
                more.push_str(&format!("\nLost with them: the assembly or line items on {}", lost.join(", ")));
            }
            // What it did to what is priced on the roof, in the command line's words (call 480 point 4): the lines or the
            // allowance that went with a plane, by its name; the job cost before and after, since the planes that stay change
            // size and take nearly all of it back, or since Steeper moved it with nothing gone (J25A-13); and a new plane that
            // nothing is priced on.
            let went = buildos_world::view::went_with_said(&priced_before, &mut doc.job).is_some();
            for said in buildos_world::view::roof_changed_said(&priced_before, &report.added, &mut doc.job) {
                more.push_str(&format!("\n{}", theme::capital(&said)));
            }
            for moved in &report.renumbered {
                more.push_str(&format!("\n{moved}"));
            }
            // The roof under the pointer has moved; what the pointer read is no longer so.
            doc.pointer = None;
            doc.hover = None;
            doc.edit(what);
            let tone = if lost.is_empty() && !went && report.renumbered.is_empty() && !unmeasured { Tone::Done } else { Tone::Warned };
            // "9 lines" called a roof's eaves and hips what the estimate calls a cost line
            // (J22A-16, call 91).
            doc.say(tone, format!("{what} on edge {edge} of {roof_path}. The roof is now {}; its eaves, hips, valleys and ridges follow{more}", buildos_world::view::so_many(report.planes, "plane")));
        }
        Err(why) => tools::cant(doc, "change the roof", why),
    }
    doc.redraw();
}

/// A window on its way shut: it goes the frame after it is marked, as the engine's own
/// closing does.
#[derive(Component)]
struct Shutting;

/// A window asked to close. The two windows are one program and one job: closing
/// either closes both. With work not saved, the asking is answered with a warning and
/// both stay; asked again with nothing changed since, they close. A warning is for the
/// work as it stood: an edit made after it is warned of afresh. (Found beside J19-46:
/// closing with work not saved lost it without a word. R21-1: one warning then served
/// for everything done after it, and "close again to leave" closed one window, left
/// the other, and the estimate could not be opened again.)
fn closing(mut commands: Commands, mut asked: MessageReader<bevy::window::WindowCloseRequested>, shutting: Query<Entity, With<Shutting>>, windows: Query<Entity, With<Window>>, mut doc: ResMut<Doc>, mut warned: Local<Option<u64>>) {
    for window in &shutting {
        commands.entity(window).despawn();
    }
    if !doc.edited {
        *warned = None;
    }
    if asked.read().count() == 0 {
        return;
    }
    if doc.edited && *warned != Some(doc.draw.edits) {
        *warned = Some(doc.draw.edits);
        doc.say(Tone::Ask, format!("Not closed: the job has changes that are not saved. Save ({}), or close again to leave without saving them.", screen::command_key('s')));
        doc.touch();
    } else {
        // A clean close leaves no recovery copy; a close with work not saved leaves the job's latest, whole.
        if !screen::old_ways() && doc.recovered.is_none() {
            if doc.edited {
                let _ = screen::write_copy(&mut *doc);
            } else {
                screen::remove_recovery(&doc.path);
            }
        }
        for window in &windows {
            commands.entity(window).try_insert(Shutting);
        }
    }
}

/// Save the job to its file.
fn save(doc: &mut Doc) {
    // Work found beside the job is taken or left first: a save over it would lose it without a word (call 222, point 6).
    if doc.recovered.is_some() {
        doc.say(Tone::Ask, "Not saved: there is recovered work beside this job. Recover or Discard it first.");
        doc.touch();
        return;
    }
    match std::fs::write(&doc.path, file::save(&mut doc.job)) {
        Ok(()) => {
            doc.edited = false;
            // Saved: what was kept in case the program stopped is no longer needed.
            screen::remove_recovery(&doc.path);
            // By its name: where it lies on the computer is not a builder's word (J19-47).
            // "Saved." and no more: the file's own name is not a builder's word and the
            // job's name is at the top of the window (VISUAL.md A8; J22A-1).
            doc.say(Tone::Done, "Saved.");
        }
        Err(e) => tools::cant(doc, "save", format!("{}: {e}", doc.path.display())),
    }
    doc.touch();
}

fn current_pitch(doc: &mut Doc, roof_path: &str, edge: usize) -> Result<f64, String> {
    let e = doc.job.find(roof_path).ok_or("the roof is gone")?;
    match doc.job.world.get::<Footprint>(e).and_then(|f| f.edges.get(edge.wrapping_sub(1))).and_then(|v| v.value) {
        Some(Rise::Pitch(p)) => Ok(p),
        Some(Rise::Gable) => Err("that edge is a gable".into()),
        None => Err("that edge has no pitch".into()),
    }
}

fn pitch_val(p: f64) -> Val<Rise> {
    Val { value: Some(Rise::Pitch(p)), unit: units::PITCH.into(), status: Status::Assumed, source: SOURCE.into() }
}

/// What is known of the keys coming in fast, as a laser in keyboard mode sends a reading:
/// a whole run of characters in less time than a hand types two.
#[derive(Default)]
struct Burst {
    /// When a character key last came in, in seconds.
    last: f64,
    /// Characters are coming in as a burst until then.
    until: f64,
    /// A character key that came in alone and has not acted yet: it waits to see
    /// whether it is the first of a burst.
    waiting: Vec<(KeyCode, f64)>,
    /// An entry has just been ended by the key a laser sends; what comes straight
    /// after it is a second reading.
    after_entry: bool,
    /// The burst going on has been said to be unused.
    said: bool,
    /// The line as it stood when boxes typed before a run were last answered (call 305).
    boxes_said: String,
    /// More keys came after the key that ended an entry, in the same frame: a second
    /// reading, not used, and not yet said.
    trailing: bool,
    /// A tool's own sizes were being typed until then (and for a moment after): quick
    /// typing there is a hand and not a laser, and nothing is said of a reading (call 169).
    sizes_until: f64,
}

/// Two character keys closer together than this are a burst, not a hand: seconds.
const BURST_GAP: f64 = 0.12;
/// A burst is over this long after its last character: seconds.
const BURST_TAIL: f64 = 0.35;

/// What is said when cabinet boxes are typed before the run has a wall to start on (call 197, point 11; call 305).
const BOXES_NO_RUN: &str = "No run is started yet, so the boxes typed were not set. Click the wall's face where the run starts, on the room's side, then type the boxes, like B18 SB36 B24.";

/// A key struck with the Cabinets tool in hand and no run started is a box being typed (B18, SB36, W3030) when it is a
/// letter, a number or the space between two boxes: at a hand's pace as in a burst, it is never a key of the window
/// (call 305: B opened an allowance on the wall that was selected, and the box's number went into it).
fn box_before_a_run(tool: Option<tools::Tool>, field_open: bool, key: &Key) -> bool {
    tool == Some(tools::Tool::Cabinets)
        && !field_open
        && match key {
            Key::Space => true,
            Key::Character(c) => !c.is_empty() && c.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == ' '),
            _ => false,
        }
}

#[allow(clippy::too_many_arguments)]
fn keys(mut seen_alone: Local<Option<String>>, mut under_ground: Local<f32>, mut commands: Commands, mut doc: ResMut<Doc>, mut orbit: ResMut<Orbit>, snap: Res<Snapshot>, mut typed: MessageReader<KeyboardInput>, mut struck: MessageReader<KeyboardInput>, time: Res<Time<Real>>, mut burst: Local<Burst>, keys: Res<ButtonInput<KeyCode>>, primary: Query<Entity, With<PrimaryWindow>>, sheet: Query<Entity, With<sheet::SheetWindow>>) {
    // A level put on show alone is looked down into: in 3D the view tilts to where
    // its rooms can be seen over its walls, and eases there like every other move.
    // (It took a level picked and then an arrow key, which nothing on screen says.)
    // The ground switched off: the view eases down by a little more than what lies
    // under it is deep, so that the footings come up from behind the tool bar; and
    // back when the ground is switched on again.
    let wanted = if doc.show.ground {
        0.0
    } else {
        let lowest = snap.drawn.iter().filter_map(|p| match &p.shape { buildos_world::building::Shape::Wall { base, .. } => Some(*base as f32), _ => None }).fold(0.0_f32, f32::min);
        -lowest * 1.2
    };
    if (wanted - *under_ground).abs() > 1.0e-3 {
        orbit.target.y -= wanted - *under_ground;
        *under_ground = wanted;
    }
    if doc.show.storey != *seen_alone {
        if doc.show.storey.is_some() && !doc.plan && !doc.walk && orbit.pitch < 0.85 {
            orbit.pitch = 0.85;
        }
        *seen_alone = doc.show.storey.clone();
    }
    let doc = &mut *doc;
    // A picture of each window, numbered, into the folder named by BUILDOS_SHOTS. It
    // works while a value is being typed, so the typing can be shown.
    if keys.just_pressed(KeyCode::F12) {
        let dir = std::env::var("BUILDOS_SHOTS").unwrap_or_else(|_| ".".into());
        doc.shots += 1;
        let n = doc.shots;
        if let Ok(window) = primary.single() {
            commands.spawn(Screenshot::window(window)).observe(save_to_disk(format!("{dir}/{n:02}-model.png")));
        }
        if let Ok(window) = sheet.single() {
            commands.spawn(Screenshot::window(window)).observe(save_to_disk(format!("{dir}/{n:02}-sheet.png")));
        }
    }
    // Every key that came in since the last frame, to tell a hand from a laser: a
    // reading is a run of characters closer together than a hand types them.
    let now = time.elapsed_secs_f64();
    let mut alone: Vec<KeyCode> = Vec::new();
    let mut at_once: Vec<KeyCode> = Vec::new();
    let mut chord: Vec<KeyCode> = Vec::new();
    let ctrl = screen::command_held(&keys);
    // Cabinet boxes typed before a run is started (call 305).
    let mut boxes = false;
    for event in struck.read() {
        if !event.state.is_pressed() {
            continue;
        }
        if ctrl && doc.entry.is_none() {
            chord.push(event.key_code);
        } else if box_before_a_run(doc.draw.tool, doc.entry.is_some(), &event.logical_key) {
            boxes = true;
        } else if matches!(event.logical_key, Key::Character(_) | Key::Space) {
            alone.push(event.key_code);
        } else {
            at_once.push(event.key_code);
        }
    }
    if !alone.is_empty() {
        if alone.len() > 1 || now - burst.last < BURST_GAP || !burst.waiting.is_empty() {
            burst.until = now + BURST_TAIL;
        }
        burst.last = now;
    }
    // Said once for the boxes typed, however many keys they were: again only when something else has been said since, or
    // the card was put away.
    if boxes && (doc.card_away || doc.message != burst.boxes_said) {
        doc.say(Tone::Refused, BOXES_NO_RUN);
        burst.boxes_said = doc.message.clone();
        doc.touch();
    }
    let in_burst = now < burst.until;
    if !in_burst {
        burst.said = false;
        burst.after_entry = false;
    }
    // A change of view a tool or a button asked for.
    if let Some((plan, walk)) = doc.go.take() {
        set_view(doc, &mut orbit, &snap, plan, walk);
    }
    // The bench (call 195): an item put on it, or left for the house, answered here where the camera is held, so
    // that the view flies there and back.
    bench::answer(doc, &mut orbit, &snap);
    // A thing the view is to go to: its level is put on show if another is, and the
    // view is brought round it and closer.
    if let Some(path) = doc.look_at.take() {
        use buildos_world::building::Shape;
        if snap.storeys.iter().any(|s| s.path == path) {
            doc.show.storey = Some(path);
            doc.redraw();
        } else if let Some(placed) = snap.drawn.iter().find(|p| p.path == path) {
            let at = match &placed.shape {
                Shape::Wall { a, b, base, height, .. } => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, base + height / 2.0],
                Shape::Floor { boundary, top, .. } => {
                    let n = boundary.len().max(1) as f64;
                    [boundary.iter().map(|q| q[0]).sum::<f64>() / n, boundary.iter().map(|q| q[1]).sum::<f64>() / n, *top]
                }
                Shape::Run { a, b, .. } => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0],
                Shape::Box { at, size, .. } => [at[0], at[1], at[2] + size[2] / 2.0],
            };
            if doc.show.storey.is_some() && doc.show.storey != placed.storey {
                doc.show.storey = placed.storey.clone();
            }
            if !doc.walk {
                orbit.target = model::to_view(doc.origin, at);
                orbit.distance = orbit.distance.min(orbit.home.1 * 0.55);
            }
            doc.redraw();
        }
    }
    // A value being typed takes the keyboard until Enter or Escape.
    if let Some((field, mut text)) = doc.entry.take() {
        if matches!(field, Entry::Settings(_)) {
            burst.sizes_until = now + 4.0;
        }
        // Saving is never put off by a field that has the keyboard (J19-46: with a
        // size being typed F2 did nothing and said nothing, the program was closed,
        // and three windows were lost). The job is saved as it stands, and the line
        // says the value being typed is not in it yet.
        if at_once.contains(&KeyCode::F2) || doc.pressed.contains(&KeyCode::F2) || (ctrl && alone.contains(&KeyCode::KeyS)) {
            save(doc);
            if doc.tone == Tone::Done {
                doc.message.push_str(" What is being typed is not in it yet: Enter sets it.");
            }
        }
        doc.pressed.clear();
        burst.waiting.clear();
        let before = (text.clone(), doc.form_at);
        let mut done = None;
        // Fields that go together: Tab or a comma goes on to the next; Enter goes to
        // the first still empty, and with none empty it is done.
        let together = !doc.form.is_empty();
        // Ctrl as the keys themselves tell it, in the order they came: on a slow frame
        // Ctrl, a letter and both let go arrive together, and by the frame's end Ctrl
        // is up (Ctrl+A typed an "a" into a thickness: J24A-1).
        let either = [KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::SuperLeft, KeyCode::SuperRight];
        let mut ctrl = either.iter().any(|k| (keys.pressed(*k) && !keys.just_pressed(*k)) || (keys.just_released(*k) && !keys.just_pressed(*k)));
        let was_fresh = doc.fresh;
        for event in typed.read() {
            if matches!(event.logical_key, Key::Control | Key::Super) {
                ctrl = event.state.is_pressed();
                continue;
            }
            if !event.state.is_pressed() {
                continue;
            }
            // The key that ends an entry ends it: what a laser sends after it, in the
            // same breath, is a second reading and no part of this one.
            if done.is_some() {
                burst.until = now + BURST_TAIL;
                burst.trailing = true;
                continue;
            }
            // Ctrl with a letter is a command (Ctrl+S saves), never a letter of the value.
            // Ctrl+A is the one a field answers: all of it is taken, to be typed over.
            if ctrl && matches!(event.logical_key, Key::Character(_)) {
                if matches!(&event.logical_key, Key::Character(c) if c.eq_ignore_ascii_case("a")) {
                    doc.fresh = !text.is_empty();
                }
                continue;
            }
            let comma = matches!(&event.logical_key, Key::Character(c) if c.as_str() == ",");
            match &event.logical_key {
                Key::Enter | Key::Tab if together => {
                    let at = doc.form_at;
                    doc.form[at] = text.trim().to_string();
                    let empty = doc.form.iter().position(String::is_empty);
                    let next = if event.logical_key == Key::Tab && at + 1 < doc.form.len() { Some(at + 1) } else { empty };
                    match next {
                        Some(i) => {
                            doc.form_at = i;
                            text = doc.form[i].clone();
                            doc.fresh = !text.is_empty();
                            // Enter that cannot finish says why (J18-2).
                            if event.logical_key == Key::Enter && text.is_empty() {
                                if let Entry::Settings(tool) = field {
                                    doc.say(Tone::Ask, format!("{}: {} is still to be typed. Then Enter, and click on the plan.", tool.name(), tool.fields()[i].0));
                                }
                                if field == Entry::Line {
                                    let name = ["What it is", "What it is priced by", "Its cost type"].get(i).copied().unwrap_or("A field");
                                    doc.say(Tone::Ask, format!("Line item: {name} is still to be typed. Enter adds the line once all three are in."));
                                }
                                if field == Entry::NewItem {
                                    let name = ["Its name", "Its kind", "Its width", "Its depth", "Its height"].get(i).copied().unwrap_or("A field");
                                    doc.say(Tone::Ask, format!("New item: {name} is still to be typed. Enter adds the item once all five are in."));
                                }
                                if field == Entry::Cabinets {
                                    let name = ["Where the run starts along the wall", "The boxes' codes, like B18 SB36 B24"].get(i).copied().unwrap_or("A field");
                                    doc.say(Tone::Ask, format!("Cabinets: {name} is still to be typed. Enter sets the run once both are in."));
                                }
                                // A level's form said nothing (J22B-34).
                                if field == Entry::Storey {
                                    let name = ["Its name", "The elevation of its floor", "Floor-to-floor"].get(i).copied().unwrap_or("A field");
                                    doc.say(Tone::Ask, format!("Add level: {name} is still to be typed. Enter adds the level once all three are in."));
                                }
                            }
                        }
                        None => done = Some(true),
                    }
                }
                // What a cost line is called is written with commas ("Exterior door,
                // prehung", as the program's own lines are): in that field a comma is a
                // comma. It jumped to the next field and the line was refused with its
                // name cut in two (J26A-5).
                _ if together && comma && !(matches!(field, Entry::Line | Entry::NewItem) && doc.form_at == 0) => {
                    let at = doc.form_at;
                    if at + 1 < doc.form.len() {
                        doc.form[at] = text.trim().to_string();
                        doc.form_at = at + 1;
                        text = doc.form[at + 1].clone();
                        doc.fresh = !text.is_empty();
                    } else {
                        // In the last field there is no next: a comma is a comma (it
                        // was dropped: R21-9).
                        text.push(',');
                    }
                }
                // A laser set to send Tab after its reading: Tab ends an entry as Enter does.
                Key::Enter | Key::Tab => done = Some(true),
                Key::Escape => done = Some(false),
                // A filled field typed over: the first key replaces what was there.
                Key::Backspace if doc.fresh => {
                    text.clear();
                    doc.fresh = false;
                }
                // In an empty field it does nothing. (It went back into the field
                // before and began rubbing that out, while the empty one was still
                // drawn as it had been: four of them, to clear a field, put the next
                // typing in a level's name: J24B-46.)
                Key::Backspace => {
                    text.pop();
                }
                // The space after a comma is not the start of the next field.
                Key::Space if together && (text.is_empty() || doc.fresh) => {}
                Key::Space => text.push(' '),
                Key::Character(c) => {
                    if doc.fresh {
                        text.clear();
                        doc.fresh = false;
                    }
                    text.push_str(c)
                }
                _ => {}
            }
        }
        if done.is_some() {
            burst.after_entry = true;
        }
        let values = if done.is_some() { std::mem::take(&mut doc.form) } else { Vec::new() };
        match done {
            None => {
                if (text.as_str(), doc.form_at) != (before.0.as_str(), before.1) || doc.fresh != was_fresh {
                    doc.touch();
                }
                doc.entry = Some((field, text));
            }
            Some(false) => {
                if field == Entry::Distance || field == Entry::Room {
                    // The points picked for a scale, or for a room, go with what was not typed.
                    doc.draw.picked.clear();
                }
                if field == Entry::Cabinets {
                    doc.draw.cabinets = None;
                }
                doc.measuring = None;
                doc.shaping = None;
                // A length let go leaves the line's start where it was: said, so that
                // "Cancelled" is not read as the wall cancelled (call 86).
                if field == Entry::Length && !doc.draw.picked.is_empty() {
                    doc.say(Tone::Done, "Length cancelled; start kept. Click the next corner, or Esc again.");
                } else {
                    doc.say(Tone::Done, "Cancelled.");
                }
                doc.redraw();
            }
            Some(true) => match field {
                // A price typed here is entered as Assumed, like everything set in this
                // window: there is nowhere in it yet to say where a figure came from.
                Entry::Allowance | Entry::UnitCost | Entry::Quantity | Entry::StretchOut | Entry::Rate => {
                    let what = match field {
                        Entry::Allowance => "allowance",
                        Entry::UnitCost => "unit_cost",
                        Entry::Quantity => "quantity",
                        Entry::Rate => "order",
                        _ => "stretch_out",
                    };
                    let line = if field != Entry::Allowance { doc.entry_line.take() } else { None };
                    // A unit cost far from the one it replaces is held and asked once; the same entered again is taken (call 571).
                    let asked = doc.selected.clone().filter(|_| field == Entry::UnitCost).map(|sel| (sel, line.clone(), text.trim().to_string()));
                    let mut held = match asked {
                        Some(asked) if doc.held_far.as_ref() != Some(&asked) => tools::far_typed(&mut doc.job, &asked.0, asked.1.as_deref(), &asked.2).map(|why| (asked, why)),
                        _ => None,
                    };
                    doc.held_far = None;
                    match doc.selected.clone() {
                        None => tools::cant(doc, "set a price", "nothing is selected"),
                        Some(_) if held.is_some() => {
                            if let Some((asked, why)) = held.take() {
                                doc.say(Tone::Ask, format!("Held: {why}. Enter again to take it."));
                                doc.open(field, text.trim());
                                doc.entry_line = asked.1.clone();
                                doc.fresh = true;
                                doc.held_far = Some(asked);
                            }
                        }
                        Some(sel) => {
                            // A line made of a material, priced here, becomes the line's own (call 385), and it is said.
                            let followed = if matches!(field, Entry::UnitCost | Entry::Rate) { doc.job.line_made_of(&sel, line.as_deref()) } else { None };
                            // What this line's rate was before the typing: a sister plane whose line still has that very one takes
                            // the new one with it (call 489).
                            let rate_was = match (field, line.as_deref()) {
                                (Entry::Rate, Some(l)) => buildos_world::view::estimate(&mut doc.job).lines.iter().find(|x| x.path == sel && x.description == l).and_then(|x| x.rate.clone()),
                                _ => None,
                            };
                            match doc.job.set_on_line_priced(&sel, what, line.as_deref(), Some(text.trim()), Status::Assumed, PRICED) {
                            // A unit cost typed on a line whose material has no price priced the material (call 392): said as the
                            // price list's road says it, as the command line does. Every line made of it follows, on the roof's other
                            // planes too.
                            Ok(Some(done)) => {
                                // The material's own figure typed again changes nothing, and is no step (call 393, T8).
                                if done.changed {
                                    doc.job.derive();
                                    doc.edit("Unit cost");
                                }
                                let said: Vec<String> = done.said.iter().map(|s| format!("{}.", crate::theme::capital(s))).collect();
                                doc.say(Tone::Done, said.join(" "));
                            }
                            Ok(None) => {
                                doc.job.derive();
                                let carried = line.clone();
                                let of = line.map(|l| format!(" of {l:?}")).unwrap_or_default();
                                // A price typed as a bare figure is said back as money: "24"
                                // is answered "$24.00", as the line then shows it.
                                let typed = text.trim();
                                let said = match typed.parse::<f64>() {
                                    Ok(x) if !matches!(field, Entry::StretchOut | Entry::Rate | Entry::Quantity) => buildos_world::view::money(x),
                                    _ => typed.to_string(),
                                };
                                // An allowance on a thing set down is for each of it (call 480 point 10).
                                let each = field == Entry::Allowance && doc.job.kind(&sel).and_then(|k| k.allowance_by()).is_some_and(|by| by.0.is_none());
                                let said = if each { format!("{said} each") } else { said };
                                // An allowance is said as it is kept: its rate with its unit, and what it comes to (call 574).
                                let said = if field == Entry::Allowance { tools::allowance_said(&mut doc.job, &sel).unwrap_or(said) } else { said };
                                // A roof is priced once: the same line on the roof's other
                                // planes, where it has no price (or no rate) yet, takes what
                                // was typed here, and it is said. One that has its own is
                                // left as it is. (Four planes alike took twenty entries:
                                // J24A-8.)
                                let mut also: Vec<String> = Vec::new();
                                let mut all_had_none = true;
                                if let (Some(l), true) = (carried.as_deref(), matches!(field, Entry::UnitCost | Entry::Rate)) {
                                    let est = buildos_world::view::estimate(&mut doc.job);
                                    for sister in doc.job.sister_planes(&sel) {
                                        // Some(true): it had none. Some(false): it had the very rate this line had (call 489).
                                        let open = est.lines.iter().find(|x| x.path == sister && x.description == l).and_then(|x| match field {
                                            // A line made of a material is not carried to: it follows its material's price (call 392 point 5,
                                            // in place of call 387 N5).
                                            Entry::UnitCost => (x.material.is_none() && x.unit_cost.as_ref().is_none_or(|v| v.value.is_none())).then_some(true),
                                            _ => x.rate.as_ref().and_then(|r| sister_takes_rate(r, rate_was.as_ref())),
                                        });
                                        if let Some(had_none) = open.filter(|_| doc.job.set_on_line(&sister, what, Some(l), Some(text.trim()), Status::Assumed, PRICED).is_ok()) {
                                            all_had_none &= had_none;
                                            also.push(doc.job.find(&sister).and_then(|e| doc.job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or(sister));
                                        }
                                    }
                                    if !also.is_empty() {
                                        doc.job.derive();
                                    }
                                }
                                // Told once the roof's other planes have it too: what it puts in the price twice is of them all.
                                doc.edit(match field {
                                    Entry::Allowance => "Allowance",
                                    Entry::UnitCost => "Unit cost",
                                    Entry::Quantity => "Quantity",
                                    Entry::Rate => "Production rate",
                                    _ => "Stretch-out",
                                });
                                let also = match (also.len(), all_had_none) {
                                    (0, _) => String::new(),
                                    (1, true) => format!(" The same line on {} had none and takes it too.", buildos_world::view::listed(&also)),
                                    (_, true) => format!(" The same line on {} had none: they take it too.", buildos_world::view::listed(&also)),
                                    (1, false) => format!(" The same line on {} had the same rate and takes it too.", buildos_world::view::listed(&also)),
                                    (_, false) => format!(" The same line on {} had the same rate: they take it too.", buildos_world::view::listed(&also)),
                                };
                                // An allowance on a thing with no cost line is in the budget and
                                // in no line of the price: said the moment it is typed, with
                                // what to do, and not only as a figure on the top bar (J24A-9;
                                // whether it belongs in the price is QUESTIONS.md Q26).
                                // Over lines, what carries it and the difference (call 462 points 1 and 4).
                                let bare = field == Entry::Allowance && doc.job.find(&sel).is_some_and(|e| doc.job.world.get::<buildos_world::Cost>(e).is_none_or(|c| c.lines.is_empty()));
                                let also = match field {
                                    Entry::Allowance if bare => format!("{also} It is carried in the price as an allowance until its lines carry it."),
                                    Entry::Allowance => {
                                        let its = buildos_world::view::pricing(&mut doc.job).elements.into_iter().find(|e| e.path == sel).and_then(|e| e.carry_said());
                                        format!("{also}{}", its.map(|s| format!("\n{}.", theme::capital(&s))).unwrap_or_default())
                                    }
                                    _ => also,
                                };
                                let left = followed.map(|m| format!(" {}.", crate::theme::capital(&buildos_world::view::left_material_said(&m)))).unwrap_or_default();
                                doc.say(Tone::Done, format!("{sel}: {}{of} set to {said}.{also}{left}", if field == Entry::Rate { "production rate".to_string() } else { what.replace('_', " ") }));
                            }
                            Err(why) => {
                                tools::cant(doc, match field { Entry::StretchOut => "set that stretch-out", Entry::Rate => "set that production rate", Entry::Quantity => "price it by that", _ => "set that price" }, why);
                                // The field stays open on the same line with what was
                                // typed, to be put right: typing replaces it. (It
                                // closed, and the "0" typed next to correct "-12" took
                                // the Cable tool in hand: J25A-16.)
                                doc.open(field, text.trim());
                                doc.entry_line = line;
                                doc.fresh = true;
                            }
                            }
                        }
                    }
                    doc.redraw();
                }
                Entry::ItemCost => sheet::item_cost_entered(doc, &text),
                Entry::Settings(tool) => tools::settings_entered(doc, tool, &values),
                Entry::Length => tools::typed_length(doc, &text),
                Entry::Storey => tools::new_storey(doc, &values),
                Entry::Line => tools::new_line(doc, &values),
                Entry::NewItem => tools::new_item(doc, &values),
                Entry::RenameItem => tools::rename_item(doc, &text),
                Entry::Builder => tools::builder_named(doc, &text),
                Entry::ShapeBlock => tools::shape_typed(doc, &text),
                Entry::KeepShape => tools::keep_shape(doc, &text),
                Entry::Drawing => plans::add(doc, &text),
                Entry::Distance => tools::scale_entered(doc, &text),
                Entry::Measure => tools::measured(doc, &text),
                Entry::Room => tools::room_named(doc, &text),
                Entry::Cabinets => tools::cabinets_entered(doc, &values),
                Entry::LayoutName => tools::keep_layout(doc, &text),
                Entry::InTheWall => tools::said_of_wall(doc, "in_the_wall", text.trim()),
                Entry::Division => {
                    let line = doc.entry_line.take();
                    match (doc.selected.clone(), buildos_world::Division::parse(&text)) {
                        (None, _) => tools::cant(doc, "set the division", "nothing is selected"),
                        (_, Err(why)) => tools::cant(doc, "set the division", why),
                        (Some(sel), Ok(division)) => match doc.job.set_division(&sel, line.as_deref(), division) {
                            Ok(()) => {
                                doc.job.derive();
                                doc.edit("changed its division");
                                doc.say(Tone::Done, format!("{sel}: {} is in {}.", line.map(|l| format!("{l:?}")).unwrap_or_else(|| "its line".to_string()), division.said()));
                            }
                            Err(why) => tools::cant(doc, "set the division", why),
                        },
                    }
                    doc.redraw();
                }
                Entry::BringIn(what) => bring::bring(doc, what, &text),
                // What it is made of, and the job's overhead and profit: Assumed, like the rest.
                Entry::Material | Entry::Overhead | Entry::Profit => {
                    let root = doc.job.world.get::<buildos_world::Node>(doc.job.root()).map(|n| n.path.clone()).unwrap_or_default();
                    let (target, what) = match field {
                        Entry::Material => (doc.selected.clone(), "material"),
                        Entry::Overhead => (Some(root), "overhead"),
                        _ => (Some(root), "profit"),
                    };
                    match target {
                        None => tools::cant(doc, "set the material", "nothing is selected"),
                        Some(path) => match doc.job.set(&path, what, Some(text.trim()), Status::Assumed, if what == "material" { SOURCE } else { PRICED }) {
                            Ok(()) => {
                                doc.job.derive();
                                doc.edit(what);
                                // A material the job does not have is said at once: the
                                // lines made of it now have no figure.
                                let known = field != Entry::Material || {
                                    let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Kind)>();
                                    q.iter(&doc.job.world).any(|(n, k)| *k == buildos_world::Kind::Material && (n.name == text.trim() || n.path == text.trim()))
                                };
                                if known {
                                    // Overhead and profit are said back as the recap
                                    // shows them: "8" is answered "8.00 %".
                                    let typed = text.trim();
                                    let said = match typed.parse::<f64>() {
                                        Ok(x) if matches!(what, "overhead" | "profit") => format!("{} %", buildos_world::view::figure(x, 2)),
                                        _ => typed.to_string(),
                                    };
                                    // More than the job costs again is taken, and said
                                    // as what it is: 250 typed for 25 tripled a price
                                    // without a word (J22A-19).
                                    match buildos_world::view::markup_large_said(typed).filter(|_| matches!(what, "overhead" | "profit")) {
                                        Some(large) => doc.say(Tone::Warned, format!("{path}: {what} set to {said}. {large}")),
                                        None => doc.say(Tone::Done, format!("{path}: {what} set to {said}.")),
                                    }
                                } else {
                                    doc.say(Tone::Warned, format!("{path}: material set to {:?}, which is not a material of this job. The line items made of it are Unknown.", text.trim()));
                                }
                            }
                            Err(why) => tools::cant(doc, &format!("set the {what}"), why),
                        },
                    }
                    doc.redraw();
                }
                Entry::Pitch => change(doc, &format!("pitch {text}"), |_, _, edge| Ok(solve::Change::Rise { edge, rise: pitch_val(units::parse_pitch(&text)?) })),
                Entry::Move => change(doc, &format!("eave moved {text}"), |_, _, edge| {
                    let (len, unit) = units::parse_length(&text)?;
                    Ok(solve::Change::MoveEdge { edge, by_ft: len.feet(unit)?, status: Status::Assumed, source: SOURCE.into() })
                }),
            },
        }
        return;
    }
    // With a tool in hand: Esc lets go of what is being drawn, then of the tool; a digit
    // typed while a wall or a run has its start is the beginning of a length.
    if doc.draw.tool.is_some() {
        if keys.just_pressed(KeyCode::Escape) {
            if doc.draw.picked.is_empty() {
                doc.draw.tool = None;
                doc.say(Tone::Done, "Cancelled.");
            } else {
                doc.draw.picked.clear();
                doc.say(Tone::Done, "Click the next start. Esc ends.");
            }
            doc.redraw();
            return;
        }
        // (A move is a line too: from the point picked, so far toward the pointer.)
        let drawing_a_line = matches!(doc.draw.tool, Some(tools::Tool::Wall | tools::Tool::Run(_) | tools::Tool::Move)) && doc.draw.picked.len() == 1;
        for event in typed.read() {
            if let (true, true, Key::Character(c)) = (drawing_a_line, event.state.is_pressed(), &event.logical_key) {
                if c.chars().all(|ch| ch.is_ascii_digit() || ch == '.') {
                    doc.open(Entry::Length, c.to_string());
                    return;
                }
            }
        }
    }
    typed.clear();

    // A reading typed with nothing picked to take it does nothing to the job: its
    // characters are not keys, and the Tab or Enter after it is not either. It is said
    // once. (Escape, and the keys that save, still act.)
    // A second reading that came in the very frame the first ended: said now, however
    // long that frame took.
    if burst.trailing && now < burst.sizes_until {
        burst.trailing = false;
        burst.said = true;
    }
    if burst.trailing {
        burst.trailing = false;
        burst.said = true;
        let first = doc.message.clone();
        doc.say(Tone::Warned, format!("{first}\nA second reading came straight after that one and was not used. One reading to a value: click the next value, then shoot."));
        doc.touch();
    }
    if in_burst {
        burst.waiting.clear();
        if !burst.said && now < burst.sizes_until {
            burst.said = true;
        }
        if !burst.said {
            burst.said = true;
            if burst.after_entry {
                let first = doc.message.clone();
                doc.say(Tone::Warned, format!("{first}\nA second reading came straight after that one and was not used. One reading to a value: click the next value, then shoot."));
            } else if doc.draw.tool == Some(tools::Tool::Cabinets) {
                // Boxes typed before the run has a wall to start on (call 197, point 11): said in the cabinetmaker's words.
                doc.say(Tone::Refused, BOXES_NO_RUN);
            } else {
                doc.say(Tone::Refused, "A reading came in with no value picked, and was not used. Click a value, then shoot or type.");
            }
            doc.touch();
        }
        at_once.retain(|k| matches!(k, KeyCode::Escape | KeyCode::F2));
    }
    // A character key that came in alone acts once it is plain that nothing follows it.
    burst.waiting.extend(alone.iter().filter(|_| !in_burst).map(|k| (*k, now)));
    let mut acting = ButtonInput::<KeyCode>::default();
    // On the bench (call 195) no tool is started from the keyboard and nothing is drawn: only Esc, saving, framing
    // and taking a step back or forward act. (The keys the number row, the letters of the tools and Delete stand for
    // are not offered there.)
    let on_the_bench = doc.bench.is_some();
    let at_once: Vec<KeyCode> = at_once.into_iter().filter(|k| !on_the_bench || matches!(k, KeyCode::Escape | KeyCode::F2)).collect();
    for key in at_once {
        acting.press(key);
    }
    // A button on screen is the key it stands for.
    for key in doc.pressed.drain(..) {
        if !on_the_bench || matches!(key, KeyCode::Escape | KeyCode::F2 | KeyCode::KeyZ | KeyCode::KeyY | KeyCode::KeyF) {
            acting.press(key);
        }
    }
    // With Ctrl held: save, undo, redo, as in any program.
    if chord.contains(&KeyCode::KeyS) {
        save(doc);
    }
    if chord.contains(&KeyCode::KeyZ) {
        tools::step(doc, false);
    }
    if chord.contains(&KeyCode::KeyY) {
        tools::step(doc, true);
    }
    burst.waiting.retain(|(key, since)| {
        if now - since >= BURST_GAP {
            // (A number is let through: it names a tool, and the bench says plainly that none is taken in hand.)
            if !on_the_bench || matches!(key, KeyCode::KeyZ | KeyCode::KeyY | KeyCode::KeyF | KeyCode::Digit0 | KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 | KeyCode::Digit4 | KeyCode::Digit5 | KeyCode::Digit6 | KeyCode::Digit7 | KeyCode::Digit8 | KeyCode::Digit9) {
                acting.press(*key);
            }
            false
        } else {
            true
        }
    });
    let keys = &acting;

    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::Minus) {
        let step = if keys.just_pressed(KeyCode::Equal) { 1.0 } else { -1.0 };
        change(doc, "pitch changed", |doc, roof_path, edge| Ok(solve::Change::Rise { edge, rise: pitch_val(current_pitch(doc, roof_path, edge)? + step) }));
    }
    if keys.just_pressed(KeyCode::BracketRight) || keys.just_pressed(KeyCode::BracketLeft) {
        let by_ft = if keys.just_pressed(KeyCode::BracketRight) { 0.5 } else { -0.5 };
        change(doc, if by_ft > 0.0 { "eave moved out 6 in" } else { "eave moved in 6 in" }, |_, _, edge| Ok(solve::Change::MoveEdge { edge, by_ft, status: Status::Assumed, source: SOURCE.into() }));
    }
    if keys.just_pressed(KeyCode::KeyG) {
        change(doc, "made a gable", |_, _, edge| Ok(solve::Change::Rise { edge, rise: Val { value: Some(Rise::Gable), unit: String::new(), status: Status::Assumed, source: SOURCE.into() } }));
    }
    for (key, field) in [(KeyCode::KeyP, Entry::Pitch), (KeyCode::KeyM, Entry::Move)] {
        if keys.just_pressed(key) {
            // Say why not before a field opens that could only be refused.
            match selected_edge(doc) {
                Ok(_) => doc.open(field, ""),
                Err(why) => tools::cant(doc, if field == Entry::Pitch { "set a pitch" } else { "move an eave" }, why),
            }
            doc.touch();
        }
    }

    // Z takes the last step back and Y does it again; Delete removes what is selected.
    if keys.just_pressed(KeyCode::KeyZ) {
        tools::step(doc, false);
    }
    if keys.just_pressed(KeyCode::KeyY) {
        tools::step(doc, true);
    }
    if keys.just_pressed(KeyCode::Delete) {
        tools::delete(doc);
    }

    // A price on what is selected: B for a budget rate (its allowance), U for the unit
    // cost of its first cost line that has no price yet. Each says why not before a field
    // opens that could only be refused.
    for (key, field) in [(KeyCode::KeyB, Entry::Allowance), (KeyCode::KeyU, Entry::UnitCost)] {
        if keys.just_pressed(key) {
            let ready: Result<Option<String>, String> = match doc.selected.clone() {
                None => Err("nothing is selected".into()),
                Some(sel) => {
                    let kind = doc.job.kind(&sel);
                    let lines: Vec<(String, bool)> = doc.job.find(&sel).and_then(|e| doc.job.world.get::<buildos_world::Cost>(e)).map(|c| c.lines.iter().map(|l| (l.description.clone(), l.unit_cost.value.is_some())).collect()).unwrap_or_default();
                    match (field, kind.and_then(|k| k.allowance_by())) {
                        (Entry::Allowance, None) => Err(format!("a {} has no area or length an allowance could be a rate on", kind.map(|k| theme::kind_name(k).to_lowercase()).unwrap_or_default())),
                        (Entry::Allowance, Some(_)) => Ok(None),
                        _ if lines.is_empty() => Err(format!("{sel} has no line item to price. Give it an assembly first.")),
                        _ => match lines.iter().find(|l| !l.1) {
                            Some((line, _)) => Ok(Some(line.clone())),
                            None => Err(format!("every line item of {sel} has a price already. This prices the next line that has none; a price that is there is changed on the Estimate tab.")),
                        },
                    }
                }
            };
            match ready {
                Ok(line) => {
                    doc.open(field, "");
                    doc.entry_line = line;
                }
                Err(why) => tools::cant(doc, if field == Entry::Allowance { "set an allowance" } else { "set a unit cost" }, why),
            }
            doc.touch();
        }
    }

    // N names what the selected element is made of; O and R type the job's overhead and
    // profit; L switches the selected element's Labor line off or on.
    for (key, field) in [(KeyCode::KeyN, Entry::Material), (KeyCode::KeyO, Entry::Overhead), (KeyCode::KeyR, Entry::Profit)] {
        if keys.just_pressed(key) {
            if field == Entry::Material && doc.selected.is_none() {
                tools::cant(doc, "set a material", "nothing is selected");
            } else {
                doc.open(field, "");
            }
            doc.touch();
        }
    }
    // A quarter turn of a thing set down, counter-clockwise seen from above: Q, or Turn
    // on its panel (J25A-3: a panelboard on a wall that runs north could not face the
    // room). On foot Q is the way down.
    if keys.just_pressed(KeyCode::KeyQ) && !doc.walk {
        match doc.selected.clone() {
            None => tools::cant(doc, "turn it", "nothing is selected"),
            Some(sel) => {
                let name = snap.selected.as_ref().map(|s| s.name.clone()).unwrap_or_else(|| sel.clone());
                match buildos_world::editing::turn(&mut doc.job, &sel, 90.0, buildos_world::editing::Entered { status: Status::Assumed, source: "turned by hand in the model" }) {
                    Ok(now) => {
                        doc.job.derive();
                        doc.edit("turned it a quarter");
                        let faces = match now.rem_euclid(360.0).round() as i32 {
                            0 => "its width runs east and west, as it was placed",
                            90 | 270 => "its width runs north and south",
                            _ => "its width runs east and west, turned about",
                        };
                        match scene::in_what_now(doc, &sel) {
                            Some(what) => doc.say(Tone::Warned, format!("Turned {name} a quarter: {faces}. Clashes with {what}.")),
                            None => doc.say(Tone::Done, format!("Turned {name} a quarter: {faces}. No clash.")),
                        }
                        doc.redraw();
                    }
                    Err(why) => tools::cant(doc, "turn it", why),
                }
            }
        }
        doc.touch();
    }
    if keys.just_pressed(KeyCode::KeyL) {
        match doc.selected.clone() {
            None => tools::cant(doc, "switch labor", "nothing is selected"),
            Some(sel) => {
                let labor: Vec<(String, bool)> = doc.job.find(&sel).and_then(|e| doc.job.world.get::<buildos_world::Cost>(e)).map(|c| c.lines.iter().filter(|l| l.class == Some(buildos_world::Class::Labor)).map(|l| (l.description.clone(), l.off)).collect()).unwrap_or_default();
                match labor.as_slice() {
                    [] => tools::cant(doc, "switch labor", format!("{sel} has no labor line")),
                    [(line, off)] => match doc.job.set_off(&sel, Some(line), !off) {
                        Ok(()) => {
                            doc.job.derive();
                            doc.edit("switched labor");
                            doc.say(Tone::Done, format!("{sel}: {line:?} switched {}.", if *off { "on" } else { "off" }));
                        }
                        Err(why) => tools::cant(doc, "switch labor", why),
                    },
                    many => tools::cant(doc, "switch labor", format!("{sel} has {} labor lines. One of several is switched on the Estimate tab.", many.len())),
                }
            }
        }
        doc.redraw();
    }

    // The number keys take a build tool in hand.
    for (key, tool) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9, KeyCode::Digit0].into_iter().zip(tools::Tool::KEYED) {
        if keys.just_pressed(key) {
            // With a tool in hand a number is never another tool: a length typed with
            // no start clicked took a second tool in hand by its first digit, and the
            // rest of the length went into that tool's sizes (call 86, J21-13).
            match doc.draw.tool {
                Some(held) => {
                    let first = if matches!(held, tools::Tool::Wall | tools::Tool::Run(_) | tools::Tool::Move) { "click where it starts first, then a number is a length" } else { "click where it goes" };
                    doc.say(Tone::Refused, format!("{} is in hand: {first}. A number typed now is not another tool. To change tools, click the tool, or press Esc first.", held.name()));
                    doc.touch();
                }
                None => tools::start(doc, tool),
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyX) {
        doc.show.ghost = !doc.show.ghost;
        doc.redraw();
    }
    if keys.just_pressed(KeyCode::PageUp) || keys.just_pressed(KeyCode::PageDown) {
        // Whole building, then each storey from the bottom up, and round again.
        let mut stops: Vec<Option<String>> = vec![None];
        stops.extend(snap.storeys.iter().map(|s| Some(s.path.clone())));
        let at = stops.iter().position(|s| *s == doc.show.storey).unwrap_or(0);
        let next = if keys.just_pressed(KeyCode::PageUp) { (at + 1) % stops.len() } else { (at + stops.len() - 1) % stops.len() };
        // The view glides from the middle of one level to the middle of the next, and back by the same way (call 218, point 8).
        let middle = |stop: &Option<String>| -> f32 {
            let z = match stop.as_ref().and_then(|p| snap.storeys.iter().find(|s| &s.path == p)) {
                Some(s) => s.elevation.unwrap_or(0.0) + 4.5,
                None => snap.extent.map(|(_, _, top)| top / 2.0).unwrap_or(4.5),
            };
            scene::to_height(doc.origin, z)
        };
        let glide = middle(&stops[next]) - middle(&doc.show.storey);
        doc.show.storey = stops[next].clone();
        if !doc.plan && !doc.walk && glide.abs() > 1e-4 {
            let mut to = orbit.pose();
            to.target.y += glide;
            orbit.fly(to);
        }
        doc.redraw();
    }
    if keys.just_pressed(KeyCode::Home) && !doc.walk {
        let mut to = orbit.pose();
        to.yaw = to.yaw + nav::turn_between(to.yaw, 0.0);
        orbit.fly(to);
        doc.say(Tone::Done, "North is up.");
        doc.touch();
    }
    if keys.just_pressed(KeyCode::KeyT) {
        let (plan, was_on_foot) = (!doc.plan, doc.walk);
        set_view(doc, &mut orbit, &snap, plan, false);
        // The view says where it went (VISUAL.md A9), unless coming off foot already did.
        if !was_on_foot {
            let said = view_said(doc, &snap, plan, true);
            doc.say(Tone::Done, said);
        }
    }
    if keys.just_pressed(KeyCode::KeyV) {
        let walk = !doc.walk;
        set_view(doc, &mut orbit, &snap, false, walk);
    }
    if keys.just_pressed(KeyCode::KeyF) {
        // Frame says what it did, and on foot says why it did nothing (J22B-5, J22B-7).
        if doc.walk {
            doc.say(Tone::Refused, "Zoom to fit works from outside. Press V to leave Walk first.");
        } else {
            scene::frame(doc, &mut orbit, &snap);
        }
        doc.touch();
    }
    if keys.just_pressed(KeyCode::Escape) && doc.glass.menu.is_some() {
        // A menu or a sheet that is open is put away first; the next Esc is the one for the tool, the selection and the message.
        doc.glass.menu = None;
        doc.touch();
    } else if keys.just_pressed(KeyCode::Escape) && doc.bench.is_some() {
        // On the bench Esc goes back to the house and takes nothing else with it: the item stays selected, and a
        // second Esc is the one that lets go of it. (A value being typed has had its Esc already; a tool cannot be in hand.)
        bench::leave(doc, &mut orbit, &snap);
    } else if keys.just_pressed(KeyCode::Escape) && doc.selected.is_some() {
        doc.selected = None;
        doc.together.clear();
        doc.say(Tone::Done, "Nothing selected.");
        doc.touch();
    } else if keys.just_pressed(KeyCode::Escape) && panels::message_card_up(doc) {
        // With no tool in hand and nothing selected, Esc puts the message card away (call 169).
        doc.card_away = true;
        doc.touch();
    }
    if keys.just_pressed(KeyCode::Tab) && (keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight)) {
        // Shift and Tab: the next plane of the roof on show, in job order. With no roof, nothing.
        let planes: Vec<String> = snap.planes.iter().map(|p| p.path.clone()).collect();
        if !planes.is_empty() {
            let at = doc.selected.as_ref().and_then(|s| planes.iter().position(|p| p == s)).map(|i| (i + 1) % planes.len()).unwrap_or(0);
            doc.select(&planes[at]);
        }
    } else if keys.just_pressed(KeyCode::Tab) {
        // Tab puts every floating thing away, so that the model has the window, and brings them back (contract 240B1). A value being typed has
        // had its Tab already (it goes on to the next field).
        doc.glass.hidden = !doc.glass.hidden;
        doc.glass.menu = None;
        doc.touch();
    }
    if keys.just_pressed(KeyCode::KeyC) {
        // Open the list of assemblies that go on what is selected, to pick one from
        // (it used to put on the first that fitted, with no choice).
        match doc.selected.clone() {
            None => tools::cant(doc, "give an assembly", "nothing is selected. Click a wall, a floor, a room, a roof plane, a door or a window first"),
            Some(sel) => {
                let kind = doc.job.kind(&sel);
                let fits = {
                    let mut q = doc.job.world.query::<&Recipe>();
                    q.iter(&doc.job.world).any(|r| kind.is_some_and(|k| r.applies_to.contains(&k)))
                };
                let a = kind.map(|k| theme::kind_name(k).to_lowercase()).unwrap_or_default();
                if doc.choosing {
                    doc.choosing = false;
                    doc.say(Tone::Done, "Cancelled.");
                } else if fits {
                    doc.choosing = true;
                    doc.say(Tone::Done, format!("Pick an assembly for this {a} from the list."));
                } else {
                    tools::cant(doc, "give an assembly", format!("this job has no assembly that goes on a {a}. In the job's menu, under Import, Sample assemblies imports a set for a whole house"));
                }
            }
        }
        doc.redraw();
    }
    // An assembly picked from the list: put on what is selected, in place of the one it
    // has if it has one.
    if let Some(name) = doc.give.take() {
        doc.choosing = false;
        if let Some(sel) = doc.selected.clone() {
            let called = doc.job.find(&sel).and_then(|e| doc.job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| sel.clone());
            let priced_before = buildos_world::view::estimate(&mut doc.job);
            match doc.job.change_assembly_said(&sel, &name, Status::Assumed, SOURCE).map(|c| (c.added, c.taken, c.rewritten, c.left, c.took)) {
                Ok((added, taken, rewritten, kept, took)) => {
                    doc.job.derive();
                    // What the lines that came off took out of the job cost (J23-5).
                    let money = buildos_world::view::came_off_said(&priced_before, &mut doc.job).filter(|s| s.contains('$')).and_then(|s| s.split_once(": ").map(|(_, rest)| format!(" {}", theme::capital(rest)))).unwrap_or_default();
                    doc.edit("applied an assembly");
                    // Its lines are on the estimate: the sheet turns to it.
                    doc.tab = model::Tab::Estimate;
                    let lines = |n: usize| buildos_world::view::so_many(n, "line item");
                    // Each line that came off is named with whatever a person had entered on it and what it came to, in the model's
                    // words (`Took::tail`, call 206 point 1), the amount from the estimate as it stood before.
                    let named: Vec<String> = taken
                        .iter()
                        .map(|d| {
                            let mut t = took.iter().find(|t| t.line == *d).cloned().unwrap_or(buildos_world::Took { line: d.clone(), ..Default::default() });
                            t.amount = priced_before.lines.iter().find(|l| l.path == sel && l.description == *d && !l.off).and_then(|l| l.amount.value);
                            format!("{d}{}", t.tail())
                        })
                        .collect();
                    let off = if taken.is_empty() { String::new() } else { format!(" {} of the assembly it had came off: {}.", lines(taken.len()), named.join(if named.iter().zip(&taken).any(|(n, d)| n != d) { "; " } else { ", " })) };
                    // A roof is one thing to an estimator: an assembly given to one of
                    // its planes goes on each of its other planes that has nothing
                    // priced on it yet, and it is said. A plane with lines of its own is
                    // left, and named. (One plane of four was priced and nothing said
                    // the other three were bare: J24A-6.)
                    let (mut too, mut left): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
                    for sister in doc.job.sister_planes(&sel) {
                        let its = doc.job.find(&sister).and_then(|e| doc.job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| sister.clone());
                        let bare = doc.job.find(&sister).is_some_and(|e| doc.job.world.get::<buildos_world::Cost>(e).is_none_or(|c| c.lines.is_empty()));
                        if bare && doc.job.change_assembly_said(&sister, &name, Status::Assumed, SOURCE).is_ok() {
                            too.push(its);
                        } else {
                            left.push(its);
                        }
                    }
                    if !too.is_empty() {
                        doc.job.derive();
                        doc.edit("applied an assembly");
                    }
                    let roof = match (too.is_empty(), left.is_empty()) {
                        (true, true) => String::new(),
                        (false, true) => format!(" So {} {}: the same lines on each, {} in all.", if too.len() == 1 { "is" } else { "are" }, buildos_world::view::listed(&too), lines(added.len() * (too.len() + 1))),
                        (false, false) => format!(" So {} {}: the same lines on each, {} in all. {} of the same roof had lines of its own and is as it was.", if too.len() == 1 { "is" } else { "are" }, buildos_world::view::listed(&too), lines(added.len() * (too.len() + 1)), buildos_world::view::listed(&left)),
                        (true, false) => format!(" {} of the same roof had lines of its own and is as it was.", buildos_world::view::listed(&left)),
                    };
                    let shared = shared_lines_said(&rewritten, &kept);
                    // How many of the lines it brought, on this and on the roof's other planes, have no price: the job cost fell when
                    // brick took the siding's place, and nothing said the brick was not in it (call 464, C).
                    let bare = match sheet::added_bare(&priced_before, &mut doc.job) {
                        0 => String::new(),
                        n => format!(" {n} not priced."),
                    };
                    doc.say(if money.is_empty() && kept.is_empty() { Tone::Done } else { Tone::Warned }, format!("{}{called} is now {name:?}: {} added.{roof}{bare}{off}{money}{shared}", stops_said(&rewritten).map(|s| format!("{s}\n")).unwrap_or_default(), lines(added.len())));
                }
                Err(why) => tools::cant(doc, "give that assembly", why),
            }
        }
        doc.redraw();
    }
    if keys.just_pressed(KeyCode::F2) {
        save(doc);
    }
}

/// What an assembly changed for another did to the lines the two have (call 199, call 200 point 5): each line whose quantity now
/// reads as the new assembly's, with what it was and what it is, and each left as it was, in the words `buildos apply --change` uses.
/// Whether the same line on a roof's other plane takes a rate typed on this one (calls 100 and 489): it has none
/// (`Some(true)`), or it still has the very rate this line had before the typing, and nobody entered that one on
/// screen (`Some(false)`): the assembly's own, as a starter row brings it. One a person entered stays (`None`).
fn sister_takes_rate(theirs: &Val<f64>, was: Option<&Val<f64>>) -> Option<bool> {
    if theirs.value.is_none() {
        return Some(true);
    }
    let was = was?;
    (theirs.source != PRICED && was.value == theirs.value && was.unit == theirs.unit && was.source == theirs.source).then_some(false)
}

/// What a wall's siding does over the wainscot its new assembly has, as a person says it: "Lap siding now stops at a 3 ft wainscot."
/// (contract 490S point 13). The height is the assembly's own, off the quantity it writes.
fn stops_said(rewritten: &[buildos_world::Rewritten]) -> Option<String> {
    let to = |written: &str| written.split_once("wainscot = ").map(|(_, h)| h.split(',').next().unwrap_or(h).trim().to_string());
    rewritten.iter().filter(|r| to(&r.was_written).is_none()).find_map(|r| to(&r.now_written).map(|h| format!("{} now stops at a {h} wainscot.", theme::capital(&r.line))))
}

fn shared_lines_said(rewritten: &[buildos_world::Rewritten], left: &[buildos_world::Left]) -> String {
    let mut out = String::new();
    let lines = |n: usize| if n == 1 { "1 line item".to_string() } else { format!("{n} line items") };
    if !rewritten.is_empty() {
        out.push_str(&format!("\n{} it already had {} the new assembly's quantity, and kept its price, its waste and how it is ordered:", lines(rewritten.len()), if rewritten.len() == 1 { "now reads as" } else { "now read as" }));
        for r in rewritten {
            out.push_str(&format!("\n  {}: {} to {}", r.line, r.was, r.now));
        }
    }
    if !left.is_empty() {
        out.push_str(&format!("\n{} it already had {} left as {}:", lines(left.len()), if left.len() == 1 { "was" } else { "were" }, if left.len() == 1 { "it is" } else { "they are" }));
        for l in left {
            out.push_str(&match l.why {
                buildos_world::LeftAsIs::Entered => format!("\n  {}: left as entered, {}; the new assembly's is {}", l.line, l.has, l.would),
                buildos_world::LeftAsIs::OldAssemblyGone => format!("\n  {}: left as it was, {}: the assembly it had is not in this job to compare it with; the new assembly's is {}", l.line, l.has, l.would),
                buildos_world::LeftAsIs::Unit => format!("\n  {}: left as it was, {}: the new assembly's is in another unit, {}, and a price does not carry from one to the other", l.line, l.has, l.would),
            });
        }
    }
    out
}

#[cfg(test)]
mod far_571;
#[cfg(test)]
mod said_574;

#[cfg(test)]
mod a_rate_typed_once {
    use super::*;

    fn rate(value: Option<f64>, source: &str) -> Val<f64> {
        Val { value, unit: "SF/hr".into(), status: if value.is_some() { Status::Assumed } else { Status::Unknown }, source: source.into() }
    }

    // Call 489: 464L gave the starter's labor rows a rate, so "where it has none" no longer reached the other planes.
    #[test]
    fn a_plane_with_none_or_with_the_very_rate_this_one_had_takes_it_and_a_typed_one_stays() {
        let starter = rate(Some(27.0), "starter, to be confirmed");
        assert_eq!(sister_takes_rate(&rate(None, "none"), None), Some(true));
        assert_eq!(sister_takes_rate(&rate(None, "none"), Some(&starter)), Some(true));
        assert_eq!(sister_takes_rate(&starter, Some(&starter)), Some(false), "the same rate, nobody's own: carried");
        assert_eq!(sister_takes_rate(&rate(Some(30.0), "starter, to be confirmed"), Some(&starter)), None, "another figure stays");
        assert_eq!(sister_takes_rate(&rate(Some(27.0), "a price list"), Some(&starter)), None, "from somewhere else stays");
        assert_eq!(sister_takes_rate(&starter, None), None, "this line had none: theirs is their own");
        let typed = rate(Some(27.0), PRICED);
        assert_eq!(sister_takes_rate(&typed, Some(&typed)), None, "one a person entered stays, so planes can differ");
    }
}

#[cfg(test)]
mod boxes_before_a_run {
    use super::*;

    fn letter(s: &str) -> Key {
        Key::Character(s.into())
    }

    // Call 305: with the Cabinets tool in hand and no run started, the keys of a box (B18, SB36 B24) are boxes, one at
    // a time as a hand types them; with a field open, with another tool or with none they are what they were.
    #[test]
    fn the_keys_of_a_box_are_boxes_only_with_cabinets_in_hand_and_no_field_open() {
        let cabinets = Some(tools::Tool::Cabinets);
        for key in [letter("B"), letter("b"), letter("1"), letter("8"), letter("S"), letter("W"), Key::Space] {
            assert!(box_before_a_run(cabinets, false, &key), "{key:?} is a box's key");
            assert!(!box_before_a_run(cabinets, true, &key), "{key:?} goes to the field that is open");
            assert!(!box_before_a_run(Some(tools::Tool::Wall), false, &key), "{key:?} with the wall tool is not a box");
            assert!(!box_before_a_run(None, false, &key), "{key:?} with no tool in hand is not a box");
        }
        for key in [letter("="), letter("-"), letter("."), Key::Enter, Key::Escape, Key::Tab, Key::F2] {
            assert!(!box_before_a_run(cabinets, false, &key), "{key:?} is not a box's key");
        }
    }

    #[test]
    fn the_line_said_is_the_cabinetmakers() {
        assert_eq!(BOXES_NO_RUN, "No run is started yet, so the boxes typed were not set. Click the wall's face where the run starts, on the room's side, then type the boxes, like B18 SB36 B24.");
    }
}
