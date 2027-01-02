//! Drawing and editing in the plan view: the tool in hand, the points picked so far,
//! where the next pick would land, and the undo history.
//!
//! Nothing here decides what a wall or a run is. Each pick is one call to a verb of
//! `buildos_world::editing`, which the command line calls too; where a pick lands is
//! `editing::snap`. Everything drawn here is entered Assumed, with the window as its
//! source, until somebody confirms it.

use std::collections::BTreeMap;

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use buildos_world::building::{Hinge, Swing};
use buildos_world::editing::{self as ed, snap, History};
use buildos_world::value::{Status, Val};
use buildos_world::{file, units, Kind};

use crate::model::{Doc, Entry, Snapshot, Tone, SOURCE};
use crate::scene::{over_model_at, Highlight, MainCamera};
use crate::theme;

/// What the next picks make.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Wall,
    Door,
    Window,
    /// A duct, a pipe, a conduit or a cable.
    Run(Kind),
    /// A fixture or a piece of equipment.
    Thing(Kind),
    /// A floor: one pick on the storey, and the floor is the outline its walls enclose.
    Floor,
    /// A room: a point inside it, then its name typed.
    Room,
    /// A room line: the two ends of a line that parts two rooms where no wall stands.
    RoomLine,
    /// A run of cabinet boxes along a wall (call 156): a click on the wall's face where the
    /// run starts, then the boxes' codes typed.
    Cabinets,
    /// A roof: the corners of its footprint in turn, and the first again to close it.
    Roof,
    /// Move what is selected: from one pick to the next.
    Move,
    /// A fitting where runs meet: one pick on the joint.
    Fitting,
    /// A run joined to the fixture or the equipment its end is at: one pick on that end.
    Join,
    /// A drawing's scale: the two ends of a dimension on it, then the dimension typed.
    Scale,
    /// A drawing lined up: a place on it, then the place on the plan that is.
    LineUp,
}

impl Tool {
    /// The build bar, in the order it shows them: the building itself; what runs through
    /// it and stands in it (mechanical, electrical, plumbing); and moving what is there.
    pub const BUILDING: [Tool; 8] = [Tool::Wall, Tool::Door, Tool::Window, Tool::Floor, Tool::Room, Tool::RoomLine, Tool::Cabinets, Tool::Roof];
    pub const MEP: [Tool; 8] = [Tool::Run(Kind::Duct), Tool::Run(Kind::Pipe), Tool::Run(Kind::Conduit), Tool::Run(Kind::Cable), Tool::Fitting, Tool::Thing(Kind::Equipment), Tool::Thing(Kind::Fixture), Tool::Join];
    /// The tools a number key takes in hand, 1 to 9 and then 0.
    pub const KEYED: [Tool; 10] = [Tool::Wall, Tool::Door, Tool::Window, Tool::Floor, Tool::Room, Tool::Roof, Tool::Run(Kind::Duct), Tool::Run(Kind::Pipe), Tool::Run(Kind::Conduit), Tool::Run(Kind::Cable)];

    pub fn name(self) -> &'static str {
        match self {
            Tool::Wall => "Wall",
            Tool::Door => "Door",
            Tool::Window => "Window",
            Tool::Run(Kind::Duct) => "Duct",
            Tool::Run(Kind::Pipe) => "Pipe",
            Tool::Run(Kind::Conduit) => "Conduit",
            Tool::Run(_) => "Cable",
            Tool::Thing(Kind::Equipment) => "Equipment",
            Tool::Thing(_) => "Fixture",
            Tool::Floor => "Floor",
            Tool::Room => "Room",
            Tool::RoomLine => "Room divider",
            Tool::Cabinets => "Cabinets",
            Tool::Roof => "Roof",
            Tool::Move => "Move",
            Tool::Fitting => "Fitting",
            Tool::Join => "Connect",
            Tool::Scale => "Set scale",
            Tool::LineUp => "Align",
        }
    }

    /// The number key that takes it in hand, as it is written on its button.
    pub fn key(self) -> &'static str {
        match Tool::KEYED.iter().position(|t| *t == self) {
            Some(9) => "0",
            Some(i) => ["1", "2", "3", "4", "5", "6", "7", "8", "9"][i],
            None => "",
        }
    }

    /// What has to be said before the tool can draw, each with what might be typed:
    /// nothing it draws is given a value nobody typed. AFF is above finished floor, as
    /// a drawing writes it.
    pub fn fields(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Tool::Wall => &[("Thickness", "6 in"), ("Height", "9 ft")],
            Tool::Door => &[("Width", "3 ft"), ("Height", "7 ft"), ("Sill height", "0 ft")],
            Tool::Window => &[("Width", "4 ft"), ("Height", "3 ft"), ("Sill height", "3 ft")],
            Tool::Run(Kind::Duct) => &[("Size", "6 in"), ("Height AFF", "8 ft"), ("System", "Supply Air")],
            Tool::Run(Kind::Pipe) => &[("Size", "3/4 in"), ("Height AFF", "1 ft"), ("System", "Domestic Cold Water")],
            Tool::Run(_) => &[("Size", "3/4 in"), ("Height AFF", "8 ft"), ("System", "Power")],
            Tool::Thing(Kind::Equipment) => &[("What it is", "Boiler"), ("Size L x W x H, ft", "2 x 2 x 3"), ("Height AFF", "0 ft")],
            Tool::Thing(_) => &[("What it is", "Lavatory"), ("Size L x W x H, ft", "2 x 1.5 x 3"), ("Height AFF", "0 ft")],
            Tool::Floor => &[("Thickness", "4 in")],
            Tool::Roof => &[("Pitch", "6:12"), ("Eave height", "8 ft"), ("Overhang", OVERHANG_START)],
            Tool::Room | Tool::RoomLine | Tool::Cabinets | Tool::Move | Tool::Fitting | Tool::Join | Tool::Scale | Tool::LineUp => &[],
        }
    }

    /// How many values its settings are. A fitting and a join take none: what they make is
    /// worked out from what is already drawn.
    pub fn takes(self) -> usize {
        self.fields().len()
    }

    /// What to do with it in hand.
    pub fn how(self) -> &'static str {
        match self {
            Tool::Wall | Tool::Run(_) => "Click the start, then each corner. Type a length to go that far. Shift keeps it square. Esc ends.",
            Tool::Door | Tool::Window => "Click the place on a wall.",
            Tool::Thing(_) => "Click where it stands.",
            Tool::Floor => "Click anywhere on the level. The floor fills the outline its walls enclose.",
            Tool::Room => "Click inside the room, then type its name.",
            Tool::RoomLine => "Parts two rooms where no wall stands: click each end. Esc ends.",
            Tool::Cabinets => "Click a wall's face, on the room's side. The run starts where you click; type another start in Starts at. Then type the boxes, like B18 SB36 B24. Esc ends.",
            Tool::Roof => "Click each corner of the walls, then the first again to close it. The overhang is added.",
            Tool::Move => "Click a point on it, then where that point goes; or press on it and drag.",
            Tool::Fitting => "Click where runs meet.",
            Tool::Join => "Click where a run ends at a fixture or a piece of equipment.",
            Tool::Scale => "Click the two ends of a dimension on the drawing, then type the dimension.",
            Tool::LineUp => "Click a place on the drawing, then where that place is on the plan.",
        }
    }
}

/// What the window holds of the drawing in hand.
#[derive(Default)]
pub struct Draw {
    pub tool: Option<Tool>,
    /// The points picked so far for what is being drawn, in feet on the plan.
    pub picked: Vec<[f64; 2]>,
    /// Where a pick would land now, and what it would snap to.
    pub found: Option<snap::Found>,
    /// Feet to the pixel under the pointer, for drawing the snap mark at one size.
    pub scale: f64,
    /// Each tool's settings as they were typed, by the tool's name: one value to a field.
    pub settings: BTreeMap<&'static str, Vec<String>>,
    pub history: History,
    /// The job's text after the last step recorded: what the next step is set against.
    pub last_text: String,
    /// Goes up with every edit the window makes, with what the edit was.
    pub edits: u64,
    pub seen: u64,
    /// What the window has said since the frame began: the sentence a step is
    /// remembered by, so that taking it back can say which line and what (J24A-12).
    pub said: Option<String>,
    pub label: String,
    /// The storey the points in `picked` were picked on. Picks on another start afresh.
    pub picked_on: Option<String>,
    /// Set by the pick that puts a tool down, so the same click's release does not also
    /// select what is under the pointer. A new press clears it.
    pub swallow: bool,
    /// When a room's point has been picked and its name is being typed: the source a
    /// thing picked there carries (the drawing it lies over, or the window).
    pub traced: Option<String>,
    /// The plan's snap scene, with the drawing and the storey it was made for and the
    /// element left out of it (what is being moved does not snap to itself).
    pub scene: Option<(u64, String, Option<String>, usize, snap::Scene)>,
    /// The wall and the room the Cabinets tool's click found, while the run's boxes are typed.
    pub cabinets: Option<(String, String)>,
    /// The switch "Countertop" beside the Cabinets fields is off (it is on to begin with).
    pub without_top: bool,
    /// The Wall tool's choice "Centerline" or "Face" as the person made it (call 190): Some(true) is
    /// Face, Some(false) Centerline; None, which is Face, and Centerline for a wall drawn inside a closed outline (call 487).
    pub face_choice: Option<bool>,
    /// The faces each scan's sheet shows under the storey, on the plan: what a wall's clicks land on and
    /// are carried by.
    pub sheets: Vec<crate::plans::SheetFaces>,
    /// The run of walls last laid by a scan's face: what "Other side" lays on the other side.
    pub faced: Option<Faced>,
    /// The side of the way the walls of an open run lie on, by the line clicked: their left (true) or their right, as "Other
    /// side" last left it (call 487); None, which is the left.
    pub body_left: Option<bool>,
    /// What the Wall tool is about to draw where the pointer is, worked out as the pointer moves (`wall_ahead`).
    pub ahead: Option<Ahead>,
    /// What the level's walls enclose, as the job stood after so many edits: what tells a wall drawn inside from one outside.
    pub enclosed: Option<(u64, u64, String, Option<buildos_world::building::Enclosed>)>,
    /// The scene has in it the corners and faces the Wall tool draws by (`own_faces`).
    pub faces_in_scene: bool,
    /// The length typed for the wall now being laid, in feet, while its pick is made (call 193, C).
    pub typed: Option<f64>,
    /// Where the Move tool's button went down, on screen: a drag from there is a move (call 193, E).
    pub pressed_at: Option<Vec2>,
    /// What the card of the Wall, Door, Window or Floor tool was set to be priced as, by the tool's name (call 378): an
    /// assembly's name, or None for "Not priced". A tool not in it was left alone, and draws by its size alone, as before.
    /// Kept while the window is open, as the tool's sizes are (call 380).
    pub priced: BTreeMap<&'static str, Option<String>>,
    /// The card's "Priced as" list is open.
    pub pricing_open: bool,
    /// The person picked the Wall card's make-up: it is kept for the next walls, inside and out, until the tool is put away
    /// (contract 475W).
    pub wall_picked: bool,
    /// The person picked the Door card's make-up himself: it is kept for every wall (contract 452E).
    pub door_picked: bool,
    /// The wall the Door tool was last over, as the job then stood, and the door of the starter that goes in it.
    pub door_over: Option<(u64, String, Option<&'static str>)>,
    /// The Door tool's hinge and swing, each turned from what it offers (contract 485O): for the door in hand, and let go once it is set.
    pub door_flips: [bool; 2],
    /// Where the pointer itself is on the plan while a door follows it along a wall: the side it is on is the side the door opens to.
    pub door_beside: Option<[f64; 2]>,
    /// The door in hand as it would be set, drawn with its swing.
    pub door_ahead: Option<DoorAhead>,
    /// The middle line and the thickness of the wall a door was last over, as the job then stood.
    pub door_wall: Option<(u64, String, [[f64; 2]; 2], f64)>,
}

/// A door before it is set: its two facts, and where it would stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorAhead {
    pub hinge: Hinge,
    pub swing: Swing,
    /// The four corners of its span through the wall, in feet: at the jamb nearer the wall's first end, at the other, and
    /// back along the wall's other face. None until its width is typed.
    pub span: Option<[[f64; 2]; 4]>,
    /// The way it opens on the plan, the model's.
    pub opens: [f64; 2],
}

impl Tool {
    /// Whether its card says what it draws is priced as (call 378 points 1 and 5): the tools whose things have a type.
    pub fn priced_on_card(self) -> bool {
        matches!(self, Tool::Wall | Tool::Door | Tool::Window | Tool::Floor)
    }
}

/// What the card reads (call 378 point 2): the pick where one was made, else what the type of these sizes is priced as now
/// (`editing::wall_type_priced_now` and its two fellows), nothing made. None where the sizes are not yet a size.
///
/// The Door card, until a person picks on it, reads the door of the wall it is over (contract 452E); the Wall card the job's
/// partition where the wall would be inside the house (contract 475W).
pub fn card_reads(doc: &mut Doc, tool: Tool, sizes: &[String]) -> Option<Option<String>> {
    let read = card_kept(doc, tool, sizes)?;
    let over = doc.draw.door_over.as_ref().and_then(|o| o.2);
    Some(match tool {
        Tool::Door => door_of_the_wall(doc, read, over),
        Tool::Wall if doc.draw.ahead.as_ref().is_some_and(|a| a.inside) => partition_offered(doc, sizes).ok().flatten().or(read),
        _ => read,
    })
}

/// The starter's two doors: the one for an outside wall, and the one for a partition.
const ENTRY_DOOR: &str = "Entry door";
const INTERIOR_DOOR: &str = "Interior door";

/// What a door is priced as in a wall that takes `goes`: that door, where the card would offer the other of the starter's two
/// and no person picked it. A door of the job's own, and one not priced, are left as they are.
fn door_of_the_wall(doc: &mut Doc, reads: Option<String>, goes: Option<&'static str>) -> Option<String> {
    let of_the_two = matches!(reads.as_deref(), Some(ENTRY_DOOR | INTERIOR_DOOR));
    match goes {
        Some(door) if of_the_two && !doc.draw.door_picked && has_assembly(&mut doc.job, door) => Some(door.to_string()),
        _ => reads,
    }
}

fn has_assembly(job: &mut buildos_world::Job, name: &str) -> bool {
    let mut q = job.world.query::<(&buildos_world::Node, &buildos_world::Recipe)>();
    q.iter(&job.world).any(|(n, _)| n.name == name)
}

/// The partition the Wall card offers for a wall drawn inside the house, where no person picked on the card (contract 475W):
/// `Ok(None)` where one was picked, and `Err` where the job has no partition.
fn partition_offered(doc: &mut Doc, sizes: &[String]) -> Result<Option<String>, ()> {
    if doc.draw.wall_picked {
        return Ok(None);
    }
    let thickness = sizes.first().map(|t| t.trim().to_string()).unwrap_or_default();
    match ed::partition_for(&mut doc.job, &thickness, how(SOURCE)) {
        Ok(None) => Err(()),
        Ok(found) => Ok(found),
        // The thickness is not a length yet: the wall itself says so.
        Err(_) => Ok(None),
    }
}

/// What a wall from `a` to `b` is priced as: the job's partition where it is inside the house and no person picked, else the
/// card's pick; and what to say where the job has no partition.
fn wall_pick(doc: &mut Doc, storey: &str, a: [f64; 2], b: [f64; 2], thickness: &str) -> (Option<Option<String>>, &'static str) {
    let kept = doc.draw.priced.get(Tool::Wall.name()).cloned();
    if !inside_there(doc, storey, Some(a), b) {
        return (kept, "");
    }
    match partition_offered(doc, &[thickness.to_string()]) {
        Ok(Some(partition)) => (Some(Some(partition)), ""),
        Ok(None) => (kept, ""),
        Err(()) => (kept, " This job has no partition type."),
    }
}

/// The starter's door for a wall: the interior one in a wall inside the house, the entry one in any other (the model's
/// `Enclosed::wall_is_inside`, which the Wall tool asks too). Where the level's walls enclose nothing yet, what the wall is
/// priced as says which; where that says nothing, neither.
fn door_for(doc: &mut Doc, wall: &str) -> Option<&'static str> {
    let e = doc.job.find(wall)?;
    let of = doc.job.world.get::<buildos_world::Wall>(e)?;
    let (line, of) = (of.line_ft(), of.type_name.value.clone());
    let storey = doc.job.world.get::<buildos_world::Node>(e)?.parent.clone()?;
    if let (Some([a, b]), Some(enclosed)) = (line, enclosed_now(doc, &storey).filter(|e| !e.pieces.is_empty())) {
        return Some(if enclosed.wall_is_inside(a, b) { INTERIOR_DOOR } else { ENTRY_DOOR });
    }
    let t = doc.job.find(&of?)?;
    let priced = doc.job.world.get::<buildos_world::WallType>(t)?.priced_as.clone()?;
    if ed::is_partition(&priced) {
        Some(INTERIOR_DOOR)
    } else if priced.to_lowercase().contains("exterior") {
        Some(ENTRY_DOOR)
    } else {
        None
    }
}

/// The Door tool came over a wall: the card is read again when the door that goes there is another.
fn door_over(doc: &mut Doc, wall: Option<&str>) {
    let Some(wall) = wall.filter(|w| doc.job.kind(w) == Some(Kind::Wall)) else { return };
    if doc.draw.door_over.as_ref().is_some_and(|(geometry, of, _)| *geometry == doc.geometry && of == wall) {
        return;
    }
    let goes = door_for(doc, wall);
    let was = doc.draw.door_over.replace((doc.geometry, wall.to_string(), goes));
    if was.and_then(|w| w.2) != goes {
        doc.touch();
    }
}

/// The middle line and the thickness of a wall, as it is drawn.
fn wall_middle(doc: &mut Doc, wall: &str) -> Option<([[f64; 2]; 2], f64)> {
    if let Some((geometry, of, line, thick)) = &doc.draw.door_wall {
        if *geometry == doc.geometry && of == wall {
            return Some((*line, *thick));
        }
    }
    let (line, thick) = buildos_world::building::placements(&mut doc.job).0.into_iter().find(|p| p.path == wall).and_then(|p| match p.shape {
        buildos_world::building::Shape::Wall { a, b, thickness, .. } => Some(([a, b], thickness)),
        _ => None,
    })?;
    doc.draw.door_wall = Some((doc.geometry, wall.to_string(), line, thick));
    Some((line, thick))
}

/// The door a click at `at` on this wall would set (contract 485O): its hinges at the jamb nearer the wall's nearer end, and
/// opening to the side of the wall the pointer is on, each turned where the person turned it. With the pointer on the wall's
/// very middle it opens indoors where one side is outdoors, and to the right of the wall's line where neither is.
fn door_ahead(doc: &mut Doc, wall: &str, at: [f64; 2]) -> Option<DoorAhead> {
    use buildos_world::finish::Outside;
    let ([a, b], thick) = wall_middle(doc, wall)?;
    let long = (b[0] - a[0]).hypot(b[1] - a[1]);
    if long < 1e-6 {
        return None;
    }
    let u = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    let along = |p: [f64; 2]| (p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1];
    let left = |p: [f64; 2]| (p[1] - a[1]) * u[0] - (p[0] - a[0]) * u[1];
    let s = along(at);
    let side = left(doc.draw.door_beside.unwrap_or(at));
    let hinge = if (s <= long / 2.0) != doc.draw.door_flips[0] { Hinge::First } else { Hinge::Second };
    let to_left = if side.abs() > 1e-4 { side > 0.0 } else { buildos_world::finish::dress(&mut doc.job).walls.get(wall).is_some_and(|w| w.outside == Outside::Right) };
    let swing = if to_left != doc.draw.door_flips[1] { Swing::Left } else { Swing::Right };
    let wide = doc.draw.settings.get(Tool::Door.name()).and_then(|v| v.first()).and_then(|w| units::parse_length(w).ok()).and_then(|(l, unit)| Val { value: Some(l), unit: unit.to_string(), status: Status::Assumed, source: String::new() }.feet());
    let corner = |s: f64, off: f64| [a[0] + u[0] * s - u[1] * off, a[1] + u[1] * s + u[0] * off];
    let span = wide.map(|w| [corner(s - w / 2.0, -thick / 2.0), corner(s + w / 2.0, -thick / 2.0), corner(s + w / 2.0, thick / 2.0), corner(s - w / 2.0, thick / 2.0)]);
    // The way it opens is worked by the model, as it is for a door that is set.
    let opens = buildos_world::building::hand::hand(hinge, swing, None, true, Status::Assumed, [a, b]).opens;
    Some(DoorAhead { hinge, swing, span, opens })
}

/// Where a hinge and a swing the Door tool offered came from, in the words the job keeps.
const HINGE_OFFERED: &str = "hung on the side nearer the corner, as set";
const SWING_OFFERED: &str = "opens to the side it was set from";

/// A door just set is given the hand it was drawn with, Assumed. A door whose type does not swing has none.
fn door_handed(job: &mut buildos_world::Job, path: &str, ahead: Option<DoorAhead>, flips: [bool; 2]) -> Result<(), String> {
    let Some(ahead) = ahead else { return Ok(()) };
    let swings = job.find(path).and_then(|e| job.world.get::<buildos_world::Opening>(e)?.type_name.value.clone()).and_then(|t| job.find(&t)).and_then(|e| job.world.get::<buildos_world::OpeningType>(e)).is_some_and(|t| t.opens().is_none());
    if !swings {
        return Ok(());
    }
    job.set(path, "hinge", Some(ahead.hinge.said()), Status::Assumed, if flips[0] { SOURCE } else { HINGE_OFFERED })?;
    job.set(path, "swing", Some(ahead.swing.said()), Status::Assumed, if flips[1] { SOURCE } else { SWING_OFFERED })?;
    Ok(())
}

/// "Flip hinge" and "Flip swing" on the Door tool's card, before the door is set. (0 the hinge, 1 the swing.)
pub fn flip_ahead(doc: &mut Doc, which: usize) {
    doc.draw.door_flips[which] = !doc.draw.door_flips[which];
    doc.touch();
}

/// The same on the panel of a door that is set: one of its two facts turned to the other, Assumed; one nobody has said is
/// said, as the Door tool would offer it. Nothing else of the door is touched.
pub fn flip_door(doc: &mut Doc, path: &str, what: &'static str) {
    let Some((o, name, wall)) = doc.job.find(path).and_then(|e| {
        let n = doc.job.world.get::<buildos_world::Node>(e)?;
        Some((doc.job.world.get::<buildos_world::Opening>(e)?.clone(), n.name.clone(), n.parent.clone()?))
    }) else { return };
    let said = if what == "hinge" {
        match o.hinge.as_ref().and_then(|v| v.value) {
            Some(Hinge::First) => Hinge::Second.said(),
            Some(Hinge::Second) => Hinge::First.said(),
            None => {
                let (long, at) = (wall_line(&mut doc.job, &wall).map(|[a, b]| (b[0] - a[0]).hypot(b[1] - a[1])), o.offset.feet());
                if long.zip(at).is_none_or(|(long, at)| at <= long / 2.0) { Hinge::First.said() } else { Hinge::Second.said() }
            }
        }
    } else {
        match o.swing.as_ref().and_then(|v| v.value) {
            Some(Swing::Left) => Swing::Right.said(),
            Some(Swing::Right) => Swing::Left.said(),
            None => {
                use buildos_world::finish::Outside;
                if buildos_world::finish::dress(&mut doc.job).walls.get(&wall).is_some_and(|w| w.outside == Outside::Right) { Swing::Left.said() } else { Swing::Right.said() }
            }
        }
    };
    match doc.job.set(path, what, Some(said), Status::Assumed, SOURCE) {
        Ok(()) => {
            doc.job.derive();
            doc.edit(if what == "hinge" { "flipped a door's hinge" } else { "flipped a door's swing" });
            let hand = buildos_world::building::hand::said(&mut doc.job).remove(path).unwrap_or_default();
            doc.say(Tone::Done, format!("{name}: {hand}."));
        }
        Err(why) => cant(doc, &format!("flip its {what}"), why),
    }
    doc.redraw();
}

/// One of a door's two facts looked at in the field and found as it is: Known, by the model's own way of checking a value.
pub fn door_fact_known(doc: &mut Doc, path: &str, what: &'static str) {
    let today: String = buildos_world::job::now().chars().take(10).collect();
    match buildos_world::measured::on_day(&mut doc.job, &today, |job| ed::measure(job, path, what, ed::Reading::Same, None, "checked on site")) {
        Ok(done) => {
            doc.edit("measured it");
            doc.say(Tone::Done, done.said);
        }
        Err(why) => cant(doc, &format!("mark its {what} Known"), why),
    }
    doc.redraw();
}

/// What the card holds, whatever wall it is over.
fn card_kept(doc: &mut Doc, tool: Tool, sizes: &[String]) -> Option<Option<String>> {
    if let Some(pick) = doc.draw.priced.get(tool.name()) {
        return Some(pick.clone());
    }
    let s: Vec<&str> = sizes.iter().map(|v| v.trim()).collect();
    let job = &mut doc.job;
    let read = match (tool, s.as_slice()) {
        (Tool::Wall, [t, ..]) => ed::wall_type_priced_now(job, t, how(SOURCE)),
        (Tool::Door, [w, h, ..]) => ed::opening_type_priced_now(job, Kind::Door, w, h, how(SOURCE)),
        (Tool::Window, [w, h, ..]) => ed::opening_type_priced_now(job, Kind::Window, w, h, how(SOURCE)),
        (Tool::Floor, [t, ..]) => ed::floor_type_priced_now(job, t, how(SOURCE)),
        _ => return None,
    };
    read.ok()
}

/// A pick on the card's list: kept for the tool, and the list put away.
pub fn card_priced_as(doc: &mut Doc, tool: Tool, pick: Option<String>) {
    doc.draw.priced.insert(tool.name(), pick);
    if tool == Tool::Door {
        doc.draw.door_picked = true;
    }
    if tool == Tool::Wall {
        doc.draw.wall_picked = true;
    }
    doc.draw.pricing_open = false;
    doc.touch();
}

/// The type a wall of this thickness is drawn of: by the card's pick where one was made (`editing::wall_type_priced`), by
/// its thickness alone where the card was left alone (`editing::wall_type_for`), as before call 378.
fn wall_type_of(job: &mut buildos_world::Job, pick: Option<&Option<String>>, thickness: &str) -> Result<String, String> {
    match pick {
        Some(p) => ed::wall_type_priced(job, thickness, p.as_deref(), how(SOURCE)),
        None => ed::wall_type_for(job, thickness, how(SOURCE)),
    }
}

/// A run of walls laid by the faces of a scan's sheet (call 190) or of a drawn plan's walls (contract 452C): the clicks, the walls they made, and
/// the lines those were laid on, so that the next click carries on from them and "Other side" can lay
/// them again.
#[derive(Clone, Debug, PartialEq)]
pub struct Faced {
    pub storey: String,
    /// The drawing is a plan drawn in lines, its walls found on it (contract 452C), and not a scan.
    pub plan: bool,
    /// The drawing is a scan's sheet.
    pub scan: bool,
    /// The walls that stood when the run was begun over a plan, each its line and thickness: its free ends run on to them.
    pub meets: Vec<([[f64; 2]; 2], f64)>,
    /// The drawing, a scan's or a plan's: its path and its name.
    pub drawing: String,
    pub name: String,
    pub clicks: Vec<[f64; 2]>,
    pub closed: bool,
    pub walls: Vec<String>,
    /// The line each wall was last laid on.
    pub lines: Vec<[[f64; 2]; 2]>,
    /// The thickness of the type the walls are of, in feet.
    pub thickness: f64,
    pub flipped: bool,
    /// Laid on the center line: the clicks are carried onto the faces and corners, and not out by half a wall.
    pub centre: bool,
    /// What the sheet showed for each stretch, and the side each body was laid on (true: the left of the
    /// way it runs).
    pub seen: Vec<crate::plans::Seen>,
    pub body_left: Vec<Option<bool>>,
    /// The side of the way it runs an open run's bodies were begun on, by the line clicked (call 487): its left, or its right.
    pub open_left: bool,
    /// What each wall was drawn from before the faces laid it: its source when it stands on the center line.
    pub traced: String,
    /// The length each wall's card gave, so that a wall a later wall joined at its corner can be told of
    /// the length it has now (call 193, F).
    pub said: Vec<f64>,
    /// The lines the run's walls take in each way it can be laid (face with the body one side, face with
    /// the body the other, center line): the walls standing on any of them are the run, as laid or after
    /// an Undo (call 193, D).
    pub states: Vec<Vec<[[f64; 2]; 2]>>,
}

/// The wall the next click would lay, as the pointer has it (call 487).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ahead {
    /// By its face, and not by its centerline.
    pub by_face: bool,
    /// It is drawn inside a closed outline: a partition (call 475 point 4).
    pub inside: bool,
    /// Which side its face is on, as the tool's bar says it: "Face on the south side".
    pub side: Option<String>,
    /// The two faces of the wall, in feet on the plan: what is drawn of its thickness.
    pub faces: Vec<[[f64; 2]; 2]>,
    /// The length of the line the person is on, in feet.
    pub length: Option<f64>,
}

/// A corner refused in a run says where the run still stands, so that the next click is not a surprise (call 197, point 12).
fn corner_refused(doc: &mut Doc, tool: Tool, why: &str) {
    let Some(start) = doc.draw.picked.last().copied() else { return cant(doc, &doing(tool), why) };
    let stands = format!("{} still starts at ({}, {}): click the next corner, or press Esc to let it go.", if tool == Tool::Wall { "The run of walls" } else { "The run" }, units::feet_as_ft_in(start[0], 16), units::feet_as_ft_in(start[1], 16));
    cant(doc, &doing(tool), format!("{why}{} {stands}", if why.ends_with('.') { "" } else { "." }));
}

/// Whether a wall from `from` to `to`, or one begun at `to`, is laid by its face (call 487): as the person chose, and where no
/// choice was made, by its face unless it is drawn inside a closed outline. What is inside is the model's to say.
fn by_face_there(doc: &mut Doc, storey: &str, from: Option<[f64; 2]>, to: [f64; 2]) -> bool {
    doc.draw.face_choice.unwrap_or_else(|| !inside_there(doc, storey, from, to))
}

/// Whether a wall from `from` to `to`, or one begun at `to`, is inside what the level's walls enclose.
fn inside_there(doc: &mut Doc, storey: &str, from: Option<[f64; 2]>, to: [f64; 2]) -> bool {
    enclosed_now(doc, storey).is_some_and(|enclosed| from.map_or_else(|| enclosed.holds(to), |from| enclosed.wall_is_inside(from, to)))
}

/// What the level's walls enclose as the job stands, asked of the model once for each edit.
fn enclosed_now<'a>(doc: &'a mut Doc, storey: &str) -> Option<&'a buildos_world::building::Enclosed> {
    let now = (doc.geometry, doc.draw.edits);
    if !doc.draw.enclosed.as_ref().is_some_and(|(geometry, edits, of, _)| (*geometry, *edits) == now && of == storey) {
        let enclosed = buildos_world::building::enclosed(&mut doc.job, storey).ok();
        doc.draw.enclosed = Some((now.0, now.1, storey.to_string(), enclosed));
    }
    doc.draw.enclosed.as_ref().and_then(|e| e.3.as_ref())
}

/// The side a wall's face is on, as a builder says it, for a wall from `a` to `b` with its body to the left of that way or to
/// its right.
fn face_side(a: [f64; 2], b: [f64; 2], body_left: bool) -> String {
    let d = [b[0] - a[0], b[1] - a[1]];
    let out = if body_left { [d[1], -d[0]] } else { [-d[1], d[0]] };
    let eighth = (out[1].atan2(out[0]) / std::f64::consts::FRAC_PI_4).round() as i32;
    let side = ["east", "northeast", "north", "northwest", "west", "southwest", "south", "southeast"][eighth.rem_euclid(8) as usize];
    format!("Face on the {side} side")
}

