use glam::{Quat, Vec3};
use prybar_mdl::anim::{root_rest, root_to_smd};
use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose};

use super::{locals, parent};

/// `STUDIO_DELTA` on a sequence or an animation: its frames are
/// offsets, not poses.
pub const DELTA: i32 = 0x0004;
/// `STUDIO_POST` on a delta sequence: the engine applies its rotation
/// after the pose under it (`QuaternionMA`) instead of before
/// (`QuaternionSM`, a `predelta` sequence).
pub const POST: i32 = 0x0010;

/// Parent-space poses of stored frame `i` of `anim`. A delta (additive)
/// anim stores offsets that the engine adds onto the pose under it; with
/// nothing under it here they are added onto the bind pose (position
/// summed, rotation `bind * delta` when `post`, else `delta * bind`, see
/// [`layer`]), so they can still be looked at. The anim's own flag
/// decides, as the decoder stored offsets only then; a sequence flagged
/// delta over a plain anim holds full poses.
pub fn frame(bones: &[Bone], anim: &Animation, i: usize, post: bool) -> Option<Vec<Pose>> {
    let stored = anim.frames.get(i)?;
    if anim.flags & DELTA == 0 {
        return Some(locals(bones, stored));
    }
    let each = bones.iter().enumerate();
    Some(
        each.map(|(i, b)| added(b, stored.get(i), (parent(b, i).is_none(), post)))
            .collect(),
    )
}

/// `Some(post)` when sequence `seq` is a delta (additive) layer: the
/// flag is on the sequence or on its first animation (studiomdl sets
/// both; a file with only one is still played as a layer). `post` is
/// the sequence's `STUDIO_POST`, where the engine reads it (`predelta`
/// is a sequence option), or the anim's when only the anim is delta.
pub fn layer(ir: &ModelIr, seq: usize) -> Option<bool> {
    let on_seq = ir.sequences.get(seq).map_or(0, |s| s.flags);
    let on_anim = super::animation(ir, seq).map_or(0, |a| a.flags);
    let flags = if on_seq & DELTA != 0 { on_seq } else { on_anim };
    (flags & DELTA != 0).then_some(flags & POST != 0)
}

/// One bone's delta on its bind pose. Root offsets live in animation
/// space like stored root frames, so the bind pose goes there first and
/// the sum comes back the same way [`locals`] turns roots.
fn added(b: &Bone, delta: Option<&Pose>, (root, post): (bool, bool)) -> Pose {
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
    let (q, dq) = (Quat::from_array(base.quat), Quat::from_array(d.quat));
    let quat = if post { q * dq } else { dq * q };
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
    // Below 0.01 the key times of a long clip overflow or merge.
    if anim.fps.is_finite() && anim.fps >= 0.01 {
        anim.fps.min(240.0)
    } else {
        30.0
    }
}
