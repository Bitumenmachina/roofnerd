//! What an element of the building can carry. An element is an entity; each of these is a
//! component it may or may not have. A roof plane has an outline and a pitch. A hip has a
//! run and names the planes it sits between. A parapet has a run and a height. Any of them
//! can carry a condition, a cost code with lines, and a schedule code.
//!
//! The name in quotes on each component is its key in the saved job file. A field this
//! program does not know inside one of its own components is refused on load, so nothing
//! (a price with no status, say) can ride in unseen and nothing is dropped unseen.

use std::collections::BTreeMap;

use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};

use crate::units::{self, Len};
use crate::value::{Derived, Status, Val};

/// A point on the plan: `[x, y]`, in the unit its value carries (feet or inches).
pub type P2 = [f64; 2];

/// The unit derived lengths are worked out in (LF, SF and SQ follow from it). Entered
/// values each carry their own unit and are converted to this only for arithmetic.
pub const U_LENGTH: &str = units::FT;
/// Pitch: inches of rise for every 12 inches of run.
pub const U_PITCH: &str = units::PITCH;

/// Plan points in feet, from points in `unit`. None if the unit is not one this program
/// converts.
fn points_in_feet<const N: usize>(pts: &[P2; N], unit: &str) -> Option<[P2; N]> {
    let d = units::coord_divisor(unit).ok()?;
    Some(pts.map(|p| [p[0] / d, p[1] / d]))
}

/// Where the element sits in the job: its permanent path, its name under its parent, and
/// the parent's path. The path never changes once given; the name can.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct Node {
    pub path: String,
    pub name: String,
    pub parent: Option<String>,
    /// IFC5's `inherits` and any other entry-level keys in the file, kept as read.
    pub inherits: BTreeMap<String, String>,
    pub extra: BTreeMap<String, serde_json::Value>,
}

impl Node {
    pub fn new(path: &str, name: &str, parent: Option<&str>) -> Node {
        Node { path: path.into(), name: name.into(), parent: parent.map(str::to_string), inherits: BTreeMap::new(), extra: BTreeMap::new() }
    }
}

/// The words on a wall's line that say a hole the BIM file gave in it is not cut (the BIM import writes them; the wall's
/// opening and net figures read them).
pub const NOT_CUT_SAID: &str = " not cut here: its net area is over by ";

/// `pl::class`: what kind of element this is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Job,
    Roof,
    /// One pitched face of a roof.
    RoofPlane,
    /// A low-slope (flat) roof area.
    LowSlopeArea,
    Eave,
    Rake,
    Ridge,
    Hip,
    Valley,
    /// Where a roof plane dies into a wall above it.
    Headwall,
    /// Where two slopes of different pitch meet and both fall the same way: one falls
    /// to the line, the other on from it. A change of pitch, not a ridge, hip or valley.
    PitchBreak,
    Parapet,
    /// A condition as a recipe: the cost lines an element gets when the condition is
    /// applied to it. It is an element of the job so it can be read and edited there.
    Condition,
    // The rest of the building (see `building.rs`).
    /// One floor of the building and everything that stands on it.
    Storey,
    Wall,
    Door,
    Window,
    /// An opening in a wall with no door or window in it (call 463, contract 461A2): a cased opening, a pass-through, an
    /// archway. It is held in its wall as a door is (`pl::opening`), is cut and framed as one, and is never counted or
    /// priced as a door or a window.
    Opening,
    /// The floor itself: IFC's slab.
    Floor,
    /// A strip footing: concrete in a trench under a wall, so wide and so deep, along a
    /// line on plan. It is held as a wall is (a line, a type that gives its width, and
    /// how deep it is), as a door and a window are both held as an opening; it is never
    /// counted as a wall. (BIMCraft's `strip_footing`.)
    Footing,
    /// A beam (call 164): a run by its two ends on plan and the height of its top, with a
    /// section from its type. BIMCraft's beam is a run, and so is this: held as a
    /// `Segment`, but it is no duct or pipe and joins nothing.
    Beam,
    /// A post (call 164): a point on plan, a height and the height of its base, with a
    /// section from its type. BIMCraft's structural column; a steel column is a post of a
    /// round or a square type.
    Post,
    /// A pad footing (call 164): a post laid flat, its height its thickness, as BIMCraft's
    /// isolated footing is a column laid flat.
    PadFooting,
    /// A set of ducts, pipes, cables, equipment and fixtures that work as one.
    System,
    Duct,
    Pipe,
    Conduit,
    Cable,
    Equipment,
    /// What a system ends at in a room: a register, a lavatory, a receptacle, a light.
    Fixture,
    /// What is set in a room and is not part of a system: casework, a vanity, a
    /// bookcase, a table (Division 12, Furnishings). It stands where it is put.
    Furnishing,
    /// A type: what walls, floors, doors, windows or runs of one sort have in common (a
    /// thickness, a size), entered once. An element points at its type by the type's path.
    Type,
    /// What joins runs: an elbow, a tee, a cross, a change of size, a coupling.
    Fitting,
    /// A room: the space the walls round a point enclose.
    Room,
    /// A room line (call 152): bounds the rooms of its level where no wall stands, as a
    /// wall of no thickness would. It is not built: it has no figures and is no wall.
    RoomLine,
    /// A material: what something is made of, how it is bought and what it costs. An
    /// element says what it is made of by the material's name.
    Material,
    /// A sheet of the plans laid under the tracing of the storey it is under.
    Drawing,
    /// An estimate made before, brought in to be set against this one. Under the job.
    Prior,
    /// A subcontractor's bid: beside the estimate (call 440), and in the price once it is awarded and carried (call 538). Under the job.
    Bid,
}

/// A kind as a person says it: `{kind}` is "roof plane", `{kind:#}` is "a roof plane".
impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            f.write_str(&self.a())
        } else {
            f.write_str(self.said())
        }
    }
}

