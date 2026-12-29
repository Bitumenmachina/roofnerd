//! Cut from `editing.rs`. PORTED CODE in part, as `editing.rs` says: the rules of the verbs are BIMCraft's,
//! `crates/core/src/commands.rs` at commit f202abd85d1cf165325e2f7b250da0b5e51f5b71 (MIT); `PORTMAP.md` has each item.

use super::*;

/// How a floor's outline is given.
pub enum FloorBy<'a> {
    /// The outline the storey's walls enclose.
    Walls,
    /// An outline of the storey's walls, as asked for.
    WallsAs(ByWalls<'a>),
    /// Its corners, in feet on the plan.
    Points(&'a [P2]),
}

/// What is asked of a floor laid by its walls (call 460 points 2, 4 and 5).
#[derive(Clone, Copy, Debug, Default)]
pub struct ByWalls<'a> {
    /// The outline this point is in; the largest where none is given.
    pub at: Option<P2>,
    /// A point in each closed space the floor is left open over.
    pub open: &'a [P2],
    /// The line of the walls it goes to, as a person said it; its type's words decide where none is.
    pub edge: Option<&'a str>,
}

pub use crate::building::TO_THE_OUTSIDE;
use crate::building::{floor_rings, in_ring, inside_point, to_the, ClosedSpace, FloorEdge, FloorFollows, FloorOutline, CENTER_LINES, NOW_TAKES_IN, NO_LONGER_ENCLOSED, OUTSIDE_FACE, TO_THE_CENTERS};

/// What a floor's type is called and priced as, and the assembly the floor itself has: the words that decide the line of
/// the walls it goes to (call 466 points 5 and 6).
fn floor_words(job: &mut Job, type_path: &str, floor: Option<&str>) -> String {
    let own = floor.and_then(|f| job.find(f)).and_then(|e| job.world.get::<crate::Condition>(e)).and_then(|c| c.0.value.clone()).unwrap_or_default();
    let Some(e) = job.find(type_path) else { return own };
    let called = job.world.get::<Node>(e).map(|n| n.name.clone()).unwrap_or_default();
    let priced = job.world.get::<crate::FloorType>(e).and_then(|t| t.priced_as.clone()).unwrap_or_default();
    let thick = job.world.get::<crate::FloorType>(e).and_then(|t| t.thickness.feet()).is_some_and(|t| t > SLAB_AT_MOST_FT + crate::check::FIT_TOLERANCE_FT);
    format!("{called} / {priced} / {own}{}", if thick { THICKER } else { "" })
}

/// A floor saying neither slab nor frame is taken for a slab where its type is no thicker than this (call 476 point 1).
const SLAB_AT_MOST_FT: f64 = 0.5;
/// What the words of such a floor end with where its type is thicker.
const THICKER: &str = " / thicker than 6 in";

/// The words, lower case, with the periods of a short form dropped ("S.O.G." is "sog") and every other mark a space.
fn tokens(words: &str) -> Vec<String> {
    words.to_lowercase().replace('.', "").chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().map(str::to_string).collect()
}

fn any_word(t: &[String], words: &[&str]) -> bool {
    t.iter().any(|w| words.contains(&w.as_str()))
}

fn any_pair(t: &[String], pairs: &[(&str, &str)]) -> bool {
    t.windows(2).any(|w| pairs.iter().any(|p| w[0] == p.0 && w[1] == p.1))
}

/// Words that say a floor is framed, whatever else it says (call 466 point 5).
fn framed(t: &[String]) -> bool {
    any_word(t, &["joist", "joists", "beam", "beams", "framed"]) || any_pair(t, &[("wood", "floor"), ("non", "slab")])
}

/// Words of a framed floor that say nothing against a slab's.
fn framing_signs(t: &[String]) -> bool {
    any_word(t, &["truss", "trusses", "subfloor", "plywood", "osb", "framing", "crawlspace", "tji", "2x6", "2x8", "2x10", "2x12"]) || any_pair(t, &[("crawl", "space")])
}

fn slab_words(t: &[String]) -> bool {
    any_word(t, &["slab", "slabs", "sog", "concrete", "conc", "mat", "mats", "flatwork", "monolithic", "garage"]) || any_pair(t, &[("on", "grade"), ("basement", "floor")])
}

/// Whether a floor that says neither slab nor frame is taken for a slab by where it is and how thick (call 476): on the
/// job's lowest level and 6 in thick or less.
fn slab_by_place(words: &str, lowest: bool) -> bool {
    lowest && !words.ends_with(THICKER)
}

/// Whether the line of its walls a floor goes to is a guess: it is unless its words say slab (calls 466 point 4, 470). The
/// line itself is the outside face, slab or framed, on any level (call 488 ruling 1).
fn line_guessed(words: &str) -> bool {
    !slab_by_words(words)
}

/// The line as the floor keeps it, with how it was come by.
pub(crate) fn line_of(edge: &str, guessed: bool) -> Val<String> {
    if guessed {
        Val::assumed(edge.to_string(), "", "by what its type is called, as laid")
    } else {
        Val::known(edge.to_string(), "", "its type says slab, or a person said it")
    }
}

/// Whether the words of a floor's type, or of what it is priced as, say it lies on the ground wherever its level is.
pub fn on_grade_by_words(words: &str) -> bool {
    let t = tokens(words);
    !framed(&t) && (any_word(&t, &["mat", "mats"]) || any_pair(&t, &[("on", "grade"), ("garage", "floor"), ("garage", "floors")]))
}

/// Whether a floor type is a slab's, by the words that take its floors to the outside of the walls.
pub fn slab_by_words(words: &str) -> bool {
    let t = tokens(words);
    !framed(&t) && slab_words(&t)
}

/// Whether the program takes a floor for a slab on the ground (call 460 point 7, call 476 point 3): by its words, anywhere
/// they say it lies on the ground, or on the lowest level by the words of a slab; and on the lowest level, where the words
/// say neither slab nor frame, by the line a person said it goes to, or by its thickness where nobody said one.
pub fn slab_on_grade(job: &mut Job, floor: &str, type_path: &str, lowest: bool) -> bool {
    let words = floor_words(job, type_path, Some(floor));
    if on_grade_by_words(&words) {
        return true;
    }
    if !lowest {
        return false;
    }
    let line = job.find(floor).and_then(|e| job.world.get::<crate::Floor>(e).and_then(|f| f.edge(job.world.get::<FloorEdge>(e)))).filter(|l| l.status == Status::Known).and_then(|v| v.value);
    let t = tokens(&words);
    slab_by_words(&words) || (!framed(&t) && !framing_signs(&t) && line.map_or_else(|| slab_by_place(&words, true), |l| l == OUTSIDE_FACE))
}

