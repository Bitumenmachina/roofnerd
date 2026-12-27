//! Contract 495K: the legend's rows are what is drawn, no more and no less; and every system can be told from every other.

use super::*;
use crate::legend::{self, Drawn as As, Row};
use buildos_world::WorkStatus;

/// The rows for the model window as it stands.
fn rows(s: &Seen) -> Vec<Row> {
    let (doc, snap, drawing) = (s.world.resource::<Doc>(), s.world.resource::<Snapshot>(), s.world.resource::<Drawing>());
    let view = View { slot: None, show: doc.show.clone(), plan: doc.plan && !doc.walk, walk: doc.walk, bench: true, only_sheet: None };
    legend::rows(doc, snap, drawing, &view)
}

fn of(rows: &[Row], group: &str) -> Vec<(String, usize)> {
    rows.iter().filter(|r| r.group == group).map(|r| (r.word.clone(), r.count)).collect()
}

fn hex_of(c: Color) -> [u8; 3] {
    let c = c.to_srgba().to_u8_array();
    [c[0], c[1], c[2]]
}

#[test]
fn an_empty_job_has_no_legend() {
    let mut job = Job::new("Empty", "made-up", "test");
    for plan in [false, true] {
        assert_eq!(rows(&seen(&mut job, |d| d.plan = plan)), Vec::new());
    }
    // Four walls carry no meaning in their colour either, in 3D or on the plan.
    let (level, _) = four_walls(&mut job);
    for plan in [false, true] {
        let s = seen(&mut job, |d| {
            d.plan = plan;
            d.show.storey = Some(level.clone());
        });
        assert!(!legend::stands(&rows(&s)), "plan {plan}: {:?}", rows(&s));
    }
}

/// A hip roof on four sides: 4 eaves, 4 hips and a ridge; with gable ends 2 eaves, 4 rakes and a ridge.
#[test]
fn a_roofs_edges_are_in_the_legend_as_on_the_roof_tab() {
    for (gables, wanted) in [(false, vec![("Eave", 4), ("Hip", 4), ("Ridge", 1)]), (true, vec![("Eave", 2), ("Rake", 4), ("Ridge", 1)])] {
        let mut job = Job::new("Roof", "made-up", "test");
        roof_over(&mut job, gables);
        for plan in [false, true] {
            let s = seen(&mut job, |d| d.plan = plan);
            let all = rows(&s);
            let wanted: Vec<(String, usize)> = wanted.iter().map(|(w, n)| (w.to_string(), *n)).collect();
            assert_eq!(of(&all, legend::ROOF), wanted, "gables {gables}, plan {plan}");
            assert!(legend::stands(&all));
            // Its colours are the ones the lines were drawn in, each and no other.
            let drawn: std::collections::BTreeSet<[u8; 3]> = s.world.resource::<Drawing>().roof_lines.iter().map(|l| hex_of(l.2)).collect();
            let said: std::collections::BTreeSet<[u8; 3]> = all.iter().filter(|r| r.group == legend::ROOF).map(|r| hex_of(r.drawn.colour())).collect();
            assert_eq!(drawn, said);
        }
        // With the roof switched off it is not drawn, and there is nothing to say of it.
        let off = seen(&mut job, |d| d.show.roof = false);
        assert_eq!(rows(&off), Vec::new());
    }
}

/// Five walls: one existing, one to demolish, three new.
fn renovation() -> (Job, String, Vec<String>, String) {
    let mut job = Job::new("Renovation", "made-up", "test");
    let (level, walls) = four_walls(&mut job);
    let t = ed::wall_type(&mut job, "wall 4 in", "4 in", how()).expect("a type");
    let partition = ed::walls(&mut job, &level, &t, &[[12.0, 0.0], [12.0, 16.0]], false, ed::Top::Height("9 ft"), how()).expect("a wall")[0].clone();
    ed::mark(&mut job, &[partition.clone()], WorkStatus::Demolish, ed::ItsLines::Keep, how()).expect("marked");
    (job, level, walls, partition)
}

