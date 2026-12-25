//! Contract 472T (call 472 point 2): a placed thing looks like the thing. The parts it is drawn with, each inside the
//! thing's own sizes; the sizes, the quantities, the prices and the clash box are what they were.

use buildos_world::building::forms::{countertop, dressed, is_countertop, opening_in, sink_opening, Form, Made, Paint, Part};

const IN: f64 = 1.0 / 12.0;

fn feet(w: f64, d: f64, h: f64) -> [f64; 3] {
    [w * IN, d * IN, h * IN]
}

/// Every part is inside the thing's box.
fn inside(parts: &[Part], size: [f64; 3], what: &str) {
    let want = [[-size[0] / 2.0, size[0] / 2.0], [-size[1] / 2.0, size[1] / 2.0], [0.0, size[2]]];
    for p in parts {
        for i in 0..3 {
            assert!(p.block.lo[i] < p.block.hi[i], "{what}: a part inside out: {p:?}");
            assert!(p.block.lo[i] >= want[i][0] - 1e-9 && p.block.hi[i] <= want[i][1] + 1e-9, "{what}: outside its sizes: {p:?}");
        }
    }
}

fn of(parts: &[Part], paint: Paint) -> Vec<&Part> {
    parts.iter().filter(|p| p.paint == paint).collect()
}

/// No two fronts touch: a gap shows between each pair.
fn gaps_between(fronts: &[&Part], what: &str) {
    for (i, a) in fronts.iter().enumerate() {
        for b in &fronts[i + 1..] {
            let apart = |k: usize| a.block.hi[k] < b.block.lo[k] - 1e-9 || b.block.hi[k] < a.block.lo[k] - 1e-9;
            assert!(apart(0) || apart(2), "{what}: two fronts with no gap: {a:?} {b:?}");
        }
    }
}

#[test]
fn a_base_box_has_a_drawer_two_doors_and_a_toe_kick() {
    let size = feet(36.0, 24.0, 34.5);
    let parts = dressed(Some(Form::BaseCabinet), "B36", size).expect("a base box");
    inside(&parts, size, "B36");
    let fronts = of(&parts, Paint::Front);
    assert_eq!(fronts.len(), 3, "one drawer front over two doors");
    gaps_between(&fronts, "B36");
    // The drawer is the one on top, and it is the width of the box less its gap.
    let drawer = fronts.iter().max_by(|a, b| a.block.lo[2].total_cmp(&b.block.lo[2])).unwrap();
    assert!(drawer.block.hi[0] - drawer.block.lo[0] > 34.0 * IN);
    assert!(drawer.block.hi[2] - drawer.block.lo[2] < 7.0 * IN);
    // The toe kick: a dark face on the floor, set back from the front of the doors.
    assert!(of(&parts, Paint::Shade).iter().any(|p| p.block.lo[2] == 0.0 && p.block.lo[1] > -size[1] / 2.0 + 2.0 * IN), "no toe kick");
    // Pulls.
    assert_eq!(of(&parts, Paint::Pull).len(), 3);
    // A narrow box has one door under its drawer.
    let one = dressed(Some(Form::BaseCabinet), "B18", feet(18.0, 24.0, 34.5)).unwrap();
    assert_eq!(of(&one, Paint::Front).len(), 2);
}

#[test]
fn a_drawer_base_has_three_drawer_fronts() {
    let size = feet(18.0, 24.0, 34.5);
    let parts = dressed(Some(Form::BaseCabinet), "DB18", size).expect("a drawer base");
    inside(&parts, size, "DB18");
    let fronts = of(&parts, Paint::Front);
    assert_eq!(fronts.len(), 3);
    gaps_between(&fronts, "DB18");
    for f in &fronts {
        assert!(f.block.hi[0] - f.block.lo[0] > 16.0 * IN, "each the width of the box");
    }
}

#[test]
fn a_sink_base_has_a_bowl_and_a_tap() {
    let size = feet(36.0, 24.0, 34.5);
    let parts = dressed(Some(Form::BaseCabinet), "SB36", size).expect("a sink base");
    inside(&parts, size, "SB36");
    assert_eq!(of(&parts, Paint::Front).len(), 3, "a false front over two doors");
    assert_eq!(of(&parts, Paint::Pull).len(), 2, "the false front has no pull");
    let [x, y, w, d] = sink_opening(Some(Form::BaseCabinet), "SB36", size).expect("an opening");
    // The bowl: stainless, below the top, inside the opening.
    let steel = of(&parts, Paint::Made(Made::Steel));
    assert!(steel.iter().any(|p| p.block.hi[2] < size[2] - 4.0 * IN), "no bowl bottom");
    // Nothing of the top lies over the opening.
    for p in of(&parts, Paint::Made(Made::Worktop)) {
        let over = |k: usize, mid: f64, span: f64| p.block.lo[k] < mid + span / 2.0 - 1e-9 && p.block.hi[k] > mid - span / 2.0 + 1e-9;
        assert!(!(over(0, x, w) && over(1, y, d)), "the top covers the bowl: {p:?}");
    }
    assert!(!of(&parts, Paint::Tap).is_empty(), "no tap");
    assert_eq!(sink_opening(Some(Form::BaseCabinet), "B36", size), None);
}

