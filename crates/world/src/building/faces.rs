//! A wall's two faces (call 464): where each runs to, and which of it is out of doors and which in. Cladding, sheathing, wrap
//! and veneer are on the outside face, board and paint on each inside face; the frame stays on the wall's line.
//! A face runs to the corner the walls at its end make (`walls::cap`), and a wall that ends on it takes its thickness out of it.
//! What is indoors is what the walls of its level enclose (`wall_faces::enclosed_of`, the outline a floor is laid by); a wall
//! that encloses nothing has out of doors the side its typed face says (call 476: outside or inside face, left or right), else
//! its exterior side by the direction it was drawn; either way that is Assumed, and said (call 483 point 4).

use super::wall_faces::enclosed_of;
use super::*;
use crate::skeleton::P2 as V;

/// A run of one face, along the wall's line from its first end, and whether it is out of doors. `side` is 0 for the
/// exterior side, 1 for the other.
pub(crate) struct Stretch {
    pub(crate) side: usize,
    pub(crate) from: f64,
    pub(crate) to: f64,
    pub(crate) outside: bool,
}

/// A wall's faces, with the worst status among the lines and thicknesses that set where they end; or why they are not known.
pub(crate) struct Faced {
    pub(crate) stretches: Vec<Stretch>,
    pub(crate) status: Status,
    /// Which way out of doors was taken, where the wall encloses nothing.
    pub(crate) taken: Option<&'static str>,
    /// The first end and the far end of its face out of doors, on the wall's line.
    pub(crate) ends: Option<(V, V)>,
}

impl Faced {
    pub(crate) fn length(&self, outside: bool) -> f64 {
        self.stretches.iter().filter(|s| s.outside == outside).map(|s| s.to - s.from).sum()
    }

    /// Is a place along the line, on one side, out of doors? The run that holds it, or the nearest where it lies past them.
    pub(crate) fn at(&self, side: usize, along: f64) -> Option<bool> {
        let gap = |s: &Stretch| (s.from - along).max(along - s.to).max(0.0);
        self.stretches.iter().filter(|s| s.side == side).min_by(|a, b| gap(a).total_cmp(&gap(b))).map(|s| s.outside)
    }

    /// Each run's length on one kind of face, as a person writes them.
    pub(crate) fn said(&self, outside: bool) -> String {
        let runs: Vec<String> = self.stretches.iter().filter(|s| s.outside == outside).map(|s| crate::units::length_said(s.to - s.from)).collect();
        let runs = if runs.is_empty() { "none".into() } else { runs.join(" + ") };
        match self.taken {
            Some(t) => format!("{runs}; it encloses nothing, so its outside is {t}"),
            None => runs,
        }
    }
}

struct One {
    path: String,
    level: String,
    wall: walls::PlanWall,
    status: Status,
    bounding: bool,
    face: Option<TypedFace>,
    /// Why it cannot be placed: it is then held by its line alone, with no thickness.
    unplaced: Option<String>,
}

/// The faces of every wall that has a line, by path: why not, where they cannot be had.
pub(crate) fn all(world: &mut World, tree: &Tree) -> HashMap<String, Result<Faced, String>> {
    let tol = crate::check::FIT_TOLERANCE_FT;
    let mut q = world.query::<(&Node, &Kind, &Wall)>();
    let mut every: Vec<(&Node, &Wall)> = q.iter(world).filter(|(_, k, _)| **k == Kind::Wall).map(|(n, _, w)| (n, w)).collect();
    every.sort_by_key(|(n, _)| path_number(&n.path));
    let ones: Vec<One> = every
        .into_iter()
        .filter_map(|(n, w)| {
            let level = tree.storey_of(&n.path).unwrap_or_default().to_string();
            let (wall, status, unplaced) = match plan_wall(tree, &n.path, w) {
                Ok((pw, shape, _, _)) => (pw, shape, None),
                Err(why) => {
                    let [a, b] = w.line_ft()?;
                    (walls::PlanWall { start: V(a[0], a[1]), end: V(b[0], b[1]), ext: 0.0, int: 0.0, base: f64::MIN, top: f64::MAX, join: w.join }, Status::Unknown, Some(why))
                }
            };
            Some(One { path: n.path.clone(), level, wall, status, bounding: w.room_bounding, face: w.face.clone(), unplaced })
        })
        .collect();
    let mut rq = world.query::<(&Node, &Room)>();
    let rooms: Vec<(String, V)> = rq.iter(world).filter_map(|(n, r)| Some((n.parent.clone()?, r.point_ft().map(|p| V(p[0], p[1]))?))).collect();
    let mut levels: Vec<&str> = ones.iter().map(|o| o.level.as_str()).collect();
    levels.sort_unstable();
    levels.dedup();
    let mut out = HashMap::new();
    for level in levels {
        // Every wall of the level, one to come down among them, as a floor and a room take them: a mark of work moves no face.
        let here: Vec<&One> = ones.iter().filter(|o| o.level == level).collect();
        let placed: Vec<walls::PlanWall> = here.iter().map(|o| o.wall.clone()).collect();
        let bounding: Vec<usize> = (0..here.len()).filter(|&i| here[i].bounding).collect();
        let points: Vec<V> = rooms.iter().filter(|r| r.0 == level).map(|r| r.1).collect();
        let enclosed = enclosed_of(&placed, &bounding, &points);
        for (i, me) in here.iter().enumerate() {
            out.insert(me.path.clone(), faces_of(tree, &here, &placed, i, &enclosed, tol));
        }
    }
    out
}

