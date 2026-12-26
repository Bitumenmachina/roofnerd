//! Contract 490D, piece D1 (call 490): a thing reads as what it is. Pictures only: each part is inside the thing's own sizes
//! (a faucet over a counter excepted, which is a drawing of its own), and no size, quantity, price or clash box is moved.

use buildos_world::building::forms::{dressed, Form, Paint, Part};

const IN: f64 = 1.0 / 12.0;

fn feet(w: f64, d: f64, h: f64) -> [f64; 3] {
    [w * IN, d * IN, h * IN]
}

fn of(parts: &[Part], paint: Paint) -> Vec<&Part> {
    parts.iter().filter(|p| p.paint == paint).collect()
}

fn inside(parts: &[Part], size: [f64; 3], what: &str) {
    let want = [[-size[0] / 2.0, size[0] / 2.0], [-size[1] / 2.0, size[1] / 2.0], [0.0, size[2]]];
    for p in parts {
        for i in 0..3 {
            assert!(p.block.lo[i] < p.block.hi[i], "{what}: a part inside out: {p:?}");
            assert!(p.block.lo[i] >= want[i][0] - 1e-9 && p.block.hi[i] <= want[i][1] + 1e-9, "{what}: outside its sizes: {p:?}");
        }
    }
}

/// How high a faucet stands and how far it reaches front to back, over all its parts.
fn rise_and_reach(parts: &[&Part]) -> (f64, f64) {
    let least = |f: fn(&Part) -> f64| parts.iter().map(|p| f(p)).fold(f64::MAX, f64::min);
    let most = |f: fn(&Part) -> f64| parts.iter().map(|p| f(p)).fold(f64::MIN, f64::max);
    (most(|p| p.block.hi[2]) - least(|p| p.block.lo[2]), most(|p| p.block.hi[1]) - least(|p| p.block.lo[1]))
}

/// The kitchen sink, 33 x 22 x 8 in: the rim is at half its height (4 in), the faucet stands the 4 in above it and reaches no
/// farther than it stands: it is upright, not laid across the bowl. Its spout is over the bowl.
#[test]
fn a_sinks_faucet_stands_upright() {
    let size = feet(33.0, 22.0, 8.0);
    let parts = dressed(Some(Form::Sink), "Kitchen sink, double bowl", size).expect("a sink");
    inside(&parts, size, "sink");
    let tap = of(&parts, Paint::Tap);
    let (rise, reach) = rise_and_reach(&tap);
    assert!((rise - 4.0 * IN).abs() < 0.01, "the faucet stands {:.2} in over the rim", rise / IN);
    assert!(reach <= rise + 0.6 * IN, "it reaches {:.2} in and stands {:.2} in: it lies across the bowl", reach / IN, rise / IN);
    // The deck is 3 1/2 in at the back, so the bowl's back edge is 11 - 3.5 = 7.5 in behind the middle.
    assert!(tap.iter().any(|p| p.block.lo[1] < 7.5 * IN - 0.01), "its spout is not over the bowl");
}

#[test]
fn a_vanitys_faucet_stands_upright() {
    let size = feet(36.0, 21.0, 34.5);
    let parts = dressed(Some(Form::BaseCabinet), "Vanity, 36 in", size).expect("a vanity");
    inside(&parts, size, "vanity");
    let (rise, reach) = rise_and_reach(&of(&parts, Paint::Tap));
    assert!(reach <= rise + 1.2 * IN, "it reaches {:.2} in and stands {:.2} in", reach / IN, rise / IN);
}

/// An oven cabinet and a pantry cabinet are tall: a door over a door, no drawer, no counter.
#[test]
fn a_cabinet_said_to_be_tall_is_drawn_tall() {
    let size = feet(30.0, 24.0, 84.0);
    for name in ["Oven cabinet, 30 in", "Tall cabinet, 30 in", "Pantry cabinet"] {
        let parts = dressed(Some(Form::BaseCabinet), name, size).expect(name);
        inside(&parts, size, name);
        assert_eq!(of(&parts, Paint::Front).len(), 4, "{name}: a pair of doors over a pair");
        assert!(!parts.iter().any(|p| p.paint == Paint::Made(buildos_world::building::forms::Made::Worktop)), "{name}: it has no countertop");
    }
}

use buildos_world::building::forms::{countertop, faucet, hangs_on_wall, niche_in, sink_opening, tall_cabinet, Made, FAUCET_RISE};
use buildos_world::building::through_roof::{closed_round, name_on_model, through_roof, Closes};
use buildos_world::building::Shape;
use buildos_world::roof::SolidPlane;
use buildos_world::value::Status;
use buildos_world::Kind;

