//! Walls drawn as solid bands (call 358). Many sheets fill a new wall's outline in one shade, cut at its doors and windows: the
//! fill is the wall. Shapes of one shade that touch or overlap are one body; its outline is cut into the straight runs it is made
//! of, each a strip between two of its sides that face each other a wall's thickness apart (`THIN_LEAST` to `THICK_MOST`) with fill
//! between them. Runs in one line are one wall across a gap of a door's or a window's width, unless a wall turns off at both sides
//! of the gap (a bay's mouth): then they are two walls and the gap is no opening. An end of a run meets another at a corner (both are
//! carried to where their centre lines cross) or at a tee (it stops at the other's face, as drawn). Everything is Assumed, from the
//! sheet. Nothing here is BIMCraft's: it reads no drawing (PORTMAP.md, call 358).

use super::*;
use crate::Fill;

/// A band's side lies on the outline where the paper just outside it is unfilled: looked at this far out, every this far along.
const LOOK_OUT: f64 = INCH / 16.0;
const STEP: f64 = INCH / 8.0;
/// Runs are in one line if their centre lines are within 1/4 in and their thicknesses within `THICK_SAME`.
const IN_LINE: f64 = INCH / 4.0;
/// Two runs are square enough to meet if their directions differ by 5 degrees or more (as the pairs' ends are carried).
const MEET_SIN: f64 = 0.087;

/// A filled shape in feet on the page, as a set of closed outlines.
pub(super) struct Shape {
    rings: Vec<Vec<P2>>,
    even_odd: bool,
    /// Squares blanked out of it by white drawn over it.
    blanked: Vec<[f64; 4]>,
    lo: P2,
    hi: P2,
}

impl Shape {
    fn holds(&self, p: P2) -> bool {
        !self.blanked.iter().any(|b| p[0] >= b[0] && p[0] <= b[2] && p[1] >= b[1] && p[1] <= b[3]) && self.holds_drawn(p)
    }
    /// Inside its outline, blanked or not.
    fn holds_drawn(&self, p: P2) -> bool {
        if p[0] < self.lo[0] || p[0] > self.hi[0] || p[1] < self.lo[1] || p[1] > self.hi[1] {
            return false;
        }
        let mut wind = 0i32;
        let mut cross = 0usize;
        for r in &self.rings {
            for i in 0..r.len() {
                let (a, b) = (r[i], r[(i + 1) % r.len()]);
                if (a[1] > p[1]) != (b[1] > p[1]) {
                    let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
                    if p[0] < x {
                        cross += 1;
                        wind += if b[1] > a[1] { 1 } else { -1 };
                    }
                }
            }
        }
        if self.even_odd {
            cross % 2 == 1
        } else {
            wind != 0
        }
    }
}

/// The shapes of one shade.
pub(super) struct Shade {
    shapes: Vec<Shape>,
}

impl Shade {
    pub(super) fn holds(&self, p: P2) -> bool {
        self.shapes.iter().any(|s| s.holds(p))
    }
}

/// A straight run of a band: along `u`, its centre line `cc` off (along `perp(u)`), from `t0` to `t1` along `u`.
#[derive(Clone, Debug)]
pub(super) struct Run {
    pub(super) u: P2,
    pub(super) cc: f64,
    pub(super) thick: f64,
    pub(super) t0: f64,
    pub(super) t1: f64,
    /// From, to, a window; each cut clean through the band.
    pub(super) openings: Vec<(f64, f64, bool)>,
    shade: usize,
}

impl Run {
    fn point(&self, t: f64) -> P2 {
        at(self.u, perp(self.u), t, self.cc)
    }
    /// How far a point is from the run's body (0 inside it).
    fn off(&self, p: P2) -> f64 {
        let (t, o) = (dot(self.u, p), dot(perp(self.u), p) - self.cc);
        let dt = (self.t0 - t).max(t - self.t1).max(0.0);
        let dn = (o.abs() - self.thick / 2.0).max(0.0);
        dt.hypot(dn)
    }
}

/// Whether a line from `p` the way `d` (a unit step) meets the body of `w` within 100 ft: looked at every 2 in.
pub(super) fn ray_hits(p: P2, d: P2, w: &Run) -> bool {
    (1..=600).any(|i| {
        let s = i as f64 * 2.0 * INCH;
        w.off([p[0] + d[0] * s, p[1] + d[1] * s]) <= 1e-9
    })
}

