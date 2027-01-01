//! The job's building written as an IFC4 model, for another trade or a designer to read.
//!
//! What is written is what the building model places in space: each level; each wall as
//! a rectangle on plan pushed up, with a hole for each door and window and the door or
//! window in it; each floor as its outline pushed up; each room as the outline its
//! floor area is the area of; the roof's planes as they lie; each duct, pipe, conduit
//! and cable as its section pushed along its run; each fitting, fixture and piece of
//! equipment as its box; each system with what is on it. Lengths are in feet.
//!
//! Every value entered on a thing goes with it, with how sure it is and where it came
//! from, in a property set called `BuildOS_Values`: what is Assumed here is still said
//! to be Assumed in the model another program reads.
//!
//! **What an IFC model has no place for is counted and said, not dropped in silence**:
//! the estimate's lines and prices, materials, conditions, drawings, estimates made
//! before, and what has no shape (each with why).
//!
//! Ours. The shapes are the plain ones this crate's own reader reads back (`lib.rs`),
//! which is how the two are checked against each other.

use buildos_world::name::NAME;
use buildos_world::building::forms::Form;
use buildos_world::solids::along;
use std::collections::{BTreeMap, HashMap};

use buildos_world::building::{self, ConnectorKind, Connectors, Domain, Flow, FittingKind, InSystem, Shape, SystemInfo};
use buildos_world::building::{Hinge, Operation, Swing};
use buildos_world::{roof, view, Cost, Discipline, Fitting, Footprint, Job, JobInfo, Kind, Level, Node, Placed, Rise};

type P3 = [f64; 3];

/// What writing the model did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Written {
    /// The file, as text.
    pub text: String,
    /// How many of each kind of thing were written, by what this program calls it.
    pub made: BTreeMap<String, usize>,
    /// What was not written: what, how many, and why.
    pub not_written: Vec<(String, usize, String)>,
    /// What is to be known of the file by whoever reads it, a line each.
    pub notes: Vec<String>,
}

impl Written {
    /// What was not written, a line for each: "432 cost lines: why". The command line and the window say it as it stands (call 209
    /// point 3: they built "432 x cost line" for themselves, with the command's name in the reason).
    pub fn not_written_said(&self) -> Vec<String> {
        self.not_written
            .iter()
            .map(|(what, n, why)| {
                let many = if *n == 1 {
                    what.clone()
                } else if what == "assembly" {
                    "assemblies".to_string()
                } else if let Some(head) = what.strip_suffix(" made before") {
                    format!("{head}s made before")
                } else if what.ends_with('y') && !what.ends_with("ey") {
                    format!("{}ies", &what[..what.len() - 1])
                } else {
                    format!("{what}s")
                };
                format!("{n} {many}: {why}")
            })
            .collect()
    }
}

/// What sort of quantity an IFC4 base quantity is.
enum Q {
    Length,
    Area,
    Volume,
}

/// The IFC4 base quantity set for a thing of this kind, and for each of its quantities,
/// the figure of ours it is (names from the IFC4 property and quantity set templates:
/// `Qto_FootingBaseQuantities`, `Qto_WallBaseQuantities`, `Qto_SlabBaseQuantities`,
/// `Qto_DoorBaseQuantities`, `Qto_WindowBaseQuantities`, `Qto_SpaceBaseQuantities`).
/// Only figures this program works out are named: a gross volume of a wall, which the
/// program does not keep, is not made up here.
fn base_quantities(kind: Kind) -> Option<(&'static str, &'static [(&'static str, &'static str, Q)])> {
    Some(match kind {
        // A strip footing's, a wall's and a floor's are its solid's as it is written (call 533), by the names here and the figure of
        // ours that says how sure each is (`Solid`); the estimate's own go beside them (`own_quantities`).
        Kind::Footing => ("Qto_FootingBaseQuantities", &[("Length", "plan_length", Q::Length), ("Width", "width", Q::Length), ("Height", "depth", Q::Length), ("NetVolume", "volume", Q::Volume)]),
        // A beam and a post: BIMCraft's `member_quantities` (`ifc.rs:707`), from figures the
        // program has already worked out; a pad footing is a footing (call 164).
        Kind::Beam => ("Qto_BeamBaseQuantities", &[("Length", "length", Q::Length), ("CrossSectionArea", "section_area", Q::Area), ("GrossVolume", "volume", Q::Volume)]),
        Kind::Post => ("Qto_ColumnBaseQuantities", &[("Length", "height", Q::Length), ("CrossSectionArea", "section_area", Q::Area), ("GrossVolume", "volume", Q::Volume)]),
        Kind::PadFooting => ("Qto_FootingBaseQuantities", &[("Length", "length", Q::Length), ("Width", "width", Q::Length), ("Height", "thickness", Q::Length), ("NetVolume", "volume", Q::Volume)]),
        Kind::Wall => ("Qto_WallBaseQuantities", &[("Length", "plan_length", Q::Length), ("Width", "thickness", Q::Length), ("Height", "height", Q::Length), ("GrossSideArea", "face_area", Q::Area), ("NetSideArea", "net_area", Q::Area)]),
        Kind::Floor => ("Qto_SlabBaseQuantities", &[("Width", "thickness", Q::Length), ("Perimeter", "perimeter", Q::Length), ("GrossArea", "plan_area", Q::Area), ("NetArea", "plan_area", Q::Area)]),
        Kind::RoofPlane => ("Qto_SlabBaseQuantities", &[("GrossArea", "surface_area", Q::Area)]),
        Kind::Door => ("Qto_DoorBaseQuantities", &[("Width", "width", Q::Length), ("Height", "height", Q::Length), ("Area", "opening_area", Q::Area)]),
        Kind::Window => ("Qto_WindowBaseQuantities", &[("Width", "width", Q::Length), ("Height", "height", Q::Length), ("Area", "opening_area", Q::Area)]),
        Kind::Opening => ("Qto_OpeningElementBaseQuantities", &[("Width", "width", Q::Length), ("Height", "height", Q::Length), ("Area", "opening_area", Q::Area)]),
        Kind::Room => ("Qto_SpaceBaseQuantities", &[("NetFloorArea", "floor_area", Q::Area), ("GrossFloorArea", "gross_area", Q::Area), ("NetPerimeter", "perimeter", Q::Length)]),
        _ => return None,
    })
}

/// The body a wall, a strip footing or a floor was written as, for the base quantities that stand beside it (call 533). buildingSMART's
/// IFC4 pages: a wall's `Length` is "along the wall center line (even if different to the wall path)", and `IfcWall`'s profile is
/// "given with all wall connections already resolved": the body at its corners, not the line the wall was drawn on. The pages are quoted in
/// `demos/ifcqto.md`.
enum Solid {
    /// So long, so thick, so high; what its openings take out of its face; whether a corner made it longer or shorter than its line.
    Straight { length: f64, thickness: f64, height: f64, cut: f64, at_a_corner: bool },
    /// The area inside its outer line and the length of that line, and the area of its openings.
    Flat { gross: f64, round: f64, cut: f64 },
}

impl Solid {
    /// A base quantity of it, in feet, and what it is, said. None for one that is the thing's own figure as it stands.
    fn figure(&self, called: &str) -> Option<(f64, &'static str)> {
        Some(match (self, called) {
            (Solid::Straight { length, .. }, "Length") => (*length, "the length of the body as written, its corners made"),
            (Solid::Straight { length, height, .. }, "GrossSideArea") => (length * height, "the body's length × its height, openings not taken out"),
            (Solid::Straight { length, height, cut, .. }, "NetSideArea") => (length * height - cut, "the body's length × its height, less its openings"),
            (Solid::Straight { length, thickness, height, .. }, "NetVolume") => (length * thickness * height, "the body's length × width × depth"),
            (Solid::Flat { gross, .. }, "GrossArea") => (*gross, "the area inside the outer edge, openings not taken out"),
            (Solid::Flat { gross, cut, .. }, "NetArea") => (gross - cut, "the area inside the outer edge, less its openings"),
            (Solid::Flat { round, .. }, "Perimeter") => (*round, "round the outer edge"),
            _ => return None,
        })
    }
}

/// The area inside a line round, and how long it is.
fn area_and_round(ring: &[[f64; 2]]) -> (f64, f64) {
    let sides = || (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]));
    ((sides().map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0).abs(), sides().map(|(a, b)| (b[0] - a[0]).hypot(b[1] - a[1])).sum())
}

/// What this program's own set of quantities says of itself and of the base quantities beside it (call 538).
const WHICH_QUANTITIES: &str = "the base quantities are the body's; these are the estimate's, an outside wall's read at its outside face round the corner";

/// The estimate's own figures of a wall, a strip footing or a floor, by names that say what each is measured on: they go in this
/// program's own set beside the base quantities, which are the solid's (call 533).
fn own_quantities(kind: Kind, outside: bool) -> &'static [(&'static str, &'static str, Q)] {
    match (kind, outside) {
        (Kind::Wall, true) => &[("Length, outside face", "plan_length", Q::Length), ("Area, outside face", "face_area", Q::Area), ("Net area, outside face", "net_area", Q::Area)],
        (Kind::Wall, false) => &[("Length, center line", "plan_length", Q::Length), ("Area, one face", "face_area", Q::Area), ("Net area, one face", "net_area", Q::Area)],
        (Kind::Footing, _) => &[("Length, center line", "plan_length", Q::Length), ("Volume", "volume", Q::Volume)],
        (Kind::Floor, _) => &[("Area", "plan_area", Q::Area), ("Edge", "perimeter", Q::Length)],
        _ => &[],
    }
}

