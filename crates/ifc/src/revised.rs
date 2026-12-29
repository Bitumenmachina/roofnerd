//! A model brought into the job it came from (DECISIONS.md call 533, contract 533F point 2): what the file has that the job has not,
//! thing by thing, and nothing in the job changed by saying it; and, as a step of its own, those changes made.
//!
//! The job is read the way the file is: it is written out as a model and the two models are read by the one reader, so what a model
//! cannot hold is no difference. A thing is the same thing in both where it has the same identifier (`write::guid`, made from the job
//! and the thing), or, in a model another program wrote that was brought in before, the same kind, name and level. A figure said is the
//! job's beside the file's. What cannot be read on either side is listed as not compared.

use super::*;
use buildos_world::editing::OpeningTo;
use buildos_world::view::figure2;
use std::fmt::Write as _;

/// Two lengths are one within a sixteenth of an inch, what a model rounded to the millimeter leaves.
const SAME_FT: f64 = 1.0 / 16.0 / 12.0;
/// Two areas are one within a tenth of a square foot.
const SAME_SF: f64 = 0.1;

/// One thing that is not in the job as it is in the file.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    /// The thing and its level: "south wall, first floor".
    pub what: String,
    path: Option<String>,
    id: Option<u64>,
    kind: &'static str,
    /// Each thing that differs of it, as it is said and as it is taken.
    parts: Vec<(String, Act)>,
}

impl Difference {
    /// What differs, the file's figure first and the job's after it.
    pub fn said(&self) -> String {
        self.parts.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join("; ")
    }
    fn is(&self, f: impl Fn(&Act) -> bool) -> bool {
        self.parts.iter().any(|p| f(&p.1))
    }
}

/// What taking a difference does to the thing.
#[derive(Clone, Debug, PartialEq)]
enum Act {
    Elevation(f64),
    Height(f64),
    Line([[f64; 2]; 2]),
    /// A door, a window or an opening: its middle on the plan.
    To([f64; 2]),
    Sill(f64),
    Size(f64, f64),
    Outline(Vec<[f64; 2]>),
    Shift(f64, f64),
    Gone,
    /// Not in the job: brought in as a thing of a model is.
    New,
    /// A new door or window in a wall the job has, by the wall's path.
    NewIn(String),
    /// Said and not made here, and why.
    Not(&'static str),
}

/// What a revised model has that the job it came from has not.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Revised {
    /// What the file says it is written in: IFC4, IFC2X3.
    pub schema: String,
    pub differs: Vec<Difference>,
    /// How many things are the same in both.
    pub same: usize,
    /// What was not compared, and why, a line each.
    pub not_compared: Vec<String>,
    /// Each door, window and opening that stands in a wall the file has on another line, and its middle on the plan in the file: it
    /// stays where the file has it when the wall's line is taken.
    stay: Vec<(String, [f64; 2])>,
    /// That lines of the file point at what it does not hold, said (call 543): what the job has and the file has not may be only that.
    pub cut: Option<String>,
}

impl Revised {
    /// What the two have differently, and what the job has not: what `take_revised` makes in the job, and what it says it does not.
    pub fn changes(&self) -> impl Iterator<Item = &Difference> {
        self.differs.iter().filter(|d| !d.is(|a| *a == Act::Gone))
    }
    /// What is in the job and not in the model. The model cannot say whether it was taken out of it or put in the job since, so it
    /// stays in the job unless it is asked for by a word of its own (the ruling on 533F).
    pub fn stays(&self) -> impl Iterator<Item = &Difference> {
        self.differs.iter().filter(|d| d.is(|a| *a == Act::Gone))
    }
    /// "3 things differ", "1 thing differs".
    pub fn count_said(&self) -> String {
        match self.changes().count() {
            0 => "nothing it has differs".to_string(),
            1 => "1 thing differs".to_string(),
            n => format!("{n} things differ"),
        }
    }
    /// Whether any of it is something `take_revised` makes in the job.
    pub fn to_take(&self) -> bool {
        self.changes().any(|d| d.is(|a| !matches!(a, Act::Not(_))))
    }
    /// Each thing that differs, a line each.
    pub fn lines(&self) -> Vec<String> {
        self.changes().map(|d| format!("{}: {}", d.what, d.said())).collect()
    }
    /// Each thing in the job and not in the model, a line each: its name and its level.
    pub fn stays_lines(&self) -> Vec<String> {
        self.stays().map(|d| if d.said().is_empty() { d.what.clone() } else { format!("{}: {}", d.what, d.said()) }).collect()
    }
    /// What there is to know in reading them.
    pub fn notes(&self) -> Vec<String> {
        let mut out = self.not_compared.clone();
        if self.stays().next().is_some() {
            out.push("the model cannot say whether what it has not was taken out of it or put in the job since it was written".to_string());
        }
        out
    }
    /// All of it in one line, for a window that says one message.
    pub fn said(&self) -> String {
        let cut = self.cut.as_ref().map(|c| format!("{c}. ")).unwrap_or_default();
        let mut out = format!("{cut}this model is of this job, revised: {}", self.count_said());
        for line in self.lines() {
            let _ = write!(out, ". {line}");
        }
        let stays = self.stays_lines();
        if !stays.is_empty() {
            let _ = write!(out, ". In the job and not in the model, and {}: {}", if stays.len() == 1 { "it stays" } else { "they stay" }, stays.join(". "));
        }
        out + ". Nothing in the job was changed"
    }
}

/// What taking a revised model's changes did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taken {
    pub taken: Vec<String>,
    /// Each difference left as it is in the job, and why.
    pub left: Vec<String>,
    /// Each thing in the job and not in the model that was left in the job.
    pub stayed: Vec<String>,
    /// Each such thing taken out of the job, where that was asked for: its name and level, and its path.
    pub out: Vec<(String, String)>,
}

/// A thing of one of the two models.
struct Thing {
    id: u64,
    guid: String,
    kind: &'static str,
    /// The file's own class for a kind this has no word of its own for.
    class: String,
    name: String,
    /// The number of its level in the file, its level's name, and where the level's floor is placed.
    level: Option<(u64, String, f64)>,
}

impl Thing {
    fn what(&self) -> String {
        let called = if self.name.is_empty() { self.kind_said() } else { self.name.clone() };
        match &self.level {
            Some((_, level, _)) if self.kind != "level" => format!("{called}, {level}"),
            _ => called,
        }
    }
    fn kind_said(&self) -> String {
        if self.kind.is_empty() { said(&self.class) } else { self.kind.to_string() }
    }
    fn floor(&self) -> f64 {
        self.level.as_ref().map_or(0.0, |l| l.2)
    }
}

/// One of the two models, read.
struct Side<'a> {
    r: Reader<'a>,
    k: f64,
    things: Vec<Thing>,
    /// The hole each door and window fills, and the wall or floor each hole is in.
    fills: HashMap<u64, u64>,
    hole_in: HashMap<u64, u64>,
    heights: HashMap<u64, f64>,
    lines: HashMap<u64, Result<Upright, String>>,
}

