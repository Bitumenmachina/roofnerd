//! The extent of a maker's body, read from an OBJ file, a STEP file or a DWG file (DECISIONS.md call 307, piece F1b; call 320, piece F1c).
//!
//! A reader here gives what the file holds and no more: the extent of the body along the file's three axes in the file's own numbers,
//! the unit the file states (a STEP file states its length unit; an OBJ file states none and none is given it), counts of what was read
//! (triangles; solids and faces) and, where it fails, its own words. It never tries a second reading.
//!
//! **A reader runs apart** (call 302): `read_apart` starts the reading as a process of its own with a limit on time and on memory, so that
//! a part that takes memory without bound (the first STEP reader tried did, on a hinge) stops that process and not the program. A reader
//! stopped at a limit is said in one line that names the limit.
//!
//! Readers: `tobj` 4.0.5 (MIT) for OBJ; `monstertruck-io` 0.4.3 (Apache-2.0, feature `step`) with `-meshing`, `-topology` and `-mesh` for
//! STEP, as the trial of call 307 used them. A STEP solid is meshed to 0.1 mm of the thing, in the file's own unit (call 312, N8: 0.1 of the
//! file's unit was 3.9 in in a file stated in metres); a curved face's extent is that of its mesh, within that figure. Where the unit is not
//! known (not stated, and not said by the person; or stated and not read) the mesh is 0.1 of the file's own unit, and no size is given.

#![deny(unsafe_code)]

use std::path::Path;

pub mod apart;
mod dwg;
mod obj;
mod step;

/// How near a STEP body's curve is read, in millimetres of the thing, whatever unit the file states.
pub const STEP_MESH_MM: f64 = step::MESH_MM;

pub use dwg::{before_release_13, joined, note_words, refused_by_first_bytes, saved_as, written_as_dwg, BEFORE_RELEASE_13, NOTES};
pub use apart::{child_main, read_apart, read_apart_said, Limits, Program};

/// A file less the three bytes a Windows editor writes first (EF BB BF), which are not part of it (call 312, N4).
pub fn without_mark(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
}

/// What a file of a body may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Format {
    Obj,
    Step,
    /// A DWG file (call 320): AutoCAD's own kind of file.
    Dwg,
}

impl Format {
    /// The word the reader process is given.
    pub fn word(self) -> &'static str {
        match self {
            Format::Obj => "obj",
            Format::Step => "step",
            Format::Dwg => "dwg",
        }
    }
    pub fn from_word(word: &str) -> Option<Format> {
        match word {
            "obj" => Some(Format::Obj),
            "step" => Some(Format::Step),
            "dwg" => Some(Format::Dwg),
            _ => None,
        }
    }
    /// What it is called in a reply.
    pub fn said(self) -> &'static str {
        match self {
            Format::Obj => "OBJ",
            Format::Step => "STEP",
            Format::Dwg => "DWG",
        }
    }
}

/// A unit of length a file may state or a person may say. Yards, decimetres and US survey feet a DWG file may state, and a person does
/// not say (call 327, point 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Unit {
    In,
    Ft,
    Mm,
    Cm,
    M,
    Yd,
    Dm,
    UsFt,
}

