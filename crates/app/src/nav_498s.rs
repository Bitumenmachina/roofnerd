//! Contract 498S, point 1: the house fitted to the room the panels leave (the figures by hand: demos/quietw.md, F1).
use super::*;
use crate::scene::{HOME_PITCH, HOME_YAW};

/// The sample house by hand: 40 ft by 28 ft from the ground, eaves 1 ft out at 19 ft, the hip's ridge at 26.5 ft; its middle on plan at the origin.
fn house() -> Vec<Vec3> {
    let mut out = Vec::new();
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            out.push(Vec3::new(20.0 * x, 0.0, 14.0 * z));
            out.push(Vec3::new(21.0 * x, 19.0, 15.0 * z));
        }
        out.push(Vec3::new(6.0 * x, 26.5, 0.0));
    }
    out
}

fn home() -> Pose {
    Pose { target: Vec3::ZERO, yaw: HOME_YAW, pitch: HOME_PITCH, distance: 90.0 }
}

/// In 3D and on the plan, at 1024 by 720, at 720 by 720 and at 720 by 520: whole in the room, its middle on the room's within 5 in the hundred, and
/// filling the share of it that is said, by its width or by its height.
#[test]
fn the_house_stands_in_the_middle_of_the_room_the_panels_leave() {
    for (w, h) in [(1024.0f32, 720.0f32), (720.0, 720.0), (720.0, 520.0)] {
        for plan in [false, true] {
            let free = [16.0, 104.0, w - 16.0, h - 88.0 - if plan { 112.0 } else { 0.0 }];
            let window = Vec2::new(w, h);
            let pose = fit_in(&house(), &[], home(), window, free, plan).expect("a fit");
            let b = seen_box(&house(), &pose, window, plan).expect("in front of the eye");
            let (wide, high) = (free[2] - free[0], free[3] - free[1]);
            assert!(b[0] >= free[0] && b[1] >= free[1] && b[2] <= free[2] && b[3] <= free[3], "{w} by {h}, plan {plan}: {b:?} in {free:?}");
            assert!(((b[0] + b[2] - free[0] - free[2]) / 2.0).abs() <= 0.05 * wide, "{w} by {h}, plan {plan}: across {b:?} in {free:?}");
            assert!(((b[1] + b[3] - free[1] - free[3]) / 2.0).abs() <= 0.05 * high, "{w} by {h}, plan {plan}: up and down {b:?} in {free:?}");
            let fills = ((b[2] - b[0]) / wide).max((b[3] - b[1]) / high);
            assert!((fills - FILLS).abs() < 0.01, "{w} by {h}, plan {plan}: fills {fills}");
            assert_eq!((pose.yaw, pose.pitch), (home().yaw, home().pitch), "it is looked at from where it was");
        }
    }
}

/// A condenser on its pad, its far side 28 ft from the house's middle, is whole in the room, and the house is still in the middle of it. By hand: half
/// the room is 344 dots, over 28 ft 12.29 dots to the foot; the roof, 30 ft deep, is then 369 dots, under the 454 it may fill of the room's 528.
#[test]
fn what_stands_by_the_house_is_in_the_room_too() {
    let (window, free) = (Vec2::new(720.0, 720.0), [16.0, 104.0, 704.0, 632.0]);
    let pad = [Vec3::new(25.0, 0.0, -12.0), Vec3::new(28.0, 3.0, -9.0)];
    let pose = fit_in(&house(), &pad, home(), window, free, true).expect("a fit");
    let (b, p) = (seen_box(&house(), &pose, window, true).unwrap(), seen_box(&pad, &pose, window, true).unwrap());
    assert!(p[2] <= free[2] + 0.5 && p[2] > free[2] - 2.0, "{p:?}");
    assert!(((b[0] + b[2]) / 2.0 - 360.0).abs() < 1.0, "{b:?}");
}

/// Going onto a fitted plan and back leaves the 3D view as it was; a plan moved by hand is left at the place it was moved to; gone on foot it moves nothing.
#[test]
fn a_fitted_plan_gives_the_3d_view_back() {
    let (before, plan) = (Pose { target: Vec3::new(3.0, 8.0, -2.0), distance: 91.0, ..home() }, Pose { target: Vec3::new(5.0, 8.0, 7.0), distance: 60.0, ..home() });
    let set = || {
        let mut o = Orbit::new();
        o.set_plan(before, plan);
        o
    };
    let mut o = set();
    assert!(o.leave_plan(false));
    assert_eq!((o.target, o.distance), (before.target, before.distance));
    assert!(!o.leave_plan(false), "once");
    let mut o = set();
    o.target += Vec3::new(10.0, 0.0, 0.0);
    o.leave_plan(false);
    assert!(o.target.distance(before.target + Vec3::new(10.0, 0.0, 0.0)) < 1e-3, "{:?}", o.target);
    let mut o = set();
    o.target = Vec3::new(0.0, 5.4, 0.0);
    assert!(o.leave_plan(true));
    assert_eq!(o.target, Vec3::new(0.0, 5.4, 0.0));
}

/// Nothing to fit, or no room to fit it in, is no fit.
#[test]
fn nothing_drawn_or_no_room_is_no_fit() {
    assert!(fit_in(&[], &[], home(), Vec2::new(720.0, 720.0), [16.0, 104.0, 704.0, 632.0], false).is_none());
    assert!(fit_in(&house(), &[], home(), Vec2::new(720.0, 300.0), [16.0, 104.0, 704.0, 100.0], false).is_none());
}
