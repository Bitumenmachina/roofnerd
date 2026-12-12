//! A DWG file by `cadkit-dwg` 0.5.8 (call 320, piece F1c): one reading, no other tried, as the trial of call 320 ran it.
//!
//! **The model only.** What stands on a sheet for printing is not the thing: it is not read into the extent, and the sheets that held
//! something are counted for the reply.
//!
//! **The sizes are of the bodies' points alone** (call 320, as amended): the 3D faces and the meshes in the model, and those inside a
//! block set in the model (a block in a block too), each point moved by the placement the reader gives each block (its place, scale,
//! turn and tilt, the tilt by the arbitrary axis algorithm of the DXF reference: `cadkit_core::Transform::from_insert_offset`). The
//! reader's own box is not used: it takes in lines, circles and texts. Lines, circles, texts and the like are counted by kind, left
//! out, and said.
//!
//! **What is no part of the thing is left out and said** (call 325): a point of a mesh that no face uses, and a face whose corners are
//! all one point. **Loose 3D faces that share a corner are one body**, the corner as the file gives it after the blocks' turns and
//! stretches, to the four places of an inch the sizes are kept at; the bodies are the meshes and block sets as before and such groups of
//! loose faces. **An xref** (a block whose body is in another file) that shows is a body not read. **A file that fails its own check**
//! is refused.
//!
//! **A kind the reader names and does not read** is a note (`NOTES`), left out with the lines and counted, or could be part of the
//! body: the file then has no size to give, and the kind is said.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use cadkit_core::{Document, Entity, EntityKind, LengthUnit, ModelKind, ReadOptions, Transform, Vec3};

use crate::{Body, Dwg, Format, Unit};

/// A kind the reader names and does not read is one of two things: a note, left out of the sizes with the lines and counted, or a thing
/// that could be part of the body, which costs the file its sizes. These are the notes, by AutoCAD's own name for each, with the words a
/// person is shown (one, more); every other kind named and not read could be part of the body.
pub const NOTES: &[(&str, &str, &str)] = &[
    ("ATTDEF", "label", "labels"),
    ("ATTRIB", "label", "labels"),
    ("SHAPE", "shape", "shapes"),
    ("ACAD_TABLE", "table", "tables"),
    ("OLE2FRAME", "pasted picture", "pasted pictures"),
    ("MLINE", "multiline", "multilines"),
    ("RAY", "construction line", "construction lines"),
    ("XLINE", "construction line", "construction lines"),
    ("TOLERANCE", "tolerance", "tolerances"),
    ("VIEWPORT", "view", "views"),
    ("IMAGE", "picture", "pictures"),
    ("WIPEOUT", "wipeout", "wipeouts"),
    ("MULTILEADER", "leader", "leaders"),
    ("MLEADER", "leader", "leaders"),
    ("ARC_DIMENSION", "dimension", "dimensions"),
    ("LARGE_RADIAL_DIMENSION", "dimension", "dimensions"),
    ("HELIX", "spiral", "spirals"),
    ("LIGHT", "light", "lights"),
    ("CAMERA", "camera", "cameras"),
    ("SUN", "sun", "suns"),
    ("GEOPOSITIONMARKER", "position marker", "position markers"),
    ("SECTIONOBJECT", "section plane", "section planes"),
    ("PDFUNDERLAY", "underlay", "underlays"),
    ("DWFUNDERLAY", "underlay", "underlays"),
    ("DGNUNDERLAY", "underlay", "underlays"),
];

/// The words for a kind named and not read that is a note (one, more); none for a kind that could be part of the body.
pub fn note_words(name: &str) -> Option<(&'static str, &'static str)> {
    NOTES.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(name)).map(|(_, one, more)| (*one, *more))
}

/// What the reader reads and is not the thing, in the order it is said (one, more).
const DRAWN: &[(&str, &str)] = &[
    ("line", "lines"),
    ("polyline", "polylines"),
    ("arc", "arcs"),
    ("circle", "circles"),
    ("ellipse", "ellipses"),
    ("spline", "splines"),
    ("point", "points"),
    ("text", "texts"),
    ("dimension", "dimensions"),
    ("leader", "leaders"),
    ("hatch", "hatches"),
    ("2D solid", "2D solids"),
    ("area", "areas"),
];