impl Unit {
    /// The unit a person names: in, ft, mm, cm or m, in any letter case; inch, inches, foot and feet besides (call 312, N6).
    pub fn from_word(word: &str) -> Option<Unit> {
        match word.trim().to_ascii_lowercase().as_str() {
            "in" | "inch" | "inches" => Some(Unit::In),
            "ft" | "foot" | "feet" => Some(Unit::Ft),
            "mm" => Some(Unit::Mm),
            "cm" => Some(Unit::Cm),
            "m" => Some(Unit::M),
            _ => None,
        }
    }
    /// How many inches one of it is: Autodesk's table, the figures the plan reader holds (`units_of` in `crates/plans/src/dxf.rs`; call
    /// 327, point 11: one figure for each unit both read).
    pub fn inches(self) -> f64 {
        match self {
            Unit::In => 1.0,
            Unit::Ft => 12.0,
            Unit::Mm => 1.0 / 25.4,
            Unit::Cm => 10.0 / 25.4,
            Unit::M => 1.0 / 0.0254,
            Unit::Yd => 36.0,
            Unit::Dm => 100.0 / 25.4,
            Unit::UsFt => 12.000024,
        }
    }
    /// As trades write it.
    pub fn short(self) -> &'static str {
        match self {
            Unit::In => "in",
            Unit::Ft => "ft",
            Unit::Mm => "mm",
            Unit::Cm => "cm",
            Unit::M => "m",
            Unit::Yd => "yd",
            Unit::Dm => "dm",
            Unit::UsFt => "US survey ft",
        }
    }
    /// In words.
    pub fn said(self) -> &'static str {
        match self {
            Unit::In => "inches",
            Unit::Ft => "feet",
            Unit::Mm => "millimetres",
            Unit::Cm => "centimetres",
            Unit::M => "metres",
            Unit::Yd => "yards",
            Unit::Dm => "decimetres",
            Unit::UsFt => "US survey feet",
        }
    }
}

/// What a reader found in a file.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Body {
    pub format: Format,
    /// The lowest and the highest point of the body along the file's x, y and z, in the file's own numbers.
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    /// The length unit the file states, where it states one this reads.
    pub unit: Option<Unit>,
    /// What the file says of its length unit where it is not one this reads, as a sentence that begins "the file": "states a length unit that is
    /// not read (kilometres)", "names two different length units (millimetres and metres)".
    pub unit_unread: Option<String>,
    pub triangles: usize,
    /// STEP: closed shells read, and the faces of them. OBJ: objects that have faces, and no faces.
    pub solids: usize,
    pub faces: usize,
    /// STEP: faces that could not be read, a face that points to nothing among them, or worked out. The extent of a body with any is not to be
    /// vouched for.
    pub unmeshed: usize,
    /// OBJ: points no face names, left out of the extent.
    pub unused: usize,
    /// OBJ: points that carry a fourth number alone, a weight for curves, that is not 1: the weight is not used (call 312, N5).
    #[serde(default)]
    pub weighted: usize,
    /// OBJ: lines that are not empty, not a comment and do not begin with a word OBJ has (call 314, T1); a body with any has no sizes.
    #[serde(default)]
    pub unread: usize,
    /// OBJ: the first of them, as a person is shown it: `line 4: "V 500 0 0"`. DWG: the things named and not read that could be part of the
    /// body, by count, as a person is told them: `1 solid`, `1 solid and 2 regions`.
    #[serde(default)]
    pub unread_first: Option<String>,
    /// DWG: what only a DWG says (call 320). For a DWG, `solids` is the bodies set in the model (a mesh, a block set that holds a mesh,
    /// and each group of 3D faces that share a corner: call 325), `faces` the 3D faces read, `unread` the things named and not read that could be part of the
    /// body (a body with any has no sizes), and `unread_first` those things as a person is told them ("1 solid").
    #[serde(default)]
    pub dwg: Option<Dwg>,
    /// OBJ: the directions (x, y, z) in which the file's points, read in double width, and the reader's own reading do not agree (call 335,
    /// ruling 2): that direction's size is not given.
    #[serde(default)]
    pub read_two_ways: [bool; 3],
}

/// What a DWG file says that the other two do not.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Dwg {
    /// The year it was saved in, in AutoCAD's own name for it: "AutoCAD 2000".
    pub saved_as: String,
    /// Meshes read.
    pub meshes: usize,
    /// Blocks set in the model that hold a body.
    pub blocks: usize,
    /// Sheets for printing that held something: left out.
    pub sheets: usize,
    /// What is not the thing and was left out of the sizes, by count, in the order it is said: "2 lines"; then what is no part of the thing
    /// (call 325): "1 face of no size", "2 points no face uses".
    pub left_out: Vec<String>,
    /// Meshes in a file of a year whose meshes are not vouched for (AutoCAD 2000 and before): a body with any has no sizes.
    pub old_meshes: usize,
    /// Bodies on layers that are off or frozen, and blocks set so: left out of the sizes, by count (call 322).
    #[serde(default)]
    pub hidden: Vec<String>,
    /// Xrefs that show, among the things not read (call 325): where they are all that is not read, the advice is to bind them.
    #[serde(default)]
    pub xrefs: usize,
    /// Bodies, and blocks, hidden in the CAD program by their own mark (not their layer): left out, by count (call 327, point 7).
    #[serde(default)]
    pub hidden_self: Vec<String>,
    /// Damaged parts of the file, among the things not read (call 327, point 10): where they are all that is not read, the advice is the
    /// damage's.
    #[serde(default)]
    pub damaged: usize,
}