impl Kind {
    /// The start of the path given to a new element of this kind.
    /// The kind as a builder says it: what a list or a refusal calls a thing of this kind.
    pub fn said(self) -> &'static str {
        match self {
            Kind::RoofPlane => "roof plane",
            Kind::LowSlopeArea => "low-slope area",
            Kind::PitchBreak => "pitch break",
            Kind::RoomLine => "room line",
            Kind::Condition => "assembly",
            Kind::PadFooting => "pad footing",
            other => other.stem(),
        }
    }
    /// So many of them, as a builder counts them: "1 eave", "4 hips", "2 valleys",
    /// "3 assemblies", "2 pieces of equipment" (R21-13: "2 equipments").
    pub fn so_many(self, n: usize) -> String {
        let said = self.said();
        match (self, n) {
            (Kind::Equipment, 1) => "1 piece of equipment".to_string(),
            (Kind::Equipment, n) => format!("{n} pieces of equipment"),
            (_, 1) => format!("1 {said}"),
            (_, n) if said.ends_with('y') && !said.ends_with("ey") => format!("{n} {}ies", &said[..said.len() - 1]),
            (_, n) => format!("{n} {said}s"),
        }
    }
    /// The same with the mark of how sure the count is before it: "~5 pieces of equipment", "?2 fixtures", "3 doors" (call 542).
    pub fn so_many_sure(self, n: usize, sure: Status) -> String {
        format!("{}{}", sure.flag().trim(), self.so_many(n))
    }
    /// Many of them, with no number: "walls", "roof planes", "valleys".
    pub fn plural(self) -> String {
        self.so_many(2).trim_start_matches("2 ").to_string()
    }
    /// With its article, for the middle of a sentence: "a wall", "an eave".
    pub fn a(self) -> String {
        match self {
            Kind::Equipment => "a piece of equipment".to_string(),
            other => {
                let said = other.said();
                format!("{} {said}", if said.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
            }
        }
    }
    pub fn stem(self) -> &'static str {
        match self {
            Kind::Job => "job",
            Kind::Roof => "roof",
            Kind::RoofPlane => "plane",
            Kind::LowSlopeArea => "lowslope",
            Kind::Eave => "eave",
            Kind::Rake => "rake",
            Kind::Ridge => "ridge",
            Kind::Hip => "hip",
            Kind::Valley => "valley",
            Kind::Headwall => "headwall",
            Kind::PitchBreak => "break",
            Kind::Parapet => "parapet",
            Kind::Condition => "condition",
            Kind::Storey => "level",
            Kind::Wall => "wall",
            Kind::Door => "door",
            Kind::Window => "window",
            Kind::Opening => "opening",
            Kind::Floor => "floor",
            Kind::Footing => "footing",
            Kind::Beam => "beam",
            Kind::Post => "post",
            Kind::PadFooting => "pad",
            Kind::System => "system",
            Kind::Duct => "duct",
            Kind::Pipe => "pipe",
            Kind::Conduit => "conduit",
            Kind::Cable => "cable",
            Kind::Equipment => "equipment",
            Kind::Fixture => "fixture",
            Kind::Furnishing => "furnishing",
            Kind::Type => "type",
            Kind::Fitting => "fitting",
            Kind::Room => "room",
            Kind::RoomLine => "roomline",
            Kind::Material => "material",
            Kind::Drawing => "drawing",
            Kind::Prior => "prior",
            Kind::Bid => "bid",
        }
    }
    pub fn is_area(self) -> bool {
        matches!(self, Kind::RoofPlane | Kind::LowSlopeArea)
    }
    pub fn is_run(self) -> bool {
        matches!(self, Kind::Eave | Kind::Rake | Kind::Ridge | Kind::Hip | Kind::Valley | Kind::Headwall | Kind::PitchBreak | Kind::Parapet)
    }
    /// How many planes a line of this kind lies on: (fewest, most). A hip or a valley is
    /// where two planes meet. An eave, a rake or a headwall is the edge of one. A ridge is
    /// two planes meeting, or the top edge of one shed plane. A parapet is on none.
    pub fn planes_allowed(self) -> (usize, usize) {
        match self {
            Kind::Hip | Kind::Valley | Kind::PitchBreak => (2, 2),
            Kind::Eave | Kind::Rake | Kind::Headwall => (1, 1),
            Kind::Ridge => (1, 2),
            _ => (0, 0),
        }
    }
    /// The one figure a thing of this kind is bought by, and its unit: what an allowance
    /// rate multiplies and what a detailed price is divided by to give a rate. None for a
    /// kind that has no such figure.
    pub fn priced_by(self) -> Option<(&'static str, &'static str)> {
        match self {
            // A roof by its whole surface, so that a budget goes on it before its planes are priced (call 462, B1).
            Kind::Roof | Kind::RoofPlane | Kind::LowSlopeArea => Some(("surface_area", "SF")),
            Kind::Parapet => Some(("plan_length", "LF")),
            k if k.is_run() => Some(("true_length", "LF")),
            Kind::Wall => Some(("net_area", "SF")),
            Kind::Floor => Some(("plan_area", "SF")),
            // Concrete is bought by the cubic yard.
            Kind::Footing => Some(("volume", "CY")),
            // A beam is bought by the foot, a pad footing by its concrete; a post by the
            // piece, which is no figure of it (call 164).
            Kind::Beam => Some(("length", "LF")),
            Kind::PadFooting => Some(("volume", "CY")),
            Kind::Room => Some(("floor_area", "SF")),
            Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable => Some(("true_length", "LF")),
            _ => None,
        }
    }
    /// What an allowance on a thing of this kind is a rate on, and the unit: the one figure it is bought by, or, for a
    /// thing set down (a light or plumbing fixture, an appliance, a cabinet), each of it, which is no figure of it (call
    /// 480 point 10; AIA A201-2017 3.8). None for a kind that takes no allowance.
    pub fn allowance_by(self) -> Option<(Option<&'static str>, &'static str)> {
        match self {
            Kind::Fixture | Kind::Furnishing | Kind::Equipment => Some((None, "EA")),
            k => k.priced_by().map(|(figure, unit)| (Some(figure), unit)),
        }
    }
    /// The quantities worked out for an element of this kind, each with its unit.
    pub fn measures(self) -> &'static [(&'static str, &'static str)] {
        if self == Kind::LowSlopeArea {
            // And its tapered insulation, laid out to its drains (call 139).
            &[("plan_area", "SF"), ("slope_factor", ""), ("surface_area", "SF"), ("squares", "SQ"), ("drains", "EA"), ("thinnest", "in"), ("thickest", "in"), ("average_thickness", "in"), ("board_feet", "BF"), ("valley_length", "LF")]
        } else if self == Kind::RoofPlane {
            // Its rafters only where a line of it or of its roof names them (call 165).
            &[("plan_area", "SF"), ("slope_factor", ""), ("surface_area", "SF"), ("squares", "SQ"), ("rafters", "EA"), ("rafter_length", "LF"), ("rafter_longest", "ft")]
        } else if self.is_area() {
            &[("plan_area", "SF"), ("slope_factor", ""), ("surface_area", "SF"), ("squares", "SQ")]
        } else if self == Kind::Parapet {
            &[("plan_length", "LF"), ("face_area", "SF")]
        } else if matches!(self, Kind::Eave | Kind::Rake) {
            // Its overhang only where a line of it names it (call 185).
            &[("plan_length", "LF"), ("true_length", "LF"), ("overhang", "ft")]
        } else if self.is_run() {
            &[("plan_length", "LF"), ("true_length", "LF")]
        } else if self == Kind::Wall {
            // The four after the thickness only where what is priced on it names its framing (call 137); the last four only where a line names them (calls 175, 185, 192).
            &[("plan_length", "LF"), ("height", "ft"), ("face_area", "SF"), ("opening_area", "SF"), ("net_area", "SF"), ("thickness", "ft"), ("studs", "EA"), ("plate_length", "LF"), ("header_length", "LF"), ("sill_length", "LF"), ("net_length", "LF"), ("outside_corners", "EA"), ("corner_board_length", "LF"), ("gable_area", "SF"), ("outside_length", "LF"), ("outside_area", "SF"), ("outside_net_area", "SF"), ("outside_net_length", "LF"), ("inside_length", "LF"), ("inside_area", "SF"), ("inside_net_area", "SF"), ("both_faces_net_area", "SF")]
        } else if matches!(self, Kind::Door | Kind::Window | Kind::Opening) {
            // Its casing only where a line of it names it (call 185).
            &[("width", "ft"), ("height", "ft"), ("opening_area", "SF"), ("casing_length", "LF")]
        } else if self == Kind::Roof {
            // The whole roof, from its planes and lines (call 134).
            &[("surface_area", "SF"), ("squares", "SQ"), ("eave_length", "LF"), ("rake_length", "LF"), ("hip_length", "LF"), ("ridge_length", "LF"), ("valley_length", "LF"), ("headwall_length", "LF"), ("rafters", "EA"), ("rafter_length", "LF"), ("rafter_longest", "ft")]
        } else if self == Kind::Footing {
            &[("plan_length", "LF"), ("width", "ft"), ("depth", "ft"), ("volume", "CY")]
        } else if self == Kind::Beam {
            // Its weight only where its type gives a weight per foot (call 164).
            &[("length", "LF"), ("width", "ft"), ("depth", "ft"), ("weight", "LB"), ("section_area", "SF"), ("volume", "CY")]
        } else if self == Kind::Post {
            &[("height", "LF"), ("width", "ft"), ("depth", "ft"), ("section_area", "SF"), ("volume", "CY")]
        } else if self == Kind::PadFooting {
            &[("width", "ft"), ("length", "ft"), ("thickness", "ft"), ("plan_area", "SF"), ("form_area", "SF"), ("volume", "CY")]
        } else if self == Kind::Floor {
            &[("plan_area", "SF"), ("perimeter", "LF"), ("thickness", "ft"), ("joists", "EA"), ("joist_length", "LF"), ("joist_longest", "ft"), ("rim_length", "LF")]
        } else if self == Kind::Room {
            // Its walls' board at their faces, less its openings (call 144).
            &[("floor_area", "SF"), ("gross_area", "SF"), ("perimeter", "LF"), ("wall_area", "SF"), ("wall_run", "LF"), ("base_run", "LF"), ("receptacles", "EA")]
        } else if matches!(self, Kind::Equipment | Kind::Fixture | Kind::Furnishing) {
            // A thing set in place has the figures of its size, so a line can be priced by
            // them: a countertop by its plan_area (call 155).
            &[("width", "ft"), ("depth", "ft"), ("height", "ft"), ("plan_area", "SF")]
        } else if self == Kind::Duct {
            &[("true_length", "LF"), ("surface_area", "SF")]
        } else if matches!(self, Kind::Pipe | Kind::Conduit | Kind::Cable) {
            &[("true_length", "LF")]
        } else {
            &[]
        }
    }
}

