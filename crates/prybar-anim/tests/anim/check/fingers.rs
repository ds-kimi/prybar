use super::arms::{arms, swing};
use super::found;
use glam::Quat;
use prybar_anim::check::Check;

const FINGER: usize = 4;

#[test]
fn a_finger_goes_into_the_gun() {
    let all = found(&arms(), 0, |p, k| {
        p[FINGER].position[1] -= 3.0 * swing(k);
        p[FINGER].position[2] += 2.0 * swing(k);
    });
    assert_eq!(all, [(Check::Crossing, "Bip01 R Finger1".into())]);
}

#[test]
fn nothing_moves() {
    let all = found(&arms(), 0, |_, _| ());
    assert_eq!(all, [(Check::Frozen, "gun".into())]);
    // A turn of the hand alone is something.
    let turn = |k: f32| Quat::from_rotation_x(0.1 * swing(k)).to_array();
    assert_eq!(found(&arms(), 0, |p, k| p[FINGER].quat = turn(k)), []);
}

#[test]
fn a_grip_with_nothing_to_compare_is_not_judged() {
    let mut ir = arms();
    (ir.sequences, ir.animations) = (Vec::new(), Vec::new());
    let all = found(&ir, 0, |p, k| p[FINGER].position[1] -= 3.0 * swing(k));
    assert!(all.iter().all(|f| f.0 != Check::Crossing), "{all:?}");
}