/// What `floor` made, and what whoever asked for it should know.
#[derive(Clone, Debug, PartialEq)]
pub struct Floored {
    pub path: String,
    pub notes: Vec<String>,
    /// Its area in SF, its edge in LF, and the line of the walls it goes to: "796.25 SF, 114 LF, to the outside face of the walls".
    pub said: String,
    /// A point in each other outline of the walls that has no floor yet.
    pub others: Vec<P2>,
}

fn point_said(p: P2) -> String {
    let tenth = |x: f64| crate::view::num((x * 10.0).round() / 10.0);
    format!("{},{}", tenth(p[0]), tenth(p[1]))
}

/// To the hundredth, with no noughts after it: "1,090.25", "114.5", "114".
fn short(x: f64) -> String {
    crate::view::figure2(x).trim_end_matches('0').trim_end_matches('.').to_string()
}

fn sf(x: f64) -> String {
    format!("{} SF", short(x))
}

fn lf(x: f64) -> String {
    format!("{} LF", short(x))
}

/// Names in a list: "wall 5, wall 6 and wall 7".
fn list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

fn called(job: &mut Job, path: &str) -> String {
    job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_else(|| path.to_string())
}

/// The outline of a floor to a line of its walls, less the spaces left open.
fn laid(found: &FloorOutline, edge: &str, open: &[&ClosedSpace]) -> Option<Vec<P2>> {
    let outside = edge == OUTSIDE_FACE;
    let holes: Vec<Vec<P2>> = open.iter().map(|s| if outside { s.inside.clone() } else { s.boundary.clone() }).collect();
    let outline = if outside { &found.outside } else { &found.boundary };
    if holes.is_empty() { Some(outline.clone()) } else { building::with_holes(outline, &holes) }
}

/// The smallest closed space of an outline that a point is in.
fn space_at(found: &FloorOutline, p: P2) -> Option<&ClosedSpace> {
    found.spaces.iter().filter(|s| s.holds(p)).min_by(|a, b| a.area().total_cmp(&b.area()))
}

/// What to say of the walls that run on past a floor (call 460 point 6): "wall 1 and wall 3 run on 12 ft past the floor".
fn run_on_said(job: &mut Job, storey: &str, boundary: &[P2], outside: &[P2]) -> Vec<String> {
    let mut by: Vec<(String, bool, Vec<String>)> = Vec::new();
    for (name, far, missing) in building::walls_past(job, storey, boundary, outside) {
        let far = building::ft_in_said(far);
        match by.iter_mut().find(|(f, m, _)| *f == far && *m == missing) {
            Some((_, _, names)) => names.push(name),
            None => by.push((far, missing, vec![name])),
        }
    }
    by.into_iter()
        .map(|(far, missing, names)| {
            let one = names.len() == 1;
            let closes = if missing { format!(": if the floor should reach the end of {}, a wall is missing there", if one { "it" } else { "them" }) } else { String::new() };
            format!("{} {} on {far} past the floor{closes}", list(&names), if one { "runs" } else { "run" })
        })
        .collect()
}

/// What to say of the closed spaces of a floor with no room in them. On a level with no room drawn yet, only of those
/// that stand clear of its outside walls: every room of a house not named yet is no news.
fn roomless_said(job: &mut Job, found: &FloorOutline, open: &[&ClosedSpace], rooms: bool) -> Vec<String> {
    let bare: Vec<&ClosedSpace> = found.spaces.iter().filter(|s| s.roomless && (rooms || !s.on_the_outline) && !open.contains(s)).collect();
    if bare.len() > 3 {
        return vec![format!("{} closed spaces in it have no room, {} in all: they are in the floor", bare.len(), sf(bare.iter().map(|s| s.area()).sum()))];
    }
    bare.iter()
        .map(|s| {
            let names: Vec<String> = s.walls.iter().map(|w| called(job, w)).collect();
            format!("{} inside {} has no room: it is in the floor", sf(s.area()), list(&names))
        })
        .collect()
}

