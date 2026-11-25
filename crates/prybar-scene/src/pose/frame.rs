use glam::{Quat, Vec3};
use prybar_mdl::anim::{root_rest, root_to_smd};
use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose};

use super::{locals, parent};

/// `STUDIO_DELTA` on a sequence or an animation: its frames are
/// offsets, not poses.
const DELTA: i32 = 0x0004;

/// Parent-space poses of stored frame `i` of `anim`. A delta (additive)
/// anim stores offsets that the engine adds onto the pose under it; with
/// nothing under it here they are added onto the bind pose (position
/// summed, rotation `bind * delta` as the engine's `QuaternionMA`), so
/// they can still be looked at.
/// The anim's own flag decides, as the decoder stored offsets only
/// then; a sequence flagged delta over a plain anim holds full poses.
pub fn frame(bones: &[Bone], anim: &Animation, i: usize) -> Option<Vec<Pose>> {
    let stored = anim.frames.get(i)?;
    if anim.flags & DELTA == 0 {
        return Some(locals(bones, stored));
    }
    let each = bones.iter().enumerate();
    Some(
        each.map(|(i, b)| added(b, stored.get(i), parent(b, i).is_none()))
            .collect(),
    )
}

/// Whether sequence `seq` is a delta (additive) layer: the flag is on
/// the sequence or on its first animation (studiomdl sets both; a file
/// with only one is still played as a layer).
pub fn is_delta(ir: &ModelIr, seq: usize) -> bool {
    let on_seq = ir.sequences.get(seq).is_some_and(|s| s.flags & DELTA != 0);
    on_seq || super::animation(ir, seq).is_some_and(|a| a.flags & DELTA != 0)
}

/// One bone's delta on its bind pose. Root offsets live in animation
/// space like stored root frames, so the bind pose goes there first and
/// the sum comes back the same way [`locals`] turns roots.
fn added(b: &Bone, delta: Option<&Pose>, root: bool) -> Pose {
    let bind = Pose {
        position: b.position,
        quat: b.quat,
    };
    let Some(d) = delta else {
        return bind;
    };
    let base = if root {
        root_rest(b.position, b.quat)
    } else {
        bind
    };
    let quat = Quat::from_array(base.quat) * Quat::from_array(d.quat);
    let position = Vec3::from_array(base.position) + Vec3::from_array(d.position);
    let sum = Pose {
        position: position.to_array(),
        quat: quat.to_array(),
    };
    if root {
        root_to_smd(sum, ([0.0; 3], 0.0))
    } else {
        sum
    }
}

/// Frames per second of `anim`: the stored rate, 30 when it is broken,
/// at most 240 so a hostile rate cannot squeeze keys together.
pub fn rate(anim: &Animation) -> f32 {
    if anim.fps.is_finite() && anim.fps > 0.0 {
        anim.fps.min(240.0)
    } else {
        30.0
    }
}
