//! A wall typed by a face holds that face when its thickness changes (call 466 point 2): its center line moves, and the
//! walls that meet it meet it still.

use super::*;
use super::stretch::{len_in, tidy};
use crate::geom;
use crate::building::Opening;

const TOL: f64 = crate::check::FIT_TOLERANCE_FT;

/// The thickness of each wall typed by a face, as it is now.
pub(super) fn as_they_stand(job: &mut Job) -> Vec<(String, f64)> {
    let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
    let faced: Vec<(String, String)> = q.iter(&job.world).filter(|(_, k, w)| **k == Kind::Wall && w.face.is_some()).filter_map(|(n, _, w)| Some((n.path.clone(), w.type_name.value.clone()?))).collect();
    faced.into_iter().filter_map(|(path, t)| Some((path, thickness(job, &t)?.0))).collect()
}

fn thickness(job: &mut Job, type_path: &str) -> Option<(f64, Status)> {
    let e = job.find(type_path)?;
    let t = job.world.get::<WallType>(e)?;
    Some((t.thickness.feet()?, t.thickness.status))
}

/// What was said of walls kept on their face since it was last taken, kept beside the job and in no file.
#[derive(bevy_ecs::prelude::Resource, Default)]
pub(super) struct Held(pub Vec<String>);

/// The walls of one level as they are, in feet.
struct Standing {
    path: String,
    wall: Wall,
    line: [P2; 2],
    /// How far its center line moves, and how sure the thickness that moves it is.
    by: P2,
    status: Option<Status>,
}

/// The point where two lines cross, each given by two points. None where they run the same way.
fn cross_at(a: [P2; 2], b: [P2; 2]) -> Option<P2> {
    let (u, v) = ([a[1][0] - a[0][0], a[1][1] - a[0][1]], [b[1][0] - b[0][0], b[1][1] - b[0][1]]);
    let turn = u[0] * v[1] - u[1] * v[0];
    if turn.abs() <= 1.0e-6 * u[0].hypot(u[1]) * v[0].hypot(v[1]) {
        return None;
    }
    let t = ((b[0][0] - a[0][0]) * v[1] - (b[0][1] - a[0][1]) * v[0]) / turn;
    Some([a[0][0] + u[0] * t, a[0][1] + u[1] * t])
}