/// Does `o` end on the body of `w`, between its ends? Where along it, if so.
fn ends_on(w: &walls::PlanWall, o: &walls::PlanWall, at_end: bool, tol: f64) -> bool {
    let length = w.start.dist(w.end);
    if length <= tol || !(w.join && o.join && walls::stacked(w, o)) {
        return false;
    }
    let t = (w.end - w.start) * (1.0 / length);
    let node = if at_end { o.end } else { o.start };
    let (s, across) = ((node - w.start).dot(t), (node - w.start).dot(t.perp()));
    s > tol && s < length - tol && (w.int - tol..=w.ext + tol).contains(&across)
}

fn faces_of(tree: &Tree, set: &[&One], list: &[walls::PlanWall], i: usize, enclosed: &Enclosed, tol: f64) -> Result<Faced, String> {
    let me = set[i];
    if let Some(why) = &me.unplaced {
        return Err(why.clone());
    }
    let w = &list[i];
    let length = w.start.dist(w.end);
    if length <= tol {
        return Err("it has no length".into());
    }
    let t = (w.end - w.start) * (1.0 / length);
    let along = |p: V| (p - w.start).dot(t);
    let mut status = me.status;
    let meets: Vec<usize> = (0..set.len())
        .filter(|&j| j != i)
        .filter(|&j| {
            let o = &list[j];
            let shared = [w.start, w.end].iter().any(|p| p.dist(o.start) <= tol || p.dist(o.end) <= tol);
            (shared && w.join && o.join && walls::stacked(w, o)) || ends_on(w, o, false, tol) || ends_on(w, o, true, tol) || ends_on(o, w, false, tol) || ends_on(o, w, true, tol)
        })
        .collect();
    for &j in &meets {
        if let Some(why) = &set[j].unplaced {
            return Err(format!("{} cannot be placed ({why}), so where this face ends is not known", tree.called(&set[j].path)));
        }
        status = status.max(set[j].status);
    }
    let (start, end) = (walls::cap(list, i, false, tol), walls::cap(list, i, true, tol));
    let ([Some(s_int), Some(s_ext)], [Some(e_ext), Some(e_int)]) = ([start.first(), start.last()], [end.first(), end.last()]) else {
        return Err("its ends cannot be worked out".into());
    };
    let mut stretches = Vec::new();
    for (side, from, to, off) in [(0, along(*s_ext), along(*e_ext), w.ext), (1, along(*s_int), along(*e_int), w.int)] {
        // What the walls ending on this side of it take out of it.
        let mut cut: Vec<(f64, f64)> = Vec::new();
        for &j in &meets {
            for at_end in [false, true] {
                if !ends_on(w, &list[j], at_end, tol) {
                    continue;
                }
                let corners = walls::cap(list, j, at_end, tol);
                let across = |p: &V| (*p - w.start).dot(t.perp());
                if corners.len() >= 2 && corners.iter().all(|p| (across(p) - off).abs() <= tol) {
                    let (a, b) = corners.iter().map(|p| along(*p)).fold((f64::MAX, f64::MIN), |m, x| (m.0.min(x), m.1.max(x)));
                    cut.push((a, b));
                }
            }
        }
        cut.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut at = from;
        let mut runs = Vec::new();
        for (a, b) in cut {
            if a - at > tol {
                runs.push((at, a.min(to)));
            }
            at = at.max(b);
        }
        if to - at > tol {
            runs.push((at, to));
        }
        let away = if side == 0 { 0.05 } else { -0.05 };
        for (a, b) in runs {
            let p = w.start + t * ((a + b) / 2.0) + t.perp() * (off + away);
            stretches.push(Stretch { side, from: a, to: b, outside: !enclosed.indoors([p.0, p.1]) });
        }
    }
    let mut taken = None;
    if stretches.iter().all(|s| s.outside) {
        // Side 0 lies to the left walking from the first end.
        let (side, said) = match &me.face {
            Some(f) => {
                let typed = usize::from(f.side != "left");
                (if f.face.value.as_deref() == Some(OUTSIDE_FACE) { typed } else { 1 - typed }, "by the face it was typed by (Assumed)")
            }
            None => (0, "by the direction it was drawn (Assumed)"),
        };
        stretches.iter_mut().for_each(|s| s.outside = s.side == side);
        status = status.max(Status::Assumed);
        taken = Some(said);
    }
    let (lo, hi) = stretches.iter().filter(|s| s.outside).fold((f64::MAX, f64::MIN), |m, s| (m.0.min(s.from), m.1.max(s.to)));
    let ends = (lo <= hi).then(|| (w.start + t * lo, w.start + t * hi));
    Ok(Faced { stretches, status, taken, ends })
}
