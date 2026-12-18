//! Call 319: a level's pad footings, posts and beams in its takeoff, and a nominal size written with spaces ("5/4 x 6") read as
//! "5/4x6" is. Every job here is made up. The figures are worked by hand in demos/structure-takeoff.md.

use plumbline_world::building::{storey_totals, StoreyTotals};
use plumbline_world::editing as ed;
use plumbline_world::trim::{self, PieceKind as PK};
use plumbline_world::value::Status;
use plumbline_world::*;

fn known() -> ed::Entered<'static> {
    ed::Entered { status: Status::Known, source: "made-up survey" }
}
fn assumed() -> ed::Entered<'static> {
    ed::Entered { status: Status::Assumed, source: "drawn size, not an engineer's" }
}
fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}
fn figure(job: &mut Job, path: &str, name: &str) -> Derived {
    let e = job.find(path).unwrap();
    job.world.get::<Measure>(e).unwrap().0[name].clone()
}

/// The page's job: "Post and beam". A ground level at 0 ft, 9 ft high; four Known walls of a 24 by 16 box, 6 in; a strip footing
/// "Footing 20 x 10" (20 in, Assumed) 10 in deep under them; a beam "LVL 3 1/2 x 11 7/8" from 12,0 to 12,16, its top at 9 ft; two
/// posts "6x6 post" 8 ft high at 12,4 and 12,12; two pads "Pad 36 x 36" (3 ft by 3 ft, Assumed) 12 in thick at 12,4 and 12,12,
/// their tops 1 ft below the floor.
struct Yard {
    job: Job,
    beam: String,
    posts: Vec<String>,
    pads: Vec<String>,
}

fn yard() -> Yard {
    let mut job = Job::new("Post and beam (not a real job)", "test", "2026-12-12");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let w6 = ed::wall_type(&mut job, "wall 6 in", "6 in", known()).unwrap();
    let ring = [[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]];
    ed::walls(&mut job, &level, &w6, &ring, true, ed::Top::Height("9 ft"), known()).unwrap();
    let ft = ed::footing_type(&mut job, "Footing 20 x 10", "20 in", assumed()).unwrap();
    ed::footings(&mut job, &level, &ft, &ring, true, "10 in", known()).unwrap();
    let lvl = ed::framing_type(&mut job, "LVL 3 1/2 x 11 7/8", Kind::Beam, "3.5 in", Some("11.875 in"), None, assumed()).unwrap();
    let beam = ed::beams(&mut job, &level, &lvl, &[[12.0, 0.0], [12.0, 16.0]], "9 ft", known()).unwrap().remove(0);
    let post = ed::framing_type(&mut job, "6x6 post", Kind::Post, "5.5 in", Some("5.5 in"), None, assumed()).unwrap();
    let posts = [[12.0, 4.0], [12.0, 12.0]].map(|at| ed::post(&mut job, &level, &post, at, Some("8 ft"), None, known()).unwrap()).to_vec();
    let pad = ed::framing_type(&mut job, "Pad 36 x 36", Kind::PadFooting, "3 ft", Some("3 ft"), None, assumed()).unwrap();
    let pads = [[12.0, 4.0], [12.0, 12.0]].map(|at| ed::pad(&mut job, &level, &pad, at, "12 in", "-1 ft", known()).unwrap()).to_vec();
    job.derive();
    Yard { job, beam, posts, pads }
}

fn the_level(job: &mut Job) -> StoreyTotals {
    let mut all = storey_totals(job);
    assert_eq!(all.len(), 1);
    all.remove(0)
}