/// A kind named and not read that could be part of the body, in a person's words (one, more): AutoCAD's own word where it has one.
fn could_be_body_words(name: &str) -> (String, String) {
    let (one, more) = match name {
        "3DSOLID" => ("solid", "solids"),
        "REGION" => ("region", "regions"),
        "BODY" => ("body", "bodies"),
        "MESH" => ("mesh object", "mesh objects"),
        "ACAD_PROXY_ENTITY" => ("proxy object", "proxy objects"),
        n if n.ends_with("SURFACE") => ("surface", "surfaces"),
        n => return (format!("thing named {n}"), format!("things named {n}")),
    };
    (one.to_string(), more.to_string())
}

/// A warning of the reader that says a part of the file was not read: such a part could have been part of the body.
fn damage(code: &str) -> bool {
    let code = code.strip_prefix("dwg.").unwrap_or(code);
    code != "unsupported_entity" && (code.contains("error") || code.contains("missing") || code.contains("truncated") || code.contains("out_of_file") || code == "no_model_space")
}

/// A warning of the reader that says the file fails its own check (call 325): a part of it is not as it was written.
fn fails_check(code: &str) -> bool {
    matches!(code.strip_prefix("dwg.").unwrap_or(code), "crc_mismatch" | "checksum_mismatch")
}

/// The year a DWG was saved in, by its first six bytes, in AutoCAD's own name for it.
pub fn saved_as(bytes: &[u8]) -> Option<&'static str> {
    Some(match bytes.get(..6)? {
        b"AC1012" => "AutoCAD Release 13",
        b"AC1014" => "AutoCAD Release 14",
        b"AC1015" => "AutoCAD 2000",
        b"AC1018" => "AutoCAD 2004",
        b"AC1021" => "AutoCAD 2007",
        b"AC1024" => "AutoCAD 2010",
        b"AC1027" => "AutoCAD 2013",
        b"AC1032" => "AutoCAD 2018",
        _ => return None,
    })
}

/// A DWG saved before Release 13 (call 327, point 4): its code is below AC1012. A code the reader does not know at all is not one.
pub fn before_release_13(bytes: &[u8]) -> bool {
    written_as_dwg(bytes) && std::str::from_utf8(&bytes[2..6]).ok().and_then(|n| n.parse::<u32>().ok()).is_some_and(|n| n < 1012)
}

/// The refusal of a DWG saved before Release 13, as the import and `kind` say it (call 327, points 2 and 4).
pub const BEFORE_RELEASE_13: &str = "the file is a DWG saved before AutoCAD Release 13, which is not read: save it as AutoCAD 2004 or later";

/// What the reader refuses a DWG for by its first six bytes, in the words the import and `kind` both say (call 327, point 2; call 331,
/// point 5): saved before Release 13, or in a year it does not know. The year advised is 2004, the first in which all it reads is vouched
/// for. `None` for a year that is read, or a file that does not begin as a DWG does.
pub fn refused_by_first_bytes(bytes: &[u8]) -> Option<String> {
    if !written_as_dwg(bytes) {
        return None;
    }
    if before_release_13(bytes) {
        return Some(BEFORE_RELEASE_13.to_string());
    }
    if saved_as(bytes).is_none() {
        let code = String::from_utf8_lossy(&bytes[..6]).to_string();
        return Some(format!("the file is a DWG saved in a year that is not read ({code}): save it as AutoCAD 2004 or later"));
    }
    None
}

/// Whether the first bytes are a DWG's: "AC10" and two digits.
pub fn written_as_dwg(bytes: &[u8]) -> bool {
    matches!(bytes.get(..6), Some([b'A', b'C', b'1', b'0', a, b]) if a.is_ascii_digit() && b.is_ascii_digit())
}

/// A year whose meshes are not vouched for (call 320, decided 5): a mesh in a file saved as AutoCAD 2000 read short with no warning in
/// the trial, and the reader does not say which kind of mesh it has read; the two years before it are read by the same road.
fn early(bytes: &[u8]) -> bool {
    matches!(bytes.get(..6), Some(b"AC1012" | b"AC1014" | b"AC1015"))
}

