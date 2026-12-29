//! The rules an entered component has to meet before the world will hold it. The same
//! checks run when a job is loaded and when a value is set, so there is one standard
//! and no way round it. Each returns a sentence an estimator can act on.

use crate::name::WORD;
use crate::components::*;
use crate::formula;
use crate::geom;
use crate::lines;
use crate::units;
use crate::value::Val;

// Every limit and tolerance here is in feet. Entered values are converted to feet before
// they are tested, so 0.01 ft is the same closeness whether the outline was entered in
// feet or in inches.

/// The eave has to sit on an outline edge to within this many feet (about 1/8 inch).
pub const FIT_TOLERANCE_FT: f64 = 0.01;
/// Plan coordinates beyond this are refused: far enough for any site, near enough that
/// a sixteenth of an inch is still exact in a 64-bit number.
pub const MAX_COORDINATE_FT: f64 = 1.0e6;
/// Steeper than this (87 degrees) is a wall, not a roof plane.
pub const MAX_PITCH: f64 = 240.0;
/// A footprint edge shorter than this (about 1/4 in) is a slip of the trace.
pub const MIN_FOOTPRINT_EDGE_FT: f64 = 0.02;
/// A footprint edge flatter than this is not a slope the roof can be solved from.
pub const MIN_FOOTPRINT_PITCH: f64 = 0.01;
/// A unit cost beyond this is a typing error, not a price.
pub const MAX_UNIT_COST: f64 = 1.0e9;

/// A set of plan coordinates: the basics, and a unit coordinates can be in.
fn coords_ok<T>(what: &str, v: &Val<T>) -> Result<(), String> {
    v.check_basics(what)?;
    units::coord_divisor(&v.unit).map(|_| ()).map_err(|why| format!("{what}: {why}"))
}

/// `p` is in feet.
fn point_ok(what: &str, p: P2) -> Result<(), String> {
    if p.iter().any(|x| !x.is_finite() || x.abs() > MAX_COORDINATE_FT) {
        return Err(format!("{what}: a coordinate is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way"));
    }
    Ok(())
}

fn text_ok(what: &str, v: &Val<String>) -> Result<(), String> {
    v.check(what, "")?;
    if v.value.as_ref().is_some_and(|s| s.trim().is_empty()) {
        return Err(format!("{what}: is blank; mark it Unknown if nobody has it"));
    }
    Ok(())
}

pub fn outline(path: &str, kind: Kind, o: &Outline) -> Result<(), String> {
    if !kind.is_area() {
        return Err(format!("{path}: {kind:#} cannot carry an outline; only a roof plane or a low-slope area can"));
    }
    coords_ok(&format!("{path} outline points"), &o.points)?;
    coords_ok(&format!("{path} eave line"), &o.eave)?;
    o.eave_height.check_length(&format!("{path} eave height"))?;
    let pts = o.points_ft();
    if let Some(pts) = &pts {
        for p in pts {
            point_ok(&format!("{path} outline"), *p)?;
        }
        if let Some(fault) = geom::outline_fault(pts) {
            return Err(format!("{path} outline: {fault}"));
        }
    }
    if let Some([a, b]) = o.eave_ft() {
        point_ok(&format!("{path} eave line"), a)?;
        point_ok(&format!("{path} eave line"), b)?;
        if let Some(pts) = &pts {
            eave_edge(pts, [a, b]).map_err(|why| format!("{path} eave line: {why}"))?;
        }
    }
    if o.eave_height.feet().is_some_and(|h| h.abs() > MAX_COORDINATE_FT) {
        return Err(format!("{path} eave height: is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way"));
    }
    Ok(())
}

/// The edge of the outline an eave line lies along. The plane's slope is measured from
/// this edge's own line, not from the eave line as typed, so a short or slightly crooked
/// eave entry cannot tilt the plane. Both arguments are in feet. The eave has to be the plane's low edge: no part of
/// the outline may lie on the other side of it, or the plane would fold.
pub fn eave_edge(pts: &[P2], eave: [P2; 2]) -> Result<[P2; 2], String> {
    let [a, b] = eave;
    if geom::dist(a, b) <= FIT_TOLERANCE_FT {
        return Err("has no length".into());
    }
    // The outline edges each end of the eave sits on. If one edge holds both, that is the
    // eave's edge. If not, the eave may span an edge traced in pieces: a straight run of
    // edges from one holding one end to one holding the other. A run counts as straight
    // only if every corner inside it is within the tolerance of the one line from the
    // run's start to its end, so small bends cannot add up into a curve.
    let n = pts.len();
    let on = |x: P2, i: usize| geom::point_to_segment(x, pts[i], pts[(i + 1) % n]) <= FIT_TOLERANCE_FT;
    let a_edges: Vec<usize> = (0..n).filter(|&i| on(a, i)).collect();
    let b_edges: Vec<usize> = (0..n).filter(|&i| on(b, i)).collect();
    let mut candidates: Vec<[P2; 2]> = a_edges.iter().filter(|i| b_edges.contains(i)).map(|&i| [pts[i], pts[(i + 1) % n]]).collect();
    for &i in &a_edges {
        for &j in &b_edges {
            for (start, end) in [(i, j), (j, i)] {
                let steps = (end + n - start) % n;
                if steps == 0 || steps >= n - 1 {
                    continue;
                }
                let (p, q) = (pts[start], pts[(end + 1) % n]);
                let straight = (1..=steps).all(|k| geom::point_to_segment(pts[(start + k) % n], p, q) <= FIT_TOLERANCE_FT);
                if straight && geom::point_to_segment(a, p, q) <= FIT_TOLERANCE_FT && geom::point_to_segment(b, p, q) <= FIT_TOLERANCE_FT {
                    candidates.push([p, q]);
                }
            }
        }
    }
    candidates.sort_by(|x, y| geom::dist(y[0], y[1]).total_cmp(&geom::dist(x[0], x[1])));
    let Some(&edge) = candidates.first() else {
        return Err("does not lie along any one edge of the outline".into());
    };
    // Several candidates are fine if they are pieces of the same straight line; the
    // longest stands for them. If they are different lines, the eave is too short to say.
    let same_line = |c: &[P2; 2]| c.iter().all(|x| geom::point_to_line(*x, edge[0], edge[1]).is_some_and(|d| d <= FIT_TOLERANCE_FT));
    if !candidates.iter().all(same_line) {
        return Err("is too short to tell which edge of the outline it lies along".into());
    }
    let all = pts;
    let offsets: Vec<f64> = all.iter().filter_map(|p| geom::signed_offset(*p, edge[0], edge[1])).collect();
    let (lo, hi) = offsets.iter().fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)));
    if lo < -FIT_TOLERANCE_FT && hi > FIT_TOLERANCE_FT {
        return Err("part of the outline lies on the low side of it; the eave is the plane's lowest edge, and the plane rises one way from it".into());
    }
    Ok(edge)
}

