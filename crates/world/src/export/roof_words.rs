//! A roof's rows as a roofer names them on a request (contract 501F): "Main roof, south slope", "Main roof, southeast hip", with
//! its pitch and the floor it is over, where the solver's own names are "plane 1" and "hip 1-2". A name somebody gave stays.
//!
//! Ours. A way is `finish::compass`; "slope" is the homeowner's page's word (`owner`), and pitch, hip, valley, rake, ridge and
//! eave are the measurement reports' (`record/research/survey-words-trades-1208.md`, 4). BIMCraft names no side of a roof.

use std::collections::HashMap;

use crate::building::Level;
use crate::components::{Node, Outline, Pitch, Run};
use crate::{Job, Kind, P2};

const PITCH_NOT_SAID: &str = "pitch not said";
/// An eave this far above a floor is over it; a lower one is over the floor below.
const OVER_FT: f64 = 4.0;

/// A roof's thing on a request.
pub(super) struct Said {
    pub place: String,
    pub level: String,
    pub size: String,
}

struct Area {
    roof: Option<String>,
    /// The way it falls, square to its eave.
    way: Option<P2>,
    middle: Option<P2>,
    rise: Option<f64>,
    eave: Option<f64>,
}

fn middle(points: &[P2]) -> Option<P2> {
    let n = points.len() as f64;
    (n > 0.0).then(|| [points.iter().map(|p| p[0]).sum::<f64>() / n, points.iter().map(|p| p[1]).sum::<f64>() / n])
}

/// Square to a line, away from a point beside it.
fn away([a, b]: [P2; 2], from: P2) -> Option<P2> {
    let (x, y) = (b[1] - a[1], a[0] - b[0]);
    let long = x.hypot(y);
    let side = (from[0] - a[0]) * x + (from[1] - a[1]) * y;
    (long > 1e-9 && side.abs() > 1e-9).then(|| if side > 0.0 { [-x / long, -y / long] } else { [x / long, y / long] })
}

/// Whether a name is the one the program gives of itself: "plane 1", "hip 1-2", "ridge 2-4 at 1 b", or none.
fn is_ours(name: &str, kind: Kind) -> bool {
    name.is_empty() || name.strip_prefix(kind.stem()).is_some_and(|rest| rest.is_empty() || rest.strip_prefix(' ').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit())))
}

/// "6:12 pitch"; of a line between two slopes, both where they differ; of many, the least and the most.
fn pitch(rises: &[Option<f64>]) -> String {
    let mut known: Vec<f64> = rises.iter().flatten().copied().collect();
    known.sort_by(f64::total_cmp);
    known.dedup();
    if known.is_empty() || rises.iter().any(Option::is_none) {
        return PITCH_NOT_SAID.into();
    }
    match known.as_slice() {
        [one] => format!("{} pitch", crate::view::pitch_said(*one)),
        [a, b] => format!("{} and {} pitch", crate::view::pitch_said(*a), crate::view::pitch_said(*b)),
        all => format!("{} to {} pitch", crate::view::pitch_said(all[0]), crate::view::pitch_said(all[all.len() - 1])),
    }
}