/// A floor of a type on a storey (BIMCraft `floor`, `commands.rs:7556`): by its corners,
/// or by the outline the storey's walls enclose. By its walls it is no surer than the
/// least sure of them, its source says it is their outline, and it is worked again when they
/// change (`follow_their_walls`). It goes to the outside face of its walls, slab or framed, unless a
/// person says their center lines (calls 460, 488). A floor on an outline a floor of the storey already has
/// is refused, whichever of the two lines of the walls each is to: it would be counted twice.
pub fn floor(job: &mut Job, storey: &str, type_path: &str, by: FloorBy, how: Entered) -> Result<Floored, String> {
    all_or_nothing(job, |job| {
        storey_of(job, storey)?;
        let level = called(job, storey);
        if job.find(type_path).and_then(|e| job.world.get::<crate::FloorType>(e)).is_none() {
            return Err(format!("{type_path} is not a floor type"));
        }
        let (mut notes, mut others, mut edge_set, mut follows) = (Vec::new(), Vec::new(), None, None);
        let mut settle = false;
        let asked = match by {
            FloorBy::Points(_) => None,
            FloorBy::Walls => Some(ByWalls::default()),
            FloorBy::WallsAs(asked) => Some(asked),
        };
        let boundary = match (asked, by) {
            (Some(asked), _) => {
                let all = building::floor_outlines(job, storey)?;
                let found = match asked.at {
                    _ if all.is_empty() => {
                        let gap = building::nearest_gap(job, storey).map(|(a, b, far)| format!(" ({a} and {b} come nearest to closing, {} apart)", building::ft_in_said(far))).unwrap_or_default();
                        return Err(format!("no walls enclose an area on {level}{gap}: draw the walls round the floor first, or give the floor by its corners"));
                    }
                    None => &all[0],
                    Some(p) => all.iter().find(|o| in_ring(&o.boundary, p) || in_ring(&o.outside, p)).ok_or_else(|| format!("no walls enclose {} on {level}", point_said(p)))?,
                };
                let (edge, guessed) = match asked.edge {
                    Some(word) => {
                        let edge = FloorEdge::read(word)?;
                        edge_set = Some(FloorEdge(how.val(edge.to_string(), "")));
                        (edge, false)
                    }
                    None => {
                        (OUTSIDE_FACE, line_guessed(&floor_words(job, type_path, None)))
                    }
                };
                let mut open: Vec<&ClosedSpace> = Vec::new();
                for p in asked.open {
                    let space = space_at(found, *p).ok_or_else(|| format!("no walls close round {} inside this floor", point_said(*p)))?;
                    if edge == CENTER_LINES && space.on_the_outline {
                        return Err(format!("the space at {} is along the floor's edge, and a floor to the center lines of the walls cannot be left open there: give the floor by its corners", point_said(*p)));
                    }
                    if !open.contains(&space) {
                        open.push(space);
                    }
                }
                if !open.is_empty() && found.spaces.iter().filter(|s| !s.free).all(|s| open.contains(&s)) {
                    return Err("that leaves nothing of the floor: the space is all its walls close round".into());
                }
                if found.courtyards > open.iter().filter(|s| s.free).count() {
                    let left: Vec<&ClosedSpace> = found.spaces.iter().filter(|s| s.free && s.roomless && !open.contains(s)).collect();
                    let which: Vec<String> = left.iter().map(|s| format!("{}{}", sf(s.area()), inside_point(&s.inside).map(|p| format!(" at {}", point_said(p))).unwrap_or_default())).collect();
                    let one = found.courtyards == 1;
                    return Err(format!(
                        "the walls on {level} enclose {} inside the floor's outline, {} with no room in {}: leave {} open, draw a room there, or give the floor by its corners",
                        if one { "a courtyard".to_string() } else { format!("{} courtyards", found.courtyards) },
                        list(&which),
                        if one { "it" } else { "them" },
                        if one { "it" } else { "them" }
                    ));
                }
                let rooms = {
                    let mut q = job.world.query::<(&Node, &crate::Room)>();
                    q.iter(&job.world).any(|(n, _)| n.parent.as_deref() == Some(storey))
                };
                notes.extend(roomless_said(job, found, &open, rooms));
                notes.extend(run_on_said(job, storey, &found.boundary, &found.outside));
                if asked.at.is_none() {
                    let floors: Vec<Vec<P2>> = floors_on(job, storey).into_iter().map(|(_, ring, _)| ring).collect();
                    others = all.iter().skip(1).filter_map(|o| inside_point(&o.boundary)).filter(|p| !floors.iter().any(|f| in_ring(f, *p))).collect();
                    if !others.is_empty() {
                        notes.push(format!("the walls on {level} enclose {} apart from this one, and this floor is the largest only: each of the others is a floor of its own", if others.len() == 1 { "another outline".to_string() } else { format!("{} other outlines", others.len()) }));
                    }
                }
                let outline = laid(found, edge, &open).ok_or("the spaces left open meet each other or the floor's edge: give the floor by its corners")?;
                let mut sure = open.iter().map(|s| s.status).fold(how.status.max(found.status), Status::max);
                if guessed {
                    sure = sure.max(Status::Assumed);
                    settle = true;
                }
                follows = Some(FloorFollows { line: line_of(edge, guessed), laid: how.status, at: asked.at, open: asked.open.to_vec() });
                Val { value: Some(outline), unit: "ft".into(), status: sure, source: format!("{} {level} ({})", if edge == OUTSIDE_FACE { TO_THE_OUTSIDE } else { TO_THE_CENTERS }, how.source) }
            }
            (None, FloorBy::Points(points)) => {
                if points.len() < 3 {
                    return Err("a floor's outline has at least three corners".into());
                }
                if let Some(fault) = crate::geom::outline_fault(points) {
                    return Err(format!("the new floor boundary: {fault}"));
                }
                how.val(points.to_vec(), "ft")
            }
            (None, _) => return Err("a floor is given by its walls or by its corners".into()),
        };
        let there = floor_there(job, storey, boundary.value.as_deref().unwrap_or_default());
        if let Some(there) = there {
            return Err(format!("{there} is already on this outline on {level}: a second floor there would be counted twice"));
        }
        let floor = crate::Floor { type_name: how.path(type_path), boundary, offset: None, by_walls: follows };
        let path = add_numbered(job, storey, Kind::Floor)?;
        building::check_floor(&path, Kind::Floor, &floor)?;
        let said = figures_said(&floor);
        job.put(&path, floor)?;
        if let Some(edge) = edge_set {
            job.put(&path, edge)?;
        }
        price_as_drawn(job, &path)?;
        if settle {
            let name = called(job, &path);
            notes.push(format!("Assumed: the line of the walls it is measured to, their outside face. To settle it: set <file> \"{name}\" edge outside --status Known, or edge center for their center lines"));
        }
        Ok(Floored { path, notes, said, others })
    })
}

/// The floor of a storey that is already on this very outline, by name. One floor of the walls is on their center lines or
/// their outside face: the two are one floor.
pub fn floor_there(job: &mut Job, storey: &str, ring: &[P2]) -> Option<String> {
    let same = |a: &[P2], b: &[P2]| a.len() == b.len() && (0..a.len()).any(|shift| (0..a.len()).all(|i| (a[i][0] - b[(i + shift) % b.len()][0]).abs() < 1.0e-3 && (a[i][1] - b[(i + shift) % b.len()][1]).abs() < 1.0e-3));
    let mut mine = vec![ring.to_vec()];
    for walls in building::floor_outlines(job, storey).unwrap_or_default() {
        if same(&walls.boundary, ring) || same(&walls.outside, ring) {
            mine.extend([walls.boundary, walls.outside]);
            break;
        }
    }
    let mut q = job.world.query::<(&Node, &crate::Floor)>();
    q.iter(&job.world).find(|(n, f)| n.parent.as_deref() == Some(storey) && f.boundary_ft().is_some_and(|b| mine.iter().any(|m| same(&b, m)))).map(|(n, _)| n.name.clone())
}

/// "796.25 SF, 114 LF, to the outside face of the walls".
fn figures_said(floor: &crate::Floor) -> String {
    let (area, edge) = floor.area_and_edge().unwrap_or((0.0, 0.0));
    format!("{}, {}{}", sf(area), lf(edge), floor.measured_to().map(|to| format!(", {to}")).unwrap_or_default())
}

/// Each floor of a storey laid by its walls, by name, with its figures and the line of the walls they are to.
pub fn floors_by_walls_said(job: &mut Job, storey: &str) -> Vec<(String, String)> {
    let mut q = job.world.query::<(&Node, &crate::Floor)>();
    let mut out: Vec<(String, String, String)> = q.iter(&job.world).filter(|(n, f)| n.parent.as_deref() == Some(storey) && f.follows()).map(|(n, f)| (n.path.clone(), n.name.clone(), figures_said(f))).collect();
    out.sort();
    out.into_iter().map(|(_, name, said)| (name, said)).collect()
}

