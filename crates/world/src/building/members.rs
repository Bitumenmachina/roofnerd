//! Joists and rafters counted across a floor and a roof plane (call 165).
//!
//! Ours. BIMCraft lays out nothing across a floor or a roof (`research/structure-port-survey.md`:
//! only `timber.rs`, one wall, ported here as `framing::frame`), so the layout is the framer's
//! own rule, JLC's "joists = floor width / spacing + 1", and its stations are laid the way
//! `timber.rs` lays a wall's studs: on multiples of the spacing from one end.
//!
//! `members_across` takes an outline on plan, the way the members run and a spacing, and
//! gives the length on plan of every member. One function for a floor's joists and a roof
//! plane's rafters; a rafter's length on the slope is its length here times the plane's
//! slope factor, which is the caller's. Nothing is sized: the lumber is the priced line's
//! words, typed, and is not looked at here. Hangers, blocking, bridging, doubled joists under
//! a partition and the headers round a stair are not in the count.
//!
//! The rule:
//! * A member is 1 1/2 in thick. Its middle is 3/4 in past its layout mark.
//! * An **edge member** lies 3/4 in inside every edge of the outline that runs with the
//!   members (a rim or end joist; the rafter at a rake), as long as that edge.
//! * **Marks** are at each multiple of the spacing from the outline's first side, square to
//!   the members (its west or south end first); the member at a mark is the line there cut to
//!   the outline: one piece for each length of it that lies inside.
//! * A mark that lies within a member's thickness of an edge member is that joist where the
//!   two lie one along the other: the longer is counted and the shorter is not (a mark's piece
//!   over the same length as the edge member is the edge member; a mark's piece that runs the
//!   whole of a shorter edge member, as a mark falling on a notch's edge does, is the joist and
//!   the edge member is a part of it). A member is one joist, counted once (call 179, C3).
//! * A piece under 6 in long is not a piece: it is left out, and the figure says how many.

use crate::components::P2;

/// How thick a member is: 1 1/2 in.
pub const MEMBER_THICKNESS_FT: f64 = 1.5 / 12.0;
/// How long a piece has to be to be one: 6 in.
pub const SHORTEST_PIECE_FT: f64 = 0.5;

/// What was laid across an outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Across {
    /// The length on plan of each member, edge members first, then by their marks.
    pub pieces: Vec<f64>,
    /// How many were under 6 in and left out.
    pub left_out: usize,
}

impl Across {
    pub fn count(&self) -> usize {
        self.pieces.len()
    }
    pub fn total(&self) -> f64 {
        self.pieces.iter().sum()
    }
    pub fn longest(&self) -> f64 {
        self.pieces.iter().copied().fold(0.0, f64::max)
    }
}

const EPS: f64 = 1.0e-9;

/// An edge runs with the members, and a mark is on an edge, within 1/16 in (call 180, C1): a floor traced or turned and
/// written to four places is never square to the last digit, and its count does not turn on it.
pub const ON_THE_EDGE_FT: f64 = 1.0 / 192.0;

/// The unit vector square to `u` that points east, or north where `u` points that way.
fn across(u: P2) -> P2 {
    let v = [-u[1], u[0]];
    if v[0] < -EPS || (v[0].abs() <= EPS && v[1] < 0.0) {
        [-v[0], -v[1]]
    } else {
        v
    }
}

fn unit(run: P2) -> Result<P2, String> {
    let long = run[0].hypot(run[1]);
    if !(long.is_finite() && long > EPS) {
        return Err("the way the members run is not a direction".into());
    }
    Ok([run[0] / long, run[1] / long])
}

/// Whether a point is inside an outline given as (along, across) points: crossings of a
/// line along `a` at its `across`, counted.
fn inside(ring: &[P2], a: f64, b: f64) -> bool {
    let mut inside = false;
    for i in 0..ring.len() {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        if (p[1] > b) != (q[1] > b) && a < p[0] + (b - p[1]) / (q[1] - p[1]) * (q[0] - p[0]) {
            inside = !inside;
        }
    }
    inside
}