/// A number as a STEP file writes one: a point always, no exponent, no negative zero.
fn real(x: f64) -> String {
    let rounded = (x * 1.0e6).round() / 1.0e6;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let s = format!("{rounded:.6}");
    let s = s.trim_end_matches('0');
    s.to_string()
}

/// Text as a STEP file writes it: in quotation marks, a quotation mark doubled, a
/// backslash doubled, and anything outside the plain characters by its number.
pub(crate) fn text(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        match c {
            '\'' => out.push_str("''"),
            '\\' => out.push_str("\\\\"),
            c if (' '..='~').contains(&c) => out.push(c),
            c => {
                let mut units = [0u16; 2];
                out.push_str("\\X2\\");
                for u in c.encode_utf16(&mut units) {
                    out.push_str(&format!("{u:04X}"));
                }
                out.push_str("\\X0\\");
            }
        }
    }
    out.push('\'');
    out
}

fn name_or_none(s: &str) -> String {
    if s.is_empty() {
        "$".to_string()
    } else {
        text(s)
    }
}

/// The 128 bits a thing's identifier is made from: the same for the same thing of the same job every time (call 228: the
/// issue list's identifiers are made from these, so no thing has two).
fn id_bits(job: &str, key: &str) -> u128 {
    let hash = |seed: u64| -> u64 {
        let mut h = seed;
        for b in job.bytes().chain([0u8]).chain(key.bytes()) {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        }
        h ^ (h >> 29)
    };
    (u128::from(hash(0xCBF2_9CE4_8422_2325)) << 64) | u128::from(hash(0x8422_2325_CBF2_9CE4))
}

/// A thing's identifier in the file: 22 characters, the same for the same thing of the
/// same job every time it is written, so a model written again matches the one before.
/// `job` is the job's title and `key` the thing's path (or what else the file names).
/// The one function that makes it: the issue list (`bcf`) calls this too (call 228).
pub fn guid(job: &str, key: &str) -> String {
    const LETTERS: &[u8; 64] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
    let bits = id_bits(job, key);
    let mut out = String::with_capacity(22);
    out.push(LETTERS[((bits >> 126) & 0x3) as usize] as char);
    for i in (0..21).rev() {
        out.push(LETTERS[((bits >> (i * 6)) & 0x3F) as usize] as char);
    }
    out
}

/// The same 128 bits written as the 8-4-4-4-12 hexadecimal form other formats ask of a list's own entries (an issue's identifier).
/// Not random: the same job and key give the same one.
pub fn uuid(job: &str, key: &str) -> String {
    let bits = id_bits(job, &format!("{key} (as a 8-4-4-4-12 identifier)"));
    let h = format!("{bits:032x}");
    format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
}

/// The title the file names the job by: what every identifier in it is made with.
pub fn job_title(job: &mut Job) -> String {
    job.world.get::<JobInfo>(job.root()).map(|j| j.title.clone()).unwrap_or_default()
}

struct Out {
    lines: Vec<String>,
    next: u64,
    job: String,
    body: u64,
    axis: u64,
}

