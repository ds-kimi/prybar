use glam::{EulerRot, Mat4, Quat, Vec3};
use prybar_mdl::ir::{Bone, ModelIr, Pose};
use prybar_scene::pose;

use crate::model::{anim, sequence};

/// Gives `ir` one bone, off the middle and turned, the sequence `lift` that
/// moves it, and two layers.
pub fn moving(mut ir: ModelIr) -> ModelIr {
    let at = Vec3::new(3.0, -2.0, 5.0);
    let turn = Quat::from_euler(EulerRot::ZYX, 0.6, 0.2, -0.4);
    let back = Mat4::from_rotation_translation(turn, at).inverse();
    ir.bones = vec![Bone {
        name: "root".into(),
        parent: -1,
        position: at.to_array(),
        quat: turn.to_array(),
        pose_to_bone: [0, 1, 2].map(|r| back.row(r).to_array()),
        ..Bone::default()
    }];
    let lift = |f: usize| {
        let quat = (turn * Quat::from_rotation_x(f as f32 * 0.3)).to_array();
        let position = [3.0, -2.0, 5.0 + f as f32];
        pose::store(&ir.bones, &[Pose { position, quat }], None)
    };
    ir.animations = vec![anim(30.0, (0..4).map(lift).collect()), layer(), layer()];
    ir.sequences = vec![sequence("lift", 0), sequence("layer", 1)];
    ir.sequences[0].bone_weights = vec![1.0];
    ir
}

fn layer() -> prybar_mdl::ir::Animation {
    let offset = Pose {
        position: [0.0, 1.0, 0.0],
        quat: Quat::from_rotation_z(0.5).to_array(),
    };
    let mut layer = anim(30.0, vec![vec![offset]]);
    layer.flags = 4;
    layer
}