#[test]
fn a_vanity_has_doors_a_bowl_and_a_tap() {
    let size = feet(36.0, 21.0, 34.5);
    let parts = dressed(Some(Form::BaseCabinet), "Vanity, 36 in", size).expect("a vanity");
    inside(&parts, size, "vanity");
    let fronts = of(&parts, Paint::Front);
    assert_eq!(fronts.len(), 2, "two doors");
    gaps_between(&fronts, "vanity");
    assert!(!of(&parts, Paint::Made(Made::Porcelain)).is_empty(), "no bowl");
    // The tap stands above the counter, to the top of the vanity's own height.
    let counter = of(&parts, Paint::Made(Made::Worktop)).iter().filter(|p| p.block.hi[2] - p.block.lo[2] < 2.0 * IN).map(|p| p.block.hi[2]).fold(0.0, f64::max);
    let tap = of(&parts, Paint::Tap).iter().map(|p| p.block.hi[2]).fold(0.0, f64::max);
    assert!(tap > counter + 2.0 * IN, "tap {tap} counter {counter}");
}

#[test]
fn a_tall_cabinet_has_doors_and_a_wardrobe_is_as_it_was() {
    let size = feet(18.0, 24.0, 84.0);
    let parts = dressed(Some(Form::Wardrobe), "T1884", size).expect("a tall cabinet");
    inside(&parts, size, "T1884");
    let fronts = of(&parts, Paint::Front);
    assert_eq!(fronts.len(), 2, "a door over a door");
    gaps_between(&fronts, "T1884");
    assert_eq!(dressed(Some(Form::Wardrobe), "Wardrobe", size), None);
}

#[test]
fn a_dishwasher_has_a_front_and_a_dark_handle() {
    let size = feet(24.0, 24.0, 34.0);
    let parts = dressed(Some(Form::Dishwasher), "Dishwasher", size).expect("a dishwasher");
    inside(&parts, size, "dishwasher");
    assert!(of(&parts, Paint::Pull).iter().any(|p| p.block.hi[0] - p.block.lo[0] > 14.0 * IN && p.block.lo[1] <= -size[1] / 2.0 + 1e-9), "no handle");
    assert!(of(&parts, Paint::Glass).iter().any(|p| p.block.lo[2] > 0.8 * size[2]), "no control strip");
}

#[test]
fn a_wall_oven_has_a_door_a_window_and_a_handle() {
    let size = feet(27.0, 24.0, 29.0);
    let parts = dressed(None, "Wall oven, 27 in", size).expect("an oven");
    inside(&parts, size, "oven");
    let door = of(&parts, Paint::Made(Made::Steel)).into_iter().find(|p| p.block.hi[0] - p.block.lo[0] > 25.0 * IN).expect("a door");
    let window = of(&parts, Paint::Glass).into_iter().find(|p| p.block.hi[2] < door.block.hi[2]).expect("a window in it");
    assert!(window.block.lo[1] < door.block.lo[1], "the window shows on the face of the door");
    assert!(of(&parts, Paint::Pull).iter().any(|p| p.block.lo[2] > window.block.hi[2] && p.block.lo[1] <= -size[1] / 2.0 + 1e-9), "no handle");
}

#[test]
fn a_water_heater_has_two_connections_on_top_and_a_relief_line() {
    let size = feet(22.0, 22.0, 60.0);
    let parts = dressed(Some(Form::Tank), "Water heater, 50 gal", size).expect("a water heater");
    inside(&parts, size, "water heater");
    let copper = of(&parts, Paint::Copper);
    assert_eq!(copper.iter().filter(|p| p.block.round && (p.block.hi[2] - size[2]).abs() < 1e-9).count(), 2, "two connections");
    assert!(copper.iter().any(|p| p.block.hi[2] - p.block.lo[2] > 0.5 * size[2]), "no relief line down the side");
    // A tank that is not a water heater is as it was.
    assert_eq!(dressed(Some(Form::Tank), "Pressure tank", size), None);
}