fn kind_of(class: &str, sort: &V) -> &'static str {
    match class.trim_end_matches("STANDARDCASE").trim_end_matches("ELEMENTEDCASE") {
        "IFCBUILDINGSTOREY" => "level",
        "IFCWALL" => "wall",
        "IFCDOOR" => "door",
        "IFCWINDOW" => "window",
        "IFCOPENINGELEMENT" => "opening",
        "IFCSLAB" if matches!(sort, V::Enum(s) if s == "ROOF") => "roof plane",
        "IFCSLAB" => "floor",
        "IFCROOF" => "roof",
        "IFCFOOTING" => "footing",
        "IFCSPACE" => "room",
        _ => "",
    }
}

/// The kinds a job is known to hold a model by.
const MAIN: [&str; 5] = ["wall", "door", "window", "opening", "floor"];

impl<'a> Side<'a> {
    fn of(file: &'a File) -> Side<'a> {
        let r = Reader { file };
        let k = length_unit(&r).1;
        let mut ids: Vec<u64> = file.entities.keys().copied().collect();
        ids.sort_unstable();
        let each = |class: &str| -> Vec<&'a Entity> { ids.iter().map(|id| &file.entities[id]).filter(|e| e.name == class).collect() };
        let pairs = |class: &str, one: usize, many: usize, of_many: bool| -> HashMap<u64, u64> {
            let mut out = HashMap::new();
            for rel in each(class) {
                let V::Ref(whole) = r.arg(rel, one) else { continue };
                let parts = r.arg(rel, many);
                for part in if of_many { Reader::list(parts) } else { std::slice::from_ref(parts) } {
                    if let V::Ref(part) = part {
                        out.entry(*part).or_insert(*whole);
                    }
                }
            }
            out
        };
        let fills = pairs("IFCRELFILLSELEMENT", 4, 5, false);
        let hole_in = pairs("IFCRELVOIDSELEMENT", 4, 5, false);
        let mut on = pairs("IFCRELCONTAINEDINSPATIALSTRUCTURE", 5, 4, true);
        for (part, whole) in pairs("IFCRELAGGREGATES", 4, 5, true) {
            on.entry(part).or_insert(whole);
        }
        let level = |id: u64| -> Option<(u64, String, f64)> {
            let e = file.entities.get(&id).filter(|e| e.name == "IFCBUILDINGSTOREY")?;
            Some((id, r.name(e), r.placed(r.arg(e, 5)).o[2] * k))
        };
        let filled: HashSet<u64> = fills.values().copied().collect();
        let mut things = Vec::new();
        for id in &ids {
            let e = &file.entities[id];
            let kind = kind_of(&e.name, r.arg(e, 8));
            let stands = on.get(id).copied();
            let host = hole_in.get(id).and_then(|w| on.get(w)).copied();
            match kind {
                "opening" if filled.contains(id) || !hole_in.contains_key(id) => continue,
                "" if stands.is_none() || matches!(e.name.as_str(), "IFCSITE" | "IFCBUILDING") => continue,
                _ => {}
            }
            let mut name = r.name(e);
            if kind == "room" {
                // Its name is its long one: the other is its number (call 538).
                let long = Reader::text(r.arg(e, 7)).unwrap_or("").trim();
                if !long.is_empty() {
                    name = long.to_string();
                }
            }
            let its = if kind == "level" { level(*id) } else { stands.or(host).and_then(level) };
            things.push(Thing { id: *id, guid: Reader::text(r.arg(e, 0)).unwrap_or("").to_string(), kind, class: e.name.clone(), name, level: its });
        }
        let heights = storey_heights(&r).into_iter().map(|(id, h)| (id, h * k)).collect();
        let lines = things.iter().filter(|t| t.kind == "wall" || t.kind == "footing").map(|t| (t.id, r.upright(&file.entities[&t.id], k))).collect();
        Side { r, k, things, fills, hole_in, heights, lines }
    }
    fn e(&self, id: u64) -> &'a Entity {
        &self.r.file.entities[&id]
    }
    /// The wall a door, a window or an opening is in.
    fn wall_of(&self, id: u64) -> Option<u64> {
        self.hole_in.get(self.fills.get(&id).unwrap_or(&id)).copied()
    }
    /// The line a wall or a strip footing is drawn on, in feet.
    fn line(&self, id: u64) -> Option<[[f64; 2]; 2]> {
        let u = self.lines.get(&id)?.as_ref().ok()?;
        Some([u.a, u.b].map(|p| [p[0] * self.k, p[1] * self.k]))
    }
    /// Every corner of a thing's body in space, in feet: of a body pushed straight, of a line alone, or of flat faces.
    fn corners(&self, id: u64) -> Option<Vec<P3>> {
        let (r, e) = (&self.r, self.e(id));
        let placed = r.placed(r.arg(e, 5));
        let points: Vec<P3> = if let Some(corners) = r.body_corners(e) {
            corners
        } else if let Some((a, b)) = r.line_only(e) {
            vec![a, b]
        } else {
            let (_, shape) = r.get(r.arg(e, 6))?;
            let faces = Reader::list(r.arg(shape, 2)).iter().filter_map(|rep| r.get(rep)).flat_map(|(_, rep)| Reader::list(r.arg(rep, 3))).filter_map(|i| r.get(i)).find(|(_, f)| f.name == "IFCPOLYGONALFACESET")?.1;
            let list = r.get(r.arg(faces, 0))?.1;
            Reader::list(r.arg(list, 0)).iter().map(|c| Reader::list(c).iter().filter_map(Reader::number).collect::<Vec<_>>()).filter(|c| c.len() == 3).map(|c| placed.place([c[0], c[1], c[2]])).collect()
        };
        (!points.is_empty()).then(|| points.iter().map(|p| p.map(|x| x * self.k)).collect())
    }
    /// The least and the greatest of each coordinate.
    fn extent(&self, id: u64) -> Option<(P3, P3)> {
        Some(self.corners(id)?.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| (std::array::from_fn(|i| lo[i].min(p[i])), std::array::from_fn(|i| hi[i].max(p[i])))))
    }
    /// How long a thing's body is along a way on the plan.
    fn body_along(&self, id: u64, line: [[f64; 2]; 2]) -> Option<f64> {
        let (dx, dy) = (line[1][0] - line[0][0], line[1][1] - line[0][1]);
        let long = dx.hypot(dy);
        let (lo, hi) = self.corners(id)?.iter().map(|p| (p[0] * dx + p[1] * dy) / long).fold((f64::MAX, f64::MIN), |(lo, hi), s| (lo.min(s), hi.max(s)));
        (long > 1.0e-9).then_some(hi - lo)
    }
    /// A floor's or a room's outline and the outline of each opening drawn in it, on the plan and in feet; how high its top is and how
    /// thick it is.
    fn flat(&self, id: u64) -> Option<(Vec<Vec<[f64; 2]>>, f64, f64)> {
        let (r, e, k) = (&self.r, self.e(id), self.k);
        let (rings, frame, way, depth) = match r.pushed(e) {
            Some(body) => {
                let ring = match &body.profile {
                    Profile::Outline(points) => points.clone(),
                    Profile::Rect { x, y, at, along } => rect_corners(*x, *y, *at, *along),
                    Profile::Circle { .. } => return None,
                };
                (vec![ring], body.frame, body.way, body.depth)
            }
            // An outline with openings in it, which is not brought in as a floor yet and is read here to be compared.
            None => {
                let (_, shape) = r.get(r.arg(e, 6))?;
                let solid = Reader::list(r.arg(shape, 2)).iter().filter_map(|rep| r.get(rep)).flat_map(|(_, rep)| Reader::list(r.arg(rep, 3))).filter_map(|i| r.get(i)).find(|(_, s)| s.name == "IFCEXTRUDEDAREASOLID")?.1;
                let area = r.get(r.arg(solid, 0)).filter(|(_, a)| a.name == "IFCARBITRARYPROFILEDEFWITHVOIDS")?.1;
                let ring = |v: &V| -> Option<Vec<[f64; 2]>> {
                    let (_, curve) = r.get(v)?;
                    let mut points: Vec<[f64; 2]> = match curve.name.as_str() {
                        "IFCPOLYLINE" => Reader::list(r.arg(curve, 0)).iter().map(|p| r.triple(p).map(|p| [p[0], p[1]])).collect::<Option<_>>()?,
                        "IFCINDEXEDPOLYCURVE" => r.indexed(curve).ok()?,
                        _ => return None,
                    };
                    if points.len() > 1 && points.first() == points.last() {
                        points.pop();
                    }
                    Some(points)
                };
                let rings = std::iter::once(r.arg(area, 2)).chain(Reader::list(r.arg(area, 3))).map(ring).collect::<Option<Vec<_>>>()?;
                (rings, r.axes(r.arg(solid, 1)), r.triple(r.arg(solid, 2)).and_then(unit)?, Reader::number(r.arg(solid, 3))?)
            }
        };
        let frame = r.placed(r.arg(e, 5)).then(&frame);
        let up = frame.turn(way);
        if up[2].abs() < UPRIGHT || frame.z[2].abs() < UPRIGHT {
            return None;
        }
        let rings = rings.iter().map(|ring| ring.iter().map(|p| frame.place([p[0], p[1], 0.0])).map(|p| [p[0] * k, p[1] * k]).collect()).collect();
        Some((rings, (if up[2] > 0.0 { frame.o[2] + depth } else { frame.o[2] }) * k, depth * k))
    }
    /// A door's, a window's or an opening's middle on the plan, how wide and how high it is, and its sill over the foot of its wall.
    fn hole(&self, id: u64) -> Option<([f64; 2], f64, f64, f64)> {
        let (r, e, k) = (&self.r, self.e(id), self.k);
        let wall = self.lines.get(&self.wall_of(id)?)?.as_ref().ok()?;
        if e.name.starts_with("IFCOPENING") {
            let Hole::Takes(_, Some([from, to, foot, head])) = r.hole(e, wall) else { return None };
            let mid = (from + to) / 2.0;
            return Some(([(wall.a[0] + wall.way[0] * mid) * k, (wall.a[1] + wall.way[1] * mid) * k], (to - from) * k, (head - foot) * k, foot * k));
        }
        let at = self.stands(id)?;
        Some(([(wall.a[0] + wall.way[0] * at.along) * k, (wall.a[1] + wall.way[1] * at.along) * k], at.wide * k, at.high * k, at.foot * k))
    }
    /// Where a door or a window stands in its wall, by its body.
    fn stands(&self, id: u64) -> Option<Stands> {
        let wall = self.lines.get(&self.wall_of(id)?)?.as_ref().ok()?;
        self.r.stands(self.e(id), self.fills.get(&id).map(|hole| self.e(*hole)), wall, self.k)
    }
}