/// The rim: the true length of every edge the members' ends meet, that is every edge that does not run with them
/// (call 180, C2: an edge at an angle is as long as it is, not as long as it is square to the joists).
pub fn rim_length(outline: &[P2], run: P2) -> Result<f64, String> {
    let u = unit(run)?;
    let v = across(u);
    Ok((0..outline.len()).map(|i| {
        let (p, q) = (outline[i], outline[(i + 1) % outline.len()]);
        let (a, b) = ((q[0] - p[0]) * u[0] + (q[1] - p[1]) * u[1], (q[0] - p[0]) * v[0] + (q[1] - p[1]) * v[1]);
        if b.abs() <= ON_THE_EDGE_FT && a.abs() > EPS { 0.0 } else { a.hypot(b) }
    }).sum())
}

/// Members across `outline` (feet on the plan, either way round) running along `run`, on
/// marks `spacing` apart from the outline's first side.
pub fn members_across(outline: &[P2], run: P2, spacing: f64) -> Result<Across, String> {
    let (laid, left_out) = members_laid(outline, run, spacing)?;
    Ok(Across { pieces: laid.iter().map(|m| m.0).collect(), left_out })
}

/// The members `members_across` counts, each placed: its length on plan and its two ends on
/// the plan, in the order it counts them (edge members first, then by their marks), and how
/// many were under 6 in and left out. A window draws these; it works out none of them.
pub fn members_placed(outline: &[P2], run: P2, spacing: f64) -> Result<(Vec<[P2; 2]>, usize), String> {
    let (laid, left_out) = members_laid(outline, run, spacing)?;
    Ok((laid.iter().map(|m| [m.1, m.2]).collect(), left_out))
}

type Laid = (f64, P2, P2);

/// A bearing's line is taken this far past each of its ends, in feet (call 428): 6 in, so that a wall drawn to the
/// middle of the wall it meets still bears the member that runs along that wall.
pub const BEARING_REACH_FT: f64 = 0.5;

/// The shortest piece a member is cut to at a bearing, in feet (call 431): 4 ft, half the shortest stick a yard
/// stocks. A cut that would leave less is not made: the member runs on over that bearing.
pub const SHORTEST_BETWEEN_BEARINGS_FT: f64 = 4.0;

/// What a bearing did to the members laid over it (call 431): whether any member crosses its line, whether any was
/// cut there, and (call 434) whether any runs on over it uncut between its ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Met {
    pub crossed: bool,
    pub cut: bool,
    pub run_over: bool,
}

/// `members_across`, each member cut where the line of something it bears on crosses it (call 428): each piece is a
/// member. A cut that would leave a piece under 4 ft is not made (call 431). Beside it, for each bearing, what it met.
pub fn members_across_cut(outline: &[P2], run: P2, spacing: f64, bearings: &[[P2; 2]]) -> Result<(Across, Vec<Met>), String> {
    let (laid, left_out) = members_laid(outline, run, spacing)?;
    let (laid, met) = cut_at(laid, bearings);
    Ok((Across { pieces: laid.iter().map(|m| m.0).collect(), left_out }, met))
}

/// `members_placed`, cut the same way: what a window draws is what is counted.
pub fn members_placed_cut(outline: &[P2], run: P2, spacing: f64, bearings: &[[P2; 2]]) -> Result<(Vec<[P2; 2]>, usize), String> {
    let (laid, left_out) = members_laid(outline, run, spacing)?;
    Ok((cut_at(laid, bearings).0.iter().map(|m| [m.1, m.2]).collect(), left_out))
}