/// What the bands of a sheet give.
#[derive(Default)]
pub(super) struct Bands {
    pub(super) walls: Vec<Run>,
    /// Which of the page's lines lie on the outline of a shape of a shade that makes walls.
    pub(super) edges: Vec<bool>,
    /// The shades that make walls.
    pub(super) shades: Vec<Shade>,
    /// What was told of a gap, with where (feet on the page; the caller puts it on the plan).
    pub(super) notes: Vec<(String, P2)>,
}

impl Bands {
    /// Whether a point is in a band of a shade that makes walls.
    pub(super) fn holds(&self, p: P2) -> bool {
        self.shades.iter().any(|s| s.holds(p))
    }
}

struct Side {
    u: P2,
    /// +1: the fill is on the `perp(u)` side of it; -1 the other.
    sign: f64,
    c: f64,
    iv: Iv,
}

fn canon(a: P2, b: P2) -> (P2, P2) {
    let u = unit(sub(b, a));
    if u[1] < 0.0 || (u[1] == 0.0 && u[0] < 0.0) {
        (b, a)
    } else {
        (a, b)
    }
}

/// The walls the solid fills of a page make. `lines` are the page's lines and `fills` its filled shapes, both in its own units; `k`
/// feet to the unit. Places come back in feet on the page.
pub(super) fn read(fills: &[Fill], lines: &[[[f64; 2]; 2]], k: f64, dashed: &std::collections::HashSet<usize>) -> Bands {
    let mut out = Bands { edges: vec![false; lines.len()], ..Bands::default() };
    // The shades: each solid fill by its colour.
    let mut by_shade: BTreeMap<[u8; 3], Vec<Shape>> = BTreeMap::new();
    for f in fills.iter().filter(|f| f.solid) {
        let rings: Vec<Vec<P2>> = f.outline.iter().map(|r| r.iter().map(|p| [p[0] * k, p[1] * k]).collect::<Vec<P2>>()).filter(|r: &Vec<P2>| r.len() >= 3).collect();
        if rings.is_empty() {
            continue;
        }
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in rings.iter().flatten() {
            for d in 0..2 {
                lo[d] = lo[d].min(p[d]);
                hi[d] = hi[d].max(p[d]);
            }
        }
        if !lo.iter().chain(hi.iter()).all(|v| v.is_finite()) || hi[0] - lo[0] < THIN_LEAST - INCH / 16.0 && hi[1] - lo[1] < THIN_LEAST - INCH / 16.0 {
            continue;
        }
        let blanked = f.blanked.iter().map(|b| [b[0] * k, b[1] * k, b[2] * k, b[3] * k]).collect();
        by_shade.entry(f.shade).or_default().push(Shape { rings, even_odd: f.even_odd, blanked, lo, hi });
    }
    let mut all_runs: Vec<Run> = Vec::new();
    let mut shades: Vec<Shade> = Vec::new();
    for (_, shapes) in by_shade {
        let shade = Shade { shapes };
        let id = shades.len();
        let runs = strips_of(&shade, id);
        shades.push(shade);
        all_runs.extend(runs);
    }
    if all_runs.is_empty() {
        return out;
    }
    // Runs in one line, joined across what is filled, and across a gap that is an opening.
    let segs: Vec<Seg> = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !dashed.contains(i))
        .map(|(_, l)| {
            let (a, b) = ([l[0][0] * k, l[0][1] * k], [l[1][0] * k, l[1][1] * k]);
            Seg { a, b, len: norm(sub(b, a)) }
        })
        .filter(|s| s.len > 1e-9)
        .collect();
    let mut walls = join_runs(&all_runs, &shades, &segs, &mut out.notes);
    meet_ends(&mut walls);
    // A shade makes walls where at least two of its runs are walls and one meets another: a lone grey bar is a key, a title's band.
    let mut keep_shade = vec![false; shades.len()];
    for s in 0..shades.len() {
        let mine: Vec<usize> = (0..walls.len()).filter(|&i| walls[i].0.shade == s && walls[i].1).collect();
        keep_shade[s] = mine.len() >= 2 && mine.iter().any(|&i| walls[i].2);
    }
    out.walls = walls.into_iter().filter(|(r, long, _)| *long && keep_shade[r.shade]).map(|w| w.0).collect();
    // The lines on the outline of a shape of a kept shade: a band's sides, not lines to pair.
    let mut sides: Vec<(P2, P2)> = Vec::new();
    for (s, sh) in shades.iter().enumerate() {
        if !keep_shade[s] {
            continue;
        }
        for shape in &sh.shapes {
            for r in &shape.rings {
                for i in 0..r.len() {
                    sides.push((r[i], r[(i + 1) % r.len()]));
                }
            }
        }
    }
    for (li, l) in lines.iter().enumerate() {
        let (a, b) = ([l[0][0] * k, l[0][1] * k], [l[1][0] * k, l[1][1] * k]);
        out.edges[li] = sides.iter().any(|&(p, q)| {
            let len = norm(sub(q, p));
            if len < 1e-9 {
                return false;
            }
            let u = [(q[0] - p[0]) / len, (q[1] - p[1]) / len];
            let n = perp(u);
            [a, b].iter().all(|e| dot(n, sub(*e, p)).abs() <= LINE_TOL && dot(u, sub(*e, p)) >= -LINE_TOL && dot(u, sub(*e, p)) <= len + LINE_TOL)
        });
    }
    out.shades = shades.into_iter().enumerate().filter(|(s, _)| keep_shade[*s]).map(|(_, sh)| sh).collect();
    let kept: Vec<usize> = (0..keep_shade.len()).filter(|&s| keep_shade[s]).collect();
    for w in out.walls.iter_mut() {
        w.shade = kept.iter().position(|&s| s == w.shade).unwrap_or(0);
    }
    out
}