fn ft(x: f64) -> String {
    units::length_said(x + 0.0)
}

fn sf(x: f64) -> String {
    format!("{} SF", figure2(x))
}

fn point(p: [f64; 2]) -> String {
    format!("({}, {})", ft(p[0]), ft(p[1]))
}

fn apart(p: [f64; 2], q: [f64; 2]) -> f64 {
    (p[0] - q[0]).hypot(p[1] - q[1])
}

/// The corners an outline turns at.
fn corners_of(ring: &[[f64; 2]]) -> Vec<[f64; 2]> {
    turns(ring, SAME_FT)
}

fn one_ring(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    let (a, b) = (corners_of(a), corners_of(b));
    let near = |p: &[f64; 2], r: &[[f64; 2]]| r.iter().any(|q| apart(*p, *q) <= SAME_FT);
    a.iter().all(|p| near(p, &b)) && b.iter().all(|p| near(p, &a))
}

/// "40 ft 6 in by 28 ft 6 in" of a rectangle square to the plan, and "7 corners" of any other outline.
fn size_said(ring: &[[f64; 2]]) -> String {
    let corners = corners_of(ring);
    let (lo, hi) = corners.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    let (w, d) = (hi[0] - lo[0], hi[1] - lo[1]);
    if corners.len() == 4 && (area_in(&corners).abs() - w * d).abs() < SAME_SF { format!("{} by {}", ft(w), ft(d)) } else { format!("{} corners", corners.len()) }
}

/// What differs of one thing, as it is said and as it is taken.
#[derive(Default)]
struct Differs {
    parts: Vec<(String, Act)>,
}

impl Differs {
    fn add(&mut self, said: String, act: Act) {
        self.parts.push((said, act));
    }
    fn length(&mut self, what: &str, theirs: f64, ours: f64, act: Act) {
        if (theirs - ours).abs() > SAME_FT {
            self.add(format!("{}{what} where the job has {}", ft(theirs), ft(ours)), act);
        }
    }
}

const BY_TYPE: &str = "its type gives that, and other things may be of the type: change its type";
const BY_HAND: &str = "change it by hand";
const BY_WALLS: &str = "a room follows its walls";

