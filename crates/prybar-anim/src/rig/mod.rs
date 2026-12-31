//! What a model is made of, for whoever writes a spec for it.

pub(crate) mod bones;
mod held;
mod length;
mod limbs;
mod motion;
pub(crate) mod name;
pub(crate) mod poses;
mod sequences;
mod shape;

pub use bones::{Axes, BoneInfo};
pub use held::Together;
pub use limbs::Limb;
pub use motion::{Moves, Way};
pub use name::{Role, Side};
pub use sequences::{EventInfo, SequenceInfo};

use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rig {
    pub bones: Vec<BoneInfo>,
    /// Arms and legs: two long bones and what is at their end.
    pub limbs: Vec<Limb>,
    /// Bones without a parent that go along with another in most of what
    /// the model does now: what to put in `follow`.
    pub follow: Vec<Together>,
    /// What bones do around or along one axis in the sequences.
    pub moves: Vec<Moves>,
    pub sequences: Vec<SequenceInfo>,
}

/// Describes `ir`, its bones placed as in `stand` (a sequence and a
/// frame), or in the bind pose. Roles come from names, or from the shape
/// of the skeleton when the names say nothing, and are then marked.
pub fn describe(ir: &ModelIr, stand: Option<(usize, f32)>) -> Rig {
    let parents: Vec<Option<usize>> = ir
        .bones
        .iter()
        .enumerate()
        .map(|(i, b)| parent(b, i))
        .collect();
    let bones = bones::all(ir, &parents, stand);
    let shown = poses::Shown::new(ir);
    let follow = held::together(&bones, &parents, &shown);
    Rig {
        limbs: limbs::all(ir, &bones, &parents),
        moves: motion::all(ir, (&bones, &parents), &follow, &shown),
        sequences: sequences::all(ir),
        follow,
        bones,
    }
}

/// Three digits are enough to read and to copy into a spec.
pub(crate) fn short(v: glam::DVec3) -> [f64; 3] {
    v.to_array().map(|v| (v * 1e3).round() / 1e3 + 0.0)
}

/// Whether `top` is somewhere above `bone`.
pub(crate) fn under(mut bone: usize, top: usize, parents: &[Option<usize>]) -> bool {
    while let Some(p) = parents[bone] {
        if p == top {
            return true;
        }
        bone = p;
    }
    false
}
