//! `gun` with its loose `mag` and `cap` in the right hand of a view model.

use super::{add, bones};
use prybar_mdl::ir::{BodyPart, ModelIr, SubModel, Vertex};

pub const GUN: usize = 0;
pub const MAG: usize = 1;
pub const CAP: usize = 2;
pub const HAND: usize = 3;

/// All of it moves together in `draw`; the mag alone in `reload`.
pub fn arms() -> ModelIr {
    let mut ir = ModelIr {
        bones: bones(&[
            ("gun", -1, [2.0, -12.0, -2.0]),
            ("mag", -1, [2.0, -11.0, -4.0]),
            ("cap", -1, [2.0, -14.0, -2.0]),
            ("Bip01 R Hand", -1, [2.0, -8.0, -4.0]),
            ("Bip01 R Finger1", 3, [0.0, -1.0, 0.0]),
            // As real ones do, it keeps the hips.
            ("Bip01 Pelvis", -1, [0.0, 6.0, -15.0]),
        ]),
        ..ModelIr::default()
    };
    ir.body_parts = vec![block()];
    ir.bones[GUN].pose_to_bone = [[1., 0., 0., -2.], [0., 1., 0., 12.], [0., 0., 1., 2.]];
    add(&mut ir, "draw", |p, k| {
        [GUN, MAG, CAP, HAND]
            .iter()
            .for_each(|&i| p[i].position[2] -= 1.5 * (1.0 - k))
    });
    add(&mut ir, "idle", |_, _| ());
    ir
}

/// 4 units around the gun.
fn block() -> BodyPart {
    let corner = |s: f32| Vertex {
        position: [2.0 + 2.0 * s, -12.0 + 2.0 * s, -2.0 + 2.0 * s],
        weights: vec![(0, 1.0)],
        ..Vertex::default()
    };
    let vertices = vec![corner(-1.0), corner(1.0)];
    let models = vec![SubModel {
        vertices,
        ..SubModel::default()
    }];
    BodyPart {
        models,
        ..BodyPart::default()
    }
}

/// There and back in one clip.
pub fn swing(k: f32) -> f32 {
    (k * std::f32::consts::PI).sin()
}