#[test]
fn the_pages_job_counts_its_pads_posts_and_beam_from_their_own_figures() {
    let mut y = yard();
    let s = the_level(&mut y.job);
    // As before: 4 strip footings, 80.00 LF; 80 x 20/12 x 10/12 = 111.11 CF = 4.1152 CY, Assumed.
    assert_eq!(s.footings.members, 4);
    assert!(near(s.footings.value.unwrap(), 80.0));
    assert!((s.footing_volume.value.unwrap() - 111.111_111 / 27.0).abs() < 1e-4);
    assert_eq!(s.footing_volume.status, Status::Assumed);
    // Two pads, each 3 x 3 x 1 = 9 CF = 1/3 CY: 18 CF = 2/3 CY, Assumed with the type; never added to the strip footings'.
    assert_eq!(s.pad_volume.members, 2);
    assert!(near(s.pad_volume.value.unwrap(), 0.6666), "{:?}", s.pad_volume.value);
    assert_eq!(format!("{:.2}", s.pad_volume.value.unwrap()), "0.67");
    assert_eq!((s.pad_volume.unit, s.pad_volume.status), ("CY", Status::Assumed));
    assert!(s.pad_volume.missing.is_empty());
    // One arithmetic: the sum of the two pads' own volume figures.
    let own: f64 = y.pads.clone().iter().map(|p| figure(&mut y.job, p, "volume").value.unwrap()).sum();
    assert!(near(s.pad_volume.value.unwrap(), own));
    // Two posts; one beam, 16.00 LF, Known (its line is), the beam's own length figure.
    assert_eq!(s.posts, 2);
    assert_eq!(s.beams.members, 1);
    assert!(near(s.beams.value.unwrap(), 16.0));
    assert_eq!((s.beams.unit, s.beams.status), ("LF", Status::Known));
    let length = figure(&mut y.job, &y.beam, "length").value.unwrap();
    assert!(near(s.beams.value.unwrap(), length));
    // Nothing is marked: no line is given three ways.
    assert!(s.by_work.pad_volume.is_none() && s.by_work.beams.is_none() && s.by_work.pads.is_none() && s.by_work.posts.is_none());
    // The walls are walls only: four, 80 LF; no post, pad or beam among them.
    assert_eq!(s.walls.members, 4);
}

#[test]
fn a_level_with_none_of_the_three_has_none() {
    let mut job = Job::new("Box (not a real job)", "test", "2026-12-12");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", known()).unwrap();
    let w6 = ed::wall_type(&mut job, "wall 6 in", "6 in", known()).unwrap();
    ed::walls(&mut job, &level, &w6, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), known()).unwrap();
    job.derive();
    let s = the_level(&mut job);
    assert_eq!((s.pad_volume.members, s.posts, s.beams.members), (0, 0, 0));
    // Having none is Known: a level with no pad has, for certain, no pad. And no total is shown as a zero.
    assert_eq!((s.pad_volume.value, s.beams.value), (None, None));
    assert_eq!((s.pad_volume.status, s.beams.status), (Status::Known, Status::Known));
    assert!(s.by_work.pad_volume.is_none() && s.by_work.beams.is_none() && s.by_work.pads.is_none() && s.by_work.posts.is_none());
}

#[test]
fn a_pad_of_unknown_thickness_is_left_out_by_name_and_is_never_zero() {
    let mut y = yard();
    let e = y.job.find(&y.pads[1]).unwrap();
    let mut stood = y.job.world.get::<Stood>(e).unwrap().clone();
    stood.height.value = None;
    stood.height.status = Status::Unknown;
    stood.height.source = "not dug yet".into();
    y.job.put(&y.pads[1], stood).unwrap();
    y.job.derive();
    assert_eq!(figure(&mut y.job, &y.pads[1], "volume").value, None);
    let s = the_level(&mut y.job);
    assert_eq!(s.pad_volume.members, 2);
    assert_eq!(s.pad_volume.value, None, "a total that leaves a pad out is not a total");
    assert_eq!(s.pad_volume.missing, vec![y.pads[1].clone()]);
    assert_eq!(s.pad_volume.status, Status::Unknown);
    // The strip footings' figures do not move.
    assert!((s.footing_volume.value.unwrap() - 111.111_111 / 27.0).abs() < 1e-4);
}