/// Every floor of a storey with an outline: its path, the outline in feet, and whether it comes down.
fn floors_on(job: &mut Job, storey: &str) -> Vec<(String, Vec<P2>, bool)> {
    let gone = crate::components::demolished(&mut job.world);
    let mut q = job.world.query::<(&Node, &crate::Floor)>();
    let mut out: Vec<(String, Vec<P2>, bool)> = q.iter(&job.world).filter(|(n, _)| n.parent.as_deref() == Some(storey)).filter_map(|(n, f)| Some((n.path.clone(), f.boundary_ft()?, gone.contains(&n.path)))).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// A floor laid by its walls, as its walls have it at one moment.
struct Stands {
    ring: Vec<P2>,
    status: Status,
    /// The walls its outline runs along, and those round each space left open in it.
    walls: Vec<String>,
    open: Vec<Vec<String>>,
    /// The spaces that were left open and are closed off no longer: back in the floor.
    filled: usize,
    /// The walls' center lines round it.
    boundary: Vec<P2>,
    /// The outside faces of them round it.
    outside: Vec<P2>,
    /// A point in each space it is left open over, those filled in since kept too.
    open_at: Vec<P2>,
    /// How sure its walls alone are.
    walls_status: Status,
    /// Each other outline its walls now make: its area to the floor's line, and a point in it.
    others: Vec<(f64, P2)>,
}

/// One floor laid by its walls, before an edit.
pub(super) struct ByItsWalls {
    path: String,
    storey: String,
    floor: crate::Floor,
    edge: String,
    words: String,
    stands: Option<Stands>,
}

/// How sure a floor by its walls can be, whatever its walls are (call 466 point 1): as how it was laid, and as the line it
/// is to, which a person's word or the guess made at laying gives.
fn sure_as_laid(floor: &crate::Floor, said: Option<&FloorEdge>) -> Status {
    let Some(f) = &floor.by_walls else { return Status::Known };
    f.laid.max(said.map_or(f.line.status, |s| s.0.status))
}

/// The one place a floor laid by its walls is worked from them: the outline that is its own (of those with a wall it had,
/// the one that holds the point it was laid at, the largest where it has none), to `edge`, less what it is left open over.
fn stands_by(job: &mut Job, storey: &str, floor: &crate::Floor, edge: &str, sure: Status, before: Option<&Stands>) -> Option<Stands> {
    let ring = floor.boundary_ft()?;
    let (outline, holes) = floor_rings(&ring)?;
    let middle = inside_point(&outline)?;
    let follows = floor.by_walls.as_ref()?;
    let all = building::floor_outlines(job, storey).ok()?;
    let had: &[String] = before.map(|b| b.walls.as_slice()).unwrap_or(&[]);
    let shared = |o: &FloorOutline| had.is_empty() && in_ring(&o.boundary, middle) || o.walls.iter().any(|w| had.contains(w));
    let at = follows.at.and_then(|p| all.iter().filter(|o| shared(o)).find(|o| in_ring(&o.boundary, p) || in_ring(&o.outside, p)));
    let found = at.or_else(|| all.iter().find(|o| shared(o)))?;
    let others = all.iter().filter(|o| !std::ptr::eq(*o, found) && !had.is_empty() && shared(o)).filter_map(|o| Some((geom_area(if edge == OUTSIDE_FACE { &o.outside } else { &o.boundary }), inside_point(&o.boundary)?))).collect();
    let (mut open, mut filled): (Vec<&ClosedSpace>, usize) = (Vec::new(), 0);
    for (n, hole) in holes.iter().enumerate() {
        // The walls it had round it before the edit; none yet when the floor is first read.
        let theirs = before.and_then(|b| b.open.get(n));
        let of_theirs = |s: &ClosedSpace| theirs.map_or(s.walls.len(), |w| s.walls.iter().filter(|x| w.contains(x)).count());
        // The space its middle is in, or else the one with its walls; at least half its walls, for with one of them taken
        // out what is left round the middle is the rest of the house.
        let still = |s: &&ClosedSpace| of_theirs(s) * 2 >= s.walls.len();
        let at = inside_point(hole).and_then(|p| space_at(found, p)).filter(still);
        match at.or_else(|| found.spaces.iter().filter(still).filter(|s| theirs.is_some() && of_theirs(s) > 2).max_by_key(|s| of_theirs(s))) {
            Some(s) if !open.contains(&s) => open.push(s),
            _ => filled += 1,
        }
    }
    // A space closed round the point of an opening that had been filled in is left open again (call 466 point 9): never the
    // house itself, which is most of the outline and has its walls.
    let whole = geom_area(&found.boundary);
    for p in &follows.open {
        if open.iter().any(|s| s.holds(*p)) {
            continue;
        }
        if let Some(s) = space_at(found, *p).filter(|s| !s.on_the_outline || s.area() * 2.0 < whole) {
            open.push(s);
        }
    }
    let mut open_at: Vec<P2> = follows.open.iter().copied().filter(|p| !open.iter().any(|s| s.holds(*p))).collect();
    for s in &open {
        if let Some(p) = follows.open.iter().copied().find(|p| s.holds(*p)).or_else(|| inside_point(&s.inside)) {
            open_at.push(p);
        }
    }
    let walls_status = open.iter().map(|s| s.status).fold(found.status, Status::max);
    let status = walls_status.max(sure);
    let ring = laid(found, edge, &open)?;
    if crate::geom::outline_fault(&ring).is_some() && floor_rings(&ring).is_none() {
        return None;
    }
    Some(Stands { ring, status, walls: found.walls.clone(), open: open.iter().map(|s| s.walls.clone()).collect(), filled, boundary: found.boundary.clone(), outside: found.outside.clone(), open_at, walls_status, others })
}

/// Whether the walls stand open along the outline a floor has, so that the outline they make now is not the floor's (call 543):
/// a wall of the new outline runs on along a side of the old one past all that the walls close, by more than its own thickness (a wall
/// that stands wholly outside it does not: a link's, with the link's other wall taken out); or what closes them inside it
/// is a partition, a wall of a type no wall along it is of and no thicker than the thinnest of those (as `open_house` tells one).
/// Not where each wall the floor was laid by is a wall of the new outline: one of them was moved in, and they close still.
fn open_where_it_was(job: &mut Job, was: &ByItsWalls, floor: &crate::Floor, now: &Stands) -> bool {
    let Some((had, _)) = floor.boundary_ft().and_then(|ring| floor_rings(&ring)) else { return false };
    if floor.enclosed() && was.stands.as_ref().is_some_and(|b| b.walls.iter().all(|w| now.walls.contains(w))) {
        return false;
    }
    let tol = crate::check::FIT_TOLERANCE_FT;
    let closed = building::floor_outlines(job, &was.storey).unwrap_or_default();
    let walls: Vec<crate::carries::Body> = crate::carries::bodies(job).into_iter().filter(|b| b.storey == was.storey).collect();
    // The stretches of a wall that lie along a side of the outline, in feet from its first end.
    let along_it = |b: &crate::carries::Body| -> Vec<(f64, f64)> {
        let (near, long) = (b.thick + tol, crate::geom::dist(b.line[0], b.line[1]));
        let off = |p: P2| crate::geom::point_to_line(p, b.line[0], b.line[1]).unwrap_or(f64::MAX);
        let sides = (0..had.len()).map(|i| (had[i], had[(i + 1) % had.len()])).filter(|(p, q)| off(*p) <= near && off(*q) <= near);
        sides.map(|(p, q)| (feet_along(b.line, p), feet_along(b.line, q))).map(|(p, q)| (p.min(q).max(0.0), p.max(q).min(long))).filter(|(from, to)| to - from > near).collect()
    };
    let runs_open = walls.iter().filter(|b| now.walls.contains(&b.path)).any(|b| {
        let (near, long) = (b.thick + tol, crate::geom::dist(b.line[0], b.line[1]));
        along_it(b).into_iter().any(|(from, to)| {
            // Cut at each corner of what the walls close, and the longest run of it that is on or in none.
            let mut cuts: Vec<f64> = closed.iter().flat_map(|o| o.boundary.iter().chain(&o.outside)).map(|c| feet_along(b.line, *c)).filter(|t| *t > from && *t < to).chain([from, to]).collect();
            cuts.sort_by(f64::total_cmp);
            let mut run = 0.0;
            cuts.windows(2).any(|w| {
                let mid = point_along(b.line, (w[0] + w[1]) / 2.0 / long);
                let shut = closed.iter().any(|o| in_ring(&o.outside, mid) || crate::geom::point_to_outline(mid, &o.boundary) <= near);
                run = if shut { 0.0 } else { run + w[1] - w[0] };
                run > near
            })
        })
    });
    if runs_open {
        return true;
    }
    let (round, rest): (Vec<&crate::carries::Body>, Vec<&crate::carries::Body>) = walls.iter().partition(|b| !along_it(b).is_empty());
    let mut of = |b: &crate::carries::Body| job.find(&b.path).and_then(|e| job.world.get::<crate::Wall>(e)).and_then(|w| w.type_name.value.clone());
    let types: Vec<Option<String>> = round.iter().map(|b| of(b)).collect();
    let thinnest = round.iter().map(|b| b.thick).fold(f64::INFINITY, f64::min);
    !round.is_empty() && rest.into_iter().filter(|b| now.walls.contains(&b.path) && in_ring(&had, point_along(b.line, 0.5)) && b.thick <= thinnest + tol).any(|b| !types.contains(&of(b)))
}

/// How far along a line a point is, in feet from its first end; and the point so far along it, from 0 at one end to 1 at the other.
fn feet_along([a, b]: [P2; 2], p: P2) -> f64 {
    ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / crate::geom::dist(a, b)
}

fn point_along([a, b]: [P2; 2], t: f64) -> P2 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn geom_area(ring: &[P2]) -> f64 {
    crate::geom::plan_area(ring)
}

/// Every floor laid by its walls, with what its walls make of it now: taken before an edit.
pub(super) fn by_their_walls(job: &mut Job) -> Vec<ByItsWalls> {
    let mut floors: Vec<(String, String, crate::Floor, Option<FloorEdge>)> = {
        let mut q = job.world.query::<(&Node, &crate::Floor, Option<&FloorEdge>)>();
        q.iter(&job.world).filter(|(_, f, _)| f.follows()).filter_map(|(n, f, e)| Some((n.path.clone(), n.parent.clone()?, f.clone(), e.cloned()))).collect()
    };
    floors.sort_by(|a, b| a.0.cmp(&b.0));
    floors
        .into_iter()
        .map(|(path, storey, floor, said)| {
            let edge = floor.edge(said.as_ref()).and_then(|e| e.value).unwrap_or_else(|| CENTER_LINES.to_string());
            let words = floor.type_name.value.clone().map(|t| floor_words(job, &t, Some(&path))).unwrap_or_default();
            let stands = stands_by(job, &storey, &floor, &edge, sure_as_laid(&floor, said.as_ref()), None);
            ByItsWalls { path, storey, floor, edge, words, stands }
        })
        .collect()
}

/// Each floor its walls close round, with every wall its area and its edge are worked from, and how sure they are: what is
/// measured on site in place of the floor's own boundary (call 460 point 1).
pub fn floors_on_their_walls(job: &mut Job) -> std::collections::BTreeMap<String, (Vec<String>, Status)> {
    let all = by_their_walls(job);
    all.into_iter()
        .filter(|f| f.floor.enclosed())
        .filter_map(|f| {
            let stands = f.stands?;
            let mut walls = stands.walls;
            walls.extend(stands.open.into_iter().flatten());
            // Where the line it is to is a guess, the line is what is asked, not the boundary (call 466 point 4).
            let said = job.find(&f.path).and_then(|e| job.world.get::<FloorEdge>(e)).map(|s| s.0.status);
            let guessed = said.unwrap_or_else(|| f.floor.by_walls.as_ref().map_or(Status::Known, |w| w.line.status)) != Status::Known;
            let of_walls = stands.walls_status;
            Some((f.path, (walls, if guessed { of_walls.max(Status::Assumed) } else { of_walls })))
        })
        .collect()
}

/// What became of a floor when its walls, or the line of them it goes to, changed.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorFollowed {
    pub path: String,
    /// "floor 1", with its level where the job has several.
    pub name: String,
    /// Its area in SF, its edge in LF, how sure they are and the line of the walls they are to, before and now.
    pub before: (f64, f64, Status, String),
    pub now: (f64, f64, Status, String),
    /// Why it was left on its last outline, where it was.
    pub left: Option<String>,
    /// What else to say of it.
    pub notes: Vec<String>,
}