impl Out {
    fn add(&mut self, entity: String) -> u64 {
        self.next += 1;
        self.lines.push(format!("#{}={};", self.next, entity));
        self.next
    }
    fn id(&self, key: &str) -> String {
        text(&guid(&self.job, key))
    }
    fn point(&mut self, p: P3) -> u64 {
        self.add(format!("IFCCARTESIANPOINT(({},{},{}))", real(p[0]), real(p[1]), real(p[2])))
    }
    fn point2(&mut self, p: [f64; 2]) -> u64 {
        self.add(format!("IFCCARTESIANPOINT(({},{}))", real(p[0]), real(p[1])))
    }
    fn dir(&mut self, d: P3) -> u64 {
        self.add(format!("IFCDIRECTION(({},{},{}))", real(d[0]), real(d[1]), real(d[2])))
    }
    /// A place and a turn: where, which way is up for it, and which way is along.
    fn axes(&mut self, o: P3, z: P3, x: P3) -> u64 {
        let (o, z, x) = (self.point(o), self.dir(z), self.dir(x));
        self.add(format!("IFCAXIS2PLACEMENT3D(#{o},#{z},#{x})"))
    }
    /// A place with no turn given: where it is and nothing of which way it points (the standard's default is not a statement).
    fn placed_alone(&mut self, within: Option<u64>, o: P3) -> u64 {
        let o = self.point(o);
        let axes = self.add(format!("IFCAXIS2PLACEMENT3D(#{o},$,$)"));
        let within = within.map(|w| format!("#{w}")).unwrap_or_else(|| "$".to_string());
        self.add(format!("IFCLOCALPLACEMENT({within},#{axes})"))
    }
    fn placed(&mut self, within: Option<u64>, o: P3, z: P3, x: P3) -> u64 {
        let axes = self.axes(o, z, x);
        let within = within.map(|w| format!("#{w}")).unwrap_or_else(|| "$".to_string());
        self.add(format!("IFCLOCALPLACEMENT({within},#{axes})"))
    }
    /// A rectangle `x` by `y` with its middle at `at`, pushed `depth` along its own up.
    fn pushed_rect(&mut self, at: [f64; 2], x: f64, y: f64, depth: f64) -> u64 {
        let middle = self.point2(at);
        let on = self.add(format!("IFCAXIS2PLACEMENT2D(#{middle},$)"));
        let profile = self.add(format!("IFCRECTANGLEPROFILEDEF(.AREA.,$,#{on},{},{})", real(x), real(y)));
        self.pushed(profile, depth)
    }
    /// A wall's body, and with it the line it is drawn on (IFC's "Axis"), from `from` to `to` along
    /// its own x. The body may run past the line at a corner; the line is where the wall was drawn
    /// and how long, and a reader that takes it takes the wall on its line (call 179, C1).
    fn pushed_rect_on_axis(&mut self, at: [f64; 2], x: f64, y: f64, depth: f64, from: f64, to: f64) -> u64 {
        let middle = self.point2(at);
        let on = self.add(format!("IFCAXIS2PLACEMENT2D(#{middle},$)"));
        let profile = self.add(format!("IFCRECTANGLEPROFILEDEF(.AREA.,$,#{on},{},{})", real(x), real(y)));
        let first = self.point2([from, 0.0]);
        let last = self.point2([to, 0.0]);
        let line = self.add(format!("IFCPOLYLINE((#{first},#{last}))"));
        let axis = self.axis;
        let line_rep = self.add(format!("IFCSHAPEREPRESENTATION(#{axis},'Axis','Curve2D',(#{line}))"));
        let at3 = self.axes([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let up = self.dir([0.0, 0.0, 1.0]);
        let solid = self.add(format!("IFCEXTRUDEDAREASOLID(#{profile},#{at3},#{up},{})", real(depth)));
        let body = self.body;
        let body_rep = self.add(format!("IFCSHAPEREPRESENTATION(#{body},'Body','SweptSolid',(#{solid}))"));
        self.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{line_rep},#{body_rep}))"))
    }
    fn pushed_circle(&mut self, radius: f64, depth: f64) -> u64 {
        let middle = self.point2([0.0, 0.0]);
        let on = self.add(format!("IFCAXIS2PLACEMENT2D(#{middle},$)"));
        let profile = self.add(format!("IFCCIRCLEPROFILEDEF(.AREA.,$,#{on},{})", real(radius)));
        self.pushed(profile, depth)
    }
    /// A floor's outline pushed up its thickness, each opening in it left out of the profile.
    fn pushed_floor(&mut self, ring: &[[f64; 2]], depth: f64) -> u64 {
        match building::floor_rings(ring) {
            Some((outline, holes)) if !holes.is_empty() => {
                let outer = self.closed_line(&outline);
                let inner: Vec<String> = holes.iter().map(|h| format!("#{}", self.closed_line(h))).collect();
                let profile = self.add(format!("IFCARBITRARYPROFILEDEFWITHVOIDS(.AREA.,$,#{outer},({}))", inner.join(",")));
                self.pushed(profile, depth)
            }
            _ => self.pushed_outline(ring, depth),
        }
    }
    fn closed_line(&mut self, ring: &[[f64; 2]]) -> u64 {
        let mut points: Vec<String> = Vec::with_capacity(ring.len() + 1);
        for p in ring.iter().chain(ring.first()) {
            points.push(format!("#{}", self.point2(*p)));
        }
        self.add(format!("IFCPOLYLINE(({}))", points.join(",")))
    }
    fn pushed_outline(&mut self, ring: &[[f64; 2]], depth: f64) -> u64 {
        let line = self.closed_line(ring);
        let profile = self.add(format!("IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#{line})"));
        self.pushed(profile, depth)
    }
    fn pushed(&mut self, profile: u64, depth: f64) -> u64 {
        let at = self.axes([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let up = self.dir([0.0, 0.0, 1.0]);
        let solid = self.add(format!("IFCEXTRUDEDAREASOLID(#{profile},#{at},#{up},{})", real(depth)));
        self.shape("SweptSolid", solid)
    }
    /// One flat face in space, by its corners in turn.
    fn face(&mut self, corners: &[P3]) -> u64 {
        let list = corners.iter().map(|p| format!("({},{},{})", real(p[0]), real(p[1]), real(p[2]))).collect::<Vec<_>>().join(",");
        let points = self.add(format!("IFCCARTESIANPOINTLIST3D(({list}))"));
        let index = (1..=corners.len()).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        let face = self.add(format!("IFCINDEXEDPOLYGONALFACE(({index}))"));
        let set = self.add(format!("IFCPOLYGONALFACESET(#{points},.F.,(#{face}),$)"));
        self.shape("Tessellation", set)
    }
    /// A run with no size: only the line it is drawn on, from its own start to `length` along its own
    /// z (IFC's "Axis"), and no body.
    fn line_only(&mut self, length: f64) -> u64 {
        let (first, last) = (self.point([0.0, 0.0, 0.0]), self.point([0.0, 0.0, length]));
        let line = self.add(format!("IFCPOLYLINE((#{first},#{last}))"));
        let axis = self.axis;
        let rep = self.add(format!("IFCSHAPEREPRESENTATION(#{axis},'Axis','Curve3D',(#{line}))"));
        self.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"))
    }
    fn shape(&mut self, how: &str, item: u64) -> u64 {
        let body = self.body;
        let rep = self.add(format!("IFCSHAPEREPRESENTATION(#{body},'Body','{how}',(#{item}))"));
        self.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"))
    }
}

/// What IFC calls a fitting, by what it joins and what it is (call 204 point 6 writes one with no size by the same words).
fn fitting_class(discipline: Discipline, kind: Option<FittingKind>) -> (&'static str, &'static str) {
    match (discipline, kind) {
        (Discipline::Electrical, Some(FittingKind::Bend)) => ("IFCCABLECARRIERFITTING", "BEND"),
        (Discipline::Electrical, Some(FittingKind::Tee)) => ("IFCCABLECARRIERFITTING", "TEE"),
        (Discipline::Electrical, Some(FittingKind::Cross)) => ("IFCCABLECARRIERFITTING", "CROSS"),
        (Discipline::Electrical, Some(FittingKind::Transition)) => ("IFCCABLECARRIERFITTING", "REDUCER"),
        (Discipline::Electrical, _) => ("IFCCABLECARRIERFITTING", "NOTDEFINED"),
        (d, kind) => (
            if d == Discipline::Plumbing { "IFCPIPEFITTING" } else { "IFCDUCTFITTING" },
            match kind {
                Some(FittingKind::Bend) => "BEND",
                Some(FittingKind::Tee | FittingKind::Cross) => "JUNCTION",
                Some(FittingKind::Transition) => "TRANSITION",
                Some(FittingKind::Coupling) => "CONNECTOR",
                None => "NOTDEFINED",
            },
        ),
    }
}

/// IFC4's word for the system a classification names (`IfcDistributionSystemEnum`), where it has one.
fn system_word(class: &str) -> Option<&'static str> {
    Some(match class {
        "Supply Air" => "VENTILATION",
        "Exhaust Air" => "EXHAUST",
        "Domestic Cold Water" => "DOMESTICCOLDWATER",
        "Domestic Hot Water" => "DOMESTICHOTWATER",
        "Sanitary" => "SEWAGE",
        "Vent" => "VENT",
        "Refrigerant" => "REFRIGERATION",
        "Power" => "ELECTRICAL",
        "Lighting" => "LIGHTING",
        _ => return None,
    })
}

/// IFC4's word for what a pipe connection carries.
fn domain_word(d: Domain) -> &'static str {
    match d {
        Domain::Cold => "DOMESTICCOLDWATER",
        Domain::Hot => "DOMESTICHOTWATER",
        Domain::Waste => "SEWAGE",
        Domain::Vent => "VENT",
        Domain::Storm => "STORMWATER",
        Domain::Gas => "GAS",
    }
}

/// The floors that are slabs on grade, by path: IFC4's BASESLAB (call 460 point 7), as the model takes them.
fn slabs_on_grade(job: &mut Job, storeys: &[building::StoreyTotals]) -> std::collections::HashSet<String> {
    let lowest = storeys.iter().filter(|s| s.elevation.is_some()).min_by(|a, b| a.elevation.unwrap_or(0.0).total_cmp(&b.elevation.unwrap_or(0.0))).map(|s| s.path.clone());
    let floors: Vec<(String, Option<String>, String)> = {
        let mut q = job.world.query::<(&Node, &buildos_world::Floor)>();
        q.iter(&job.world).filter_map(|(n, f)| Some((n.path.clone(), n.parent.clone(), f.type_name.value.clone()?))).collect()
    };
    floors
        .into_iter()
        .filter(|(path, storey, type_path)| buildos_world::editing::slab_on_grade(job, path, type_path, *storey == lowest))
        .map(|(path, ..)| path)
        .collect()
}

/// One quantity, written: its name, how sure it is, its figure and what it was worked from.
fn quantity(o: &mut Out, called: &str, sort: &Q, how: &str, value: f64, formula: &str) -> String {
    let entity = match sort {
        Q::Length => "IFCQUANTITYLENGTH",
        Q::Area => "IFCQUANTITYAREA",
        Q::Volume => "IFCQUANTITYVOLUME",
    };
    format!("#{}", o.add(format!("{entity}({},{},$,{},{})", text(called), text(how), real(value), text(formula))))
}

/// A figure of ours as a quantity, where it has a value.
fn one_quantity(o: &mut Out, called: &str, sort: &Q, d: &buildos_world::value::Derived) -> Option<String> {
    let value = d.value?;
    // A volume this program keeps in cubic yards is written in the model's unit, the cubic foot, from the figure as it was
    // worked (call 133) and to four places, as every figure is written; its formula says so. (Its ÷ 27 to the yard is not
    // written to be multiplied by 27 again: it is left off. And the figures are named in words, not as the program holds them:
    // call 179, C8.)
    let yards = matches!(sort, Q::Volume) && d.unit == "CY";
    let value = if yards { (d.worked().unwrap_or(value) * 27.0 * 10_000.0).round() / 10_000.0 } else { value };
    let formula = if yards {
        match d.formula.strip_suffix(" ÷ 27") {
            Some(inside) => format!("{}, in cubic feet", buildos_world::view::words(inside.strip_prefix('(').and_then(|x| x.strip_suffix(')')).filter(|x| !x.contains(')')).unwrap_or(inside))),
            None => format!("({}) × 27, in cubic feet", buildos_world::view::words(&d.formula)),
        }
    } else {
        buildos_world::view::words(&d.formula)
    };
    Some(quantity(o, called, sort, &format!("{:?}", d.status), value, &formula))
}

/// The job's building as an IFC4 file. `when` is the moment it is written, as the file's
/// own heading says it (`2026-01-31T09:30:00`), and `file` what the file is called.
pub fn export(job: &mut Job, file: &str, when: &str) -> Result<Written, String> {
    let title = job_title(job);
    let elements = view::elements(job);
    let names: HashMap<String, String> = elements.iter().map(|e| (e.path.clone(), e.name.clone())).collect();
    let storeys = building::storey_totals(job);
    if storeys.is_empty() {
        return Err("the job has no level: there is no building to write a model of".into());
    }
    let (placed, not_drawn) = building::placements(job);
    let outlines = building::room_outlines(job);
    // Each door's and window's mark as the architect's page gives it, D1 and W1 on: its `Tag` (call 538).
    let marks = buildos_world::page::marks(job, &elements);
    let tag_of = |path: &str| marks.get(path).map_or("$".to_string(), |(_, mark)| text(mark));
    let (planes, planes_out) = roof::solid_planes(job);

    let on_grade = slabs_on_grade(job, &storeys);

    let mut o = Out { lines: Vec::new(), next: 0, job: title.clone(), body: 0, axis: 0 };
    let mut made: BTreeMap<String, usize> = BTreeMap::new();
    let mut count = |what: &str| *made.entry(what.to_string()).or_insert(0) += 1;
    let mut not_written: Vec<(String, usize, String)> = Vec::new();

    // ---- Units: feet, square feet, cubic feet, radians.
    let metre = o.add("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)".into());
    let length = o.add("IFCDIMENSIONALEXPONENTS(1,0,0,0,0,0,0)".into());
    let by = o.add(format!("IFCMEASUREWITHUNIT(IFCLENGTHMEASURE(0.3048),#{metre})"));
    let foot = o.add(format!("IFCCONVERSIONBASEDUNIT(#{length},.LENGTHUNIT.,'foot',#{by})"));
    let square_metre = o.add("IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.)".into());
    let area = o.add("IFCDIMENSIONALEXPONENTS(2,0,0,0,0,0,0)".into());
    let by = o.add(format!("IFCMEASUREWITHUNIT(IFCAREAMEASURE(0.09290304),#{square_metre})"));
    let square_foot = o.add(format!("IFCCONVERSIONBASEDUNIT(#{area},.AREAUNIT.,'square foot',#{by})"));
    let cubic_metre = o.add("IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.)".into());
    let volume = o.add("IFCDIMENSIONALEXPONENTS(3,0,0,0,0,0,0)".into());
    let by = o.add(format!("IFCMEASUREWITHUNIT(IFCVOLUMEMEASURE(0.028316846592),#{cubic_metre})"));
    let cubic_foot = o.add(format!("IFCCONVERSIONBASEDUNIT(#{volume},.VOLUMEUNIT.,'cubic foot',#{by})"));
    let radian = o.add("IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.)".into());
    let units = o.add(format!("IFCUNITASSIGNMENT((#{foot},#{square_foot},#{cubic_foot},#{radian}))"));

    // ---- The project, and where shapes are.
    let world = o.axes([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let context = o.add(format!("IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-5,#{world},$)"));
    o.body = o.add(format!("IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#{context},$,.MODEL_VIEW.,$)"));
    o.axis = o.add(format!("IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Axis','Model',*,*,*,*,#{context},$,.GRAPH_VIEW.,$)"));
    let project = o.add(format!("IFCPROJECT({},$,{},$,$,$,$,(#{context}),#{units})", o.id("project"), name_or_none(&title)));
    let site_at = o.placed(None, [0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let site = o.add(format!("IFCSITE({},$,'Site',$,$,#{site_at},$,$,.ELEMENT.,$,$,$,$,$)", o.id("site")));
    let building_at = o.placed(Some(site_at), [0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let whole = o.add(format!("IFCBUILDING({},$,{},$,$,#{building_at},$,$,.ELEMENT.,$,$,$)", o.id("building"), name_or_none(&title)));
    o.add(format!("IFCRELAGGREGATES({},$,$,$,#{project},(#{site}))", o.id("project has site")));
    o.add(format!("IFCRELAGGREGATES({},$,$,$,#{site},(#{whole}))", o.id("site has building")));

    // ---- Levels, lowest first.
    let mut levels: Vec<&building::StoreyTotals> = storeys.iter().collect();
    levels.sort_by(|a, b| a.elevation.unwrap_or(0.0).total_cmp(&b.elevation.unwrap_or(0.0)));
    // Each level: its entity, where it is placed, and its floor's height.
    let mut level_of: HashMap<String, (u64, u64, f64)> = HashMap::new();
    let mut level_ids = Vec::new();
    let mut no_elevation = 0usize;
    for s in &levels {
        let Some(elevation) = s.elevation else {
            no_elevation += 1;
            continue;
        };
        let at = o.placed(Some(building_at), [0.0, 0.0, elevation], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let id = o.add(format!("IFCBUILDINGSTOREY({},$,{},$,$,#{at},$,$,.ELEMENT.,{})", o.id(&s.path), name_or_none(&s.name), real(elevation)));
        level_of.insert(s.path.clone(), (id, at, elevation));
        level_ids.push(id);
        // Its height, as it was entered (call 180, C3): a level is not "as tall as it is to the
        // next one up" (that is the height and the floor's depth), so the height is written, in the
        // base quantities IFC4 gives a storey, with how sure it is and where it came from.
        if let Some(height) = job.find(&s.path).and_then(|e| job.world.get::<Level>(e)).map(|l| l.height.clone()) {
            if let Some(feet) = height.feet() {
                let quantity = o.add(format!("IFCQUANTITYLENGTH('GrossHeight',{},$,{},{})", text(&format!("{:?}", height.status)), real(feet), text(&buildos_world::plans::without_folder(&height.source))));
                let set = o.add(format!("IFCELEMENTQUANTITY({},$,'Qto_BuildingStoreyBaseQuantities',$,$,(#{quantity}))", o.id(&format!("{} quantities", s.path))));
                o.add(format!("IFCRELDEFINESBYPROPERTIES({},$,$,$,(#{id}),#{set})", o.id(&format!("{} has quantities", s.path))));
            }
        }
        count("levels");
    }
    if no_elevation > 0 {
        not_written.push(("level".into(), no_elevation, "its floor's elevation is not known, so nothing on it can be placed".into()));
    }
    if level_ids.is_empty() {
        return Err("no level of the job has an elevation: nothing can be placed".into());
    }
    o.add(format!("IFCRELAGGREGATES({},$,$,$,#{whole},({}))", o.id("building has levels"), level_ids.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));

    // What stands on each level, the parts of each level (its rooms), and what is on
    // each system, gathered as the things are written.
    let mut on_level: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    let mut on_building: Vec<u64> = Vec::new();
    let mut rooms_of: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    let mut on_system: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut written: Vec<(String, u64)> = Vec::new();
    // Where each run and each thing with connections is placed (its local placement), and how long a run is:
    // the ports are placed in it (call 200).
    let mut placement_of: HashMap<String, u64> = HashMap::new();
    let mut run_length: HashMap<String, f64> = HashMap::new();
    let up = [0.0, 0.0, 1.0];

    // Where two walls, or two footings, end at one point square to each other (a plain
    // corner), the one drawn first runs through to the outside corner and the other
    // stops at its face: together they are the L that is built, with no square left
    // out at the outside and none held twice at the inside. Each is drawn on its
    // centre line to the corner point, so written as drawn each corner had a notch
    // (J20-6: a 1 ft square missing at each outside corner of a ring of footings).
    // How much longer (or, below nought, shorter) each end of each is written.
    let carried = buildos_world::solids::corner_carry(&placed);

    // The body each wall, strip footing and floor is written as, for its base quantities (call 533).
    let mut solids: HashMap<String, Solid> = HashMap::new();

    // Each door's hinge and swing, where both are said, and how many say one of the two (call 485).
    let mut hung: HashMap<String, (Hinge, Swing)> = HashMap::new();
    // How each door that does not swing opens, by its type (call 485 point 5).
    let mut opens: HashMap<String, Operation> = HashMap::new();
    let mut half_said = 0;
    for (path, how) in building::hand::hands(job) {
        if let building::hand::Opens::Otherwise(how, _) = how {
            opens.insert(path, how);
        }
    }
    {
        let mut q = job.world.query::<(&buildos_world::Node, &buildos_world::Opening)>();
        for (n, o) in q.iter(&job.world) {
            match (o.hinge.as_ref().and_then(|v| v.value), o.swing.as_ref().and_then(|v| v.value)) {
                (Some(h), Some(s)) => {
                    hung.insert(n.path.clone(), (h, s));
                }
                (None, None) => {}
                _ => half_said += 1,
            }
        }
    }

    for p in &placed {
        // Where it is placed from: its level's floor, or the building's zero.
        let (level, within, floor) = match p.storey.as_ref().and_then(|s| level_of.get(s)) {
            Some((id, at, elevation)) => (Some(*id), *at, *elevation),
            None => (None, building_at, 0.0),
        };
        let name = name_or_none(&p.name);
        let id = match &p.shape {
            Shape::Wall { a, b, base, height, thickness, holes } => {
                let Some((way, _, length)) = along([a[0], a[1], 0.0], [b[0], b[1], 0.0]) else {
                    not_written.push((format!("wall {}", p.name), 1, "it has no length".into()));
                    continue;
                };
                let at = o.placed(Some(within), [a[0], a[1], base - floor], up, way);
                // From so far before its first end to so far past its last (a corner).
                let [before, after] = carried.get(&p.path).copied().unwrap_or([0.0, 0.0]);
                let cut = holes.iter().map(|(_, _, [from, to, sill, head])| (to - from).max(0.0) * (head - sill).max(0.0)).sum();
                solids.insert(p.path.clone(), Solid::Straight { length: length + before + after, thickness: *thickness, height: *height, cut, at_a_corner: before != 0.0 || after != 0.0 });
                let body = o.pushed_rect_on_axis([(length + after - before) / 2.0, 0.0], length + before + after, *thickness, *height, 0.0, length);
                // A strip footing is IFC's footing of that sort; anything else here is a wall.
                let wall = if p.kind == buildos_world::Kind::Footing {
                    count("footings");
                    o.add(format!("IFCFOOTING({},$,{name},$,$,#{at},#{body},$,.STRIP_FOOTING.)", o.id(&p.path)))
                } else {
                    count("walls");
                    o.add(format!("IFCWALL({},$,{name},$,$,#{at},#{body},$,.STANDARD.)", o.id(&p.path)))
                };
                // Each door and window: a hole through the wall, and the door or the
                // window as the space it takes up in it.
                for (path, kind, [from, to, sill, head]) in holes {
                    let (wide, high) = (to - from, head - sill);
                    if wide <= 0.0 || high <= 0.0 {
                        continue;
                    }
                    let hole_at = o.placed(Some(at), [*from, 0.0, *sill], up, [1.0, 0.0, 0.0]);
                    let hole_body = o.pushed_rect([wide / 2.0, 0.0], wide, *thickness, high);
                    // An opening with no leaf is the thing itself, under its own name, and nothing fills it (contract 461A2).
                    let (guid, hole_name) = match kind {
                        Kind::Opening => (o.id(path), name_or_none(names.get(path).map(String::as_str).unwrap_or(""))),
                        _ => (o.id(&format!("{path} hole")), "$".to_string()),
                    };
                    let hole = o.add(format!("IFCOPENINGELEMENT({guid},$,{hole_name},$,$,#{hole_at},#{hole_body},$,.OPENING.)"));
                    o.add(format!("IFCRELVOIDSELEMENT({},$,$,$,#{wall},#{hole})", o.id(&format!("{path} cuts"))));
                    if *kind == Kind::Opening {
                        count("openings");
                        written.push((path.clone(), hole));
                        continue;
                    }
                    // A door opens along its own y, and its hinges are to the left or the right as that way is looked
                    // (buildingSMART, IfcDoor and IfcDoorTypeOperationEnum; the sentences and the four cases are in
                    // `demos/doorhand.md`). One that opens to the right of its wall is placed from its other corner, turned about.
                    let hangs = hung.get(path);
                    let about = hangs.is_some_and(|(_, swing)| *swing == Swing::Right);
                    let in_at = o.placed(Some(at), [if about { *to } else { *from }, 0.0, *sill], up, [if about { -1.0 } else { 1.0 }, 0.0, 0.0]);
                    let in_body = o.pushed_rect([wide / 2.0, 0.0], wide, *thickness, high);
                    let called = name_or_none(names.get(path).map(String::as_str).unwrap_or(""));
                    let filling = match kind {
                        Kind::Door => {
                            count("doors");
                            let operation = match hangs {
                                Some((Hinge::First, Swing::Left) | (Hinge::Second, Swing::Right)) => "SINGLE_SWING_LEFT",
                                Some(_) => "SINGLE_SWING_RIGHT",
                                // buildingSMART's own word where it holds all of ours; a single sliding or folding door has a side
                                // there and none here, so it goes by our word, and no side is made up (`demos/doorhand.md`).
                                None => match opens.get(path) {
                                    Some(Operation::Pair) => "DOUBLE_DOOR_SINGLE_SWING",
                                    Some(Operation::Bypass) => "DOUBLE_DOOR_SLIDING",
                                    Some(Operation::Overhead) => "ROLLINGUP",
                                    Some(Operation::Sliding | Operation::Pocket | Operation::Bifold) => "USERDEFINED",
                                    Some(Operation::Swing) | None => "NOTDEFINED",
                                },
                            };
                            let own = if operation == "USERDEFINED" { opens.get(path).map_or("$".into(), |o| text(o.said())) } else { "$".to_string() };
                            o.add(format!("IFCDOOR({},$,{called},$,$,#{in_at},#{in_body},{},{},{},.DOOR.,.{operation}.,{own})", o.id(path), tag_of(path), real(high), real(wide)))
                        }
                        _ => {
                            count("windows");
                            o.add(format!("IFCWINDOW({},$,{called},$,$,#{in_at},#{in_body},{},{},{},.WINDOW.,.NOTDEFINED.,$)", o.id(path), tag_of(path), real(high), real(wide)))
                        }
                    };
                    o.add(format!("IFCRELFILLSELEMENT({},$,$,$,#{hole},#{filling})", o.id(&format!("{path} fills"))));
                    match level {
                        Some(l) => on_level.entry(l).or_default().push(filling),
                        None => on_building.push(filling),
                    }
                    written.push((path.clone(), filling));
                }
                wall
            }
            Shape::Floor { boundary, top, thickness } => {
                let at = o.placed(Some(within), [0.0, 0.0, top - thickness - floor], up, [1.0, 0.0, 0.0]);
                let body = o.pushed_floor(boundary, *thickness);
                let (outer, openings) = building::floor_rings(boundary).unwrap_or_else(|| (boundary.clone(), Vec::new()));
                let (gross, round) = area_and_round(&outer);
                solids.insert(p.path.clone(), Solid::Flat { gross, round, cut: openings.iter().map(|h| area_and_round(h).0).sum() });
                count("floors");
                o.add(format!("IFCSLAB({},$,{name},$,$,#{at},#{body},$,.{}.)", o.id(&p.path), if on_grade.contains(&p.path) { "BASESLAB" } else { "FLOOR" }))
            }
            Shape::Run { a, b, round, rect } => {
                let Some((way, across, length)) = along(*a, *b) else {
                    not_written.push((format!("{} {}", p.kind.stem(), p.name), 1, "it has no length".into()));
                    continue;
                };
                let at = o.placed(Some(within), [a[0], a[1], a[2] - floor], way, across);
                let body = match (round, rect) {
                    (Some(d), _) => o.pushed_circle(d / 2.0, length),
                    (None, Some((width, depth))) => o.pushed_rect([0.0, 0.0], *width, *depth, length),
                    // A run drawn with no size is the run it is: its line, and no body (call 200).
                    (None, None) if matches!(p.kind, Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable) => o.line_only(length),
                    (None, None) => {
                        not_written.push((format!("{} {}", p.kind.stem(), p.name), 1, "its size is not known, so it has no shape to write".into()));
                        continue;
                    }
                };
                placement_of.insert(p.path.clone(), at);
                run_length.insert(p.path.clone(), length);
                let (class, sort, what) = match p.kind {
                    Kind::Duct => ("IFCDUCTSEGMENT", "RIGIDSEGMENT", "ducts"),
                    Kind::Pipe => ("IFCPIPESEGMENT", "RIGIDSEGMENT", "pipes"),
                    Kind::Conduit => ("IFCCABLECARRIERSEGMENT", "CONDUITSEGMENT", "conduits"),
                    // Framing (call 164): BIMCraft writes a beam as an IFCBEAM and a column
                    // as an IFCCOLUMN (`runs.rs:22-38`, `ifc.rs:1031-1064`).
                    Kind::Beam => ("IFCBEAM", "BEAM", "beams"),
                    Kind::Post => ("IFCCOLUMN", "COLUMN", "posts"),
                    _ => ("IFCCABLESEGMENT", "CABLESEGMENT", "cables"),
                };
                count(what);
                o.add(format!("{class}({},$,{name},$,$,#{at},#{body},$,.{sort}.)", o.id(&p.path)))
            }
            Shape::Box { at, size, angle } => {
                let turn = angle.to_radians();
                let placed_at = o.placed(Some(within), [at[0], at[1], at[2] - floor], up, [turn.cos(), turn.sin(), 0.0]);
                placement_of.insert(p.path.clone(), placed_at);
                let body = o.pushed_rect([0.0, 0.0], size[0], size[1], size[2]);
                match p.kind {
                    // A pad footing: BIMCraft's isolated footing, `IFCFOOTING .PAD_FOOTING.`.
                    Kind::PadFooting => {
                        count("pad footings");
                        o.add(format!("IFCFOOTING({},$,{name},$,$,#{placed_at},#{body},$,.PAD_FOOTING.)", o.id(&p.path)))
                    }
                    Kind::Fitting => {
                        let kind = job.find(&p.path).and_then(|e| job.world.get::<Fitting>(e)).map(|f| f.kind);
                        // What a fitting is called depends on what it joins.
                        let (class, sort) = fitting_class(p.discipline, kind);
                        count("fittings");
                        o.add(format!("{class}({},$,{name},$,$,#{placed_at},#{body},$,.{sort}.)", o.id(&p.path)))
                    }
                    // Furniture and casework: IFC4's IfcFurniture.
                    Kind::Furnishing => {
                        count("furnishings");
                        // The sort of furniture, where its name says and IFC has a word for it.
                        let sort = match buildos_world::building::forms::form_of(&p.name) {
                            Some(Form::Table) => "TABLE",
                            Some(Form::Chair) => "CHAIR",
                            Some(Form::Bed) => "BED",
                            Some(Form::Sofa) => "SOFA",
                            Some(Form::Desk) => "DESK",
                            _ => "NOTDEFINED",
                        };
                        o.add(format!("IFCFURNITURE({},$,{name},$,'furnishing',#{placed_at},#{body},$,.{sort}.)", o.id(&p.path)))
                    }
                    Kind::Fixture => {
                        count("fixtures");
                        // A plumbing fixture that IFC has a word for is written as one (J19-39):
                        // a designer's program then knows a water closet from a register.
                        match buildos_world::building::forms::form_of(&p.name) {
                            Some(Form::Wc) => o.add(format!("IFCSANITARYTERMINAL({},$,{name},$,'fixture',#{placed_at},#{body},$,.TOILETPAN.)", o.id(&p.path))),
                            Some(Form::Washbasin) => o.add(format!("IFCSANITARYTERMINAL({},$,{name},$,'fixture',#{placed_at},#{body},$,.WASHHANDBASIN.)", o.id(&p.path))),
                            Some(Form::Bathtub) => o.add(format!("IFCSANITARYTERMINAL({},$,{name},$,'fixture',#{placed_at},#{body},$,.BATH.)", o.id(&p.path))),
                            _ => o.add(format!("IFCFLOWTERMINAL({},$,{name},$,'fixture',#{placed_at},#{body},$)", o.id(&p.path))),
                        }
                    }
                    _ => {
                        count("pieces of equipment");
                        o.add(format!("IFCDISTRIBUTIONFLOWELEMENT({},$,{name},$,'equipment',#{placed_at},#{body},$)", o.id(&p.path)))
                    }
                }
            }
        };
        match level {
            Some(l) => on_level.entry(l).or_default().push(id),
            None => on_building.push(id),
        }
        if let Some(system) = &p.system {
            on_system.entry(system.clone()).or_default().push(id);
        }
        written.push((p.path.clone(), id));
    }

    // ---- A fitting with no size (call 204, point 6). Where the runs it joins are drawn with no size, nothing says how big it is and
    // it has no body to write; it is still where it is, and the runs that meet there are written. It is written with its place and no
    // body, and read back with its size Unknown, so the second job has the first job's fittings and does not lose these two without a
    // word. Its connection points are not written: they are placed on a body.
    let mut written_without_size: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for (path, _) in &not_drawn {
        let Some(e) = job.find(path) else { continue };
        if job.world.get::<Kind>(e) != Some(&Kind::Fitting) {
            continue;
        }
        let (Some(c), Some(fitting)) = (job.world.get::<Placed>(e).cloned(), job.world.get::<Fitting>(e).map(|f| f.kind)) else { continue };
        let (Some(at), Some(off)) = (c.at_ft(), c.offset.feet()) else { continue };
        if c.size_ft().is_some() {
            continue;
        }
        let Some((level, within, _)) = job.world.get::<Node>(e).and_then(|n| n.parent.clone()).and_then(|s| level_of.get(&s).copied()) else { continue };
        let system = job.world.get::<InSystem>(e).and_then(|s| s.0.value.clone());
        let discipline = system.as_ref().and_then(|p| job.find(p)).and_then(|s| job.world.get::<SystemInfo>(s)).map(|s| s.discipline).unwrap_or(Kind::Fitting.discipline());
        let turn = c.angle_deg().unwrap_or(0.0).to_radians();
        let placed_at = o.placed(Some(within), [at[0], at[1], off], up, [turn.cos(), turn.sin(), 0.0]);
        let (class, sort) = fitting_class(discipline, Some(fitting));
        let called = name_or_none(names.get(path).map(String::as_str).unwrap_or(""));
        count("fittings");
        let id = o.add(format!("{class}({},$,{called},$,$,#{placed_at},$,$,.{sort}.)", o.id(path)));
        on_level.entry(level).or_default().push(id);
        if let Some(system) = system {
            on_system.entry(system).or_default().push(id);
        }
        written.push((path.clone(), id));
        written_without_size.insert(path.as_str());
    }

    // ---- Ports (call 200). What is connected is said the way IFC says it: each connection of a thing set
    // down or of a fitting is an `IfcDistributionPort` on it, placed where the connection is; each end of a
    // run is a port at that end; each is nested in what it is on (`IfcRelNests`, in order); two that the
    // model holds as joined (a run's end at a connection, or two runs' ends meeting alone) are tied once by
    // `IfcRelConnectsPorts`. A third end at one place is joined by being there, as the model joins it.
    let mut port_of: HashMap<(String, usize), u64> = HashMap::new();
    let mut ports_made = 0usize;
    // Which way a connection faces is the port's own axis (call 214, round 3), in the thing's own axes like its place: written where the
    // connection has a facing, and no axis given where it has none, so the file says nothing it does not know.
    {
        let class_of = |job: &mut Job, system: &Option<String>| -> Option<String> { system.as_ref().and_then(|s| job.find(s)).and_then(|e| job.world.get::<SystemInfo>(e)).map(|i| i.classification.clone()) };
        for p in &placed {
            let Some(&parent) = placement_of.get(&p.path) else { continue };
            let mut nested: Vec<u64> = Vec::new();
            match &p.shape {
                Shape::Run { .. } => {
                    let Some(&length) = run_length.get(&p.path) else { continue };
                    let word = match p.kind {
                        Kind::Duct => "DUCT",
                        Kind::Pipe => "PIPE",
                        Kind::Conduit => "CABLECARRIER",
                        Kind::Cable => "CABLE",
                        _ => continue,
                    };
                    let system = class_of(job, &p.system).and_then(|c| system_word(&c)).map(|w| format!(".{w}.")).unwrap_or_else(|| ".NOTDEFINED.".into());
                    for (end, (z, out)) in [(0.0, -1.0), (length, 1.0)].into_iter().enumerate() {
                        let at = o.placed(Some(parent), [0.0, 0.0, z], [0.0, 0.0, out], [1.0, 0.0, 0.0]);
                        let name = if end == 0 { "first end" } else { "second end" };
                        let id = o.add(format!("IFCDISTRIBUTIONPORT({},$,'{name}',$,$,#{at},$,.SOURCEANDSINK.,.{word}.,{system})", o.id(&format!("{} port {end}", p.path))));
                        port_of.insert((p.path.clone(), end), id);
                        nested.push(id);
                    }
                }
                Shape::Box { .. } => {
                    let Some(e) = job.find(&p.path) else { continue };
                    let Some(connectors) = job.world.get::<Connectors>(e).cloned() else { continue };
                    // What a duct, conduit or cable connection carries is what the thing it is on is on.
                    let its = class_of(job, &p.system).and_then(|c| system_word(&c));
                    for (i, c) in connectors.0.iter().enumerate() {
                        let Some(at) = c.at_ft() else { continue };
                        let place = match c.facing {
                            Some(f) => {
                                let z = f.vector();
                                o.placed(Some(parent), at, z, if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] })
                            }
                            None => o.placed_alone(Some(parent), at),
                        };
                        let flow = match c.flow {
                            Flow::Out => "SOURCE",
                            Flow::In => "SINK",
                            Flow::Both => "SOURCEANDSINK",
                        };
                        let word = match c.kind {
                            ConnectorKind::Duct => "DUCT",
                            ConnectorKind::Pipe => "PIPE",
                            ConnectorKind::Conduit => "CABLECARRIER",
                            ConnectorKind::Power => "CABLE",
                        };
                        let system = c.domain.map(domain_word).or_else(|| system_word(&c.name)).or_else(|| if c.kind == ConnectorKind::Pipe { None } else { its }).map(|w| format!(".{w}.")).unwrap_or_else(|| ".NOTDEFINED.".into());
                        let id = o.add(format!("IFCDISTRIBUTIONPORT({},$,{},$,$,#{place},$,.{flow}.,.{word}.,{system})", o.id(&format!("{} port {i}", p.path)), name_or_none(&c.name)));
                        port_of.insert((p.path.clone(), i), id);
                        nested.push(id);
                    }
                }
                _ => continue,
            }
            if !nested.is_empty() {
                ports_made += nested.len();
                o.add(format!("IFCRELNESTS({},$,$,$,#{},({}))", o.id(&format!("{} has ports", p.path)), written.iter().find(|w| w.0 == p.path).map(|w| w.1).unwrap_or(0), nested.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));
            }
        }
        for _ in 0..ports_made {
            count("connections");
        }
        // The ties, from where the model has two of them at one place.
        let mut ties = 0usize;
        if let Ok(net) = building::network::network(job, None, None, building::network::TOLERANCE_FT) {
            for node in &net.nodes {
                let mut things: Vec<u64> = Vec::new();
                let mut ends: Vec<u64> = Vec::new();
                for joint in &node.joints {
                    match joint {
                        building::network::Joint::Connector { element, index, .. } => {
                            if let Some(id) = port_of.get(&(element.clone(), *index)) {
                                things.push(*id);
                            }
                        }
                        building::network::Joint::RunEnd { run, end } => {
                            if let Some(id) = port_of.get(&(run.clone(), usize::from(*end))) {
                                ends.push(*id);
                            }
                        }
                        building::network::Joint::RunSide { .. } => {}
                    }
                }
                let mut pairs: Vec<(u64, u64)> = things.iter().copied().zip(ends.iter().copied()).collect();
                if things.is_empty() && ends.len() == 2 {
                    pairs.push((ends[0], ends[1]));
                }
                for (a, b) in pairs {
                    o.add(format!("IFCRELCONNECTSPORTS({},$,$,$,#{a},#{b},$)", o.id(&format!("tie {a} {b}"))));
                    ties += 1;
                }
            }
        }
        for _ in 0..ties {
            count("joints");
        }
    }

    // ---- Rooms: each as the outline its floor area is the area of, up to its ceiling (call 538). With no height to its level there
    // is no body to give it. A design program shows a room by its `Name`, which is its number, and its `LongName`, which is its name; a
    // room with no number goes by its name in both.
    let mut rooms_no_walls = 0usize;
    let mut rooms_no_height = 0usize;
    for el in elements.iter().filter(|e| e.kind == Kind::Room) {
        let Some((level, within, _)) = job.find(&el.path).and_then(|e| job.world.get::<Node>(e)).and_then(|n| n.parent.clone()).and_then(|s| level_of.get(&s).copied()) else {
            continue;
        };
        let Some(ring) = outlines.get(&el.path) else {
            rooms_no_walls += 1;
            continue;
        };
        let high = storeys.iter().find(|s| level_of.get(&s.path).is_some_and(|l| l.0 == level)).and_then(|s| buildos_world::solids::level_height(job, &s.path));
        let Some(high) = high else {
            rooms_no_height += 1;
            continue;
        };
        let at = o.placed(Some(within), [0.0; 3], up, [1.0, 0.0, 0.0]);
        let floor = storeys.iter().find(|s| level_of.get(&s.path).is_some_and(|l| l.0 == level)).and_then(|s| s.elevation).unwrap_or(0.0);
        let body = o.pushed_outline(ring, buildos_world::solids::ceiling_over(&placed, ring, floor, high));
        let number = job.find(&el.path).and_then(|e| job.world.get::<buildos_world::Room>(e)).and_then(|r| r.number.as_ref()?.value.clone()).filter(|n| !n.trim().is_empty());
        let id = o.add(format!("IFCSPACE({},$,{},$,$,#{at},#{body},{},.ELEMENT.,.INTERNAL.,$)", o.id(&el.path), name_or_none(number.as_deref().unwrap_or(&el.name)), name_or_none(&el.name)));
        rooms_of.entry(level).or_default().push(id);
        written.push((el.path.clone(), id));
        count("rooms");
    }
    if rooms_no_walls > 0 {
        not_written.push(("room".into(), rooms_no_walls, "no walls close round its point, so it has no outline".into()));
    }
    if rooms_no_height > 0 {
        not_written.push(("room".into(), rooms_no_height, "its level has no floor-to-floor height, so it has no body to write".into()));
    }

    // ---- The roof: each plane as it lies, under its roof.
    let mut by_roof: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for plane in &planes {
        if plane.points.len() < 3 {
            continue;
        }
        let corners: Vec<P3> = plane.points.iter().map(|q| [q[0], q[1], plane.height_at(*q)]).collect();
        let at = o.placed(Some(building_at), [0.0; 3], up, [1.0, 0.0, 0.0]);
        let body = o.face(&corners);
        let id = o.add(format!("IFCSLAB({},$,{},$,$,#{at},#{body},$,.ROOF.)", o.id(&plane.path), name_or_none(names.get(&plane.path).map(String::as_str).unwrap_or(""))));
        let roof = job.find(&plane.path).and_then(|e| job.world.get::<Node>(e)).and_then(|n| n.parent.clone()).unwrap_or_default();
        by_roof.entry(roof).or_default().push(id);
        written.push((plane.path.clone(), id));
        count("roof planes");
    }
    let mut roofs: Vec<(String, u64)> = Vec::new();
    for (roof, parts) in &by_roof {
        let at = o.placed(Some(building_at), [0.0; 3], up, [1.0, 0.0, 0.0]);
        let id = o.add(format!("IFCROOF({},$,{},$,$,#{at},$,$,.NOTDEFINED.)", o.id(roof), name_or_none(names.get(roof).map(String::as_str).unwrap_or("roof"))));
        o.add(format!("IFCRELAGGREGATES({},$,$,$,#{id},({}))", o.id(&format!("{roof} has planes")), parts.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));
        roofs.push((roof.clone(), id));
        on_building.push(id);
        count("roofs");
        // What is needed to make this roof again (call 197, point 4): its outline round the eaves, what
        // each edge does and how high the eaves are, in a list of this program's own name, with how
        // sure each is and where it came from. (The overhang is in the outline, which is drawn at the
        // eaves; each plane's area is in the roof slabs under it.)
        if let Some(footprint) = job.find(roof).and_then(|e| job.world.get::<Footprint>(e)).cloned() {
            if let (Some(points), Some(height)) = (footprint.points_ft(), footprint.eave_height.feet()) {
                if footprint.edges.len() == points.len() && footprint.edges.iter().all(|e| e.value.is_some()) {
                    let corners = points.iter().flat_map(|p| [format!("IFCLENGTHMEASURE({})", real(p[0])), format!("IFCLENGTHMEASURE({})", real(p[1]))]).collect::<Vec<_>>().join(",");
                    let outline = o.add(format!("IFCPROPERTYLISTVALUE('Outline','the corners round the eaves, each as east then north, in feet, in order',({corners}),$)"));
                    let rises = footprint.edges.iter().map(|e| match e.value {
                        Some(Rise::Pitch(p)) => format!("IFCLABEL({})", text(&view::pitch_said(p))),
                        _ => "IFCLABEL('gable')".to_string(),
                    });
                    let rises = o.add(format!("IFCPROPERTYLISTVALUE('EdgeRise','what each edge does, the edge from the first corner to the second first: its rise in 12, or a gable',({}),$)", rises.collect::<Vec<_>>().join(",")));
                    let eave = o.add(format!("IFCPROPERTYSINGLEVALUE('EaveHeight','how high the eaves are above the datum, in feet',IFCLENGTHMEASURE({}),$)", real(height)));
                    let said = buildos_world::plans::without_folder;
                    let edges = footprint.edges.iter().enumerate().map(|(i, e)| format!("{}: {:?}, {}", i + 1, e.status, said(&e.source))).collect::<Vec<_>>().join("; ");
                    let basis = format!("outline ({:?}; {}); edges ({edges}); eave height ({:?}; {})", footprint.points.status, said(&footprint.points.source), footprint.eave_height.status, said(&footprint.eave_height.source));
                    let basis = o.add(format!("IFCPROPERTYSINGLEVALUE('Basis','how sure each is, and where it came from',IFCTEXT({}),$)", text(&basis)));
                    let set = o.add(format!("IFCPROPERTYSET({},$,{},$,(#{outline},#{rises},#{eave},#{basis}))", o.id(&format!("{roof} makes it again")), text(&format!("{NAME}_Roof"))));
                    o.add(format!("IFCRELDEFINESBYPROPERTIES({},$,$,$,(#{id}),#{set})", o.id(&format!("{roof} has what makes it again"))));
                }
            }
        }
    }
    if !planes_out.is_empty() {
        not_written.push(("roof plane".into(), planes_out.len(), "it cannot be placed in space: a value its shape needs is not known".into()));
    }

    // ---- What stands on which level; each level's rooms.
    for (level, things) in &on_level {
        o.add(format!("IFCRELCONTAINEDINSPATIALSTRUCTURE({},$,$,$,({}),#{level})", o.id(&format!("on level {level}")), things.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));
    }
    if !on_building.is_empty() {
        o.add(format!("IFCRELCONTAINEDINSPATIALSTRUCTURE({},$,$,$,({}),#{whole})", o.id("on the building"), on_building.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));
    }
    for (level, rooms) in &rooms_of {
        o.add(format!("IFCRELAGGREGATES({},$,$,$,#{level},({}))", o.id(&format!("rooms of level {level}")), rooms.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));
    }

    // ---- Systems, each with what is on it.
    for (path, things) in &on_system {
        let Some(info) = job.find(path).and_then(|e| job.world.get::<SystemInfo>(e)) else { continue };
        let sort = match info.classification.as_str() {
            "Supply Air" => ".VENTILATION.",
            "Exhaust Air" => ".EXHAUST.",
            "Domestic Cold Water" => ".DOMESTICCOLDWATER.",
            "Domestic Hot Water" => ".DOMESTICHOTWATER.",
            "Sanitary" => ".SEWAGE.",
            "Vent" => ".VENT.",
            "Refrigerant" => ".REFRIGERATION.",
            "Power" => ".ELECTRICAL.",
            "Lighting" => ".LIGHTING.",
            // IFC has no word of its own for it: it is written by its name.
            _ => ".USERDEFINED.",
        };
        let kind = if sort == ".USERDEFINED." { text(&info.classification) } else { "$".to_string() };
        let id = o.add(format!("IFCDISTRIBUTIONSYSTEM({},$,{},$,{kind},{},{sort})", o.id(path), name_or_none(names.get(path).map(String::as_str).unwrap_or("")), text(&info.classification)));
        o.add(format!("IFCRELASSIGNSTOGROUP({},$,$,$,({}),$,#{id})", o.id(&format!("{path} holds")), things.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",")));
        count("systems");
    }

    // ---- Every value entered on a thing, with how sure it is and where it came from.
    for (path, id) in &written {
        let Some(el) = elements.iter().find(|e| e.path == *path) else { continue };
        let mut props = Vec::new();
        for row in el.rows.iter().filter(|r| !r.derived && !r.label.contains(": ")) {
            let said = format!("{} ({:?}; {})", row.text, row.status, row.basis);
            props.push(format!("#{}", o.add(format!("IFCPROPERTYSINGLEVALUE({},$,IFCTEXT({}),$)", text(&row.label), text(&said)))));
        }
        // One of an item (a thing made from a maker's sheet) carries what the sheet said
        // of it: who makes it, its model, what it weighs, each as sure as the item has
        // it and from where. The item itself is a type and is not written; without
        // this a designer opening the model gets a box with a name (J19-39).
        let item = job.find(path).and_then(|e| job.world.get::<buildos_world::Placed>(e)).and_then(|p| p.item.clone());
        if let Some(of) = item.and_then(|item| elements.iter().find(|e| e.path == item)) {
            for row in of.rows.iter().filter(|r| !r.derived && matches!(r.label.as_str(), "maker" | "model" | "weight" | "made from")) {
                let said = format!("{} ({:?}; {})", row.text, row.status, row.basis);
                props.push(format!("#{}", o.add(format!("IFCPROPERTYSINGLEVALUE({},$,IFCTEXT({}),$)", text(&row.label), text(&said)))));
            }
        }
        if props.is_empty() {
            continue;
        }
        let set = o.add(format!("IFCPROPERTYSET({},$,{},$,({}))", o.id(&format!("{path} values")), text(&format!("{NAME}_Values")), props.join(",")));
        o.add(format!("IFCRELDEFINESBYPROPERTIES({},$,$,$,(#{id}),#{set})", o.id(&format!("{path} has values"))));
    }

    // ---- What the work does to each thing, and which walls carry (call 175): in the common
    // property set IFC4 gives its kind, `Status` with the literals of the standard's own
    // enumeration (PEnum_ElementStatus: NEW, EXISTING, DEMOLISH, TEMPORARY; read from
    // IfcOpenShell's copy of the buildingSMART property set templates, `Pset_IFC4_ADD2.ifc`),
    // and a wall said to be bearing or not bearing with `LoadBearing`. A thing with no mark
    // and a wall whose bearing is not said are left out: nothing is written that nobody said.
    {
        use buildos_world::components::{Bearing, Hidden, Work, WorkStatus};
        let mut marked: Vec<(String, u64)> = written.clone();
        marked.extend(roofs.iter().cloned());
        for (path, id) in &marked {
            let Some(e) = job.find(path) else { continue };
            let Some(kind) = job.world.get::<Kind>(e).copied() else { continue };
            let set = match kind {
                Kind::Wall => "Pset_WallCommon",
                Kind::Door => "Pset_DoorCommon",
                Kind::Window => "Pset_WindowCommon",
                Kind::Floor => "Pset_SlabCommon",
                Kind::Roof => "Pset_RoofCommon",
                Kind::Footing => "Pset_FootingCommon",
                _ => continue,
            };
            let mut props = Vec::new();
            if let Some(mark) = job.world.get::<Work>(e).and_then(|w| w.status.value) {
                let literal = match mark {
                    WorkStatus::New => "NEW",
                    WorkStatus::Existing => "EXISTING",
                    WorkStatus::Demolish => "DEMOLISH",
                    WorkStatus::Temporary => "TEMPORARY",
                };
                props.push(format!("#{}", o.add(format!("IFCPROPERTYSINGLEVALUE('Status',$,IFCLABEL('{literal}'),$)"))));
            }
            if kind == Kind::Wall {
                if let Some(carries) = job.world.get::<Hidden>(e).and_then(|h| h.bearing.as_ref()).and_then(|b| b.value) {
                    let flag = if carries == Bearing::Bearing { ".T." } else { ".F." };
                    props.push(format!("#{}", o.add(format!("IFCPROPERTYSINGLEVALUE('LoadBearing',$,IFCBOOLEAN({flag}),$)"))));
                }
            }
            if props.is_empty() {
                continue;
            }
            let ps = o.add(format!("IFCPROPERTYSET({},$,'{set}',$,({}))", o.id(&format!("{path} common values")), props.join(",")));
            o.add(format!("IFCRELDEFINESBYPROPERTIES({},$,$,$,(#{id}),#{ps})", o.id(&format!("{path} has common values"))));
        }
    }

    // ---- Each thing's base quantities, as IFC4 names and defines them (`Qto_*BaseQuantities`). A wall's, a strip footing's and a
    // floor's are the figures of its solid as it is written above, and the estimate's own go in this program's own set beside them,
    // by names that say what each is measured on (call 533); any other thing's are the figures the estimate is priced from
    // (call 131). A figure with no value is left out, not written as zero; each one written says how sure it is and what it was
    // worked from.
    let mut own_written = false;
    for (path, id) in &written {
        let Some(e) = job.find(path) else { continue };
        let Some(kind) = job.world.get::<Kind>(e).copied() else { continue };
        let Some(measure) = job.world.get::<buildos_world::Measure>(e).cloned() else { continue };
        let Some((set, wanted)) = base_quantities(kind) else { continue };
        let wall = buildos_world::building::wall_read(&job.world, e);
        // An outside wall's length, face and net are the ones it is read by (call 511).
        let read = |ours: &str| wall.as_ref().and_then(|w| match ours { "plan_length" => Some(&w.length), "face_area" => Some(&w.face), "net_area" => Some(&w.net), _ => None }).or_else(|| measure.0.get(ours));
        let solid = solids.get(path);
        let mut items = Vec::new();
        for (ifc_name, ours, sort) in wanted {
            let Some(d) = read(ours).filter(|d| d.value.is_some()) else { continue };
            let Some((figure, what)) = solid.and_then(|s| s.figure(ifc_name)) else {
                items.extend(one_quantity(&mut o, ifc_name, sort, d));
                continue;
            };
            // As sure as the figure of ours it stands beside, and as the thickness of the walls that made its corners.
            let mut status = d.status;
            if let Some(Solid::Straight { at_a_corner: true, .. }) = solid {
                status = status.max(measure.0.get("thickness").or_else(|| measure.0.get("width")).map_or(status, |t| t.status));
            }
            items.push(quantity(&mut o, ifc_name, sort, &format!("{status:?}"), (figure * 10_000.0).round() / 10_000.0, what));
        }
        let own: Vec<String> = own_quantities(kind, wall.as_ref().is_some_and(|w| w.outside)).iter().filter_map(|(called, ours, sort)| one_quantity(&mut o, called, sort, read(ours)?)).collect();
        own_written |= !own.is_empty();
        for (called, key, said, items) in [(set.to_string(), "quantities", "$".to_string(), items), (format!("{NAME}_Quantities"), "estimate quantities", text(WHICH_QUANTITIES), own)] {
            if items.is_empty() {
                continue;
            }
            let q = o.add(format!("IFCELEMENTQUANTITY({},$,{},{said},$,({}))", o.id(&format!("{path} {key}")), text(&called), items.join(",")));
            o.add(format!("IFCRELDEFINESBYPROPERTIES({},$,$,$,(#{id}),#{q})", o.id(&format!("{path} has {key}"))));
        }
    }
    // ---- What a model has no place for, counted.
    if half_said > 0 {
        not_written.push(("door's hinge or swing".into(), half_said, "one of the two is said and not the other, so which way the door opens is not written; what is said stays among its values".into()));
    }
    for (path, why) in &not_drawn {
        if written_without_size.contains(path.as_str()) {
            continue;
        }
        let called = names.get(path).cloned().unwrap_or_else(|| path.clone());
        not_written.push((called, 1, format!("it has no shape: {why}")));
    }
    let lines: usize = job.order.iter().filter_map(|e| job.world.get::<Cost>(*e)).map(|c| c.lines.len()).sum();
    if lines > 0 {
        not_written.push(("line item".into(), lines, "the estimate is not part of a building model: it is written out as a workbook".into()));
    }
    for (kind, what, why) in [
        (Kind::Material, "material", "its price and how it is ordered are the estimate's"),
        (Kind::Condition, "assembly", "its line items are the estimate's"),
        (Kind::RoomLine, "room line", "it only parts one room from another where no wall stands; each room is written with the figures it came to, and no line is a part of the building"),
        (Kind::Drawing, "drawing", "a plan laid under a level is kept as where its file is, which another program cannot follow"),
        (Kind::Prior, "estimate made before", "it is kept beside the job, and is no part of the building"),
        (Kind::Bid, "bid", "it is a price, and is no part of the building"),
        (Kind::Type, "wall, door, window or run type", "each wall, door, window and run is written with its own size, and the name of its type stays among its values"),
    ] {
        let n = elements.iter().filter(|e| e.kind == kind).count();
        if n > 0 {
            not_written.push((what.to_string(), n, why.to_string()));
        }
    }

    // What a designer looks for in a model and this one has not (call 533 point 4): a line each. (Its type lists are said above.)
    {
        let of = |kinds: &[&str]| kinds.iter().filter_map(|k| made.get(*k)).sum::<usize>();
        for (n, what, why) in [
            (of(&["walls", "floors", "roofs"]), "wall, floor or roof build-up", "each goes as one solid, and the layers and materials it is built of are not written"),
            (of(&["walls", "doors", "windows"]), "wall, door or window rating", "whether each is outside, and its fire, sound and heat ratings, are not written; its work mark and a wall's bearing are, where they are said"),
        ] {
            if n > 0 {
                not_written.push((what.to_string(), n, why.to_string()));
            }
        }
    }

    let notes = if own_written { vec![format!("the base quantities on a wall, a footing or a floor are the body's; the estimate's are beside them in {NAME}_Quantities, an outside wall's read at its outside face round the corner")] } else { Vec::new() };
    let mut out = String::new();
    out.push_str("ISO-10303-21;\nHEADER;\n");
    out.push_str("FILE_DESCRIPTION(('ViewDefinition [ReferenceView_V1.2]'),'2;1');\n");
    out.push_str(&format!("FILE_NAME({},{},(''),(''),{},{},'');\n", text(file), text(when), text(NAME), text(NAME)));
    out.push_str("FILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n");
    for line in &o.lines {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    Ok(Written { text: out, made, not_written, notes })
}