/// A footprint goes on a Roof: an outline that makes sense, an eave height, and a rise for
/// every edge.
pub fn footprint(path: &str, kind: Kind, f: &Footprint) -> Result<(), String> {
    if kind != Kind::Roof {
        return Err(format!("{path}: {kind:#} cannot carry a footprint; only a Roof can"));
    }
    coords_ok(&format!("{path} footprint points"), &f.points)?;
    f.eave_height.check_length(&format!("{path} eave height"))?;
    if f.eave_height.feet().is_some_and(|h| h.abs() > MAX_COORDINATE_FT) {
        return Err(format!("{path} eave height: is not a place a job can have: it is not a figure, or it is more than 1,000,000 ft either way"));
    }
    if let Some(x) = &f.overhang {
        x.check_length(&format!("{path} overhang"))?;
        if x.feet().is_some_and(|x| !(0.0..=MAX_COORDINATE_FT).contains(&x)) {
            return Err(format!("{path} overhang: is a length out from the walls, zero or more"));
        }
    }
    if let Some(x) = &f.height_above_plate {
        x.check_length(&format!("{path} height above plate"))?;
        if x.feet().is_some_and(|x| !(0.0..=MAX_COORDINATE_FT).contains(&x)) {
            return Err(format!("{path} height above plate: is a length up from the plate, zero or more"));
        }
    }
    if let Some(pts) = f.points_ft() {
        for p in &pts {
            point_ok(&format!("{path} footprint"), *p)?;
        }
        if let Some(fault) = geom::outline_fault(&pts) {
            return Err(format!("{path} footprint: {fault}"));
        }
        if f.edges.len() != pts.len() {
            return Err(format!("{path} footprint: has {} points and {} edge rises; each edge, from one point to the next, has one", pts.len(), f.edges.len()));
        }
        // A footprint the roof is solved from has to be clean: an edge too short to be a
        // wall, or a corner a hair off straight, each makes planes and hips of its own.
        let n = pts.len();
        // Short edges first: a short edge also puts its ends a hair off the line through
        // their neighbours, and the short edge is the cause.
        for i in 0..n {
            let len = geom::dist(pts[i], pts[(i + 1) % n]);
            if len < MIN_FOOTPRINT_EDGE_FT {
                return Err(format!("{path} footprint: edge {} is {:.4} ft long; an edge under {MIN_FOOTPRINT_EDGE_FT} ft (about 1/4 in) is a slip of the trace, not a wall. Take one of its points out", i + 1, len));
            }
        }
        for i in 0..n {
            let (a, b, c) = (pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
            let off = geom::point_to_segment(b, a, c);
            if off > 1e-9 && off <= FIT_TOLERANCE_FT {
                return Err(format!("{path} footprint: point {} is {:.4} ft off the straight line between its neighbours; a kink that small would get a hip or a valley of its own. Put it on the line, or take it out", (i + 1) % n + 1, off));
            }
        }
    }
    for (i, e) in f.edges.iter().enumerate() {
        let what = format!("{path} footprint edge {}", i + 1);
        match e.value {
            Some(Rise::Gable) => e.check(&what, "")?,
            Some(Rise::Pitch(x)) => {
                e.check(&what, U_PITCH)?;
                if !x.is_finite() || x <= 0.0 {
                    return Err(format!("{what}: a sloping edge has a pitch above zero; an edge that does not slope is a gable"));
                }
                if x > MAX_PITCH {
                    return Err(format!("{what}: {x} in 12 is steeper than {MAX_PITCH} in 12, which is a wall; make it a gable"));
                }
                if x < MIN_FOOTPRINT_PITCH {
                    return Err(format!("{what}: {x} in 12 is flat; a roof is solved from slopes of {MIN_FOOTPRINT_PITCH} in 12 or more, and a flat roof is a low-slope area"));
                }
            }
            None => {
                e.check_basics(&what)?;
                if e.unit != U_PITCH && !e.unit.is_empty() {
                    return Err(format!("{what}: its unit is {:?}; a pitch is in {U_PITCH:?} and a gable has none", e.unit));
                }
            }
        }
    }
    Ok(())
}

pub fn solved(path: &str, kind: Kind, s: &Solved) -> Result<(), String> {
    if !(kind.is_area() || kind.is_run()) {
        return Err(format!("{path}: {kind:#} is not something the solver makes"));
    }
    if s.from.trim().is_empty() {
        return Err(format!("{path}: is marked as solved but does not say from which roof"));
    }
    Ok(())
}

pub fn pitch(path: &str, kind: Kind, p: &Pitch) -> Result<(), String> {
    if !kind.is_area() {
        return Err(format!("{path}: {kind:#} cannot carry a pitch; only a roof plane or a low-slope area can"));
    }
    p.0.check(&format!("{path} pitch"), U_PITCH)?;
    if let Some(x) = p.0.value {
        if !x.is_finite() || x < 0.0 {
            return Err(format!("{path} pitch: must be zero or more"));
        }
        if x > MAX_PITCH {
            let shown = if x > 1.0e6 { format!("{x:e}") } else { format!("{x}") };
            return Err(format!("{path} pitch: {shown} in 12 is steeper than {MAX_PITCH} in 12, which is a wall, not a roof plane"));
        }
    }
    Ok(())
}

/// The drains on a low-slope area and the thickness at them (call 139). Whether each
/// drain is on the area's outline is the taper's to say, on its figures: the outline may
/// be read after this.
pub fn taper(path: &str, kind: Kind, t: &Taper) -> Result<(), String> {
    if kind != Kind::LowSlopeArea {
        return Err(format!("{path}: {kind:#} cannot take roof drains; only a low-slope area can"));
    }
    coords_ok(&format!("{path} drains"), &t.drains)?;
    if let Some(pts) = t.drains_ft() {
        if pts.is_empty() {
            return Err(format!("{path} drains: none given; a low-slope area with no drains has no taper record"));
        }
        for (i, p) in pts.iter().enumerate() {
            point_ok(&format!("{path} drains"), *p)?;
            // One drain typed twice would be counted, priced and laid out twice
            // (judged 2026-11-19): two drains closer than an inch are one.
            // Exactly an inch apart is two drains (judged 2026-11-19: 1/12 ft was refused).
            if pts[..i].iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 1.0 / 12.0 - 1.0e-9) {
                return Err(format!("{path} drains: the drain at {},{} is given twice (two drains closer than 1 in are one drain)", p[0], p[1]));
            }
        }
    }
    t.at_drain.check_length(&format!("{path} thickness at the drain"))?;
    if let Some(x) = t.at_drain.feet() {
        if x < 0.0 {
            return Err(format!("{path} thickness at the drain: must be zero or more"));
        }
        if x > 2.0 {
            return Err(format!("{path} thickness at the drain: {} in is more than 24 in of insulation at the low point; a thickness at the drain is given in inches, like 1/2 in", x * 12.0));
        }
    }
    Ok(())
}