/// Each laid member cut at each bearing's line that crosses it, the pieces in the member's place and in order along it.
/// Where a cut would leave a piece under `SHORTEST_BETWEEN_BEARINGS_FT`, the shortest such piece is joined to the
/// shorter of its neighbours, and so on until no piece is that short.
fn cut_at(laid: Vec<Laid>, bearings: &[[P2; 2]]) -> (Vec<Laid>, Vec<Met>) {
    let mut met = vec![Met::default(); bearings.len()];
    if bearings.is_empty() {
        return (laid, met);
    }
    // Each bearing's line, taken past its ends.
    let reached: Vec<Option<(P2, P2)>> = bearings
        .iter()
        .map(|[p, q]| {
            let long = (q[0] - p[0]).hypot(q[1] - p[1]);
            (long > EPS).then(|| {
                let e = [(q[0] - p[0]) / long * BEARING_REACH_FT, (q[1] - p[1]) / long * BEARING_REACH_FT];
                ([p[0] - e[0], p[1] - e[1]], [q[0] - p[0] + 2.0 * e[0], q[1] - p[1] + 2.0 * e[1]])
            })
        })
        .collect();
    let mut out = Vec::with_capacity(laid.len());
    for (long, a, b) in laid {
        if long <= EPS {
            out.push((long, a, b));
            continue;
        }
        let d = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        // Where along the member each bearing crosses it, within its length.
        let mut at: Vec<(f64, usize)> = Vec::new();
        for (i, line) in reached.iter().enumerate() {
            let Some((p, w)) = line else { continue };
            let cross = d[0] * w[1] - d[1] * w[0];
            if cross.abs() <= 1.0e-6 * w[0].hypot(w[1]) {
                continue;
            }
            let ap = [p[0] - a[0], p[1] - a[1]];
            let t = (ap[0] * w[1] - ap[1] * w[0]) / cross;
            let s = (ap[0] * d[1] - ap[1] * d[0]) / cross;
            if (-EPS..=1.0 + EPS).contains(&s) && (-ON_THE_EDGE_FT..=long + ON_THE_EDGE_FT).contains(&t) {
                met[i].crossed = true;
                at.push((t.clamp(0.0, long), i));
            }
        }
        at.sort_by(|x, y| x.0.total_cmp(&y.0));
        // Bearings that cross it at one place are one cut.
        let mut cuts: Vec<(f64, Vec<usize>)> = Vec::new();
        for (t, i) in at {
            match cuts.last_mut() {
                Some((last, who)) if t - *last <= ON_THE_EDGE_FT => who.push(i),
                _ => cuts.push((t, vec![i])),
            }
        }
        // No piece is left shorter than the shortest a member is cut to.
        while !cuts.is_empty() {
            let ends: Vec<f64> = std::iter::once(0.0).chain(cuts.iter().map(|c| c.0)).chain(std::iter::once(long)).collect();
            let (k, short) = (0..ends.len() - 1).map(|k| (k, ends[k + 1] - ends[k])).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or((0, f64::MAX));
            // To a sixteenth of an inch: a piece of 4 ft worked on a skew is 4 ft (call 434).
            if short >= SHORTEST_BETWEEN_BEARINGS_FT - ON_THE_EDGE_FT {
                break;
            }
            // Piece `k` lies between cut `k - 1` and cut `k`: the cut on the side of its shorter neighbour goes.
            let gone = if k == 0 {
                0
            } else if k == cuts.len() {
                k - 1
            } else if ends[k] - ends[k - 1] <= ends[k + 2] - ends[k + 1] {
                k - 1
            } else {
                k
            };
            // A member that only ends on a thing does not run on over it.
            let (t, who) = cuts.remove(gone);
            if t > ON_THE_EDGE_FT && t < long - ON_THE_EDGE_FT {
                for i in who {
                    met[i].run_over = true;
                }
            }
        }
        let mut from = 0.0;
        for (t, who) in cuts {
            for i in who {
                met[i].cut = true;
            }
            out.push((t - from, [a[0] + d[0] * from, a[1] + d[1] * from], [a[0] + d[0] * t, a[1] + d[1] * t]));
            from = t;
        }
        out.push((long - from, [a[0] + d[0] * from, a[1] + d[1] * from], b));
    }
    (out, met)
}