/// The wall the Wall tool would draw to `at`: by which line, which side its face is on, its two faces and its length. The faces
/// are the same arithmetic's that lays the wall (`plans::by_face_or_line`).
pub fn wall_ahead(doc: &mut Doc, at: [f64; 2]) -> Ahead {
    let Some(storey) = doc.show.storey.clone() else { return Ahead::default() };
    let from = if doc.draw.picked_on.as_deref() == Some(storey.as_str()) { doc.draw.picked.last().copied() } else { None };
    let mut ahead = Ahead { by_face: by_face_there(doc, &storey, from, at), inside: inside_there(doc, &storey, from, at), ..Ahead::default() };
    let thick = doc.draw.settings.get(Tool::Wall.name()).and_then(|s| s.first()).and_then(|t| units::parse_length(t.trim()).ok()).and_then(|(len, unit)| len.feet(unit).ok());
    let (Some(a), Some(thick)) = (from.filter(|a| !near(*a, at, 1e-6)), thick) else { return ahead };
    let line = [a, at];
    let long = |l: &[[f64; 2]; 2]| (l[1][0] - l[0][0]).hypot(l[1][1] - l[0][1]);
    let on = |faces: &[crate::plans::SheetFace], thickness: f64, flip: bool, left: Option<bool>| crate::plans::by_face_or_line(&line, false, faces, thickness, flip, left);
    if !ahead.by_face {
        ahead.faces = [true, false].iter().filter_map(|left| on(&[], thick, false, Some(*left)).lines.first().copied()).collect();
        ahead.length = Some(long(&line));
        return ahead;
    }
    let sheet = crate::plans::under(doc, &storey, at);
    let scan = sheet.as_ref().is_some_and(crate::plans::is_scan);
    let run = doc.draw.faced.as_ref().filter(|r| r.storey == storey && !r.centre && !r.closed && r.clicks.last().is_some_and(|l| near(*l, a, 1e-6)));
    let begun = doc.draw.body_left.unwrap_or(true);
    let (mut flipped, mut left) = run.map_or((false, begun), |r| (r.flipped, r.open_left));
    // The wall that closes the run lies inside the line clicked, as the whole run then does.
    if let Some(r) = run.filter(|r| closes(r, at) && by_the_line_clicked(r)) {
        (flipped, left) = (false, inside_is_left(&r.clicks).unwrap_or(left));
    }
    let path = run.map(|r| r.drawing.clone()).or(sheet.map(|l| l.path)).unwrap_or_default();
    let faces: Vec<crate::plans::SheetFace> = doc.draw.sheets.iter().find(|f| f.path == path).map(|f| f.faces.clone()).unwrap_or_default();
    let by_line = !scan && !(doc.draw.face_choice == Some(true) && !faces.is_empty());
    let of = |thickness: f64| on(&faces, thickness, flipped, by_line.then_some(left));
    let (face, wall) = (of(0.0), of(thick));
    match wall.body_left.first() {
        // The far face is where the center line of a wall twice as thick would be.
        Some(Some(body)) => {
            ahead.side = Some(face_side(a, at, *body));
            ahead.faces = face.lines.iter().chain(&of(thick * 2.0).lines).copied().collect();
            ahead.length = face.lines.first().map(long);
        }
        _ => {
            let middle = wall.lines.first().copied().unwrap_or(line);
            ahead.faces = [true, false].iter().filter_map(|left| crate::plans::by_face_or_line(&middle, false, &[], thick, false, Some(*left)).lines.first().copied()).collect();
            ahead.length = Some(long(&middle));
        }
    }
    ahead
}

/// Whether a click at `b` closes the run: it is on the first corner clicked, or on the first wall's own end.
fn closes(run: &Faced, b: [f64; 2]) -> bool {
    run.clicks.len() >= 3 && (near(b, run.clicks[0], CLOSES_FT) || run.lines.first().is_some_and(|l| near(b, l[0], 0.02)))
}

/// Whether every wall of the run is laid by the line clicked itself, no plan's or scan's line being under it.
fn by_the_line_clicked(run: &Faced) -> bool {
    !run.seen.is_empty() && run.seen.iter().all(|s| *s == crate::plans::Seen::Line)
}

/// Whether the area a closed run encloses is to the left of the way it was clicked.
fn inside_is_left(clicks: &[[f64; 2]]) -> Option<bool> {
    ed::carry::outside_is_left(clicks).ok().map(|out| !out)
}

/// What the window enters is Assumed, and says where it came from: the window itself, or
/// the drawing it was traced from.
fn how(source: &str) -> ed::Entered<'_> {
    ed::Entered { status: Status::Assumed, source }
}

/// A tool's settings, checked as far as they can be without the job: each length is a
/// length, a size is three numbers. Where one will not do, which one and why.
fn checked(tool: Tool, values: &[String]) -> Result<Vec<String>, (usize, String)> {
    let mut parts: Vec<String> = values.iter().map(|s| s.trim().to_string()).collect();
    parts.resize(tool.takes(), String::new());
    if let Some(i) = parts.iter().position(String::is_empty) {
        return Err((i, format!("{} is needed, like {}", tool.fields()[i].0, tool.fields()[i].1)));
    }
    // A size is more than nothing; a height above the floor or a sill can be nothing.
    let length = |i: usize, zero_ok: bool| -> Result<(), (usize, String)> {
        let s = &parts[i];
        let feet = units::parse_length(s).and_then(|(len, unit)| len.feet(unit)).map_err(|why| (i, why))?;
        match feet {
            f if f < 0.0 => Err((i, format!("{s:?} is less than nothing"))),
            f if f == 0.0 && !zero_ok => Err((i, format!("{s:?} is nothing: a size is more than that"))),
            _ => Ok(()),
        }
    };
    match tool {
        Tool::Wall => {
            length(0, false)?;
            length(1, false)?;
            // A length typed where the thickness goes was taken, and a wall 20 ft
            // thick was drawn without a word (J24B-48). Nothing built in a house is
            // 4 ft thick; a wall that is can be made at the command line.
            let thick = units::parse_length(&parts[0]).and_then(|(len, unit)| len.feet(unit)).unwrap_or(0.0);
            if thick > 4.0 {
                return Err((0, format!("{:?} is not a wall's thickness: that is written like 6 in. A wall's length is typed after its first corner is clicked", parts[0])));
            }
        }
        Tool::Door | Tool::Window => {
            length(0, false)?;
            length(1, false)?;
            length(2, true)?;
        }
        Tool::Run(kind) => {
            length(0, false)?;
            length(1, true)?;
            // The system is one a run of this kind goes on.
            let goes_on = buildos_world::building::run_goes_on(kind);
            match goes_on.iter().find(|c| c.eq_ignore_ascii_case(&parts[2])) {
                Some(class) => parts[2] = class.to_string(),
                None => return Err((2, format!("{:?} is not a system a {} goes on. There are: {}", parts[2], tool.name().to_lowercase(), goes_on.join(", ")))),
            }
        }
        Tool::Thing(_) => {
            size(&parts[1]).map_err(|why| (1, why))?;
            length(2, true)?;
        }
        Tool::Floor => length(0, false)?,
        Tool::Roof => {
            units::parse_pitch(&parts[0]).map_err(|why| (0, why))?;
            length(1, true)?;
            length(2, true)?;
        }
        Tool::Room | Tool::RoomLine | Tool::Cabinets | Tool::Move | Tool::Fitting | Tool::Join | Tool::Scale | Tool::LineUp => {}
    }
    Ok(parts)
}

/// "2 x 1.5 x 3": along, across and up, in feet.
fn size(text: &str) -> Result<[f64; 3], String> {
    // "2 x 1.5 x 3", and "2 by 1.5 by 3" as it is said.
    let not_a_size = || format!("\"{}\" is not a size; write it along x across x up in feet, like 2 x 1.5 x 3", text.trim());
    let spelled = text.to_lowercase().replace(" by ", " x ");
    let numbers: Vec<f64> = spelled.split(['x', '\u{00D7}']).map(|s| units::parse_number(s.trim())).collect::<Result<_, _>>().map_err(|_| not_a_size())?;
    match numbers.as_slice() {
        [a, b, c] if *a > 0.0 && *b > 0.0 && *c > 0.0 => Ok([*a, *b, *c]),
        _ => Err(not_a_size()),
    }
}

/// Why something could not be done, as the screen says it: what, and why.
/// What the things just drawn are priced as by their type or their kind, one line for each rule (call 374 point 5; the model's
/// `editing::drawn_said`), to follow what the tool says. Nothing where no rule is said.
fn priced_said(doc: &mut Doc, made: &[String]) -> String {
    ed::drawn_said(&mut doc.job, made).into_iter().map(|said| format!("\n  {said}")).collect()
}

/// A thing's allowance as it is kept (call 574, contract 545N point 6): its rate with its unit and what it comes to, "$28.00/SF,
/// ~$5,166.00"; for a thing set down, "$1,200.00 each". None where it has none, or no unit to say.
pub fn allowance_said(job: &mut buildos_world::Job, on: &str) -> Option<String> {
    use buildos_world::view;
    let its = view::pricing(job).elements.into_iter().find(|e| e.path == on)?;
    let rate = its.rate.as_ref()?;
    let x = rate.value?;
    if its.kind.allowance_by().is_some_and(|by| by.0.is_none()) {
        return Some(format!("{} each", view::money(x)));
    }
    let unit = rate.unit.trim_start_matches("$/");
    if unit.is_empty() {
        return None;
    }
    let comes = its.allowance.as_ref().and_then(|a| a.value.map(|v| format!(", {}", view::marked(v, a.status)))).unwrap_or_default();
    Some(format!("${}/{unit}{comes}", view::rate(x)))
}

/// A unit cost typed on a line, tried and taken back: why it is held, where it is far from the one it replaces (call 571: the
/// command line's test and its words, contract 543L point 6). None where it is not far, where there is none to set it against,
/// and where it is refused: a refusal is said where it is set.
pub fn far_typed(job: &mut buildos_world::Job, on: &str, line: Option<&str>, typed: &str) -> Option<String> {
    use buildos_world::{line_changed, view};
    let was = line_changed::price_on(&view::estimate(job), on, line);
    let mut held = None;
    let _ = ed::all_or_nothing(job, |job| {
        job.set_on_line_priced(on, "unit_cost", line, Some(typed), Status::Assumed, crate::model::PRICED)?;
        job.derive();
        let now = line_changed::price_on(&view::estimate(job), on, line);
        // The open field names the line; the message is the figure and what it is far from, so that it fits its one line.
        held = line_changed::far_said("", now.as_ref().map(|p| (p.0, p.1.as_str())), was.as_ref().map(|p| (p.0, p.1.as_str()))).map(|s| s.trim_start_matches(": ").to_string());
        Err::<(), String>("tried".into())
    });
    held
}

pub fn cant(doc: &mut Doc, what: &str, why: impl std::fmt::Display) {
    // The model names the two things it found one over the other as "the new wall: lies along wall 1 ..."; the
    // colon is not a builder's (call 193, F).
    let why = why.to_string().replace(": lies along ", " lies along ");
    doc.say(Tone::Refused, refusal(what, &why));
}

/// A refusal in one line, its reason behind More where the line does not hold it (contract 490S point 3). One that fits is said as it is.
/// Else the line has as much of the reason as says one whole thing by itself, up to a place where the reason goes on to another; and where
/// there is none, only what could not be done. The reason is then whole on the line after.
fn refusal(what: &str, why: &str) -> String {
    use crate::panels::{said_split, SAID_HOLDS};
    let fits = |s: &str| said_split(s).0.chars().count() <= SAID_HOLDS;
    let whole = format!("Can't {what}: {why}");
    if fits(&whole) {
        return whole;
    }
    // The thing named in what was tried is "it" in the reason: "Can't move wall 2: it would run into wall 4."
    let named = what.split_once(' ').map(|(_, n)| n).filter(|n| !n.is_empty() && !n.starts_with("the "));
    let short = match named.and_then(|n| why.strip_prefix(n)).filter(|r| r.starts_with(' ')) {
        Some(rest) => format!("it{rest}"),
        None => why.to_string(),
    };
    let heads = [", a wall it does not meet", "; ", ": ", ". "]
        .iter()
        .flat_map(|mark| short.match_indices(mark).map(|(at, _)| &short[..at]))
        // Never inside a name in quotes or a figure in brackets, and never a word or two.
        .filter(|part| part.matches('"').count() % 2 == 0 && part.matches('(').count() == part.matches(')').count() && part.split_whitespace().count() >= 4)
        .map(|part| format!("Can't {what}: {part}."))
        .collect::<Vec<_>>();
    // The longest that fits; else the shortest, which long names make go on to a second line, whole (contract 473M point 3).
    let head = heads.iter().filter(|h| fits(h)).max_by_key(|h| h.len()).or(heads.iter().min_by_key(|h| h.len())).cloned().unwrap_or_else(|| format!("Can't {what}."));
    format!("{head}\n{}", crate::theme::capital(why))
}

/// Each room's name and floor area, as the job works it out now (a room is said by its
/// name; the figure is the model's).
fn room_areas(job: &mut buildos_world::Job) -> Vec<(String, String, Option<f64>, Option<f64>)> {
    let order = job.order.clone();
    order
        .iter()
        .filter_map(|e| {
            if job.world.get::<Kind>(*e) != Some(&Kind::Room) {
                return None;
            }
            let node = job.world.get::<buildos_world::Node>(*e)?;
            let measures = job.world.get::<buildos_world::components::Measure>(*e);
            let area = measures.and_then(|m| m.0.get("floor_area")).and_then(|d| d.value);
            let receptacles = measures.and_then(|m| m.0.get("receptacles")).and_then(|d| d.value);
            Some((node.path.clone(), node.name.clone(), area, receptacles))
        })
        .collect()
}

/// Mark the selected thing as the work leaves it: existing, to demolish, new (call 149).
/// What `editing::mark` says is what the window says. A thing that carries cost lines is
/// refused until the estimator says what is to become of them: `marking` holds the
/// question, and the row's two buttons answer it. A step to undo, like any other.
pub fn mark_work(doc: &mut Doc, status: buildos_world::WorkStatus, lines: ed::ItsLines) {
    let Some(sel) = doc.selected.clone() else {
        return cant(doc, "mark it", "nothing is selected");
    };
    let how = ed::Entered { status: Status::Assumed, source: SOURCE };
    let rooms_before = room_areas(&mut doc.job);
    // Everything that is selected is marked, in one step (call 169).
    let all = doc.all_selected();
    match ed::mark(&mut doc.job, &all, status, lines, how) {
        Ok(mut said) => {
            if all.len() > 1 {
                said.insert(0, format!("Marked {}: {}.", buildos_world::view::so_many(all.len(), "thing"), status.said()));
            }
            doc.marking = None;
            doc.job.derive();
            // A room that the mark changes says so (call 161): what comes down opens the
            // room it parted, and what stays is a wall again.
            for (path, name, was, was_outlets) in rooms_before {
                let Some((_, _, now, now_outlets)) = room_areas(&mut doc.job).into_iter().find(|r| r.0 == path) else { continue };
                let num = buildos_world::view::num;
                let area_moved = matches!((was, now), (Some(a), Some(b)) if (a - b).abs() > 1e-6);
                let outlets_moved = matches!((was_outlets, now_outlets), (Some(a), Some(b)) if (a - b).abs() > 1e-6);
                // What a mark changes in a room is said with its area: the receptacles
                // the walls need are worked from the same walls (call 169).
                match (area_moved, outlets_moved, was, now, was_outlets, now_outlets) {
                    (true, true, Some(was), Some(now), Some(wo), Some(no)) => said.push(format!("{name} is now {} SF (was {}), and needs {} receptacles (was {})", buildos_world::view::figure(now, 2), buildos_world::view::figure(was, 2), num(no), num(wo))),
                    (true, false, Some(was), Some(now), ..) => said.push(format!("{name} is now {} SF (was {})", buildos_world::view::figure(now, 2), buildos_world::view::figure(was, 2))),
                    (false, true, _, Some(now), Some(wo), Some(no)) => said.push(format!("{name} is still {} SF, and needs {} receptacles (was {})", buildos_world::view::figure(now, 2), num(no), num(wo))),
                    _ => {}
                }
            }
            doc.edit(match status { buildos_world::WorkStatus::Existing => "marked existing", buildos_world::WorkStatus::Demolish => "marked to demolish", _ => "marked new work" });
            doc.say(Tone::Done, said.join("\n"));
            doc.redraw();
        }
        Err(why) => {
            // The model's sentence ends by telling a command line what to type; on the
            // window it is the two buttons that answer.
            match why.split_once(". Say which:") {
                Some((carries, _)) if matches!(lines, ed::ItsLines::Ask) => {
                    doc.marking = Some((sel, status));
                    doc.say(Tone::Ask, format!("{carries}. Say which: Take its lines off, or Keep its lines priced, as work done to it (paint, a patch, taking it down)."));
                    doc.touch();
                }
                _ => cant(doc, "mark it", why),
            }
        }
    }
}

/// Take a tool in hand. It goes to the plan and to a storey by itself: with the whole
/// building on show, the level last worked on is the one drawn on. With its settings not yet
/// said, it asks for them first.
pub fn start(doc: &mut Doc, tool: Tool) {
    begin(doc, tool, true)
}

/// `ask`: show the tool's sizes to be typed over before it is taken in hand (call 64).
/// Not asked again when they have just been typed.
fn begin(doc: &mut Doc, tool: Tool, ask: bool) {
    // On the bench (call 195) nothing is drawn: no tool is taken in hand, by a button or by a key.
    if doc.bench.is_some() {
        cant(doc, &format!("take the {} in hand", tool.name().to_lowercase()), "an item is being edited. Esc first");
        doc.touch();
        return;
    }
    // A menu or a flyout is put away by taking a tool; the group the tool is in shows it as the last used.
    doc.glass.menu = None;
    if crate::clusters::ITEMS.contains(&tool) {
        doc.glass.last_items = Some(tool);
    }
    if crate::clusters::SYSTEMS.contains(&tool) {
        doc.glass.last_systems = Some(tool);
    }
    // A tool taken in hand again starts afresh: "Other side" is for the walls just laid, not for an older run.
    doc.draw.faced = None;
    doc.draw.ahead = None;
    doc.draw.picked.clear();
    doc.draw.tool = None;
    // The card's pick is kept, as its sizes are (call 380): only its list is put away.
    doc.draw.pricing_open = false;
    doc.draw.door_over = None;
    doc.draw.door_ahead = None;
    doc.draw.door_flips = [false; 2];
    doc.draw.wall_picked = false;
    doc.letting_go(Some(Entry::Settings(tool)));
    if doc.entry.take().is_some() {
        doc.form.clear();
        doc.measuring = None;
    }
    if doc.show.storey.is_none() {
        // The level last worked on; else the lowest that is not below the ground, and a foundation only where there is nothing over it
        // (contract 490S point 1).
        let last = doc.glass.last_level.clone().filter(|l| doc.job.find(l).is_some());
        let goes_to = last.or_else(|| {
            let levels = buildos_world::building::storey_totals(&mut doc.job);
            levels.into_iter().min_by(|a, b| crate::panels::below_ground(a).cmp(&crate::panels::below_ground(b)).then(a.elevation.unwrap_or(f64::MAX).total_cmp(&b.elevation.unwrap_or(f64::MAX)))).map(|s| s.path)
        });
        match goes_to {
            Some(path) => {
                doc.show.storey = Some(path);
                // What was picked in the view of the whole house is let go for a tool that draws a new thing: its panel stood beside the
                // new one's card (docs/VISUAL.md G1). It went before only because the plan was the foundation's, where it is not drawn.
                if Tool::BUILDING.contains(&tool) {
                    doc.selected = None;
                    doc.together.clear();
                }
            }
            None => {
                // Nothing to draw on yet: the first thing a job needs is asked for.
                doc.open_form(Entry::Storey, vec![String::new(); 3], 0);
                doc.say(Tone::Done, "Add a level to draw on first: its name, floor elevation, and floor-to-floor.");
                doc.redraw();
                return;
            }
        }
    }
    if !doc.plan || doc.walk {
        doc.go = Some((true, false));
    }
    let has_drawing = doc.show.storey.clone().is_some_and(|s| crate::plans::laid(&mut doc.job).iter().any(|l| l.storey == s));
    if tool == Tool::Move && doc.selected.is_none() {
        cant(doc, "move", "nothing is selected. Click what is to be moved first.");
    } else if matches!(tool, Tool::Scale | Tool::LineUp) && !has_drawing {
        cant(doc, if tool == Tool::Scale { "set a scale" } else { "align" }, "this level has no drawing. Add one first.");
    } else if tool.takes() > 0 && (ask || !doc.draw.settings.contains_key(tool.name())) {
        // What it will place, to be read and typed over: the last sizes typed for it,
        // or, for a door, the height and sill a residential door has.
        // A wall's height is offered as the floor-to-floor of the level it is drawn
        // on: a figure the job holds, to accept or type over (call 86).
        let level_height = doc.show.storey.clone().and_then(|s| doc.job.find(&s)).and_then(|e| doc.job.world.get::<buildos_world::Level>(e)).and_then(|l| l.height.value.as_ref().map(|v| units::show_length(v, &l.height.unit)));
        // And its thickness as that of the wall drawn last, where the job has walls:
        // a job opened again offered an empty field though every wall in it was 6 in.
        let wall_thickness = {
            let w = &doc.job.world;
            let last = doc.job.order.iter().rev().find_map(|e| w.get::<buildos_world::Wall>(*e).and_then(|wall| wall.type_name.value.clone()));
            last.and_then(|t| doc.job.find(&t)).and_then(|e| doc.job.world.get::<buildos_world::WallType>(e)).filter(|t| !t.footing).and_then(|t| t.thickness.value.as_ref().map(|v| units::show_length(v, &t.thickness.unit)))
        };
        // And a floor's thickness as that of the floor drawn last: a job opened again offered an empty field, so its card had
        // no size to read and said Not priced though its floor was priced (call 442, point 5).
        let floor_thickness = {
            let w = &doc.job.world;
            let last = doc.job.order.iter().rev().find_map(|e| w.get::<buildos_world::Floor>(*e).and_then(|f| f.type_name.value.clone()));
            last.and_then(|t| doc.job.find(&t)).and_then(|e| doc.job.world.get::<buildos_world::FloorType>(e)).and_then(|t| t.thickness.value.as_ref().map(|v| units::show_length(v, &t.thickness.unit)))
        };
        // And a door or a window as the one placed last in the job: a job opened
        // again offered a door's height and sill and no width, though a 3 ft door
        // had been placed the day before (J24A-3).
        let last_opening: Option<Vec<String>> = match tool {
            Tool::Door | Tool::Window => {
                let category = if tool == Tool::Door { Kind::Door } else { Kind::Window };
                let placed: Vec<(String, String)> = doc.job.order.iter().rev().filter_map(|e| {
                    let o = doc.job.world.get::<buildos_world::Opening>(*e)?;
                    Some((o.type_name.value.clone()?, units::feet_as_ft_in(o.sill.feet()?, 8)))
                }).collect();
                placed.into_iter().find_map(|(of, sill)| {
                    let t = doc.job.find(&of).and_then(|t| doc.job.world.get::<buildos_world::OpeningType>(t))?;
                    if t.category != category {
                        return None;
                    }
                    // In feet and inches to the eighth, as a tape reads: a 6 ft 8 in
                    // door kept in decimal feet was offered as "6.67 ft" (J25B-28).
                    Some(vec![units::feet_as_ft_in(t.width.feet()?, 8), units::feet_as_ft_in(t.height.feet()?, 8), sill])
                })
            }
            _ => None,
        };
        let shown = doc.draw.settings.get(tool.name()).cloned().unwrap_or_else(|| match tool {
            Tool::Door | Tool::Window if last_opening.is_some() => last_opening.clone().unwrap_or_default(),
            Tool::Door => vec![String::new(), "6' 8\"".to_string(), "0 ft".to_string()],
            Tool::Wall => vec![wall_thickness.unwrap_or_default(), level_height.unwrap_or_default()],
            Tool::Floor => vec![floor_thickness.unwrap_or_default()],
            Tool::Roof => vec![String::new(), String::new(), OVERHANG_START.to_string()],
            _ => vec![String::new(); tool.takes()],
        });
        let again = doc.draw.settings.contains_key(tool.name());
        doc.open_form(Entry::Settings(tool), shown, 0);
        doc.say(Tone::Done, if again { format!("{}: this is what it will place. Type over anything to change it. Enter, then click on the plan.", tool.name()) } else { format!("{}: type each value, Tab to the next. Enter, then click on the plan.", tool.name()) });
        doc.hint_only = true;
    } else {
        doc.draw.tool = Some(tool);
        doc.say(Tone::Done, format!("{} in hand.", tool.name()));
        doc.hint_only = true;
    }
    doc.redraw();
}

/// The settings typed for a tool: kept, shown, and the tool taken in hand. Where one of
/// them will not do, its field stays open to be put right.
pub fn settings_entered(doc: &mut Doc, tool: Tool, values: &[String]) {
    match checked(tool, values) {
        Ok(parts) => {
            doc.draw.settings.insert(tool.name(), parts);
            begin(doc, tool, false);
        }
        Err((at, why)) => {
            doc.reopen_form(Entry::Settings(tool), values.to_vec(), at);
            cant(doc, &format!("use that {}", tool.fields()[at].0.to_lowercase()), why);
        }
    }
    doc.touch();
}

/// A new item for the job's library, typed in the window: what it is called, what kind
/// of thing it is, and its width, depth and height. Its sizes are Assumed, as typed
/// here and not yet checked against its maker's sheet; its maker and model are not
/// chosen; its trade is said on its panel.
pub fn new_item(doc: &mut Doc, values: &[String]) {
    use buildos_world::units;
    use buildos_world::value::Val;
    const TYPED: &str = ed::ITEM_SIZE_TYPED;
    let parts: Vec<&str> = values.iter().map(|s| s.trim()).collect();
    let made = (|| -> Result<(String, String), String> {
        let [name, kind, width, depth, height] = parts.as_slice() else { return Err("an item takes a name, a kind, and its width, depth and height".to_string()) };
        let category = match kind.to_lowercase().as_str() {
            "equipment" => Kind::Equipment,
            "fixture" => Kind::Fixture,
            "furnishing" | "furniture" => Kind::Furnishing,
            other => return Err(format!("{other:?} is not a kind of item: an item is equipment, a fixture or a furnishing")),
        };
        let size = |what: &str, typed: &str| -> Result<Val<units::Len>, String> {
            let (len, unit) = units::parse_length(typed).map_err(|why| format!("its {what}: {why}"))?;
            Ok(Val { value: Some(len), unit: unit.to_string(), status: Status::Assumed, source: TYPED.to_string() })
        };
        let not_chosen = || Val::<String>::unknown("", "not chosen");
        let item = buildos_world::Item { category, maker: not_chosen(), model: not_chosen(), width: size("width", width)?, depth: size("depth", depth)?, height: size("height", height)?, weight: None, sheet: String::new(), division: None, form: None, priced_as: None };
        let path = ed::item(&mut doc.job, name, item)?;
        Ok((path, name.to_string()))
    })();
    match made {
        Ok((path, name)) => {
            doc.job.derive();
            doc.edit("made an item");
            doc.selected = Some(path);
            doc.say(Tone::Done, format!("Added the item {name:?}. Its sizes are Assumed, as typed, until they are checked against its spec sheet. No trade yet: pick it under Trade. It is in the Catalog: click it, then click to place."));
        }
        Err(why) => {
            let at = (0..values.len()).rev().find(|&i| !values[i].trim().is_empty() && why.contains(&format!("{:?}", values[i].trim()))).or_else(|| values.iter().position(|v| v.trim().is_empty())).unwrap_or(0);
            doc.reopen_form(Entry::NewItem, values.to_vec(), at);
            cant(doc, "add the item", why);
        }
    }
    doc.redraw();
}

/// The item that is open, called something else.
pub fn rename_item(doc: &mut Doc, typed: &str) {
    let Some(path) = doc.selected.clone() else { return cant(doc, "rename it", "no item is open") };
    match ed::rename_item(&mut doc.job, &path, typed) {
        Ok(placed) => {
            doc.job.derive();
            doc.edit("renamed an item");
            let also = match placed {
                0 => String::new(),
                1 => " The one placed is called that too.".to_string(),
                n => format!(" The {n} placed are called that too."),
            };
            doc.say(Tone::Done, format!("The item is now called {:?}.{also}", typed.trim()));
        }
        Err(why) => {
            cant(doc, "rename it", why);
            doc.open(Entry::RenameItem, typed.trim());
            doc.fresh = true;
        }
    }
    doc.redraw();
}

/// The builder's name typed on the job's menu (call 505); nothing typed takes it away.
pub fn builder_named(doc: &mut Doc, typed: &str) {
    let name = Some(typed.trim()).filter(|n| !n.is_empty());
    match doc.job.set_builder(name) {
        Ok(was) if was.as_deref() == name => {}
        Ok(_) => {
            doc.edit("changed the builder");
            doc.say(Tone::Done, name.map_or_else(|| "No builder said.".to_string(), |n| format!("Builder: {n}.")));
        }
        Err(why) => {
            cant(doc, "use that name", why);
            doc.open(Entry::Builder, typed.trim());
            doc.fresh = true;
        }
    }
    doc.redraw();
}

/// The block the bench has picked (from 1) in the shape of the item on the bench, kept inside the shape it is: after a block is
/// taken away or an undo, a number past the last is the last.
pub fn picked_block(doc: &Doc, blocks: usize) -> Option<usize> {
    doc.shape_block.map(|n| n.min(blocks)).filter(|n| *n >= 1)
}

/// A value of a block of the job's own shape, typed on the bench: one of the six figures, its form (box or round), what it is
/// made of, or when it is there. The model makes the change (`editing::shape_block_set`), checks the shape as it will be and
/// refuses with the row, the size and the reason; a starter shape is refused in the model's own words. A refusal leaves the
/// shape as it was and the field open on what was typed, to be put right.
pub fn shape_typed(doc: &mut Doc, typed: &str) {
    use buildos_world::building::forms::Made;
    let Some((shape, block, what)) = doc.shaping.take() else { return cant(doc, "change the block", "no block is picked") };
    let text = typed.trim();
    let set = match what {
        0..=5 => Ok(ed::BlockSet::Figure(what, text.to_string())),
        6 => match text.to_ascii_lowercase().as_str() {
            "box" => Ok(ed::BlockSet::Round(false)),
            "round" => Ok(ed::BlockSet::Round(true)),
            _ => Err(format!("{text:?} is not a form a block can have: it is a box or a round")),
        },
        7 => Made::named(text).map(ed::BlockSet::Made).ok_or_else(|| format!("{text:?} is not something a block is made of: it is {}", Made::ALL.map(Made::word).join(", "))),
        _ => Ok(ed::BlockSet::When(match text.to_ascii_lowercase().as_str() {
            "" | "none" | "always" => None,
            _ => Some(text.to_string()),
        })),
    };
    match set.and_then(|set| ed::shape_block_set(&mut doc.job, &shape, block, set)) {
        Ok(done) => {
            doc.edit("changed a shape");
            doc.say(Tone::Done, done.said());
        }
        Err(why) => {
            cant(doc, "change that block", why);
            doc.open(Entry::ShapeBlock, text);
            doc.shaping = Some((shape, block, what));
            doc.fresh = true;
        }
    }
    doc.redraw();
}

/// "Keep as a new shape": the shape the item on the bench is drawn as, copied into the job under the name typed, and the item
/// drawn as the copy (`editing::keep_shape_as`). A name taken is refused in the model's words and the field stays open.
pub fn keep_shape(doc: &mut Doc, typed: &str) {
    let Some(path) = doc.bench.as_ref().map(|b| b.item.clone()).or_else(|| doc.selected.clone()) else { return cant(doc, "keep the shape", "no item is open") };
    match ed::keep_shape_as(&mut doc.job, &path, typed) {
        Ok(done) => {
            doc.edit("kept a shape");
            doc.say(Tone::Done, done.said());
        }
        Err(why) => {
            cant(doc, "keep the shape", why);
            doc.open(Entry::KeepShape, typed.trim());
            doc.fresh = true;
        }
    }
    doc.redraw();
}