#[test]
fn pads_posts_and_beams_are_given_three_ways_and_nothing_twice() {
    let mut y = yard();
    // One pad and one post existing to remain, the other pad and the beam to demolish.
    ed::mark(&mut y.job, &[y.pads[0].clone(), y.posts[0].clone()], WorkStatus::Existing, ed::ItsLines::Ask, known()).unwrap();
    ed::mark(&mut y.job, &[y.pads[1].clone(), y.beam.clone()], WorkStatus::Demolish, ed::ItsLines::Ask, known()).unwrap();
    y.job.derive();
    let s = the_level(&mut y.job);
    // The whole is as it stands, as before.
    assert!(near(s.pad_volume.value.unwrap(), 0.6666));
    assert_eq!(s.posts, 2);
    assert!(near(s.beams.value.unwrap(), 16.0));
    let pads = s.by_work.pad_volume.as_ref().unwrap();
    assert_eq!((pads.to_build.members, pads.existing.members, pads.demolish.members), (0, 1, 1));
    assert!(near(pads.existing.value.unwrap(), 0.3333) && near(pads.demolish.value.unwrap(), 0.3333));
    assert!(near(pads.existing.value.unwrap() + pads.demolish.value.unwrap(), s.pad_volume.value.unwrap()));
    assert_eq!(s.by_work.pads, Some([0, 1, 1]));
    assert_eq!(s.by_work.posts, Some([1, 1, 0]));
    let beams = s.by_work.beams.as_ref().unwrap();
    assert_eq!((beams.to_build.members, beams.existing.members, beams.demolish.members), (0, 0, 1));
    assert!(near(beams.demolish.value.unwrap(), 16.0));
    // Nothing counted twice: the three add up to the line.
    let three: usize = pads.parts().iter().map(|(_, x)| x.members).sum();
    assert_eq!(three, s.pad_volume.members);
    // The strip footings were not marked: they are not given three ways.
    assert!(s.by_work.footings.is_none());
}

/// A box with a window and a door, and one trim line: the pieces the line is drawn as.
fn pieces_of(desc: &str, on: &str) -> Vec<trim::Piece> {
    let mut job = Job::new("Trim (not a real job)", "test", "2026-12-12");
    let level = ed::storey(&mut job, "ground", "0 ft", "9 ft", assumed()).unwrap();
    let w6 = ed::wall_type(&mut job, "w6", "6 in", assumed()).unwrap();
    let walls = ed::walls(&mut job, &level, &w6, &[[0.0, 0.0], [24.0, 0.0], [24.0, 16.0], [0.0, 16.0]], true, ed::Top::Height("9 ft"), assumed()).unwrap();
    let wt = ed::opening_type(&mut job, "window 3 ft", Kind::Window, "3 ft", "5 ft", assumed()).unwrap();
    let win = ed::opening(&mut job, &walls[0], Kind::Window, &wt, ed::OnWall::Offset("18 ft"), "2.5 ft", assumed()).unwrap();
    match on {
        "wall" => job.add_line(&walls[0], desc, "corner_board_length", Some(Class::Material), false).unwrap(),
        _ => job.add_line(&win, desc, "casing_length", Some(Class::Material), false).unwrap(),
    };
    job.derive();
    let kind = if on == "wall" { PK::CornerBoard } else { PK::Casing };
    let ps: Vec<trim::Piece> = trim::pieces(&mut job).into_iter().filter(|p| p.kind == kind).collect();
    assert!(!ps.is_empty(), "{desc}: no piece");
    ps
}

#[test]
fn a_size_written_with_spaces_is_read_as_the_size_without_them() {
    let inch = 1.0 / 12.0;
    // Point 6: thickness and width, and what the piece says it is drawn from.
    for (desc, on, t, w, token) in [
        ("Corner boards, 5/4 x 6 cedar", "wall", 1.0, 5.5, "\"5/4x6\""),
        ("Corner boards, 5/4x6 cedar", "wall", 1.0, 5.5, "\"5/4x6\""),
        ("Exterior casing, 5/4 x 4 cedar", "opening", 1.0, 3.5, "\"5/4x4\""),
        ("Exterior casing, 1 x 8", "opening", 0.75, 7.25, "\"1x8\""),
        ("Corner boards, 2 x 6", "wall", 1.5, 5.5, "\"2x6\""),
        ("Corner boards, 1 × 6 cedar", "wall", 0.75, 5.5, "\"1x6\""),
        ("Corner boards, 5/4 x6 cedar", "wall", 1.0, 5.5, "\"5/4x6\""),
    ] {
        for p in pieces_of(desc, on) {
            assert!(near(p.thickness, t * inch) && near(p.width, w * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains(token) && p.sized_from.contains("from the line's own words") && !p.sized_from.contains("names no size"), "{desc}: {}", p.sized_from);
        }
    }
    // Nothing else is newly read: a line that names no size, a size that is not lumber, a part written with spaces inside it.
    for (desc, on) in [("Corner boards, cedar", "wall"), ("24 x 36 window casing", "opening"), ("Corner boards, 5 / 4 x 6 cedar", "wall")] {
        for p in pieces_of(desc, on) {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains("the line names no size"), "{desc}: {}", p.sized_from);
        }
    }
    // A size lumber is sold in and this does not draw is drawn at the drawing size as before, and is named (calls 326 and 328: it
    // said "the line names no size").
    for p in pieces_of("Corner boards, 3 x 6", "wall") {
        assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{p:?}");
        assert!(p.sized_from.contains("3x6 is not a size this draws"), "{}", p.sized_from);
    }
}