/// Every roof, slope and line of a roof in the job, by its path.
pub(super) fn of(job: &mut Job) -> HashMap<String, Said> {
    let mut q = job.world.query::<(&Node, &Level)>();
    let mut floors: Vec<(f64, String)> = q.iter(&job.world).filter_map(|(n, s)| Some((s.elevation.feet()?, n.name.clone()))).collect();
    floors.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut q = job.world.query::<(&Node, &Kind)>();
    let roofs: HashMap<String, String> = q.iter(&job.world).filter(|(_, k)| **k == Kind::Roof).map(|(n, _)| (n.path.clone(), n.name.clone())).collect();
    let mut areas: HashMap<String, Area> = HashMap::new();
    let mut things: Vec<(String, String, Kind, Option<String>)> = roofs.iter().map(|(p, n)| (p.clone(), n.clone(), Kind::Roof, None)).collect();
    let mut q = job.world.query::<(&Node, &Kind, Option<&Outline>, Option<&Pitch>)>();
    for (n, k, outline, pitch) in q.iter(&job.world).filter(|(_, k, ..)| k.is_area()) {
        let middle = outline.and_then(|o| o.points_ft()).and_then(|p| middle(&p));
        let way = outline.and_then(|o| o.eave_ft()).zip(middle).and_then(|(eave, m)| away(eave, m));
        areas.insert(n.path.clone(), Area { roof: n.parent.clone().filter(|p| roofs.contains_key(p)), way, middle, rise: pitch.and_then(|p| p.0.value), eave: outline.and_then(|o| o.eave_height.feet()) });
        things.push((n.path.clone(), n.name.clone(), *k, n.parent.clone()));
    }
    let mut lines: HashMap<String, (Option<[P2; 2]>, Vec<String>)> = HashMap::new();
    let mut q = job.world.query::<(&Node, &Kind, &Run)>();
    for (n, k, run) in q.iter(&job.world).filter(|(_, k, _)| k.is_run()) {
        lines.insert(n.path.clone(), (run.ends_ft(), run.planes.clone()));
        things.push((n.path.clone(), n.name.clone(), *k, n.parent.clone()));
    }
    // In the job's own order, by the number a thing keeps.
    things.sort_by_key(|t| (t.0.rsplit_once('-').and_then(|(_, n)| n.parse::<u32>().ok()), t.0.clone()));
    let mut out: Vec<(String, bool, Said)> = Vec::new();
    for (path, name, kind, parent) in things {
        let on: Vec<&Area> = match (kind, lines.get(&path)) {
            (Kind::Roof, _) => areas.values().filter(|a| a.roof.as_deref() == Some(path.as_str())).collect(),
            (_, Some((_, planes))) => planes.iter().filter_map(|p| areas.get(p)).collect(),
            _ => areas.get(&path).into_iter().collect(),
        };
        let ways: Vec<P2> = on.iter().filter_map(|a| a.way).collect();
        let sum = ways.iter().fold([0.0, 0.0], |s, w| [s[0] + w[0], s[1] + w[1]]);
        // Two slopes that fall opposite ways have no one way: a ridge.
        let way = match (kind, lines.get(&path)) {
            (Kind::Rake | Kind::Headwall, Some((Some(ends), _))) => on.first().and_then(|a| a.middle).and_then(|m| away(*ends, m)),
            (Kind::Ridge | Kind::Parapet, _) => None,
            _ => (ways.len() == on.len() && sum[0].hypot(sum[1]) > 0.1).then_some(sum),
        };
        let word = match kind {
            Kind::RoofPlane => "slope",
            k => k.said(),
        };
        let ours = kind != Kind::Roof && is_ours(&name, kind);
        let place = if ours {
            let roof = parent.and_then(|p| roofs.get(&p)).filter(|n| !n.is_empty()).map(|n| format!("{n}, ")).unwrap_or_default();
            format!("{roof}{}{word}", way.map(|w| format!("{} ", crate::finish::compass(w))).unwrap_or_default())
        } else {
            name
        };
        let eave = on.iter().map(|a| a.eave).try_fold(f64::MAX, |low, e| Some(low.min(e?)));
        let level = eave.filter(|_| !on.is_empty()).and_then(|eave| floors.iter().rfind(|f| f.0 + OVER_FT <= eave)).map(|f| format!("over {}", f.1)).unwrap_or_default();
        let size = if on.is_empty() { String::new() } else { pitch(&on.iter().map(|a| a.rise).collect::<Vec<_>>()) };
        out.push((path, ours, Said { place, level, size }));
    }
    // Two slopes that face one way are told apart by a number, in the job's order.
    let mut met: HashMap<String, usize> = HashMap::new();
    out.iter().for_each(|(_, _, s)| *met.entry(s.place.clone()).or_default() += 1);
    let mut given: HashMap<String, usize> = HashMap::new();
    for (_, _, s) in out.iter_mut().filter(|(_, ours, s)| *ours && met[&s.place] > 1) {
        let n = given.entry(s.place.clone()).or_default();
        *n += 1;
        s.place = format!("{} {n}", s.place);
    }
    out.into_iter().map(|(path, _, s)| (path, s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_the_solvers_is_told_from_one_somebody_gave() {
        for (name, kind) in [("plane 1", Kind::RoofPlane), ("hip 1-2", Kind::Hip), ("ridge 2-4 at 1 b", Kind::Ridge), ("eave", Kind::Eave), ("", Kind::Eave)] {
            assert!(is_ours(name, kind), "{name}");
        }
        for (name, kind) in [("south", Kind::RoofPlane), ("hip-southwest", Kind::Hip), ("ridge over the hall", Kind::Ridge)] {
            assert!(!is_ours(name, kind), "{name}");
        }
    }

    #[test]
    fn a_slope_faces_away_from_its_middle() {
        // An eave along the south side of a square, traced either way, and its middle north of it.
        for eave in [[[0.0, 0.0], [10.0, 0.0]], [[10.0, 0.0], [0.0, 0.0]]] {
            assert_eq!(away(eave, [5.0, 5.0]).map(crate::finish::compass), Some("south"));
        }
        assert_eq!(away([[0.0, 0.0], [10.0, 0.0]], [5.0, 0.0]), None);
    }

    #[test]
    fn a_pitch_is_said_once_or_both() {
        assert_eq!(pitch(&[Some(6.0), Some(6.0)]), "6:12 pitch");
        assert_eq!(pitch(&[Some(8.0), Some(6.0)]), "6:12 and 8:12 pitch");
        assert_eq!(pitch(&[Some(6.0), None]), PITCH_NOT_SAID);
        assert_eq!(pitch(&[Some(12.0), Some(3.0), Some(6.0)]), "3:12 to 12:12 pitch");
    }
}
