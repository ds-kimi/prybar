use prybar_mdl::ir::{Animation, Flex, ModelIr, Pose, Sequence, VertexDelta};

use super::rig;

/// The rig with a 3-frame swing of `arm` (and a slide up) at 15 fps,
/// plus a delta sequence on the same frames.
pub fn animated() -> ModelIr {
    let mut ir = rig();
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let root = Pose {
        position: [0.0; 3],
        quat: [0.0, 0.0, s, s],
    };
    let arm = |a: f32, z: f32| Pose {
        position: [0.0, 0.0, z],
        quat: [(a / 2.0).sin(), 0.0, 0.0, (a / 2.0).cos()],
    };
    let frames = (0..3).map(|f| vec![root, arm(f as f32 * 0.6, 10.0 + f as f32)]);
    let anim = |flags| Animation {
        fps: 15.0,
        flags,
        frames: frames.clone().collect(),
        ..Animation::default()
    };
    ir.animations = vec![anim(0), anim(4)];
    let seq = |name: &str, i| Sequence {
        name: name.into(),
        anims: vec![i],
        ..Sequence::default()
    };
    ir.sequences = vec![seq("swing", 0), seq("delta", 1)];
    ir
}

/// The rig whose first mesh moves vertex 2 by `+x` under desc 1 of 3.
pub fn flexed() -> ModelIr {
    let mut ir = rig();
    ir.flex_descs = vec!["blink".into(), "smile".into(), "frown".into()];
    let mesh = &mut ir.body_parts[0].models[0].meshes[0];
    mesh.vertex_count = 4;
    mesh.flexes = vec![Flex {
        desc: 1,
        targets: [0.0, 1.0, 1.0, 2.0],
        deltas: vec![VertexDelta {
            index: 2,
            position: [3.0, 0.0, 0.0],
            ..VertexDelta::default()
        }],
        ..Flex::default()
    }];
    ir
}