/// Counts by kind, in the order they are said.
#[derive(Default)]
struct Counts(Vec<(String, String, usize)>);

impl Counts {
    fn add(&mut self, one: &str, more: &str) {
        match self.0.iter_mut().find(|(o, _, _)| o == one) {
            Some(row) => row.2 += 1,
            None => self.0.push((one.to_string(), more.to_string(), 1)),
        }
    }
    fn said(&self) -> Vec<String> {
        let rank = |one: &str| DRAWN.iter().position(|(o, _)| *o == one).or_else(|| NOTES.iter().position(|(_, o, _)| *o == one).map(|i| DRAWN.len() + i)).unwrap_or(usize::MAX);
        let mut rows: Vec<&(String, String, usize)> = self.0.iter().collect();
        rows.sort_by_key(|(one, _, _)| rank(one));
        rows.into_iter().map(|(one, more, n)| format!("{n} {}", if *n == 1 { one } else { more })).collect()
    }
    fn total(&self) -> usize {
        self.0.iter().map(|r| r.2).sum()
    }
}

/// Things said one after another: "a, b and c".
pub fn joined(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// How much is gone through before the file is called more than is read at once: the reader's own budget for a walk.
const MAX_WORK: u64 = 20_000_000;
/// How deep blocks in blocks are followed.
const MAX_DEPTH: usize = 32;

struct Walk<'a> {
    doc: &'a Document,
    lo: [f64; 3],
    hi: [f64; 3],
    points: usize,
    triangles: usize,
    faces: usize,
    meshes: usize,
    /// The top-level things of the model that gave a point: a mesh, a block set; the loose 3D faces are one (`usize::MAX`).
    gave: HashSet<usize>,
    /// The meshes as they stand in the model (call 331, point 3): each mesh standing loose in the model is a body, and each placement of a
    /// block that holds one (a block set twice, a row or a grid of it, a block set twice inside another): the top-level thing and the chain
    /// of placements it is reached by.
    mesh_bodies: HashSet<(usize, Vec<(usize, i32, i32)>)>,
    /// The chain of block placements the walk is in: each block set, and its column and row.
    placement: Vec<(usize, i32, i32)>,
    /// The meshes whose faces name a point the mesh does not hold, by their handle (call 331, point 4), and those of them set in the model.
    bad_meshes: HashSet<u64>,
    bad_seen: HashSet<u64>,
    /// The 3D faces read, each to the first face it shares a corner with (call 325): the groups are bodies.
    face_of: Vec<usize>,
    /// A corner, to the four places of an inch the sizes are kept at, and the first face that had it.
    corners: HashMap<[u64; 3], usize>,
    /// Inches in one of the file's units (1 where it states none, or one not read): the place a corner is kept to.
    inches: f64,
    /// Faces whose corners are all one point, and points of a mesh no face uses: left out of the sizes (call 325).
    no_size: usize,
    /// How many of the blocks the walk is in are set at a scale of 0 in some direction (call 335, ruling 4): what is in them is flattened to
    /// nothing as it stands, and every face of it is of no size.
    flattened: usize,
    unused: usize,
    /// Xrefs that show: bodies not read (call 325).
    xrefs: usize,
    drawn: Counts,
    not_read: Counts,
    /// Bodies on a layer that is off or frozen, and blocks set so: left out of the sizes (call 322).
    hidden: Counts,
    /// Bodies, and blocks, hidden in the CAD program by their own mark, not their layer: left out and said apart (call 327, point 7).
    hidden_self: Counts,
    /// Meshes with no points: of no size, left out and said with the faces of no size (call 327, point 8).
    empty_meshes: usize,
    /// Parts of the file the reader says it could not read, among the things not read (call 327, point 10).
    damaged: usize,
    work: u64,
    stack: Vec<String>,
    too_much: bool,
}

impl<'a> Walk<'a> {
    fn point(&mut self, top: usize, p: [f64; 3]) {
        for i in 0..3 {
            self.lo[i] = self.lo[i].min(p[i]);
            self.hi[i] = self.hi[i].max(p[i]);
        }
        self.points += 1;
        self.gave.insert(top);
    }

    /// The face a group of faces sharing corners is known by.
    fn group(&mut self, mut f: usize) -> usize {
        while self.face_of[f] != f {
            self.face_of[f] = self.face_of[self.face_of[f]];
            f = self.face_of[f];
        }
        f
    }