#[test]
fn a_size_in_feet_is_a_sheets_and_names_no_size() {
    // Call 326, point 8: feet after the second figure, with a space or without, by word or by mark.
    let inch = 1.0 / 12.0;
    for desc in ["Corner boards, 2 x 4 ft panel", "Corner boards, 2 x 4' panel", "Corner boards, 2x4 ft panel", "Corner boards, 2 x 8 feet lattice", "Corner boards, 1 x 6 foot", "Corner boards, 2x4'"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains("the line names no size"), "{desc}: {}", p.sized_from);
        }
    }
    // Inches after it are read as before.
    for p in pieces_of("Corner boards, 1 x 6 in", "wall") {
        assert!(near(p.width, 5.5 * inch) && near(p.thickness, 0.75 * inch), "{p:?}");
    }
}

#[test]
fn a_second_size_in_the_words_is_said() {
    // Call 326, point 9: the first is drawn; each other, in the order written, joined by "and".
    let inch = 1.0 / 12.0;
    for p in pieces_of("Corner boards, 1 x 4 over 5/4 x 6", "wall") {
        assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{p:?}");
        assert!(p.sized_from.contains("from the line's own words \"1x4\"") && p.sized_from.ends_with("; the line also names 5/4x6"), "{}", p.sized_from);
    }
    for p in pieces_of("Corner boards, 1 x 4 over 5/4 x 6 and 2 x 8, or 1x4", "wall") {
        assert!(p.sized_from.ends_with("; the line also names 5/4x6 and 2x8"), "{}", p.sized_from);
    }
    // A size in feet is not a second size.
    for p in pieces_of("Corner boards, 1 x 4 on a 2 x 4 ft panel", "wall") {
        assert!(!p.sized_from.contains("also names"), "{}", p.sized_from);
    }
}

#[test]
fn a_size_the_trade_writes_that_is_not_drawn_says_so() {
    // Call 326, point 10: drawn 3 1/2 in by 3/4 in, said by its name in place of "the line names no size".
    let inch = 1.0 / 12.0;
    for (desc, token) in [("Corner boards, 1 x 2 cedar", "1x2"), ("Corner boards, 6/4 x 6", "6/4x6"), ("Corner boards, 4 x 4", "4x4"), ("Corner boards, 3/4 x 6", "3/4x6")] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains(&format!("{token} is not a size this draws")) && !p.sized_from.contains("names no size"), "{desc}: {}", p.sized_from);
        }
    }
    // Not written as lumber is, or in feet: still no size.
    for (desc, on) in [("24 x 36 window casing", "opening"), ("Corner boards, 6 x 5/4", "wall"), ("Corner boards, 1 x 2 ft", "wall")] {
        for p in pieces_of(desc, on) {
            assert!(p.sized_from.contains("the line names no size"), "{desc}: {}", p.sized_from);
        }
    }
    // Where one is drawn, one that is not is not said.
    for p in pieces_of("Corner boards, 1 x 2 over 1 x 6", "wall") {
        assert!(near(p.width, 5.5 * inch) && p.sized_from.contains("\"1x6\"") && !p.sized_from.contains("is not a size"), "{}", p.sized_from);
    }
}

#[test]
fn every_size_the_words_name_is_said() {
    // Call 330, point 1: the first size drawn is drawn; every other, drawn or not, in the order written, each once.
    let inch = 1.0 / 12.0;
    for (desc, also) in [("Corner boards, 1x6 over 1x2", "; the line also names 1x2"), ("Corner boards, 1x2 over 1x6", "; the line also names 1x2"), ("Corner boards, 1x6 1x2 1x8", "; the line also names 1x2 and 1x8"), ("Corner boards, 1x6 over 1x2, or 1x2", "; the line also names 1x2")] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 5.5 * inch) && near(p.thickness, 0.75 * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains("from the line's own words \"1x6\"") && p.sized_from.ends_with(also), "{desc}: {}", p.sized_from);
        }
    }
    // Neither drawn: the first is said not to be drawn, the others after it, at the end.
    for p in pieces_of("Corner boards, 1x2 over 3x6", "wall") {
        assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{p:?}");
        assert!(p.sized_from.contains("1x2 is not a size this draws") && p.sized_from.ends_with("; the line also names 3x6"), "{}", p.sized_from);
    }
}