/// "Add block" on the job's own shape: a box the item's whole size, picked.
pub fn shape_add(doc: &mut Doc, shape: &str) {
    match ed::shape_block_add(&mut doc.job, shape, None) {
        Ok(done) => {
            doc.edit("added a block");
            doc.shape_block = done.block;
            doc.say(Tone::Done, done.said());
        }
        Err(why) => cant(doc, "add a block", why),
    }
    doc.redraw();
}

/// "Take block away": the picked block of the job's own shape.
pub fn shape_take(doc: &mut Doc, shape: &str, block: usize) {
    match ed::shape_block_take(&mut doc.job, shape, block) {
        Ok(done) => {
            doc.edit("took a block away");
            doc.shape_block = Some(block.min(done.blocks)).filter(|n| *n >= 1);
            doc.say(Tone::Done, done.said());
        }
        Err(why) => cant(doc, "take the block away", why),
    }
    doc.redraw();
}

/// A new storey typed as "name, elevation, height". It becomes the storey drawn on.
pub fn new_storey(doc: &mut Doc, values: &[String]) {
    let parts: Vec<&str> = values.iter().map(|s| s.trim()).collect();
    let made = match parts.as_slice() {
        [name, elevation, height] if !name.is_empty() => ed::storey(&mut doc.job, name, elevation, height, how(SOURCE)),
        _ => Err("a level takes a name, the elevation of its floor, and floor-to-floor, like Ground, 0 ft, 9 ft".to_string()),
    };
    match made {
        Ok(path) => {
            doc.show.storey = Some(path.clone());
            doc.edit("added a level");
            doc.say(Tone::Done, format!("Added level {:?}. It is the level drawn on.", parts[0]));
        }
        Err(why) => {
            // The form stays open, to be put right, with the cursor in the field
            // the refusal is about: it went back to the name, and what was typed to
            // put a floor-to-floor right was typed into the name (seen 2026-11-16).
            let at = (0..values.len()).rev().find(|&i| !values[i].trim().is_empty() && why.contains(&format!("{:?}", values[i].trim()))).or_else(|| values.iter().position(|v| v.trim().is_empty())).unwrap_or(0);
            doc.reopen_form(Entry::Storey, values.to_vec(), at);
            cant(doc, "add the level", why);
        }
    }
    doc.redraw();
}

/// A cost line added to what is selected, from the three fields of its form: what it
/// is, what it is priced by (one of the thing's own takeoff figures, or a formula on
/// them), and its cost type. It has no price yet, and says where one is typed. (Judge
/// 22A was stopped here: the window could switch a labor line off and had no way to
/// put one on.)
pub fn new_line(doc: &mut Doc, values: &[String]) {
    let parts: Vec<&str> = values.iter().map(|s| s.trim()).collect();
    let made = match (doc.selected.clone(), parts.as_slice()) {
        (None, _) => Err("nothing is selected. Click what the line is on first".to_string()),
        (Some(on), [what, by, kind]) if !what.is_empty() && !by.is_empty() && !kind.is_empty() => {
            // A measure typed outright ("60 SF": call 159) is the line's quantity, entered on
            // screen: Assumed, and says so, as every typed value does.
            let typed_measure = buildos_world::units::looks_like_measure(by);
            // A takeoff figure is typed as it is read on the panel: "net area".
            let by = if by.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') { by.to_lowercase().replace(' ', "_") } else { by.to_string() };
            // In-house work is by the hour: how fast it goes follows the cost type,
            // "labor at 40 SF/hr".
            let (kind, rate) = match kind.split_once(" at ").or_else(|| kind.split_once(',')) {
                Some((k, r)) => (k.trim(), Some(r.trim()).filter(|r| !r.is_empty())),
                None => (*kind, None),
            };
            buildos_world::Class::parse(kind).and_then(|class| {
                let in_hours = matches!(class, buildos_world::Class::Labor | buildos_world::Class::Fabrication | buildos_world::Class::Supervision);
                match (in_hours, rate) {
                    (true, Some(rate)) if typed_measure => ed::all_or_nothing(&mut doc.job, |job| {
                        if !(rate.contains("/hr") || rate.contains("hr/")) {
                            return Err(format!("{rate:?} is not a production rate; write how fast the work goes, like 40 SF/hr or 0.025 hr/SF"));
                        }
                        job.add_line_measured(&on, what, &by, None, false, Status::Assumed, crate::model::PRICED)?;
                        job.set_on_line(&on, "order", Some(what), Some(rate), Status::Assumed, crate::model::PRICED)?;
                        job.set_class(&on, Some(what), class)
                    }),
                    (false, None) if typed_measure => doc.job.add_line_measured(&on, what, &by, Some(class), false, Status::Assumed, crate::model::PRICED),
                    (true, Some(rate)) => doc.job.add_line_in_hours(&on, what, &by, class, rate, Status::Assumed, crate::model::PRICED),
                    (true, None) => Err(format!("{} is in-house work, priced by the hour: say how fast it goes after the cost type, like {} at 40 SF/hr (or 0.025 hr/SF)", class.title(), class.title().to_lowercase())),
                    (false, Some(_)) => Err(format!("{} is not priced by the hour: leave the rate off, or make it labor", class.title())),
                    (false, None) => doc.job.add_line(&on, what, &by, Some(class), false),
                }
                .map(|()| (on, class))
            })
        }
        _ => Err("a line item takes what it is, what it is priced by, and its cost type, like Siding labor, net area, labor at 40 SF/hr".to_string()),
    };
    match made {
        Ok((on, class)) => {
            doc.job.derive();
            doc.edit("added a line item");
            let typed = if buildos_world::units::looks_like_measure(parts[1]) { format!(" Its quantity, {}, is Assumed: entered on screen, until it is measured.", parts[1]) } else { String::new() };
            doc.say(Tone::Done, format!("Added to {on}: {:?}, {}, with no price yet.{typed} Click its price on the Estimate tab and type it.", parts[0], class.title().to_lowercase()));
        }
        Err(why) => {
            // The form stays open, to be put right.
            doc.reopen_form(Entry::Line, values.to_vec(), values.iter().position(|v| v.trim().is_empty()).unwrap_or(1));
            cant(doc, "add the line item", why);
        }
    }
    doc.redraw();
}

/// One pick with the tool in hand: at a point of the plan, snapped, and the element the
/// snap came from if it came from one.
pub fn pick(doc: &mut Doc, at: [f64; 2], source: Option<String>) {
    let (Some(tool), Some(storey)) = (doc.draw.tool, doc.show.storey.clone()) else { return };
    // A chain begun on one storey does not carry on onto another.
    if doc.draw.picked_on.as_deref() != Some(storey.as_str()) {
        doc.draw.picked.clear();
        doc.draw.picked_on = Some(storey.clone());
    }
    // Over a drawing a thing is traced, and says which drawing. Over one with no scale
    // nothing is traced: the scale comes first.
    // What is drawn on a sheet is traced from it. A thing moved, a fitting put on a
    // joint and a run joined to what it ends at are done in the window, whatever lies
    // under them. Nothing but the scale and the line-up is done on a storey while a
    // drawing under it has no scale.
    let setting_up = matches!(tool, Tool::Scale | Tool::LineUp);
    let traced = match crate::plans::source_for(doc, &storey, at) {
        Ok(_) if setting_up || matches!(tool, Tool::Move | Tool::Fitting | Tool::Join) => SOURCE.to_string(),
        Ok(traced) => traced,
        Err(_) if setting_up => SOURCE.to_string(),
        Err(why) => {
            cant(doc, "draw here", why);
            doc.touch();
            return;
        }
    };
    let traced = traced.as_str();
    let said = doc.draw.settings.get(tool.name()).cloned().unwrap_or_default();
    let mut s: Vec<&str> = said.iter().map(|v| v.trim()).collect();
    s.resize(tool.takes().max(3), "");
    // What the pick made, or why not; and the points still in hand afterwards.
    // Done, with something that has to be seen: said the way a refusal is.
    let mut warned = false;
    let made: Option<Result<String, String>> = match tool {
        Tool::Wall | Tool::Run(_) => {
            // Over a scan's sheet a wall is laid by the scan's face (call 190).
            if tool == Tool::Wall {
                match wall_by_face(doc, &storey, at, &s, traced) {
                    ByFace::NotByFace => {}
                    ByFace::From(said) => {
                        doc.say(Tone::Done, said);
                        doc.touch();
                        return;
                    }
                    ByFace::Off(why) => {
                        // Nothing is laid on a center line under a choice that says Face (contract 452C).
                        doc.draw.face_choice = Some(false);
                        doc.say(Tone::Ask, format!("Face is off: {why}. Click again to lay the wall by its center line."));
                        doc.touch();
                        return;
                    }
                    ByFace::Laid(result) => {
                        match result {
                            Ok(what) => {
                                doc.edit(tool.name());
                                doc.say(Tone::Done, what);
                            }
                            Err(why) => corner_refused(doc, tool, &why),
                        }
                        doc.redraw();
                        return;
                    }
                }
            }
            doc.draw.picked.push(at);
            let [.., a, b] = doc.draw.picked.as_slice() else {
                doc.say(Tone::Done, format!("{}: from here. Click the next point, or type a length.", tool.name()));
                doc.touch();
                return;
            };
            let (picked, mut pts) = ([*a, *b], [*a, *b]);
            if tool == Tool::Wall {
                // The run laid last is this one now, which no plan's face laid.
                doc.draw.faced = None;
                // Set by its centerline because it is inside (call 487): from the middle of a wall to the middle of a wall.
                if doc.draw.face_choice.is_none() {
                    let mut line = [pts];
                    crate::plans::stop_in_the_walls(&mut line, &standing(doc, &storey));
                    pts = line[0];
                }
            }
            let (pick, no_partition) = if tool == Tool::Wall { wall_pick(doc, &storey, picked[0], picked[1], s[0]) } else { (None, "") };
            let result = ed::all_or_nothing(&mut doc.job, |job| match tool {
                Tool::Wall => {
                    let t = wall_type_of(job, pick.as_ref(), s[0])?;
                    ed::walls(job, &storey, &t, &pts, false, ed::Top::Height(s[1]), how(traced))
                }
                Tool::Run(kind) => {
                    let t = ed::segment_type_for(job, kind, s[0], how(SOURCE))?;
                    let system = ed::system_of_class(job, s[2])?;
                    ed::runs(job, &storey, kind, &t, &pts, s[1], Some(&system), how(traced))
                }
                _ => unreachable!("only a wall or a run is drawn point to point"),
            });
            // The next piece starts where this one ended; a refused one leaves its start.
            doc.draw.picked = vec![if result.is_ok() { picked[1] } else { picked[0] }];
            // How long it is, is the model's figure for what was just made, not the
            // window's own distance between the two picks (R21-3).
            if result.is_ok() {
                doc.job.derive();
            }
            Some(result.map(|made| {
                let last = made.last().and_then(|path| doc.job.find(path));
                let long = last.and_then(|e| doc.job.world.get::<buildos_world::Measure>(e)).and_then(|m| m.0.get("plan_length").and_then(|d| d.value));
                let read = last.and_then(|e| outside_said(&doc.job, e));
                let mut said = match long {
                    Some(feet) => format!("Added {}, {}.", made.join(", "), length_echoed(read, feet)),
                    None => format!("Added {}.", made.join(", ")),
                };
                said.push_str(no_partition);
                said.push_str(&priced_said(doc, &made));
                said
            }))
        }
        Tool::Door | Tool::Window => {
            let kind = if tool == Tool::Door { Kind::Door } else { Kind::Window };
            let mut pick = doc.draw.priced.get(tool.name()).cloned();
            if let (Tool::Door, Some(wall)) = (tool, source.as_deref()) {
                // The door the card reads over this wall (contract 452E).
                let goes = door_for(doc, wall);
                if let Some(kept) = card_kept(doc, tool, &said) {
                    let reads = door_of_the_wall(doc, kept.clone(), goes);
                    if reads != kept {
                        pick = Some(reads);
                    }
                }
            }
            Some(match source.filter(|p| doc.job.kind(p) == Some(Kind::Wall)) {
                None => Err(format!("a {} goes in a wall. Click on one.", tool.name().to_lowercase())),
                Some(wall) => {
                    let ahead = if tool == Tool::Door { door_ahead(doc, &wall, at) } else { None };
                    let flips = doc.draw.door_flips;
                    ed::all_or_nothing(&mut doc.job, |job| {
                        let t = match &pick {
                            Some(p) => ed::opening_type_priced(job, kind, s[0], s[1], p.as_deref(), how(SOURCE))?,
                            None => ed::opening_type_for(job, kind, s[0], s[1], how(SOURCE))?,
                        };
                        let made = ed::opening(job, &wall, kind, &t, ed::OnWall::Point(at), s[2], how(traced))?;
                        door_handed(job, &made, ahead, flips)?;
                        Ok(made)
                    })
                    .map(|made| {
                        // What was turned was turned for this door: the next is offered afresh.
                        doc.draw.door_flips = [false; 2];
                        let priced = priced_said(doc, std::slice::from_ref(&made));
                        let hand = if tool == Tool::Door { buildos_world::building::hand::said(&mut doc.job).remove(&made).map(|h| format!(" {h}.")).unwrap_or_default() } else { String::new() };
                        format!("Added {made} in {wall}.{hand}{priced}")
                    })
                }
            })
        }
        Tool::Thing(kind) => Some(size(s[1]).and_then(|size| ed::place(&mut doc.job, &storey, kind, s[0], at, s[2], Some(size), None, how(traced))).map(|made| format!("Added {made}."))),
        Tool::Fitting => Some(ed::fitting(&mut doc.job, &storey, at, None, None, how(traced)).map(|f| {
            let cut: Vec<&str> = f.cut.iter().map(|c| c.0.as_str()).collect();
            format!("Added {}, a {}{}.", f.path, f.kind.title().to_lowercase(), if cut.is_empty() { String::new() } else { format!("; {} cut there", cut.join(", ")) })
        })),
        Tool::Join => Some(ed::connect_at(&mut doc.job, &storey, at, how(traced)).map(|(thing, run, which)| format!("Connected {thing} to {run}, at its connection {which}."))),
        // A floor is the outline the storey's walls enclose: where on the storey the
        // click lands does not matter.
        Tool::Floor => Some({
            let pick = doc.draw.priced.get(tool.name()).cloned();
            ed::all_or_nothing(&mut doc.job, |job| {
                let t = match &pick {
                    Some(p) => ed::floor_type_priced(job, s[0], p.as_deref(), how(SOURCE))?,
                    None => ed::floor_type_for(job, s[0], how(SOURCE))?,
                };
                ed::floor(job, &storey, &t, ed::FloorBy::Walls, how(traced))
            })
            .map(|made| {
                let slab = doc.job.find(&made.path).and_then(|e| doc.job.world.get::<buildos_world::Floor>(e)).is_some_and(|f| f.boundary.source.starts_with(ed::TO_THE_OUTSIDE));
                let mut said = if slab { format!("Added {}, the slab to the outside face of this level's walls.", made.path) } else { format!("Added {}, the floor inside this level's walls.", made.path) };
                for note in &made.notes {
                    warned = true;
                    said.push_str(&format!("\n{note}"));
                }
                said.push_str(&priced_said(doc, std::slice::from_ref(&made.path)));
                said
            })
        }),
        // A room is a point inside it; its name is typed next.
        Tool::Room => {
            doc.draw.picked = vec![at];
            doc.draw.traced = Some(traced.to_string());
            doc.open(Entry::Room, "");
            doc.say(Tone::Done, "Room: type its name, like Kitchen.");
            return;
        }
        // A room line: one end, then the other; the tool stays in hand for the next.
        Tool::RoomLine => {
            doc.draw.picked.push(at);
            let [a, b] = doc.draw.picked.as_slice() else {
                doc.say(Tone::Done, "Room divider: click the other end.");
                doc.touch();
                return;
            };
            let pts = [*a, *b];
            doc.draw.picked.clear();
            Some(ed::room_lines(&mut doc.job, &storey, &pts, how(traced)).map(|made| {
                // A line with an end that meets no wall and no other room line parts
                // nothing yet, and says so (call 169; the model works the ends out).
                let loose = made.iter().any(|m| !buildos_world::building::room_line_unreached(&mut doc.job, m).is_empty());
                if loose {
                    format!("Added {}. It does not run from wall to wall, so it parts nothing yet.", made.join(", "))
                } else {
                    let more: String = ed::room_lines_part_said(&mut doc.job, &made).iter().map(|s| format!(" {s}.")).collect();
                    format!("Added {}. It parts two rooms where no wall stands.{more}", made.join(", "))
                }
            }))
        }
        // A run of cabinet boxes: the click finds the wall's face and the room on that side
        // and where along the wall the run starts; the boxes' codes are typed next.
        Tool::Cabinets => {
            doc.draw.traced = Some(traced.to_string());
            match run_start(doc, &storey, at) {
                Err(why) => cant(doc, "set the run", why),
                Ok((wall, room, from)) => {
                    doc.draw.cabinets = Some((wall.clone(), room.clone()));
                    doc.open_form(Entry::Cabinets, vec![units::feet_as_ft_in(from, 16), String::new()], 1);
                    doc.say(Tone::Done, format!("Cabinets: the run starts where you click, {} along {wall}, in {room}. To change it, type another start in Starts at. Type the boxes, like B18 SB36 B24 (an appliance by its name in square brackets, like [Dishwasher]), then Enter.", units::feet_as_ft_in(from, 16)));
                }
            }
            doc.touch();
            return;
        }
        // A roof's footprint: each corner in turn; a pick on the first corner again, with
        // three or more picked, closes it, and the roof is worked out from it.
        Tool::Roof => {
            let closes = doc.draw.picked.len() >= 3 && doc.draw.picked.first().is_some_and(|first| (first[0] - at[0]).hypot(first[1] - at[1]) < 0.05);
            if !closes {
                if doc.draw.picked.last().is_some_and(|last| (last[0] - at[0]).hypot(last[1] - at[1]) < 0.05) {
                    cant(doc, "add that corner", "it is the one just clicked. Click the next, or the first again to close the outline.");
                } else {
                    doc.draw.picked.push(at);
                    let n = doc.draw.picked.len();
                    doc.say(Tone::Done, format!("Roof: {n} corner{}. Click the next{}.", if n == 1 { "" } else { "s" }, if n >= 3 { ", or the first again to close it" } else { "" }));
                }
                doc.touch();
                return;
            }
            // The corners are let go only when the roof is made: an outline that is
            // refused (a pitch that will not do, an outline that crosses itself) keeps
            // every corner clicked and the tool in hand, to set right and close again
            // (R21-4: the refusal threw them all away).
            let corners = doc.draw.picked.clone();
            let made = roof_over(doc, &corners, [s[0], s[1], s[2]], traced).map_err(|why| format!("{why}. The corners clicked are kept: set it right and click the first corner again, or press Esc to let them go"));
            if made.is_ok() {
                doc.draw.picked.clear();
                doc.draw.tool = None;
                doc.draw.swallow = true;
            }
            Some(made)
        }
        Tool::Scale => {
            doc.draw.picked.push(at);
            if doc.draw.picked.len() < 2 {
                doc.say(Tone::Done, "Scale: from here. Click the other end of the dimension.");
            } else {
                // Both ends are picked: the dimension between them is typed next.
                doc.open(Entry::Distance, "");
                doc.say(Tone::Done, "Scale: type the dimension between the two points.");
            }
            doc.touch();
            return;
        }
        Tool::LineUp => {
            doc.draw.picked.push(at);
            let [a, b] = doc.draw.picked.as_slice() else {
                doc.say(Tone::Done, "Align: click the same point on the plan.");
                doc.touch();
                return;
            };
            let (a, b) = (*a, *b);
            doc.draw.picked.clear();
            doc.draw.tool = None;
            doc.draw.swallow = true;
            Some(match crate::plans::under(doc, &storey, a) {
                None => Err("the first point is not on a drawing".to_string()),
                Some(l) => {
                    let on_page = l.on_page(a);
                    buildos_world::plans::line_up(&mut doc.job, &l.path, on_page, b, ed::Entered { status: Status::Assumed, source: "lined up on screen" }).map(|left| {
                        let mut said = format!("{} is lined up: that place on it is ({}, {}) on the plan", l.name, units::feet_as_ft_in(b[0], 16), units::feet_as_ft_in(b[1], 16));
                        // What was traced over it before is where it was: that has to be seen.
                        if !left.is_empty() {
                            warned = true;
                            said.push_str(&format!(". NOT MOVED: {} traced over it where it lay before; check {} against the sheet", if left.len() == 1 { "1 thing".to_string() } else { format!("{} things", left.len()) }, left.join(", ")));
                        }
                        said
                    })
                }
            })
        }
        Tool::Move => {
            doc.draw.picked.push(at);
            let [a, b] = doc.draw.picked.as_slice() else {
                doc.say(Tone::Done, "Move: from here. Click where it goes.");
                doc.touch();
                return;
            };
            let (east, north) = (b[0] - a[0], b[1] - a[1]);
            doc.draw.picked.clear();
            doc.draw.tool = None;
            doc.draw.swallow = true;
            // Copy it, from the panel for a thing, is this tool with the thing left where it is: the model's own copy, that far away (call 219).
            let copying = std::mem::take(&mut doc.glass.copying);
            Some(match doc.selected.clone() {
                None => Err("nothing is selected".to_string()),
                Some(sel) if copying => ed::copy_by(&mut doc.job, &sel, east, north, how(traced)).map(|copied| {
                    let mut said = copied.said();
                    for left in &copied.left_behind {
                        said.push('\n');
                        said.push_str(left);
                    }
                    said
                }),
                // A wall takes with it what lies on its line (calls 170, 179 B and 180): the
                // walls that meet it, its floor's edge, its footing, the wall above and the
                // roof's edge. What went and what was left is the model's own account of it
                // (call 171, item 1), said in full. One step: one Undo takes all of it back.
                Some(sel) => ed::move_wall(&mut doc.job, &sel, east, north, how(traced), false).map(|moved| {
                    let mut said = format!("Moved {} {}.", moved.names.get(&sel).cloned().unwrap_or_else(|| sel.clone()), ed::way_said(east, north));
                    for line in moved.said() {
                        said.push_str("\n");
                        said.push_str(&line);
                    }
                    said
                }),
            })
        }
    };
    match made {
        Some(Ok(what)) => {
            doc.edit(tool.name());
            doc.say(if warned { Tone::Refused } else { Tone::Done }, what);
        }
        Some(Err(why)) if matches!(tool, Tool::Wall | Tool::Run(_)) && doc.draw.picked.len() == 1 => corner_refused(doc, tool, &why),
        // What is moved is named: "Can't move wall 2: it would run into wall 4." (contract 490S point 3).
        Some(Err(why)) if tool == Tool::Move => {
            let name = doc.selected.as_ref().and_then(|s| doc.job.find(s)).and_then(|e| doc.job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone());
            cant(doc, &name.map_or_else(|| doing(tool), |n| format!("move {n}")), why)
        }
        Some(Err(why)) => cant(doc, &doing(tool), why),
        None => {}
    }
    doc.redraw();
}

/// What a Wall pick came to over a scan, or over a drawn plan with Face chosen.
enum ByFace {
    /// Neither of the two: the wall is laid as it always was.
    NotByFace,
    /// Face is chosen and there is no wall here to lay by: why. Nothing is laid.
    Off(&'static str),
    /// The first point of a wall: what to say.
    From(String),
    /// A wall laid by the scan's face, or why not.
    Laid(Result<String, String>),
}

/// A click this near the first of a run's clicks (in feet) closes the run on it.
const CLOSES_FT: f64 = 0.3;

fn near(a: [f64; 2], b: [f64; 2], within: f64) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) <= within
}

/// The line a wall is on now, in feet.
fn wall_line(job: &mut buildos_world::Job, path: &str) -> Option<[[f64; 2]; 2]> {
    let e = job.find(path)?;
    job.world.get::<buildos_world::Wall>(e)?.line.value
}

fn inches(feet: f64) -> String {
    units::show_length(&units::Len::One((feet * 12.0 * 16.0).round() / 16.0), "in")
}

/// Whether these walls are there on these lines.
fn walls_stand_on(job: &mut buildos_world::Job, walls: &[String], lines: &[[[f64; 2]; 2]]) -> bool {
    walls.len() == lines.len() && walls.iter().zip(lines).all(|(w, l)| wall_line(job, w).is_some_and(|now| near(now[0], l[0], 1e-6) && near(now[1], l[1], 1e-6)))
}

/// Whether the run is still as it was laid: its walls are there on the lines they were laid on.
fn run_stands(job: &mut buildos_world::Job, run: &Faced) -> bool {
    walls_stand_on(job, &run.walls, &run.lines)
}

/// A line as the walls keep it: to the ten thousandth of a foot.
fn tidy_line(l: &[[f64; 2]; 2]) -> [[f64; 2]; 2] {
    let t = |x: f64| (x * 1.0e4).round() / 1.0e4 + 0.0;
    [[t(l[0][0]), t(l[0][1])], [t(l[1][0]), t(l[1][1])]]
}

/// The lines a run's walls take, kept as they are kept.
fn laid_lines(laying: &crate::plans::ByFace) -> Vec<[[f64; 2]; 2]> {
    laying.lines.iter().map(tidy_line).collect()
}

/// A run laid by the faces of its sheet: by the face, its bodies one side or `flipped`, or with `centre` on the center line.
fn laying_of(run: &Faced, faces: &[crate::plans::SheetFace], centre: bool, flipped: bool) -> crate::plans::ByFace {
    let mut laying = crate::plans::by_face_or_line(&run.clicks, run.closed, faces, if centre { 0.0 } else { run.thickness }, flipped, if centre { None } else { line_body(run) });
    if run.plan && !run.closed {
        crate::plans::run_on_to_the_walls(&mut laying.lines, &run.meets);
    }
    laying
}

/// Where the line clicked is the face (call 487), the side the bodies lie on: inside the outline of a closed run, whichever way
/// round it was clicked, and on the side an open one was begun on. A scan's sheet shows its walls' faces: a line off them all
/// is no face there.
fn line_body(run: &Faced) -> Option<bool> {
    if run.scan {
        return None;
    }
    Some(if run.closed { inside_is_left(&run.clicks).unwrap_or(run.open_left) } else { run.open_left })
}

/// The line of each wall's face, where the run is laid by its face: the wall laid with no thickness.
fn face_lines(run: &Faced, faces: &[crate::plans::SheetFace]) -> Vec<[[f64; 2]; 2]> {
    crate::plans::by_face_or_line(&run.clicks, run.closed, faces, 0.0, run.flipped, line_body(run)).lines
}

/// The length each wall of the run is spoken of by: its face's where the line clicked is its face, else its own.
fn said_lengths(job: &mut buildos_world::Job, run: &Faced, faces: &[crate::plans::SheetFace]) -> Vec<f64> {
    let on_face = face_lines(run, faces);
    let mut lengths = run_lengths(job, run);
    for ((long, seen), l) in lengths.iter_mut().zip(&run.seen).zip(&on_face) {
        if *seen == crate::plans::Seen::Line {
            *long = (l[1][0] - l[0][0]).hypot(l[1][1] - l[0][1]);
        }
    }
    lengths
}

/// The length of a wall's outside face, where it is an outside wall and is read there (call 511).
fn outside_said(job: &buildos_world::Job, e: Entity) -> Option<f64> {
    buildos_world::building::wall_read(&job.world, e).filter(|r| r.outside).and_then(|r| r.length.value)
}

/// How long the wall or the run just laid is said to be: `feet` is its own line's, as typed. Where the wall is read at its outside
/// face and that is another length, both are said, the outside first (call 515, point 2).
fn length_echoed(read: Option<f64>, feet: f64) -> String {
    let own = units::feet_as_ft_in(feet, 16);
    match read.map(|r| units::feet_as_ft_in(r, 16)).filter(|r| *r != own) {
        Some(outside) => format!("{outside} on its outside face, {own} on its center line"),
        None => format!("{own} long"),
    }
}

/// The walls that stand on a level, each its line and its thickness.
fn standing(doc: &mut Doc, storey: &str) -> Vec<([[f64; 2]; 2], f64)> {
    snap::scene(&mut doc.job, storey, None).walls.into_iter().map(|(a, b, thick, _)| ([a, b], thick)).collect()
}

/// The sheet a run was laid by, as it is spoken of.
fn sheet_said(plan: bool) -> &'static str {
    if plan { "plan" } else { "scan" }
}

/// The three ways a run can lie: laid by the face with the bodies one side, with them the other, and on the
/// center line. The lines of each, in that order.
fn run_states(run: &Faced, faces: &[crate::plans::SheetFace]) -> Vec<Vec<[[f64; 2]; 2]>> {
    [(false, false), (false, true), (true, false)]
        .into_iter()
        .map(|(centre, flipped)| laid_lines(&laying_of(run, faces, centre, flipped)))
        .collect()
}

/// The faces of the sheet a run was laid by.
fn faces_of(doc: &Doc, run: &Faced) -> Vec<crate::plans::SheetFace> {
    doc.draw.sheets.iter().find(|f| f.path == run.drawing).map(|f| f.faces.clone()).unwrap_or_default()
}

/// Whether the run's walls stand in any of the ways it can be laid (the lines of each kept in `states`):
/// what an Undo of a turn leaves, and what the panel looks at to offer "Other side".
pub fn run_stands_any(snap: &Snapshot, run: &Faced) -> bool {
    let line_of = |path: &str| {
        snap.drawn.iter().find(|p| p.path == path).and_then(|p| match &p.shape {
            buildos_world::building::Shape::Wall { a, b, .. } => Some([*a, *b]),
            _ => None,
        })
    };
    run.states.iter().any(|lines| run.walls.len() == lines.len() && run.walls.iter().zip(lines).all(|(w, l)| line_of(w).is_some_and(|now| near(now[0], l[0], 1e-3) && near(now[1], l[1], 1e-3))))
}

/// A run whose walls stand in another of the ways it can be laid than the way it remembers (an Undo of a
/// turn, or of a change of Centerline and Face, took them back) takes that way up again: it can be turned
/// again (call 193, D).
fn resync(doc: &mut Doc) {
    let Some(mut run) = doc.draw.faced.take() else { return };
    if !run_stands(&mut doc.job, &run) {
        let faces = faces_of(doc, &run);
        for (centre, flipped) in [(false, false), (false, true), (true, false)] {
            if (centre, flipped) == (run.centre, run.flipped) {
                continue;
            }
            let laying = laying_of(&run, &faces, centre, flipped);
            let lines = laid_lines(&laying);
            if walls_stand_on(&mut doc.job, &run.walls, &lines) {
                // The buttons say how the walls lie, where that is not how they were chosen to.
                if run.centre != centre {
                    doc.draw.face_choice = Some(!centre);
                }
                run.centre = centre;
                run.flipped = flipped;
                run.lines = lines;
                run.seen = laying.seen.clone();
                run.body_left = laying.body_left.clone();
                break;
            }
        }
    }
    doc.draw.faced = Some(run);
}

/// How many of a run's walls lay differently, and the most any of them moved: its line sideways, or, where
/// none moved sideways, an end along it, in feet (call 193, B).
pub fn moved_by(before: &[[[f64; 2]; 2]], after: &[[[f64; 2]; 2]]) -> (usize, f64) {
    let (mut count, mut sideways, mut along) = (0, 0.0_f64, 0.0_f64);
    for (b, a) in before.iter().zip(after) {
        let ends = (b[0][0] - a[0][0]).hypot(b[0][1] - a[0][1]).max((b[1][0] - a[1][0]).hypot(b[1][1] - a[1][1]));
        if ends <= 1.0e-4 {
            continue;
        }
        count += 1;
        // The new middle's distance from the old line.
        let (d, mid) = ([b[1][0] - b[0][0], b[1][1] - b[0][1]], [(a[0][0] + a[1][0]) / 2.0 - b[0][0], (a[0][1] + a[1][1]) / 2.0 - b[0][1]]);
        let length = d[0].hypot(d[1]).max(1.0e-9);
        sideways = sideways.max(((d[0] * mid[1] - d[1] * mid[0]) / length).abs());
        along = along.max(ends);
    }
    (count, if sideways > 1.0e-4 { sideways } else { along })
}

