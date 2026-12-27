//! A water closet's tank sits on its bowl (contract 496D, point 4; `demos/drawnw.md`).

use buildos_world::building::forms::{blocks, dressed, Block, Form};

/// What a water closet is drawn with: its parts, or its shape's rows where it has none.
fn drawn(size: [f64; 3]) -> Vec<Block> {
    dressed(Some(Form::Wc), "Water closet", size).map_or_else(|| blocks(Form::Wc, size), |p| p.iter().map(|p| p.block).collect())
}

/// 18 in wide, 28 deep and 30 high: the tank is 28 x 180/650 = 7.75 in deep and stands on the rim, 15 in up; the bowl comes
/// back 28 - 7.75 = 20.25 in, to the tank's front; something carries the tank under the whole of its depth.
#[test]
fn a_water_closets_tank_sits_on_its_bowl() {
    let inch = |v: f64| v * 12.0;
    for size in [[1.5, 28.0 / 12.0, 2.5], [1.25, 2.5, 2.4], [400.0 / 304.8, 650.0 / 304.8, 800.0 / 304.8]] {
        let made = drawn(size);
        let tank = made.iter().find(|b| (b.hi[2] - size[2]).abs() < 1e-9).expect("a tank");
        let bowl = made.iter().find(|b| b.round).expect("a bowl");
        assert!((bowl.hi[2] - tank.lo[2]).abs() < 1e-9, "the tank's foot {:.2} in, the bowl's rim {:.2} in", inch(tank.lo[2]), inch(bowl.hi[2]));
        assert!((tank.lo[1] - bowl.hi[1]).abs() < 1e-9, "a gap of {:.2} in from the tank to the bowl", inch(tank.lo[1] - bowl.hi[1]));
        let under = made.iter().filter(|b| (b.hi[2] - tank.lo[2]).abs() < 1e-9 && !b.round);
        assert!(under.into_iter().any(|b| b.lo[1] <= tank.lo[1] && b.hi[1] >= tank.hi[1] - 1e-9), "nothing carries the tank");
        // Its sizes stay the item's: no part leaves the box, and together they reach each side of it.
        let want = [[-size[0] / 2.0, size[0] / 2.0], [-size[1] / 2.0, size[1] / 2.0], [0.0, size[2]]];
        for (i, side) in want.iter().enumerate() {
            let lo = made.iter().map(|b| b.lo[i]).fold(f64::MAX, f64::min);
            let hi = made.iter().map(|b| b.hi[i]).fold(f64::MIN, f64::max);
            assert!((lo - side[0]).abs() < 1e-9 && (hi - side[1]).abs() < 1e-9, "axis {i}: {lo} to {hi}, {side:?} wanted");
        }
    }
    let tank = drawn([1.5, 28.0 / 12.0, 2.5]).into_iter().find(|b| b.hi[2] > 2.4).unwrap();
    assert_eq!((inch(tank.hi[1] - tank.lo[1]) * 100.0).round() / 100.0, 7.75);
    assert_eq!(inch(tank.lo[2]).round(), 15.0);
}
