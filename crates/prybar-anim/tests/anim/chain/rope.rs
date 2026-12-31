use glam::{Quat, Vec3};
use prybar_anim::Baked;
use prybar_mdl::ir::ModelIr;

use crate::limb::body;
use crate::model::bone;

/// The two armed body and a rope of `count` bones, each 2 units long, that
/// lies along x from (0, -12, 10), one under the other. Its first bone is
/// the one after those of the body.
pub fn rope(count: usize) -> (ModelIr, usize) {
    let mut ir = body::body();
    let first = ir.bones.len();
    for i in 0..count {
        let (parent, at) = match i {
            0 => (-1, [0.0, -12.0, 10.0]),
            _ => ((first + i - 1) as i32, [2.0, 0.0, 0.0]),
        };
        ir.bones
            .push(bone(&format!("rope{i}"), parent, at, [0.0; 3]));
    }
    (ir, first)
}

pub fn made(ir: &ModelIr, rest: &str) -> Baked {
    let b = body::made(ir, rest).unwrap_or_else(|e| panic!("{rest}\n{e}"));
    for (f, pose) in b.frames.iter().enumerate() {
        let numbers = pose.iter().flat_map(|p| p.position.iter().chain(&p.quat));
        assert!(numbers.copied().all(f32::is_finite), "frame {f}");
    }
    b
}

/// For each frame every bone of the rope, whose lengths are checked.
pub fn frames(ir: &ModelIr, b: &Baked, first: usize) -> Vec<Vec<(Vec3, Quat)>> {
    let paths: Vec<_> = (first..ir.bones.len())
        .map(|i| body::path(ir, b, i))
        .collect();
    let frame = |f: usize| paths.iter().map(|p| p[f]).collect::<Vec<_>>();
    let all: Vec<Vec<(Vec3, Quat)>> = (0..b.frames.len()).map(frame).collect();
    for (f, row) in all.iter().enumerate() {
        for (i, w) in row.windows(2).enumerate() {
            let long = w[0].0.distance(w[1].0);
            assert!((long - 2.0).abs() < 0.02, "frame {f}, bone {i}: {long}");
        }
    }
    all
}