/// The length each wall of the run has now, in feet.
fn run_lengths(job: &mut buildos_world::Job, run: &Faced) -> Vec<f64> {
    run.walls.iter().map(|w| job.find(w).and_then(|e| job.world.get::<buildos_world::Measure>(e)).and_then(|m| m.0.get("plan_length").and_then(|d| d.value)).unwrap_or(0.0)).collect()
}

/// Each wall of a run on the line the faces gave it, saying by its source which were laid by a face.
fn relay(job: &mut buildos_world::Job, run: &Faced, laying: &crate::plans::ByFace) -> Result<(), String> {
    let by_face = !run.centre;
    use crate::plans::Seen;
    if laying.lines.len() != run.walls.len() {
        return Err("the walls and the faces do not agree on how many there are".into());
    }
    let tidy = |x: f64| (x * 1.0e4).round() / 1.0e4 + 0.0;
    let inside_left = if run.closed { inside_is_left(&run.clicks) } else { None };
    for (((path, line), seen), body) in run.walls.iter().zip(&laying.lines).zip(&laying.seen).zip(&laying.body_left) {
        let e = job.find(path).ok_or_else(|| format!("no element {path}"))?;
        let mut w = job.world.get::<buildos_world::Wall>(e).cloned().ok_or_else(|| format!("{path} is not a wall"))?;
        let line = [[tidy(line[0][0]), tidy(line[0][1])], [tidy(line[1][0]), tidy(line[1][1])]];
        let source = match seen {
            Seen::Nothing | Seen::Line => w.line.source.clone(),
            // Between the scan's two faces, a wall is traced by them whichever line the tool is on.
            _ if !by_face && !matches!(seen, Seen::Both { .. }) => run.traced.clone(),
            _ => format!("traced by its face over the {} {}", sheet_said(run.plan), run.name),
        };
        // The face it was typed by, which it keeps when it is found thicker (call 466 point 2): a closed run's is its outside where
        // the walls lie within the line clicked; a scan shows a room's own faces, and an open run is by its outside.
        w.face = match (seen, body) {
            (Seen::Face { .. } | Seen::Line, Some(left)) if by_face => {
                let face = match (inside_left, seen) {
                    (Some(inside), _) => Some(inside == *left),
                    (None, Seen::Face { room }) if run.scan => room.map(|r| r == *left),
                    (None, _) => Some(true),
                };
                face.map(|outside| ed::typed_face(if outside { ed::Face::Outside } else { ed::Face::Inside }, *left, how(&source)))
            }
            _ => None,
        };
        w.line = buildos_world::Val { value: Some(line), unit: w.line.unit.clone(), status: w.line.status.max(Status::Assumed), source };
        buildos_world::building::check_wall(path, Kind::Wall, &w)?;
        job.put(path, w)?;
    }
    Ok(())
}

/// The side a run's walls lie on, as a builder says it: for a ring, outside or inside the line clicked.
fn side_said(run: &Faced) -> String {
    if run.closed {
        // Shoelace: counter-clockwise is positive, and its left is the inside.
        let c = &run.clicks;
        let area: f64 = (0..c.len()).map(|i| c[i][0] * c[(i + 1) % c.len()][1] - c[(i + 1) % c.len()][0] * c[i][1]).sum();
        if let Some(left) = run.body_left.iter().find_map(|l| *l) {
            return if left != (area > 0.0) { "outside the line clicked".to_string() } else { "inside the line clicked".to_string() };
        }
    }
    if let Some(left) = run.body_left.iter().rev().find_map(|l| *l).filter(|_| by_the_line_clicked(run)) {
        return if left { "to the left of the way it was clicked".to_string() } else { "to the right of the way it was clicked".to_string() };
    }
    if run.plan {
        return if run.flipped { "outside the wall's two lines".to_string() } else { "between the wall's two lines".to_string() };
    }
    if run.flipped { "on the room's side of the line clicked".to_string() } else { "on the side away from the room".to_string() }
}

/// Which side a run by the line clicked has its face on, in the bar's words, by its last wall.
fn line_said(run: &Faced) -> String {
    match (run.clicks.as_slice(), run.body_left.last()) {
        ([.., a, b], Some(Some(left))) if !run.closed => format!("{}. If that is the wrong side, press Other side.", face_side(*a, *b, *left)),
        _ => format!("The run is closed: its walls are {}.", side_said(run)),
    }
}

/// What the faces did to a run's last stretch, in words.
fn face_said(run: &Faced, seen: &crate::plans::Seen) -> String {
    use crate::plans::Seen;
    match seen {
        Seen::Face { room: Some(_) } => format!("Laid by the {}'s face: the wall's body is {}, so its center is {} off the line clicked (half the type's {}). If that is the wrong side, press Other side.", sheet_said(run.plan), side_said(run), inches(run.thickness / 2.0), inches(run.thickness)),
        Seen::Face { room: None } => "The scan cannot tell which side the room is on: the wall's body is laid to the right of the way you clicked. If that is the wrong side, press Other side.".to_string(),
        Seen::Both { gap } => format!("The scan shows both faces of this wall: {} between the faces, and the type is {}. The center line is laid between the faces.", inches(*gap), inches(run.thickness)),
        Seen::Line => line_said(run),
        Seen::Nothing => "The scan shows no face here: the wall is laid on the line clicked.".to_string(),
    }
}

/// A laid wall of the plan the point is on, that has a face of the sheet within its thickness and the usual reach
/// of the point: what a click on a wall already standing on a face is by.
fn wall_on_a_face(doc: &Doc, faces: &[crate::plans::SheetFace], at: [f64; 2]) -> Option<String> {
    let (_, _, _, _, scene) = doc.draw.scene.as_ref()?;
    scene.walls.iter().find_map(|(a, b, thick, path)| {
        let (u, len2) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2));
        if len2 < 1e-9 {
            return None;
        }
        let t = (((at[0] - a[0]) * u[0] + (at[1] - a[1]) * u[1]) / len2).clamp(0.0, 1.0);
        let d = (at[0] - (a[0] + u[0] * t)).hypot(at[1] - (a[1] + u[1] * t));
        (d <= thick / 2.0 + 0.05 && faces.iter().any(|f| f.distance(at) <= thick + crate::plans::ON_FACE_FT)).then(|| path.clone())
    })
}

/// A wall's pick over a scan's sheet, set by the scan's face (call 190): the click lands on the face the
/// sheet shows, and the wall is laid with its center half its thickness to the side away from the room, or
/// between the two faces where the sheet shows both. A click with no face near stays where the hand put it
/// and says so. What is laid is a center line and a type, as any wall.
fn wall_by_face(doc: &mut Doc, storey: &str, at: [f64; 2], s: &[&str], traced: &str) -> ByFace {
    // Laid by its face, on every job (call 487), and by its centerline where it is drawn inside. Over a scan's sheet the clicks
    // land on its faces; over a drawn plan the wall is laid by the face found there, and where none is, by the line clicked.
    let under = crate::plans::under(doc, storey, at);
    let scan = under.as_ref().is_some_and(crate::plans::is_scan);
    let centre = !by_face_there(doc, storey, doc.draw.picked.last().copied(), at);
    let begun = doc.draw.picked.last().copied().and_then(|a| {
        let run = doc.draw.faced.clone()?;
        (run.storey == storey && run.scan == scan && run.centre == centre && !run.closed && run.clicks.last().is_some_and(|l| near(*l, a, 1e-6)) && run_stands(&mut doc.job, &run)).then_some(run)
    });
    // A center line off a scan is laid as any wall is, unless it carries on a run laid again on its center lines.
    if centre && !scan && begun.is_none() {
        return ByFace::NotByFace;
    }
    // The person chose Face, over a plan whose walls are found: a click off them all is told of (contract 452C).
    let known = under.as_ref().and_then(|l| doc.draw.sheets.iter().find(|f| f.path == l.path)).map(|f| f.faces.clone());
    let plan = under.is_some() && !scan;
    let strict = plan && !centre && doc.draw.face_choice == Some(true);
    if strict {
        match &known {
            None => return ByFace::From("Wall: the plan's walls are still being found. Click again in a moment.".to_string()),
            Some(faces) if !faces.is_empty() && !crate::plans::on_a_face(faces, at) => return ByFace::Off("no wall of the plan lies under this point"),
            Some(_) => {}
        }
    }
    let strict = strict && known.as_ref().is_some_and(|f| !f.is_empty());
    let (path, name) = under.map(|l| (l.path, l.name)).unwrap_or_default();
    // A run carried on keeps the sheet it was begun over, though a corner of it is off that sheet.
    let begun = begun.filter(|run| run.drawing == path || !scan && !strict);
    let faces: Vec<crate::plans::SheetFace> = match &begun {
        Some(run) => faces_of(doc, run),
        None => known.unwrap_or_default(),
    };
    let thick = units::parse_length(s[0]).and_then(|(len, unit)| len.feet(unit)).unwrap_or(0.0);
    doc.draw.picked.push(at);
    let picked = doc.draw.picked.clone();
    let [.., a, b] = picked.as_slice() else {
        if centre && doc.draw.face_choice.is_some() {
            return ByFace::From("Wall: from here. Click the next point, or type a length.".to_string());
        }
        let said = if !scan && !crate::plans::on_a_face(&faces, at) {
            "Wall: from here, by its outside face. Click the next point, or type a length.".to_string()
        } else if plan {
            "Wall: from here, on the plan's wall. Click the next point, or type a length.".to_string()
        } else if crate::plans::on_a_face(&faces, at) {
            "Wall: from here, on the scan's face. Click the next point, or type a length.".to_string()
        } else if let Some(wall) = wall_on_a_face(doc, &faces, at) {
            // A wall laid on a face stands off it by half its thickness: that is the face the point is by.
            format!("Wall: from here, on {wall}, which stands on the scan's face. Click the next point, or type a length.")
        } else {
            "Wall: from here. The scan shows no face here: this point stays where you clicked. Click the next point, or type a length.".to_string()
        };
        return ByFace::From(said);
    };
    let (a, b) = (*a, *b);
    resync(doc);
    let typed = doc.draw.typed.take();
    let before = doc.draw.faced.take();
    let mut run = match begun.filter(|run| (run.thickness - thick).abs() < 1e-9) {
        Some(run) => run,
        None => Faced {
            storey: storey.to_string(),
            plan,
            scan,
            meets: if plan { standing(doc, storey) } else { Vec::new() },
            drawing: path,
            name,
            clicks: vec![a],
            closed: false,
            walls: Vec::new(),
            lines: Vec::new(),
            thickness: thick,
            flipped: false,
            centre,
            seen: Vec::new(),
            body_left: Vec::new(),
            open_left: doc.draw.body_left.unwrap_or(true),
            traced: traced.to_string(),
            said: Vec::new(),
            states: Vec::new(),
        },
    };
    run.closed = closes(&run, b);
    if !run.closed {
        run.clicks.push(b);
    } else if by_the_line_clicked(&run) {
        // Closed, its outside is known: that is the face, whichever side it was open on.
        run.flipped = false;
    }
    let laying = laying_of(&run, &faces, centre, run.flipped);
    if strict && matches!(laying.seen.last(), Some(crate::plans::Seen::Line)) {
        // Both points are on walls of the plan, and not on one wall.
        doc.draw.faced = before;
        doc.draw.picked = vec![a];
        return ByFace::Off("no wall of the plan runs between those two points");
    }
    let (pick, no_partition) = wall_pick(doc, storey, a, b, s[0]);
    let result = ed::all_or_nothing(&mut doc.job, |job| {
        let t = wall_type_of(job, pick.as_ref(), s[0])?;
        let made = ed::walls(job, storey, &t, &[a, b], false, ed::Top::Height(s[1]), how(traced))?;
        run.walls.extend(made);
        relay(job, &run, &laying)?;
        Ok(())
    });
    match result {
        Ok(()) => {
            run.lines = laid_lines(&laying);
            run.seen = laying.seen.clone();
            run.body_left = laying.body_left.clone();
            run.states = run_states(&run, &faces);
            doc.draw.picked = vec![b];
            doc.job.derive();
            let last = run.walls.last().cloned().unwrap_or_default();
            let lengths = said_lengths(&mut doc.job, &run, &faces);
            let long = lengths.last().copied();
            let by_line = run.seen.last() == Some(&crate::plans::Seen::Line);
            let mut said = match long {
                // By the line clicked: the length of that face, and of the center line it is kept by where that is another.
                Some(feet) if by_line => {
                    let middle = run_lengths(&mut doc.job, &run).last().copied().unwrap_or(feet);
                    let own = if (middle - feet).abs() > 1.0 / 32.0 { format!(", {} on its center line", units::feet_as_ft_in(middle, 16)) } else { String::new() };
                    format!("Added {last}, {} on its outside face{own}.", units::feet_as_ft_in(feet, 16))
                }
                Some(feet) => {
                    let read = doc.job.find(&last).and_then(|e| outside_said(&doc.job, e));
                    format!("Added {last}, {}.", length_echoed(read, feet))
                }
                None => format!("Added {last}."),
            };
            match run.seen.last() {
                Some(seen) if !centre => said.push_str(&format!(" {}", face_said(&run, seen))),
                // Inside, over a scan: between the wall's two faces where the sheet shows both, and told of where it shows one.
                Some(crate::plans::Seen::Face { .. }) if doc.draw.face_choice.is_none() => {
                    // Once for the run, not for each wall of it.
                    if run.seen.iter().filter(|s| matches!(s, crate::plans::Seen::Face { .. })).count() == 1 {
                        said.push_str(" Its center is on the scan's face: press Face to set it beside.");
                    }
                }
                Some(seen @ (crate::plans::Seen::Both { .. } | crate::plans::Seen::Nothing)) if scan && doc.draw.face_choice.is_none() => said.push_str(&format!(" {}", face_said(&run, seen))),
                _ => {}
            }
            // A length typed along the face is that; the wall runs on to its corner (call 193, C).
            if let (Some(typed), Some(feet), false) = (typed, long, by_line) {
                if (typed - feet).abs() > 1.0 / 32.0 {
                    said.push_str(&format!(" {} was typed along the {}'s face; the wall is {} to its corner.", units::feet_as_ft_in(typed, 16), sheet_said(plan), units::feet_as_ft_in(feet, 16)));
                }
            }
            // Where the stretch has a face for only part of its length (call 193, F).
            if matches!(run.seen.last(), Some(crate::plans::Seen::Face { .. } | crate::plans::Seen::Both { .. })) {
                let bare = crate::plans::bare_length(&faces, a, b);
                if bare >= 0.25 && plan {
                    said.push_str(&format!(" The plan draws no wall along {} of it.", units::feet_as_ft_in(bare, 16)));
                } else if bare >= 0.25 {
                    said.push_str(&format!(" The scan shows no face along {} of it: a doorway, or what the scanner did not see.", units::feet_as_ft_in(bare, 16)));
                }
            }
            // A wall whose card gave its length before this wall joined its corner is told what it has now.
            run.said.resize(lengths.len().saturating_sub(1), 0.0);
            let mut grew = Vec::new();
            for (i, (now, was)) in lengths.iter().zip(run.said.iter_mut()).enumerate() {
                if (*now - *was).abs() > 1.0 / 32.0 && *was > 0.0 {
                    grew.push(format!("{} is now {} long, where it meets this wall", run.walls[i], units::feet_as_ft_in(*now, 16)));
                }
                *was = *now;
            }
            run.said = lengths.clone();
            if !grew.is_empty() {
                let mut sentence = grew.join("; ");
                if let Some(first) = sentence.get(0..1).map(str::to_uppercase) {
                    sentence.replace_range(0..1, &first);
                }
                said.push_str(&format!(" {sentence}."));
            }
            said.push_str(no_partition);
            if let Some(last) = run.walls.last().cloned() {
                said.push_str(&priced_said(doc, &[last]));
            }
            doc.draw.faced = Some(run);
            ByFace::Laid(Ok(said))
        }
        Err(why) => {
            // The run is as it was before this click, and can be carried on.
            doc.draw.faced = before;
            doc.draw.picked = vec![a];
            ByFace::Laid(Err(why))
        }
    }
}

/// "Other side": the run of walls last laid by a scan's face, laid again with their bodies on the other
/// side of the line clicked (call 190). It is for the run last laid, with the tool in hand or put down
/// (call 193, D); after an Undo of a turn it turns again.
pub fn other_side(doc: &mut Doc) {
    resync(doc);
    let Some(mut run) = doc.draw.faced.clone() else {
        cant(doc, "lay the walls on the other side", "no wall has been laid by its face");
        doc.touch();
        return;
    };
    let faces = faces_of(doc, &run);
    if !run_stands(&mut doc.job, &run) {
        cant(doc, "lay the walls on the other side", "they have changed since. Undo back to where they were laid and press Other side again, or trace them again");
        doc.touch();
        return;
    }
    if run.centre {
        cant(doc, "lay the walls on the other side", "a center line has none. Press Face to lay them by the face first");
        doc.touch();
        return;
    }
    run.flipped = !run.flipped;
    let laying = laying_of(&run, &faces, false, run.flipped);
    let result = ed::all_or_nothing(&mut doc.job, |job| relay(job, &run, &laying));
    match result {
        Ok(()) => {
            run.lines = laid_lines(&laying);
            run.seen = laying.seen.clone();
            run.body_left = laying.body_left.clone();
            let single = run.seen.iter().filter(|s| matches!(s, crate::plans::Seen::Face { .. } | crate::plans::Seen::Line)).count();
            let mut said = format!("Laid on the other side: {single} wall{} of this run now {} {}, so {} center{} {} {} off the line clicked (half the type's {}).", if single == 1 { "" } else { "s" }, if single == 1 { "has its body" } else { "have their bodies" }, side_said(&run), if single == 1 { "its" } else { "their" }, if single == 1 { "" } else { "s" }, if single == 1 { "is" } else { "are" }, inches(run.thickness / 2.0), inches(run.thickness));
            if !run.closed && run.seen.contains(&crate::plans::Seen::Line) {
                // The next open run begins on the side this one was left on.
                doc.draw.body_left = Some(run.open_left != run.flipped);
                if let ([.., a, b], Some(Some(left))) = (run.clicks.as_slice(), run.body_left.last()) {
                    said.push_str(&format!(" {}.", face_side(*a, *b, *left)));
                }
            }
            doc.job.derive();
            run.said = said_lengths(&mut doc.job, &run, &faces);
            doc.draw.faced = Some(run);
            doc.edit("laid the walls on the other side");
            doc.say(Tone::Done, said);
        }
        Err(why) => cant(doc, "lay the walls on the other side", why),
    }
    doc.redraw();
}

/// "Centerline" or "Face", pressed (call 190). With a run of walls laid and standing, the whole run is laid
/// again the one way, as "Other side" lays it again, so that its corners still meet; and what moved is said
/// (call 193, B).
pub fn set_by(doc: &mut Doc, face: bool) {
    doc.draw.face_choice = Some(face);
    resync(doc);
    let Some(mut run) = doc.draw.faced.clone() else {
        doc.touch();
        return;
    };
    // Already laid that way, or changed since it was laid: the next wall begins a run of its own.
    if run.centre == !face || !run_stands(&mut doc.job, &run) {
        doc.touch();
        return;
    }
    let faces = faces_of(doc, &run);
    run.centre = !face;
    let run_is_over_a_plan = run.plan;
    let laying = laying_of(&run, &faces, run.centre, run.flipped);
    let result = ed::all_or_nothing(&mut doc.job, |job| relay(job, &run, &laying));
    match result {
        Ok(()) => {
            let after = laid_lines(&laying);
            let (count, most) = moved_by(&run.lines, &after);
            run.lines = after;
            run.seen = laying.seen.clone();
            run.body_left = laying.body_left.clone();
            doc.job.derive();
            run.said = said_lengths(&mut doc.job, &run, &faces);
            let by_line = by_the_line_clicked(&run);
            doc.draw.faced = Some(run);
            let way = if !face { "on the center line" } else if by_line { "by the face, the line clicked" } else if run_is_over_a_plan { "by the plan's face" } else { "by the scan's face" };
            let said = if count == 0 {
                format!("Laid again {way}: no wall of this run moved.")
            } else {
                format!("Laid again {way}: {count} wall{} of this run moved{} {}, and the corners still meet.", if count == 1 { "" } else { "s" }, if count == 1 { "" } else { " up to" }, inches(most))
            };
            doc.edit(if face { "laid the walls by the face" } else { "laid the walls on the center line" });
            doc.say(Tone::Done, said);
        }
        Err(why) => cant(doc, "lay the walls again", why),
    }
    doc.redraw();
}

/// Where a click with the Cabinets tool fell (call 156): the wall whose face it is on, the
/// room on that side of it, and how far along the wall's line from its first end the run
/// starts, to the inch and snapped to the room's corner when within 6 in of it. Or why
/// nothing was found. What a face is and where it is clear is the model's
/// (`building::wall_face`); the click only says which.
fn run_start(doc: &mut Doc, storey: &str, at: [f64; 2]) -> Result<(String, String, f64), String> {
    // The wall nearest the click, if the click is on it or within 6 in of its face.
    let wall = {
        let Some((_, _, _, _, scene)) = &doc.draw.scene else { return Err("the plan is not ready: click again".to_string()) };
        let mut best: Option<(f64, String)> = None;
        for (a, b, thick, path) in &scene.walls {
            let (u, len2) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2));
            if len2 < 1e-9 {
                continue;
            }
            let t = (((at[0] - a[0]) * u[0] + (at[1] - a[1]) * u[1]) / len2).clamp(0.0, 1.0);
            let d = (at[0] - (a[0] + u[0] * t)).hypot(at[1] - (a[1] + u[1] * t));
            if d <= thick / 2.0 + 0.5 && best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                best = Some((d, path.clone()));
            }
        }
        best.map(|(_, path)| path).ok_or_else(|| "click on a wall's face, on the room's side of it".to_string())?
    };
    let rooms: Vec<String> = {
        let w = &doc.job.world;
        doc.job.order.iter().filter(|e| w.get::<Kind>(**e) == Some(&Kind::Room)).filter_map(|e| w.get::<buildos_world::Node>(*e)).map(|n| n.path.clone()).collect()
    };
    // The rooms that have a face on this wall; the one the click is on the side of.
    let mut faces = Vec::new();
    let mut why = None;
    for room in rooms {
        match buildos_world::building::wall_face(&mut doc.job, storey, &wall, &room) {
            Ok(face) => faces.push((room, face)),
            Err(e) => why = Some(e),
        }
    }
    if faces.is_empty() {
        return Err(match why {
            Some(why) if doc.job.find(&wall).is_some() => format!("{wall} has no room on either side that it closes: {why}"),
            _ => format!("{wall} has no room beside it: name the room first with the Room tool"),
        });
    }
    let side = |f: &buildos_world::building::WallFace| (at[0] - f.start[0]) * f.into[0] + (at[1] - f.start[1]) * f.into[1];
    let (room, face) = faces.into_iter().filter(|(_, f)| side(f) > 0.0).max_by(|a, b| side(&a.1).total_cmp(&side(&b.1))).ok_or_else(|| format!("that is not on the face of {wall} any room has: click on the room's side of it"))?;
    let along = (at[0] - face.start[0]) * face.along[0] + (at[1] - face.start[1]) * face.along[1];
    let mut from = ((along * 12.0).round() / 12.0).max(0.0);
    if let Some(&(lo, _)) = face.clear.iter().min_by(|a, b| (from - a.0).abs().total_cmp(&(from - b.0).abs())) {
        if (from - lo).abs() <= 0.5 {
            from = lo;
        }
    }
    Ok((wall, room, from))
}

/// The boxes typed for a run, set along the wall the click found (call 156): what
/// `editing::cabinets` says is what the window says, and a refusal sets nothing.
pub fn cabinets_entered(doc: &mut Doc, values: &[String]) {
    let (Some((wall, room)), Some(storey)) = (doc.draw.cabinets.clone(), doc.show.storey.clone()) else {
        return cant(doc, "set the run", "click a wall's face first");
    };
    let from = values.first().map(|v| v.trim()).unwrap_or("").to_string();
    // The boxes as the command line takes them: codes side by side, and an appliance or any
    // item of the job by its name in square brackets, like [Dishwasher] (call 161).
    let codes = match ed::box_list(values.get(1).map(String::as_str).unwrap_or("")) {
        Ok(codes) => codes,
        Err(why) => {
            doc.reopen_form(Entry::Cabinets, values.to_vec(), 1);
            cant(doc, "set the run", why);
            return doc.redraw();
        }
    };
    let traced = doc.draw.traced.clone().unwrap_or_else(|| SOURCE.to_string());
    let top = !doc.draw.without_top;
    match ed::cabinets(&mut doc.job, &storey, &wall, &room, &from, &codes, top, how(&traced)) {
        Ok(made) => {
            doc.job.derive();
            doc.edit("set a run of cabinets");
            let num = buildos_world::view::num;
            // A length is feet and inches, as a tape reads (contract 490S point 12).
            let long = |x: f64| units::feet_as_ft_in(x, 16);
            let mut said = format!(
                "Set {} along {wall}, in {room}: a run of {}, from {} to {} along the wall; {} left to the corner.",
                if made.boxes.len() == 1 { "1 box".to_string() } else { format!("{} boxes", made.boxes.len()) },
                long(made.run),
                long(made.from),
                long(made.from + made.run),
                long(made.left)
            );
            if let Some(up) = made.hung {
                said.push_str(&format!(" The boxes hang {} up.", units::feet_as_ft_in(up, 16)));
            }
            if let Some((path, _)) = &made.countertop {
                let figure = |doc: &mut Doc, name: &str| doc.job.find(path).and_then(|e| doc.job.world.get::<buildos_world::components::Measure>(e)).and_then(|m| m.0.get(name).and_then(|d| d.worked()));
                if let (Some(wide), Some(area)) = (figure(doc, "width"), figure(doc, "plan_area")) {
                    said.push_str(&format!("\nCountertop: {} long by 25 1/2 in deep, 34 1/2 in up; {} SF, front edge {} LF.", long(wide), buildos_world::view::figure(area, 2), num(wide)));
                }
            }
            doc.draw.cabinets = None;
            doc.say(Tone::Done, said);
        }
        Err(why) => {
            let at = if why.contains("starts so far") || why.contains("where the run starts") { 0 } else { 1 };
            doc.reopen_form(Entry::Cabinets, values.to_vec(), at);
            // The window says "the tool chest" where the model does (call 169).
            // The list of what there is is under the field: the sentence does not say it again.
            let why = match why.split_once(". It has: ") {
                Some((cant_find, _)) => format!("{}. The list above the field has the boxes and the appliances this job has.", cant_find),
                None => why,
            };
            cant(doc, "set the run", why);
        }
    }
    doc.redraw();
}

/// Set the layout in the job file `name` (kept in this job's folder) beside this job, on the
/// sheet's Layouts tab (call 156). The file is read and never written.
pub fn set_beside(doc: &mut Doc, name: &str) {
    if doc.beside.len() >= 2 {
        return cant(doc, "compare it", "this job and 2 alternates is the most. Remove one first");
    }
    let path = crate::plans::folder_of(&doc.path).join(name);
    let read = std::fs::read_to_string(&path).map_err(|e| format!("{name} cannot be read: {e}")).and_then(|text| file::load(&text).map_err(|why| format!("{name}: {why}")));
    match read {
        Ok((job, _)) => {
            let title = job.world.get::<buildos_world::JobInfo>(job.root()).map(|i| i.title.clone()).unwrap_or_default();
            doc.beside.push(crate::model::Beside { file: name.to_string(), job });
            doc.choosing_layout = false;
            doc.say(Tone::Done, format!("Comparing {title}. Neither file changed."));
            doc.touch();
        }
        Err(why) => cant(doc, "compare it", why),
    }
}