/// What differs between a thing of the job (`a`) and the same thing of the file (`b`). An error is why the two were not compared.
fn compare(mine: &Side, a: &Thing, file: &Side, b: &Thing, by_id: bool) -> Result<Differs, String> {
    let mut d = Differs::default();
    if by_id && a.name != b.name && !b.name.is_empty() {
        d.add(format!("called \"{}\" where the job has \"{}\"", b.name, a.name), Act::Not("a name is changed by hand"));
    }
    if a.kind != b.kind {
        d.add(format!("a {} where the job has a {}", b.kind_said(), a.kind_said()), Act::Not(BY_HAND));
        return Ok(d);
    }
    if a.kind != "level" {
        if let (Some(la), Some(lb)) = (&a.level, &b.level) {
            if (la.2 - lb.2).abs() > SAME_FT && la.1 != lb.1 {
                d.add(format!("on {} where the job has it on {}", lb.1, la.1), Act::Not(BY_HAND));
            }
        }
    }
    match a.kind {
        "level" => {
            let at = |s: &Side, t: &Thing| Reader::number(s.r.arg(s.e(t.id), 9)).map(|z| z * s.k).unwrap_or(t.floor());
            let (ours, theirs) = (at(mine, a), at(file, b));
            if (theirs - ours).abs() > SAME_FT {
                d.add(format!("its floor at {} where the job has {}", ft(theirs), ft(ours)), Act::Elevation(theirs));
            }
            if let (Some(ours), Some(theirs)) = (mine.heights.get(&a.id), file.heights.get(&b.id)) {
                d.length(" high", *theirs, *ours, Act::Height(*theirs));
            }
        }
        "wall" => {
            let (ua, ub) = (mine.lines[&a.id].as_ref().map_err(String::clone)?, file.lines[&b.id].as_ref().map_err(String::clone)?);
            let ([a0, a1], [mut b0, mut b1]) = (mine.line(a.id).ok_or("its line is not read")?, file.line(b.id).ok_or("its line is not read")?);
            if apart(a0, b1) + apart(a1, b0) < apart(a0, b0) + apart(a1, b1) {
                std::mem::swap(&mut b0, &mut b1);
            }
            on_line(&mut d, [a0, a1], [b0, b1], "");
            // A body changed and its line left as it was: a program that does not keep the two together.
            if by_id && d.parts.iter().all(|x| !matches!(x.1, Act::Line(_))) {
                if let (Some(ours), Some(theirs)) = (mine.body_along(a.id, [a0, a1]), file.body_along(b.id, [a0, a1])) {
                    if (ours - theirs).abs() > SAME_FT {
                        d.add(format!("its body is {} long where the job writes it {}, on a line of the same length", ft(theirs), ft(ours)), Act::Not("the model gives the wall two lengths: ask which is meant"));
                    }
                }
            }
            let (ka, kb) = (mine.k, file.k);
            d.length(" high", ub.depth * kb, ua.depth * ka, Act::Height(ub.depth * kb));
            d.length(" thick", ub.thickness * kb, ua.thickness * ka, Act::Not(BY_TYPE));
            d.length(" over its level's floor", ub.base * kb - b.floor(), ua.base * ka - a.floor(), Act::Not(BY_HAND));
        }
        "door" | "window" | "opening" => {
            let (ours, theirs) = (mine.hole(a.id).ok_or("its size and place are not read")?, file.hole(b.id).ok_or("its size and place are not read, or it is in no wall that is")?);
            if (ours.1 - theirs.1).abs() > SAME_FT || (ours.2 - theirs.2).abs() > SAME_FT {
                d.add(format!("{} by {} where the job has {} by {}", ft(theirs.1), ft(theirs.2), ft(ours.1), ft(ours.2)), Act::Size(theirs.1, theirs.2));
            }
            // A body of one size, and another said of it and cut for it (its width said twice, as a wall's length is above).
            if let Some([wide, high]) = file.stands(b.id).filter(|_| by_id && b.kind != "opening").and_then(|s| s.body) {
                d.add(format!("its body is {} by {}, and it is said to be {} by {}", ft(wide * file.k), ft(high * file.k), ft(theirs.1), ft(theirs.2)), Act::Not("the model gives it two sizes: ask which is meant"));
            }
            // Moved where it is neither at the same place nor as far from the same end of its wall: a wall that moved took it along.
            // (Which end of the file's line is which of the job's is told by where they are: a line may be drawn either way.)
            let (shift, line) = (apart(ours.0, theirs.0), |s: &Side, id: u64| s.wall_of(id).and_then(|w| s.line(w)));
            let kept = match (line(mine, a.id), line(file, b.id)) {
                (Some([a0, a1]), Some([mut b0, mut b1])) => {
                    if apart(a0, b1) + apart(a1, b0) < apart(a0, b0) + apart(a1, b1) {
                        std::mem::swap(&mut b0, &mut b1);
                    }
                    [(a0, b0), (a1, b1)].iter().any(|(x, y)| (apart(*x, ours.0) - apart(*y, theirs.0)).abs() <= SAME_FT)
                }
                _ => false,
            };
            if shift > SAME_FT && !kept {
                d.add(format!("moved {}", ed::way_said(theirs.0[0] - ours.0[0], theirs.0[1] - ours.0[1])), Act::To(theirs.0));
            }
            d.length(" over the floor at its foot", theirs.3, ours.3, Act::Sill(theirs.3));
        }
        "floor" | "room" => {
            let ((ra, ta, da), (rb, tb, db)) = (mine.flat(a.id).ok_or("its outline is not read")?, file.flat(b.id).ok_or("its outline is not read: it is round, a mesh or not level")?);
            let net = |rings: &[Vec<[f64; 2]>]| area_in(&rings[0]).abs() - rings[1..].iter().map(|r| area_in(r).abs()).sum::<f64>();
            let (ours, theirs) = (net(&ra), net(&rb));
            let one = ra.len() == rb.len() && one_ring(&ra[0], &rb[0]) && ra[1..].iter().all(|r| rb[1..].iter().any(|q| one_ring(r, q)));
            if !one {
                let mut words = if (theirs - ours).abs() > 0.005 { vec![format!("{} {}, {} where the job has {}", sf((theirs - ours).abs()), if theirs < ours { "less" } else { "more" }, sf(theirs), sf(ours))] } else { vec![format!("another outline of the same {}", sf(ours))] };
                let (x, y) = (size_said(&ra[0]), size_said(&rb[0]));
                if x != y {
                    words.push(format!("{y} where the job has {x}"));
                }
                if ra.len() != rb.len() {
                    words.push(format!("{} where the job has {}", so_many(rb.len() - 1, "opening"), so_many(ra.len() - 1, "opening")));
                }
                let act = if a.kind == "room" { Act::Not(BY_WALLS) } else if rb.len() > 1 { Act::Not("a floor with an opening in it is drawn by hand") } else { Act::Outline(rb[0].clone()) };
                d.add(words.join("; "), act);
            }
            // Its number, which a file sent before call 538 has not.
            if a.kind == "room" && by_id {
                let number = |s: &Side, t: &Thing| Some(s.r.name(s.e(t.id))).filter(|n| !n.is_empty() && *n != t.name);
                if let Some(theirs) = number(file, b) {
                    let ours = number(mine, a);
                    if ours.as_ref() != Some(&theirs) {
                        d.add(format!("numbered {theirs} where the job has {}", ours.as_deref().unwrap_or("no number")), Act::Not("a room's number is changed by hand"));
                    }
                }
            }
            // (A room's height is its level's, said there.)
            if a.kind == "floor" {
                d.length(" thick", db, da, Act::Not(BY_TYPE));
                d.length(" from its level to its top", tb - b.floor(), ta - a.floor(), Act::Not(BY_HAND));
                let cut = |s: &Side, id: u64| s.hole_in.values().filter(|h| **h == id).count();
                if cut(mine, a.id) != cut(file, b.id) {
                    d.add(format!("{} cut in it where the job has {}", so_many(cut(file, b.id), "opening"), cut(mine, a.id)), Act::Not("a floor with an opening in it is drawn by hand"));
                }
                let on_grade = |s: &Side, id: u64| matches!(s.r.arg(s.e(id), 8), V::Enum(x) if x == "BASESLAB");
                // (Another program's word for it was weighed when the model was brought in, and the job's is the job's own.)
                if by_id && on_grade(mine, a.id) != on_grade(file, b.id) {
                    let word = |yes: bool| if yes { "a slab on grade" } else { "a floor over a space" };
                    d.add(format!("{} where the job has {}", word(on_grade(file, b.id)), word(on_grade(mine, a.id))), Act::Not(BY_TYPE));
                }
            }
        }
        // A roof is its planes, each compared.
        "roof" => {}
        _ => {
            let place = |s: &Side, t: &Thing| s.extent(t.id).or_else(|| matches!(s.r.arg(s.e(t.id), 6), V::Null).then(|| s.r.placed(s.r.arg(s.e(t.id), 5)).o.map(|x| x * s.k)).map(|o| (o, o)));
            let (Some((al, ah)), Some((bl, bh))) = (place(mine, a), place(file, b)) else { return Err("its shape is not read".to_string()) };
            let (sa, sb): (P3, P3) = (std::array::from_fn(|i| ah[i] - al[i]), std::array::from_fn(|i| bh[i] - bl[i]));
            if (0..3).any(|i| (sa[i] - sb[i]).abs() > SAME_FT) {
                let size = |s: P3| format!("{} by {} by {} high", ft(s[0]), ft(s[1]), ft(s[2]));
                d.add(format!("{} where the job has {}", size(sb), size(sa)), Act::Not(BY_HAND));
            } else {
                let by: P3 = std::array::from_fn(|i| (bl[i] + bh[i] - al[i] - ah[i]) / 2.0);
                let up = by[2] - b.floor() + a.floor();
                if by[0].hypot(by[1]) > SAME_FT {
                    d.add(format!("moved {}", ed::way_said(tidy(by[0]), tidy(by[1]))), Act::Shift(by[0], by[1]));
                }
                if up.abs() > SAME_FT {
                    d.add(format!("{} {}", ft(up.abs()), if up > 0.0 { "higher" } else { "lower" }), Act::Not(BY_HAND));
                }
            }
        }
    }
    Ok(d)
}