/// Whether a kind of thing is built, and so can be existing, demolished or new.
pub fn takes_work(kind: Kind) -> bool {
    kind.is_area() || kind.is_run() || matches!(kind, Kind::Roof | Kind::Wall | Kind::Footing | Kind::Beam | Kind::Post | Kind::PadFooting | Kind::Door | Kind::Window | Kind::Opening | Kind::Floor | Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable | Kind::Fitting | Kind::Fixture | Kind::Furnishing | Kind::Equipment)
}

/// What the work does to a thing (call 148): on a thing that is built, with its source.
pub fn work(path: &str, kind: Kind, w: &Work) -> Result<(), String> {
    if !takes_work(kind) {
        return Err(format!("{path}: {kind:#} is not a thing that is built, so it is not existing, new or to demolish"));
    }
    w.status.check(&format!("{path} work"), "")
}

/// What is said of a wall's bearing and of what runs in it (call 160): of a wall only,
/// each with its source; the words in it are not empty.
pub fn hidden(path: &str, kind: Kind, h: &Hidden) -> Result<(), String> {
    if kind != Kind::Wall {
        return Err(format!("{path}: {kind:#} is not a wall; bearing and what is in the wall are said of a wall"));
    }
    if let Some(b) = &h.bearing {
        b.check(&format!("{path} bearing"), "")?;
    }
    if let Some(w) = &h.in_the_wall {
        w.check(&format!("{path} in the wall"), "")?;
        if w.value.as_ref().is_some_and(|t| t.trim().is_empty()) {
            return Err(format!("{path} in the wall: says nothing; write what runs in it (\"nothing\" if nothing does), or leave it unknown"));
        }
    }
    Ok(())
}

pub fn run(path: &str, kind: Kind, r: &Run) -> Result<(), String> {
    if !kind.is_run() {
        return Err(format!("{path}: {kind:#} cannot carry a line"));
    }
    coords_ok(&format!("{path} line ends"), &r.ends)?;
    if let Some([a, b]) = r.ends_ft() {
        point_ok(&format!("{path} line ends"), a)?;
        point_ok(&format!("{path} line ends"), b)?;
        if geom::dist(a, b) == 0.0 {
            return Err(format!("{path} line ends: the two ends are the same point"));
        }
    }
    if r.planes.iter().any(|p| p.trim().is_empty()) {
        return Err(format!("{path} line: names a plane with a blank path"));
    }
    if kind == Kind::Parapet && !r.planes.is_empty() {
        return Err(format!("{path} line: a parapet lies on no plane, but this one names {}", r.planes.join(", ")));
    }
    Ok(())
}

pub fn height(path: &str, kind: Kind, h: &Height) -> Result<(), String> {
    if kind != Kind::Parapet {
        return Err(format!("{path}: the height of a {} is not set this way. It is given when the thing is drawn, or comes from its level; what was measured on site is put on with `{WORD} measure`. Only a parapet carries a height of its own that is set here", kind.said()));
    }
    h.0.check_length(&format!("{path} height"))?;
    if h.0.feet().is_some_and(|x| x < 0.0) {
        return Err(format!("{path} height: must be zero or more"));
    }
    if h.0.feet().is_some_and(|x| x > MAX_COORDINATE_FT) {
        return Err(format!("{path} height: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft"));
    }
    Ok(())
}

pub fn condition(path: &str, c: &Condition) -> Result<(), String> {
    text_ok(&format!("{path} condition"), &c.0)
}

pub fn work_code(path: &str, w: &WorkCode) -> Result<(), String> {
    text_ok(&format!("{path} schedule code"), &w.wbs)
}

/// A cost line has to say what it is (and no two lines on one element say the same
/// thing), carry a formula that makes sense on this kind of element, use every value
/// entered on it, and be priced in the unit it comes out in, at a price that is not
/// negative.
/// An allowance is a rate, in dollars per SF or per LF, on the one figure a thing of its
/// kind is bought by.
pub fn allowance(path: &str, kind: Kind, a: &Allowance) -> Result<(), String> {
    let Some((figure, unit)) = kind.allowance_by() else {
        return Err(format!("{path}: {kind:#} cannot carry an allowance; it has no area or length a rate could be on"));
    };
    let what = format!("{path} allowance");
    a.rate.check(&what, &format!("$/{unit}")).map_err(|why| match figure {
        Some(figure) => format!("{why} (a {} is priced by its {}, in {unit})", kind.said(), crate::view::words(figure)),
        None => format!("{why} (an allowance on a {} is dollars each, in {unit})", kind.said()),
    })?;
    if a.rate.value.is_some_and(|x| !x.is_finite() || x < 0.0) {
        return Err(format!("{what}: must be zero or more"));
    }
    if a.rate.value.is_some_and(|x| x > MAX_UNIT_COST) {
        return Err(format!("{what}: is more than $1,000,000,000 a unit, which is not a price"));
    }
    Ok(())
}