/// The jobs kept in this job's folder, each its file's name and its title: only files that
/// are jobs, and not this one (call 161). Read when a list of them is opened, not at every
/// frame.
pub fn jobs_here(doc: &Doc) -> Vec<(String, String)> {
    let here = crate::plans::folder_of(&doc.path);
    let mine = doc.path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut found: Vec<(String, String)> = std::fs::read_dir(&here)
        .map(|read| {
            read.flatten()
                .filter_map(|e| e.file_name().to_str().map(str::to_string))
                .filter(|n| !n.starts_with('.') && n.to_lowercase().ends_with(".json") && *n != mine)
                .filter_map(|n| {
                    let text = std::fs::read_to_string(here.join(&n)).ok()?;
                    let (job, _) = file::load(&text).ok()?;
                    let title = job.world.get::<buildos_world::JobInfo>(job.root()).map(|i| i.title.clone()).filter(|t| !t.trim().is_empty()).unwrap_or_else(|| crate::panels::plain_stem(&n));
                    Some((n, title))
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by_key(|(n, t)| (t.to_lowercase(), n.to_lowercase()));
    found
}

/// "Set beside another layout" or "Open another layout" pressed: the list of jobs in this
/// job's folder is opened (or put away again).
pub fn choose_layout(doc: &mut Doc, to_open: bool) {
    let (was_set, was_open) = (doc.choosing_layout, doc.opening_layout);
    doc.choosing_layout = !to_open && !was_set;
    doc.opening_layout = to_open && !was_open;
    if doc.entry.as_ref().is_some_and(|(e, _)| *e == Entry::LayoutName) {
        doc.entry = None;
    }
    if doc.choosing_layout || doc.opening_layout {
        doc.jobs_here = jobs_here(doc);
    }
    doc.touch();
}

/// "Keep this as another layout" pressed: the title is asked for, this job's own title and
/// "B" offered (call 161).
pub fn ask_layout_name(doc: &mut Doc) {
    doc.choosing_layout = false;
    doc.opening_layout = false;
    let title = doc.job.world.get::<buildos_world::JobInfo>(doc.job.root()).map(|i| i.title.clone()).unwrap_or_default();
    doc.open(Entry::LayoutName, format!("{} B", title.trim()));
    doc.fresh = true;
    doc.say(Tone::Done, "Save as: type a title, then Enter.");
}

/// Keep a copy of this job, as it is on screen now, beside it under `title`, and set it
/// beside this job (call 161). Its file is named from the title, in this job's folder;
/// a file of that name is never written over. This job's own file is not touched.
pub fn keep_layout(doc: &mut Doc, title: &str) {
    let title = title.trim();
    if title.is_empty() {
        doc.open(Entry::LayoutName, "");
        return cant(doc, "save the alternate", "it needs a title: type one, then Enter");
    }
    if doc.beside.len() >= 2 {
        return cant(doc, "save the alternate", "this job and 2 alternates is the most. Remove one first");
    }
    let name = format!("{}.json", buildos_world::job::slug(title));
    let folder = crate::plans::folder_of(&doc.path);
    let to = folder.join(&name);
    if to.exists() || doc.path.file_name().is_some_and(|n| n.to_string_lossy() == name) {
        doc.open(Entry::LayoutName, title);
        doc.fresh = true;
        return cant(doc, "save the alternate", "a job here has that title already. Type another");
    }
    let made = file::load(&file::save(&mut doc.job)).map(|(job, _)| job);
    match made {
        Ok(mut job) => {
            let root = job.root();
            if let Some(mut info) = job.world.get_mut::<buildos_world::JobInfo>(root) {
                info.title = title.to_string();
            }
            let text = file::save(&mut job);
            match std::fs::write(&to, &text) {
                Ok(()) => match file::load(&text) {
                    Ok((job, _)) => {
                        doc.beside.push(crate::model::Beside { file: name.clone(), job });
                        doc.say(Tone::Done, format!("Saved alternate {title}. Compared on Alternates."));
                    }
                    Err(why) => cant(doc, "save the alternate", why),
                },
                Err(e) => cant(doc, "save the alternate", format!("{} {}", crate::panels::plain_stem(&name), crate::plans::why_not_opened(&e))),
            }
        }
        Err(why) => cant(doc, "save the alternate", why),
    }
    doc.touch();
}

/// "Open another layout": the job in the file `name`, kept in this job's folder, is opened
/// in this window in place of this one. With changes not saved it opens nothing (call 161).
pub fn open_layout(doc: &mut Doc, name: &str) {
    if doc.edited {
        doc.say(Tone::Ask, "Save first, then open the alternate.");
        doc.touch();
        return;
    }
    let path = crate::plans::folder_of(&doc.path).join(name);
    match crate::build_doc(path.to_string_lossy().to_string(), None) {
        Ok(mut next) => {
            let title = next.job.world.get::<buildos_world::JobInfo>(next.job.root()).map(|i| i.title.clone()).unwrap_or_default();
            next.revision = doc.revision + 1;
            next.geometry = doc.geometry + 1;
            // The pictures taken go on being counted: the next is not the first again.
            next.shots = doc.shots;
            // The sheet stays on the Layouts tab, where it was asked for.
            next.tab = doc.tab;
            next.say(Tone::Done, format!("Opened {title}."));
            *doc = next;
        }
        Err(why) => cant(doc, "open that alternate", why),
    }
    doc.touch();
}

/// Take the `which`th layout set beside this job away; the job file it was read from is
/// as it was.
pub fn take_layout_away(doc: &mut Doc, which: usize) {
    if which < doc.beside.len() {
        let gone = doc.beside.remove(which);
        let title = gone.job.world.get::<buildos_world::JobInfo>(gone.job.root()).map(|i| i.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| crate::panels::plain_stem(&gone.file));
        doc.say(Tone::Done, format!("{title}: no longer compared. Not deleted."));
        doc.touch();
    }
}

/// What a tool does, as a refusal says it: "Can't draw the wall".
fn doing(tool: Tool) -> String {
    match tool {
        Tool::Wall | Tool::Run(_) => format!("draw the {}", tool.name().to_lowercase()),
        Tool::Door | Tool::Window | Tool::Thing(_) | Tool::Floor | Tool::Room | Tool::Roof | Tool::Fitting => format!("add the {}", tool.name().to_lowercase()),
        Tool::RoomLine => "draw the room divider".to_string(),
        Tool::Cabinets => "set the run".to_string(),
        Tool::Move => "move it".to_string(),
        Tool::Join => "connect it".to_string(),
        Tool::Scale => "set the scale".to_string(),
        Tool::LineUp => "line the drawing up".to_string(),
    }
}

/// A length typed while a wall or a run is being drawn: the next point is that far from
/// the last one, toward where the pointer is.
pub fn typed_length(doc: &mut Doc, text: &str) {
    let Some(last) = doc.draw.picked.last().copied() else { return };
    let toward = doc.draw.found.as_ref().map(|f| f.at).unwrap_or([last[0] + 1.0, last[1]]);
    match units::parse_length(text).and_then(|(len, unit)| len.feet(unit)) {
        Ok(feet) if feet > 0.0 => {
            doc.draw.typed = Some(feet);
            pick(doc, ed::toward(last, toward, feet), None);
            doc.draw.typed = None;
        }
        Ok(_) => cant(doc, "use that length", "a length is more than nothing"),
        Err(why) => cant(doc, "use that length", why),
    }
    doc.touch();
}

/// What was measured on site, typed or sent by a laser, for the value picked in the
/// panel: the reading as the tape or the laser has it, or "same" when the value is as
/// drawn. For a run's height, "bottom" or "top" before the reading says where the shot
/// was taken to. Who measured can follow a comma. The value becomes Known.
pub fn measured(doc: &mut Doc, text: &str) {
    let Some((path, what, _)) = doc.measuring.take() else { return };
    // Who measured comes after a comma and a space, or after a comma before anything
    // that is not a figure. A comma hard against a figure (8,5 ft) is part of the
    // reading, and is refused there for what it is.
    let (reading, who) = match text.split_once(", ") {
        Some((reading, who)) => (reading.trim(), who.trim()),
        None => match text.split_once(',') {
            Some((reading, who)) if !who.starts_with(|c: char| c.is_ascii_digit()) => (reading.trim(), who.trim()),
            _ => (text.trim(), ""),
        },
    };
    let line = |word: &&str| match word.to_ascii_lowercase().as_str() {
        "bottom" => Some(buildos_world::Justify::Bottom),
        "top" => Some(buildos_world::Justify::Top),
        "centre" | "center" => Some(buildos_world::Justify::Centre),
        _ => None,
    };
    let mut words: Vec<&str> = reading.split_whitespace().collect();
    let mut to = None;
    if let Some(j) = words.first().and_then(line) {
        to = Some(j);
        words.remove(0);
    } else if let Some(j) = words.last().and_then(line) {
        to = Some(j);
        words.pop();
    }
    let reading = words.join(" ");
    if reading.is_empty() {
        cant(doc, "mark it", "nothing was typed. Type what the tape or the laser reads, or same if it is as drawn.");
        doc.touch();
        return;
    }
    // A run's size seen to be as drawn (call 573): "same" checks that run alone, as an item's size typed the same again is checked.
    if what == "size" && reading.eq_ignore_ascii_case("same") && doc.job.kind(&path).is_some_and(|k| k.is_segment()) {
        let source = if who.is_empty() { "checked on site".to_string() } else { format!("checked on site: {who}") };
        let today: String = buildos_world::job::now().chars().take(10).collect();
        let before = buildos_world::fieldsheet::Before::of(&mut doc.job);
        match buildos_world::measured::on_day(&mut doc.job, &today, |job| ed::run_size_same(job, &path, &source)) {
            Ok(done) => {
                doc.edit("checked a run's size");
                let mut said = done.said;
                for also in done.also.iter().chain(&before.clashes_did_on(&mut doc.job, &path)) {
                    said.push('\n');
                    said.push_str(also);
                }
                doc.say(Tone::Warned, said);
            }
            Err(why) => cant(doc, "check that size", why),
        }
        doc.redraw();
        return;
    }
    // A run's size, typed on its panel (contract 496T): the model's own change, Assumed, as every size typed in the window is.
    if what == "size" && doc.job.kind(&path).is_some_and(|k| k.is_segment()) {
        match ed::run_size(&mut doc.job, &path, text.trim(), how(SOURCE)) {
            Ok(done) => {
                doc.edit("changed a run's size");
                // A fitting it no longer fits has to be seen.
                doc.say(if done.misfit { Tone::Warned } else { Tone::Done }, done.said.iter().map(|s| theme::capital(s)).collect::<Vec<_>>().join("\n"));
            }
            Err(why) => cant(doc, "use that size", why),
        }
        doc.redraw();
        return;
    }
    // An item's size (call 197, points 8 and 9): typed, it is the item changed and is Assumed; typed the same again it
    // is checked. The model's own measurement does both of its steps; what the window adds is the words and the
    // certainty, and nothing is worked out here.
    if to.is_none() && item_size(doc, &path, &what, &reading, who) {
        doc.redraw();
        return;
    }
    let same = reading.eq_ignore_ascii_case("same");
    let by = if same { "checked on site" } else { "measured on site" };
    let source = if who.is_empty() { by.to_string() } else { format!("{by}: {who}") };
    // The day it was taken is kept with it (call 462).
    let today: String = buildos_world::job::now().chars().take(10).collect();
    let reading_of = if same { ed::Reading::Same } else { ed::Reading::Length(&reading) };
    // What the reading did to the clashes, and what the thing read is still in, is said here as at the command line (calls 569, 573).
    let before = buildos_world::fieldsheet::Before::of(&mut doc.job);
    match buildos_world::measured::on_day(&mut doc.job, &today, |job| ed::measure(job, &path, &what, reading_of, to, &source)) {
        Ok(mut done) => {
            doc.edit("measured it");
            done.also.extend(before.clashes_did_on(&mut doc.job, &path));
            // What else moved with it has to be seen: it is said in full over the model.
            let tone = if done.also.is_empty() { Tone::Done } else { Tone::Warned };
            let mut said = done.said;
            for also in &done.also {
                said.push('\n');
                said.push_str(also);
            }
            doc.say(tone, said);
        }
        Err(why) => cant(doc, "use that reading", why),
    }
    doc.redraw();
}

/// A size typed on an item's panel. True when it was an item's size and has been dealt with (said, done or
/// refused); false when it is anything else, or not a length, and goes the way a measurement goes.
/// What it is and what follows it is the model's (`ed::item_size`): differing from the size it has, the item changed and
/// Assumed, in the words New item uses; the same size again (or "same"), the check, Known, "checked on site".
fn item_size(doc: &mut Doc, path: &str, what: &str, reading: &str, who: &str) -> bool {
    use buildos_world::Item;
    // The guard is the window's: only an item's width, depth or height, and only a length or the word "same". What a size
    // typed there is, and what follows it, is the model's (`editing::item_size`, call 200).
    let Some(e) = doc.job.find(path) else { return false };
    if doc.job.world.get::<Item>(e).is_none() || !matches!(what, "width" | "depth" | "height") {
        return false;
    }
    if !reading.eq_ignore_ascii_case("same") && units::parse_length(reading).is_err() {
        return false;
    }
    match ed::item_size(&mut doc.job, path, what, reading, who) {
        Ok(done) => {
            doc.edit(if done.how == ed::HowSized::Checked { "checked an item's size" } else { "typed an item's size" });
            doc.say(if done.name_carries_old { Tone::Warned } else { Tone::Done }, done.said());
        }
        Err(why) => cant(doc, "use that size", why),
    }
    true
}

/// What the Roof tool's Overhang opens on: a foot, as the sample house's roof is drawn (call 487 point 2). It is Assumed.
const OVERHANG_START: &str = "1 ft";

/// The eave line over the corners clicked (counter-clockwise), and how many of its sides have no wall under them (call 487
/// point 2). A side clicked along a wall, anywhere in its thickness, is that wall's outside face and the overhang; one along no
/// wall is the line clicked and the overhang. The wall under a side is the one the model reads the eave's overhang from
/// (`trim::OVERHANG`): the one it shares most length with, and of equal ones the highest.
fn eave_line(doc: &mut Doc, corners: &[[f64; 2]], overhang: f64) -> (Vec<[f64; 2]>, usize) {
    use buildos_world::building::walls::wall_faces;
    use buildos_world::{carries, check::FIT_TOLERANCE_FT};
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let less = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
    let along = |p: [f64; 2], u: [f64; 2], d: f64| [p[0] + u[0] * d, p[1] + u[1] * d];
    let way = |a: [f64; 2], b: [f64; 2]| {
        let (d, long) = (less(b, a), (b[0] - a[0]).hypot(b[1] - a[1]));
        [d[0] / long, d[1] / long]
    };
    // The outside of a side that runs counter-clockwise is to its right.
    let right = |u: [f64; 2]| [u[1], -u[0]];
    let walls = carries::bodies(&mut doc.job);
    let n = corners.len();
    let mut loose = 0;
    let mut sides: Vec<([f64; 2], [f64; 2])> = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        let u = way(a, b);
        let under = walls
            .iter()
            .enumerate()
            .filter_map(|(k, w)| {
                let others: Vec<&carries::Body> = walls.iter().filter(|o| o.path != w.path).collect();
                carries::edge_on(w, [a, b], &others, corners).filter(|on| on.across <= w.thick + FIT_TOLERANCE_FT)?;
                let (v, long) = (way(w.line[0], w.line[1]), (w.line[1][0] - w.line[0][0]).hypot(w.line[1][1] - w.line[0][1]));
                let (s, t) = (dot(less(a, w.line[0]), v), dot(less(b, w.line[0]), v));
                Some((s.max(t).min(long) - s.min(t).max(0.0), k, w, v))
            })
            .max_by(|x, y| x.0.total_cmp(&y.0).then(x.2.top.total_cmp(&y.2.top)).then(y.1.cmp(&x.1)));
        let face = under.and_then(|(_, _, w, v)| {
            let at = doc.job.find(&w.path)?;
            let wall = doc.job.world.get::<buildos_world::Wall>(at)?.clone();
            let of = doc.job.find(wall.type_name.value.as_deref()?)?;
            let of = doc.job.world.get::<buildos_world::WallType>(of)?;
            let layers: Vec<_> = of.layers.iter().filter_map(|l| Some((l.function, l.thickness.feet()?))).collect();
            // How far to the left of its line its two faces are.
            let (left, other) = wall_faces(w.thick, &layers, wall.location);
            let same_way = dot(v, u) > 0.0;
            let (v, off) = if same_way { (v, -other) } else { ([-v[0], -v[1]], left) };
            Some((along(w.line[0], right(v), off), v))
        });
        loose += usize::from(face.is_none());
        let (on, v) = face.unwrap_or((a, u));
        sides.push((along(on, right(v), overhang), v));
    }
    // A corner clicked partway along a straight side leaves the eave straight: both sides are the one farther out.
    let straight = |i: usize| {
        let (u, v) = (way(corners[(i + n - 1) % n], corners[i]), way(corners[i], corners[(i + 1) % n]));
        cross(u, v).abs() < 1.0_f64.to_radians().sin() && dot(u, v) > 0.0
    };
    for i in (0..n).chain(0..n).filter(|&i| straight(i)) {
        let before = (i + n - 1) % n;
        let out = |side: ([f64; 2], [f64; 2])| dot(less(side.0, corners[i]), right(side.1));
        let farther = if out(sides[before]) >= out(sides[i]) { sides[before] } else { sides[i] };
        (sides[before], sides[i]) = (farther, farther);
    }
    let kept = |x: f64| (x * 1.0e6).round() / 1.0e6 + 0.0;
    let eave = (0..n)
        .map(|i| {
            let ((p, u), (q, v)) = (sides[(i + n - 1) % n], sides[i]);
            let turn = cross(u, v);
            let at = if turn.abs() < 1.0e-9 { along(q, v, dot(less(corners[i], q), v)) } else { along(p, u, cross(less(q, p), v) / turn) };
            [kept(at[0]), kept(at[1])]
        })
        .collect();
    (eave, loose)
}

/// A roof worked out from the corners picked (turned counter-clockwise if they were picked
/// the other way): its eave line past the walls under them, one pitch on every side, and the
/// height of its eaves. It is called "roof", and the next "roof 2". `figures` are the tool's
/// pitch, eave height and overhang, as typed.
fn roof_over(doc: &mut Doc, corners: &[[f64; 2]], figures: [&str; 3], source: &str) -> Result<String, String> {
    use buildos_world::{solve, Footprint, Rise, Val};
    let [pitch, eaves, overhang] = figures;
    let rise = units::parse_pitch(pitch)?;
    let (len, unit) = units::parse_length(eaves)?;
    let (out_len, out_unit) = units::parse_length(overhang)?;
    let out = out_len.feet(out_unit)?;
    let mut corners = corners.to_vec();
    let twice_area: f64 = (0..corners.len()).map(|i| corners[i][0] * corners[(i + 1) % corners.len()][1] - corners[(i + 1) % corners.len()][0] * corners[i][1]).sum();
    if twice_area < 0.0 {
        corners.reverse();
    }
    let (points, loose) = eave_line(doc, &corners, out);
    // What the overhang is, and from what, is said with the outline it is in, which stays Assumed.
    let sides = format!("{loose} side{}", if loose == 1 { "" } else { "s" });
    let from = if loose == corners.len() { "the line clicked" } else { "the walls' outside face" };
    let (said, mut held) = if out == 0.0 {
        ("no overhang".to_string(), format!("no overhang from {from}"))
    } else {
        (format!("overhang {overhang}"), format!("overhang {overhang} from {from}, {}", if overhang == OVERHANG_START { "the tool's starting figure" } else { "typed" }))
    };
    let mut note = String::new();
    if loose > 0 && loose < corners.len() {
        held.push_str(&format!("; no wall under {sides}, worked from the line clicked"));
        note = format!("\nNo wall under {sides}: worked from the line clicked.");
    }
    let entered = |x| Val { value: Some(x), unit: units::PITCH.into(), status: Status::Assumed, source: source.to_string() };
    let footprint = Footprint {
        // The figure in the tool's field, as sure as what is drawn (call 505).
        overhang: Some(Val { value: Some(out_len), unit: out_unit.into(), status: Status::Assumed, source: held.clone() }),
        height_above_plate: None,
        edges: points.iter().map(|_| entered(Rise::Pitch(rise))).collect(),
        points: Val { value: Some(points), unit: units::FT.into(), status: Status::Assumed, source: format!("{source}; {held}") },
        eave_height: Val { value: Some(len), unit: unit.into(), status: Status::Assumed, source: source.to_string() },
    };
    // A name the job has of anything else (a level called "roof") is not taken again: nobody typed this one (call 505).
    let taken: Vec<String> = {
        let root = doc.job.world.get::<buildos_world::Node>(doc.job.root()).map(|n| n.path.clone());
        let mut q = doc.job.world.query::<(&buildos_world::Node, &Kind)>();
        q.iter(&doc.job.world).filter(|(n, k)| **k == Kind::Roof || n.parent == root).map(|(n, _)| n.name.clone()).collect()
    };
    let name = if taken.iter().any(|n| n == "roof") { (2..).map(|n| format!("roof {n}")).find(|n| !taken.contains(n)).unwrap_or_else(|| "roof".to_string()) } else { "roof".to_string() };
    // A roof drawn over ground another roof is over is taken here, a dormer or a porch under an eave being drawn this way, and
    // said: the command line refuses it until `--over` is given, and the window has no word for that yet (call 546).
    let (path, report) = solve::new_roof_over(&mut doc.job, &name, footprint)?;
    for twice in report.notes.iter().filter(|n| n.ends_with("is roofed twice")) {
        note.push_str(&format!("\n{twice}."));
    }
    doc.roof = Some(path.clone());
    doc.job.derive();
    let made: Vec<String> = std::iter::once(path.clone()).chain(report.added.iter().cloned()).collect();
    Ok(format!("Added {path}: {} plane{}, {pitch} on every side, eaves at {eaves}, {said}.{note}{}", report.planes, if report.planes == 1 { "" } else { "s" }, priced_said(doc, &made)))
}

/// The name typed for a room, after a point inside it was picked.
pub fn room_named(doc: &mut Doc, text: &str) {
    let (at, storey) = (doc.draw.picked.last().copied(), doc.show.storey.clone());
    let traced = doc.draw.traced.take().unwrap_or_else(|| SOURCE.to_string());
    doc.draw.picked.clear();
    let made = match (at, storey) {
        (Some(at), Some(storey)) if !text.trim().is_empty() => ed::room(&mut doc.job, &storey, text.trim(), at, how(&traced)),
        (Some(_), Some(_)) => Err("a room has a name. Type it, like Kitchen.".to_string()),
        _ => Err("click inside the room first".to_string()),
    };
    match made {
        Ok(path) => {
            doc.job.derive();
            doc.edit("drew a room");
            // What it came to is said with it: a room that took the whole floor
            // because its walls do not close is seen here, at once, and not three
            // rooms later (J22A-2). The figure is the model's.
            let area = doc.job.find(&path).and_then(|e| doc.job.world.get::<buildos_world::Measure>(e)).and_then(|m| m.0.get("floor_area").cloned());
            let said = match area.as_ref().map(|d| (d.value, d.note.as_str())) {
                Some((Some(x), _)) => format!("{} SF inside its walls. If that is more than the room, a wall round it does not close: draw it to meet. Click inside the next room, or Esc.", buildos_world::view::figure(x, 2)),
                // The model's own sentence names the room and what to do (call 169).
                Some((None, why)) if why.contains(" has no area yet: ") => why.to_string(),
                Some((None, why)) if !why.is_empty() => format!("It has no area yet: {why}."),
                _ => "Click inside the next one, or Esc.".to_string(),
            };
            let priced = priced_said(doc, std::slice::from_ref(&path));
            doc.say(Tone::Done, format!("Added room {:?}: {said}{priced}", text.trim()));
        }
        Err(why) => cant(doc, "add the room", why),
    }
    doc.redraw();
}

/// The dimension typed for a drawing's scale, after its two ends were picked. The
/// dimension is read off the drawing, so the scale is Assumed.
pub fn scale_entered(doc: &mut Doc, text: &str) {
    let picked = doc.draw.picked.clone();
    doc.draw.picked.clear();
    doc.draw.tool = None;
    let made = match (picked.as_slice(), doc.show.storey.clone()) {
        ([a, b], Some(storey)) => match crate::plans::under(doc, &storey, *a) {
            None => Err("the first point is not on a drawing".to_string()),
            Some(l) => {
                let (from, to) = (l.on_page(*a), l.on_page(*b));
                buildos_world::plans::calibrate(&mut doc.job, &l.path, from, to, text, ed::Entered { status: Status::Assumed, source: "read off the drawing" }).map(|done| {
                    // The scale first, as a drawing says it (1/4" = 1'-0"): contract 473M point 6.
                    let scale = crate::plans::laid(&mut doc.job).into_iter().find(|d| d.path == l.path).and_then(|d| d.scale_said()).map(|s| format!("Scale set: {s}.")).unwrap_or_else(|| "Scale set.".into());
                    let measured = format!("Measured {} between the two points on {}; the drawing is {} wide.", text.trim(), l.name, units::feet_as_ft_in(l.drawing.size[0] * done.feet_per_unit, 16));
                    let mut said = format!("{scale} {measured}");
                    if !done.left_at_earlier_scale.is_empty() {
                        let one = done.left_at_earlier_scale.len() == 1;
                        said = format!("{scale} Not moved: {} traced at the scale before. Check {} against the sheet. {measured}", if one { "1 thing".to_string() } else { format!("{} things", done.left_at_earlier_scale.len()) }, if one { "it" } else { "them" });
                    }
                    (said, !done.left_at_earlier_scale.is_empty())
                })
            }
        },
        _ => Err("click the two ends of a dimension first".to_string()),
    };
    match made {
        Ok((said, warned)) => {
            doc.edit("set the scale");
            doc.framed = false;
            // What was left at the old scale is said the way a refusal is: it has to be seen.
            doc.say(if warned { Tone::Refused } else { Tone::Done }, said);
        }
        Err(why) => cant(doc, "set the scale", why),
    }
    doc.redraw();
}

/// Take the last step back, or with `redo` do it again.
pub fn step(doc: &mut Doc, redo: bool) {
    let stepped = if redo { doc.draw.history.redo(&mut doc.job) } else { doc.draw.history.undo(&mut doc.job) };
    match stepped {
        Ok(label) => {
            doc.draw.last_text = file::save(&mut doc.job);
            doc.edited = true;
            doc.draw.picked.clear();
            // What the step took away is no longer there to be selected, shown or drawn on.
            doc.let_go_of_what_is_gone();
            // And a roof the step brought back is taken up again: it was in the job
            // and priced, and not drawn until the job was opened again (J27A-22).
            if doc.roof.is_none() {
                doc.roof = doc.job.order.iter().find_map(|e| (doc.job.world.get::<Kind>(*e) == Some(&Kind::Roof)).then(|| doc.job.world.get::<buildos_world::Node>(*e).map(|n| n.path.clone())).flatten());
            }
            doc.carried = buildos_world::view::carried_now(&mut doc.job);
            // The panel of the tool in hand is measured again: a step can take the boxes it lists away (contracts 490S point 1, 498S point 2).
            doc.glass.tool_panel = None;
            let (said, tone) = stepped_said(doc, &label);
            doc.say(tone, format!("{}: {said}", if redo { "Redone" } else { "Undone" }));
        }
        Err(why) => cant(doc, if redo { "redo" } else { "undo" }, why),
    }
    doc.pointer = None;
    doc.hover = None;
    doc.redraw();
}

/// What a step taken back or done again is said to have been, with what it said then of clashes left out: whether the thing is clear is asked
/// of the model as it stands after the step (contract 490S point 8).
fn stepped_said(doc: &mut Doc, label: &str) -> (String, Tone) {
    const CLEAR: &str = "No clash";
    let Some(at) = [CLEAR, "Clashes with "].iter().filter_map(|w| label.find(w)).min() else { return (format!("{label}."), Tone::Done) };
    let did = label[..at].trim_end().trim_end_matches('.').to_string();
    // Only of the thing the step named, while it is the one picked.
    let named = doc.selected.clone().filter(|s| doc.job.find(s).and_then(|e| doc.job.world.get::<buildos_world::Node>(e)).is_some_and(|n| did.contains(&n.name)));
    match named.map(|path| crate::scene::in_what_now(doc, &path)) {
        Some(Some(what)) => (format!("{did}. Clashes with {what}."), Tone::Warned),
        Some(None) => (format!("{did}. {CLEAR}."), Tone::Done),
        None => (format!("{did}."), Tone::Done),
    }
}

/// What is said of a wall the work opens (call 160), in the window: whether it is bearing,
/// and what runs inside it. Said on screen it is Assumed, as every typed value is, until it
/// is looked at in the field.
pub fn said_of_wall(doc: &mut Doc, what: &str, word: &str) {
    let Some(sel) = doc.selected.clone() else { return cant(doc, "say it", "nothing is selected") };
    let name = doc.job.find(&sel).and_then(|e| doc.job.world.get::<buildos_world::Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| sel.clone());
    if word.is_empty() {
        return cant(doc, "say what is in the wall", "type it, like a 2 in drain, or nothing");
    }
    match doc.job.set(&sel, what, Some(word), Status::Assumed, crate::model::PRICED) {
        Ok(()) => {
            doc.job.derive();
            doc.edit(if what == "bearing" { "Bearing" } else { "In the wall" });
            let said = if what == "bearing" { format!("{name} is {word}") } else { format!("In {name}: {word}") };
            doc.say(Tone::Done, format!("{said}. Assumed: entered on screen, until it is looked at in the field."));
        }
        Err(why) => cant(doc, "say it", why),
    }
    doc.redraw();
}

/// One cost line taken off a thing (call 166), with whatever was entered on it. Says what
/// the line came to before it went, as the estimate had it. One step to undo.
pub fn take_line_off(doc: &mut Doc, path: &str, name: &str, description: &str) {
    doc.job.derive();
    let before = buildos_world::view::estimate(&mut doc.job);
    let was = before.lines.iter().find(|l| l.path == path && l.description == description).map(|l| (l.quantity.value, l.quantity.unit.clone(), l.amount.value));
    match doc.job.remove_line(path, description) {
        Ok(_) => {
            doc.job.derive();
            doc.edit("took a line off");
            let num = buildos_world::view::num;
            let stood = match was {
                Some((Some(q), unit, Some(amount))) => format!("{} {unit}, {}", num(q), buildos_world::view::money(amount)),
                Some((Some(q), unit, None)) => format!("{} {unit}, with no price on it", num(q)),
                _ => "its total Unknown".to_string(),
            };
            doc.say(Tone::Done, format!("Took {description:?} off {name}: {stood}. Undo puts it back."));
            doc.redraw();
        }
        Err(why) => cant(doc, "take the line off", why),
    }
}

/// Every wall (door, window, floor, footing) on the level this one is on, selected, this
/// one in hand (call 169). One click for "mark all the walls existing".
pub fn select_all_on_level(doc: &mut Doc, path: &str, kind: Kind) {
    let on = buildos_world::building::storeys_of(&mut doc.job);
    let Some(level) = on.get(path).cloned() else { return cant(doc, "select them", "it is on no level") };
    let mut same: Vec<String> = on.iter().filter(|(p, l)| **l == level && p.as_str() != path && doc.job.kind(p) == Some(kind)).map(|(p, _)| p.clone()).collect();
    same.sort();
    let name = buildos_world::building::storey_totals(&mut doc.job).into_iter().find(|s| s.path == level).map(|s| crate::panels::pretty(&s.name)).unwrap_or(level);
    let n = same.len() + 1;
    doc.choosing = false;
    let unmarked = doc.left_unmarked().map(|u| format!("\n{u}")).unwrap_or_default();
    doc.together = same;
    doc.selected = Some(path.to_string());
    let what = theme::kind_name(kind).to_lowercase();
    doc.say(Tone::Done, format!("Selected all {n} {what}{} on {name}. Work and Delete act on all of them; Esc lets go.{unmarked}", if n == 1 { "" } else { "s" }));
    doc.touch();
}

/// Said after a delete: what went, what went out of the price with it, and what the model says besides, a line each. Runs
/// left in two pieces have to be seen, as money that went does.
fn deleted_said(doc: &mut Doc, said: String, went: Option<String>, more: &[String], left: bool) {
    let tone = if went.is_some() || left { Tone::Warned } else { Tone::Done };
    let said = went.map_or(said.clone(), |went| format!("{said} {}", theme::capital(&went)));
    doc.say(tone, more.iter().fold(said, |said, m| format!("{said}\n{}.", theme::capital(m))));
}

/// The things of a list by name, the first five of a long one and how many more.
fn some_of(names: &[String]) -> String {
    match names.len() {
        0..=5 => names.join(", "),
        n => format!("{} and {} more", names[..5].join(", "), n - 5),
    }
}

/// Take what is selected out of the job.
pub fn delete(doc: &mut Doc) {
    // Several selected (call 169): all go, in one step that one Undo takes back.
    if !doc.together.is_empty() {
        let mut before = buildos_world::view::estimate(&mut doc.job);
        let (mut gone, mut more, mut left) = (Vec::new(), Vec::new(), false);
        // Fittings last: a fitting joins the run it cut, and a piece picked with it would take the piece that was not
        // picked along (call 484).
        let mut picked = doc.all_selected();
        picked.sort_by_key(|p| doc.job.kind(p) == Some(Kind::Fitting));
        let mut picked = picked.into_iter();
        while let Some(path) = picked.next() {
            if doc.job.find(&path).is_none() {
                continue;
            }
            match ed::take_out(&mut doc.job, &path, &mut before) {
                Ok(out) => {
                    gone.extend(out.went);
                    more.extend(out.open.into_iter().chain(out.said));
                    left |= out.left;
                }
                Err(why) => {
                    // One refused and the rest are not tried: each is said (contract 496T).
                    let untried: Vec<String> = picked.by_ref().filter(|p| doc.job.find(p).is_some()).collect();
                    let untried = (!untried.is_empty()).then(|| format!("Not tried: {}", some_of(&untried)));
                    if gone.is_empty() {
                        return cant(doc, "delete them", untried.map_or(why.clone(), |u| format!("{why}\n{u}.")));
                    }
                    more.push(format!("Not deleted: {why}"));
                    more.extend(untried);
                    left = true;
                    break;
                }
            }
        }
        let went = buildos_world::view::went_with_said(&before, &mut doc.job);
        doc.selected = None;
        doc.together.clear();
        doc.hover = None;
        doc.let_go_of_what_is_gone();
        doc.edit("deleted it");
        let said = format!("Deleted {}: {}.", buildos_world::view::so_many(gone.len(), "thing"), gone.join(", "));
        deleted_said(doc, said, went, &more, left);
        doc.redraw();
        return;
    }
    match doc.selected.clone() {
        None => cant(doc, "delete", "nothing is selected. Click what is to be deleted first."),
        Some(sel) => {
            // A drawing taken away leaves what was traced over it: how much is said.
            let traced = buildos_world::plans::traced_over(&mut doc.job, &sel).ok().map(|t| (doc.job.find(&sel).and_then(|e| doc.job.world.get::<buildos_world::Node>(e).map(|n| n.name.clone())).unwrap_or_default(), t.len()));
            // What is priced on it, and on what goes with it, is said as it goes.
            let mut before = buildos_world::view::estimate(&mut doc.job);
            match ed::take_out(&mut doc.job, &sel, &mut before) {
            Ok(ed::TakenOut { went: gone, said, left, open, .. }) => {
                let more: Vec<String> = open.into_iter().chain(said).collect();
                let went = buildos_world::view::went_with_said(&before, &mut doc.job);
                doc.selected = None;
                doc.hover = None;
                // A level deleted while it was on show alone, a roof, a thing in hand.
                doc.let_go_of_what_is_gone();
                doc.edit("deleted it");
                let said = match &traced {
                    Some((name, n)) if *n > 0 => format!("Deleted {name}. {} traced over it {} where {} and still {} so.", if *n == 1 { "1 thing".to_string() } else { format!("{n} things") }, if *n == 1 { "stays" } else { "stay" }, if *n == 1 { "it was" } else { "they were" }, if *n == 1 { "says" } else { "say" }),
                    // A roof takes its planes and their eaves, hips and ridges: named
                    // one by one they filled the card.
                    _ if gone.len() > 4 => format!("Deleted {}, and {} with it.", gone.last().cloned().unwrap_or_default(), buildos_world::view::so_many(gone.len() - 1, "thing")),
                    _ => format!("Deleted {}.", gone.join(", ")),
                };
                deleted_said(doc, said, went, &more, left);
            }
            Err(why) => cant(doc, "delete it", why),
            }
        }
    }
    doc.redraw();
}

/// Whether the pointer is over the model and not over a panel.
fn over_model(window: &Window, at: Vec2) -> bool {
    over_model_at(window, at)
}

/// What can be picked on the plan of a level: its walls and lines, and a drawing's own lines where its file has them (their ends, their
/// middles and their crossings are places to pick, as a wall's are), and the faces a scan's sheet shows. The pointer of the model window
/// and each half of the second window's catch on this one scene.
pub fn level_scene(job: &mut buildos_world::Job, snap_shot: &Snapshot, plans: &crate::plans::Plans, storey: &str, skip: Option<&str>) -> (snap::Scene, Vec<crate::plans::SheetFaces>) {
    let mut scene = snap::scene(job, storey, skip);
    let mut sheets = Vec::new();
    for l in snap_shot.drawings.iter().filter(|l| l.storey == storey) {
        if let Some(read) = plans.read.get(&l.path) {
            for line in &read.lines {
                scene.segment(l.on_plan(line[0]), l.on_plan(line[1]), None);
            }
            // A scan's sheet shows the faces of its walls: places to pick, and what a wall
            // traced over it is set by (call 190).
            if let Some(faces) = crate::plans::sheet_faces(l, read) {
                for f in &faces.faces {
                    scene.segment(f.line[0], f.line[1], None);
                }
                sheets.push(faces);
            }
        }
        // A drawn plan's lines are among the places to pick already; its walls' faces are what Face lays by.
        if let Some(faces) = plans.walls_of(l) {
            sheets.push(faces);
        }
    }
    (scene, sheets)
}

/// What the pointer catches on a plan, looking and not drawing: the corner, the end, the middle, the nearest point on a line (the model
/// window's own snaps with no tool in hand), `scale` being what a dot covers of the ground, in feet.
pub fn catch_at(scene: &snap::Scene, p: [f64; 2], scale: f64) -> snap::Found {
    let reach = snap::Reach { point: 10.0 * scale, line: 8.0 * scale };
    snap::snap(scene, p, reach, &[], false, &snap::Snaps::default())
}

/// The outside corners and faces of what the level's walls enclose, and the corners and faces of the run being drawn: places the
/// Wall tool picks, since that is the line it draws by (call 487).
fn own_faces(doc: &mut Doc, storey: &str, scene: &mut snap::Scene) {
    let mut lines: Vec<[[f64; 2]; 2]> = Vec::new();
    for outline in buildos_world::building::floor_outlines(&mut doc.job, storey).unwrap_or_default() {
        lines.extend((0..outline.outside.len()).map(|i| [outline.outside[i], outline.outside[(i + 1) % outline.outside.len()]]));
    }
    if let Some(run) = doc.draw.faced.clone().filter(|r| r.storey == storey && !r.centre && !r.closed) {
        lines.extend(face_lines(&run, &faces_of(doc, &run)));
    }
    for l in lines {
        scene.segment(l[0], l[1], None);
    }
}

/// Where the pointer is on the storey's floor, snapped, while a tool is in hand.
pub fn pointer(mut doc: ResMut<Doc>, snap_shot: Res<Snapshot>, plans: Res<crate::plans::Plans>, keys: Res<ButtonInput<KeyCode>>, windows: Query<&Window, With<PrimaryWindow>>, camera: Query<(&Camera, &GlobalTransform), With<MainCamera>>) {
    let doc = doc.bypass_change_detection();
    let (Some(tool), Some(storey), true) = (doc.draw.tool, doc.show.storey.clone(), doc.plan) else {
        doc.draw.found = None;
        return;
    };
    // While a length is being typed the direction it goes in stays where it was.
    if doc.entry.is_some() {
        return;
    }
    let (Ok(window), Ok((camera, at))) = (windows.single(), camera.single()) else { return };
    let Some(cursor) = window.cursor_position().filter(|c| over_model(window, *c)) else {
        doc.draw.found = None;
        return;
    };
    let elevation = snap_shot.storeys.iter().find(|s| s.path == storey).and_then(|s| s.elevation).unwrap_or(0.0);
    let floor = (elevation - doc.origin[2]) as f32;
    let on_floor = |cursor: Vec2| -> Option<[f64; 2]> {
        let ray = camera.viewport_to_world(at, cursor).ok()?;
        let down = ray.direction.y;
        if down.abs() < 1e-6 {
            return None;
        }
        let hit = ray.origin + *ray.direction * ((floor - ray.origin.y) / down);
        Some([doc.origin[0] + f64::from(hit.x), doc.origin[1] - f64::from(hit.z)])
    };
    let (Some(p), Some(beside)) = (on_floor(cursor), on_floor(cursor + Vec2::X)) else { return };
    let scale = ((beside[0] - p[0]).powi(2) + (beside[1] - p[1]).powi(2)).sqrt();
    let reach = snap::Reach { point: 10.0 * scale, line: 8.0 * scale };
    // The plan's scene, made again when what is drawn has changed. What is being moved
    // is left out of it: it does not snap to where it was.
    let skip = if tool == Tool::Move { doc.selected.clone() } else { None };
    let pages = plans.come_in();
    let by_faces = tool == Tool::Wall;
    if doc.draw.faces_in_scene != by_faces || !doc.draw.scene.as_ref().is_some_and(|(geometry, of, without, read, _)| *geometry == doc.geometry && *of == storey && *without == skip && *read == pages) {
        let (mut scene, sheets) = level_scene(&mut doc.job, &snap_shot, &plans, &storey, skip.as_deref());
        doc.draw.sheets = sheets;
        if by_faces {
            own_faces(doc, &storey, &mut scene);
        }
        doc.draw.faces_in_scene = by_faces;
        doc.draw.scene = Some((doc.geometry, storey.clone(), skip.clone(), pages, scene));
    }
    let Some((_, _, _, _, scene)) = &doc.draw.scene else { return };
    // A chain begun on another storey is not carried on here.
    let picked: &[[f64; 2]] = if doc.draw.picked_on.as_deref() == Some(storey.as_str()) { &doc.draw.picked } else { &[] };
    // Shift holds the next point square to the last: due east, west, north or south of it.
    let square = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let found = match tool {
        // A door or a window goes on a wall's line and nowhere else.
        Tool::Door | Tool::Window => snap::snap(scene, p, reach, &[], false, &snap::Snaps { nearest: true, ..snap::Snaps::none() }),
        Tool::Wall | Tool::RoomLine | Tool::Run(_) | Tool::Move => snap::snap(scene, p, reach, picked, square, &snap::Snaps::default()),
        // A roof's outline is drawn corner to corner, as a wall is.
        Tool::Roof => snap::snap(scene, p, reach, picked, square, &snap::Snaps::default()),
        // A floor and a room are a click anywhere inside: nothing to snap to.
        Tool::Floor | Tool::Room | Tool::Cabinets => snap::snap(scene, p, reach, &[], false, &snap::Snaps::none()),
        Tool::Thing(_) | Tool::Fitting | Tool::Join | Tool::Scale | Tool::LineUp => snap::snap(scene, p, reach, &[], false, &snap::Snaps::default()),
    };
    doc.pointer = Some([found.at[0], found.at[1], elevation]);
    doc.draw.scale = scale;
    if tool == Tool::Door {
        door_over(doc, found.source.as_deref());
        doc.draw.door_beside = Some(p);
        doc.draw.door_ahead = match &found.source {
            Some(wall) => door_ahead(doc, wall, found.at),
            None => None,
        };
    }
    if tool == Tool::Wall {
        let ahead = wall_ahead(doc, found.at);
        // The bar is laid out again where it reads differently, and not with every inch the pointer moves.
        let reads = |a: &Ahead| (a.by_face, a.inside, a.side.clone());
        let changed = doc.draw.ahead.as_ref().map(reads) != Some(reads(&ahead));
        doc.draw.ahead = Some(ahead);
        if changed {
            doc.touch();
        }
    }
    doc.draw.found = Some(found);
}

/// A click on the model with a tool in hand is a pick.
pub fn clicks(mut doc: ResMut<Doc>, mouse: Res<ButtonInput<MouseButton>>, windows: Query<&Window, With<PrimaryWindow>>) {
    // A press on what is to be moved, a drag and a release is a move (call 193, E): the press was the point
    // taken, and the release, further along, is where it goes. A release close to the press is a click, and
    // the next click says where it goes, as it always did.
    if mouse.just_released(MouseButton::Left) {
        if let Some(from) = doc.draw.pressed_at.take() {
            let to = windows.single().ok().and_then(|w| w.cursor_position());
            if doc.draw.tool == Some(Tool::Move) && doc.draw.picked.len() == 1 && doc.entry.is_none() && to.is_some_and(|c| c.distance(from) > 8.0) {
                match doc.draw.found.clone() {
                    Some(found) => pick(&mut doc, found.at, found.source),
                    // Let go over a panel: no place on the plan to take.
                    None => {
                        doc.say(Tone::Ask, "Move: released over a panel. Click where it goes, or drag again.");
                        doc.touch();
                    }
                }
            }
        }
    }
    if mouse.just_pressed(MouseButton::Left) && doc.draw.swallow {
        doc.bypass_change_detection().draw.swallow = false;
    }
    // A click on the model while a tool's sizes are still open places nothing, and
    // says so (J18-2): it is never a click that does nothing.
    if mouse.just_pressed(MouseButton::Left) {
        if let Some((Entry::Settings(tool), _)) = doc.entry.clone() {
            if windows.single().ok().and_then(|w| w.cursor_position().map(|c| over_model(w, c))).unwrap_or(false) {
                // Every field still empty, the one being typed in too if nothing is in
                // it yet (call 86: it named the others and left that one out).
                let typed_so_far = doc.entry.as_ref().map(|(_, t)| t.trim().is_empty()).unwrap_or(true);
                let empty = doc.form.iter().enumerate().filter(|(i, v)| if *i == doc.form_at { typed_so_far } else { v.is_empty() }).map(|(i, _)| tool.fields()[i].0).collect::<Vec<_>>();
                doc.say(Tone::Ask, format!("Nothing was placed: the {}'s sizes are still open. {}Press Enter first, then click.", tool.name().to_lowercase(), if empty.is_empty() { String::new() } else { format!("Still to be typed: {}. ", empty.join(", ")) }));
                doc.touch();
            }
        }
    }
    // A click on the plan with a length typed and not yet entered places nothing either:
    // that is said (call 86, R21-8).
    if mouse.just_pressed(MouseButton::Left) && doc.draw.tool.is_some() && matches!(doc.entry, Some((Entry::Length, _))) && windows.single().ok().and_then(|w| w.cursor_position().map(|c| over_model(w, c))).unwrap_or(false) {
        doc.say(Tone::Ask, "Nothing was placed: the length typed is not set yet. Press Enter to go that far toward the pointer, or Esc to let the length go.");
        doc.touch();
    }
    // The same while a run's boxes are being typed (call 156).
    if mouse.just_pressed(MouseButton::Left) && doc.draw.tool == Some(Tool::Cabinets) && matches!(doc.entry, Some((Entry::Cabinets, _))) && windows.single().ok().and_then(|w| w.cursor_position().map(|c| over_model(w, c))).unwrap_or(false) {
        doc.say(Tone::Ask, "Nothing was set: the run's boxes are not entered yet. Press Enter to set the run, or Esc to let it go, then click the next wall.");
        doc.touch();
    }
    if !mouse.just_pressed(MouseButton::Left) || doc.draw.tool.is_none() || doc.entry.is_some() || !doc.plan {
        return;
    }
    let Ok(window) = windows.single() else { return };
    if !window.cursor_position().is_some_and(|c| over_model(window, c)) {
        return;
    }
    let Some(found) = doc.draw.found.clone() else { return };
    let from_here = doc.draw.tool == Some(Tool::Move) && doc.draw.picked.is_empty();
    pick(&mut doc, found.at, found.source);
    doc.draw.pressed_at = if from_here && doc.draw.picked.len() == 1 { window.cursor_position() } else { None };
}

/// The frame begins: nothing has been said in it yet. (What a later part of the last
/// frame said is not what the next step is remembered by.)
pub fn frame_begins(mut doc: ResMut<Doc>) {
    if doc.draw.said.is_some() {
        doc.bypass_change_detection().draw.said = None;
    }
}

/// Each edit the window has made since the last look becomes a step that can be undone.
pub fn record(mut doc: ResMut<Doc>) {
    if doc.draw.edits == doc.draw.seen {
        return;
    }
    let doc = &mut *doc;
    doc.draw.seen = doc.draw.edits;
    let before = std::mem::take(&mut doc.draw.last_text);
    // The step is remembered by what the window said as it was made ("Plane 1: unit
    // cost of "Asphalt shingles" set to $105.00"), its first line; where nothing was
    // said, by the short name of what was done.
    let label = match doc.draw.said.take().as_deref().and_then(|m| m.lines().next()).map(str::trim) {
        Some(line) if !line.is_empty() => line.trim_end_matches('.').to_string(),
        _ => doc.draw.label.clone(),
    };
    doc.draw.history.record(&label, before, &mut doc.job);
    doc.draw.last_text = file::save(&mut doc.job);
}

/// What is being drawn, drawn: the points picked, the line to where the next would land,
/// and a mark there.
pub fn preview(doc: Res<Doc>, snap_shot: Res<Snapshot>, mut lines: Gizmos<Highlight>, mut fine: Gizmos<crate::scene::GridLines>) {
    let (Some(_), Some(storey)) = (doc.draw.tool, doc.show.storey.as_ref()) else { return };
    // Points picked on another storey are not this storey's to show.
    let picked: &[[f64; 2]] = if doc.draw.picked_on.as_ref() == Some(storey) { &doc.draw.picked } else { &[] };
    let elevation = snap_shot.storeys.iter().find(|s| s.path == *storey).and_then(|s| s.elevation).unwrap_or(0.0);
    let o = doc.origin;
    let place = |p: [f64; 2]| Vec3::new((p[0] - o[0]) as f32, (elevation - o[2]) as f32 + 0.3, -(p[1] - o[1]) as f32);
    let ink = theme::accent();
    // With the Wall tool up over a scan, or over a drawn plan by its face, the faces a click will land on are drawn as fine
    // lines (call 193, G; contract 452C); and so are the two faces of the wall the next click lays (call 487).
    if doc.draw.tool == Some(Tool::Wall) {
        let by_face = doc.draw.ahead.as_ref().map_or(doc.draw.face_choice != Some(false), |a| a.by_face);
        for l in doc.draw.ahead.iter().filter(|_| doc.draw.found.is_some()).flat_map(|a| &a.faces) {
            fine.line(place(l[0]), place(l[1]), ink);
        }
        let shown = |path: &str| by_face || snap_shot.drawings.iter().any(|l| l.path == path && crate::plans::is_scan(l));
        for sheet in doc.draw.sheets.iter().filter(|s| shown(&s.path)) {
            for f in &sheet.faces {
                fine.line(place(f.line[0]), place(f.line[1]), ink.with_alpha(0.8));
            }
        }
    }
    for pair in picked.windows(2) {
        lines.line(place(pair[0]), place(pair[1]), ink);
    }
    let Some(found) = &doc.draw.found else { return };
    let at = place(found.at);
    // A door follows the pointer as it will be set, with its swing (contract 485O), drawn by the rule a door on the plan is.
    if let (Some(Tool::Door), Some(DoorAhead { hinge, opens, span: Some(c), .. })) = (doc.draw.tool, doc.draw.door_ahead) {
        let as_set = crate::scene::PlanOpening::Swings { first: hinge == Hinge::First, opens: Vec3::new(opens[0] as f32, 0.0, -opens[1] as f32) };
        let drawn = crate::scene::on_plan(c.map(place), as_set);
        for (a, b) in &drawn.solid {
            lines.line(*a, *b, ink);
        }
        for (a, b) in &drawn.fine {
            fine.line(*a, *b, ink);
        }
    }
    if let Some(last) = picked.last() {
        lines.line(place(*last), at, ink);
    }
    // The mark: a cross where nothing was snapped to, a square where something was.
    let r = (doc.draw.scale * 7.0) as f32;
    if found.kind == snap::SnapKind::Free {
        lines.line(at - Vec3::X * r, at + Vec3::X * r, ink);
        lines.line(at - Vec3::Z * r, at + Vec3::Z * r, ink);
    } else {
        let corners = [Vec3::new(-r, 0.0, -r), Vec3::new(r, 0.0, -r), Vec3::new(r, 0.0, r), Vec3::new(-r, 0.0, r)];
        for i in 0..4 {
            lines.line(at + corners[i], at + corners[(i + 1) % 4], ink);
        }
    }
}

/// Contract 487R: a roof drawn in the window has eaves. The house is made up: 6 in walls 8 ft high on center lines 40 ft by 26 ft,
/// so 40.5 by 26.5 to their outside faces, and with 1 ft of overhang an eave line 42.5 by 28.5.
#[cfg(test)]
mod w487r_tests {
    use super::*;
    use buildos_world::{building, roof, solve, trim, Footprint, Measure, Node, Rise, Val};

    const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

    fn walled(ring: &[[f64; 2]]) -> Doc {
        let mut doc = crate::build_doc("/nonexistent/w487r-test.json".to_string(), None).expect("a new job");
        doc.draw.priced.clear();
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "8 ft", HOW).expect("a level");
        let of = ed::wall_type_for(&mut doc.job, "6 in", HOW).expect("a wall type");
        if !ring.is_empty() {
            ed::walls(&mut doc.job, &level, &of, ring, true, ed::Top::Height("8 ft"), HOW).expect("the walls");
        }
        doc.job.derive();
        doc.show.storey = Some(level);
        doc
    }

    const BOX: [[f64; 2]; 4] = [[0.0, 0.0], [40.0, 0.0], [40.0, 26.0], [0.0, 26.0]];

    /// The tool put in hand as a person does it, its three figures entered, and each corner clicked, the first again to close.
    fn drawn(doc: &mut Doc, figures: [&str; 3], corners: &[[f64; 2]]) -> String {
        begin(doc, Tool::Roof, true);
        settings_entered(doc, Tool::Roof, &figures.map(str::to_string));
        assert_eq!(doc.draw.tool, Some(Tool::Roof), "{}", doc.message);
        for at in corners.iter().chain(corners.first()) {
            pick(doc, *at, None);
            assert!(!doc.message.starts_with("Can't"), "{}", doc.message);
        }
        doc.roof.clone().expect("a roof")
    }

    /// What the estimate prices of a job's roof: the lengths of each kind and the area, to a hundredth.
    fn priced_of(job: &mut buildos_world::Job) -> std::collections::BTreeMap<String, f64> {
        job.derive();
        let mut out = std::collections::BTreeMap::new();
        let mut q = job.world.query::<(&Kind, &Measure)>();
        for (kind, m) in q.iter(&job.world) {
            let name = if *kind == Kind::RoofPlane { "surface_area" } else { "true_length" };
            if *kind == Kind::RoofPlane || matches!(kind, Kind::Eave | Kind::Rake | Kind::Ridge | Kind::Hip | Kind::Valley) {
                *out.entry(format!("{kind:?}")).or_insert(0.0) += m.0[name].value.expect("a figure");
            }
        }
        out.values_mut().for_each(|x| *x = (*x * 100.0).round() / 100.0);
        out
    }

    fn by_hand(figures: &[(&str, f64)]) -> std::collections::BTreeMap<String, f64> {
        figures.iter().map(|(k, x)| (k.to_string(), *x)).collect()
    }

    /// The roof the command line's `roof` verb makes of these corners (`solve::new_roof`), alone in a job.
    fn by_the_verb(points: &[[f64; 2]], eave: &str) -> std::collections::BTreeMap<String, f64> {
        let mut doc = walled(&[]);
        let known = |x| Val { value: Some(x), unit: units::PITCH.into(), status: Status::Assumed, source: "made-up plan".to_string() };
        let (len, unit) = units::parse_length(eave).expect("a height");
        let footprint = Footprint {
            overhang: None,
            height_above_plate: None,
            edges: points.iter().map(|_| known(Rise::Pitch(6.0))).collect(),
            points: Val { value: Some(points.to_vec()), unit: units::FT.into(), status: Status::Assumed, source: "made-up plan".to_string() },
            eave_height: Val { value: Some(len), unit: unit.into(), status: Status::Assumed, source: "made-up plan".to_string() },
        };
        solve::new_roof(&mut doc.job, "roof", footprint).expect("a roof");
        priced_of(&mut doc.job)
    }

    /// The overhang the model works at each eave and rake, from the walls' outside faces.
    fn overhangs(doc: &mut Doc) -> Vec<Option<f64>> {
        trim::figures(&mut doc.job).into_iter().filter(|f| f.name == trim::OVERHANG).map(|f| f.figure.value.map(|x| (x * 10_000.0).round() / 10_000.0)).collect()
    }

    fn outline(doc: &mut Doc, roof: &str) -> Val<Vec<[f64; 2]>> {
        doc.job.find(roof).and_then(|e| doc.job.world.get::<Footprint>(e)).expect("its outline").points.clone()
    }

    /// How far each wall's top, at its outside face, is under the roofing over it, at its ends and its middle: from what the scene
    /// draws the two from. None where there is no roofing over it.
    fn tops_under(doc: &mut Doc, out: f64) -> Vec<Option<f64>> {
        let planes = roof::solid_planes(&mut doc.job).0;
        let walls = building::placements(&mut doc.job).0;
        let mut under = Vec::new();
        for w in &walls {
            let building::Shape::Wall { a, b, base, height, .. } = &w.shape else { continue };
            let long = (b[0] - a[0]).hypot(b[1] - a[1]);
            // The walls run round counter-clockwise: the outside is to the right.
            let n = [(b[1] - a[1]) / long * out, -(b[0] - a[0]) / long * out];
            for t in [0.0, 0.5, 1.0] {
                let p = [a[0] + (b[0] - a[0]) * t + n[0], a[1] + (b[1] - a[1]) * t + n[1]];
                let over = planes.iter().filter(|q| buildos_world::geom::point_to_outline(p, &q.points) < 1.0e-6 || inside(&q.points, p)).map(|q| q.height_at(p)).reduce(f64::max);
                under.push(over.map(|z| z - (base + height)));
            }
        }
        under
    }

    fn inside(ring: &[[f64; 2]], p: [f64; 2]) -> bool {
        (0..ring.len()).filter(|&i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        }).count() % 2 == 1
    }

    /// The tool's bar has the overhang beside the pitch and the eave height, opening on 1 ft; it takes a length as any length
    /// field does, nothing at all included, and asks for the unit of a number with none.
    #[test]
    fn the_roof_tool_asks_the_overhang_and_opens_on_a_foot() {
        assert_eq!(Tool::Roof.fields(), &[("Pitch", "6:12"), ("Eave height", "8 ft"), ("Overhang", "1 ft")]);
        let mut doc = walled(&BOX);
        begin(&mut doc, Tool::Roof, true);
        assert_eq!(doc.form, vec!["", "", "1 ft"]);
        let typed = |over: &str| checked(Tool::Roof, &["6:12".to_string(), "8 ft".to_string(), over.to_string()]);
        for good in ["1 ft", "1'", "16 in", "1' 4\"", "12 in", "1.333 ft", "0", "0 ft"] {
            assert!(typed(good).is_ok(), "{good}: {:?}", typed(good));
        }
        let why = |over: &str| typed(over).expect_err("refused");
        assert_eq!(why("12").0, 2);
        assert!(why("12").1.contains("is it 12 ft or 12 in"), "{}", why("12").1);
        assert_eq!((why("-1 ft").0, why("").0), (2, 2));
    }

    /// 42.5 x 28.5 = 1,211.25 SF on plan, x 1.118034 = 1,354.22; the eaves 2 x (42.5 + 28.5) = 142; the ridge 42.5 - 28.5 = 14; each
    /// hip 14.25 x 1.5 = 21.375, four 85.5. The same wherever on the walls the corners were clicked, and either way round.
    #[test]
    fn the_eave_is_the_walls_outside_face_and_the_overhang() {
        let hand = by_hand(&[("Eave", 142.0), ("Hip", 85.5), ("Ridge", 14.0), ("RoofPlane", 1354.22)]);
        let ring = |d: f64| BOX.map(|p| [if p[0] == 0.0 { -d } else { p[0] + d }, if p[1] == 0.0 { -d } else { p[1] + d }]);
        let backwards = { let mut r = ring(0.25); r.reverse(); r };
        for clicked in [ring(0.0), ring(0.25), ring(-0.25), backwards] {
            let mut doc = walled(&BOX);
            drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &clicked);
            assert_eq!(priced_of(&mut doc.job), hand, "clicked at {clicked:?}");
            assert_eq!(overhangs(&mut doc), vec![Some(1.0); 4]);
        }
        assert_eq!(by_the_verb(&[[-1.25, -1.25], [41.25, -1.25], [41.25, 27.25], [-1.25, 27.25]], "8 ft"), hand);
        // 1 ft 4 in typed: 43.1667 by 29.1667.
        let mut doc = walled(&BOX);
        drawn(&mut doc, ["6:12", "8 ft", "16 in"], &BOX);
        assert_eq!(priced_of(&mut doc.job)["Eave"], 144.67);
        assert_eq!(overhangs(&mut doc), vec![Some(1.3333); 4]);
    }

    /// Walls held by the outside face of their finish, run round clockwise so that their outside is the building's: the lines
    /// are the outside, 40 by 26, whatever the walls' thickness, and the eave line 42 by 28.
    #[test]
    fn walls_held_by_their_outside_face_carry_the_eave_from_it() {
        let mut doc = walled(&[[0.0, 0.0], [0.0, 26.0], [40.0, 26.0], [40.0, 0.0]]);
        for e in doc.job.order.clone() {
            if let Some(mut w) = doc.job.world.get_mut::<buildos_world::Wall>(e) {
                w.location = buildos_world::Location::ExteriorFinish;
            }
        }
        doc.job.derive();
        let roof = drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &BOX);
        assert_eq!(outline(&mut doc, &roof).value.unwrap(), vec![[-1.0, -1.0], [41.0, -1.0], [41.0, 27.0], [-1.0, 27.0]]);
        assert_eq!(overhangs(&mut doc), vec![Some(1.0); 4]);
    }

    /// The first job on a real plan as the walls are laid today, on center lines 41' 3" by 23' 11": 41.75 by 24.4167 outside, the
    /// eaves 43.75 by 26.4167. 1,155.73 x 1.118034 = 1,292.14 SF; the ridge 17.33; hips 4 x 13.2083 x 1.5 = 79.25; eaves 140.33.
    /// With the walls' outside faces 41' 3" by 23' 11" (contract 452C5): 43.25 by 25.9167, 1,253.20 SF, hips 77.75, eaves 138.33.
    #[test]
    fn the_first_jobs_roof_by_hand() {
        let d = 23.0 + 11.0 / 12.0;
        let mut doc = walled(&[[0.0, 0.0], [41.25, 0.0], [41.25, d], [0.0, d]]);
        drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &[[0.0, 0.0], [41.25, 0.0], [41.25, 23.9167], [0.0, 23.9167]]);
        assert_eq!(priced_of(&mut doc.job), by_hand(&[("Eave", 140.33), ("Hip", 79.25), ("Ridge", 17.33), ("RoofPlane", 1292.14)]));
        let mut doc = walled(&[[0.25, 0.25], [41.0, 0.25], [41.0, d - 0.25], [0.25, d - 0.25]]);
        drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &[[0.0, 0.0], [41.25, 0.0], [41.25, 23.9167], [0.0, 23.9167]]);
        assert_eq!(priced_of(&mut doc.job), by_hand(&[("Eave", 138.33), ("Hip", 77.75), ("Ridge", 17.33), ("RoofPlane", 1253.2)]));
    }

    /// No wall's top stands above the roofing: with 1 ft at 6:12 it is 6 in under it at the outside face, and at a gable's rake
    /// no less. A fascia priced on the eaves runs their whole length, 142 LF, and the
    /// soffit under each is as wide as the overhang, 1 ft.
    #[test]
    fn no_wall_top_stands_above_the_roofing() {
        let mut doc = walled(&BOX);
        let roof = drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &BOX);
        for under in tops_under(&mut doc, 0.25) {
            assert!((under.expect("roofing over every wall") - 0.5).abs() < 1.0e-6, "{under:?}");
        }
        let eaves: Vec<String> = doc.job.order.iter().filter(|e| doc.job.world.get::<Kind>(**e) == Some(&Kind::Eave)).map(|e| doc.job.world.get::<Node>(*e).expect("named").path.clone()).collect();
        for e in &eaves {
            doc.job.add_line(e, "Fascia, 1x6", "true_length", Some(buildos_world::Class::Material), false).expect("a line");
            doc.job.add_line(e, "Soffit", "true_length * overhang", Some(buildos_world::Class::Material), false).expect("a line");
        }
        doc.job.derive();
        let laid = trim::pieces(&mut doc.job);
        let soffits: Vec<f64> = laid.iter().filter(|p| p.kind == trim::PieceKind::Soffit).map(|p| p.width).collect();
        assert!(soffits.len() == 4 && soffits.iter().all(|w| (w - 1.0).abs() < 1.0e-6), "{soffits:?}");
        let along: f64 = laid.iter().filter(|p| p.kind == trim::PieceKind::Fascia).map(|p| (0..3).map(|k| (p.to[k] - p.from[k]).powi(2)).sum::<f64>().sqrt()).sum();
        assert!((along - 142.0).abs() < 0.01, "{along}");
        // The west side made a gable.
        let gable = Val { value: Some(Rise::Gable), unit: String::new(), status: Status::Assumed, source: "made-up plan".to_string() };
        let edge = outline(&mut doc, &roof).value.expect("its corners").iter().position(|p| *p == [-1.25, 27.25]).expect("the northwest corner") + 1;
        solve::edit(&mut doc.job, &roof, solve::Change::Rise { edge, rise: gable }).expect("a gable");
        doc.job.derive();
        assert!(priced_of(&mut doc.job).contains_key("Rake"));
        assert!(tops_under(&mut doc, 0.25).iter().all(|u| u.is_some_and(|u| u > 0.49)), "{:?}", tops_under(&mut doc, 0.25));
    }

    /// No overhang is a roof to the outside face, 40.5 by 26.5, and is said: in the message, and on the roof's panel, which
    /// shows its outline with where it came from.
    #[test]
    fn no_overhang_is_allowed_and_said() {
        let mut doc = walled(&BOX);
        let roof = drawn(&mut doc, ["6:12", "8 ft", "0"], &BOX);
        assert!(doc.message.contains("no overhang"), "{}", doc.message);
        assert_eq!(priced_of(&mut doc.job)["Eave"], 134.0);
        assert!(tops_under(&mut doc, 0.25).iter().all(|u| u.is_some_and(|u| u > -1.0e-6)));
        let on_the_panel = buildos_world::view::elements(&mut doc.job).into_iter().find(|e| e.path == roof).expect("the roof").rows;
        assert!(on_the_panel.iter().any(|r| !r.derived && r.basis.contains("no overhang")), "{on_the_panel:?}");
    }

    /// The overhang is Assumed and says whether it is the starting figure or was typed; the list to verify asks the outline it is in.
    #[test]
    fn the_overhang_is_assumed_and_asked() {
        for (typed, said) in [("1 ft", "overhang 1 ft from the walls' outside face, the tool's starting figure"), ("16 in", "overhang 16 in from the walls' outside face, typed")] {
            let mut doc = walled(&BOX);
            let roof = drawn(&mut doc, ["6:12", "8 ft", typed], &BOX);
            let points = outline(&mut doc, &roof);
            assert_eq!(points.status, Status::Assumed);
            assert!(points.source.starts_with(SOURCE) && points.source.ends_with(said), "{}", points.source);
            assert!(doc.message.contains(&format!("overhang {typed}")), "{}", doc.message);
            let plane = doc.job.order.iter().find(|e| doc.job.world.get::<Kind>(**e) == Some(&Kind::RoofPlane)).and_then(|e| doc.job.world.get::<Node>(*e)).expect("a plane").path.clone();
            doc.job.add_line(&plane, "Roof sheathing", "surface_area", Some(buildos_world::Class::Material), false).expect("a line");
            doc.job.set_on_line(&plane, "unit_cost", Some("Roof sheathing"), Some("$2.00/SF"), Status::Known, "made-up price").expect("a price");
            doc.job.derive();
            let list = buildos_world::vif::vif(&mut doc.job);
            let asked = list.questions.iter().find(|q| q.path == roof).expect("the roof is asked");
            assert!(asked.values.iter().any(|v| v.0 == "footprint"), "{asked:?}");
        }
    }

    /// An L: center lines (0,0) (40,0) (40,14) (24,14) (24,26) (0,26). Every side goes out 1 ft 3 in, the inside corner to (25.25, 15.25).
    /// And a side with no wall under it: 1 ft from the line clicked, and said. A click in the middle of a wall leaves the eave straight.
    #[test]
    fn an_inside_corner_and_a_side_with_no_wall() {
        let ell = [[0.0, 0.0], [40.0, 0.0], [40.0, 14.0], [24.0, 14.0], [24.0, 26.0], [0.0, 26.0]];
        let mut doc = walled(&ell);
        let roof = drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &ell);
        assert_eq!(outline(&mut doc, &roof).value.unwrap(), vec![[-1.25, -1.25], [41.25, -1.25], [41.25, 15.25], [25.25, 15.25], [25.25, 27.25], [-1.25, 27.25]]);
        assert_eq!(overhangs(&mut doc), vec![Some(1.0); 6]);
        assert!(!outline(&mut doc, &roof).source.contains("no wall"));
        // A porch 8 ft past the east wall.
        let mut doc = walled(&BOX);
        let porch = [[0.0, 0.0], [48.0, 0.0], [48.0, 26.0], [0.0, 26.0]];
        let roof = drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &porch);
        let points = outline(&mut doc, &roof);
        assert_eq!(points.value.unwrap(), vec![[-1.25, -1.25], [49.0, -1.25], [49.0, 27.25], [-1.25, 27.25]]);
        assert!(points.source.ends_with("; no wall under 1 side, worked from the line clicked"), "{}", points.source);
        assert!(doc.message.contains("No wall under 1 side: worked from the line clicked."), "{}", doc.message);
        let mut doc = walled(&BOX);
        let roof = drawn(&mut doc, ["6:12", "8 ft", "1 ft"], &[[0.0, 0.0], [18.0, 0.0], [40.0, 0.0], [40.0, 26.0], [0.0, 26.0]]);
        assert_eq!(outline(&mut doc, &roof).value.unwrap(), vec![[-1.25, -1.25], [18.0, -1.25], [41.25, -1.25], [41.25, 27.25], [-1.25, 27.25]]);
        assert_eq!(overhangs(&mut doc), vec![Some(1.0); 5]);
    }
}