/// After an edit: each wall typed by a face whose thickness is another has its center line moved to hold that face.
pub(super) fn hold(job: &mut Job, before: Vec<(String, f64)>) -> Result<(), String> {
    let mut changed: Vec<(String, P2, Status, String)> = Vec::new();
    for (path, was) in before {
        let Some(wall) = job.find(&path).and_then(|e| job.world.get::<Wall>(e)).cloned() else { continue };
        let (Some(face), Some(line), Some(t)) = (wall.face.clone(), wall.line_ft(), wall.type_name.value.clone()) else { continue };
        let Some((now, status)) = thickness(job, &t) else { continue };
        if (now - was).abs() <= 1.0e-9 {
            continue;
        }
        let length = geom::dist(line[0], line[1]);
        let left = [-(line[1][1] - line[0][1]) / length, (line[1][0] - line[0][0]) / length];
        let side = if face.side == "left" { 1.0 } else { -1.0 };
        let far = side * (was - now) / 2.0;
        changed.push((path, [left[0] * far, left[1] * far], status, face.face.value.clone().unwrap_or_default()));
    }
    if changed.is_empty() {
        return Ok(());
    }
    let mut levels: std::collections::BTreeMap<String, Vec<Standing>> = Default::default();
    {
        let mut q = job.world.query::<(&Node, &Kind, &Wall)>();
        for (n, k, w) in q.iter(&job.world) {
            let (true, Some(level), Some(line)) = (*k == Kind::Wall, n.parent.clone(), w.line_ft()) else { continue };
            let mine = changed.iter().find(|c| c.0 == n.path);
            levels.entry(level).or_default().push(Standing { path: n.path.clone(), wall: w.clone(), line, by: mine.map_or([0.0, 0.0], |c| c.1), status: mine.map(|c| c.2) });
        }
    }
    let mut said: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    let mut lines: Vec<(Standing, [P2; 2], Status)> = Vec::new();
    for (_, mut walls) in levels {
        walls.sort_by(|a, b| a.path.cmp(&b.path));
        let moved = |w: &Standing| w.status.is_some();
        let shifted = |w: &Standing| w.line.map(|p| [p[0] + w.by[0], p[1] + w.by[1]]);
        let mut news: Vec<(usize, [P2; 2], Status)> = Vec::new();
        for (i, w) in walls.iter().enumerate() {
            let mut line = w.line;
            let mut status = w.status;
            for (end, p) in w.line.into_iter().enumerate() {
                let corner: Vec<&Standing> = walls.iter().enumerate().filter(|(j, o)| *j != i && w.wall.join && o.wall.join && o.line.iter().any(|q| geom::dist(*q, p) <= TOL)).map(|(_, o)| o).collect();
                let host: Vec<&Standing> = walls.iter().enumerate().filter(|(j, o)| *j != i && w.wall.join && o.wall.join && o.line.iter().all(|q| geom::dist(*q, p) > TOL) && geom::point_to_segment(p, o.line[0], o.line[1]) <= TOL).map(|(_, o)| o).collect();
                if !moved(w) && !corner.iter().chain(&host).any(|o| moved(o)) {
                    continue;
                }
                let at = corner.iter().chain(&host).find_map(|o| cross_at(shifted(w), shifted(o)).map(|x| (x, o.status)));
                let (to, theirs) = at.unwrap_or(([p[0] + w.by[0], p[1] + w.by[1]], None));
                if geom::dist(to, p) > 1.0e-9 {
                    line[end] = to;
                    status = status.max(theirs);
                }
            }
            if line != w.line {
                news.push((i, line, status.unwrap_or(Status::Known)));
            }
        }
        for (i, line, status) in news.into_iter().rev() {
            let w = walls.remove(i);
            lines.push((w, line, status));
        }
    }
    lines.sort_by(|a, b| a.0.path.cmp(&b.0.path));
    let names = super::stretch::names_of(job);
    let called = |p: &str| names.get(p).cloned().unwrap_or_else(|| p.to_string());
    for (w, line, status) in lines {
        let mut new = w.wall.clone();
        let unit = new.line.unit.clone();
        let div = crate::units::coord_divisor(&unit)?;
        new.line.value = Some(line.map(|p| [tidy(p[0] * div), tidy(p[1] * div)]));
        new.line.status = new.line.status.max(status);
        building::check_wall(&w.path, Kind::Wall, &new)?;
        // Each door and window stays where it is in the house.
        let length = geom::dist(w.line[0], w.line[1]);
        let along = [(w.line[1][0] - w.line[0][0]) / length, (w.line[1][1] - w.line[0][1]) / length];
        let start = (line[0][0] - w.line[0][0]) * along[0] + (line[0][1] - w.line[0][1]) * along[1];
        job.put(&w.path, new)?;
        if start.abs() > 1.0e-6 {
            let inside: Vec<(String, Opening)> = {
                let mut q = job.world.query::<(&Node, &Opening)>();
                q.iter(&job.world).filter(|(n, _)| n.parent.as_deref() == Some(w.path.as_str())).map(|(n, o)| (n.path.clone(), o.clone())).collect()
            };
            for (path, mut o) in inside {
                let Some(len) = o.offset.feet().and_then(|at| len_in(at - start, &o.offset.unit)) else { continue };
                o.offset.value = Some(len);
                job.put(&path, o)?;
            }
        }
        if let Some(face) = changed.iter().find(|c| c.0 == w.path).map(|c| c.3.clone()) {
            said.entry(face).or_default().push(called(&w.path));
        }
    }
    let mut held = job.world.remove_resource::<Held>().unwrap_or_default();
    for (face, walls) in said {
        let list = match walls.as_slice() {
            [one] => one.clone(),
            [most @ .., last] => format!("{} and {last}", most.join(", ")),
            [] => continue,
        };
        held.0.push(format!("{list} {} on the {face} as typed: {} moved", if walls.len() == 1 { "is kept" } else { "are kept" }, if walls.len() == 1 { "its center line" } else { "their center lines" }));
    }
    job.world.insert_resource(held);
    Ok(())
}