/// Over a counter: the faucet's foot on the top, 9 in high, no farther forward than it is high, its spout over the opening.
#[test]
fn a_faucet_over_a_counter_stands_on_it_upright() {
    let size = feet(36.0, 24.0, 34.5);
    let open = sink_opening(Some(Form::BaseCabinet), "SB36", size).unwrap();
    let parts = faucet(size, open);
    let all: Vec<&Part> = parts.iter().collect();
    let (rise, reach) = rise_and_reach(&all);
    assert!((rise - 9.0 * IN).abs() < 1e-9 && (FAUCET_RISE - 9.0 * IN).abs() < 1e-12);
    assert!(reach <= rise + 0.6 * IN, "{reach} {rise}");
    assert!(parts.iter().all(|p| p.paint == Paint::Tap && p.block.lo[2] >= size[2] - 1e-9), "it stands on the top");
    assert!(parts.iter().any(|p| p.block.lo[1] < open[1] + open[3] / 2.0 - 1.0 * IN), "its spout is over the bowl");
    // What the box and the countertop are drawn with is inside them still, and holds the foot alone.
    let top = countertop([9.5, 2.125, 1.5 * IN], &[[0.0, 0.0, 2.25, 1.2]]);
    inside(&top, [9.5, 2.125, 1.5 * IN], "countertop");
    assert_eq!(of(&top, Paint::Tap).len(), 1);
}

/// The oven 27 x 24 x 29 in, its foot 30 in up, in a cabinet 30 x 24 x 84: 1 1/2 in of cabinet each side of it, nothing of the
/// cabinet in its place, doors under it and over it.
#[test]
fn an_oven_stands_in_its_cabinet_at_its_height() {
    let (cabinet, oven) = (feet(30.0, 24.0, 84.0), feet(27.0, 24.0, 29.0));
    let at = [15.0, 8.0, 0.0];
    let niche = niche_in((at, 0.0, cabinet), ([15.0, 8.0, 2.5], 0.0, oven)).expect("in it");
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(near(niche.x[0], -13.5 * IN) && near(niche.x[1], 13.5 * IN) && near(niche.z[0], 30.0 * IN) && near(niche.z[1], 59.0 * IN) && near(niche.back, 24.0 * IN), "{niche:?}");
    let parts = tall_cabinet(cabinet, &[niche]);
    inside(&parts, cabinet, "oven cabinet");
    for p in &parts {
        let over = p.block.lo[0] < 13.5 * IN - 1e-9 && p.block.hi[0] > -13.5 * IN + 1e-9 && p.block.lo[2] < 59.0 * IN - 1e-9 && p.block.hi[2] > 30.0 * IN + 1e-9;
        assert!(!over, "the cabinet covers the oven: {p:?}");
    }
    let fronts = of(&parts, Paint::Front);
    assert_eq!(fronts.iter().filter(|p| p.block.hi[2] <= 30.0 * IN + 1e-9).count(), 2, "a pair of doors under it");
    assert_eq!(fronts.iter().filter(|p| p.block.lo[2] >= 59.0 * IN - 1e-9).count(), 2, "a pair over it");
    let sides: Vec<_> = of(&parts, Paint::Made(Made::Timber)).into_iter().filter(|p| near(p.block.hi[2] - p.block.lo[2], 29.0 * IN)).collect();
    assert_eq!(sides.len(), 2);
    assert!(sides.iter().all(|p| near(p.block.hi[0] - p.block.lo[0], 1.5 * IN)));
    // Turned a quarter with its cabinet it is in it still; on the floor, beside it, or turned another way it is not.
    assert!(niche_in((at, 90.0, cabinet), ([15.0, 8.0, 2.5], 90.0, oven)).is_some());
    for (its, turn) in [([15.0, 8.0, 0.0], 0.0), ([17.0, 8.0, 2.5], 0.0), ([15.0, 8.0, 2.5], 90.0), ([15.0, 8.0, 5.0], 0.0)] {
        assert_eq!(niche_in((at, 0.0, cabinet), (its, turn, oven)), None, "{its:?} {turn}");
    }
    // With no oven it is a door over a door, as a tall cabinet is.
    assert_eq!(Some(tall_cabinet(cabinet, &[])), dressed(Some(Form::BaseCabinet), "Oven cabinet, 30 in", cabinet));
}

#[test]
fn what_hangs_on_a_wall_is_shown_on_one() {
    for (form, name) in [(Some(Form::Panelboard), "Panelboard, 200 A"), (Some(Form::Receptacle), "Duplex receptacle"), (Some(Form::Switch), "Switch"), (None, "receptacle, kitchen"), (None, "Panelboard, 200 A")] {
        assert!(hangs_on_wall(form, name), "{name}");
    }
    for (form, name) in [(Some(Form::Tank), "Water heater"), (Some(Form::CeilingLight), "Ceiling light"), (None, "Wall oven, 27 in")] {
        assert!(!hangs_on_wall(form, name), "{name}");
    }
}