#[test]
fn one_wall_to_demolish_brings_new_and_demolish() {
    let (mut job, level, walls, _) = renovation();
    let said = |job: &mut Job, plan: bool, existing: bool, demolition: bool| {
        let s = seen(job, |d| {
            d.plan = plan;
            d.show.storey = Some(level.clone());
            d.show.existing = existing;
            d.show.demolition = demolition;
        });
        of(&rows(&s), legend::WORK)
    };
    let word = |w: &[(&str, usize)]| w.iter().map(|(w, n)| (w.to_string(), *n)).collect::<Vec<_>>();
    for plan in [true, false] {
        assert_eq!(said(&mut job, plan, true, true), word(&[("New", 4), ("Demolish", 1)]), "plan {plan}");
    }
    ed::mark(&mut job, &[walls[0].clone()], WorkStatus::Existing, ed::ItsLines::Keep, how()).expect("marked");
    for plan in [true, false] {
        assert_eq!(said(&mut job, plan, true, true), word(&[("New", 3), ("Existing to remain", 1), ("Demolish", 1)]), "plan {plan}");
        // What comes down is not drawn with Demolition off, and what stays is not pale with Existing off.
        assert_eq!(said(&mut job, plan, true, false), word(&[("New", 3), ("Existing to remain", 1)]), "plan {plan}");
        assert_eq!(said(&mut job, plan, false, true), word(&[("New", 3), ("Demolish", 1)]), "plan {plan}");
    }
}

/// Renow 10 and 11: the edges of a wall that comes down were drawn through the wall in front of it, which then read as marked.
/// The lines of `lines` are drawn over what they lie on, and show through; those of `behind` are hidden by what is in front.
#[test]
fn a_wall_to_demolish_does_not_show_through_the_wall_in_front() {
    let (mut job, _, _, _) = renovation();
    let s = seen(&mut job, |_| ());
    let red = |c: Color| hex_of(c) == hex_of(crate::theme::drawn_red());
    let drawing = s.world.resource::<Drawing>();
    assert_eq!(drawing.lines.iter().filter(|l| red(l.2)).count(), 0, "drawn through what is in front");
}

#[test]
fn a_wall_to_demolish_keeps_its_broken_red_edges_in_3d() {
    let (mut job, _, _, _) = renovation();
    let s = seen(&mut job, |_| ());
    let behind = &s.world.resource::<Drawing>().behind;
    // Broken: no dash is longer than 9 in, and there is a gap after each. The wall is 16 ft long and 9 ft high, 4 in thick: its
    // twelve edges are 4 of 16 ft, 4 of 9 ft and 4 of 4 in, 101.3 ft, and two thirds of that is inked, give or take the ends.
    let inked: f32 = behind.iter().map(|(a, b, _)| a.distance(*b)).sum();
    assert!(behind.iter().all(|(a, b, c)| a.distance(*b) <= 0.76 && hex_of(*c) == hex_of(crate::theme::drawn_red())));
    assert!((60.0..76.0).contains(&inked), "{inked} ft of dashes");
}

/// On the made-up whole house: the systems in the legend are the systems drawn in colour, each with as many runs and fittings.
#[test]
fn the_systems_in_the_legend_are_the_ones_drawn() {
    let mut job = buildos_world::sample::house_priced();
    let first = job.order.iter().filter_map(|e| job.world.get::<buildos_world::Node>(*e)).find(|n| n.name == "first floor").expect("a level").path.clone();
    let views: Vec<(&str, Box<dyn Fn(&mut Doc)>)> = vec![
        ("the plan", Box::new(|d: &mut Doc| d.plan = true)),
        ("the first floor's plan", Box::new(move |d: &mut Doc| {
            d.plan = true;
            d.show.storey = Some(first.clone());
        })),
        ("seen through", Box::new(|d: &mut Doc| d.show.ghost = true)),
        ("seen through, no mechanical", Box::new(|d: &mut Doc| {
            d.show.ghost = true;
            d.show.mechanical = false;
        })),
    ];
    for (view, set) in views {
        let s = seen(&mut job, set);
        let snap = s.snap();
        let mut drawn: std::collections::BTreeMap<[u8; 3], std::collections::BTreeSet<String>> = Default::default();
        for x in &s.world.resource::<Drawing>().surfaces {
            let Some(p) = snap.drawn.iter().find(|p| p.path == x.path).filter(|p| p.kind.is_segment() || p.kind == Kind::Fitting) else { continue };
            drawn.entry(hex_of(x.colour)).or_default().insert(p.path.clone());
        }
        // (The boot and the stub of a vent over the roof are drawn in the materials they are, on the run's own path.)
        let said: std::collections::BTreeMap<[u8; 3], usize> = rows(&s).iter().filter(|r| r.group == legend::SYSTEMS && matches!(r.drawn, As::Line(_))).map(|r| (hex_of(r.drawn.colour()), r.count)).collect();
        assert!(said.len() >= 4, "{view}: {said:?}");
        for (colour, n) in &said {
            assert_eq!(drawn.get(colour).map(|d| d.len()), Some(*n), "{view}: {colour:?}");
        }
        for colour in legend_systems() {
            assert_eq!(drawn.contains_key(&colour), said.contains_key(&colour), "{view}: {colour:?}");
        }
    }
    // By how sure each is, no system is in its colour in 3D (what a plan still edges in colour: the test below).
    let sure = seen(&mut job, |d| {
        d.show.ghost = true;
        d.show.certainty = true;
    });
    let all = rows(&sure);
    assert!(all.iter().all(|r| r.group != legend::SYSTEMS || matches!(r.drawn, As::Broken(_))), "{all:?}");
    assert!(all.iter().any(|r| r.group == legend::SURE && r.word == "Assumed"), "{all:?}");
}