#[test]
fn a_figure_with_more_written_on_it_is_no_lumber_size() {
    // Call 330, point 2: a decimal, a fraction after the second figure, or a digit and a point before the first.
    let inch = 1.0 / 12.0;
    for desc in ["Corner boards, 1 x 6.5", "Corner boards, 1 x 6 1/2", "Corner boards, 1 x 6-1/2", "Corner boards, 1 x 6/4", "Corner boards, 1 x 5/4", "Corner boards, 3/4 x 6 3/4", "Corner boards, 1.2 x 4", "Corner boards, 0.2 x 6"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains("the line names no size") && !p.sized_from.contains("also names"), "{desc}: {}", p.sized_from);
        }
    }
    // A full stop is not a decimal.
    for p in pieces_of("Corner boards, use 1 x 6. Paint.", "wall") {
        assert!(near(p.width, 5.5 * inch) && p.sized_from.contains("\"1x6\""), "{}", p.sized_from);
    }
}

#[test]
fn the_marks_a_phone_types_are_feet_and_inches() {
    // Call 330, point 3: ′ and ’ are feet; ″ and ” are inches.
    let inch = 1.0 / 12.0;
    for desc in ["Corner boards, 2 x 4 \u{2032}", "Corner boards, 2 x 4\u{2019} panel"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch) && p.sized_from.contains("the line names no size"), "{desc}: {}", p.sized_from);
        }
    }
    for desc in ["Corner boards, 1 x 6 \u{2033}", "Corner boards, 1 x 6\u{201d}"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 5.5 * inch) && near(p.thickness, 0.75 * inch) && p.sized_from.contains("\"1x6\""), "{desc}: {}", p.sized_from);
        }
    }
}

#[test]
fn by_between_two_figures_is_x() {
    // Call 330, point 4.
    let inch = 1.0 / 12.0;
    for (desc, t, w, token) in [("Corner boards, 1 by 6", 0.75, 5.5, "\"1x6\""), ("Corner boards, 5/4 BY 6", 1.0, 5.5, "\"5/4x6\"")] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, w * inch) && near(p.thickness, t * inch) && p.sized_from.contains(token), "{desc}: {}", p.sized_from);
        }
    }
    for desc in ["Corner boards, 2 by 4 ft panel", "Corner boards, stand by 6 boards", "Corner boards, paint by 2 coats"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && p.sized_from.contains("the line names no size"), "{desc}: {}", p.sized_from);
        }
    }
}

#[test]
fn of_three_figures_in_a_row_the_first_two_are_the_size() {
    // Call 333, point 1: the second and third figures are never read as one.
    let inch = 1.0 / 12.0;
    for (desc, token) in [("Corner boards, 2 x 2 x 8", "2x2"), ("Corner boards, 1 x 2 x 8", "1x2"), ("Corner boards, 2 by 2 by 8", "2x2"), ("Corner boards, 2x2x8", "2x2")] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch), "{desc}: {p:?}");
            assert!(p.sized_from.contains(&format!("{token} is not a size this draws")) && !p.sized_from.contains("2x8"), "{desc}: {}", p.sized_from);
        }
    }
    for (desc, t, w, token) in [("Corner boards, 2 x 4 x 8", 1.5, 3.5, "\"2x4\""), ("Corner boards, 1 x 6 x 8", 0.75, 5.5, "\"1x6\""), ("Corner boards, 1 by 6 by 8", 0.75, 5.5, "\"1x6\"")] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, w * inch) && near(p.thickness, t * inch) && p.sized_from.contains(token) && !p.sized_from.contains("also names"), "{desc}: {}", p.sized_from);
        }
    }
    // Two sizes, not three figures in a row.
    for p in pieces_of("Corner boards, 1x6 over 1x8", "wall") {
        assert!(p.sized_from.ends_with("; the line also names 1x8"), "{}", p.sized_from);
    }
}