pub fn cost(path: &str, kind: Kind, c: &Cost) -> Result<(), String> {
    // Cost lines are on what is built and on the job. A condition's lines are its recipe;
    // a material's cost is its price; a type is not a thing that is bought.
    if matches!(kind, Kind::Condition | Kind::RoomLine | Kind::Material | Kind::Type | Kind::System | Kind::Storey | Kind::Drawing | Kind::Prior | Kind::Bid) && !c.lines.is_empty() {
        return Err(format!("{path}: {kind:#} cannot carry cost lines; they go on what is built, or on the job for general conditions{}", if kind == Kind::Condition { " (an assembly's own lines are what it is)" } else { "" }));
    }
    c.code.check(&format!("{path} cost code"), "")?;
    if let Some(code) = &c.code.value {
        if code.scheme.trim().is_empty() || code.code.trim().is_empty() {
            return Err(format!("{path} cost code: needs both a scheme and a code; mark it Unknown if it has not been coded"));
        }
    }
    for (i, line) in c.lines.iter().enumerate() {
        if line.description.trim().is_empty() {
            return Err(format!("{path} cost line: has no description"));
        }
        if line.description != line.description.trim() {
            return Err(format!("{path} cost line {:?}: its description starts or ends with a space; a line is known by its description, and a space nobody can see makes two lines out of one", line.description));
        }
        if let Some(c) = line.description.chars().find(|c| c.is_control() || matches!(*c, '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202F}' | '\u{2060}'..='\u{2064}' | '\u{FEFF}')) {
            return Err(format!("{path} cost line {:?}: its description holds a character nobody can see (U+{:04X}); two lines could look the same and be different", line.description, c as u32));
        }
        let same = |a: &str, b: &str| a.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase() == b.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        if let Some(other) = c.lines[..i].iter().find(|other| same(&other.description, &line.description)) {
            return Err(format!("{path}: has two cost lines described as {:?} and {:?}; a line is known by its description, so each one on an element is different in more than capitals and spacing", other.description, line.description));
        }
        let what = format!("{path} cost line {:?}", line.description);

        if let Some(so) = &line.stretch_out {
            so.check_length(&format!("{what} stretch-out"))?;
            if so.feet().is_some_and(|x| x <= 0.0) {
                return Err(format!("{what} stretch-out: must be more than zero; it is the width of the flat sheet. Mark it Unknown if nobody has it"));
            }
            if so.feet().is_some_and(|x| x > MAX_COORDINATE_FT) {
                return Err(format!("{what} stretch-out: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft"));
            }
        }
        for (name, v) in &line.inputs {
            if let Some(fault) = lines::input_name_fault(kind, name) {
                return Err(format!("{what}: its input {fault}"));
            }
            let named = format!("{what} {name}");
            if v.unit.is_empty() {
                // A plain number: a count, a number of sides.
                v.check_basics(&named)?;
                match v.value {
                    None => {}
                    Some(units::Len::One(x)) if x.is_finite() && x.abs() <= MAX_UNIT_COST => {}
                    Some(units::Len::One(_)) => return Err(format!("{named}: is not a usable number")),
                    Some(units::Len::FtIn(_)) => return Err(format!("{named}: is a [feet, inches] pair with no unit; the unit for a pair is \"ft-in\"")),
                }
            } else if units::is_line_unit(&v.unit) {
                // A typed measure: a number of LF, SF, SQ, CY or EA, or of another unit a line is typed in, zero or more.
                v.check_basics(&named)?;
                match v.value {
                    None => {}
                    Some(units::Len::One(x)) if x.is_finite() && (0.0..=MAX_UNIT_COST).contains(&x) => {}
                    Some(_) => return Err(format!("{named}: is not a usable measure; it is a number of {}, zero or more", v.unit)),
                }
            } else {
                v.check_length(&named)?;
                if v.feet().is_some_and(|x| x.abs() > MAX_COORDINATE_FT) {
                    return Err(format!("{named}: is not a length a job can have: it is not a figure, or it is more than 1,000,000 ft"));
                }
            }
        }

        // The formula, read against this kind of element with no figures in it.
        let on = lines::On { kind, measure: None, height: None };
        let read = lines::read(&on, line).map_err(|why| format!("{what}: its quantity {:?} {why}", line.quantity))?;
        let used = formula::names(&read.expr);
        if line.stretch_out.is_some() && !used.iter().any(|n| n == lines::STRETCH_OUT) {
            return Err(format!("{what}: carries a stretch-out that its quantity, {:?}, does not use. A stretch-out turns a length (LF) into an area: give the quantity as a length times stretch_out, and the stretch-out with it, in one step (at the command line: set ... quantity \"plan_length * stretch_out\" --with \"stretch_out=19 1/2 in\")", line.quantity));
        }
        if let Some(unused) = line.inputs.keys().find(|k| !used.contains(k)) {
            return Err(format!("{what}: carries {unused:?}, which its quantity, {:?}, does not use; a value the formula does not read would sit on the line unused", line.quantity));
        }

        if let Some(w) = &line.waste {
            w.check(&format!("{what} waste"), "%")?;
            if w.value.is_some_and(|x| !x.is_finite() || !(0.0..=1000.0).contains(&x)) {
                return Err(format!("{what}: its waste has to be a percentage from 0 to 1000"));
            }
        }
        if let Some(o) = &line.order {
            if o.unit.is_empty() || o.unit.chars().any(char::is_whitespace) || o.unit.contains('/') || o.unit.contains('$') {
                return Err(format!("{what}: its order unit {:?} is not a usable name for what is bought (sheet, lb, box)", o.unit));
            }
            lines::order_multiplies(o, read.unit).map_err(|why| format!("{what}: {why}"))?;
            if o.unit == HOURS && o.round_up {
                return Err(format!("{what}: its hours are rounded up to whole hours; hours are not bought whole"));
            }
            o.factor.check_basics(&format!("{what} order factor"))?;
            if o.factor.value.is_some_and(|x| !x.is_finite() || x <= 0.0 || x > MAX_UNIT_COST) {
                return Err(if o.unit == HOURS { format!("{what}: its production rate has to be more than nothing (and no more than a billion)") } else { format!("{what}: its order conversion has to be more than zero (and no more than a billion)") });
            }
        }

        if let Some(m) = &line.made_of {
            // Ordered and priced as the material it names is (call 384): it carries neither itself.
            if line.of_material {
                return Err(format!("{what}: is made of {m:?} and also of the element's material; a line is made of one or the other"));
            }
            if m.trim().is_empty() {
                return Err(format!("{what}: is made of a material it does not name"));
            }
            if line.order.is_some() {
                return Err(format!("{what}: is made of {m:?} and also carries an order factor; how it is ordered is the material's"));
            }
            if !CostLine::is_no_price_of_its_own(&line.unit_cost) {
                return Err(format!("{what}: is made of {m:?} and also carries a unit cost; its price is the material's: give it there, in the price list"));
            }
            if line.class != Some(Class::Material) {
                return Err(format!("{what}: is made of {m:?}, so its cost type is Material"));
            }
        } else if line.of_material {
            // Ordered and priced as the element's material is: it carries neither itself.
            if line.order.is_some() {
                return Err(format!("{what}: is made of the element's material and also carries an order factor; how it is ordered is the material's"));
            }
            if !CostLine::is_no_price_of_its_own(&line.unit_cost) {
                return Err(format!("{what}: is made of the element's material and also carries a unit cost; its price is the material's, or its item's: give the price there (a price list brought in, or the material's own price), not on the line"));
            }
            if line.class != Some(Class::Material) {
                return Err(format!("{what}: is made of the element's material, so its cost type is Material"));
            }
        } else {
            if CostLine::is_no_price_of_its_own(&line.unit_cost) {
                return Err(format!("{what}: has no unit cost; a line carries one (marked Unknown until it is entered) unless it is made of the element's material"));
            }
            let unit = lines::priced_in(line, read.unit);
            line.unit_cost.check(&format!("{what} unit cost"), &format!("$/{unit}"))?;
            if line.unit_cost.value.is_some_and(|x| !x.is_finite() || x < 0.0) {
                return Err(format!("{what} unit cost: must be zero or more"));
            }
            if line.unit_cost.value.is_some_and(|x| x > MAX_UNIT_COST) {
                return Err(format!("{what} unit cost: is more than $1,000,000,000 a unit, which is not a price"));
            }
        }
        // A class says what the line is, and the line has to be that. In-house work is in
        // hours, by a production rate; nothing else is.
        if let Some(class) = line.class {
            match (class.in_hours(), line.in_hours()) {
                (true, false) => return Err(format!("{what}: is {}, which is in-house work, and is not in hours; add the line with no cost type, give it a production rate (set <thing> order \"40 SF/{HOURS}\" --line \"<line>\"), then its cost type, and dollars an hour as its unit cost", class.title())),
                (false, true) if class == Class::Subcontract => return Err(format!("{what}: is Subcontract and carries a production rate; a subcontractor's work is a quantity and a price, and in-house work is Labor, Fabrication or Supervision")),
                (false, true) => return Err(format!("{what}: is {} and is in hours; a line in hours is Labor, Fabrication or Supervision", class.title())),
                _ => {}
            }
        }
        if let Some(trade) = &line.crew {
            if !crate::crews::is_crews(line) {
                return Err(format!("{what}: names a trade ({trade}), and only a Labor line in hours has a crew"));
            }
            crate::crews::trade_name(trade).map_err(|why| format!("{what}: {why}"))?;
        }
        if line.off && line.class != Some(Class::Labor) {
            return Err(format!("{what}: is switched off, and only a Labor line can be"));
        }
    }
    Ok(())
}