#[cfg(test)]
mod run_tests {
    use super::moved_by;

    #[test]
    fn a_run_laid_by_the_face_and_then_on_the_center_line_moved_3_in() {
        // The made-up house's south and east walls by the face (3 in outside), then on the faces' own lines.
        let before = [[[-0.25, -0.25], [30.25, -0.25]], [[30.25, -0.25], [30.25, 15.75]]];
        let after = [[[0.0, 0.0], [30.0, 0.0]], [[30.0, 0.0], [30.0, 15.75]]];
        let (count, far) = moved_by(&before, &after);
        assert_eq!(count, 2);
        assert!((far - 0.25).abs() < 1e-9, "{far}");
    }

    #[test]
    fn walls_that_stay_are_not_counted() {
        let same = [[[0.0, 0.0], [10.0, 0.0]]];
        assert_eq!(moved_by(&same, &same), (0, 0.0));
        // A wall that only ran on along itself: moved by how far its end went.
        let (count, far) = moved_by(&same, &[[[0.0, 0.0], [10.5, 0.0]]]);
        assert_eq!(count, 1);
        assert!((far - 0.5).abs() < 1e-9);
    }
}

/// Call 197 (points 10 to 13 and 16): the words the window gives, and where each is worked out.
#[cfg(test)]
mod w197_tests {
    use super::*;
    use buildos_world::value::Status;