#[test]
fn an_air_handler_has_collars_where_duct_joins() {
    let size = feet(24.0, 22.0, 48.0);
    let parts = dressed(Some(Form::AirHandler), "Air handler", size).expect("an air handler");
    inside(&parts, size, "air handler");
    assert!(of(&parts, Paint::Made(Made::Steel)).iter().any(|p| p.block.round && p.block.lo[2] > 0.7 * size[2]), "no supply collar");
    assert!(of(&parts, Paint::Shade).iter().any(|p| p.block.round && p.block.lo[2] > 0.9 * size[2]), "the collar is not open");
    assert!(of(&parts, Paint::Shade).iter().any(|p| !p.block.round && p.block.lo[0] <= -size[0] / 2.0 + 1e-9), "no return opening");
}

#[test]
fn a_panel_has_a_door() {
    let size = feet(15.0, 4.0, 30.0);
    let parts = dressed(Some(Form::Panelboard), "Panelboard, 200 A", size).expect("a panel");
    inside(&parts, size, "panel");
    let gap = of(&parts, Paint::Shade).into_iter().find(|p| p.block.hi[0] - p.block.lo[0] > 12.0 * IN).expect("a gap round the door");
    let door = of(&parts, Paint::Made(Made::Steel)).into_iter().find(|p| p.block.hi[2] - p.block.lo[2] > 24.0 * IN).expect("a door");
    assert!(door.block.lo[0] > gap.block.lo[0] && door.block.hi[0] < gap.block.hi[0], "the gap shows round it");
    assert!(!of(&parts, Paint::Pull).is_empty(), "no latch");
}

#[test]
fn a_name_that_says_none_of_these_is_drawn_as_it_was() {
    let size = feet(36.0, 24.0, 34.5);
    assert_eq!(dressed(Some(Form::Bathtub), "Bathtub", size), None);
    assert_eq!(dressed(Some(Form::BaseCabinet), "Credenza", size), None);
    assert_eq!(dressed(None, "F3", size), None);
    // "Drawn as Box" has no form: a vanity so set stays a box.
    assert_eq!(dressed(None, "Vanity, 36 in", size), None);
}

#[test]
fn a_countertop_is_cut_over_a_sink_base_and_has_the_tap() {
    assert!(is_countertop("Countertop") && is_countertop("Countertop 2") && !is_countertop("Counter stool"));
    let size = [13.0, 2.125, 1.5 * IN];
    let plain = countertop(size, &[]);
    inside(&plain, size, "countertop");
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].paint, Paint::Stone);
    let box_size = feet(36.0, 24.0, 34.5);
    let open = sink_opening(Some(Form::BaseCabinet), "SB36", box_size).unwrap();
    // The sink base 1.5 ft left of the countertop's middle, its middle 3/4 in behind, both facing the same way.
    let cut = opening_in([10.0, 5.0], 0.0, size, [8.5, 5.0 + 0.75 * IN], 0.0, open).expect("under the top");
    assert!((cut[0] - (-1.5 + open[0])).abs() < 1e-9 && (cut[1] - (0.75 * IN + open[1])).abs() < 1e-9, "{cut:?}");
    let holed = countertop(size, &[cut]);
    inside(&holed, size, "countertop with a sink");
    for p in of(&holed, Paint::Stone) {
        let over = |k: usize, mid: f64, span: f64| p.block.lo[k] < mid + span / 2.0 - 1e-9 && p.block.hi[k] > mid - span / 2.0 + 1e-9;
        assert!(!(over(0, cut[0], cut[2]) && over(1, cut[1], cut[3])), "the top covers the bowl: {p:?}");
    }
    assert!(!of(&holed, Paint::Tap).is_empty(), "no tap");
    // Turned a quarter, the opening turns with the run; one that is not under this top is not cut.
    let turned = opening_in([10.0, 5.0], 90.0, size, [10.0, 6.5], 90.0, open).expect("under a turned top");
    assert!((turned[0] - (1.5 + open[0])).abs() < 1e-9 && (turned[2] - open[2]).abs() < 1e-9, "{turned:?}");
    assert_eq!(opening_in([10.0, 5.0], 0.0, size, [30.0, 5.0], 0.0, open), None);
}