/// `pl::job`: what the root element carries.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobInfo {
    pub title: String,
    /// The unit derived lengths are worked out in. Only "ft" is accepted. Entered values
    /// carry their own units.
    pub length_unit: String,
    /// The number the next new element's path will take.
    pub next_id: u32,
}

/// `pl::outline`: the footprint of an area as traced on the plan, in feet or in inches,
/// traced either way round. `eave` is the low edge the pitch rises from, given as its own line so that
/// re-tracing or re-ordering the outline cannot quietly change which edge is the eave.
/// It has to lie along one edge of the outline. `eave_height` is that edge's height.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outline {
    pub points: Val<Vec<P2>>,
    pub eave: Val<[P2; 2]>,
    pub eave_height: Val<Len>,
}

impl Outline {
    /// The outline's points in feet, whatever unit they were entered in.
    pub fn points_ft(&self) -> Option<Vec<P2>> {
        let d = units::coord_divisor(&self.points.unit).ok()?;
        self.points.value.as_ref().map(|pts| pts.iter().map(|p| [p[0] / d, p[1] / d]).collect())
    }
    /// The eave line in feet.
    pub fn eave_ft(&self) -> Option<[P2; 2]> {
        self.eave.value.as_ref().and_then(|line| points_in_feet(line, &self.eave.unit))
    }
}

/// `pl::pitch`: rise in inches for every 12 inches of run.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pitch(pub Val<f64>);

/// `pl::taper`: the roof drains on a low-slope area and how thick its tapered insulation
/// is at a drain (call 139). The slope the insulation makes is the area's pitch: with
/// drains on it the deck is taken as level, and the pitch is the finished slope the taper
/// builds. The rest (where it is thickest, its board feet, its valleys) is laid out by
/// `buildos_roofing::taper` and never typed.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Taper {
    /// Each drain's place on the plan.
    pub drains: Val<Vec<P2>>,
    /// How thick the insulation is at a drain: the thinnest it is anywhere.
    pub at_drain: Val<Len>,
}