/// A plane 6:12 from an eave at 10 ft along the south (y = 0), rising north to y = 14.
fn plane() -> SolidPlane {
    SolidPlane { path: "plane-1".into(), points: vec![[0.0, 0.0], [40.0, 0.0], [40.0, 14.0], [0.0, 14.0]], eave: [[0.0, 0.0], [40.0, 0.0]], pitch: 6.0, eave_height: 10.0, status: Status::Known }
}

fn riser(x: f64, y: f64, z: [f64; 2], inches: f64) -> Shape {
    Shape::Run { a: [x, y, z[0]], b: [x, y, z[1]], round: Some(inches * IN), rect: None }
}

/// At 6 ft up the plan from the eave the roof is at 10 + 6 x 6/12 = 13 ft. A 2 in vent from 1 ft to 14 ft comes out there and
/// stands 1 ft over it.
#[test]
fn a_run_that_goes_up_through_the_roof_is_found_where_it_comes_out() {
    let planes = [plane()];
    let vent = riser(18.0, 6.0, [1.0, 14.0], 2.0);
    let out = through_roof(&planes, &vent).expect("through");
    assert_eq!((out.plane.as_str(), out.at, out.end), ("plane-1", [18.0, 6.0, 13.0], [18.0, 6.0, 14.0]));
    assert_eq!((out.uphill, out.slope), ([0.0, 1.0], 0.5));
    // Drawn from the top down it is the same.
    assert_eq!(through_roof(&planes, &riser(18.0, 6.0, [14.0, 1.0], 2.0)), Some(out));
    // Under the roof, off its outline, over it altogether, or laid flat through its slope: not a vent.
    assert_eq!(through_roof(&planes, &riser(18.0, 6.0, [1.0, 12.9], 2.0)), None);
    assert_eq!(through_roof(&planes, &riser(50.0, 6.0, [1.0, 40.0], 2.0)), None);
    assert_eq!(through_roof(&planes, &riser(18.0, 6.0, [13.5, 14.5], 2.0)), None);
    assert_eq!(through_roof(&planes, &Shape::Run { a: [18.0, 10.0, 11.0], b: [18.0, -2.0, 11.0], round: Some(0.5), rect: None }), None);
}

/// The vent's boot: a flange 2 + 8 = 10 in across on the slope, a collar 2 + 2 = 4 in across to 3 in over the surface at its high
/// side (13 ft + 2 in x 1/2 + 3 in = 13 ft 4 in), and the pipe above it to its end. The duct's hood is over its end.
#[test]
fn a_pipe_has_a_boot_and_a_duct_a_hood() {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let planes = [plane()];
    let vent = riser(18.0, 6.0, [1.0, 14.0], 2.0);
    let boot = closed_round(Kind::Pipe, &vent, &through_roof(&planes, &vent).unwrap());
    let find = |what| boot.iter().find(|p| p.what == what).unwrap_or_else(|| panic!("no {what:?}"));
    let flange = find(Closes::Flange);
    assert!(flange.on_slope && near(flange.size[0], 10.0 * IN) && flange.at == [18.0, 6.0, 13.0]);
    let collar = find(Closes::Collar);
    assert!(near(collar.size[0], 4.0 * IN) && near(collar.at[2] + collar.size[2] / 2.0, 13.0 + 4.0 * IN), "{collar:?}");
    let stub = find(Closes::Stub);
    // The pipe is met at its low side 1 1/8 in x 1/2 = 9/16 in under the center line's place.
    assert!(near(stub.at[2] - stub.size[2] / 2.0, 13.0 - 0.5625 * IN) && near(stub.at[2] + stub.size[2] / 2.0, 14.0));
    assert!(!boot.iter().any(|p| p.what == Closes::Hood));
    let duct = riser(28.0, 6.0, [9.0, 14.0], 6.0);
    let vented = closed_round(Kind::Duct, &duct, &through_roof(&planes, &duct).unwrap());
    let hood = vented.iter().find(|p| p.what == Closes::Hood).expect("a hood");
    assert!(near(hood.size[0], 11.0 * IN) && hood.at[2] - hood.size[2] / 2.0 > 13.0 && hood.at[2] + hood.size[2] / 2.0 > 14.0, "{hood:?}");
    assert!(!vented.iter().any(|p| p.what == Closes::Collar));
}

#[test]
fn a_things_name_on_the_model_is_its_own() {
    let mut job = buildos_world::sample::house();
    let drawn = buildos_world::building::placements(&mut job).0;
    let planes = buildos_world::roof::solid_planes(&mut job).0;
    let said = |name: &str| drawn.iter().find(|p| p.name == name).map(|p| name_on_model(p, &planes)).unwrap_or_else(|| panic!("no {name}"));
    assert_eq!(said("water heater").as_deref(), Some("water heater"));
    assert_eq!(said("vent through the roof").as_deref(), Some("2 in vent through roof"));
    assert_eq!(said("soil stack").as_deref(), Some("3 in waste stack"));
    let wall = drawn.iter().find(|p| p.kind == Kind::Wall).unwrap();
    assert_eq!(name_on_model(wall, &planes), None);
}