impl FloorFollowed {
    /// What a person is told, a line each.
    pub fn said(&self) -> Vec<String> {
        let (b, n) = (&self.before, &self.now);
        let sure = match n.2 {
            _ if n.2 == b.2 => "",
            Status::Known => ", now Known",
            Status::Assumed => ", now Assumed",
            Status::Unknown => ", now Unknown",
        };
        let moved = (b.0 - n.0).abs() > 0.004 || (b.1 - n.1).abs() > 0.004;
        let first = match &self.left {
            Some(why) => format!("{}: {why}; it keeps its last outline, {}, {}{sure}", self.name, sf(n.0), lf(n.1)),
            None if b.3 != n.3 => format!("{} is now {}: {} and {} before, {} and {} now{sure}", self.name, to_the(&n.3), sf(b.0), lf(b.1), sf(n.0), lf(n.1)),
            None if moved => format!("{} follows its walls: {} and {} before, {} and {} now, {}{sure}", self.name, sf(b.0), lf(b.1), sf(n.0), lf(n.1), to_the(&n.3)),
            None => format!("{} follows its walls: {}, {}, {}{sure}", self.name, sf(n.0), lf(n.1), to_the(&n.3)),
        };
        std::iter::once(first).chain(self.notes.iter().cloned()).collect()
    }
}