impl Taper {
    /// The drains in feet, whatever unit they were entered in.
    pub fn drains_ft(&self) -> Option<Vec<P2>> {
        let d = units::coord_divisor(&self.drains.unit).ok()?;
        self.drains.value.as_ref().map(|pts| pts.iter().map(|p| [p[0] / d, p[1] / d]).collect())
    }
}

/// What the work does to a thing, in the BIM standard's own words for an element's
/// Status (IFC `PEnum_ElementStatus`: NEW, EXISTING, DEMOLISH, TEMPORARY), as BIMCraft
/// holds it (`crates/core/src/phasing.rs`, `Status`). A thing with no mark is new.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorkStatus {
    New,
    /// Standing before the work and after it: existing to remain.
    Existing,
    /// Standing before the work and taken down in it.
    Demolish,
    /// Put up and taken down within the work: shoring, a temporary wall.
    Temporary,
}

impl WorkStatus {
    /// As a builder says it on a plan.
    pub fn said(self) -> &'static str {
        match self {
            WorkStatus::New => "new",
            WorkStatus::Existing => "existing to remain",
            WorkStatus::Demolish => "to demolish",
            WorkStatus::Temporary => "temporary",
        }
    }
    /// The word typed for it.
    pub fn read(word: &str) -> Option<WorkStatus> {
        match word.trim().to_lowercase().as_str() {
            "new" => Some(WorkStatus::New),
            "existing" | "existing to remain" | "remain" => Some(WorkStatus::Existing),
            "demolish" | "demo" | "to demolish" | "remove" => Some(WorkStatus::Demolish),
            "temporary" | "temp" => Some(WorkStatus::Temporary),
            _ => None,
        }
    }
}

/// `pl::work`: what the work does to this thing (call 148). Left out, the thing is new.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Work {
    pub status: Val<WorkStatus>,
}

/// Whether a wall carries the floor or roof above it: the trade's two words (call 160).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bearing {
    #[serde(rename = "bearing")]
    Bearing,
    #[serde(rename = "not bearing")]
    NotBearing,
}

impl Bearing {
    pub fn said(self) -> &'static str {
        match self {
            Bearing::Bearing => "bearing",
            Bearing::NotBearing => "not bearing",
        }
    }
    /// The word typed for it: the two words and the ways the trade writes them (load
    /// bearing, load-bearing; non-bearing, nonbearing), in any capitals and spacing, and
    /// no other. It is said back as its two words.
    pub fn read(word: &str) -> Result<Bearing, String> {
        match word.replace('-', " ").split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase().as_str() {
            "bearing" | "load bearing" => Ok(Bearing::Bearing),
            "not bearing" | "non bearing" | "nonbearing" => Ok(Bearing::NotBearing),
            _ => Err(format!("{:?} is not a word for it: a wall is \"bearing\" or \"not bearing\"", word.trim())),
        }
    }
}

/// `pl::hidden`: what is said of a wall the work opens (call 160): whether it is bearing,
/// and what runs inside it, each with how sure it is and where that came from. Left out,
/// nothing was said; a thing not said is not known, and is asked of a wall the work opens.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hidden {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bearing: Option<Val<Bearing>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_the_wall: Option<Val<String>>,
}

/// The paths of everything marked to demolish: gone when the work is done.
pub fn demolished(world: &mut World) -> std::collections::HashSet<String> {
    let mut q = world.query::<(&Node, &Work)>();
    q.iter(world).filter(|(_, w)| w.status.value == Some(WorkStatus::Demolish)).map(|(n, _)| n.path.clone()).collect()
}

/// `pl::run`: a line on the plan (an eave, a hip, a parapet) by its two ends, and the
/// paths of the planes it lies on.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub ends: Val<[P2; 2]>,
    #[serde(default)]
    pub planes: Vec<String>,
}

impl Run {
    /// The line's two ends in feet, whatever unit they were entered in.
    pub fn ends_ft(&self) -> Option<[P2; 2]> {
        self.ends.value.as_ref().and_then(|ends| points_in_feet(ends, &self.ends.unit))
    }
}

/// `pl::height`: how tall a wall-like element stands (a parapet above the deck), in the
/// unit it was entered in.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Height(pub Val<Len>);

/// `pl::condition`: the condition assigned to the element, by name.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Condition(pub Val<String>);

/// A cost code and the scheme it belongs to. The scheme is written out on every code
/// because which scheme is primary has not been ruled on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostCode {
    pub scheme: String,
    pub code: String,
    pub title: String,
}

/// One priced line hanging off an element, worked in steps that each stay visible:
/// formula, then quantity, then waste, then order units.
///
/// `quantity` is the line's formula, readable and editable on the line: a measure of this
/// element taken as it stands (`surface_area`), or arithmetic over the element's measures,
/// a parapet's `height`, and the values entered on the line
/// (`plan_length * stretch_out`, `plan_length * sides / spacing`). So the line follows the
/// geometry.
///
/// `stretch_out` is the width of the flat sheet a profile is bent from, as the detail
/// gives it (usually in inches). It belongs to the line, not to the material: the same
/// copper is 12 in at an eave and 36 in in a valley. `inputs` are any other values the
/// formula names: a spacing, a number of sides.
///
/// `waste` is a percentage added to the quantity. `order` turns the result into what is
/// bought: sheets of so many SF, pounds at so many per SF.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CostLine {
    pub description: String,
    pub quantity: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stretch_out: Option<Val<Len>>,
    /// Each a length (`ft`, `in`, `ft-in`) or a plain number (no unit).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub inputs: BTreeMap<String, Val<Len>>,
    /// Percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waste: Option<Val<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
    /// Dollars for each of what the line is priced in. A line made of the element's
    /// material (`of_material`) carries none: its price is the material's.
    #[serde(default = "CostLine::no_price_of_its_own", skip_serializing_if = "CostLine::is_no_price_of_its_own")]
    pub unit_cost: Val<f64>,
    /// Which row of the recap the line's amount lands in. A line with none is named by
    /// the recap and left out of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub class: Option<Class>,
    /// Which of the sixteen divisions the line's work is: where its amount lands when
    /// the estimate is read division by division. A line with none is named by the
    /// recap and is in no division's total.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub division: Option<Division>,
    /// Switched off: the line stays on the sheet with what it would come to, and is out
    /// of every total. Only a Labor line can be.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// The line is made of the element's material (`pl::material`): how it is ordered and
    /// what it costs are the material's, so changing the element's material reprices it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub of_material: bool,
    /// The material the line is made of, by its name in the job's price list (call 384): how it is ordered and what it
    /// costs are that material's, as for a line made of the element's material; waste, the quantity and the stretch-out
    /// stay the line's. Never with `of_material`. Saved only where it is said, so a job saved before reads as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_of: Option<String>,
    /// The trade whose crew does it, where that is not its division's own (call 464 part B): a Labor line with no rate of
    /// its own is priced at that trade's rate (`crews`). Only a Labor line in hours names one. Saved only where it is said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crew: Option<String>,
}

