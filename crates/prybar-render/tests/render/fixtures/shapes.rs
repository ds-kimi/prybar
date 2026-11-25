use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose, Sequence, Vertex};
use prybar_render::Alpha;

use super::{cube, model, with, Map};

pub fn root() -> Bone {
    Bone {
        name: "root".into(),
        parent: -1,
        quat: [0.0, 0.0, 0.0, 1.0],
        pose_to_bone: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ],
        ..Bone::default()
    }
}

/// A UV sphere of radius 30 with `rings * segments * 2` triangles, one
/// material, for the speed check.
pub fn sphere(rings: u32, segments: u32) -> ModelIr {
    let mut vertices = Vec::new();
    for r in 0..=rings {
        let (st, ct) = (std::f32::consts::PI * r as f32 / rings as f32).sin_cos();
        for s in 0..=segments {
            let (sp, cp) = (std::f32::consts::TAU * s as f32 / segments as f32).sin_cos();
            let n = [st * cp, st * sp, ct];
            vertices.push(Vertex {
                position: n.map(|c| c * 30.0),
                normal: n,
                uv: [s as f32 / segments as f32, r as f32 / rings as f32],
                weights: vec![(0, 1.0)],
            });
        }
    }
    let at = |r: u32, s: u32| r * (segments + 1) + s;
    let mut tris = Vec::new();
    for r in 0..rings {
        for s in 0..segments {
            tris.push([at(r, s), at(r + 1, s), at(r + 1, s + 1)]);
            tris.push([at(r, s), at(r + 1, s + 1), at(r, s + 1)]);
        }
    }
    model(vertices, vec![tris], &["ball"])
}

/// The cube with a one-sequence animation that slides the root 100
/// units up over two frames.
pub fn sliding_cube() -> ModelIr {
    let mut ir = cube();
    let pose = |z: f32| {
        vec![Pose {
            position: [0.0, 0.0, z],
            quat: [0.0, 0.0, 0.0, 1.0],
        }]
    };
    ir.animations = vec![Animation {
        name: "slide".into(),
        fps: 30.0,
        frame_count: 2,
        frames: vec![pose(0.0), pose(100.0)],
        ..Animation::default()
    }];
    ir.sequences = vec![Sequence {
        name: "slide".into(),
        anims: vec![0],
        ..Sequence::default()
    }];
    ir
}

/// Red front, blue back, grey sides.
pub fn cube_textures() -> Map {
    let mut map = Map::default();
    with(&mut map, 0, [255, 0, 0, 255], Alpha::Opaque);
    with(&mut map, 1, [0, 0, 255, 255], Alpha::Opaque);
    with(&mut map, 2, [200, 200, 200, 255], Alpha::Opaque);
    map
}