fn legend_systems() -> Vec<[u8; 3]> {
    NAMES.iter().map(|n| hex_of(crate::theme::system_colour(n))).collect()
}

/// Shut up, the house hides its runs: a duct in a closed room is not in the legend, one outside is, and one behind a window's glass is.
#[test]
fn a_run_the_house_hides_is_not_in_the_legend() {
    let build = |points: &[[f64; 2]], window: bool| {
        let mut job = Job::new("Shut", "made-up", "test");
        let (level, walls) = four_walls(&mut job);
        roof_over(&mut job, false);
        if window {
            let t = ed::opening_type(&mut job, "window 6 ft", Kind::Window, "6 ft", "4 ft", how()).expect("a type");
            ed::opening(&mut job, &walls[0], Kind::Window, &t, ed::OnWall::Offset("9 ft"), "3 ft", how()).expect("a window");
        }
        let system = ed::system(&mut job, "Supply", "Supply Air").expect("a system");
        let t = ed::segment_type(&mut job, "duct 8 in", Kind::Duct, "8 in", None, how()).expect("a type");
        ed::runs(&mut job, &level, Kind::Duct, &t, points, "5 ft", Some(&system), how()).expect("a run");
        of(&rows(&seen(&mut job, |_| ())), legend::SYSTEMS)
    };
    let inside = [[4.0, 8.0], [20.0, 8.0]];
    assert_eq!(build(&inside, false), Vec::new());
    assert_eq!(build(&inside, true), [("Supply air".to_string(), 1)]);
    assert_eq!(build(&[[-6.0, 8.0], [-6.0, 14.0]], false), [("Supply air".to_string(), 1)]);
}

const NAMES: [&str; 11] = ["Supply Air", "Return Air", "Exhaust Air", "Refrigerant", "Domestic Cold Water", "Domestic Hot Water", "Sanitary", "Vent", "Power", "Lighting", "on no system"];