/// The straight strips of one shade's bands.
fn strips_of(shade: &Shade, id: usize) -> Vec<Run> {
    // Each side of each shape, where it is on the outline of the shade's fill.
    let mut pieces: Vec<Side> = Vec::new();
    for (si, shape) in shade.shapes.iter().enumerate() {
        for r in &shape.rings {
            for i in 0..r.len() {
                let (a, b) = canon(r[i], r[(i + 1) % r.len()]);
                let len = norm(sub(b, a));
                if len < INCH / 4.0 {
                    continue;
                }
                let u = unit(sub(b, a));
                let n = perp(u);
                let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                let sign = if shape.holds_drawn([mid[0] + n[0] * LOOK_OUT, mid[1] + n[1] * LOOK_OUT]) {
                    1.0
                } else if shape.holds_drawn([mid[0] - n[0] * LOOK_OUT, mid[1] - n[1] * LOOK_OUT]) {
                    -1.0
                } else {
                    continue;
                };
                let (ta, tb) = (dot(u, a), dot(u, b));
                let steps = ((tb - ta) / STEP).ceil().max(1.0) as usize;
                let h = (tb - ta) / steps as f64;
                let mut iv: Iv = Vec::new();
                for s in 0..steps {
                    let t = ta + (s as f64 + 0.5) * h;
                    let p = at(u, n, t, dot(n, a));
                    let outside = [p[0] - n[0] * sign * LOOK_OUT, p[1] - n[1] * sign * LOOK_OUT];
                    let inside = [p[0] + n[0] * sign * LOOK_OUT, p[1] + n[1] * sign * LOOK_OUT];
                    let others = shade.shapes.iter().enumerate().any(|(oj, o)| oj != si && o.holds(outside)) || shape.holds(outside);
                    if !others && shade.holds(inside) {
                        iv.push((t - h / 2.0, t + h / 2.0));
                    }
                }
                let iv = merged(iv, 1e-9);
                if !iv.is_empty() {
                    pieces.push(Side { u, sign, c: dot(n, a), iv });
                }
            }
        }
    }
    // Pieces on one line, the fill on one side of them, are one side.
    let mut sides: Vec<Side> = Vec::new();
    for p in pieces {
        match sides.iter_mut().find(|s| s.sign == p.sign && cross(s.u, p.u).abs() <= ANGLE_FACE && (s.c - dot(perp(s.u), at(p.u, perp(p.u), 0.0, p.c))).abs() <= LINE_TOL) {
            Some(s) => {
                let along = p.iv.iter().map(|&(x, y)| {
                    let (q0, q1) = (at(p.u, perp(p.u), x, p.c), at(p.u, perp(p.u), y, p.c));
                    let (a, b) = (dot(s.u, q0), dot(s.u, q1));
                    (a.min(b), a.max(b))
                });
                let mut all = s.iv.clone();
                all.extend(along);
                s.iv = merged(all, INCH / 16.0);
            }
            None => sides.push(p),
        }
    }
    // Strips: a side with the fill above it, and the nearest side above it with the fill below, a wall's thickness off, filled between.
    let mut strips: Vec<Run> = Vec::new();
    for a in sides.iter().filter(|s| s.sign > 0.0) {
        let n = perp(a.u);
        let mut over: Vec<(f64, &Side)> = sides
            .iter()
            .filter(|b| b.sign < 0.0 && cross(a.u, b.u).abs() <= ANGLE_PAIR)
            .map(|b| (dot(n, at(b.u, perp(b.u), 0.0, b.c)) - a.c, b))
            .filter(|(d, _)| *d >= THIN_LEAST - INCH / 16.0 && *d <= THICK_MOST + INCH / 16.0)
            .collect();
        over.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut left = a.iv.clone();
        for (d, b) in over {
            let b_iv: Iv = {
                let mut v: Iv = b.iv.iter().map(|&(x, y)| {
                    let (q0, q1) = (at(b.u, perp(b.u), x, b.c), at(b.u, perp(b.u), y, b.c));
                    let (p, q) = (dot(a.u, q0), dot(a.u, q1));
                    (p.min(q), p.max(q))
                }).collect();
                v.sort_by(|x, y| x.0.total_cmp(&y.0));
                v
            };
            let cc = a.c + d / 2.0;
            let mut taken: Iv = Vec::new();
            for (t0, t1) in intersect(&left, &b_iv) {
                if t1 - t0 < INCH / 4.0 {
                    continue;
                }
                let n_s = ((t1 - t0) / (INCH / 2.0)).ceil().max(2.0) as usize;
                let filled = (0..=n_s).all(|i| {
                    let t = t0 + INCH / 16.0 + (t1 - t0 - INCH / 8.0) * i as f64 / n_s as f64;
                    shade.holds(at(a.u, n, t, cc))
                });
                if filled {
                    strips.push(Run { u: a.u, cc, thick: d, t0, t1, openings: Vec::new(), shade: id });
                    taken.push((t0, t1));
                }
            }
            // What was taken is no longer open for a farther side.
            if !taken.is_empty() {
                let mut rest: Iv = Vec::new();
                for &(x, y) in &left {
                    let mut from = x;
                    for &(p, q) in taken.iter().filter(|&&(p, q)| q > x && p < y) {
                        if p > from {
                            rest.push((from, p));
                        }
                        from = from.max(q);
                    }
                    if from < y {
                        rest.push((from, y));
                    }
                }
                left = rest;
            }
        }
    }
    // A strip shorter than it is thick is a band's end or a stub: kept only where it is in line with a longer strip.
    let in_line = |x: &Run, y: &Run| cross(x.u, y.u).abs() <= ANGLE_PAIR && (x.cc - y.cc * dot(x.u, y.u).signum()).abs() <= IN_LINE && (x.thick - y.thick).abs() <= THICK_SAME;
    let squat: Vec<bool> = strips.iter().map(|s| s.t1 - s.t0 < s.thick).collect();
    let keep: Vec<bool> = (0..strips.len()).map(|i| !squat[i] || (0..strips.len()).any(|j| !squat[j] && in_line(&strips[i], &strips[j]))).collect();
    let mut kept: Vec<Run> = strips.into_iter().zip(keep).filter(|(_, k)| *k).map(|(s, _)| s).collect();
    // A strip mostly inside a longer strip that runs another way is that strip's.
    let inside_of = |s: &Run, o: &Run| -> bool {
        let n = perp(s.u);
        let mut hit = 0;
        for i in 0..5 {
            for j in 0..3 {
                let t = s.t0 + (s.t1 - s.t0) * (i as f64 + 0.5) / 5.0;
                let c = s.cc - s.thick / 2.0 + s.thick * (j as f64 + 0.5) / 3.0;
                hit += usize::from(o.off(at(s.u, n, t, c)) <= 1e-9);
            }
        }
        hit * 2 > 15
    };
    let lens: Vec<f64> = kept.iter().map(|s| s.t1 - s.t0).collect();
    let gone: Vec<bool> = (0..kept.len()).map(|i| (0..kept.len()).any(|j| j != i && cross(kept[i].u, kept[j].u).abs() > MEET_SIN && lens[j] > lens[i] && inside_of(&kept[i], &kept[j]))).collect();
    let mut i = 0;
    kept.retain(|_| {
        i += 1;
        !gone[i - 1]
    });
    kept
}