    fn doc_with_a_wall() -> (Doc, String) {
        let mut doc = crate::build_doc("/nonexistent/w197-test.json".to_string(), None).expect("a new job");
        let how = ed::Entered { status: Status::Assumed, source: "made-up plan" };
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).expect("a level");
        let t = ed::wall_type_for(&mut doc.job, "6 in", how).expect("a wall type");
        ed::walls(&mut doc.job, &level, &t, &[[0.0, 0.0], [20.0, 0.0]], false, ed::Top::Height("9 ft"), how).expect("a wall");
        doc.job.derive();
        doc.show.storey = Some(level.clone());
        (doc, level)
    }

    #[test]
    fn a_corner_refused_says_where_the_run_still_starts() {
        let (mut doc, _) = doc_with_a_wall();
        doc.draw.tool = Some(Tool::Wall);
        doc.draw.settings.insert("Wall", vec!["6 in".to_string(), "9 ft".to_string()]);
        // A new wall laid along the one that stands: the model refuses it.
        pick(&mut doc, [4.0, 0.0], None);
        pick(&mut doc, [12.0, 0.0], None);
        assert!(doc.message.starts_with("Can't draw the wall:"), "{}", doc.message);
        assert!(doc.message.contains("The run of walls still starts at (4' 0\", 0' 0\"): click the next corner, or press Esc to let it go."), "{}", doc.message);
    }

    #[test]
    fn a_mark_asked_for_and_left_says_nothing_was_marked() {
        let (mut doc, _) = doc_with_a_wall();
        let wall = doc.job.order.iter().filter_map(|e| doc.job.world.get::<buildos_world::Node>(*e)).find(|n| n.path.starts_with("wall-")).map(|n| n.path.clone()).expect("the wall");
        doc.marking = Some((wall.clone(), buildos_world::WorkStatus::Demolish));
        doc.select("level-0002");
        assert!(doc.marking.is_none());
        assert!(doc.message.contains("was not marked to demolish: its question was left unanswered, and nothing was changed."), "{}", doc.message);
        // Nothing pending: nothing said of it.
        doc.select(&wall);
        assert!(!doc.message.contains("not marked"), "{}", doc.message);
    }

    #[test]
    fn what_an_assembly_changed_for_another_did_to_a_shared_line_is_said_in_the_command_lines_words() {
        let rewritten = vec![buildos_world::Rewritten { line: "Lap siding".into(), was: "200.00 SF".into(), now: "140.00 SF".into(), was_written: "net_area".into(), now_written: "net_area - net_area_below_wainscot".into() }];
        let left = vec![buildos_world::Left { line: "Corner boards".into(), has: "18.00 LF".into(), has_written: "2 * height".into(), would: "14.00 LF".into(), would_written: "2 * (height - wainscot)".into(), why: buildos_world::LeftAsIs::Entered }];
        let said = crate::shared_lines_said(&rewritten, &left);
        assert!(said.contains("1 line item it already had now reads as the new assembly's quantity, and kept its price, its waste and how it is ordered:\n  Lap siding: 200.00 SF to 140.00 SF"), "{said}");
        assert!(!said.contains("net_area"), "no formula (contract 490S point 13): {said}");
        assert!(said.contains("1 line item it already had was left as it is:\n  Corner boards: left as entered, 18.00 LF; the new assembly's is 14.00 LF"), "{said}");
        assert_eq!(crate::shared_lines_said(&[], &[]), "");
    }
}

/// Call 378: what a tool draws is priced as its card says. Left alone the card reads what the type of the size is priced as
/// and draws as before; picked, the type is the model's to find or make, and the pick is kept as the sizes are (call 380).
#[cfg(test)]
mod w378_tests {
    use super::*;
    use buildos_world::tables;

    const LAP: &str = "Exterior wall, 2x6, lap siding";
    const BRICK: &str = "Exterior wall, 2x6, brick veneer";

    fn doc_with_the_starter() -> Doc {
        let mut doc = crate::build_doc("/nonexistent/w378-test.json".to_string(), None).expect("a new job");
        // A new job starts each card on its pick (call 400); these tests hold a card left alone, as a job opened from a
        // file has it (call 442, point 2).
        doc.draw.priced.clear();
        let sheet = buildos_sheets::read(tables::STARTER_LIBRARY.as_bytes(), None).expect("the starter");
        tables::assemblies_in(&mut doc.job, &sheet.rows, Some(&sheet.numbers)).expect("the starter's assemblies");
        let how = ed::Entered { status: Status::Assumed, source: "made-up plan" };
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).expect("a level");
        doc.job.derive();
        doc.show.storey = Some(level);
        doc.draw.tool = Some(Tool::Wall);
        doc.draw.settings.insert("Wall", vec!["6 in".to_string(), "9 ft".to_string()]);
        doc
    }

    /// Contract 461W: the window's two workbook writers (the VIF list, and the estimate and its lenses) hand the job's name to the one
    /// place a workbook is set up to print. Every heading row is read back frozen by `demos/printing.sh` off the same writer.
    #[test]
    fn what_the_window_writes_out_has_the_job_at_the_foot_of_its_pages() {
        use crate::model::WriteOut;
        let mut doc = doc_with_the_starter();
        let dir = std::env::temp_dir().join(format!("{}-461w-window-{}", buildos_world::name::WORD, std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        doc.path = dir.join("oak.json");
        let named = buildos_world::export::title(&doc.job);
        assert!(!named.is_empty());
        for what in [WriteOut::Field, WriteOut::Workbook, WriteOut::Supplier, WriteOut::Subcontractor, WriteOut::Pm] {
            crate::bring::write_out(&mut doc, what);
            let bytes = std::fs::read(dir.join(format!("oak{}", what.ending()))).expect("written");
            let mut book = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("a workbook");
            let mut sheet = String::new();
            std::io::Read::read_to_string(&mut book.by_name("xl/worksheets/sheet1.xml").expect("a sheet"), &mut sheet).expect("text");
            assert!(sheet.contains(&format!("&amp;L{named}&amp;Rpage &amp;P of &amp;N</oddFooter>")), "{}", what.said());
            // The VIF list's headings are its first row: that row alone stays in sight (two were bold, the first question among them).
            assert!(what != WriteOut::Field || sheet.contains("<pane ySplit=\"1\""), "the VIF list");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn wall_type_names(doc: &mut Doc) -> Vec<(String, Option<String>)> {
        let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::WallType)>();
        let mut v: Vec<(String, Option<String>)> = q.iter(&doc.job.world).map(|(n, t)| (n.name.clone(), t.priced_as.clone())).collect();
        v.sort();
        v
    }

    fn sizes() -> Vec<String> {
        vec!["6 in".to_string(), "9 ft".to_string()]
    }

    #[test]
    fn the_card_left_alone_reads_not_priced_and_draws_as_before() {
        let mut doc = doc_with_the_starter();
        assert_eq!(card_reads(&mut doc, Tool::Wall, &sizes()), Some(None));
        assert_eq!(card_reads(&mut doc, Tool::Wall, &["six".to_string()]), None);
        assert_eq!(card_reads(&mut doc, Tool::Room, &[]), None);
        pick(&mut doc, [0.0, 0.0], None);
        pick(&mut doc, [20.0, 0.0], None);
        assert!(doc.message.starts_with("Added "), "{}", doc.message);
        assert_eq!(wall_type_names(&mut doc), vec![("6 in wall".to_string(), None)]);
    }

    #[test]
    fn a_pick_draws_by_a_type_of_the_size_and_the_make_up_and_is_kept_when_the_tool_is_taken_up_again() {
        let mut doc = doc_with_the_starter();
        card_priced_as(&mut doc, Tool::Wall, Some(LAP.to_string()));
        assert_eq!(card_reads(&mut doc, Tool::Wall, &sizes()), Some(Some(LAP.to_string())));
        pick(&mut doc, [0.0, 0.0], None);
        pick(&mut doc, [20.0, 0.0], None);
        assert!(doc.message.contains(&format!("priced as {LAP:?}, by its type \"{LAP}, 6 in\"")), "{}", doc.message);
        doc.draw.picked.clear();
        pick(&mut doc, [0.0, 10.0], None);
        pick(&mut doc, [20.0, 10.0], None);
        assert_eq!(wall_type_names(&mut doc), vec![(format!("{LAP}, 6 in"), Some(LAP.to_string()))]);
        card_priced_as(&mut doc, Tool::Wall, Some(BRICK.to_string()));
        doc.draw.picked.clear();
        pick(&mut doc, [0.0, 20.0], None);
        pick(&mut doc, [20.0, 20.0], None);
        card_priced_as(&mut doc, Tool::Wall, None);
        assert_eq!(card_reads(&mut doc, Tool::Wall, &sizes()), Some(None));
        doc.draw.picked.clear();
        pick(&mut doc, [0.0, 30.0], None);
        pick(&mut doc, [20.0, 30.0], None);
        assert_eq!(wall_type_names(&mut doc), vec![("6 in wall".to_string(), None), (format!("{BRICK}, 6 in"), Some(BRICK.to_string())), (format!("{LAP}, 6 in"), Some(LAP.to_string()))]);
        // Another tool taken up, then this one again: the pick is as it was left (call 380).
        start(&mut doc, Tool::Door);
        start(&mut doc, Tool::Wall);
        assert_eq!(doc.draw.priced.get("Wall"), Some(&None));
        assert_eq!(card_reads(&mut doc, Tool::Wall, &sizes()), Some(None));
        assert!(!doc.draw.pricing_open);
    }

    #[test]
    fn a_job_that_has_a_priced_type_and_a_card_not_touched_reads_what_the_type_is_priced_as() {
        let mut doc = doc_with_the_starter();
        let how = ed::Entered { status: Status::Assumed, source: "made-up plan" };
        ed::wall_type_priced(&mut doc.job, "6 in", Some(LAP), how).expect("a type priced as lap siding");
        start(&mut doc, Tool::Wall);
        assert!(!doc.draw.priced.contains_key("Wall"));
        assert_eq!(card_reads(&mut doc, Tool::Wall, &sizes()), Some(Some(LAP.to_string())));
        assert_eq!(card_reads(&mut doc, Tool::Wall, &["4 in".to_string(), "9 ft".to_string()]), Some(None));
    }
}

/// Contract 452C: Face over a drawn plan. The plan is 40 ft by 26 ft outside with 6 in walls and a partition whose two
/// lines are 15.5 and 16 ft east; its found walls' faces are written here by hand, each with the way its body does not lie.
#[cfg(test)]
mod w452c_tests {
    use super::*;
    use crate::plans::{SheetFace, SheetFaces};
    use buildos_world::plans as wp;

    const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

    fn traced_over_a_plan(thickness: &str) -> Doc {
        let mut doc = crate::build_doc("/nonexistent/w452c-test.json".to_string(), None).expect("a new job");
        doc.draw.priced.clear();
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
        let read = wp::Read { file: "plan.pdf", page: 1, bytes: 1, checksum: "0123456789abcdef", size: [1224.0, 792.0] };
        let sheet = wp::add(&mut doc.job, &level, "plan", read, HOW).expect("a drawing");
        wp::calibrate(&mut doc.job, &sheet, [180.0, 180.0], [900.0, 180.0], "40 ft", HOW).expect("its scale");
        wp::line_up(&mut doc.job, &sheet, [180.0, 180.0], [0.0, 0.0], HOW).expect("lined up");
        // The face from a to b, its wall's body to the right of the way it runs.
        let face = |a: [f64; 2], b: [f64; 2]| SheetFace { line: [a, b], room: Some(true), pair: None };
        let out = [[0.0, 0.0], [0.0, 26.0], [40.0, 26.0], [40.0, 0.0]];
        let inside = [[0.5, 0.5], [39.5, 0.5], [39.5, 25.5], [0.5, 25.5]];
        let mut faces: Vec<SheetFace> = (0..4).map(|i| face(out[i], out[(i + 1) % 4])).collect();
        faces.extend((0..4).map(|i| face(inside[i], inside[(i + 1) % 4])));
        faces.extend([face([15.5, 0.5], [15.5, 25.5]), face([16.0, 25.5], [16.0, 0.5])]);
        doc.draw.sheets = vec![SheetFaces { path: sheet, name: "plan".to_string(), faces }];
        doc.job.derive();
        doc.show.storey = Some(level);
        doc.draw.tool = Some(Tool::Wall);
        doc.draw.settings.insert("Wall", vec![thickness.to_string(), "9 ft".to_string()]);
        doc
    }

    fn lines(doc: &mut Doc) -> Vec<[[f64; 2]; 2]> {
        let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Wall)>();
        let mut v: Vec<(String, [[f64; 2]; 2])> = q.iter(&doc.job.world).map(|(n, w)| (n.path.clone(), w.line_ft().expect("a line"))).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v.into_iter().map(|w| w.1).collect()
    }

    fn figure(doc: &mut Doc, path: &str, name: &str) -> f64 {
        doc.job.derive();
        let e = doc.job.find(path).expect("it is there");
        let d = doc.job.world.get::<buildos_world::Measure>(e).expect("its figures").0[name].value.expect("a figure");
        (d * 100.0).round() / 100.0
    }

    fn outside(doc: &mut Doc) {
        for at in [[0.0, 0.0], [40.0, 0.0], [40.0, 26.0], [0.0, 26.0], [0.0, 0.0]] {
            pick(doc, at, None);
            assert!(!doc.message.starts_with("Can't"), "{}", doc.message);
        }
        doc.draw.picked.clear();
    }

    /// The corners clicked are the outside: the center lines are 3 in inside them, 39.5 by 25.5. The partition, up its
    /// west line from wall to wall, is on 15.75. The rooms are 15 by 25, 375 SF, and 23.5 by 25, 587.5 SF; the slab is
    /// 40 by 26, 1,040 SF.
    #[test]
    fn walls_traced_by_their_faces_over_a_drawn_plan_are_the_size_it_draws_them() {
        let mut doc = traced_over_a_plan("6 in");
        set_by(&mut doc, true);
        outside(&mut doc);
        assert_eq!(lines(&mut doc), vec![[[0.25, 0.25], [39.75, 0.25]], [[39.75, 0.25], [39.75, 25.75]], [[39.75, 25.75], [0.25, 25.75]], [[0.25, 25.75], [0.25, 0.25]]]);
        pick(&mut doc, [15.5, 0.5], None);
        pick(&mut doc, [15.5, 25.5], None);
        assert_eq!(lines(&mut doc)[4], [[15.75, 0.5], [15.75, 25.5]], "{}", doc.message);
        let level = doc.show.storey.clone().expect("the level");
        let west = ed::room(&mut doc.job, &level, "West", [8.0, 13.0], HOW).expect("a room");
        let east = ed::room(&mut doc.job, &level, "East", [28.0, 13.0], HOW).expect("a room");
        assert_eq!((figure(&mut doc, &west, "floor_area"), figure(&mut doc, &east, "floor_area")), (375.0, 587.5));
        doc.draw.tool = Some(Tool::Floor);
        doc.draw.settings.insert("Floor", vec!["4 in".to_string()]);
        pick(&mut doc, [8.0, 13.0], None);
        assert!(doc.message.contains("to the outside face of this level's walls"), "{}", doc.message);
        let slab = doc.job.order.iter().filter_map(|e| doc.job.world.get::<buildos_world::Node>(*e)).find(|n| n.path.starts_with("floor-")).map(|n| n.path.clone()).expect("the slab");
        assert_eq!((figure(&mut doc, &slab, "plan_area"), figure(&mut doc, &slab, "perimeter")), (1040.0, 132.0));
    }

    /// A type thinner than the plan draws the walls (4 in for 6): the faces clicked are still on their lines, and the
    /// partition, clicked to the inside lines drawn, runs on the 2 in to the walls that stand and closes both rooms:
    /// 15.5 - 4 in = 15.1667 by 26 - 8 in = 25.3333, 384.22 SF.
    #[test]
    fn a_partition_runs_on_to_a_wall_thinner_than_the_plan_draws_it() {
        let mut doc = traced_over_a_plan("4 in");
        set_by(&mut doc, true);
        outside(&mut doc);
        pick(&mut doc, [15.5, 0.5], None);
        pick(&mut doc, [15.5, 25.5], None);
        let level = doc.show.storey.clone().expect("the level");
        let west = ed::room(&mut doc.job, &level, "West", [8.0, 13.0], HOW).expect("a room");
        assert_eq!(figure(&mut doc, &west, "floor_area"), 384.22, "{:?}", lines(&mut doc));
    }

    /// No wall of the plan under the point: Face goes off, says why, and nothing is laid; the next click is by the center
    /// line, as the card then reads. The same where the second point is on another wall's line.
    #[test]
    fn face_goes_off_where_the_plan_has_no_wall_and_no_wall_is_laid() {
        let mut doc = traced_over_a_plan("6 in");
        set_by(&mut doc, true);
        pick(&mut doc, [28.0, 13.0], None);
        assert_eq!(doc.draw.face_choice, Some(false));
        assert!(doc.message.starts_with("Face is off: no wall of the plan lies under this point."), "{}", doc.message);
        assert!(lines(&mut doc).is_empty() && doc.draw.picked.is_empty());
        set_by(&mut doc, true);
        pick(&mut doc, [0.0, 0.0], None);
        pick(&mut doc, [40.0, 26.0], None);
        assert_eq!(doc.draw.face_choice, Some(false));
        assert!(doc.message.starts_with("Face is off: no wall of the plan runs between those two points."), "{}", doc.message);
        assert!(lines(&mut doc).is_empty());
        // Off the sheet, and on a level with no sheet, Face stays on: the line clicked is the face (call 487).
        set_by(&mut doc, true);
        doc.draw.picked.clear();
        pick(&mut doc, [500.0, 500.0], None);
        assert_eq!((doc.draw.face_choice, lines(&mut doc).len()), (Some(true), 0), "{}", doc.message);
        let upper = ed::storey(&mut doc.job, "Upper", "9 ft", "9 ft", HOW).expect("a level");
        doc.show.storey = Some(upper);
        set_by(&mut doc, true);
        assert_eq!(doc.draw.face_choice, Some(true));
        pick(&mut doc, [0.0, 0.0], None);
        pick(&mut doc, [10.0, 0.0], None);
        assert_eq!(lines(&mut doc), vec![[[0.0, 0.25], [10.0, 0.25]]], "{}", doc.message);
    }

    /// Centerline over a drawn plan is as it was: each wall's center on the line clicked. A choice not made is Face (call 487):
    /// the plan's line is the wall's outside, and its center is 3 in inside it.
    #[test]
    fn centerline_over_a_drawn_plan_is_as_it_was() {
        for (choice, north) in [(None, 0.25), (Some(false), 0.0)] {
            let mut doc = traced_over_a_plan("6 in");
            doc.draw.face_choice = choice;
            pick(&mut doc, [0.0, 0.0], None);
            pick(&mut doc, [40.0, 0.0], None);
            assert_eq!(lines(&mut doc), vec![[[0.0, north], [40.0, north]]]);
            assert!(!doc.message.contains("Face"), "{}", doc.message);
        }
    }

    /// "Other side" and Centerline lay the run again, as over a scan: 3 in outside the lines clicked, then on them.
    #[test]
    fn a_run_by_the_plans_faces_is_laid_again_the_other_ways() {
        let mut doc = traced_over_a_plan("6 in");
        set_by(&mut doc, true);
        outside(&mut doc);
        other_side(&mut doc);
        assert_eq!(lines(&mut doc)[0], [[-0.25, -0.25], [40.25, -0.25]], "{}", doc.message);
        set_by(&mut doc, false);
        assert_eq!(lines(&mut doc)[0], [[0.0, 0.0], [40.0, 0.0]], "{}", doc.message);
        assert!(!doc.message.contains("scan"), "{}", doc.message);
    }
}

/// Contract 452E: the Door tool offers the door of the wall it is over, until a person picks one.
#[cfg(test)]
mod w452e_tests {
    use super::*;

    /// A new job as the window starts one; a house 24 ft by 16 ft, every wall priced as an exterior wall, a partition at 12 ft.
    fn a_house_and_a_partition(path: &str) -> (Doc, Vec<String>) {
        let mut doc = crate::build_doc(path.to_string(), None).expect("a new job");
        let how = ed::Entered { status: Status::Assumed, source: "made-up plan" };
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).expect("a level");
        let t = ed::wall_type_priced(&mut doc.job, "6 in", Some("Exterior wall, 2x6, lap siding"), how).expect("a wall type");
        let mut walls = ed::walls(&mut doc.job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), how).expect("four walls");
        walls.extend(ed::walls(&mut doc.job, &level, &t, &[[12.0, 0.0], [12.0, 16.0]], false, ed::Top::Height("9 ft"), how).expect("a partition"));
        doc.job.derive();
        doc.show.storey = Some(level);
        doc.draw.tool = Some(Tool::Door);
        doc.draw.settings.insert("Door", vec!["3 ft".to_string(), "6 ft 8 in".to_string(), "0 ft".to_string()]);
        (doc, walls)
    }

    #[track_caller]
    fn a_door_is(doc: &mut Doc, at: [f64; 2], wall: &str, priced: &str) {
        pick(doc, at, Some(wall.to_string()));
        assert!(doc.message.contains(&format!("priced as {priced:?}")), "{}", doc.message);
    }

    #[test]
    fn a_door_is_the_door_of_its_wall_until_a_person_picks_one() {
        let (mut doc, w) = a_house_and_a_partition("/nonexistent/w452e-a.json");
        a_door_is(&mut doc, [12.0, 6.0], &w[4], "Interior door");
        a_door_is(&mut doc, [5.0, 0.0], &w[0], "Entry door");
        a_door_is(&mut doc, [12.0, 11.0], &w[4], "Interior door");
        // His own pick is kept for every wall, the one that is the starter's first pick too.
        card_priced_as(&mut doc, Tool::Door, Some("Interior door".to_string()));
        a_door_is(&mut doc, [18.0, 0.0], &w[0], "Interior door");
        card_priced_as(&mut doc, Tool::Door, Some("Entry door".to_string()));
        a_door_is(&mut doc, [12.0, 2.5], &w[4], "Entry door");
    }

    #[test]
    fn what_the_card_reads_over_a_wall_is_what_a_click_there_places() {
        let (mut doc, w) = a_house_and_a_partition("/nonexistent/w452e-b.json");
        let sizes = doc.draw.settings["Door"].clone();
        assert_eq!(card_reads(&mut doc, Tool::Door, &sizes), Some(Some("Entry door".to_string())));
        door_over(&mut doc, Some(&w[4]));
        assert_eq!(card_reads(&mut doc, Tool::Door, &sizes), Some(Some("Interior door".to_string())));
        door_over(&mut doc, Some(&w[1]));
        assert_eq!(card_reads(&mut doc, Tool::Door, &sizes), Some(Some("Entry door".to_string())));
        // No other tool's card is read by the wall.
        door_over(&mut doc, Some(&w[4]));
        let window = vec!["4 ft".to_string(), "3 ft".to_string(), "3 ft".to_string()];
        assert_eq!(card_reads(&mut doc, Tool::Window, &window), Some(Some("Window".to_string())));
        card_priced_as(&mut doc, Tool::Door, None);
        assert_eq!(card_reads(&mut doc, Tool::Door, &sizes), Some(None));
        pick(&mut doc, [12.0, 6.0], Some(w[4].clone()));
        assert!(doc.message.starts_with("Added ") && !doc.message.contains("Interior door"), "{}", doc.message);
    }

    /// A job opened from a file with its card left alone: a door of the job's own is not changed for the starter's, and one
    /// not priced stays not priced.
    #[test]
    fn a_door_of_the_jobs_own_is_left_as_it_is() {
        let (mut doc, w) = a_house_and_a_partition("/nonexistent/w452e-c.json");
        doc.draw.priced.clear();
        let sizes = doc.draw.settings["Door"].clone();
        door_over(&mut doc, Some(&w[4]));
        assert_eq!(card_reads(&mut doc, Tool::Door, &sizes), Some(None));
        pick(&mut doc, [12.0, 6.0], Some(w[4].clone()));
        assert!(doc.message.starts_with("Added ") && !doc.message.contains("Interior door"), "{}", doc.message);
    }

    /// Before the walls close there is no inside: what the wall is priced as says which door goes in it.
    #[test]
    fn a_wall_that_encloses_nothing_yet_is_told_by_what_it_is_priced_as() {
        let mut doc = crate::build_doc("/nonexistent/w452e-d.json".to_string(), None).expect("a new job");
        let how = ed::Entered { status: Status::Assumed, source: "made-up plan" };
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", how).expect("a level");
        doc.draw.settings.insert("Door", vec!["3 ft".to_string(), "6 ft 8 in".to_string(), "0 ft".to_string()]);
        doc.draw.tool = Some(Tool::Door);
        for (y, name, door) in [(0.0, "Interior partition, 2x4", "Interior door"), (9.0, "Exterior wall, 2x6, lap siding", "Entry door")] {
            let t = ed::wall_type_priced(&mut doc.job, "6 in", Some(name), how).expect("a wall type");
            let made = ed::walls(&mut doc.job, &level, &t, &[[0.0, y], [20.0, y]], false, ed::Top::Height("9 ft"), how).expect("a wall");
            doc.job.derive();
            doc.show.storey = Some(level.clone());
            a_door_is(&mut doc, [10.0, y], &made[0], door);
        }
    }
}

#[cfg(test)]
#[path = "tools_488f2a.rs"]
mod call488f2a_tests;

/// Contract 475W: a wall drawn inside the house is offered the job's partition, until a person picks on the card.
#[cfg(test)]
#[path = "tools_475w.rs"]
mod w475w_tests;

/// Contract 452C5 (call 487): an outside wall is drawn by its outside face, over a plan or not; one inside by its centerline.
#[cfg(test)]
mod w452c5_tests {
    use super::*;
    use crate::plans::SheetFaces;
    use buildos_world::plans as wp;

