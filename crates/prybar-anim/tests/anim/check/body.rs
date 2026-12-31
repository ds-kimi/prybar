//! Hips and two legs that walk on the spot in ten sequences.

use super::{add, bones};
use glam::Quat;
use prybar_mdl::ir::{ModelIr, Pose};

pub fn body() -> ModelIr {
    let mut ir = ModelIr {
        bones: bones(&[
            ("Bip01 Pelvis", -1, [0.0, 0.0, 40.0]),
            ("Bip01 L Thigh", 0, [4.0, 0.0, 0.0]),
            ("Bip01 L Calf", 1, [0.0, 0.0, -18.0]),
            ("Bip01 L Foot", 2, [0.0, 0.0, -18.0]),
            ("Bip01 R Thigh", 0, [-4.0, 0.0, 0.0]),
            ("Bip01 R Calf", 4, [0.0, 0.0, -18.0]),
            ("Bip01 R Foot", 5, [0.0, 0.0, -18.0]),
        ]),
        ..ModelIr::default()
    };
    for i in 0..10u8 {
        let far = 0.6 + f32::from(i) * 0.05;
        add(&mut ir, &format!("walk{i}"), |p, k| step(p, k, far));
    }
    ir
}

/// One knee after the other comes up.
pub fn step(p: &mut [Pose], k: f32, far: f32) {
    let up = |k: f32| far * (k * std::f32::consts::TAU).sin().max(0.0);
    for (thigh, k) in [(1, up(k)), (4, up(k + 0.5))] {
        p[thigh].quat = Quat::from_rotation_x(k).to_array();
        p[thigh + 1].quat = Quat::from_rotation_x(-2.0 * k).to_array();
    }
}
