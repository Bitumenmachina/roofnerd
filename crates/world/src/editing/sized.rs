//! A run given another size (contract 496T): a duct's round, by its diameter, or rectangular, width by height; a pipe's by
//! its nominal size; a conduit's by its trade size. A run's size is its type's, so the run is given the type of that size.
//! Ours.

use super::slide::node_of;
use super::stretch::tidy;
use super::taped::fittings_keep_said;
use super::*;
use crate::building::{network, Connectors, Fitting, FittingKind};

/// Whether a run is one a size is given to: a duct, a pipe or a conduit.
pub fn takes_size(kind: Kind) -> bool {
    matches!(kind, Kind::Duct | Kind::Pipe | Kind::Conduit)
}

/// A size as it is typed: across and, for a rectangular one, deep.
fn read_size(kind: Kind, typed: &str) -> Result<(String, Option<String>), String> {
    let lower = typed.trim().to_ascii_lowercase().replace('×', "x");
    let (text, round) = match lower.strip_suffix("round") {
        Some(rest) => (rest.trim().to_string(), true),
        None => (lower, false),
    };
    let sides: Vec<&str> = text.split('x').map(str::trim).collect();
    match sides.as_slice() {
        [across] => Ok((across.to_string(), None)),
        _ if kind == Kind::Pipe => Err(format!("{:?}: a pipe is round, and its size is its nominal size, like 3/4 in", typed.trim())),
        _ if kind != Kind::Duct => Err(format!("{:?}: a conduit is round, and its size is its trade size, like 3/4 in", typed.trim())),
        [_, _] if round => Err(format!("{:?}: a round duct has one size, its diameter, like 8 in round", typed.trim())),
        [wide, deep] => {
            // "16 x 8 in" is both in inches, as a plan writes it.
            let (_, unit) = units::parse_length(deep)?;
            let bare = wide.ends_with(|c: char| c.is_ascii_digit());
            let wide = if bare && unit != units::FT_IN { format!("{wide} {unit}") } else { wide.to_string() };
            Ok((wide, Some(deep.to_string())))
        }
        _ => Err(format!("{:?}: a rectangular duct is its width by its height, like 16 x 8 in", typed.trim())),
    }
}

/// A run's size as its trade says it: a pipe and a conduit are never anything but round, and it is not said.
fn size_said(kind: Kind, t: &SegmentType) -> String {
    if kind == Kind::Duct { t.said() } else { t.said().replace(" round", "") }
}

/// A run's size, how sure it is and who says so: no surer than its type's own figures.
fn size_of(kind: Kind, of: &Val<String>, t: Option<&SegmentType>) -> (String, Status, String) {
    let Some(t) = t else { return ("size unknown".to_string(), Status::Unknown, of.source.clone()) };
    let own = t.depth.as_ref().filter(|d| d.status > t.width.status).unwrap_or(&t.width);
    // Who says the size is who says its sides (call 573: a size checked says so), unless which type it is is the less sure.
    let source = if of.status > own.status { &of.source } else { &own.source };
    (size_said(kind, t), of.status.max(own.status), source.clone())
}

/// The size of a duct, a pipe or a conduit as it stands: in words, how sure, and who says so. None for anything else.
pub fn run_size_now(job: &Job, path: &str) -> Option<(String, Status, String)> {
    let at = |path: &str| job.order.iter().copied().find(|&e| job.world.get::<Node>(e).is_some_and(|n| n.path == path));
    let e = at(path)?;
    let kind = *job.world.get::<Kind>(e).filter(|k| takes_size(**k))?;
    let of = job.world.get::<Segment>(e)?.type_name.clone();
    let t = of.value.as_deref().and_then(at).and_then(|t| job.world.get::<SegmentType>(t));
    Some(size_of(kind, &of, t))
}