impl CostLine {
    /// A line priced by one measure and nothing else.
    pub fn of(description: &str, quantity: &str, unit_cost: Val<f64>) -> CostLine {
        CostLine { description: description.into(), quantity: quantity.into(), stretch_out: None, inputs: BTreeMap::new(), waste: None, order: None, unit_cost, class: None, division: None, off: false, of_material: false, made_of: None, crew: None }
    }
    /// A line made of the element's material: ordered and priced as the material is.
    pub fn of_material(description: &str, quantity: &str) -> CostLine {
        CostLine { of_material: true, class: Some(Class::Material), ..CostLine::of(description, quantity, CostLine::no_price_of_its_own()) }
    }
    /// What stands where a unit cost would on a line that has no price of its own. It is
    /// not a value anyone can enter: an entered value says where it came from.
    pub fn no_price_of_its_own() -> Val<f64> {
        Val { value: None, unit: String::new(), status: Status::Unknown, source: String::new() }
    }
    pub fn is_no_price_of_its_own(v: &Val<f64>) -> bool {
        *v == CostLine::no_price_of_its_own()
    }
    /// The line's price and how it is ordered are a material's: the element's (`of_material`) or a named one
    /// (`made_of`). Such a line carries neither itself.
    pub fn priced_by_material(&self) -> bool {
        self.of_material || self.made_of.is_some()
    }
    /// The line is in-house work: it is priced in hours.
    pub fn in_hours(&self) -> bool {
        self.order.as_ref().is_some_and(|o| o.unit == HOURS)
    }
}

/// The sixteen divisions a building's work is estimated under: those of CSI MasterFormat
/// as published through its 1995 edition (DECISIONS.md call 57 has the list's source).
/// In the job file a division is its number, 1 to 16.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Division {
    GeneralRequirements = 1,
    SiteConstruction,
    Concrete,
    Masonry,
    Metals,
    WoodAndPlastics,
    ThermalAndMoistureProtection,
    DoorsAndWindows,
    Finishes,
    Specialties,
    Equipment,
    Furnishings,
    SpecialConstruction,
    ConveyingSystems,
    Mechanical,
    Electrical,
}

impl Division {
    pub const ALL: [Division; 16] = [
        Division::GeneralRequirements,
        Division::SiteConstruction,
        Division::Concrete,
        Division::Masonry,
        Division::Metals,
        Division::WoodAndPlastics,
        Division::ThermalAndMoistureProtection,
        Division::DoorsAndWindows,
        Division::Finishes,
        Division::Specialties,
        Division::Equipment,
        Division::Furnishings,
        Division::SpecialConstruction,
        Division::ConveyingSystems,
        Division::Mechanical,
        Division::Electrical,
    ];

    pub fn number(self) -> u8 {
        self as u8
    }

    pub fn title(self) -> &'static str {
        match self {
            Division::GeneralRequirements => "General Requirements",
            Division::SiteConstruction => "Site Construction",
            Division::Concrete => "Concrete",
            Division::Masonry => "Masonry",
            Division::Metals => "Metals",
            Division::WoodAndPlastics => "Wood and Plastics",
            Division::ThermalAndMoistureProtection => "Thermal and Moisture Protection",
            Division::DoorsAndWindows => "Doors and Windows",
            Division::Finishes => "Finishes",
            Division::Specialties => "Specialties",
            Division::Equipment => "Equipment",
            Division::Furnishings => "Furnishings",
            Division::SpecialConstruction => "Special Construction",
            Division::ConveyingSystems => "Conveying Systems",
            Division::Mechanical => "Mechanical",
            Division::Electrical => "Electrical",
        }
    }

    /// "Division 7, Thermal and Moisture Protection".
    pub fn said(self) -> String {
        format!("Division {}, {}", self.number(), self.title())
    }

    pub fn of_number(n: u8) -> Option<Division> {
        Division::ALL.get(usize::from(n).wrapping_sub(1)).copied()
    }

    /// A division as a person writes it: its number (`7`, `07`, `Division 7`, `Div. 7`)
    /// or its title, capitals aside.
    pub fn parse(text: &str) -> Result<Division, String> {
        let t = text.trim();
        let lower = t.to_ascii_lowercase();
        let number = lower.strip_prefix("division").or_else(|| lower.strip_prefix("div.")).or_else(|| lower.strip_prefix("div")).unwrap_or(&lower).trim();
        if let Ok(n) = number.parse::<u8>() {
            return Division::of_number(n).ok_or_else(|| format!("{t:?} is not a division: there are sixteen, 1 to 16"));
        }
        Division::ALL
            .iter()
            .copied()
            .find(|d| d.title().eq_ignore_ascii_case(t))
            .ok_or_else(|| format!("{t:?} is not a division: give its number, 1 to 16, or its title ({})", Division::ALL.iter().map(|d| format!("{} {}", d.number(), d.title())).collect::<Vec<_>>().join(", ")))
    }
}

impl Serialize for Division {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u8(self.number())
    }
}

impl<'de> Deserialize<'de> for Division {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Division, D::Error> {
        let n = u8::deserialize(d)?;
        Division::of_number(n).ok_or_else(|| serde::de::Error::custom(format!("{n} is not a division: there are sixteen, 1 to 16")))
    }
}

/// The order unit of in-house work. A line in hours carries a production rate as its
/// order factor (`SF/hr`: so many to the man-hour; or `hr/SF`) and dollars an hour as its
/// unit cost.
pub const HOURS: &str = "hr";

/// The rows of the recap. A line is one of them and its amount lands in that row and no
/// other.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Class {
    Material,
    /// In-house work on site, by a production rate.
    Labor,
    /// In-house work in the shop, by a production rate.
    Fabrication,
    /// In-house supervision, in hours.
    Supervision,
    /// Somebody else's work: a quantity and a price.
    Subcontract,
    /// General conditions: what the job costs that is not built into it.
    General,
}