/// What an element is made of is a material's name.
pub fn made_of(path: &str, kind: Kind, m: &MadeOf) -> Result<(), String> {
    if matches!(kind, Kind::Job | Kind::Condition | Kind::Material | Kind::Type | Kind::System | Kind::Storey | Kind::Drawing | Kind::Prior | Kind::Bid) {
        return Err(format!("{path}: {kind:#} is not made of a material"));
    }
    text_ok(&format!("{path} material"), &m.0)
}

/// How a material is bought and what it costs: an order factor that is a usable number
/// in a unit like `lb/SF`, and prices, each in dollars for the unit it is bought in.
pub fn supply(path: &str, kind: Kind, s: &Supply) -> Result<(), String> {
    // A material, or an item (a Type), which is its own entry in the price list (call 196).
    if !matches!(kind, Kind::Material | Kind::Type) {
        return Err(format!("{path}: {kind:#} cannot carry a material's supply; only a Material element or an item can"));
    }
    let mut per = None;
    if let Some(o) = &s.order {
        if o.unit.is_empty() || o.unit.chars().any(char::is_whitespace) || o.unit.contains('/') || o.unit.contains('$') {
            return Err(format!("{path}: its order unit {:?} is not a usable name for what is bought (sheet, lb, box)", o.unit));
        }
        if is_hours(&o.unit) {
            return Err(format!("{path}: a material is not bought by the hour"));
        }
        let (a, b) = o.factor.unit.split_once('/').unwrap_or(("", ""));
        if is_hours(a) || is_hours(b) {
            return Err(format!("{path}: its order factor is in {:?}; a material is not ordered by the hour", o.factor.unit));
        }
        if !((a == o.unit && !b.is_empty() && b != o.unit) || (b == o.unit && !a.is_empty() && a != o.unit)) {
            return Err(format!("{path}: its order factor is in {:?}; for a material bought by the {} it is so many {} to the unit it is measured in (\"{}/SF\") or the other way up (\"SF/{}\")", o.factor.unit, o.unit, o.unit, o.unit, o.unit));
        }
        o.factor.check_basics(&format!("{path} order factor"))?;
        if o.factor.value.is_some_and(|x| !x.is_finite() || x <= 0.0 || x > MAX_UNIT_COST) {
            return Err(format!("{path}: its order conversion has to be more than zero (and no more than a billion)"));
        }
        per = Some(format!("$/{}", o.unit));
    }
    let price = |what: &str, v: &Val<f64>, per: &mut Option<String>| -> Result<(), String> {
        let ok = v.unit.strip_prefix("$/").is_some_and(|u| !u.is_empty() && !u.contains('/') && !u.contains('$') && !u.chars().any(char::is_whitespace));
        if !ok {
            return Err(format!("{what}: its unit is {:?}; a price is dollars for a unit, like \"$/lb\" or \"$/SF\"", v.unit));
        }
        if v.unit.strip_prefix("$/").is_some_and(is_hours) {
            return Err(format!("{what}: a material is not bought by the hour"));
        }
        let wanted = per.get_or_insert_with(|| v.unit.clone()).clone();
        v.check(what, &wanted)?;
        if v.value.is_some_and(|x| !x.is_finite() || x < 0.0) {
            return Err(format!("{what}: must be zero or more"));
        }
        if v.value.is_some_and(|x| x > MAX_UNIT_COST) {
            return Err(format!("{what}: is more than $1,000,000,000 a unit, which is not a price"));
        }
        Ok(())
    };
    price(&format!("{path} price"), &s.price, &mut per)?;
    for (i, (supplier, quote)) in s.quotes.iter().enumerate() {
        if supplier.trim().is_empty() || supplier != supplier.trim() || supplier.chars().any(char::is_control) {
            return Err(format!("{path}: a quote is from {supplier:?}, which is not a usable name for a supplier"));
        }
        // One supplier is one name: two that differ only in capitals or spacing are one
        // supplier written two ways, and would stand in two columns.
        if let Some((other, _)) = s.quotes.iter().take(i).find(|(other, _)| same_name(other, supplier)) {
            return Err(format!("{path}: has quotes from {other:?} and {supplier:?}; a supplier is known by its name, so two are different in more than capitals and spacing"));
        }
        price(&format!("{path} quote from {supplier:?}"), quote, &mut per)?;
    }
    for (size, v) in &s.price_by_size {
        price(&format!("{path} price, {}", crate::pricelist::size_said(size)), v, &mut per)?;
    }
    for (supplier, sizes) in &s.quotes_by_size {
        for (size, v) in sizes {
            price(&format!("{path} quote from {supplier:?}, {}", crate::pricelist::size_said(size)), v, &mut per)?;
        }
    }
    if let Some((supplier, against)) = s.held.iter().find(|(_, a)| ![crate::components::HELD_JOBS, crate::components::HELD_YARDS].contains(&a.as_str())) {
        return Err(format!("{path}: the quote from {supplier:?} is held against {against:?}, which is neither the job's price nor the yards'"));
    }
    Ok(())
}