    const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };
    /// The farmhouse plan's own figures: 41' 3" by 23' 11".
    const E: f64 = 41.25;
    const N: f64 = 23.0 + 11.0 / 12.0;
    const HOUSE: [[f64; 2]; 5] = [[0.0, 0.0], [E, 0.0], [E, N], [0.0, N], [0.0, 0.0]];

    fn empty_job(thickness: &str) -> Doc {
        let mut doc = crate::build_doc("/nonexistent/w452c5-test.json".to_string(), None).expect("a new job");
        doc.draw.priced.clear();
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
        doc.job.derive();
        doc.show.storey = Some(level);
        doc.draw.tool = Some(Tool::Wall);
        doc.draw.settings.insert("Wall", vec![thickness.to_string(), "9 ft".to_string()]);
        doc
    }

    /// The same with a scanned page of a plan under the level, to scale: it has no lines, so no wall is found on it.
    fn over_a_scanned_page() -> (Doc, String) {
        let mut doc = empty_job("6 in");
        let level = doc.show.storey.clone().expect("the level");
        let read = wp::Read { file: "plan.pdf", page: 4, bytes: 1, checksum: "0123456789abcdef", size: [1224.0, 792.0] };
        let sheet = wp::add(&mut doc.job, &level, "plan", read, HOW).expect("a drawing");
        wp::calibrate(&mut doc.job, &sheet, [180.0, 180.0], [900.0, 180.0], "60 ft", HOW).expect("its scale");
        wp::line_up(&mut doc.job, &sheet, [180.0, 180.0], [0.0, 0.0], HOW).expect("lined up");
        doc.draw.sheets = vec![SheetFaces { path: sheet, name: "plan".to_string(), faces: Vec::new() }];
        (doc, level)
    }

    fn clicked(doc: &mut Doc, at: &[[f64; 2]]) {
        for p in at {
            pick(doc, *p, None);
            assert!(!doc.message.starts_with("Can't"), "{}", doc.message);
        }
    }

    fn walls(doc: &mut Doc) -> Vec<buildos_world::Wall> {
        let mut q = doc.job.world.query::<(&buildos_world::Node, &buildos_world::Wall)>();
        let mut v: Vec<(String, buildos_world::Wall)> = q.iter(&doc.job.world).map(|(n, w)| (n.path.clone(), w.clone())).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v.into_iter().map(|w| w.1).collect()
    }

    #[track_caller]
    fn lies(doc: &mut Doc, i: usize, line: [[f64; 2]; 2]) {
        let now = walls(doc)[i].line_ft().expect("a line");
        assert!(near(now[0], line[0], 2.0e-4) && near(now[1], line[1], 2.0e-4), "wall {i}: {now:?}, by hand {line:?}; {}", doc.message);
    }

    fn figure(doc: &mut Doc, starts: &str, name: &str) -> f64 {
        doc.job.derive();
        let path = doc.job.order.iter().filter_map(|e| doc.job.world.get::<buildos_world::Node>(*e)).find(|n| n.path.starts_with(starts)).map(|n| n.path.clone()).expect("it is there");
        let e = doc.job.find(&path).expect("it is there");
        (doc.job.world.get::<buildos_world::Measure>(e).expect("its figures").0[name].value.expect("a figure") * 100.0).round() / 100.0
    }

    fn slab(doc: &mut Doc) -> (f64, f64) {
        doc.draw.tool = Some(Tool::Floor);
        doc.draw.settings.insert("Floor", vec!["4 in".to_string()]);
        clicked(doc, &[[8.0, 13.0]]);
        doc.draw.tool = Some(Tool::Wall);
        (figure(doc, "floor-", "plan_area"), figure(doc, "floor-", "perimeter"))
    }

    fn typed_by(doc: &mut Doc) -> Vec<Option<(String, String)>> {
        walls(doc).into_iter().map(|w| w.face.map(|f| (f.face.value.unwrap_or_default(), f.side))).collect()
    }

    /// Point 1. The corners clicked are the outside: center lines 3 in inside them, 40.75 by 23.4167; the slab is 41.25 x
    /// 23.9167 = 986.56 SF and 130.33 LF round. (By center lines it was 41.75 x 24.4167 = 1,019.40.)
    #[test]
    fn four_outside_corners_on_an_empty_job_are_the_outside_of_the_house() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &HOUSE);
        lies(&mut doc, 0, [[0.25, 0.25], [E - 0.25, 0.25]]);
        lies(&mut doc, 1, [[E - 0.25, 0.25], [E - 0.25, N - 0.25]]);
        lies(&mut doc, 2, [[E - 0.25, N - 0.25], [0.25, N - 0.25]]);
        lies(&mut doc, 3, [[0.25, N - 0.25], [0.25, 0.25]]);
        assert_eq!(slab(&mut doc), (986.56, 130.33));
        assert_eq!(doc.draw.face_choice, None, "nobody chose");
    }

    /// The same over a page with nothing found on it; each wall still says the page it was traced from.
    #[test]
    fn four_outside_corners_over_a_scanned_page_are_the_outside_of_the_house() {
        let (mut doc, _) = over_a_scanned_page();
        clicked(&mut doc, &HOUSE);
        lies(&mut doc, 0, [[0.25, 0.25], [E - 0.25, 0.25]]);
        assert!(walls(&mut doc).iter().all(|w| w.line.status == Status::Assumed && w.line.source == "traced from plan (plan.pdf, page 4)"), "{:?}", walls(&mut doc)[0].line);
        assert_eq!(slab(&mut doc), (986.56, 130.33));
    }

    /// A length typed is the length of the line the person is on: the wall is said by its face and by its center line.
    #[test]
    fn a_length_typed_is_the_length_of_the_face() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &[[0.0, 0.0]]);
        for (toward, long) in [([9.0, 0.0], "41' 3\""), ([E, 9.0], "23' 11\""), ([9.0, N], "41' 3\"")] {
            doc.draw.found = Some(snap::Found { at: toward, kind: snap::SnapKind::Free, guide: None, source: None });
            typed_length(&mut doc, long);
            assert!(doc.message.contains(&format!("{long} on its outside face")), "{}", doc.message);
        }
        clicked(&mut doc, &[[0.0, 0.0]]);
        assert!(doc.message.contains("23' 11\" on its outside face, 23' 5\" on its center line"), "{}", doc.message);
        assert!(!doc.message.contains("is now"), "the faces typed have not moved: {}", doc.message);
        assert_eq!(slab(&mut doc), (986.56, 130.33));
    }

    /// Point 2. Clicked the other way round, the outside is the same.
    #[test]
    fn the_outside_is_the_same_whichever_way_round_it_is_clicked() {
        let mut doc = empty_job("6 in");
        let back: Vec<[f64; 2]> = HOUSE.iter().rev().copied().collect();
        clicked(&mut doc, &back);
        lies(&mut doc, 0, [[0.25, 0.25], [0.25, N - 0.25]]);
        assert_eq!(slab(&mut doc), (986.56, 130.33));
        assert!(typed_by(&mut doc).iter().all(|f| *f == Some(("outside face".to_string(), "left".to_string()))), "{:?}", typed_by(&mut doc));
    }

    /// An open run lies to the side "Other side" last left it on, and the next run too; closed, it is by its outside again.
    #[test]
    fn an_open_run_is_on_the_side_it_was_last_left_on() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &[[0.0, 0.0], [20.0, 0.0]]);
        lies(&mut doc, 0, [[0.0, 0.25], [20.0, 0.25]]);
        other_side(&mut doc);
        lies(&mut doc, 0, [[0.0, -0.25], [20.0, -0.25]]);
        assert!(doc.message.contains("Face on the north side"), "{}", doc.message);
        start(&mut doc, Tool::Wall);
        doc.entry = None;
        doc.draw.tool = Some(Tool::Wall);
        clicked(&mut doc, &[[0.0, 50.0], [20.0, 50.0]]);
        lies(&mut doc, 1, [[0.0, 49.75], [20.0, 49.75]]);
        clicked(&mut doc, &[[20.0, 60.0], [0.0, 60.0], [0.0, 50.0]]);
        lies(&mut doc, 1, [[0.25, 50.25], [19.75, 50.25]]);
        // Closed, "Other side" lays it outside the line clicked: the line is its inside face.
        other_side(&mut doc);
        lies(&mut doc, 1, [[-0.25, 49.75], [20.25, 49.75]]);
        assert_eq!(typed_by(&mut doc)[1], Some(("inside face".to_string(), "left".to_string())));
        other_side(&mut doc);
        lies(&mut doc, 1, [[0.25, 50.25], [19.75, 50.25]]);
    }

    /// The run laid again on its center line and by its face, as over a plan.
    #[test]
    fn centerline_and_face_lay_the_run_again() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &HOUSE);
        set_by(&mut doc, false);
        lies(&mut doc, 0, [[0.0, 0.0], [E, 0.0]]);
        assert!(typed_by(&mut doc).iter().all(Option::is_none), "by its center line, no face is held");
        set_by(&mut doc, true);
        lies(&mut doc, 0, [[0.25, 0.25], [E - 0.25, 0.25]]);
        assert!(!doc.message.contains("scan") && !doc.message.contains("plan's"), "{}", doc.message);
    }

    /// Point 3. A wall drawn inside is by its center line, from the middle of one wall to the middle of the other however far
    /// into them it was clicked; the next one outside is by its face again.
    #[test]
    fn a_wall_inside_a_closed_outline_is_by_its_centerline() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &HOUSE);
        doc.draw.picked.clear();
        clicked(&mut doc, &[[15.0, 0.0], [15.0, N]]);
        lies(&mut doc, 4, [[15.0, 0.25], [15.0, N - 0.25]]);
        assert_eq!(typed_by(&mut doc)[4], None);
        assert_eq!(doc.draw.face_choice, None);
        doc.draw.picked.clear();
        // A porch wall run out from the house: by its face.
        clicked(&mut doc, &[[E, 10.0], [E + 8.0, 10.0]]);
        lies(&mut doc, 5, [[E, 10.25], [E + 8.0, 10.25]]);
        assert_eq!(typed_by(&mut doc)[5].as_ref().map(|f| f.0.as_str()), Some("outside face"));
    }

    /// Three walls that close a house's open mouth: the last starts and ends on the outside walls and runs outside.
    #[test]
    fn a_wall_from_wing_to_wing_is_outside() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &[[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [20.0, 20.0], [20.0, 10.0], [10.0, 10.0], [10.0, 20.0], [0.0, 20.0], [0.0, 0.0]]);
        doc.draw.picked.clear();
        assert!(wall_ahead(&mut doc, [15.0, 5.0]) .faces.is_empty());
        clicked(&mut doc, &[[20.0, 18.0], [10.0, 18.0]]);
        assert!(typed_by(&mut doc)[8].is_some(), "{}", doc.message);
    }

    /// A person's own choice is overridden by neither rule.
    #[test]
    fn a_choice_made_is_kept() {
        let mut doc = empty_job("6 in");
        set_by(&mut doc, false);
        clicked(&mut doc, &HOUSE);
        lies(&mut doc, 0, [[0.0, 0.0], [E, 0.0]]);
        let mut doc = empty_job("6 in");
        set_by(&mut doc, true);
        assert_eq!(doc.draw.face_choice, Some(true), "{}", doc.message);
        clicked(&mut doc, &HOUSE);
        doc.draw.picked.clear();
        clicked(&mut doc, &[[15.0, 0.5], [15.0, N - 0.5]]);
        lies(&mut doc, 4, [[14.75, 0.5], [14.75, N - 0.5]]);
        assert_eq!(doc.draw.face_choice, Some(true));
    }

    /// Point 4. What is drawn before the click: by the face, the line is the wall's face and its thickness is inside; by the
    /// center line it is half each side; the length is that of the line; and the bar says the side.
    #[test]
    fn what_is_drawn_says_which_line() {
        let mut doc = empty_job("6 in");
        assert!(wall_ahead(&mut doc, [3.0, 3.0]).by_face, "it opens on Face");
        clicked(&mut doc, &[[0.0, 0.0]]);
        let ahead = wall_ahead(&mut doc, [E, 0.0]);
        assert_eq!(ahead.length, Some(E));
        assert_eq!(ahead.side.as_deref(), Some("Face on the south side"));
        assert_eq!(ahead.faces, vec![[[0.0, 0.0], [E, 0.0]], [[0.0, 0.5], [E, 0.5]]]);
        clicked(&mut doc, &HOUSE[1..]);
        doc.draw.picked.clear();
        assert!(!wall_ahead(&mut doc, [15.0, 10.0]).by_face, "inside, the bar reads Centerline");
        clicked(&mut doc, &[[15.0, 5.0]]);
        let ahead = wall_ahead(&mut doc, [15.0, 15.0]);
        assert_eq!((ahead.by_face, ahead.length, ahead.side.is_none()), (false, Some(10.0), true));
        assert_eq!(ahead.faces, vec![[[14.75, 5.0], [14.75, 15.0]], [[15.25, 5.0], [15.25, 15.0]]]);
        // Out past the walls again it reads Face.
        assert!(wall_ahead(&mut doc, [15.0, 60.0]).by_face);
    }

    /// Inside the house, over a scan that shows one face of each wall: where the center was put is said once for the run.
    #[test]
    fn a_run_inside_over_a_scan_says_once_that_it_is_on_the_scans_face() {
        let mut doc = empty_job("6 in");
        let level = doc.show.storey.clone().expect("the level");
        let t = ed::wall_type(&mut doc.job, "Outside wall", "6 in", HOW).expect("a wall type");
        ed::walls(&mut doc.job, &level, &t, &HOUSE[..4], true, ed::Top::Height("9 ft"), HOW).expect("the house");
        let read = wp::Read { file: "scan.png", page: 1, bytes: 1, checksum: "0123456789abcdef", size: [1224.0, 792.0] };
        let scan = ed::Entered { status: Status::Assumed, source: "scan made-up.ply" };
        let sheet = wp::add(&mut doc.job, &level, "scan", read, scan).expect("a sheet");
        wp::calibrate(&mut doc.job, &sheet, [180.0, 180.0], [900.0, 180.0], "60 ft", HOW).expect("its scale");
        wp::line_up(&mut doc.job, &sheet, [180.0, 180.0], [0.0, 0.0], HOW).expect("lined up");
        doc.job.derive();
        let face = |line| crate::plans::SheetFace { line, room: Some(true), pair: None };
        doc.draw.sheets = vec![SheetFaces { path: sheet, name: "scan".to_string(), faces: vec![face([[8.0, 4.0], [8.0, 12.0]]), face([[8.0, 12.0], [20.0, 12.0]])] }];
        clicked(&mut doc, &[[8.0, 4.0], [8.0, 12.0]]);
        assert!(doc.message.contains("Its center is on the scan's face: press Face"), "{}", doc.message);
        clicked(&mut doc, &[[20.0, 12.0]]);
        assert!(doc.message.starts_with("Added ") && !doc.message.contains("press Face"), "{}", doc.message);
    }

    /// Inside the house, a partition the scan shows both faces of: its center line is between them, and the job says it was
    /// traced by its faces though the tool opened on Centerline.
    #[test]
    fn a_partition_between_the_scans_two_faces_says_it_was_traced_by_them() {
        let mut doc = empty_job("4 1/2 in");
        let level = doc.show.storey.clone().expect("the level");
        let t = ed::wall_type(&mut doc.job, "Outside wall", "6 in", HOW).expect("a wall type");
        ed::walls(&mut doc.job, &level, &t, &HOUSE[..4], true, ed::Top::Height("9 ft"), HOW).expect("the house");
        let read = wp::Read { file: "scan.png", page: 1, bytes: 1, checksum: "0123456789abcdef", size: [1224.0, 792.0] };
        let scan = ed::Entered { status: Status::Assumed, source: "scan made-up.ply" };
        let sheet = wp::add(&mut doc.job, &level, "scan", read, scan).expect("a sheet");
        wp::calibrate(&mut doc.job, &sheet, [180.0, 180.0], [900.0, 180.0], "60 ft", HOW).expect("its scale");
        wp::line_up(&mut doc.job, &sheet, [180.0, 180.0], [0.0, 0.0], HOW).expect("lined up");
        doc.job.derive();
        let face = |x: f64, room, pair| crate::plans::SheetFace { line: [[x, 4.0], [x, 12.0]], room: Some(room), pair: Some((pair, 0.375)) };
        doc.draw.sheets = vec![SheetFaces { path: sheet, name: "scan".to_string(), faces: vec![face(18.0, true, 1), face(18.375, false, 0)] }];
        clicked(&mut doc, &[[18.0, 4.0], [18.375, 12.0]]);
        assert!(doc.message.contains("The scan shows both faces of this wall"), "{}", doc.message);
        let wall = walls(&mut doc).pop().expect("the partition");
        let line = wall.line.value.expect("its line");
        assert!((line[0][0] - 18.1875).abs() < 1e-3 && (line[1][0] - 18.1875).abs() < 1e-3, "{line:?}");
        assert_eq!((wall.line.status, wall.line.source.as_str()), (Status::Assumed, "traced by its face over the scan scan"));
    }

    /// The face each wall was typed by is in the saved job, and holds there when the walls are found thicker: at 8 in the
    /// house is still 41.25 by 23.9167 outside.
    #[test]
    fn the_saved_job_holds_the_face_each_wall_was_drawn_by() {
        let mut doc = empty_job("6 in");
        clicked(&mut doc, &HOUSE);
        assert_eq!(slab(&mut doc), (986.56, 130.33));
        let (job, _) = file::load(&file::save(&mut doc.job)).expect("the saved job reads back");
        doc.job = job;
        assert_eq!(typed_by(&mut doc), vec![Some(("outside face".to_string(), "right".to_string())); 4]);
        let t = walls(&mut doc)[0].type_name.value.clone().expect("a type");
        ed::measure(&mut doc.job, &t, "wall thickness", ed::Reading::Length("8 in"), None, "taped").expect("taped");
        lies(&mut doc, 0, [[1.0 / 3.0, 1.0 / 3.0], [E - 1.0 / 3.0, 1.0 / 3.0]]);
        assert_eq!((figure(&mut doc, "floor-", "plan_area"), figure(&mut doc, "floor-", "perimeter")), (986.56, 130.33));
    }
}

#[cfg(test)]
#[path = "tools_496t.rs"]
mod w496t_tests;

/// Call 484, contract 484W: a tee taken off with Delete. The figures are those of `demos/teeoffw.md`.
#[cfg(test)]
mod taken_off {
    use super::*;

    const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

    /// The 54 LF duct at $10.00/LF, cut by a tee at 12 ft: the job, the duct, the piece the cut made, the tee.
    fn teed(price: impl Fn(&mut buildos_world::Job, &str)) -> (Doc, String, String, String) {
        let mut doc = crate::build_doc("/nonexistent/w484-test.json".to_string(), None).expect("a new job");
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
        let of = ed::segment_type(&mut doc.job, "6 in round", Kind::Duct, "6 in", None, HOW).expect("a type");
        let run = ed::runs(&mut doc.job, &level, Kind::Duct, &of, &[[0.0, 5.0], [54.0, 5.0]], "8 ft", None, HOW).expect("the run").remove(0);
        ed::runs(&mut doc.job, &level, Kind::Duct, &of, &[[12.0, 5.0], [12.0, 14.0]], "8 ft", None, HOW).expect("the branch");
        doc.job.derive();
        price(&mut doc.job, &run);
        let made = ed::fitting(&mut doc.job, &level, [12.0, 5.0], None, None, HOW).expect("the tee");
        let piece = made.cut[0].1.clone();
        doc.job.derive();
        doc.carried = buildos_world::view::carried_now(&mut doc.job);
        (doc, run, piece, made.path)
    }

    fn by_line(job: &mut buildos_world::Job, run: &str) {
        job.add_line(run, "Duct", "true_length", Some(buildos_world::Class::Material), false).expect("a line");
        job.set_on_line(run, "unit_cost", Some("Duct"), Some("10"), Status::Known, "made-up").expect("a price");
    }

    fn by_allowance(job: &mut buildos_world::Job, run: &str) {
        job.set(run, "allowance", Some("10"), Status::Known, "made-up").expect("an allowance");
    }

    fn job_cost(doc: &mut Doc) -> Option<f64> {
        doc.job.derive();
        buildos_world::view::estimate(&mut doc.job).job_cost.value
    }

    /// 12 LF and 42 LF at $10.00 are $540.00 before and after, by its line or by its allowance: nothing is said to have left.
    #[test]
    fn a_tee_taken_off_takes_nothing_out_of_the_job_cost() {
        for price in [by_line as fn(&mut buildos_world::Job, &str), by_allowance] {
            let (mut doc, run, piece, tee) = teed(price);
            assert_eq!(job_cost(&mut doc), Some(540.0));
            doc.selected = Some(tee.clone());
            delete(&mut doc);
            assert_eq!(doc.message, format!("Deleted {tee}.\n{} and {piece} are one run again: {run}.", theme::capital(&run)));
            assert!(doc.tone == Tone::Done);
            assert!(doc.job.find(&piece).is_none() && doc.job.find(&tee).is_none());
            assert_eq!(job_cost(&mut doc), Some(540.0));
        }
    }

    /// What was picked goes, in whichever order it was picked, and what was not picked stays: with the 12 LF, $120.00 goes; with
    /// the 42 LF, $420.00.
    #[test]
    fn a_tee_picked_with_a_piece_of_its_run_leaves_the_other_piece() {
        for tee_first in [true, false] {
            for kept_picked in [true, false] {
                let (mut doc, run, piece, tee) = teed(by_line);
                let (picked, other, went, left) = if kept_picked { (run, piece, "$120.00", 420.0) } else { (piece, run, "$420.00", 120.0) };
                let (a, b) = if tee_first { (&tee, &picked) } else { (&picked, &tee) };
                doc.together = vec![a.clone()];
                doc.selected = Some(b.clone());
                delete(&mut doc);
                assert!(doc.job.find(&other).is_some(), "{}", doc.message);
                assert!(doc.job.find(&picked).is_none() && doc.job.find(&tee).is_none());
                assert!(doc.message.starts_with(&format!("Deleted 2 things: {picked}, {tee}. ")) && doc.message.contains(&format!(": {went} is out of the job cost.\n")), "{}", doc.message);
                assert_eq!(job_cost(&mut doc), Some(left));
            }
        }
    }

    /// Everything of the run picked, and the tee alone picked with a thing of another run: the first takes all of it, the
    /// second joins what the tee cut.
    #[test]
    fn a_tee_picked_with_both_pieces_or_with_neither() {
        let (mut doc, run, piece, tee) = teed(by_line);
        (doc.together, doc.selected) = (vec![tee.clone(), piece.clone()], Some(run.clone()));
        delete(&mut doc);
        assert!([&run, &piece, &tee].iter().all(|p| doc.job.find(p).is_none()));
        assert!(doc.message.starts_with("Deleted 3 things: ") && doc.message.contains(": $540.00 is out of the job cost."), "{}", doc.message);

        let (mut doc, run, piece, tee) = teed(by_line);
        let branch = doc.job.children().values().flat_map(|c| c.values()).find(|p| p.starts_with("duct-") && **p != run && **p != piece).cloned().expect("the branch");
        (doc.together, doc.selected) = (vec![tee.clone()], Some(branch.clone()));
        delete(&mut doc);
        assert_eq!(doc.message, format!("Deleted 2 things: {branch}, {tee}.\n{} and {piece} are one run again: {run}.", theme::capital(&run)));
        assert_eq!(job_cost(&mut doc), Some(540.0));
    }

    /// Pieces of two sizes stay two, and why is said.
    #[test]
    fn pieces_that_cannot_be_one_run_stay_two_and_it_is_said() {
        let (mut doc, run, piece, tee) = teed(by_line);
        let of = ed::segment_type(&mut doc.job, "8 in round", Kind::Duct, "8 in", None, HOW).expect("a type");
        let e = doc.job.find(&piece).expect("the piece");
        doc.job.world.get_mut::<buildos_world::Segment>(e).expect("its line").type_name.value = Some(of);
        doc.selected = Some(tee.clone());
        delete(&mut doc);
        assert_eq!(doc.message, format!("Deleted {tee}.\n{} and {piece} not joined: they are no longer one size, type and system.", theme::capital(&run)));
        assert!(doc.tone == Tone::Warned);
        assert!(doc.job.find(&run).is_some() && doc.job.find(&piece).is_some());
        assert_eq!(job_cost(&mut doc), Some(540.0));
    }
}

/// Contract 485O: the Door tool sets a door's hand as it sets the door, and a door that is set is turned on its panel.
#[cfg(test)]
mod w485o_tests {
    use super::*;

    const HOW: ed::Entered = ed::Entered { status: Status::Known, source: "made-up plan" };

    /// Four 6 in walls round 24 by 16 ft, center lines, south wall first, west to east; the Door tool in hand, 3 ft by 6 ft 8 in.
    fn house() -> (Doc, Vec<String>) {
        let mut doc = crate::build_doc("/nonexistent/w485o.json".to_string(), None).expect("a new job");
        doc.draw.priced.clear();
        let level = ed::storey(&mut doc.job, "Ground", "0 ft", "9 ft", HOW).expect("a level");
        let t = ed::wall_type_for(&mut doc.job, "6 in", HOW).expect("a wall type");
        let walls = ed::walls(&mut doc.job, &level, &t, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), HOW).expect("four walls");
        doc.job.derive();
        doc.show.storey = Some(level);
        doc.draw.tool = Some(Tool::Door);
        doc.draw.settings.insert("Door", vec!["3 ft".to_string(), "6 ft 8 in".to_string(), "0 ft".to_string()]);
        (doc, walls)
    }

    /// A door set on the south wall with the pointer at `beside`; its path.
    fn set(doc: &mut Doc, wall: &str, east: f64, beside: f64) -> String {
        doc.draw.door_beside = Some([east, beside]);
        pick(doc, [east, 0.0], Some(wall.to_string()));
        assert!(doc.message.starts_with("Added "), "{}", doc.message);
        let last = doc.job.order.iter().rev().find(|e| doc.job.world.get::<Kind>(**e) == Some(&Kind::Door)).copied().expect("a door");
        doc.job.world.get::<buildos_world::Node>(last).expect("named").path.clone()
    }

    fn facts(doc: &mut Doc, path: &str) -> (Hinge, Swing) {
        let e = doc.job.find(path).expect("the door");
        let o = doc.job.world.get::<buildos_world::Opening>(e).expect("its opening");
        let (h, s) = (o.hinge.as_ref().expect("a hinge"), o.swing.as_ref().expect("a swing"));
        assert_eq!((h.status, s.status), (Status::Assumed, Status::Assumed), "offered, so Assumed");
        (h.value.expect("said"), s.value.expect("said"))
    }

    /// The lines the two saved jobs differ in, as "was -> is", and the last field's name each stands under.
    fn differ(a: &str, b: &str) -> Vec<(String, String)> {
        let (x, y): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
        assert_eq!(x.len(), y.len(), "no line comes or goes");
        let deep = |l: &str| l.len() - l.trim_start().len();
        let under = |i: usize| (0..i).rev().find(|j| deep(y[*j]) < deep(y[i])).map_or(String::new(), |j| y[j].trim().to_string());
        (0..x.len()).filter(|i| x[*i] != y[*i]).map(|i| (under(i), format!("{} -> {}", x[i].trim(), y[i].trim()))).collect()
    }

    #[test]
    fn a_door_set_hinges_at_the_nearer_end_and_opens_to_the_side_the_pointer_is_on() {
        let (mut doc, w) = house();
        // The wall runs east: 6 ft is nearer its first end and 18 ft its second; north of it is its left.
        for (east, beside, hinge, swing) in [(3.0, 0.1, Hinge::First, Swing::Left), (8.0, -0.1, Hinge::First, Swing::Right), (16.0, 0.1, Hinge::Second, Swing::Left), (21.0, -0.1, Hinge::Second, Swing::Right)] {
            let d = set(&mut doc, &w[0], east, beside);
            assert_eq!(facts(&mut doc, &d), (hinge, swing), "at {east} ft, the pointer {beside} ft north");
            assert!(doc.message.contains("(hardware)") && doc.message.contains("(Assumed)"), "{}", doc.message);
        }
        // On the very middle of an outside wall it opens indoors, which is north, its left.
        let d = set(&mut doc, &w[0], 12.0, 0.0);
        assert_eq!(facts(&mut doc, &d), (Hinge::First, Swing::Left));
    }

    #[test]
    fn a_door_in_hand_is_turned_before_it_is_set_and_the_next_is_offered_afresh() {
        let (mut doc, w) = house();
        flip_ahead(&mut doc, 0);
        doc.draw.door_beside = Some([6.0, 0.1]);
        let ahead = door_ahead(&mut doc, &w[0], [6.0, 0.0]).expect("a door in hand");
        assert_eq!((ahead.hinge, ahead.swing), (Hinge::Second, Swing::Left));
        assert!((ahead.opens[0]).abs() < 1e-9 && (ahead.opens[1] - 1.0).abs() < 1e-9, "it opens north: {:?}", ahead.opens);
        // Its span, by hand: 3 ft about 6 ft east, the wall 3 in each side of its middle.
        let span = ahead.span.expect("its width is typed");
        for (got, want) in span.iter().zip([[4.5, -0.25], [7.5, -0.25], [7.5, 0.25], [4.5, 0.25]]) {
            assert!((got[0] - want[0]).abs() < 1e-9 && (got[1] - want[1]).abs() < 1e-9, "{span:?}");
        }
        let d = set(&mut doc, &w[0], 6.0, 0.1);
        assert_eq!(facts(&mut doc, &d), (Hinge::Second, Swing::Left), "as it was drawn");
        flip_ahead(&mut doc, 1);
        let d = set(&mut doc, &w[0], 12.5, 0.1);
        assert_eq!(facts(&mut doc, &d), (Hinge::Second, Swing::Right));
        let d = set(&mut doc, &w[0], 18.0, 0.1);
        assert_eq!(facts(&mut doc, &d), (Hinge::Second, Swing::Left), "nothing turned carries on to the next");
    }

    #[test]
    fn a_flip_changes_the_saved_jobs_one_field_and_nothing_else() {
        let (mut doc, w) = house();
        let d = set(&mut doc, &w[0], 6.0, 0.1);
        for (what, is) in [("hinge", "second"), ("swing", "right"), ("hinge", "first"), ("swing", "left")] {
            let was = file::save(&mut doc.job);
            flip_door(&mut doc, &d, what);
            let now = file::save(&mut doc.job);
            let changed = differ(&was, &now);
            assert!(!changed.is_empty() && changed.iter().all(|c| c.0.starts_with(&format!("\"{what}\""))), "{what}: {changed:#?}");
            assert!(changed.iter().any(|c| c.1.contains(&format!("-> \"value\": \"{is}\""))), "{what}: {changed:#?}");
            assert!(changed.len() <= 2, "its value and where that came from: {changed:#?}");
        }
    }

    #[test]
    fn a_door_with_no_hand_said_is_given_one_on_its_panel_and_each_fact_is_marked_known_there() {
        let (mut doc, w) = house();
        let t = ed::opening_type_for(&mut doc.job, Kind::Door, "3 ft", "6 ft 8 in", HOW).expect("a type");
        let d = ed::opening(&mut doc.job, &w[0], Kind::Door, &t, ed::OnWall::Offset("18 ft"), "0 ft", HOW).expect("a door");
        flip_door(&mut doc, &d, "hinge");
        flip_door(&mut doc, &d, "swing");
        assert_eq!(facts(&mut doc, &d), (Hinge::Second, Swing::Left));
        door_fact_known(&mut doc, &d, "hinge");
        let e = doc.job.find(&d).expect("the door");
        let o = doc.job.world.get::<buildos_world::Opening>(e).expect("its opening");
        assert_eq!((o.hinge.as_ref().map(|v| (v.value, v.status)), o.swing.as_ref().map(|v| v.status)), (Some((Some(Hinge::Second), Status::Known)), Some(Status::Assumed)));
    }

    /// A door type that slides has no hand, and none is given it.
    #[test]
    fn a_door_that_does_not_swing_is_set_with_no_hand() {
        let (mut doc, w) = house();
        let t = ed::opening_type_for(&mut doc.job, Kind::Door, "3 ft", "6 ft 8 in", HOW).expect("a type");
        doc.job.set(&t, "operation", Some("sliding"), Status::Known, "made-up plan").expect("it slides");
        let d = ed::opening(&mut doc.job, &w[0], Kind::Door, &t, ed::OnWall::Offset("18 ft"), "0 ft", HOW).expect("a door");
        let ahead = door_ahead(&mut doc, &w[0], [18.0, 0.0]);
        door_handed(&mut doc.job, &d, ahead, [false; 2]).expect("left as it is");
        let e = doc.job.find(&d).expect("the door");
        let o = doc.job.world.get::<buildos_world::Opening>(e).expect("its opening");
        assert!(o.hinge.is_none() && o.swing.is_none());
    }
}