/// The floors that followed their walls since this was last asked for, kept beside the job and in no file.
#[derive(bevy_ecs::prelude::Resource, Default)]
struct Followed(Vec<FloorFollowed>);

/// Takes what is to be said of the floors that followed their walls since it was last taken.
pub fn floors_followed(job: &mut Job) -> Vec<FloorFollowed> {
    job.world.remove_resource::<super::faces::Held>();
    job.world.remove_resource::<Followed>().map(|f| f.0).unwrap_or_default()
}

/// The same as sentences.
pub fn floors_followed_said(job: &mut Job) -> Vec<String> {
    let mut said = job.world.remove_resource::<super::faces::Held>().map(|h| h.0).unwrap_or_default();
    said.extend(floors_followed(job).iter().flat_map(|f| f.said()));
    said
}

/// Whether a floor laid again to `ring` would lie over a floor of its level that it does not lie over now.
fn lies_over_more(job: &mut Job, storey: &str, path: &str, ring: &[P2], now: &crate::Floor) -> bool {
    let old = now.boundary_ft().unwrap_or_default();
    floors_on(job, storey).iter().any(|f| f.0 != path && building::rings_overlap(ring, &f.1) && !building::rings_overlap(&old, &f.1))
}

/// After an edit: each floor laid by its walls is worked again where its walls no longer make of it what they made
/// before, or the line of them it goes to is another (call 460 points 1 and 2). An edit that changes neither leaves it as it
/// lies. Where its walls no longer close round it, or now close round another floor too, it keeps its last outline,
/// Assumed, and says why.
pub(super) fn follow_their_walls(job: &mut Job, before: Vec<ByItsWalls>) -> Result<(), String> {
    struct Now {
        was: ByItsWalls,
        floor: crate::Floor,
        edge: String,
        drop_edge: bool,
        stands: Option<Stands>,
    }
    let mut again: Vec<Now> = Vec::new();
    for was in before {
        let Some(e) = job.find(&was.path) else { continue };
        let Some(floor) = job.world.get::<crate::Floor>(e).cloned().filter(|f| f.follows()) else { continue };
        let said = job.world.get::<FloorEdge>(e).cloned();
        let mut edge = floor.edge(said.as_ref()).and_then(|e| e.value).unwrap_or_else(|| was.edge.clone());
        let words = floor.type_name.value.clone().map(|t| floor_words(job, &t, Some(&was.path))).unwrap_or_default();
        let mut drop_edge = false;
        // As it is to be kept: its line worked again where what it is called has changed, unless a person said it.
        let mut floor = floor;
        if words != was.words && !said.as_ref().is_some_and(|s| s.0.status == Status::Known) {
            edge = OUTSIDE_FACE.to_string();
            drop_edge = said.is_some();
            if let Some(f) = floor.by_walls.as_mut() {
                f.line = line_of(OUTSIDE_FACE, line_guessed(&words));
            }
        }
        // One the program itself took to the center lines, before call 488: its ruling 3.
        let picked = said.is_none() && floor.enclosed() && floor.by_walls.as_ref().is_some_and(|f| f.line.status == Status::Assumed && f.line.value.as_deref() == Some(CENTER_LINES));
        let kept = floor.clone();
        if picked {
            edge = OUTSIDE_FACE.to_string();
            if let Some(f) = floor.by_walls.as_mut() {
                f.line = line_of(OUTSIDE_FACE, line_guessed(&words));
            }
        }
        let said = said.filter(|_| !drop_edge);
        let mut stands = stands_by(job, &was.storey, &floor, &edge, sure_as_laid(&floor, said.as_ref()), was.stands.as_ref());
        if picked && stands.as_ref().is_none_or(|s| lies_over_more(job, &was.storey, &was.path, &s.ring, &kept)) {
            (edge, floor) = (CENTER_LINES.to_string(), kept);
            stands = stands_by(job, &was.storey, &floor, &edge, sure_as_laid(&floor, said.as_ref()), was.stands.as_ref());
        }
        // A wall taken out does not shrink it (call 543): what the walls that are left close round is a part of the house.
        if stands.as_ref().is_some_and(|s| open_where_it_was(job, &was, &floor, s)) {
            stands = None;
        }
        let same = edge == was.edge
            && words == was.words
            && floor.enclosed()
            && match (&was.stands, &stands) {
                (None, None) => true,
                (Some(a), Some(b)) => a.ring == b.ring && a.status == b.status,
                _ => false,
            };
        if !same {
            again.push(Now { was, floor, edge, drop_edge, stands });
        }
    }
    if again.is_empty() {
        return Ok(());
    }
    let several = job.world.query::<&Level>().iter(&job.world).count() > 1;
    let rings: Vec<(String, Vec<P2>)> = again.iter().filter_map(|n| Some((n.was.path.clone(), n.stands.as_ref()?.ring.clone()))).collect();
    for Now { was, floor, edge, drop_edge, stands } in again {
        let old = floor.boundary_ft().unwrap_or_default();
        // Another floor of the level it would now lie over, and did not before.
        let there = floors_on(job, &was.storey);
        let mine_gone = there.iter().find(|f| f.0 == was.path).is_some_and(|f| f.2);
        let over = stands.as_ref().and_then(|s| {
            there.iter().filter(|f| f.0 != was.path && f.2 == mine_gone).find(|f| {
                let theirs = rings.iter().find(|r| r.0 == f.0).map(|r| &r.1).unwrap_or(&f.1);
                building::rings_overlap(&s.ring, theirs) && !building::rings_overlap(&old, &f.1)
            })
        });
        let over = over.map(|f| f.0.clone()).map(|p| called(job, &p));
        let mut source = floor.boundary.source.clone();
        for mark in [NO_LONGER_ENCLOSED, NOW_TAKES_IN] {
            if let Some(at) = source.find(mark) {
                source.truncate(at);
            }
        }
        let mut new = floor.clone();
        let mut notes = Vec::new();
        let (left, now_edge) = match (stands, over) {
            (Some(s), None) => {
                // The words it begins with say the line it is to.
                for mark in [TO_THE_OUTSIDE, TO_THE_CENTERS] {
                    if let Some(rest) = source.strip_prefix(mark) {
                        source = format!("{}{rest}", if edge == OUTSIDE_FACE { TO_THE_OUTSIDE } else { TO_THE_CENTERS });
                        break;
                    }
                }
                if s.filled > 0 {
                    notes.push(format!("the walls no longer close round {} left open in it: {} in the floor again", if s.filled == 1 { "the space" } else { "the spaces" }, if s.filled == 1 { "it is" } else { "they are" }));
                }
                if was.stands.as_ref().is_some_and(|w| s.open.len() > w.open.len()) {
                    notes.push("the walls close round the space again: it is left open".to_string());
                }
                if !s.others.is_empty() {
                    let floors = floors_on(job, &was.storey);
                    let level = called(job, &was.storey);
                    for (area, p) in &s.others {
                        if !floors.iter().any(|f| f.0 != was.path && in_ring(&f.1, *p)) {
                            notes.push(format!("the walls on {level} also enclose {} apart from it, which has no floor", sf(*area)));
                        }
                    }
                }
                let status = s.status;
                if crate::geom::plan_area(&s.ring) < crate::geom::plan_area(&old) - 0.004 {
                    notes.extend(run_on_said(job, &was.storey, &s.boundary, &s.outside));
                }
                new.boundary = Val { value: Some(s.ring), unit: "ft".into(), status, source };
                if let Some(f) = new.by_walls.as_mut() {
                    f.line.value = Some(edge.clone());
                    f.open = s.open_at;
                }
                (None, edge.clone())
            }
            (stands, over) => {
                let mark = match &over {
                    Some(name) if stands.is_some() => format!("{NOW_TAKES_IN}{name}"),
                    _ => NO_LONGER_ENCLOSED.to_string(),
                };
                new.boundary.status = Status::Assumed.max(floor.boundary.status);
                new.boundary.source = format!("{source}{mark}");
                (Some(mark.trim_start_matches("; ").to_string()), floor.by_walls.as_ref().and_then(|f| f.line.value.clone()).unwrap_or_else(|| CENTER_LINES.to_string()))
            }
        };
        if new == was.floor {
            continue;
        }
        building::check_floor(&was.path, Kind::Floor, &new)?;
        let figures = |f: &crate::Floor, edge: &str| {
            let (area, round) = f.area_and_edge().unwrap_or((0.0, 0.0));
            (area, round, f.boundary.status, edge.to_string())
        };
        let mut name = called(job, &was.path);
        if several {
            name = format!("{name} on {}", called(job, &was.storey));
        }
        let mut done = FloorFollowed { path: was.path.clone(), name, before: figures(&was.floor, &was.edge), now: figures(&new, &now_edge), left, notes };
        job.put(&was.path, new)?;
        if drop_edge {
            if let Some(e) = job.find(&was.path) {
                job.world.entity_mut(e).remove::<FloorEdge>();
            }
        }
        let mut all = job.world.remove_resource::<Followed>().unwrap_or_default();
        if let Some(at) = all.0.iter().position(|f| f.path == done.path) {
            done.before = all.0.remove(at).before;
        }
        all.0.push(done);
        job.world.insert_resource(all);
    }
    Ok(())
}