/// The runs of a sheet joined along their lines into walls. Each comes back with whether it is long enough to be a wall and whether
/// an end of it meets another (filled in by `meet_ends`).
fn join_runs(runs: &[Run], shades: &[Shade], segs: &[Seg], notes: &mut Vec<(String, P2)>) -> Vec<(Run, bool, bool)> {
    let n = runs.len();
    let mut g: Vec<usize> = (0..n).collect();
    fn root(g: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while g[r] != r {
            r = g[r];
        }
        r
    }
    for i in 0..n {
        for j in (i + 1)..n {
            let (x, y) = (&runs[i], &runs[j]);
            if x.shade == y.shade && cross(x.u, y.u).abs() <= ANGLE_PAIR && dot(x.u, y.u) > 0.0 && (x.cc - y.cc).abs() <= IN_LINE && (x.thick - y.thick).abs() <= THICK_SAME {
                let (a, b) = (root(&mut g, i), root(&mut g, j));
                g[a] = b;
            }
        }
    }
    let mut lines: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = root(&mut g, i);
        lines.entry(r).or_default().push(i);
    }
    // Whether a wall of another way turns off at a point: the body of a run square to it within half a thickness and a little of it.
    let turns = |p: P2, me: &Run| runs.iter().any(|o| cross(o.u, me.u).abs() > MEET_SIN && o.off(p) <= me.thick / 2.0 + CAP_TOL);
    let mut walls: Vec<(Run, bool, bool)> = Vec::new();
    for members in lines.values() {
        let mut ms: Vec<&Run> = members.iter().map(|&i| &runs[i]).collect();
        ms.sort_by(|x, y| x.t0.total_cmp(&y.t0));
        // The line's place and thickness: the longest run's.
        let main = *ms.iter().max_by(|x, y| (x.t1 - x.t0).total_cmp(&(y.t1 - y.t0))).unwrap();
        let shade = &shades[main.shade];
        let n_ = perp(main.u);
        let mut cur = Run { t0: ms[0].t0, t1: ms[0].t1, openings: Vec::new(), ..main.clone() };
        for m in ms.iter().skip(1) {
            if m.t0 <= cur.t1 + 1e-6 {
                cur.t1 = cur.t1.max(m.t1);
                continue;
            }
            let (g0, g1) = (cur.t1, m.t0);
            let w = g1 - g0;
            let filled = (1..4).all(|q| shade.holds(at(main.u, n_, g0 + w * q as f64 / 4.0, main.cc)));
            if filled || w <= JOINT_MOST {
                cur.t1 = m.t1;
                continue;
            }
            let (p0, p1) = (main.point(g0), main.point(g1));
            let mid = main.point((g0 + g1) / 2.0);
            let split = |cur: &mut Run, walls: &mut Vec<(Run, bool, bool)>| {
                let next = Run { t0: m.t0, t1: m.t1, openings: Vec::new(), ..main.clone() };
                walls.push((std::mem::replace(cur, next), false, false));
            };
            if turns(p0, main) && turns(p1, main) {
                notes.push((format!("the bands of a wall stop for {} at {{at}}, with a wall turning off at each side: two walls, and no door or window between them", inch_said(w)), mid));
                split(&mut cur, &mut walls);
                continue;
            }
            if w > OPENING_MOST {
                notes.push((format!("the bands of a wall stop for {} at {{at}}, wider than any opening: taken as one wall ending and another beginning", inch_said(w)), mid));
                split(&mut cur, &mut walls);
                continue;
            }
            // Something drawn in the gap: a leaf, a swing, glass.
            let in_gap: Vec<&Seg> = segs
                .iter()
                .filter(|s| {
                    let (t0, t1) = (dot(main.u, s.a), dot(main.u, s.b));
                    let midt = (t0 + t1) / 2.0;
                    let (o0, o1) = (dot(n_, s.a) - main.cc, dot(n_, s.b) - main.cc);
                    midt > g0 + CAP_TOL && midt < g1 - CAP_TOL && t0.min(t1) >= g0 - main.thick && t0.max(t1) <= g1 + main.thick && o0.abs() <= w && o1.abs() <= w
                })
                .collect();
            if w > BARE_GAP_MOST && in_gap.is_empty() {
                notes.push((format!("the bands of a wall stop for {} at {{at}}, wider than 8 ft with nothing drawn in it: taken as one wall ending and another beginning, and no door is found there", inch_said(w)), mid));
                split(&mut cur, &mut walls);
                continue;
            }
            let glass = in_gap
                .iter()
                .filter(|s| {
                    let (o0, o1) = (dot(n_, s.a) - main.cc, dot(n_, s.b) - main.cc);
                    let (t0, t1) = (dot(main.u, s.a), dot(main.u, s.b));
                    cross(main.u, unit(sub(s.b, s.a))).abs() <= ANGLE_PAIR && o0.abs() < main.thick / 2.0 && o1.abs() < main.thick / 2.0 && (t0.max(t1).min(g1) - t0.min(t1).max(g0)) >= GLASS_SHARE * w
                })
                .count();
            cur.openings.push((g0, g1, glass >= 2));
            cur.t1 = m.t1;
            let _ = (p0, p1);
        }
        walls.push((cur, false, false));
    }
    walls
}