/// Whether two names are the same but for capitals, spacing and a full stop at the end:
/// "Copper, 16 oz", "copper,16 OZ" and "Copper, 16 oz." are one name.
pub fn same_name(a: &str, b: &str) -> bool {
    plain_name(a) == plain_name(b)
}

/// A name as `same_name` compares it: two names are one where these are equal. For
/// looking many names up at once (a price list of thousands of rows) without working
/// each pair out again.
pub fn plain_name(name: &str) -> String {
    // What parts words is not part of the name: a comma, a hyphen, a full stop, a run of
    // spaces. A stroke stays (1/2), and so does a point or a comma between two figures
    // (1.5, 1,200). A figure and the letters beside it are two words: "16oz" is "16 oz"
    // and "2x4" is "2 x 4". So "Copper, 16 oz", "copper 16oz." and "COPPER-16 OZ" are one
    // name; "Pipe 1 1/2 in" and "Pipe 11/2 in" are two, and so are "a.b" and "ab".
    {
        let s = name;
        let chars: Vec<char> = s.to_lowercase().chars().collect();
        let mut out = String::new();
        for (i, c) in chars.iter().enumerate() {
            let figure_each_side = i > 0 && chars[i - 1].is_ascii_digit() && chars.get(i + 1).is_some_and(char::is_ascii_digit);
            match c {
                '.' | ',' if figure_each_side => out.push(*c),
                '.' | ',' | '-' | '_' => out.push(' '),
                c => {
                    // A figure next to a letter: two words.
                    if let Some(last) = out.chars().last() {
                        if (last.is_ascii_digit() && c.is_alphabetic()) || (last.is_alphabetic() && c.is_ascii_digit()) {
                            out.push(' ');
                        }
                    }
                    out.push(*c);
                }
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

/// Whether a unit is the hour, or any other measure of time, however it is written: a
/// material is bought by weight, by size or by the piece, never by time.
pub fn is_hours(unit: &str) -> bool {
    // Each word of the unit, in small letters: "crew-day" is crew and day, "lb/workhour"
    // is asked about "workhour" alone by whoever calls this with the part after the stroke.
    let lower = unit.to_ascii_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_ascii_alphabetic()).filter(|w| !w.is_empty()).collect();
    // A word that is a measure of time, or ends in one (workhour, manweek, crewday), or is
    // one of the short forms an estimate writes labor in (MH, LH, WH: man, labor, work hour).
    const TIMES: [&str; 22] = ["hr", "hrs", "hour", "hours", "min", "mins", "minute", "minutes", "sec", "secs", "second", "seconds", "day", "days", "shift", "shifts", "week", "weeks", "wk", "wks", "month", "months"];
    const SHORT: [&str; 12] = ["h", "mh", "mhr", "mhrs", "lh", "lhr", "wh", "whr", "md", "cd", "yr", "yrs"];
    let all: String = words.concat();
    words.iter().any(|w| TIMES.iter().any(|t| w.ends_with(t) && (w.len() == t.len() || w.len() >= t.len() + 3)) || SHORT.contains(w) || matches!(*w, "year" | "years"))
        || TIMES.iter().any(|t| all.ends_with(t) && all.len() >= t.len() + 3 && ["man", "men", "crew", "work", "labor", "labour", "person", "worker"].iter().any(|who| all.starts_with(who)))
}

/// Overhead and profit are percentages, on the job.
pub fn markup(path: &str, kind: Kind, m: &Markup) -> Result<(), String> {
    if kind != Kind::Job {
        return Err(format!("{path}: overhead and profit are the job's; {kind:#} cannot carry them"));
    }
    for (what, v) in [("overhead", &m.overhead), ("profit", &m.profit)] {
        let what = format!("{path} {what}");
        v.check(&what, "%")?;
        if v.value.is_some_and(|x| !x.is_finite() || !(0.0..=1000.0).contains(&x)) {
            return Err(format!("{what} has to be a percentage from 0 to 1000"));
        }
    }
    Ok(())
}

/// A condition's recipe has to say what kinds of element it is for, and its lines have
/// to make sense on each of them.
pub fn recipe(path: &str, kind: Kind, t: &Recipe) -> Result<(), String> {
    if kind != Kind::Condition {
        return Err(format!("{path}: {kind:#} cannot carry an assembly's lines as an assembly; only an assembly can"));
    }
    if t.applies_to.is_empty() {
        return Err(format!("{path}: the assembly does not say what it goes on"));
    }
    for (i, k) in t.applies_to.iter().enumerate() {
        // An assembly goes on anything that is built, in any division, and on the job
        // itself (its general requirements). It was once the roof's alone.
        let built = k.is_area() || k.is_run() || matches!(k, Kind::Job | Kind::Roof | Kind::Wall | Kind::Footing | Kind::Beam | Kind::Post | Kind::PadFooting | Kind::Door | Kind::Window | Kind::Opening | Kind::Floor | Kind::Room | Kind::Duct | Kind::Pipe | Kind::Conduit | Kind::Cable | Kind::Fitting | Kind::Fixture | Kind::Furnishing | Kind::Equipment);
        if !built {
            return Err(format!("{path}: an assembly goes on what is built (a wall, a floor, a room, a door, a window, a roof plane or line, a duct, a pipe, a fixture, a furnishing) or on the job, not on a {}", k.said()));
        }
        if t.applies_to[..i].contains(k) {
            return Err(format!("{path}: names {k} twice in what it applies to"));
        }
        cost(&format!("{path} (applied to a {})", k.said()), *k, &t.cost)?;
    }
    // The stretch-out belongs to the detail, so a recipe never carries one. Anything else
    // a recipe states (a number of sides, a waste, a price) goes onto the element with the
    // recipe's status and source, where it can be seen.
    if let Some(line) = t.cost.lines.iter().find(|l| l.stretch_out.as_ref().is_some_and(|so| so.value.is_some())) {
        return Err(format!("{path} recipe line {:?}: carries a stretch-out. A stretch-out belongs to the detail it is bent for, not to a recipe; leave it Unknown here and enter it on the element", line.description));
    }
    if t.cost.lines.is_empty() {
        return Err(format!("{path}: the assembly has no lines; applying it would do nothing"));
    }
    Ok(())
}

pub fn job_info(path: &str, j: &JobInfo) -> Result<(), String> {
    if j.length_unit != U_LENGTH {
        if j.length_unit.trim().is_empty() {
            return Err(format!("{path}: the job's length unit is blank; derived lengths are worked out in {U_LENGTH:?}"));
        }
        return Err(format!("{path}: the job's length unit {}; derived lengths are worked out in {U_LENGTH:?} only (LF, SF, SQ), and each entered value carries its own unit", units::refuse_length_unit(&j.length_unit, "\"ft\"")));
    }
    Ok(())
}

/// A bid (`pl::bid`, call 440): who it is from, a scope a request is cut to, figures of nothing or more, and each priced
/// row kept as the one amount it comes to, with the unit price beside it where that is what he wrote.
pub fn bid(path: &str, kind: Kind, b: &Bid) -> Result<(), String> {
    use crate::view::money;
    if kind != Kind::Bid {
        return Err(format!("{path}: {kind:#} cannot carry a bid; only a bid can"));
    }
    if b.from.trim().is_empty() {
        return Err(format!("{path}: a bid says who it is from"));
    }
    match &b.scope {
        BidScope::System(name) if name.trim().is_empty() => return Err(format!("{path}: its bid is on a system with no name")),
        BidScope::Class(c) if *c != Class::Subcontract => return Err(format!("{path}: a bid is on a division, on a system, or on the lines of cost type Subcontract, not {}", c.title())),
        _ => {}
    }
    let usable = |what: &str, x: f64| -> Result<(), String> {
        if x < 0.0 {
            return Err(format!("{path}: {what} is under zero"));
        }
        if !x.is_finite() || x > MAX_UNIT_COST {
            return Err(format!("{path}: {what} is more than $1,000,000,000, which is not a price"));
        }
        Ok(())
    };
    // Awarded or declined, a bid says how sure that is and where it is from (call 499); one only submitted has neither.
    match (&b.decided, b.status) {
        (None, BidStatus::Submitted) => {}
        (Some(d), BidStatus::Awarded | BidStatus::Declined) if d.status != crate::value::Status::Unknown && !d.source.trim().is_empty() => {}
        _ => return Err(format!("{path}: a bid awarded or declined is Known or Assumed and says where that is from, and one submitted says neither")),
    }
    if b.carried && (b.status != BidStatus::Awarded || b.total.as_ref().is_none_or(|t| t.value.is_none())) {
        return Err(format!("{path}: a bid is in the price only where it is awarded and has a total"));
    }
    for s in &b.sums {
        usable(&format!("the figure on {:?}", s.words), s.amount)?;
    }
    if let Some(t) = &b.total {
        t.check(&format!("{path} total"), "$")?;
        usable("its total", t.value.unwrap_or(0.0))?;
    }
    for r in &b.rows {
        if r.on.trim().is_empty() || r.line.trim().is_empty() {
            return Err(format!("{path}: a row of the bid does not say what it is on"));
        }
        for x in [r.unit_price, r.amount].into_iter().flatten() {
            usable(&format!("the figure on {:?}", r.line), x)?;
        }
        if r.excluded && (r.unit_price.is_some() || r.amount.is_some()) {
            return Err(format!("{path}: {:?} is left out of the bid and has a price", r.line));
        }
        match (r.unit_price, r.amount, r.quantity) {
            (Some(_), None, _) => return Err(format!("{path}: {:?} has a Unit price and no Amount", r.line)),
            // An Amount given to the whole dollar is his price (call 468).
            (Some(p), Some(a), Some(q)) if (lines::cents(p * q) - a).abs() > 0.011 && !(a.fract() == 0.0 && (lines::cents(p * q) - a).abs() <= 0.5) => {
                return Err(format!("{path}: {:?}: {} {} at {} is {}, and the Amount says {}", r.line, crate::view::num(q), r.unit, crate::bids::a_price(p), money(lines::cents(p * q)), money(a)));
            }
            _ => {}
        }
    }
    for o in &b.own {
        if o.words.trim().is_empty() {
            return Err(format!("{path}: a row of their own does not say what it is"));
        }
        // A deduct, or an alternate that takes off, is under zero (call 481).
        usable(&format!("the figure on {:?}", o.words), o.amount.abs())?;
    }
    if b.unread.iter().any(|w| w.trim().is_empty()) {
        return Err(format!("{path}: a thing on their sheet that was not read has no words"));
    }
    if b.whole && (b.total.is_none() || !b.own.is_empty() || !b.unread.is_empty() || b.rows.iter().any(|r| r.amount.is_some() || r.excluded)) {
        return Err(format!("{path}: its Total is said to be for the whole request, and more than one Total is written on it"));
    }
    Ok(())
}

/// The job's bids together: a bid holds what was bid, and one name has one bid on one scope (call 440).
pub fn bids(job: &mut crate::Job) -> Result<(), String> {
    let mut seen: Vec<(String, BidScope)> = Vec::new();
    let mut q = job.world.query::<(&Node, &Kind, Option<&Bid>)>();
    for (node, _, bid) in q.iter(&job.world).filter(|(_, k, _)| **k == Kind::Bid) {
        let Some(b) = bid else { return Err(format!("{}: a bid with nothing in it: who it is from and what it is on", node.path)) };
        let key = (plain_name(&b.from), b.scope.clone());
        if seen.contains(&key) {
            return Err(format!("{}: two bids from {} on {}; one name has one bid on one scope", node.path, b.from, b.scope.said()));
        }
        seen.push(key);
    }
    Ok(())
}

/// How far short of another wall's side a wall may stop and be said to have been meant to reach it, in feet (contract 542B).
pub const STOPS_SHORT_FT: f64 = 4.0;

/// Each wall that stops short of the wall it points at (contract 542B point 4): on a level whose walls close, one with an
/// end no wall meets, and another wall's side within `STOPS_SHORT_FT` of it straight on. Its path, and the sentence, with
/// the gap to the near face: "wall 7 stops 3 ft 6 in short of wall 2". A note: a wall may end free on purpose.
pub fn stops_short(job: &mut crate::Job) -> Vec<(String, String)> {
    let gone = crate::components::demolished(&mut job.world);
    let mut all = crate::carries::bodies(job);
    all.retain(|b| !gone.contains(&b.path) && geom::dist(b.line[0], b.line[1]) > FIT_TOLERANCE_FT);
    all.sort_by(|a, b| a.path.cmp(&b.path));
    let mut found: Vec<(String, String, String, f64)> = Vec::new();
    for w in &all {
        let long = geom::dist(w.line[0], w.line[1]);
        for (from, end) in [(w.line[1], w.line[0]), (w.line[0], w.line[1])] {
            let way = [(end[0] - from[0]) / long, (end[1] - from[1]) / long];
            // What stands straight on from the end, nearest first: how far its near face is, and whether that is its side.
            let mut nearest: Option<(f64, Option<&str>)> = None;
            let mut met = false;
            for o in all.iter().filter(|o| o.path != w.path && o.storey == w.storey && o.base < w.top && w.base < o.top) {
                let length = geom::dist(o.line[0], o.line[1]);
                let (s, off) = crate::editing::along_and_off(o.line, end);
                let (right, reach) = (o.ext - o.thick, o.thick / 2.0 + FIT_TOLERANCE_FT);
                let beside = (right - FIT_TOLERANCE_FT..=o.ext + FIT_TOLERANCE_FT).contains(&off);
                if beside && (-reach..=length + reach).contains(&s) {
                    met = true;
                    break;
                }
                let u = [(o.line[1][0] - o.line[0][0]) / length, (o.line[1][1] - o.line[0][1]) / length];
                let (into, on) = (u[0] * way[1] - u[1] * way[0], u[0] * way[0] + u[1] * way[1]);
                let hit = if into.abs() > 0.05 {
                    let far = (if into > 0.0 { right - off } else { o.ext - off }) / into;
                    (-reach..=length + reach).contains(&(s + on * far)).then_some((far, Some(o.path.as_str())))
                } else {
                    // In line with it: the end of the next piece of one line of wall, not a side.
                    beside.then_some((if on > 0.0 { -s } else { s - length }, None))
                };
                if let Some((far, side)) = hit.filter(|h| h.0 > FIT_TOLERANCE_FT) {
                    if nearest.is_none_or(|n| far < n.0) {
                        nearest = Some((far, side));
                    }
                }
            }
            if let Some((gap, Some(side))) = nearest.filter(|n| !met && n.0 <= STOPS_SHORT_FT + FIT_TOLERANCE_FT) {
                found.push((w.path.clone(), side.to_string(), w.storey.clone(), gap));
            }
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    let mut closed: std::collections::HashMap<String, bool> = Default::default();
    for (_, _, level, _) in &found {
        if !closed.contains_key(level) {
            let closes = crate::building::floor_outlines(job, level).is_ok_and(|o| !o.is_empty());
            closed.insert(level.clone(), closes);
        }
    }
    let names = crate::editing::names_of_walls(job);
    let called = |p: &str| names.get(p).cloned().unwrap_or_else(|| p.to_string());
    let said = |(path, side, _, gap): (String, String, String, f64)| {
        let sentence = format!("{} stops {} short of {}", called(&path), crate::units::length_said(gap), called(&side));
        (path, sentence)
    };
    found.into_iter().filter(|f| closed[&f.2]).map(said).collect()
}
