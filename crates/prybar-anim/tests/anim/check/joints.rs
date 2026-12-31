use super::body::{body, step};
use super::found;
use glam::Quat;
use prybar_anim::check::Check;

const CALF: usize = 2;

#[test]
fn a_walk_is_quiet() {
    assert_eq!(found(&body(), 0, |p, k| step(p, k, 0.8)), []);
}

#[test]
fn a_knee_the_wrong_way() {
    let up = |k: f32| (k * std::f32::consts::PI).sin();
    let turn = |k: f32| Quat::from_rotation_x(0.9 * up(k)).to_array();
    let all = found(&body(), 0, |p, k| p[CALF].quat = turn(k));
    assert_eq!(all, [(Check::WrongBend, "Bip01 L Calf".into())]);
}

#[test]
fn a_knee_too_far() {
    let up = |k: f32| (k * std::f32::consts::PI).sin();
    let turn = |k: f32| Quat::from_rotation_z(2.0 * up(k)).to_array();
    let all = found(&body(), 0, |p, k| p[CALF].quat = turn(k));
    assert_eq!(all, [(Check::PastRange, "Bip01 L Calf".into())]);
}

#[test]
fn a_bone_that_does_not_come_back() {
    let turn = |k: f32| Quat::from_rotation_x(-0.4 * k).to_array();
    // Six others move and return; the last stays turned.
    let all = found(&body(), 0, |p, k| {
        step(p, k, 0.8);
        p[6].quat = turn(k);
    });
    assert_eq!(all, [(Check::NotBack, "Bip01 R Foot".into())]);
}