/// At the small, the typical and the large size a shape is tried at, every part stays inside the thing.
#[test]
fn every_part_stays_inside_at_small_and_large_sizes() {
    let named = [("B36", Some(Form::BaseCabinet)), ("B12", Some(Form::BaseCabinet)), ("DB24", Some(Form::BaseCabinet)), ("SB36", Some(Form::BaseCabinet)), ("BLB36", Some(Form::BaseCabinet)), ("LS36", Some(Form::BaseCabinet)), ("Vanity", Some(Form::BaseCabinet)), ("T2484", Some(Form::Wardrobe)), ("Dishwasher", Some(Form::Dishwasher)), ("Water heater", Some(Form::Tank)), ("Air handler", Some(Form::AirHandler)), ("Panelboard", Some(Form::Panelboard)), ("Wall oven", None), ("receptacle", None), ("Sink", Some(Form::Sink)), ("Heat pump", Some(Form::OutdoorUnit))];
    for (name, form) in named {
        for (_, size) in buildos_world::building::shape::CHECK_SIZES {
            let parts = dressed(form, name, size).expect(name);
            inside(&parts, size, name);
        }
    }
}

#[test]
fn a_receptacle_is_a_plate_with_two_outlets_on_either_face() {
    // The sample house's receptacle (its name names no form) and the starter item's.
    for (name, form, size) in [("receptacle, kitchen", None, [0.25, 0.1, 0.4]), ("Duplex receptacle", Some(Form::Receptacle), feet(2.75, 0.5, 4.5))] {
        let parts = dressed(form, name, size).expect(name);
        inside(&parts, size, name);
        let plate = parts.iter().find(|p| p.block.hi[0] - p.block.lo[0] > 0.99 * size[0] && p.block.hi[2] - p.block.lo[2] > 0.99 * size[2]).expect("a plate the size of it");
        for face in [-size[1] / 2.0, size[1] / 2.0] {
            let slots: Vec<&Part> = of(&parts, Paint::Glass).into_iter().filter(|p| (p.block.lo[1] - face).abs() < 1e-9 || (p.block.hi[1] - face).abs() < 1e-9).collect();
            assert_eq!(slots.iter().filter(|p| p.block.lo[2] > size[2] / 2.0).count(), 3, "{name}: the upper outlet's two slots and ground");
            assert_eq!(slots.iter().filter(|p| p.block.hi[2] < size[2] / 2.0).count(), 3, "{name}: the lower outlet's");
            assert!(slots.iter().all(|p| p.block.lo[1] < plate.block.lo[1] - 1e-9 || p.block.hi[1] > plate.block.hi[1] + 1e-9), "{name}: the slots show on the plate's face");
        }
    }
}

#[test]
fn a_sink_has_a_bowl_a_rim_and_a_tap() {
    let size = feet(33.0, 22.0, 8.0);
    let parts = dressed(Some(Form::Sink), "Kitchen sink, double bowl", size).expect("a sink");
    inside(&parts, size, "sink");
    let steel = of(&parts, Paint::Made(Made::Steel));
    let rim = steel.iter().map(|p| p.block.hi[2]).fold(0.0, f64::max);
    assert!(rim < size[2] - 2.0 * IN, "the rim is below the tap's top");
    // The bowl is open: nothing lies across the middle of either half at the rim.
    for x in [-size[0] / 4.0, size[0] / 4.0] {
        assert!(!parts.iter().any(|p| p.paint != Paint::Tap && p.block.lo[0] < x && p.block.hi[0] > x && p.block.lo[1] < -2.0 * IN && p.block.hi[1] > 0.0 && p.block.hi[2] > 1.5 * IN), "the bowl is covered");
    }
    assert!((of(&parts, Paint::Tap).iter().map(|p| p.block.hi[2]).fold(0.0, f64::max) - size[2]).abs() < 1e-9, "a tap that stands above the rim");
}

#[test]
fn a_condenser_has_a_fan_grille_on_top_and_louvres() {
    let size = feet(36.0, 36.0, 36.0);
    let parts = dressed(Some(Form::OutdoorUnit), "Heat pump, outdoor unit", size).expect("a condenser");
    inside(&parts, size, "condenser");
    assert!(of(&parts, Paint::Shade).iter().any(|p| p.block.round && p.block.lo[2] > 0.8 * size[2]), "no fan opening");
    assert!(of(&parts, Paint::Made(Made::Steel)).iter().filter(|p| !p.block.round && p.block.lo[2] > 0.95 * size[2]).count() >= 3, "no bars across it");
    assert!(of(&parts, Paint::Shade).iter().filter(|p| !p.block.round && p.block.hi[2] < 0.9 * size[2]).count() >= 6, "no louvres");
}