fn so_many(n: usize, what: &str) -> String {
    buildos_world::view::so_many(n, what)
}

/// What differs of a line: how much longer or shorter, or where its ends are.
fn on_line(d: &mut Differs, [a0, a1]: [[f64; 2]; 2], [b0, b1]: [[f64; 2]; 2], what: &str) {
    if apart(a0, b0) <= SAME_FT && apart(a1, b1) <= SAME_FT {
        return;
    }
    let (ours, theirs) = (apart(a0, a1), apart(b0, b1));
    let act = Act::Line([b0, b1]);
    let along = |p: [f64; 2]| ((p[0] - a0[0]) * (a1[1] - a0[1]) - (p[1] - a0[1]) * (a1[0] - a0[0])).abs() / ours.max(1.0e-9) <= SAME_FT;
    let one_end = apart(a0, b0) <= SAME_FT || apart(a1, b1) <= SAME_FT;
    if (ours - theirs).abs() > SAME_FT {
        let ends = if one_end && along(b0) && along(b1) { String::new() } else { format!("; from {} to {} where the job has {} to {}", point(b0), point(b1), point(a0), point(a1)) };
        d.add(format!("{} {}{what}, {} where the job has {}{ends}", ft((theirs - ours).abs()), if theirs > ours { "longer" } else { "shorter" }, ft(theirs), ft(ours)), act);
    } else if (0..2).all(|i| ((b0[i] - a0[i]) - (b1[i] - a1[i])).abs() <= SAME_FT) {
        d.add(format!("moved {}", ed::way_said(tidy(b0[0] - a0[0]), tidy(b0[1] - a0[1]))), act);
    } else {
        d.add(format!("from {} to {} where the job has {} to {}", point(b0), point(b1), point(a0), point(a1)), act);
    }
}

/// How a thing the job has not is said: what it is and its size.
fn new_said(file: &Side, t: &Thing) -> String {
    let size = match t.kind {
        "wall" => file.line(t.id).map(|l| format!("{} long", ft(apart(l[0], l[1])))),
        "door" | "window" | "opening" => file.hole(t.id).map(|h| format!("{} by {}", ft(h.1), ft(h.2))),
        "floor" | "room" => file.flat(t.id).map(|(r, ..)| sf(area_in(&r[0]).abs() - r[1..].iter().map(|r| area_in(r).abs()).sum::<f64>())),
        _ => file.extent(t.id).map(|(lo, hi)| format!("{} by {} by {} high", ft(hi[0] - lo[0]), ft(hi[1] - lo[1]), ft(hi[2] - lo[2]))),
    };
    format!("not in the job: a {}{}", t.kind_said(), size.map(|s| format!(", {s}")).unwrap_or_default())
}

/// The model a thing was brought in from, as the source of its value says it ("rev A: house.ifc"), where it was.
fn brought_from(job: &mut Job, path: &str) -> Option<String> {
    let e = job.find(path)?;
    let source = [
        job.world.get::<Wall>(e).map(|w| &w.line.source),
        job.world.get::<Floor>(e).map(|f| &f.boundary.source),
        job.world.get::<buildos_world::Opening>(e).map(|o| &o.offset.source),
        job.world.get::<Room>(e).map(|r| &r.point.source),
        job.world.get::<building::Level>(e).map(|l| &l.elevation.source),
    ]
    .into_iter()
    .flatten()
    .next()?;
    source.contains(" in the file").then(|| source.rsplit_once(", ").map_or(source.as_str(), |(head, _)| head)).map(|head| head.split(", \"").next().unwrap_or(head).to_string())
}

/// A model read against the job, where the job already holds what it describes: None where it does not, and the model is one to bring
/// in. Nothing in the job is changed.
pub fn revised(job: &mut Job, bytes: &[u8]) -> Result<Option<Revised>, String> {
    let file = step::parse(bytes).map_err(|why| format!("it is not an IFC file this can read ({why})"))?;
    if !file.schema.starts_with("IFC") {
        return Ok(None);
    }
    read(job, &file)
}