    /// A 3D face read, its corners where the sizes take them: joined to every face it shares a corner with.
    fn loose_face(&mut self, corners: &[[f64; 3]]) {
        let me = self.face_of.len();
        self.face_of.push(me);
        for c in corners {
            let key = c.map(|x| ((x * self.inches * 1.0e4).round() + 0.0).to_bits());
            match self.corners.get(&key).copied() {
                Some(other) => {
                    let (a, b) = (self.group(me), self.group(other));
                    self.face_of[a] = b;
                }
                None => {
                    self.corners.insert(key, me);
                }
            }
        }
    }

    /// The groups of loose faces sharing corners.
    fn face_groups(&mut self) -> usize {
        (0..self.face_of.len()).filter(|&f| self.group(f) == f).count()
    }

    /// `inherited`: inside a block, the layer of the block set, which a thing on layer 0 takes (as AutoCAD draws it).
    fn list(&mut self, entities: &'a [Entity], tf: &Transform, top: Option<usize>, in_block: bool, inherited: Option<&'a str>) {
        for (i, e) in entities.iter().enumerate() {
            if self.too_much {
                return;
            }
            self.one(e, tf, top.unwrap_or(i), in_block, inherited);
        }
    }

    /// Whether a thing shows: it is not made not to show, and its layer is neither off nor frozen.
    fn shown(&self, e: &Entity, layer: &str) -> bool {
        e.visible && self.doc.layer(layer).is_none_or(|l| l.visible && !l.frozen)
    }

    /// Whether a layer is frozen: nothing set on it shows, not even the parts of a block that are on layers of their own.
    fn frozen(&self, layer: &str) -> bool {
        self.doc.layer(layer).is_some_and(|l| l.frozen)
    }

