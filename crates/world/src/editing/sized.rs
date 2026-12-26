//! A run given another size (contract 496T): a duct's round, by its diameter, or rectangular, width by height; a pipe's by
//! its nominal size; a conduit's by its trade size. A run's size is its type's, so the run is given the type of that size.
//! Ours.

use super::slide::node_of;
use super::taped::fittings_keep_said;
use super::*;
use crate::building::{network, Connectors};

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
    let source = if of.status >= own.status { &of.source } else { &own.source };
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

/// The fittings at a run's ends that no longer fit it, by name.
fn fittings_off(job: &mut Job, path: &str) -> Vec<String> {
    let Ok(net) = network::network(job, None, None, network::TOLERANCE_FT) else { return Vec::new() };
    let mut off = Vec::new();
    for node in net.nodes.iter().filter(|n| n.joints.iter().any(|j| matches!(j, network::Joint::RunEnd { run, .. } if run == path))) {
        let sections: Vec<(String, Option<SegmentType>)> = node.joints.iter().filter_map(|j| match j {
            network::Joint::RunEnd { run, .. } => super::join::run_info(job, run).ok().map(|r| (run.clone(), r.section)),
            _ => None,
        }).collect();
        let mut there: Vec<&str> = node.joints.iter().filter(|j| matches!(j, network::Joint::Connector { .. })).map(|j| j.element()).collect();
        there.sort_unstable();
        there.dedup();
        for fitting in there {
            if job.kind(fitting) != Some(Kind::Fitting) {
                continue;
            }
            let Some(e) = job.find(fitting) else { continue };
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
            if !fits {
                off.extend(node_of(job, fitting).map(|n| n.name));
            }
        }
    }
    off.sort();
    off.dedup();
    off
}

/// What giving a run a size did: what is said, a line each, and whether a fitting on it no longer fits.
pub struct RunSized {
    pub said: Vec<String>,
    pub misfit: bool,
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
        let kept = fittings_keep_said(&fittings_off(job, path));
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