/// Which line of its walls a floor is measured to, said by a person: the floor is worked again to it (call 460 point 2).
/// What to tell them.
pub fn floor_edge(job: &mut Job, path: &str, word: &str, how: Entered) -> Result<Vec<String>, String> {
    let edge = FloorEdge::read(word)?;
    floors_followed(job);
    let name = called(job, path);
    all_or_nothing(job, |job| {
        let e = job.find(path).ok_or_else(|| format!("no element {path}"))?;
        let floor = job.world.get::<crate::Floor>(e).ok_or_else(|| format!("{name} is not a floor"))?;
        if !floor.follows() {
            return Err(format!("{name} is given by its corners, not laid by its walls: it is measured to the corners it has"));
        }
        if !floor.enclosed() && floor.edge_said() != Some(to_the(edge)) {
            return Err(format!("the walls of {name} do not close round it, so it cannot be laid again: draw the wall that is missing first"));
        }
        let said = FloorEdge(how.val(edge.to_string(), ""));
        building::check_floor_edge(path, Kind::Floor, &said)?;
        job.put(path, said)
    })?;
    let said = floors_followed_said(job);
    if !said.is_empty() {
        return Ok(said);
    }
    let floor = job.find(path).and_then(|e| job.world.get::<crate::Floor>(e)).map(figures_said).unwrap_or_default();
    Ok(vec![format!("{name}: {floor}, as it was")])
}

/// A room: a point inside it (in feet). Its boundary is found from the walls round the
/// point (BIMCraft's `room` command, `commands.rs:7909`: a room is placed by a point).
pub fn room(job: &mut Job, storey: &str, name: &str, at: P2, how: Entered) -> Result<String, String> {
    all_or_nothing(job, |job| {
        storey_of(job, storey)?;
        let room = crate::Room { point: how.val(at, "ft"), number: None };
        let path = job.add(storey, Kind::Room, name)?;
        building::check_room(&path, Kind::Room, &room)?;
        job.put(&path, room)?;
        // A space has one room (call 533): a second would have no size, and its walls do close round it.
        if let Some(there) = building::rooms_in_another(job).remove(&path) {
            let name = job.find(&there).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or(there);
            return Err(format!("{name} is already in this space. Part it with a wall or a room line first"));
        }
        price_as_drawn(job, &path)?;
        Ok(path)
    })
}

/// Room lines along `points` (in feet, on the plan): each pair of points that follow one
/// another is one room line. A room line bounds the rooms of its level where no wall
/// stands (call 152; BIMCraft's `room_separator` command, `commands.rs:6938`, one line
/// for each pair of points).
pub fn room_lines(job: &mut Job, storey: &str, points: &[P2], how: Entered) -> Result<Vec<String>, String> {
    all_or_nothing(job, |job| {
        storey_of(job, storey)?;
        if points.len() < 2 {
            return Err("a room line needs at least 2 points".into());
        }
        let had = building::room_outlines(job);
        let mut made = Vec::new();
        for pair in points.windows(2) {
            let line = crate::RoomLine { line: how.val([pair[0], pair[1]], "ft") };
            let path = add_called(job, storey, Kind::RoomLine, "room line", 1, false)?;
            building::check_room_line(&path, Kind::RoomLine, &line)?;
            job.put(&path, line)?;
            made.push(path);
        }
        // Drawn through a room's own point, it leaves the room one side of it. Where the point falls in neither, the line is not taken.
        let after = building::room_outlines(job);
        if let Some(lost) = had.iter().filter(|(path, _)| !after.contains_key(*path)).map(|(path, _)| path.clone()).min_by_key(|p| crate::trim::path_number(p)) {
            return Err(format!("it goes through {}'s own point and leaves the room no side: draw it to one side of the point", called_by(job, &lost)));
        }
        Ok(made)
    })
}