impl Class {
    pub const ALL: [Class; 6] = [Class::Material, Class::Labor, Class::Fabrication, Class::Supervision, Class::Subcontract, Class::General];
    pub fn title(self) -> &'static str {
        match self {
            Class::Material => "Material",
            Class::Labor => "Labor",
            Class::Fabrication => "Fabrication",
            Class::Supervision => "Supervision",
            Class::Subcontract => "Subcontract",
            Class::General => "General conditions",
        }
    }
    /// In-house work, counted in hours.
    pub fn in_hours(self) -> bool {
        matches!(self, Class::Labor | Class::Fabrication | Class::Supervision)
    }
    /// The column of the estimate sheet the class's amounts stand in.
    pub fn column(self) -> Column {
        match self {
            Class::Material => Column::Material,
            Class::Labor | Class::Fabrication | Class::Supervision => Column::Labor,
            Class::Subcontract | Class::General => Column::General,
        }
    }
    /// A class as it is typed: its name, in any capitals; `sub` and `general` are enough.
    pub fn parse(text: &str) -> Result<Class, String> {
        match text.trim().to_lowercase().as_str() {
            "material" => Ok(Class::Material),
            "labor" => Ok(Class::Labor),
            "fabrication" => Ok(Class::Fabrication),
            "supervision" => Ok(Class::Supervision),
            "subcontract" | "sub" => Ok(Class::Subcontract),
            "general" | "general conditions" => Ok(Class::General),
            _ => Err(format!("{text:?} is not a cost type; a line is material, labor, fabrication, supervision, subcontract or general")),
        }
    }
}

/// The three money columns of the estimate sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Column {
    Material,
    Labor,
    General,
}

/// How a line's quantity becomes what is bought. `factor` carries the conversion in its
/// unit: `SF/sheet` (the quantity is divided: 30 SF to a sheet) or `lb/SF` (multiplied:
/// 1.25 lb to the SF). `round_up` buys whole ones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Order {
    pub unit: String,
    pub factor: Val<f64>,
    #[serde(default)]
    pub round_up: bool,
}

/// `pl::cost`: the element's cost code and its lines.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cost {
    pub code: Val<CostCode>,
    #[serde(default)]
    pub lines: Vec<CostLine>,
}

/// `pl::schedule`: the work breakdown code the element belongs to.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkCode {
    pub wbs: Val<String>,
}

/// `pl::measure`: every quantity worked out from this element's geometry, by name.
/// Nobody types these. They are recomputed whenever the job changes and on every load.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Measure(pub BTreeMap<String, Derived>);

/// What one cost line works out to, step by step. Each step is a figure with its own
/// formula, unit and status.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineFigures {
    /// The line's formula worked out.
    pub quantity: Derived,
    /// With the line's waste added, when it has waste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_waste: Option<Derived>,
    /// In order units, when the line has them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Derived>,
    /// What the line comes to in dollars: what it is priced in, times its unit cost. A
    /// line with no price has no extension, and its note says so. (Absent only in a file
    /// saved before lines were extended; it is worked out again on load.)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extension: Option<Derived>,
    /// For a line made of the element's material: what it comes to at each supplier's
    /// price for that material, by the supplier's name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quotes: BTreeMap<String, Derived>,
}

/// `pl::line_quantities`: what each cost line on the element works out to, by the line's
/// description. Nobody types these; like measures they are recomputed on every change and
/// every load.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LineQuantities(pub BTreeMap<String, LineFigures>);

/// `pl::recipe`: on a Condition element, the kinds of element the condition can be
/// applied to and the cost code and lines an element gets when it is.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub applies_to: Vec<Kind>,
    pub cost: Cost,
}

/// Attributes in the file this program does not know. They are kept and written back
/// untouched, so a file that passes through loses nothing.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Foreign(pub BTreeMap<String, serde_json::Value>);

/// `pl::priced_as` (call 363): on the job. What each kind of thing that has no type (a room, a roof plane, an eave)
/// is priced as, kind by kind: the name of an assembly of the job that goes on that kind, which each one drawn takes.
/// Keyed by the kind as `pl::class` writes it ("Room", "RoofPlane"). Left out of the file when nothing is said.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PricedAs(pub BTreeMap<String, String>);

impl PricedAs {
    /// The kind a key names, as `pl::class` writes it.
    pub fn kind_of(key: &str) -> Option<Kind> {
        serde_json::from_value(serde_json::Value::String(key.to_string())).ok()
    }
    /// The key a kind is held under.
    pub fn key(kind: Kind) -> String {
        serde_json::to_value(kind).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default()
    }
    /// What a kind is priced as, where it is said.
    pub fn of(&self, kind: Kind) -> Option<&str> {
        self.0.get(&Self::key(kind)).map(String::as_str)
    }
}

/// The kinds a job may say what every one is priced as (call 363 point 2): those an assembly goes on that have no type.
/// A wall, a strip footing, a floor, a door and a window are priced by their type (point 7).
pub fn priced_by_kind(kind: Kind) -> bool {
    matches!(kind, Kind::Room | Kind::Roof | Kind::RoofPlane | Kind::LowSlopeArea | Kind::Eave | Kind::Rake | Kind::Hip | Kind::Ridge | Kind::Valley | Kind::Headwall | Kind::PitchBreak | Kind::Parapet)
}

/// `pl::priced_as` checked: on the job only, each key a kind that has no type, each assembly named with no stray spaces.
pub fn check_priced_as(path: &str, kind: Kind, p: &PricedAs) -> Result<(), String> {
    if kind != Kind::Job {
        return Err(format!("{path}: {kind:#} cannot say what a kind is priced as; only the job can"));
    }
    if p.0.is_empty() {
        return Err(format!("{path} priced as: says nothing; leave it out"));
    }
    for (key, assembly) in &p.0 {
        let Some(k) = PricedAs::kind_of(key) else { return Err(format!("{path} priced as: {key:?} is not a kind of thing")) };
        if !priced_by_kind(k) {
            let by = if matches!(k, Kind::Wall | Kind::Footing | Kind::Floor | Kind::Door | Kind::Window | Kind::Opening) { "are priced by their type" } else { "are not priced by kind" };
            return Err(format!("{path} priced as: {} {by}", k.plural()));
        }
        if assembly.trim().is_empty() || assembly.trim() != assembly {
            return Err(format!("{path} priced as: {}: has to name an assembly, or be left out", k.plural()));
        }
    }
    Ok(())
}