    fn one(&mut self, e: &'a Entity, tf: &Transform, top: usize, in_block: bool, inherited: Option<&'a str>) {
        self.work += 1;
        if self.work > MAX_WORK {
            self.too_much = true;
            return;
        }
        let layer: &'a str = match e.layer.as_deref() {
            None | Some("0") if in_block => inherited.unwrap_or("0"),
            None => "0",
            Some(l) => l,
        };
        // What is not shown is not the thing (call 322): a body, or a block set, on a layer not shown is left out and counted.
        if !self.shown(e, layer) {
            let words = match &e.kind {
                EntityKind::Face { filled: false, .. } => Some(("face".to_string(), "faces".to_string())),
                EntityKind::Mesh { .. } => Some(("mesh".to_string(), "meshes".to_string())),
                // A block on a frozen layer, or made not to show, is left out whole. On a layer that is only off, it is walked: its parts on
                // layer 0 take that layer and are left out, its parts on layers of their own show by their own layers (call 323).
                EntityKind::Insert { .. } if !e.visible || self.frozen(layer) => Some(("block".to_string(), "blocks".to_string())),
                EntityKind::Insert { .. } => None,
                EntityKind::Unknown { type_name } => {
                    let name = type_name.strip_prefix("dwg.").unwrap_or(type_name).to_ascii_uppercase();
                    if note_words(&name).is_none() { Some(could_be_body_words(&name)) } else { None }
                }
                _ => None,
            };
            if let Some((one, more)) = words {
                // Its own mark, not its layer (call 327, point 7).
                if !e.visible { self.hidden_self.add(&one, &more) } else { self.hidden.add(&one, &more) }
                return;
            }
        }
        match &e.kind {
            EntityKind::Face { points, filled: false } => {
                // Where the face stands in the model, after every block it is in is set (call 331, point 2).
                let corners: Vec<[f64; 3]> = points.iter().map(|p| tf.apply_point(*p)).map(|q| [q.x, q.y, q.z]).collect();
                // A face whose corners are all one point, as it stands, has no size and is no part of the thing (call 325); so is a face a
                // block set at a scale of 0 has flattened (call 335, ruling 4).
                if self.flattened > 0 || corners.windows(2).all(|w| w[0] == w[1]) {
                    self.no_size += 1;
                    return;
                }
                self.faces += 1;
                // Which top-level thing gave the point, for the blocks counted; the bodies are the groups of faces sharing corners.
                let top = if in_block { top } else { usize::MAX };
                self.triangles += points.len().saturating_sub(2);
                for c in &corners {
                    self.point(top, *c);
                }
                self.loose_face(&corners);
            }
            EntityKind::Face { filled: true, .. } => self.drawn.add("2D solid", "2D solids"),
            EntityKind::Mesh { vertices, faces } => {
                if vertices.is_empty() {
                    // A mesh with no points is nothing, as a face of no size is (call 327, point 8).
                    self.empty_meshes += 1;
                    return;
                }
                // A face of it that names a point it does not hold: the mesh is a damaged part (call 331, point 4), counted once however
                // often it is set.
                if let Some(h) = e.id.filter(|h| self.bad_meshes.contains(h)) {
                    self.bad_seen.insert(h);
                }
                self.meshes += 1;
                self.work += vertices.len() as u64;
                self.triangles += faces.iter().map(|f| f.len().saturating_sub(2)).sum::<usize>();
                // The points as they stand in the model, after every block the mesh is in is set (call 331, point 2).
                let placed: Vec<[f64; 3]> = vertices.iter().map(|p| tf.apply_point(*p)).map(|q| [q.x, q.y, q.z]).collect();
                // The points the faces use (call 325): a point no face uses is left out; a face whose corners are all one point has no size,
                // and the points only it uses go with it.
                let mut named = vec![false; vertices.len()];
                let mut used = vec![false; vertices.len()];
                for f in faces {
                    let corners: Vec<usize> = f.iter().map(|&i| i as usize).filter(|&i| i < vertices.len()).collect();
                    for &i in &corners {
                        named[i] = true;
                    }
                    if self.flattened > 0 || corners.windows(2).all(|w| placed[w[0]] == placed[w[1]]) {
                        self.no_size += 1;
                        continue;
                    }
                    for &i in &corners {
                        used[i] = true;
                    }
                }
                self.unused += named.iter().filter(|n| !**n).count();
                let mut gave = false;
                for (q, _) in placed.iter().zip(&used).filter(|(_, u)| **u) {
                    self.point(top, *q);
                    gave = true;
                }
                // A mesh set more than once is a body each time (call 331, point 3).
                if gave {
                    self.mesh_bodies.insert((top, self.placement.clone()));
                }
            }
            EntityKind::Insert { block, position, scale, rotation, normal, columns, rows, column_spacing, row_spacing } => {
                let Some(def) = self.doc.block(block) else {
                    self.not_read.add("block that could not be found", "blocks that could not be found");
                    return;
                };
                // An xref's body is in another file: what shows of it is not read (call 325).
                if def.is_xref {
                    self.xrefs += 1;
                    self.not_read.add("xref", "xrefs");
                    return;
                }
                if self.stack.len() >= MAX_DEPTH || self.stack.iter().any(|b| *b == def.name) {
                    self.not_read.add("block that could not be followed", "blocks that could not be followed");
                    return;
                }
                self.stack.push(def.name.clone());
                let flat = scale.x == 0.0 || scale.y == 0.0 || scale.z == 0.0;
                self.flattened += usize::from(flat);
                for r in 0..(*rows).max(1) {
                    for c in 0..(*columns).max(1) {
                        let offset = Vec3::new(f64::from(c) * column_spacing, f64::from(r) * row_spacing, 0.0);
                        let local = Transform::from_insert_offset(*position, *scale, *rotation, *normal, def.base_point, offset);
                        self.placement.push((e as *const Entity as usize, c as i32, r as i32));
                        self.list(&def.entities, &tf.compose(&local), Some(top), true, Some(layer));
                        self.placement.pop();
                        self.work += 1;
                    }
                }
                self.flattened -= usize::from(flat);
                self.stack.pop();
            }
            EntityKind::Group { children, .. } => self.list(children, tf, Some(top), in_block, if in_block { Some(layer) } else { inherited }),
            EntityKind::Unknown { type_name } => {
                let name = type_name.strip_prefix("dwg.").unwrap_or(type_name).to_ascii_uppercase();
                match note_words(&name) {
                    Some((one, more)) => self.drawn.add(one, more),
                    None => {
                        let (one, more) = could_be_body_words(&name);
                        self.not_read.add(&one, &more);
                    }
                }
            }
            EntityKind::Point { .. } => self.drawn.add("point", "points"),
            EntityKind::Line { .. } => self.drawn.add("line", "lines"),
            EntityKind::Polyline { .. } => self.drawn.add("polyline", "polylines"),
            EntityKind::Circle { .. } => self.drawn.add("circle", "circles"),
            EntityKind::Arc { .. } => self.drawn.add("arc", "arcs"),
            EntityKind::Ellipse { .. } => self.drawn.add("ellipse", "ellipses"),
            EntityKind::Spline { .. } => self.drawn.add("spline", "splines"),
            EntityKind::Text { .. } | EntityKind::MText { .. } => self.drawn.add("text", "texts"),
            EntityKind::Hatch { .. } => self.drawn.add("hatch", "hatches"),
            EntityKind::Dimension { .. } => self.drawn.add("dimension", "dimensions"),
            EntityKind::Polygon { .. } => self.drawn.add("area", "areas"),
            EntityKind::Leader { .. } => self.drawn.add("leader", "leaders"),
            EntityKind::Image { .. } => self.drawn.add("picture", "pictures"),
            EntityKind::Viewport { .. } => self.drawn.add("view", "views"),
            // A kind of a later reader: it could be part of the body.
            #[allow(unreachable_patterns)]
            other => {
                let name = other.type_name().to_ascii_uppercase();
                let (one, more) = could_be_body_words(&name);
                self.not_read.add(&one, &more);
            }
        }
    }
}