fn members_laid(outline: &[P2], run: P2, spacing: f64) -> Result<(Vec<Laid>, usize), String> {
    if outline.len() < 3 {
        return Err("an outline has at least 3 corners".into());
    }
    if !(spacing.is_finite() && spacing > EPS) {
        return Err("the spacing is not a length of more than nothing".into());
    }
    let u = unit(run)?;
    let v = across(u);
    // The outline as (along the members, across them).
    let ring: Vec<P2> = outline.iter().map(|p| [p[0] * u[0] + p[1] * u[1], p[0] * v[0] + p[1] * v[1]]).collect();
    let (low, high) = ring.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])));
    let half = MEMBER_THICKNESS_FT / 2.0;
    let mut pieces: Vec<Laid> = Vec::new();
    let mut left_out = 0;
    // A piece lies along the members at `across`, from `lo` to `hi` along them.
    let back = |lo: f64, hi: f64, at: f64| -> (P2, P2) { ([u[0] * lo + v[0] * at, u[1] * lo + v[1] * at], [u[0] * hi + v[0] * at, u[1] * hi + v[1] * at]) };
    let mut keep = |lo: f64, hi: f64, at: f64, pieces: &mut Vec<Laid>| {
        if hi - lo < SHORTEST_PIECE_FT - EPS {
            left_out += 1;
        } else {
            let (from, to) = back(lo, hi, at);
            pieces.push((hi - lo, from, to));
        }
    };
    // Edge members: each edge that runs with the members, 3/4 in inside, as long as the edge.
    let mut edges: Vec<(f64, f64, f64)> = Vec::new();
    for i in 0..ring.len() {
        let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
        if (p[1] - q[1]).abs() > ON_THE_EDGE_FT || (p[0] - q[0]).abs() <= EPS {
            continue;
        }
        let (lo, hi) = (p[0].min(q[0]), p[0].max(q[0]));
        let middle = (lo + hi) / 2.0;
        // Inside is the side the outline lies on.
        let b = if inside(&ring, middle, p[1] + 1.0e-4) { p[1] + half } else { p[1] - half };
        edges.push((b, lo, hi));
    }
    // Marks, from the first side: the line there cut to the outline.
    let mut marked: Vec<(f64, f64, f64)> = Vec::new();
    let mut dropped = vec![false; edges.len()];
    let mut k = 0usize;
    loop {
        let b = low + k as f64 * spacing + half;
        k += 1;
        if b >= high - EPS {
            break;
        }
        let mut cuts: Vec<f64> = Vec::new();
        for i in 0..ring.len() {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            if (p[1] > b) != (q[1] > b) {
                cuts.push(p[0] + (b - p[1]) / (q[1] - p[1]) * (q[0] - p[0]));
            }
        }
        cuts.sort_by(f64::total_cmp);
        for pair in cuts.chunks_exact(2) {
            let length = pair[1] - pair[0];
            if length <= EPS {
                continue;
            }
            // A member is one joist. Where this piece and an edge member lie one along the other,
            // within a member's thickness, the longer is the joist (the same length: the edge
            // member), and the shorter is a part of it and is not counted again.
            let mut is_an_edge = false;
            for (i, (eb, lo, hi)) in edges.iter().enumerate() {
                if (b - eb).abs() > MEMBER_THICKNESS_FT + EPS {
                    continue;
                }
                let (edge_in_piece, piece_in_edge) = (*lo >= pair[0] - 1.0e-6 && *hi <= pair[1] + 1.0e-6, pair[0] >= *lo - 1.0e-6 && pair[1] <= *hi + 1.0e-6);
                if piece_in_edge {
                    is_an_edge = true;
                } else if edge_in_piece {
                    dropped[i] = true;
                }
            }
            if !is_an_edge {
                marked.push((pair[0], pair[1], b));
            }
        }
        if k > 100_000 {
            return Err("that many members are not a floor or a roof: check the spacing".into());
        }
    }
    for (i, (at, lo, hi)) in edges.iter().enumerate() {
        if !dropped[i] {
            keep(*lo, *hi, *at, &mut pieces);
        }
    }
    for (lo, hi, at) in marked {
        keep(lo, hi, at, &mut pieces);
    }
    Ok((pieces, left_out))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1.0e-9
    }

    /// 24 ft by 16 ft at 16 in: joists across the short way. Edge joists 0.0625 ft inside the
    /// west and east edges; marks every 1.3333 ft from the west, 1 to 17 (the mark at 0 is the
    /// west edge joist; the one at 24.0625 is past the east edge): 19 joists, JLC's
    /// 24 / 1.3333 + 1 = 19, each 16 ft: 304 LF; the rim 2 x 24 = 48 LF.
    #[test]
    fn a_floor_24_by_16_at_16_in_has_19_joists_of_16_ft_and_48_ft_of_rim_the_short_way() {
        let floor = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
        let a = members_across(&floor, [0.0, 1.0], 16.0 / 12.0).unwrap();
        assert_eq!(a.count(), 19);
        assert!(near(a.total(), 304.0) && near(a.longest(), 16.0) && a.left_out == 0);
        assert!(near(rim_length(&floor, [0.0, 1.0]).unwrap(), 48.0));
    }

    /// The long way: marks along the 16 ft, 11 of them (1.3958 to 14.7292), and two edge
    /// joists: 13 joists of 24 ft, 312 LF; the rim 2 x 16 = 32 LF.
    #[test]
    fn the_same_floor_the_long_way_has_13_joists_of_24_ft_and_32_ft_of_rim() {
        let floor = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
        let a = members_across(&floor, [1.0, 0.0], 16.0 / 12.0).unwrap();
        assert_eq!(a.count(), 13);
        assert!(near(a.total(), 312.0) && near(a.longest(), 24.0));
        assert!(near(rim_length(&floor, [1.0, 0.0]).unwrap(), 32.0));
    }

    /// The L: 0,0; 24,0; 24,10; 12,10; 12,16; 0,16, joists running north. Edge joists inside
    /// the west edge (16 ft), the east edge (10 ft) and the edge at east 12 (6 ft, at 11.9375).
    /// Marks 1 to 8 are 16 ft (8 joists), marks 9 to 17 are 10 ft (9 joists): 20 joists,
    /// (1 + 8) x 16 + 6 + (9 + 1) x 10 = 144 + 6 + 100 = 250 LF; rim 24 + 12 + 12 = 48 LF.
    #[test]
    fn an_l_shaped_floor_has_20_joists_250_ft_and_48_ft_of_rim() {
        let l = [[0.0, 0.0], [24.0, 0.0], [24.0, 10.0], [12.0, 10.0], [12.0, 16.0], [0.0, 16.0]];
        let a = members_across(&l, [0.0, 1.0], 16.0 / 12.0).unwrap();
        assert_eq!(a.count(), 20);
        assert!(near(a.total(), 250.0) && near(a.longest(), 16.0), "{a:?}");
        assert!(near(rim_length(&l, [0.0, 1.0]).unwrap(), 48.0));
    }

    /// The L mirrored (the notch at the northwest): 0,0; 24,0; 24,16; 12,16; 12,10; 0,10, joists
    /// north. Edge joists at 0.0625 (10 ft), 23.9375 (16 ft) and 12.0625 (6 ft, from 10 to 16).
    /// Marks 1 to 17 at 1.3333k + 0.0625: 1 to 8 are 10 ft (80 LF); mark 9 falls at 12.0625, on
    /// the notch's edge, and is the joist of 16 ft there, the 6 ft edge member a part of it;
    /// marks 10 to 17 are 16 ft. Joists 3 edge - 1 + 17 marks = 19; LF 10 + 16 + 8 x 10 + 9 x 16
    /// = 250; rim 24 + 12 + 12 = 48. The same floor as the L, mirrored: the same figures.
    #[test]
    fn an_l_with_its_notch_on_the_other_side_has_19_joists_250_ft_and_48_ft_of_rim_a_mark_on_the_notchs_edge_is_one_joist() {
        let l = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [12.0, 16.0], [12.0, 10.0], [0.0, 10.0]];
        let a = members_across(&l, [0.0, 1.0], 16.0 / 12.0).unwrap();
        assert_eq!(a.count(), 19, "{a:?}");
        assert!(near(a.total(), 250.0) && near(a.longest(), 16.0), "{a:?}");
        assert!(near(rim_length(&l, [0.0, 1.0]).unwrap(), 48.0));
        // The same floor turned a quarter, joists running east: the same 19 and 250.
        let turned: Vec<P2> = l.iter().map(|p| [p[1], p[0]]).collect();
        let b = members_across(&turned, [1.0, 0.0], 16.0 / 12.0).unwrap();
        assert_eq!(b.count(), 19, "{b:?}");
        assert!(near(b.total(), 250.0), "{b:?}");
    }

    /// The U: 0,0; 30,0; 30,20; 20,20; 20,8; 10,8; 10,20; 0,20, joists north. Edge joists at
    /// 0.0625 (20 ft), 29.9375 (20), 9.9375 (12, from 8 to 20) and 20.0625 (12). Marks 1 to 22:
    /// 1 to 7 are 20 ft (140), 8 to 14 are 8 ft in the notch (56), 15 to 22 are 20 ft (160), and
    /// mark 15 falls at 20.0625 on the notch's edge and is the 20 ft joist, the 12 ft edge member
    /// a part of it. Joists 4 edge - 1 + 22 = 25; LF 40 + 12 + 356 = 408.
    #[test]
    fn a_u_has_25_joists_and_408_ft_a_mark_on_the_edge_of_its_notch_is_one_joist() {
        let u = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [20.0, 20.0], [20.0, 8.0], [10.0, 8.0], [10.0, 20.0], [0.0, 20.0]];
        let a = members_across(&u, [0.0, 1.0], 16.0 / 12.0).unwrap();
        assert_eq!(a.count(), 25, "{a:?}");
        assert!(near(a.total(), 408.0), "{a:?}");
    }

    /// A gable plane 24 ft along the eave and 8 ft up the slope: an edge rafter at each rake and
    /// marks 1 to 11 at 24 in: 13 rafters of 8 ft on plan (24 / 2 + 1).
    #[test]
    fn a_gable_plane_has_13_rafters_of_8_ft_on_plan() {
        let plane = [[0.0, 0.0], [24.0, 0.0], [24.0, 8.0], [0.0, 8.0]];
        let a = members_across(&plane, [0.0, 1.0], 2.0).unwrap();
        assert_eq!(a.count(), 13);
        assert!(near(a.total(), 104.0) && a.left_out == 0);
    }

    /// The long hip plane (eave 24, ridge 8): no edge runs with the rafters; the rafter at x is
    /// min(x, 8, 24 - x) on plan. Marks 0.0625, 2.0625, ... 22.0625: the first is under 6 in and
    /// left out and said; 11 rafters, 63.9375 ft on plan. The short plane (a triangle on 16 ft):
    /// 2.0625 to 7.9375 and back to 1.9375: 7 rafters, 31.9375 ft, and the one at 0.0625 left out.
    #[test]
    fn the_planes_of_a_hip_roof_have_no_edge_rafters_and_leave_out_the_sliver_at_the_corner() {
        let long = [[0.0, 0.0], [24.0, 0.0], [16.0, 8.0], [8.0, 8.0]];
        let a = members_across(&long, [0.0, 1.0], 2.0).unwrap();
        assert_eq!((a.count(), a.left_out), (11, 1));
        assert!(near(a.total(), 63.9375), "{a:?}");
        let short = [[0.0, 0.0], [16.0, 0.0], [8.0, 8.0]];
        let b = members_across(&short, [0.0, 1.0], 2.0).unwrap();
        assert_eq!((b.count(), b.left_out), (7, 1));
        assert!(near(b.total(), 31.9375), "{b:?}");
    }

    #[test]
    fn what_is_not_an_outline_or_a_spacing_is_refused() {
        let floor = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
        assert!(members_across(&floor[..2], [0.0, 1.0], 1.0).is_err());
        assert!(members_across(&floor, [0.0, 1.0], 0.0).is_err());
        assert!(members_across(&floor, [0.0, 0.0], 1.0).is_err());
    }
}