pub const K_PRICED_AS: &str = "pl::priced_as";
pub const K_CLASS: &str = "pl::class";
pub const K_JOB: &str = "pl::job";
pub const K_OUTLINE: &str = "pl::outline";
pub const K_PITCH: &str = "pl::pitch";
pub const K_TAPER: &str = "pl::taper";
pub const K_WORK: &str = "pl::work";
pub const K_HIDDEN: &str = "pl::hidden";
pub const K_RUN: &str = "pl::run";
pub const K_HEIGHT: &str = "pl::height";
pub const K_CONDITION: &str = "pl::condition";
pub const K_COST: &str = "pl::cost";
pub const K_SCHEDULE: &str = "pl::schedule";
pub const K_MEASURE: &str = "pl::measure";
/// How one edge of a footprint rises: at a pitch, or not at all (a gable end, which stands
/// upright and carries no roof plane of its own). In the file a pitch is its number of
/// inches in 12 and a gable is the word `"gable"`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rise {
    Pitch(f64),
    Gable,
}

impl Serialize for Rise {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Rise::Pitch(x) => x.serialize(s),
            Rise::Gable => "gable".serialize(s),
        }
    }
}

impl<'de> Deserialize<'de> for Rise {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match serde_json::Value::deserialize(d)? {
            serde_json::Value::Number(n) => n.as_f64().map(Rise::Pitch).ok_or_else(|| serde::de::Error::custom("a pitch is a number")),
            serde_json::Value::String(s) if s == "gable" => Ok(Rise::Gable),
            other => Err(serde::de::Error::custom(format!("an edge rises at a pitch (a number of inches in 12) or is \"gable\"; {other} is neither"))),
        }
    }
}

/// `pl::footprint`: on a Roof, the outline the roof stands on, the height of its eaves, and
/// how each edge rises. Edge i runs from point i to the next. From these the roof is
/// solved: where the slopes meet gives the planes, and the planes give the hips, valleys
/// and ridges. Nobody enters those; change a pitch or move a corner and they follow.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Footprint {
    pub points: Val<Vec<P2>>,
    /// The height of the eave's edge above the job's zero: the fascia's height, as a framer types it.
    pub eave_height: Val<Len>,
    /// How far past its walls' outside faces the eave line was drawn (call 505). Absent in a job saved before it, whose
    /// outline may say it in its source; read by `building::overhang_of`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub overhang: Option<Val<Len>>,
    /// Plumb from the top outside edge of the plate to the rafter's top edge (call 505). Absent where none was said, which
    /// reads as 0 ft, Assumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_above_plate: Option<Val<Len>>,
    pub edges: Vec<Val<Rise>>,
}

impl Footprint {
    /// The footprint's points in feet, whatever unit they were entered in.
    pub fn points_ft(&self) -> Option<Vec<P2>> {
        let d = units::coord_divisor(&self.points.unit).ok()?;
        self.points.value.as_ref().map(|pts| pts.iter().map(|p| [p[0] / d, p[1] / d]).collect())
    }
}

/// `pl::solved`: on a plane or a line the solver made, the roof it was solved from and,
/// for a plane, which edge of the footprint it rises from (counted from 1). The solver
/// replaces what carries this and leaves alone what does not.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Solved {
    pub from: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<usize>,
}

pub const K_LINE_QUANTITIES: &str = "pl::line_quantities";
pub const K_ALLOWANCE: &str = "pl::allowance";
pub const K_PRICED: &str = "pl::priced";

/// `pl::allowance`: a design-phase price for the element as a whole: so many dollars for
/// each SF or LF of the one figure a thing of its kind is bought by (`Kind::priced_by`).
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allowance {
    pub rate: Val<f64>,
    /// Which carries the thing in the price: this allowance, or its cost lines. The
    /// estimator's choice, and never changed by the program (call 462). A job saved before
    /// there was a choice does not have it, and `file::load` settles it once.
    #[serde(default)]
    pub carry: Carry,
}

/// What carries a thing that has an allowance in the price ("Carry: Allowance / Lines").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Carry {
    #[default]
    Allowance,
    Lines,
}

/// `pl::priced`: what the element comes to, both ways, by name: `allowance` (its figure
/// times its allowance rate), `detail` (its cost lines' extensions added up),
/// `detail_rate` (the detail over the same figure), `difference` (detail less allowance)
/// and `difference_percent`. Nobody types these; like measures they are worked out again
/// on every change and every load.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Priced(pub BTreeMap<String, Derived>);
/// `pl::solve`: on a Roof with a footprint, what the last solve came to: whether the roof
/// could be solved, and what there is to know about how its planes meet. Worked out, never
/// typed; it is worked out again on every load.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SolveState {
    /// Empty when the roof is solved. Otherwise why it could not be.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub not_solved: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

pub const K_MATERIAL: &str = "pl::material";
pub const K_SUPPLY: &str = "pl::supply";
pub const K_MARKUP: &str = "pl::markup";

/// `pl::material`: what the element is made of, by the name of a Material element of the
/// job. Its cost lines marked `of_material` are ordered and priced as that material is.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MadeOf(pub Val<String>);

/// `pl::supply`: on a Material element, how it is bought and what it costs. `order` is
/// how what is measured becomes what is bought (pounds at so many to the SF, sheets of so
/// many SF); without one it is bought as it is measured. `price` is the generic price for
/// each of what is bought (`$/lb`); `quotes` are the same from suppliers, by name.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Supply {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<Order>,
    pub price: Val<f64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quotes: BTreeMap<String, Val<f64>>,
    /// The job's price where it goes by size (call 533): each size's, by the size as the yard's sheet writes it (`9'-0" wall`).
    /// `price` then holds the first size's and prices no line; what a line comes to is worked from these
    /// (`pricelist::at_sizes`), and an average is never held.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub price_by_size: BySize,
    /// A supplier's quote where it goes by size, the same way. Its entry in `quotes` then has no price and says so.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub quotes_by_size: BTreeMap<String, BySize>,
    /// The suppliers whose quote is held as far from what it was compared with, and what that was: `HELD_JOBS` or
    /// `HELD_YARDS`. The figures are said from what the job has now, and are never kept here.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub held: BTreeMap<String, String>,
}