/// The unit the file states: `(Some(unit), None)` read; `(None, None)` none stated; `(None, Some(words))` one stated that is not read,
/// as the file's own sentence after "the file".
fn unit_of(unit: LengthUnit) -> (Option<Unit>, Option<String>) {
    let not = |words: &str| (None, Some(format!("states a length unit that is not read ({words})")));
    match unit {
        LengthUnit::Unitless => (None, None),
        LengthUnit::Inch => (Some(Unit::In), None),
        LengthUnit::Foot => (Some(Unit::Ft), None),
        LengthUnit::Millimeter => (Some(Unit::Mm), None),
        LengthUnit::Centimeter => (Some(Unit::Cm), None),
        LengthUnit::Meter => (Some(Unit::M), None),
        LengthUnit::Mile => not("miles"),
        LengthUnit::Kilometer => not("kilometres"),
        LengthUnit::Microinch => not("millionths of an inch"),
        LengthUnit::Mil => not("thousandths of an inch"),
        LengthUnit::Yard => (Some(Unit::Yd), None),
        LengthUnit::Angstrom => not("angstroms"),
        LengthUnit::Nanometer => not("nanometres"),
        LengthUnit::Micrometer => not("micrometres"),
        LengthUnit::Decimeter => (Some(Unit::Dm), None),
        LengthUnit::Decameter => not("decametres"),
        LengthUnit::Hectometer => not("hectometres"),
        LengthUnit::Gigameter => not("gigametres"),
        LengthUnit::AstronomicalUnit => not("astronomical units"),
        LengthUnit::LightYear => not("light years"),
        LengthUnit::Parsec => not("parsecs"),
        LengthUnit::UsSurveyFoot => (Some(Unit::UsFt), None),
        #[allow(unreachable_patterns)]
        _ => not("a unit of another kind"),
    }
}