/// The type of this section whose own figures are at least as sure as `how`, the run's own first, or a new one named for it.
fn type_of_size(job: &mut Job, kind: Kind, across: &str, deep: Option<&str>, own: Option<&str>, how: Entered) -> Result<String, String> {
    let feet = |typed: &str| how.length(typed)?.feet().filter(|x| *x > 0.0).ok_or_else(|| format!("{:?}: a size is more than nothing", typed.trim()));
    let wanted = (feet(across)?, deep.map(feet).transpose()?);
    let same = |t: &SegmentType| {
        let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1.0e-9);
        match wanted {
            (w, None) => near(t.round_ft(), w),
            (w, Some(d)) => near(t.rect_ft().map(|r| r.0), w) && near(t.rect_ft().map(|r| r.1), d),
        }
    };
    let mut q = job.world.query::<(&Node, &SegmentType)>();
    let mut found: Vec<String> = q.iter(&job.world).filter(|(_, t)| t.category == kind && same(t) && t.status() <= how.status).map(|(n, _)| n.path.clone()).collect();
    found.sort_by_key(|p| (Some(p.as_str()) != own, p.clone()));
    if let Some(path) = found.into_iter().next() {
        return Ok(path);
    }
    let asked = SegmentType { category: kind, width: how.length(across)?, depth: deep.map(|d| how.length(d)).transpose()?, round: deep.is_none(), weight_per_foot: None };
    let name = super::put::free_type_name(job, &format!("{} {}", kind.stem(), asked.said()));
    segment_type(job, &name, kind, across, deep, how)
}

/// The runs that end at a joint, each with its section.
type Ends = Vec<(String, Option<SegmentType>)>;

/// Every joint of the job with a fitting on it: the fitting, and the runs that end there.
fn fitted(job: &mut Job, net: &network::Network) -> Vec<(String, Ends)> {
    let mut out: Vec<(String, Ends)> = Vec::new();
    for node in &net.nodes {
        let mut there: Vec<&str> = node.joints.iter().filter(|j| matches!(j, network::Joint::Connector { .. })).map(|j| j.element()).filter(|p| job.kind(p) == Some(Kind::Fitting)).collect();
        there.sort_unstable();
        there.dedup();
        if there.is_empty() {
            continue;
        }
        let ends: Ends = node.joints.iter().filter_map(|j| match j {
            network::Joint::RunEnd { run, .. } => {
                let of = job.find(run).and_then(|e| job.world.get::<Segment>(e)?.type_name.value.clone());
                Some((run.clone(), of.and_then(|t| job.find(&t)).and_then(|t| job.world.get::<SegmentType>(t).cloned())))
            }
            _ => None,
        }).collect();
        out.extend(there.into_iter().map(|f| (f.to_string(), ends.clone())));
    }
    out
}

/// Whether a fitting is of the size of a run that ends on it, `path`.
fn fits(job: &mut Job, fitting: &str, sections: &Ends, path: &str) -> bool {
    let Some(e) = job.find(fitting) else { return true };
    let sorted = |mut all: Vec<Option<f64>>| { all.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)); all };
    let near = |a: &Option<f64>, b: &Option<f64>| match (a, b) { (Some(a), Some(b)) => (a - b).abs() < 1.0e-6, (a, b) => a.is_some() == b.is_some() };
    let made = sorted(job.world.get::<Connectors>(e).map(|c| c.0.iter().map(|c| c.size.as_ref().and_then(|s| s.feet())).collect()).unwrap_or_default());
    let now = sorted(sections.iter().map(|s| s.1.as_ref().and_then(|t| t.width.feet())).collect());
    let its = sections.iter().find(|s| s.0 == path).and_then(|s| s.1.clone());
    let its_width = its.as_ref().and_then(|t| t.width.feet());
    // Every run it was made for still meets there: they are held one against another. Where one does not, only this run is.
    let mut fits = if made.len() == now.len() { made.iter().zip(&now).all(|(a, b)| near(a, b)) } else { made.iter().any(|m| near(m, &its_width)) };
    // A connection holds one figure, a duct's width: how high a rectangular one is, is in what the fitting is called.
    if let (Some(t), Some(what)) = (&its, job.world.get::<Placed>(e).and_then(|p| p.what.value.as_deref())) {
        if !t.round || what.contains('×') {
            fits &= what.contains(&t.said());
        }
    }
    fits
}