/// What a person calls a thing: its name, else its path.
fn called_by(job: &mut Job, path: &str) -> String {
    job.find(path).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| path.to_string())
}

/// What room lines just drawn did to the rooms (538E): a room whose own point one goes through keeps the side its point is on, and each
/// side of one that is in no room is asked for, with its area and a place in it.
pub fn room_lines_part_said(job: &mut Job, made: &[String]) -> Vec<String> {
    let lines: Vec<(String, [P2; 2])> = made.iter().filter_map(|path| Some((path.clone(), job.find(path).and_then(|e| job.world.get::<crate::RoomLine>(e))?.line_ft()?))).collect();
    let mut q = job.world.query::<(&Node, &crate::Room)>();
    let rooms: Vec<(String, String, Option<String>, P2)> = q.iter(&job.world).filter_map(|(n, r)| Some((n.path.clone(), n.name.clone(), n.parent.clone(), r.point_ft()?))).collect();
    let areas: std::collections::HashMap<String, f64> = room_figures(job).into_iter().filter_map(|r| Some((r.path, r.area?))).collect();
    let mut out = Vec::new();
    for (path, [a, b]) in &lines {
        let level = job.find(path).and_then(|e| job.world.get::<Node>(e)).and_then(|n| n.parent.clone());
        for (room, name, _, at) in rooms.iter().filter(|r| r.2 == level) {
            if crate::geom::point_to_segment(*at, *a, *b) <= crate::check::FIT_TOLERANCE_FT {
                out.extend(areas.get(room).map(|sf| format!("{} goes through {name}'s own point: {name} is now the {} SF on one side of it", called_by(job, path), crate::view::figure(*sf, 2))));
            }
        }
    }
    for space in building::in_no_room(job).into_iter().filter(|s| s.round.iter().any(|p| made.contains(p))) {
        out.push(building::in_no_room_said(job, &space));
    }
    out
}

/// What to say of room lines just drawn, each end that meets no wall and no other room
/// line of its level: "its end at x,y meets no wall and no room line: it parts nothing
/// until it does". One sentence for each such end; none when every end meets something.
pub fn room_lines_unreached_said(job: &mut Job, made: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for path in made {
        for p in building::room_line_unreached(job, path) {
            out.push(format!("{path}: its end at {},{} meets no wall and no room line: it parts nothing until it does", crate::view::num(p[0]), crate::view::num(p[1])));
        }
    }
    out
}

/// A room's figures as the model works them out: what a person reads of it in the takeoff (call 206 point 3).
#[derive(Clone, Debug, PartialEq)]
pub struct RoomFigures {
    pub path: String,
    pub name: String,
    /// The name of the level it is on.
    pub level: String,
    /// Its floor area in SF, where it has one.
    pub area: Option<f64>,
    /// Its receptacle outlets, where it has them.
    pub receptacles: Option<f64>,
}

/// Every room's floor area and receptacles now, the figures worked out again first.
pub fn room_figures(job: &mut Job) -> Vec<RoomFigures> {
    job.derive();
    let mut q = job.world.query::<(&Node, &Kind, Option<&Measure>)>();
    let mut rooms: Vec<(String, String, Option<String>, Option<f64>, Option<f64>)> = q
        .iter(&job.world)
        .filter(|(_, k, _)| **k == Kind::Room)
        .map(|(n, _, m)| (n.path.clone(), n.name.clone(), n.parent.clone(), m.and_then(|m| m.0.get("floor_area")).and_then(|d| d.value), m.and_then(|m| m.0.get("receptacles")).and_then(|d| d.value)))
        .collect();
    rooms.sort_by(|a, b| a.0.cmp(&b.0));
    rooms
        .into_iter()
        .map(|(path, name, parent, area, receptacles)| {
            let level = parent.and_then(|p| job.find(&p)).and_then(|e| job.world.get::<Node>(e)).map(|n| n.name.clone()).unwrap_or_default();
            RoomFigures { path, name, level, area, receptacles }
        })
        .collect()
}

/// A room whose figures are not what they were.
#[derive(Clone, Debug, PartialEq)]
pub struct RoomMoved {
    pub name: String,
    pub level: String,
    pub area: (Option<f64>, Option<f64>),
    pub receptacles: (Option<f64>, Option<f64>),
}

impl RoomMoved {
    /// The room, its area before and after and, if they moved, its receptacles: "living room (first floor): floor area 614.72
    /// SF before, 365.72 SF now; receptacles 10 before, 8 now".
    pub fn said(&self) -> String {
        let area = |v: Option<f64>| v.map(|x| format!("{} SF", crate::view::figure2(x))).unwrap_or_else(|| "no figure".to_string());
        let count = |v: Option<f64>| v.map(|x| format!("{}", crate::view::num(x))).unwrap_or_else(|| "no figure".to_string());
        let mut out = format!("{} ({}): floor area {} before, {} now", self.name, self.level, area(self.area.0), area(self.area.1));
        if self.receptacles.0 != self.receptacles.1 {
            out.push_str(&format!("; receptacles {} before, {} now", count(self.receptacles.0), count(self.receptacles.1)));
        }
        out
    }
}

/// The rooms that were in `before` whose figures are not the same in `after`, in the order they were: a figure moves when
/// it differs at the cent (the way a quantity is shown).
pub fn rooms_moved(before: &[RoomFigures], after: &[RoomFigures]) -> Vec<RoomMoved> {
    let cent = |v: Option<f64>| v.map(crate::lines::cents);
    before
        .iter()
        .filter_map(|b| {
            let a = after.iter().find(|a| a.path == b.path);
            let (area, receptacles) = match a {
                Some(a) => ((b.area, a.area), (b.receptacles, a.receptacles)),
                None => ((b.area, None), (b.receptacles, None)),
            };
            (cent(area.0) != cent(area.1) || receptacles.0 != receptacles.1).then(|| RoomMoved { name: b.name.clone(), level: b.level.clone(), area, receptacles })
        })
        .collect()
}