/// Prices by size: each by the size as the yard's sheet writes it.
pub type BySize = BTreeMap<String, Val<f64>>;

/// What a held quote was far from.
pub const HELD_JOBS: &str = "the job's";
pub const HELD_YARDS: &str = "the yards'";

impl Supply {
    /// One bought and priced as said, with nobody's quote.
    pub fn new(order: Option<Order>, price: Val<f64>) -> Supply {
        Supply { order, price, quotes: BTreeMap::new(), price_by_size: BTreeMap::new(), quotes_by_size: BTreeMap::new(), held: BTreeMap::new() }
    }

    /// The job's prices by size (`whose` None), or a supplier's; None where there is one price, or none.
    pub fn sizes(&self, whose: Option<&str>) -> Option<&BySize> {
        match whose {
            None => Some(&self.price_by_size),
            Some(s) => self.quotes_by_size.get(s),
        }
        .filter(|m| !m.is_empty())
    }

    /// Whether anybody's price of it goes by size.
    pub fn is_by_size(&self) -> bool {
        !self.price_by_size.is_empty() || !self.quotes_by_size.is_empty()
    }

    /// Whether a supplier has quoted it, at one price or by size.
    pub fn quoted(&self, supplier: &str) -> bool {
        self.sizes(Some(supplier)).is_some() || self.quotes.get(supplier).is_some_and(|v| v.value.is_some())
    }

    /// The job's price set to one price for whatever size.
    pub fn set_price(&mut self, price: Val<f64>) {
        self.price = price;
        self.price_by_size.clear();
    }

    /// What no longer stands on anything taken off: the sizes of a price that is gone (a copy made for a yard has the
    /// builder's price taken out of it, and no other yard's quote), and a hold against a price that is not there.
    pub fn tidy(&mut self) {
        if self.price.value.is_none() {
            self.price_by_size.clear();
        }
        let quotes = &self.quotes;
        self.quotes_by_size.retain(|s, sizes| quotes.contains_key(s) && !sizes.is_empty());
        let quoted: Vec<String> = self.quotes.keys().filter(|s| self.quoted(s)).cloned().collect();
        let priced = self.price.value.is_some();
        self.held.retain(|s, against| quoted.contains(s) && if against == HELD_JOBS { priced } else { quoted.iter().any(|q| q != s) });
    }
}

/// `pl::markup`: on the job, overhead and profit, each a percentage. Overhead is taken on
/// the job cost; profit on the job cost and the overhead together.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Markup {
    pub overhead: Val<f64>,
    pub profit: Val<f64>,
}

/// What a bid request was cut to (call 440): one division, one system by its name, or, not cut, the lines classed
/// Subcontract.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BidScope {
    Division(Division),
    System(String),
    Class(Class),
}

impl BidScope {
    /// "Division 9, Finishes", "system Supply air", "cost type Subcontract".
    pub fn said(&self) -> String {
        match self {
            BidScope::Division(d) => d.said(),
            BidScope::System(name) => format!("system {name}"),
            BidScope::Class(c) => format!("cost type {}", c.title()),
        }
    }
}

/// Where a bid stands (call 440).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BidStatus {
    Submitted,
    Declined,
    Awarded,
}

/// One row of the bid request as it came back: the thing and the line it prices, the request's quantity and unit, and what
/// he wrote. A row he priced has `amount`, and `unit_price` too where that is what he wrote; one he left empty, or that his
/// sheet no longer has, has neither. An amount of nothing is a row at no charge; `excluded` is a row he wrote NIC on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidRow {
    pub on: String,
    pub line: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_price: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excluded: bool,
    /// What his sheet said in the row's other cells, by the request's heading (call 468): empty where he emptied one, and no
    /// entry for a column his sheet does not have. None for a row that was not on his sheet, and on a bid saved before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said: Option<BTreeMap<String, String>>,
    /// "struck through" or "hidden" where the workbook shows the row so: named, and not counted as priced (call 468).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub out: String,
}

/// The words of a cell above his sheet's headings, and how many rows from them it stands (call 468).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidWord {
    pub at: i64,
    pub words: String,
}

/// A row of his own on the bid request (call 449): his words and his dollars. It prices no line of ours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidOwn {
    pub words: String,
    pub amount: f64,
}

/// How sure it is that a bid was awarded or declined, and where that is from (call 499).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidDecided {
    pub status: Status,
    pub source: String,
}

/// A sum of his own rows on his sheet that is not what they come to (call 499): his words, his figure, and the rows' own.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BidSum {
    pub words: String,
    pub amount: f64,
    pub rows: f64,
}

/// `pl::bid`: on a Bid under the job, what a subcontractor bid on a scope (call 440). It is no part of the job's price
/// until it is awarded and `carried`. The dates are the sheet's own words.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bid {
    pub from: String,
    pub scope: BidScope,
    pub status: BidStatus,
    /// Named once the bid is awarded or declined, and not before (call 499).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided: Option<BidDecided>,
    /// Awarded, and its Total stands in the price for our figures for the rows it prices (call 538). Absent for an award beside the
    /// price, and on every job saved before.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub carried: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<Val<f64>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<BidRow>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own: Vec<BidOwn>,
    /// Sums of his own that are not the sum of his rows (call 499). One that is, is his arithmetic and is not kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sums: Vec<BidSum>,
    /// What his sheet has that the reading has no place for, in his words, in the order of the sheet (call 451).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<String>,
    /// His Total is one sum for the whole request, as the reading saw it: every row there, and nothing written on any (call
    /// 451).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub whole: bool,
    /// What his sheet said above its headings: with each row's `said`, what `bids` and `show` set against the job as it is
    /// (call 468). Empty on a bid saved before, which was compared once, when read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub words: Vec<BidWord>,
    /// One Total, nothing written in any row's price cells and no row of his own (call 468).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lump: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub includes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub excludes: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub good_until: String,
    /// Who made it out: the one cell beside Bid by (call 454).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub dated: String,
    /// The sheet it was read from, without its folders.
    pub sheet: String,
}

pub const K_BID: &str = "pl::bid";
pub const K_SOLVE: &str = "pl::solve";
pub const K_FOOTPRINT: &str = "pl::footprint";
pub const K_SOLVED: &str = "pl::solved";
pub const K_RECIPE: &str = "pl::recipe";