/// Every fitting of the job made for other sizes than the runs that end on it are, by path: its name, and those runs (contract 538F). A
/// run more than it was made for, or one fewer, is not its size: the sizes both have are what is held.
pub(crate) fn fittings_that_do_not_fit(job: &mut Job, net: &network::Network) -> std::collections::BTreeMap<String, (String, std::collections::HashSet<String>)> {
    let mut off = std::collections::BTreeMap::new();
    for (fitting, ends) in fitted(job, net) {
        let Some(e) = job.find(&fitting) else { continue };
        let of = |v: Option<f64>| v.map(|x| (x * 1.0e6).round() as i64);
        let made: Vec<Option<i64>> = job.world.get::<Connectors>(e).map(|c| c.0.iter().map(|c| of(c.size.as_ref().and_then(|s| s.feet()))).collect()).unwrap_or_default();
        let now: Vec<Option<i64>> = ends.iter().map(|s| of(s.1.as_ref().and_then(|t| t.width.feet()))).collect();
        let (few, mut many) = if made.len() <= now.len() { (&made, now.clone()) } else { (&now, made.clone()) };
        let widths = few.iter().all(|x| many.iter().position(|y| y == x).map(|at| many.swap_remove(at)).is_some());
        // How high a rectangular duct is, is in what the fitting is called.
        let heights = made.len() != now.len() || ends.iter().all(|r| r.1.as_ref().is_none_or(|t| t.round) || fits(job, &fitting, &ends, &r.0));
        if !(widths && heights) {
            let name = node_of(job, &fitting).map(|n| n.name).unwrap_or_default();
            off.insert(fitting, (name, ends.into_iter().map(|r| r.0).collect()));
        }
    }
    off
}

/// Whether what a fitting is called is an elbow of a size and nothing more: "3/4 in elbow", "16 in × 8 in elbow".
fn names_only_its_size(what: &str) -> bool {
    what.strip_suffix(" elbow").is_some_and(|size| size.split_whitespace().all(|w| w.starts_with(|c: char| c.is_ascii_digit()) || matches!(w, "in" | "ft" | "×" | "x" | "round")))
}

/// An elbow whose every run has one new size is made that size, as the elbow a run is drawn with is; its size in words comes back.
/// None, and nothing done, where its runs are of two sizes, where it is an item or was checked, or where it is called more than its size.
fn elbow_resized(job: &mut Job, fitting: &str, ends: &Ends, how: Entered) -> Result<Option<String>, String> {
    let Some((first, Some(t))) = ends.first().cloned() else { return Ok(None) };
    let one = |s: &(String, Option<SegmentType>)| s.1.as_ref().is_some_and(|x| (x.round_ft(), x.rect_ft()) == (t.round_ft(), t.rect_ft()));
    let Some(e) = job.find(fitting) else { return Ok(None) };
    let bend = job.world.get::<Fitting>(e).is_some_and(|f| f.kind == FittingKind::Bend);
    let (Some(mut p), Some(mut c), Some(kind)) = (job.world.get::<Placed>(e).cloned(), job.world.get::<Connectors>(e).cloned(), job.kind(&first)) else { return Ok(None) };
    if !bend || !ends.iter().all(one) || c.0.len() != ends.len() || p.item.is_some() || p.size.status == Status::Known || !p.what.value.as_deref().is_none_or(names_only_its_size) {
        return Ok(None);
    }
    let Some((across, deep)) = t.round_ft().map(|d| (d, d)).or(t.rect_ft()) else { return Ok(None) };
    let (across, deep) = (across * 12.0, deep * 12.0);
    let was = p.size.value.map_or(0.0, |s| s[2]);
    let Some(offset) = p.offset.feet() else { return Ok(None) };
    let size = size_said(kind, &t);
    p.what = Val { value: Some(format!("{size} elbow")), unit: String::new(), status: t.status().max(how.status), source: how.source.to_string() };
    p.size = Val { value: Some([tidy(across), tidy(across), tidy(deep)]), unit: units::IN.into(), status: Status::Assumed, source: "drawn at its run's size; the fitting is not specified".into() };
    // Its middle stays on the joint.
    p.offset = Val { value: Some(Len::One(tidy(offset + (was - deep) / 24.0))), unit: units::FT.into(), ..p.offset };
    for c in &mut c.0 {
        c.size = Some(t.width.clone());
        c.at = Val { value: Some([0.0, 0.0, tidy(deep / 2.0)]), unit: units::IN.into(), ..c.at.clone() };
    }
    building::check_placed(fitting, Kind::Fitting, &p)?;
    building::check_connectors(fitting, Kind::Fitting, &c)?;
    job.put(fitting, p)?;
    job.put(fitting, c)?;
    Ok(Some(size))
}

/// What giving a run a size did: what is said, a line each, and whether a fitting on it no longer fits.
pub struct RunSized {
    pub said: Vec<String>,
    pub misfit: bool,
}