impl Body {
    /// How far the body runs along each of the file's axes, in the file's own numbers.
    pub fn extent(&self) -> [f64; 3] {
        [self.hi[0] - self.lo[0], self.hi[1] - self.lo[1], self.hi[2] - self.lo[2]]
    }
}

/// The format a file is, from its ending and its first bytes: a DWG by its first bytes ("AC10" and two digits) under any ending and under
/// none (call 327, point 1), and a `.dwg` not written so is none; an OBJ by `.obj`, a STEP by `.step` or `.stp` or by the way it is written
/// (`ISO-10303-21;` first). `None`: neither. A STEP file of an IFC schema is a model of a building or a product, not a body: it is `None`
/// here and the model reader takes it.
pub fn format_of(path: &str, bytes: &[u8]) -> Option<Format> {
    let ending = Path::new(path).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    if written_as_dwg(bytes) {
        return Some(Format::Dwg);
    }
    if ending == "dwg" {
        return None;
    }
    if ending == "obj" {
        return Some(Format::Obj);
    }
    match step_schema(bytes) {
        Some(schema) if schema.to_ascii_uppercase().starts_with("IFC") => None,
        Some(_) => Some(Format::Step),
        None if matches!(ending.as_str(), "step" | "stp") && written_as_step(bytes) => Some(Format::Step),
        None => None,
    }
}

/// Whether the first bytes are those of a STEP file.
pub fn written_as_step(bytes: &[u8]) -> bool {
    let bytes = without_mark(bytes);
    let head = &bytes[..bytes.len().min(512)];
    String::from_utf8_lossy(head).trim_start().to_ascii_uppercase().starts_with("ISO-10303-21")
}

/// The schema a STEP file names in its header (`FILE_SCHEMA(('IFC4'))` gives `IFC4`); none where the file is not written as a STEP file or its
/// header names none.
pub fn step_schema(bytes: &[u8]) -> Option<String> {
    if !written_as_step(bytes) {
        return None;
    }
    let bytes = without_mark(bytes);
    // The header is at the front; it ends at ENDSEC.
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(8192)]).to_string();
    let upper = head.to_ascii_uppercase();
    let at = upper.find("FILE_SCHEMA")?;
    let rest = &head[at..];
    let open = rest.find('\'')?;
    let close = rest[open + 1..].find('\'')?;
    Some(rest[open + 1..open + 1 + close].trim().to_string())
}

/// Whether a file is OBJ in the way a reader looks first: it has a vertex line.
pub fn looks_like_obj(bytes: &[u8]) -> bool {
    let bytes = without_mark(bytes);
    let head = &bytes[..bytes.len().min(1 << 20)];
    String::from_utf8_lossy(head).lines().any(|l| {
        let l = l.trim_start();
        l.starts_with("v ") || l.starts_with("v\t")
    })
}

/// Read a body in this process: the reading itself, with no limit. A caller that has a person's file reads it with `read_apart`.
pub fn read_here(path: &Path, format: Format) -> Result<Body, String> {
    read_here_said(path, format, None)
}

/// Read a body in this process, with the unit the person said where the file states none: a STEP file's curves are then read to 0.1 mm in it.
pub fn read_here_said(path: &Path, format: Format, said: Option<Unit>) -> Result<Body, String> {
    match format {
        Format::Obj => obj::read(path),
        Format::Step => step::read(path, said),
        // A DWG's points are read as they lie; the unit said is the import's to use.
        Format::Dwg => dwg::read(path),
    }
}
