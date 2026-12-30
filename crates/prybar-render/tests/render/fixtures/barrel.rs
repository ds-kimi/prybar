use prybar_mdl::ir::{Attachment, Bone, ModelIr, Vertex};

use super::model;

/// Middle of the muzzle: the front of the barrel at x 20.
pub const MUZZLE: [f32; 3] = [20.0, 1.0, 4.0];
pub const BORE: f32 = 0.5;

/// A tube along +X from x 0 to 20 around y 1, z 4: outer radius 1, bore
/// 0.5 and 6 deep, 12 sides. Its bone is a quarter turn about Z away
/// from the model and sits at (2, 3, 4); the attachment `muzzle` is 1
/// unit too high.
pub fn barrel() -> ModelIr {
    let rings = [(0.0, 1.0), (20.0, 1.0), (20.0, BORE), (14.0, BORE)];
    let mut v: Vec<Vertex> = Vec::new();
    for (x, r) in rings {
        for i in 0..12 {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 12.0).sin_cos();
            v.push(vertex([x, MUZZLE[1] + r * c, MUZZLE[2] + r * s]));
        }
    }
    v.push(vertex([14.0, MUZZLE[1], MUZZLE[2]]));
    let mut tris = Vec::new();
    for i in 0..12 {
        let j = (i + 1) % 12;
        for r in [0, 12, 24] {
            tris.push([r + i, r + j, r + 12 + j]);
            tris.push([r + i, r + 12 + j, r + 12 + i]);
        }
        tris.push([36 + i, 36 + j, 48]);
    }
    let mut ir = model(v, vec![tris], &["steel"]);
    ir.bones = vec![bone()];
    ir.attachments = vec![muzzle()];
    ir
}

fn muzzle() -> Attachment {
    Attachment {
        name: "muzzle".into(),
        bone: 0,
        flags: 0,
        // Model (20, 1, 5) seen from the bone; forward is model +X.
        local: [
            [0.0, 1.0, 0.0, -2.0],
            [-1.0, 0.0, 0.0, -18.0],
            [0.0, 0.0, 1.0, 1.0],
        ],
    }
}

fn bone() -> Bone {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    Bone {
        name: "gun".into(),
        parent: -1,
        position: [2.0, 3.0, 4.0],
        quat: [0.0, 0.0, h, h],
        pose_to_bone: [
            [0.0, 1.0, 0.0, -3.0],
            [-1.0, 0.0, 0.0, 2.0],
            [0.0, 0.0, 1.0, -4.0],
        ],
        ..Bone::default()
    }
}

fn vertex(position: [f32; 3]) -> Vertex {
    Vertex {
        position,
        normal: [1.0, 0.0, 0.0],
        uv: [0.0, 0.0],
        weights: vec![(0, 1.0)],
    }
}
