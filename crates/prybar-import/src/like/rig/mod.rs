//! What hangs from bones: attachments, hitboxes, IK and procedural bones.

mod attachments;
mod chains;
mod procedural;

pub use attachments::attachments;
pub use chains::Chains;

use prybar_mdl::ir::{HitboxSet, ModelIr};

use super::Bones;

/// Everything but the attachments, which some bones aim at: `hung` is what
/// [`attachments`] gave. Gives the new number of each IK chain.
pub fn merge(ir: &mut ModelIr, like: &ModelIr, bones: &Bones, hung: &[Option<i32>]) -> Chains {
    let own = bones.like.iter().zip(0i32..);
    for (from, i) in own.filter_map(|(j, i)| Some((like.bones.get((*j)?)?, i))) {
        let kept = procedural::moved(from.procedural.as_ref(), bones, hung);
        let Some(bone) = ir.bones.get_mut(i as usize) else {
            continue;
        };
        bone.surface_prop.clone_from(&from.surface_prop);
        (bone.flags, bone.contents) = (from.flags, from.contents);
        (bone.physics_bone, bone.procedural) = (from.physics_bone, kept);
    }
    let set = |s: &HitboxSet| {
        let mut set = s.clone();
        set.hitboxes.retain_mut(|h| match bones.own(h.bone) {
            Some(bone) => {
                h.bone = bone;
                true
            }
            None => false,
        });
        set
    };
    ir.hitbox_sets = like.hitbox_sets.iter().map(set).collect();
    let chains = Chains::merge(ir, like, bones);
    ir.ik_auto_locks = chains.locks(&like.ik_auto_locks);
    chains
}