/// The fittings on a run that has another size now. An elbow between pieces of the new size is that size, and is said; a fitting
/// that cannot be is said to keep the size it was made (contract 538F point 5).
fn fittings_follow(job: &mut Job, path: &str, how: Entered) -> Result<(Vec<String>, Option<String>), String> {
    let mut said = Vec::new();
    let mut kept: Vec<String> = Vec::new();
    if let Ok(net) = network::network(job, None, None, network::TOLERANCE_FT) {
        for (fitting, ends) in fitted(job, &net) {
            if !ends.iter().any(|r| r.0 == path) || fits(job, &fitting, &ends, path) {
                continue;
            }
            let name = node_of(job, &fitting).map(|n| n.name).unwrap_or_default();
            match elbow_resized(job, &fitting, &ends, how)? {
                Some(size) => said.push(format!("{name} is on it, and is {size} now")),
                None => kept.push(name),
            }
        }
    }
    kept.sort();
    kept.dedup();
    Ok((said, fittings_keep_said(&kept)))
}

/// A size of a run's own that a tape reads: a duct's width or its depth, or the diameter of a round one.
pub(super) fn is_side(what: &str) -> bool {
    matches!(what, "width" | "depth" | "diameter")
}

/// A run's own width, depth or diameter read by a tape (contract 543M ruling 2, call 568). The run read takes the size as its
/// own: a type of that size, named as a drawn type is. Every other run of the type it had keeps it, as sure as it was. Where
/// the run is the only one of its type, the type is what was read. None where the run has no type, or its type no such size.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_side(job: &mut Job, path: &str, kind: Kind, name: &str, what: &str, reading: super::measure::Do, source: &str, also: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(e) = job.find(path) else { return Ok(None) };
    let Some(mut run) = job.world.get::<Segment>(e).cloned() else { return Ok(None) };
    let Some(old) = run.type_name.value.clone() else { return Ok(None) };
    let Some(te) = job.find(&old) else { return Ok(None) };
    let Some(had) = job.world.get::<SegmentType>(te).cloned() else { return Ok(None) };
    let old_name = node_of(job, &old).map(|n| n.name).unwrap_or_else(|| old.clone());
    if super::taped::of_type(job, &old).len() <= 1 {
        let was = super::taped::type_was(job, &old);
        let Some(done) = super::measure::put(job, te, &old, Kind::Type, &old_name, what, reading, None, source)? else { return Ok(None) };
        also.extend(done.also);
        if let Some(was) = &was {
            super::taped::type_followed(job, &old, was, also)?;
        }
        return Ok(Some(done.said));
    }
    let mut own = had.clone();
    let slot = match what {
        "diameter" if own.round => Some(&mut own.width),
        "width" if !own.round => Some(&mut own.width),
        "depth" => own.depth.as_mut(),
        _ => None,
    };
    let Some(slot) = slot else { return Ok(None) };
    let said = super::measure::apply_length(slot, name, what, reading, source)?;
    building::check_segment_type(&old, Kind::Type, &own)?;
    // A type of this size, as sure and from the same reading, is the one it takes; else one of its own.
    let mut q = job.world.query::<(&Node, &SegmentType)>();
    let mut twins: Vec<(String, String)> = q.iter(&job.world).filter(|(n, t)| n.path != old && **t == own).map(|(n, _)| (n.path.clone(), n.name.clone())).collect();
    twins.sort();
    let (of, of_name, made) = match twins.into_iter().next() {
        Some((p, n)) => (p, n, false),
        None => {
            let root = job.world.get::<Node>(job.root()).map(|n| n.path.clone()).ok_or("the job has no root")?;
            let wanted = super::put::free_type_name(job, &format!("{} {}", kind.stem(), own.said()));
            let p = super::put::add_named(job, &root, Kind::Type, &wanted)?;
            job.put(&p, own.clone())?;
            (p, wanted, true)
        }
    };
    run.type_name.value = Some(of);
    building::check_segment(path, kind, &run)?;
    job.put(path, run)?;
    also.push(if made { format!("it is {of_name} now, a type of its own") } else { format!("it is {of_name} now") });
    if let Some((others, many)) = super::taped::stands_for(job, &old) {
        also.push(format!("{others} {} {old_name}, as {}: {}", if many { "stay" } else { "stays" }, if many { "they were" } else { "it was" }, super::taped::of_type_named(job, &old)));
    }
    let sides: [(&str, Option<&Val<crate::units::Len>>); 2] = if own.round { [("diameter", Some(&own.width)), ("depth", None)] } else { [("width", Some(&own.width)), ("depth", own.depth.as_ref())] };
    for (side, v) in sides {
        if side != what && v.is_some_and(|v| v.status != Status::Known) {
            also.push(format!("its {side} is still to measure"));
        }
    }
    let (followed, kept) = fittings_follow(job, path, Entered { status: own.status(), source })?;
    also.extend(followed);
    also.extend(kept);
    Ok(Some(said))
}