/// The polyface meshes, by handle, with a face that names a point the mesh does not hold (call 331, point 4). The reader keeps the corners a
/// mesh holds and drops the others without a word, so the file's own records of the mesh are read for it: the points each mesh owns, and
/// the corners each of its faces names. Only a file that has a polyface mesh is read so.
fn bad_meshes(bytes: &[u8], doc: &Document) -> HashSet<u64> {
    let lists = doc.models.iter().map(|m| &m.entities).chain(doc.blocks.iter().map(|b| &b.entities));
    let polyface = |e: &Entity| matches!(e.kind, EntityKind::Mesh { .. }) && e.props.contains_key("dwg.polyface");
    if !lists.into_iter().any(|list| list.iter().any(|e| polyface(e))) {
        return HashSet::new();
    }
    let Ok(file) = cadkit_dwg::native::read_native(bytes, &ReadOptions::new()) else {
        return HashSet::new();
    };
    use cadkit_dwg::native::ObjectData;
    // The points each mesh owns (a polyface mesh's point is of type 0x0D, as the reader takes it).
    let mut held: HashMap<u64, i64> = HashMap::new();
    for o in file.objects.values() {
        if let (ObjectData::Vertex(_), 0x0D, Some(owner)) = (&o.data, o.type_code, o.common.owner) {
            *held.entry(owner).or_default() += 1;
        }
    }
    let mut bad = HashSet::new();
    for o in file.objects.values() {
        if let (ObjectData::PfaceFace(f), Some(owner)) = (&o.data, o.common.owner) {
            let n = held.get(&owner).copied().unwrap_or(0);
            // A corner is numbered from 1, negative where its edge is not drawn, 0 where the face has fewer corners.
            if n > 0 && f.indices.iter().any(|&i| i64::from(i).abs() > n) {
                bad.insert(owner);
            }
        }
    }
    bad
}

/// What a refusal says of a file the reader could not take: one plain line, the reader's own words in brackets.
fn refused(error: &cadkit_core::Error) -> String {
    let words = error.to_string().split_whitespace().collect::<Vec<_>>().join(" ");
    match error {
        cadkit_core::Error::LimitExceeded { .. } => format!("the file is more than is read at once: save the thing alone in a file of its own ({words})"),
        _ => format!("the file is not a whole DWG file, or it is damaged: save it again from the program that made it ({words})"),
    }
}