/// CIEDE2000 between two colours (CIE 142-2001; Sharma, Wu and Dalal's working of it).
fn apart(a: Color, b: Color) -> f64 {
    let lab = |c: Color| {
        let c = c.to_srgba();
        let f = |v: f32| {
            let v = f64::from(v);
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        let (r, g, b) = (f(c.red), f(c.green), f(c.blue));
        let t = |t: f64| if t > 216.0 / 24389.0 { t.cbrt() } else { (24389.0 / 27.0 * t + 16.0) / 116.0 };
        let (x, y, z) = (t((0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047), t(0.2126729 * r + 0.7151522 * g + 0.0721750 * b), t((0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883));
        [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
    };
    let ([l1, a1, b1], [l2, a2, b2]) = (lab(a), lab(b));
    let seventh = |c: f64| (c.powi(7) / (c.powi(7) + 25.0_f64.powi(7))).sqrt();
    let g = 0.5 * (1.0 - seventh((a1.hypot(b1) + a2.hypot(b2)) / 2.0));
    let (a1, a2) = (a1 * (1.0 + g), a2 * (1.0 + g));
    let (c1, c2) = (a1.hypot(b1), a2.hypot(b2));
    let angle = |a: f64, b: f64| b.atan2(a).to_degrees().rem_euclid(360.0);
    let (h1, h2) = (angle(a1, b1), angle(a2, b2));
    let gray = c1 * c2 == 0.0;
    let dh = if gray { 0.0 } else { (h2 - h1 + 540.0).rem_euclid(360.0) - 180.0 };
    let (dl, dc, dhh) = (l2 - l1, c2 - c1, 2.0 * (c1 * c2).sqrt() * (dh / 2.0).to_radians().sin());
    let (l, c) = ((l1 + l2) / 2.0, (c1 + c2) / 2.0);
    let h = if gray { h1 + h2 } else { (h1 + dh / 2.0).rem_euclid(360.0) };
    let cos = |d: f64| d.to_radians().cos();
    let t = 1.0 - 0.17 * cos(h - 30.0) + 0.24 * cos(2.0 * h) + 0.32 * cos(3.0 * h + 6.0) - 0.20 * cos(4.0 * h - 63.0);
    let (sl, sc, sh) = (1.0 + 0.015 * (l - 50.0).powi(2) / (20.0 + (l - 50.0).powi(2)).sqrt(), 1.0 + 0.045 * c, 1.0 + 0.015 * c * t);
    let rt = -2.0 * seventh(c) * (60.0 * (-((h - 275.0) / 25.0).powi(2)).exp()).to_radians().sin();
    ((dl / sl).powi(2) + (dc / sc).powi(2) + (dhh / sh).powi(2) + rt * dc / sc * dhh / sh).sqrt()
}

/// The least two systems are apart: what the published table keeps between its own nearest two, Vent and Power
/// (`record/research/survey-legend.md`, section 2).
#[test]
fn no_two_systems_are_nearer_than_the_published_table_keeps_them() {
    let least = apart(Color::srgb_u8(255, 191, 0), Color::srgb_u8(189, 189, 0));
    assert!((least - 16.5).abs() < 0.1, "{least}");
    let mut near = Vec::new();
    for (i, a) in NAMES.iter().enumerate() {
        for b in &NAMES[i + 1..] {
            let d = apart(crate::theme::system_colour(a), crate::theme::system_colour(b));
            if d < least {
                near.push(format!("{a} and {b}: {d:.1}"));
            }
        }
    }
    assert!(near.is_empty(), "nearer than {least:.1}: {near:?}");
}

/// A trade's switch is in the colour of the first of its systems.
#[test]
fn a_trades_swatch_is_a_colour_of_one_of_its_systems() {
    use crate::theme::{discipline_colour, system_colour};
    for (d, system) in [(Discipline::Mechanical, "Supply Air"), (Discipline::Electrical, "Power"), (Discipline::Plumbing, "Domestic Cold Water")] {
        assert_eq!(hex_of(discipline_colour(d)), hex_of(system_colour(system)));
    }
}

/// Coloured by how sure it is, a plan still edges a run over 2 in across in its system's colour, so the legend still says those: on the
/// made-up house's first floor the ducts and the 3 in drain. In 3D no run has edges, and no system is left.
#[test]
fn the_edges_a_plan_keeps_in_colour_are_still_in_the_legend() {
    let mut job = buildos_world::sample::house_priced();
    let first = job.order.iter().filter_map(|e| job.world.get::<buildos_world::Node>(*e)).find(|n| n.name == "first floor").expect("a level").path.clone();
    let words = |s: &Seen| rows(s).into_iter().filter(|r| r.group == legend::SYSTEMS && matches!(r.drawn, As::Line(_))).map(|r| r.word).collect::<Vec<_>>();
    let on_plan = seen(&mut job, move |d| {
        d.plan = true;
        d.show.certainty = true;
        d.show.storey = Some(first.clone());
    });
    assert_eq!(words(&on_plan), ["Supply air", "Return air", "Sanitary"]);
    // The water in the words of the tags.
    let plan = words(&seen(&mut job, |d| d.plan = true));
    assert!(plan.iter().any(|w| w == "Cold water") && plan.iter().any(|w| w == "Hot water"), "{plan:?}");
    let in_3d = seen(&mut job, |d| {
        d.show.certainty = true;
        d.show.ghost = true;
    });
    assert!(words(&in_3d).is_empty());
}

/// As a job opens, the house shut up, the control is a row of the View list and not one more thing on the line; on a plan and seen
/// through, and while a roof's edges are in their colours, it is on the line.
#[test]
fn a_first_screen_has_the_legend_in_the_view_list() {
    let mut job = buildos_world::sample::house_priced();
    let on = |s: &Seen| {
        let (doc, snap) = (s.world.resource::<Doc>(), s.snap());
        let view = View { slot: None, show: doc.show.clone(), plan: doc.plan, walk: doc.walk, bench: true, only_sheet: None };
        let all = rows(s);
        assert!(legend::stands(&all));
        legend::on_line(&all, snap, &view)
    };
    assert!(!on(&seen(&mut job, |_| {})));
    assert!(on(&seen(&mut job, |d| d.plan = true)));
    assert!(on(&seen(&mut job, |d| d.show.ghost = true)));
    let mut roof = Job::new("Roof", "made-up", "test");
    roof_over(&mut roof, false);
    assert!(on(&seen(&mut roof, |_| {})));
}
