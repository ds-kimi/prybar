//! Tiny rigs for the include tests.

use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose, Sequence};

const STILL: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub fn bone(name: &str, parent: i32, z: f32) -> Bone {
    Bone {
        name: name.into(),
        parent,
        position: [0.0, 0.0, z],
        quat: STILL,
        ..Bone::default()
    }
}

fn at(z: f32) -> Pose {
    Pose {
        position: [0.0, 0.0, z],
        quat: STILL,
    }
}

/// A model whose sequences `names` all play animation 0: every bone
/// at height 5, stored as given (roots too, so they stay in anim space).
pub fn model(bones: Vec<Bone>, names: &[&str]) -> ModelIr {
    let frame = bones.iter().map(|_| at(5.0)).collect();
    let anim = Animation {
        fps: 30.0,
        frame_count: 1,
        frames: vec![frame],
        ..Animation::default()
    };
    let seq = |n: &&str| Sequence {
        name: (*n).into(),
        anims: vec![0],
        bone_weights: vec![1.0; bones.len()],
        ..Sequence::default()
    };
    ModelIr {
        sequences: names.iter().map(seq).collect(),
        animations: vec![anim],
        bones,
        ..ModelIr::default()
    }
}

/// Bones from `(name, parent, height)` rows.
pub fn bones(rows: &[(&str, i32, f32)]) -> Vec<Bone> {
    rows.iter().map(|&(n, p, z)| bone(n, p, z)).collect()
}