pub fn read(path: &Path) -> Result<Body, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read the file: {e}"))?;
    if !written_as_dwg(&bytes) {
        return Err("the file is not written as a DWG file".to_string());
    }
    if let Some(why) = refused_by_first_bytes(&bytes) {
        return Err(why);
    }
    let Some(year) = saved_as(&bytes) else {
        return Err("the file is a DWG saved in a year that is not read".to_string());
    };
    let doc = cadkit_dwg::read(&bytes, &ReadOptions::new()).map_err(|e| refused(&e))?;
    // A file that fails its own check is not as it was written: no size is given from it (call 325).
    if doc.warnings.iter().any(|w| fails_check(&w.code)) {
        return Err("the file is damaged (it fails its own check): save it again from the program that made it".to_string());
    }
    let (unit, unit_unread) = unit_of(doc.units.unit);

    let mut walk = Walk {
        doc: &doc,
        lo: [f64::MAX; 3],
        hi: [f64::MIN; 3],
        points: 0,
        triangles: 0,
        faces: 0,
        meshes: 0,
        gave: HashSet::new(),
        mesh_bodies: HashSet::new(),
        placement: Vec::new(),
        bad_meshes: bad_meshes(&bytes, &doc),
        bad_seen: HashSet::new(),
        face_of: Vec::new(),
        corners: HashMap::new(),
        inches: unit.map_or(1.0, Unit::inches),
        no_size: 0,
        flattened: 0,
        unused: 0,
        xrefs: 0,
        drawn: Counts::default(),
        not_read: Counts::default(),
        hidden: Counts::default(),
        hidden_self: Counts::default(),
        empty_meshes: 0,
        damaged: 0,
        work: 0,
        stack: Vec::new(),
        too_much: false,
    };
    for model in doc.models.iter().filter(|m| m.kind == ModelKind::Model) {
        walk.list(&model.entities, &Transform::identity(), None, false, None);
    }
    if walk.too_much {
        return Err("the file is more than is read at once: save the thing alone in a file of its own".to_string());
    }
    // A sheet for printing that holds anything but its views of the model.
    let sheets = doc.layouts().filter(|m| m.entities.iter().any(|e| !matches!(e.kind, EntityKind::Viewport { .. }))).count();
    // A part of the file the reader says it could not read, counted once for each thing it names.
    let mut damaged: HashSet<String> = HashSet::new();
    for (i, w) in doc.warnings.iter().enumerate() {
        if damage(&w.code) {
            damaged.insert(w.object.map(|o| format!("object {o}")).unwrap_or_else(|| format!("warning {i}")));
        }
    }
    for h in &walk.bad_seen {
        damaged.insert(format!("mesh {h}"));
    }
    for _ in 0..damaged.len() {
        walk.not_read.add("damaged part of the file", "damaged parts of the file");
    }
    walk.damaged = damaged.len();

    let sheet_words = match sheets {
        0 => String::new(),
        1 => " (1 layout sheet left out)".to_string(),
        n => format!(" ({n} layout sheets left out)"),
    };
    // Nothing read: no point, nothing drawn, nothing left out as not shown, and nothing named but the parts the reader says it could not read.
    if walk.points == 0 && walk.drawn.total() == 0 && walk.hidden.total() == 0 && walk.hidden_self.total() == 0 && walk.not_read.total() == damaged.len() {
        // Nothing in model space and the body on a sheet: put it in model space (call 327, point 5).
        return Err(if sheets > 0 {
            format!("nothing is in model space{sheet_words}: put the body in model space in the CAD program and save")
        } else {
            "nothing in the file was read: save it again from the program that made it".to_string()
        });
    }
    if walk.points == 0 && walk.not_read.total() == 0 {
        // Bodies all on layers not shown, or hidden, leave no body: refused as a drawing, saying what was left out, each list it has
        // (call 322; call 327, point 7).
        let mut lists = Vec::new();
        if walk.hidden.total() > 0 {
            lists.push(format!("left out, on layers not shown: {}", joined(&walk.hidden.said())));
        }
        if walk.hidden_self.total() > 0 {
            lists.push(format!("left out, hidden: {}", joined(&walk.hidden_self.said())));
        }
        let hidden = if lists.is_empty() { String::new() } else { format!(" ({})", lists.join("; ")) };
        // A body none of which is shown, and nothing drawn: nothing is shown (call 323).
        return Err(if walk.drawn.total() == 0 {
            format!("nothing in the file is shown{hidden}")
        } else {
            // A body on a sheet is said (call 327, point 6).
            format!("the file is a drawing, not a model: {}, and no body{hidden}{sheet_words}", joined(&walk.drawn.said()))
        });
    }
    if walk.points == 0 {
        walk.lo = [0.0; 3];
        walk.hi = [0.0; 3];
    }
    if walk.lo.iter().chain(&walk.hi).any(|x| !x.is_finite()) {
        return Err("the file has a point that is not a number the program holds (not a number, or beyond any size): save it again from the program that made it".to_string());
    }
    let bodies = walk.mesh_bodies.len() + walk.face_groups();
    // The blocks set in the model that gave the body a point.
    let model = doc.model_space().map(|m| m.entities.as_slice()).unwrap_or(&[]);
    let blocks = walk.gave.iter().filter(|i| matches!(model.get(**i).map(|e| &e.kind), Some(EntityKind::Insert { .. }))).count();
    let old_meshes = if early(&bytes) { walk.meshes } else { 0 };
    let unread = walk.not_read.total();
    // What is no part of the thing, said after what is not the thing.
    let mut left_out = walk.drawn.said();
    if walk.no_size > 0 {
        left_out.push(format!("{} of no size", if walk.no_size == 1 { "1 face".to_string() } else { format!("{} faces", walk.no_size) }));
    }
    if walk.empty_meshes > 0 {
        left_out.push(format!("{} of no size", if walk.empty_meshes == 1 { "1 mesh".to_string() } else { format!("{} meshes", walk.empty_meshes) }));
    }
    if walk.unused > 0 {
        left_out.push(format!("{} no face uses", if walk.unused == 1 { "1 point".to_string() } else { format!("{} points", walk.unused) }));
    }
    Ok(Body {
        format: Format::Dwg,
        lo: walk.lo,
        hi: walk.hi,
        unit,
        unit_unread,
        triangles: walk.triangles,
        solids: bodies,
        faces: walk.faces,
        unmeshed: 0,
        unused: 0,
        weighted: 0,
        unread,
        unread_first: if unread == 0 { None } else { Some(joined(&walk.not_read.said())) },
        read_two_ways: [false; 3],
        dwg: Some(Dwg { saved_as: year.to_string(), meshes: walk.meshes, blocks, sheets, left_out, old_meshes, hidden: walk.hidden.said(), xrefs: walk.xrefs, hidden_self: walk.hidden_self.said(), damaged: walk.damaged }),
    })
}