/// The ends of the walls: at a corner both are carried to where their centre lines cross; at a tee the one that runs into the other
/// stops at its face, as drawn. Then whether each is long enough to be a wall: the length of its longer side, out to the outside of a
/// corner, at least `MIN_FACE`.
fn meet_ends(walls: &mut [(Run, bool, bool)]) {
    let n = walls.len();
    let mut new_ends: Vec<[f64; 2]> = walls.iter().map(|w| [w.0.t0, w.0.t1]).collect();
    let mut corner_add = vec![0.0f64; n];
    let mut meets = vec![false; n];
    for i in 0..n {
        let r = &walls[i].0;
        let nr = perp(r.u);
        for end in 0..2 {
            let t_end = if end == 0 { r.t0 } else { r.t1 };
            let mut best: Option<(f64, f64, bool, f64)> = None;
            for j in 0..n {
                if j == i {
                    continue;
                }
                let q = &walls[j].0;
                let sinv = cross(r.u, q.u);
                if sinv.abs() < MEET_SIN {
                    continue;
                }
                // Where the two centre lines cross: along r and along q.
                let nq = perp(q.u);
                // r.point(t) on q's centre line: dot(nq, u_r t + n_r cc_r) = cc_q.
                let tr = (q.cc - r.cc * dot(nq, nr)) / dot(nq, r.u);
                let x = r.point(tr);
                let tq = dot(q.u, x);
                let s = if end == 0 { r.t0 - tr } else { tr - r.t1 };
                if s.abs() > q.thick / 2.0 + CAP_TOL || tq < q.t0 - r.thick / 2.0 - CAP_TOL || tq > q.t1 + r.thick / 2.0 + CAP_TOL {
                    continue;
                }
                let corner = tq <= q.t0 + r.thick / 2.0 + CAP_TOL || tq >= q.t1 - r.thick / 2.0 - CAP_TOL;
                if best.is_none_or(|b| s.abs() < b.0) {
                    best = Some((s.abs(), tr, corner, q.thick));
                }
            }
            if let Some((_, tr, corner, qt)) = best {
                meets[i] = true;
                if corner {
                    new_ends[i][end] = tr;
                    corner_add[i] += qt / 2.0;
                }
            }
            let _ = t_end;
        }
    }
    for i in 0..n {
        let w = &mut walls[i];
        w.0.t0 = new_ends[i][0];
        w.0.t1 = new_ends[i][1];
        w.0.openings.retain(|o| o.0 >= w.0.t0 - 1e-9 && o.1 <= w.0.t1 + 1e-9);
        w.1 = w.0.t1 - w.0.t0 + corner_add[i] >= MIN_FACE - 1e-6;
        w.2 = meets[i];
    }
}