pub(super) fn read(job: &mut Job, theirs: &File) -> Result<Option<Revised>, String> {
    let title = write::job_title(job);
    let nodes: Vec<(String, String)> = {
        let mut q = job.world.query::<(&buildos_world::Node, &Kind)>();
        q.iter(&job.world).filter(|(_, k)| !matches!(k, Kind::Job | Kind::Type | Kind::Material | Kind::Condition)).map(|(n, _)| (n.path.clone(), n.name.clone())).collect()
    };
    let path_of: HashMap<String, (String, String)> = nodes.iter().map(|(p, n)| (write::guid(&title, p), (p.clone(), n.clone()))).collect();
    let theirs_side = Side::of(theirs);
    let main: Vec<&Thing> = theirs_side.things.iter().filter(|t| MAIN.contains(&t.kind)).collect();
    if main.is_empty() {
        return Ok(None);
    }
    // By identifier, and by name too: two jobs of one title number their things alike.
    let by_id = main.iter().filter(|t| path_of.get(&t.guid).is_some_and(|(_, name)| *name == t.name)).count() * 2 >= main.len();
    let brought: HashMap<String, String> = if by_id { HashMap::new() } else { nodes.iter().filter_map(|(p, _)| brought_from(job, p).map(|f| (p.clone(), f))).collect() };
    if !by_id && brought.is_empty() {
        return Ok(None);
    }
    let text = write::export(job, "the job", "2000-01-01T00:00:00")?.text;
    let ours = step::parse(text.as_bytes()).map_err(|why| format!("the job could not be read as a model ({why})"))?;
    let mine = Side::of(&ours);
    let path_in = |t: &Thing| path_of.get(&t.guid).map(|(p, _)| p.clone());
    // Which thing of the file each thing of the job is.
    let key = |t: &Thing| (t.kind, t.name.clone(), t.level.as_ref().filter(|_| t.kind != "level").map(|l| (l.2 * 8.0).round() as i64));
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    if by_id {
        let at: HashMap<&str, usize> = theirs_side.things.iter().enumerate().map(|(i, t)| (t.guid.as_str(), i)).collect();
        pairs.extend(mine.things.iter().enumerate().filter_map(|(i, t)| at.get(t.guid.as_str()).map(|j| (i, *j))));
    } else {
        let once = |side: &Side| -> HashMap<_, Option<usize>> {
            let mut all = HashMap::new();
            for (i, t) in side.things.iter().enumerate().filter(|(_, t)| !t.name.is_empty()) {
                all.entry(key(t)).and_modify(|x| *x = None).or_insert(Some(i));
            }
            all
        };
        let there = once(&theirs_side);
        for (k, i) in once(&mine) {
            if let (Some(i), Some(Some(j))) = (i, there.get(&k)) {
                if path_in(&mine.things[i]).is_some_and(|p| brought.contains_key(&p)) {
                    pairs.push((i, *j));
                }
            }
        }
        // It is that model again where most of its walls, floors, doors and windows are ones brought in before, by name.
        if pairs.iter().filter(|(_, j)| MAIN.contains(&theirs_side.things[*j].kind)).count() * 2 < main.len() {
            return Ok(None);
        }
    }
    let mut mine_done: HashSet<usize> = pairs.iter().map(|p| p.0).collect();
    let mut theirs_done: HashSet<usize> = pairs.iter().map(|p| p.1).collect();
    // A level of another program's model at the height of one the job has came in as that one, whatever the job calls it.
    if !by_id {
        let floors: Vec<f64> = mine.things.iter().filter(|t| t.kind == "level").map(Thing::floor).collect();
        theirs_done.extend(theirs_side.things.iter().enumerate().filter(|(_, t)| t.kind == "level" && floors.iter().any(|z| (z - t.floor()).abs() <= SAME_HEIGHT_FT)).map(|(j, _)| j));
    }
    // What is left on both sides and stands in one place is one thing, whatever it is called now.
    for (i, a) in mine.things.iter().enumerate() {
        if mine_done.contains(&i) || !MAIN.contains(&a.kind) {
            continue;
        }
        let near = |x: P3, y: P3| (0..3).all(|n| (x[n] - y[n]).abs() <= SAME_FT);
        let spot = |s: &Side, t: &Thing| s.extent(t.id);
        let Some(here) = spot(&mine, a) else { continue };
        let found = theirs_side.things.iter().enumerate().find(|(j, b)| !theirs_done.contains(j) && b.kind == a.kind && spot(&theirs_side, b).is_some_and(|there| near(here.0, there.0) && near(here.1, there.1)));
        if let Some((j, _)) = found {
            pairs.push((i, j));
            mine_done.insert(i);
            theirs_done.insert(j);
        }
    }
    pairs.sort_unstable();
    let mut out = Revised { schema: theirs.schema.clone(), cut: cut::cut_said(theirs), ..Revised::default() };
    let mut unread: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut moved_walls: HashSet<u64> = HashSet::new();
    let compared = |t: &Thing| by_id || matches!(t.kind, "level" | "wall" | "door" | "window" | "opening" | "floor");
    for (i, j) in &pairs {
        let (a, b) = (&mine.things[*i], &theirs_side.things[*j]);
        if !compared(a) {
            continue;
        }
        match compare(&mine, a, &theirs_side, b, by_id) {
            Ok(d) if d.parts.is_empty() => out.same += 1,
            Ok(d) => {
                if d.parts.iter().any(|x| matches!(x.1, Act::Line(_))) {
                    moved_walls.insert(b.id);
                }
                out.differs.push(Difference { what: a.what(), path: path_in(a), id: Some(b.id), kind: a.kind, parts: d.parts });
            }
            Err(why) => *unread.entry((a.kind_said(), why)).or_insert(0) += 1,
        }
    }
    for (i, j) in &pairs {
        let (a, b) = (&mine.things[*i], &theirs_side.things[*j]);
        if theirs_side.wall_of(b.id).is_some_and(|w| moved_walls.contains(&w)) {
            if let (Some(path), Some(hole)) = (path_in(a), theirs_side.hole(b.id)) {
                out.stay.push((path, hole.0));
            }
        }
    }
    // What the file has not, and what the job has not. A thing of the job another model or a person put in is not this file's to have.
    let tag: Option<String> = {
        let mut n: BTreeMap<&String, usize> = BTreeMap::new();
        pairs.iter().filter_map(|(i, _)| path_in(&mine.things[*i])).filter_map(|p| brought.get(&p)).for_each(|t| *n.entry(t).or_insert(0) += 1);
        n.into_iter().max_by_key(|x| x.1).map(|x| x.0.clone())
    };
    for (_, a) in mine.things.iter().enumerate().filter(|(i, a)| !mine_done.contains(i) && compared(a)) {
        let path = path_in(a);
        if !by_id && path.as_ref().and_then(|p| brought.get(p)) != tag.as_ref() {
            continue;
        }
        let open = path.as_ref().is_some_and(|p| matches!(a.kind, "door" | "window") && theirs_side.things.iter().any(|t| t.kind == "opening" && t.guid == write::guid(&title, &format!("{p} hole"))));
        out.differs.push(Difference { what: a.what(), path, id: None, kind: a.kind, parts: vec![(if open { "its opening is still in the wall in the model".to_string() } else { String::new() }, Act::Gone)] });
    }
    let path_of_wall: HashMap<u64, String> = pairs.iter().filter(|(_, j)| theirs_side.things[*j].kind == "wall").filter_map(|(i, j)| Some((theirs_side.things[*j].id, path_in(&mine.things[*i])?))).collect();
    let holes_of_ours: HashSet<String> = nodes.iter().map(|(p, _)| write::guid(&title, &format!("{p} hole"))).collect();
    for b in theirs_side.things.iter().enumerate().filter(|(j, b)| !theirs_done.contains(j) && compared(b) && !(b.kind == "opening" && holes_of_ours.contains(&b.guid))).map(|(_, b)| b) {
        let act = match theirs_side.wall_of(b.id).and_then(|w| path_of_wall.get(&w)) {
            Some(wall) => Act::NewIn(wall.clone()),
            None => Act::New,
        };
        out.differs.push(Difference { what: b.what(), path: None, id: Some(b.id), kind: b.kind, parts: vec![(new_said(&theirs_side, b), act)] });
    }
    out.not_compared = unread.into_iter().map(|((what, why), n)| format!("not compared: {}, {why}", so_many(n, &what))).collect();
    let others = theirs_side.things.iter().filter(|t| !compared(t)).count();
    if others > 0 {
        out.not_compared.push(format!("not compared: {}, in a model another program wrote: only its levels, walls, doors, windows, openings and floors are", so_many(others, "other thing")));
    }
    out.not_compared.push("not compared: the names of types, what each is built of, the notes on a thing, the systems and what is joined to what".to_string());
    Ok(Some(out))
}