/// A run's size seen to be as drawn (call 573): each side of it checked on that run alone, as `measure` checks one side (call
/// 568), said once. The run is Known at its size, in a type of its own where others share the one it had; they stay as they were.
pub fn run_size_same(job: &mut Job, path: &str, source: &str) -> Result<Measured, String> {
    all_or_nothing(job, |job| {
        let kind = job.kind(path).ok_or_else(|| format!("no element {path}"))?;
        let name = node_of(job, path).map(|n| n.name).unwrap_or_else(|| path.to_string());
        if !takes_size(kind) {
            return Err(format!("{name} is not a duct, a pipe or a conduit: a size is checked on one of those"));
        }
        let typed = job.find(path).and_then(|e| job.world.get::<Segment>(e)).and_then(|s| s.type_name.value.clone());
        let round = typed.and_then(|t| job.find(&t)).and_then(|e| job.world.get::<SegmentType>(e)).is_none_or(|t| t.depth.is_none());
        let sides: &[&str] = if round { &["diameter"] } else { &["width", "depth"] };
        let mut also: Vec<String> = Vec::new();
        for side in sides {
            let done = super::measure(job, path, side, Reading::Same, None, source)?;
            // One side's "still to measure" is answered by the next; a type's own count is not news of this run.
            also.extend(done.also.into_iter().filter(|l| !l.ends_with("is still to measure") && !l.contains("of this type and")));
        }
        let mut seen = std::collections::BTreeSet::new();
        also.retain(|l| seen.insert(l.clone()));
        let size = run_size_now(job, path).map(|s| s.0).unwrap_or_default();
        Ok(Measured { said: format!("{name}: size is {size}, found as drawn"), also })
    })
}

/// Give a duct, a pipe or a conduit the size typed, as sure as `how` says and from whom. Its lines and its price follow; every
/// other run of the size it had keeps it. What is said, a line each: the size it is and was, the fittings on it that no longer
/// fit, and what the job cost did.
pub fn run_size(job: &mut Job, path: &str, typed: &str, how: Entered) -> Result<RunSized, String> {
    let before = crate::pricelist::job_cost_now(job);
    let mut done = all_or_nothing(job, |job| {
        let kind = job.kind(path).ok_or_else(|| format!("no element {path}"))?;
        let name = node_of(job, path).map(|n| n.name).unwrap_or_else(|| path.to_string());
        if !takes_size(kind) {
            let a = if kind.said().starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
            return Err(format!("{name} is {a} {}: a size is given to a duct, a pipe or a conduit", kind.said()));
        }
        let (was, was_status, was_source) = run_size_now(job, path).ok_or_else(|| format!("{path} has no line"))?;
        let e = job.find(path).ok_or_else(|| format!("no element {path}"))?;
        let mut run = job.world.get::<Segment>(e).cloned().ok_or_else(|| format!("{path} has no line"))?;
        let (across, deep) = read_size(kind, typed)?;
        let of = type_of_size(job, kind, &across, deep.as_deref(), run.type_name.value.as_deref(), how)?;
        run.type_name = how.path(&of);
        building::check_segment(path, kind, &run)?;
        job.put(path, run)?;
        let (now, status, _) = run_size_now(job, path).ok_or_else(|| format!("{path} has no line"))?;
        let from = if was_source.is_empty() { String::new() } else { format!(": {was_source}") };
        let mut said = vec![format!("{name}: size is {now}, {status:?} (it was {was}, {was_status:?}{from})")];
        let (followed, kept) = fittings_follow(job, path, how)?;
        said.extend(followed);
        let misfit = kept.is_some();
        said.extend(kept);
        Ok(RunSized { said, misfit })
    })?;
    let after = crate::pricelist::job_cost_now(job);
    if before.0.is_some() || after.0.is_some() {
        done.said.push(crate::pricelist::job_cost_said(before, after));
    }
    Ok(done)
}