#[test]
fn more_written_on_a_figure_the_other_ways() {
    // Call 333, point 2.
    let inch = 1.0 / 12.0;
    for desc in ["Corner boards, 1 x 6,5", "Corner boards, 1 x 6 - 1/2", "Corner boards, 1 x 6 -1/2", "Corner boards, 1 x 6 1 / 2", "Corner boards, 1 x 6 / 4", "Corner boards, 1x6 -3/4 round"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && near(p.thickness, 0.75 * inch) && p.sized_from.contains("the line names no size"), "{desc}: {}", p.sized_from);
        }
    }
    for desc in ["Corner boards, 1x6, 5.5 in", "Corner boards, 1x6 - 2 pieces", "Corner boards, 1x6 / painted"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 5.5 * inch) && near(p.thickness, 0.75 * inch) && p.sized_from.contains("\"1x6\""), "{desc}: {}", p.sized_from);
        }
    }
}

#[test]
fn a_whole_number_before_a_fraction_makes_no_size() {
    // Call 333, point 3.
    let inch = 1.0 / 12.0;
    for desc in ["Corner boards, 1-1/4 x 6", "Corner boards, 1 1/4 x 6", "Corner boards, 1 1/4x6"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 3.5 * inch) && p.sized_from.contains("the line names no size") && !p.sized_from.contains("1/4x6"), "{desc}: {}", p.sized_from);
        }
    }
    for p in pieces_of("Corner boards, 5/4 x 6", "wall") {
        assert!(near(p.width, 5.5 * inch) && near(p.thickness, 1.0 * inch), "{p:?}");
    }
    // A whole first figure is not a mixed number: two sizes side by side are both said.
    for p in pieces_of("Corner boards, 1x6 1x2 1x8", "wall") {
        assert!(p.sized_from.ends_with("; the line also names 1x2 and 1x8"), "{}", p.sized_from);
    }
}

#[test]
fn a_number_before_a_thickness_by_the_quarter_is_a_count() {
    // Call 337, point 18: 5/4 is a fraction of one or more, and a whole number before it is no mixed number.
    let inch = 1.0 / 12.0;
    for desc in ["Corner boards, 2 5/4x6 boards", "Corner boards, 12 5/4x6", "Corner boards, Item 12 5/4x6", "Corner boards, 3-5/4 x 6", "Corner boards, 2 - 5/4x6"] {
        for p in pieces_of(desc, "wall") {
            assert!(near(p.width, 5.5 * inch) && near(p.thickness, 1.0 * inch) && p.sized_from.contains("\"5/4x6\""), "{desc}: {}", p.sized_from);
        }
    }
    // A fraction less than one after a whole number is still a mixed number.
    for p in pieces_of("Corner boards, 2-1/2 x 6", "wall") {
        assert!(near(p.width, 3.5 * inch) && p.sized_from.contains("the line names no size") && !p.sized_from.contains("1/2x6"), "{}", p.sized_from);
    }
}

#[test]
fn a_hyphen_with_a_space_on_each_side_joins_a_mixed_number() {
    // Call 337, point 19.
    let inch = 1.0 / 12.0;
    for p in pieces_of("Corner boards, 1 - 1/4 x 6", "wall") {
        assert!(near(p.width, 3.5 * inch) && p.sized_from.contains("the line names no size") && !p.sized_from.contains("1/4x6"), "{}", p.sized_from);
    }
    for p in pieces_of("Corner boards, 2 - 1x6", "wall") {
        assert!(near(p.width, 5.5 * inch) && near(p.thickness, 0.75 * inch) && p.sized_from.contains("\"1x6\""), "{}", p.sized_from);
    }
}

#[test]
fn a_number_that_ends_a_size_is_not_a_whole_number_before_the_next() {
    // Call 333, point 3, and what the third judge found held: "1x2 1x6 1x3 5/4x6" names 1x2 and 5/4x6.
    for p in pieces_of("Corner boards, 1x2 1x6 1x3 5/4x6", "wall") {
        assert!(p.sized_from.contains("\"1x6\"") && p.sized_from.ends_with("; the line also names 1x2 and 5/4x6"), "{}", p.sized_from);
    }
}
