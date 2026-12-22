use prybar_mdl::ir::{Animation, Bone, ModelIr, Sequence};
use prybar_scene::{include, pose};

use crate::like::{rig::Chains, Bones};

/// Animation `i` of `like` on the bones of the file. Its IK rules go:
/// the QC writer has no use for them, and they name bones by number.
pub fn animation(like: &ModelIr, i: usize, own: &[Bone], bones: &Bones) -> Animation {
    let played = like
        .sequences
        .iter()
        .position(|s| s.anims.contains(&(i as i16)));
    let post = played.and_then(|s| pose::layer(like, s)) == Some(true);
    let bones = ((own, &like.bones[..]), &bones.like[..]);
    include::on_bones(&like.animations[i], bones.0, bones.1, post)
}

/// `seq` with its bone weights and IK locks renumbered. A new bone
/// weighs what its parent does, as studiomdl has it.
pub fn sequence(seq: &Sequence, own: &[Bone], bones: &Bones, chains: &Chains) -> Sequence {
    let mut weights: Vec<f32> = Vec::with_capacity(own.len());
    for (bone, like) in own.iter().zip(&bones.like) {
        let theirs = like.and_then(|j| seq.bone_weights.get(j)).copied();
        let parent = usize::try_from(bone.parent).ok();
        let parent = parent.and_then(|p| weights.get(p)).copied();
        weights.push(theirs.or(parent).unwrap_or(1.0));
    }
    if seq.bone_weights.is_empty() {
        weights.clear();
    }
    Sequence {
        bone_weights: weights,
        ik_locks: chains.locks(&seq.ik_locks),
        ..seq.clone()
    }
}