/// The changes a revised model has, made in the job (`revised` says them): each Assumed, with the file as its source, all of a change
/// or none of it. What is not made is listed with why. A priced line follows its thing as it does after any change.
pub fn take_revised(job: &mut Job, bytes: &[u8], name: &str, how: Entered, take_out: bool) -> Result<Taken, String> {
    let file = step::parse(bytes).map_err(|why| format!("it is not an IFC file this can read ({why})"))?;
    if how.source.trim().is_empty() {
        return Err("say where the model came from".into());
    }
    let rev = read(job, &file)?.ok_or("the job does not hold what this model describes, so there are no changes of it to take: bring it in as a model")?;
    let names: HashMap<String, String> = {
        let mut q = job.world.query::<&buildos_world::Node>();
        q.iter(&job.world).map(|n| (n.path.clone(), n.name.clone())).collect()
    };
    let mut out = Taken { stayed: if take_out { Vec::new() } else { rev.stays_lines() }, ..Taken::default() };
    let mut went: Vec<(String, String)> = Vec::new();
    let mut done = |d: &Difference, said: &str, did: Result<(), String>| match did {
        Ok(()) => out.taken.push(format!("{}: {said}", d.what)),
        Err(mut why) => {
            let mut paths: Vec<&String> = names.keys().filter(|p| why.contains(p.as_str())).collect();
            paths.sort_by_key(|p| std::cmp::Reverse(p.len()));
            for p in paths {
                why = why.replace(p.as_str(), &names[p]);
            }
            out.left.push(format!("{}: {said}: {why}", d.what));
        }
    };
    let r = Reader { file: &file };
    let source_of = |id: Option<u64>| -> String {
        let Some((id, e)) = id.and_then(|id| Some((id, file.entities.get(&id)?))) else { return format!("{}: {name}", how.source) };
        let called = r.name(e);
        format!("{}: {name}, {}{} #{id} in the file", how.source, if called.is_empty() { String::new() } else { format!("\"{called}\", ") }, said(&e.name))
    };
    // The walls' lines together, for one side of a house moved is three walls changed; one by one where together they are refused.
    let lines: Vec<(&Difference, &String, [[f64; 2]; 2])> = rev.differs.iter().flat_map(|d| d.parts.iter().filter_map(move |(said, act)| if let Act::Line(l) = act { Some((d, said, *l)) } else { None })).collect();
    let set_line = |job: &mut Job, d: &Difference, l: [[f64; 2]; 2]| -> Result<(), String> {
        let path = d.path.as_deref().ok_or("it is not in the job")?;
        let mut wall = job.find(path).and_then(|e| job.world.get::<Wall>(e)).cloned().ok_or("it has no line")?;
        wall.line = Val { value: Some(l.map(|p| p.map(tidy))), unit: "ft".into(), status: Status::Assumed, source: source_of(d.id) };
        job.put(path, wall)
    };
    // A door or a window the model has not stays where it stood on the plan too, where its wall's line now starts elsewhere.
    let stood: Vec<(String, [f64; 2])> = rev.stays().filter(|d| matches!(d.kind, "door" | "window" | "opening")).filter_map(|d| d.path.clone()).filter_map(|p| middle_of(job, &p).map(|at| (p, at))).collect();
    let stay = |job: &mut Job| -> Result<(), String> {
        for (path, was) in &stood {
            let Some((at, there)) = middle_of(job, path).zip(on_its_wall(job, path, *was)) else { continue };
            if apart(at, there) > SAME_FT {
                ed::move_opening(job, path, &OpeningTo::Point { wall: None, point: there }, Entered { status: Status::Assumed, source: &source_of(None) })?;
            }
        }
        for (path, to) in &rev.stay {
            let off = middle_of(job, path).is_none_or(|at| apart(at, *to) > SAME_FT);
            if off && job.find(path).is_some() {
                ed::move_opening(job, path, &OpeningTo::Point { wall: None, point: *to }, Entered { status: Status::Assumed, source: &source_of(None) })?;
            }
        }
        Ok(())
    };
    // Levels first, for what stands on them; then what is gone out of the walls, before the walls are changed.
    for order in 0..4 {
        for d in &rev.differs {
            for (said, act) in &d.parts {
                let turn = match act {
                    Act::Elevation(_) | Act::Height(_) if d.kind == "level" => 0,
                    Act::Gone if matches!(d.kind, "door" | "window" | "opening") => 0,
                    Act::Line(_) => continue,
                    Act::Gone => 2,
                    _ => 3,
                };
                if turn != order || (*act == Act::Gone && !take_out) {
                    continue;
                }
                let source = source_of(d.id);
                let entered = Entered { status: Status::Assumed, source: &source };
                let val = |x: f64| Val { value: Some(Len::One(tidy(x))), unit: "ft".to_string(), status: Status::Assumed, source: source.clone() };
                let path = d.path.clone().unwrap_or_default();
                let did = match act {
                    Act::Line(_) | Act::New => continue,
                    Act::Not(why) => Err(why.to_string()),
                    Act::Gone => {
                        // (A door goes with its wall, and is named beside it.)
                        let did = if job.find(&path).is_some() { ed::remove(job, &path).map(|_| ()) } else { Ok(()) };
                        if did.is_ok() {
                            went.push((d.what.clone(), path.clone()));
                            continue;
                        }
                        did
                    }
                    Act::To(p) => {
                        if middle_of(job, &path).is_some_and(|at| apart(at, *p) <= SAME_FT) { Ok(()) } else { ed::move_opening(job, &path, &OpeningTo::Point { wall: None, point: *p }, entered).map(|_| ()) }
                    }
                    Act::Shift(east, north) => ed::move_by(job, &path, tidy(*east), tidy(*north), entered),
                    Act::Elevation(x) => set_level(job, &path, |level| level.elevation = val(*x)),
                    Act::Height(x) if d.kind == "level" => set_level(job, &path, |level| level.height = val(*x)),
                    Act::Height(x) => ed::all_or_nothing(job, |job| {
                        let mut wall = job.find(&path).and_then(|e| job.world.get::<Wall>(e)).cloned().ok_or("it has no height of its own")?;
                        (wall.height, wall.top_level, wall.top_offset) = (Some(val(*x)), None, None);
                        job.put(&path, wall)
                    }),
                    Act::Sill(x) => ed::all_or_nothing(job, |job| {
                        let mut o = job.find(&path).and_then(|e| job.world.get::<buildos_world::Opening>(e)).cloned().ok_or("it is in no wall")?;
                        o.sill = val(*x);
                        job.put(&path, o)
                    }),
                    Act::Size(wide, high) => ed::all_or_nothing(job, |job| {
                        let mut o = job.find(&path).and_then(|e| job.world.get::<buildos_world::Opening>(e)).cloned().ok_or("it is in no wall")?;
                        let kind = job.kind(&path).ok_or("it has no kind")?;
                        let t = ed::opening_type_for(job, kind, &inches(*wide), &inches(*high), entered)?;
                        o.type_name = Val { value: Some(t), unit: String::new(), status: Status::Assumed, source: source.clone() };
                        job.put(&path, o)
                    }),
                    Act::Outline(ring) => ed::all_or_nothing(job, |job| {
                        let mut floor = job.find(&path).and_then(|e| job.world.get::<Floor>(e)).cloned().ok_or("it has no outline")?;
                        // Laid by its walls, it may have followed them to where the file has it.
                        if floor.boundary_ft().is_some_and(|now| one_ring(&now, ring)) {
                            return Ok(());
                        }
                        floor.boundary = Val { value: Some(ring.iter().map(|p| p.map(tidy)).collect()), unit: "ft".into(), status: Status::Assumed, source: source.clone() };
                        floor.by_walls = None;
                        building::check_floor(&path, Kind::Floor, &floor)?;
                        job.put(&path, floor)
                    }),
                    Act::NewIn(wall) => new_opening(job, &file, d, wall, entered),
                };
                done(d, said, did);
            }
        }
        if order != 1 || lines.is_empty() {
            continue;
        }
        let together = ed::all_or_nothing(job, |job| {
            lines.iter().try_for_each(|(d, _, l)| set_line(job, d, *l))?;
            stay(job)
        });
        for (d, said, l) in &lines {
            let did = if together.is_ok() {
                Ok(())
            } else {
                ed::all_or_nothing(job, |job| {
                    set_line(job, d, *l)?;
                    stay(job)
                })
            };
            done(d, said, did);
        }
    }
    // What the job has not, as a thing of a model is brought in: the file less everything the job has.
    let new: Vec<&Difference> = rev.differs.iter().filter(|d| d.is(|a| *a == Act::New)).collect();
    if !new.is_empty() {
        let wanted: HashSet<u64> = new.iter().filter_map(|d| d.id).collect();
        let side = Side::of(&file);
        let not_these: HashSet<u64> = side.things.iter().filter(|t| t.kind != "level" && !wanted.contains(&t.id)).map(|t| t.id).collect();
        let runs = new.iter().any(|d| d.kind.is_empty());
        let less = File { schema: file.schema.clone(), passed: file.passed.clone(), entities: file.entities.iter().filter(|(id, e)| !not_these.contains(id) && (runs || e.name != "IFCRELASSIGNSTOGROUP")).map(|(id, e)| (*id, Entity { name: e.name.clone(), args: e.args.clone() })).collect() };
        let came = ed::all_or_nothing(job, |job| {
            let r = Reader { file: &less };
            let (unit, k) = length_unit(&r);
            bring(job, &r, name, Entered { status: Status::Assumed, source: how.source }, unit, k, false, false)
        });
        // (A model with nothing left out brought in every one of them.)
        let why = match &came {
            Ok(b) if b.left_out.is_empty() => None,
            Ok(b) => Some(b.left_out_said().join("; ")),
            Err(why) => Some(why.clone()),
        };
        let there = came.is_ok().then(|| buildos_world::file::save(job)).unwrap_or_default();
        for d in new {
            let is_in = came.is_ok() && d.id.is_some_and(|id| there.contains(&format!("#{id} in the file")));
            done(d, &d.said(), if is_in { Ok(()) } else { Err(why.clone().unwrap_or_else(|| "it was not brought in".to_string())) });
        }
    }
    job.derive();
    out.out = went;
    Ok(out)
}

fn set_level(job: &mut Job, path: &str, set: impl FnOnce(&mut building::Level)) -> Result<(), String> {
    ed::all_or_nothing(job, |job| {
        let mut level = job.find(path).and_then(|e| job.world.get::<building::Level>(e)).cloned().ok_or("it is not a level of the job")?;
        set(&mut level);
        job.put(path, level)
    })
}

fn inches(x: f64) -> String {
    format!("{} in", tidy(x * 12.0))
}

/// The nearest place to a point on the plan on the line of the wall an opening stands in.
fn on_its_wall(job: &mut Job, path: &str, p: [f64; 2]) -> Option<[f64; 2]> {
    let e = job.find(path)?;
    let wall = job.world.get::<buildos_world::Node>(e)?.parent.clone()?;
    let [a, b] = job.find(&wall).and_then(|w| job.world.get::<Wall>(w))?.line_ft()?;
    let long = apart(a, b);
    let along = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / (long * long);
    (long > 1.0e-9).then(|| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * along))
}

/// Where a door's or a window's middle is on the plan.
fn middle_of(job: &mut Job, path: &str) -> Option<[f64; 2]> {
    let e = job.find(path)?;
    let wall = job.world.get::<buildos_world::Node>(e)?.parent.clone()?;
    let [a, b] = job.find(&wall).and_then(|w| job.world.get::<Wall>(w))?.line_ft()?;
    let (at, long) = (job.world.get::<buildos_world::Opening>(e)?.offset.feet()?, apart(a, b));
    (long > 1.0e-9).then(|| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * at / long))
}

/// A door, a window or an opening the job has not, set in a wall it has.
fn new_opening(job: &mut Job, file: &File, d: &Difference, wall: &str, how: Entered) -> Result<(), String> {
    let side = Side::of(file);
    let id = d.id.ok_or("it is not in the file")?;
    let (at, wide, high, sill) = side.hole(id).ok_or("its size and place are not read")?;
    let kind = match d.kind {
        "door" => Kind::Door,
        "window" => Kind::Window,
        _ => Kind::Opening,
    };
    let called = side.r.name(side.e(id));
    ed::all_or_nothing(job, |job| {
        let t = ed::opening_type_for(job, kind, &inches(wide), &inches(high), how)?;
        let path = ed::opening(job, wall, kind, &t, ed::OnWall::Point(at), &feet(sill), how)?;
        if !called.is_empty() && !job.children().get(wall).is_some_and(|c| c.contains_key(&called)) {
            if let Some(mut node) = job.find(&path).and_then(|e| job.world.get_mut::<buildos_world::Node>(e)) {
                node.name = called.clone();
            }
        }
        Ok(())
    })
}
