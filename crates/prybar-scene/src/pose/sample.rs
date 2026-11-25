use prybar_mdl::anim::root_to_smd;
use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose};

use super::{blend, frame as stored, layer, parent, span, MAX_FRAMES};

/// Parent-space pose of every bone for one stored frame. Root frames are
/// stored in the engine's animation space while the bind pose is in model
/// space, so roots are turned back; motion is left out so the model plays
/// in place. A bone the frame does not cover keeps its bind pose.
pub fn locals(bones: &[Bone], frame: &[Pose]) -> Vec<Pose> {
    let each = bones.iter().enumerate();
    each.map(|(i, b)| match frame.get(i) {
        Some(p) if parent(b, i).is_none() => root_to_smd(*p, ([0.0; 3], 0.0)),
        Some(p) => *p,
        None => Pose {
            position: b.position,
            quat: b.quat,
        },
    })
    .collect()
}

/// The animation a sequence plays: the first of its blend grid, which is
/// the one the engine shows at default pose parameters.
pub fn animation(ir: &ModelIr, seq: usize) -> Option<&Animation> {
    let index = usize::try_from(*ir.sequences.get(seq)?.anims.first()?).ok()?;
    ir.animations.get(index)
}

/// Parent-space bone poses of sequence `seq` at a fractional `frame`,
/// clamped to the stored range (at most [`MAX_FRAMES`]) and blended between the two nearest
/// frames. `None` when the sequence has no decoded frames (data in a
/// missing `.ani`) or the model no bones.
pub fn sample(ir: &ModelIr, seq: usize, frame: f32) -> Option<Vec<Pose>> {
    let anim = animation(ir, seq)?;
    if anim.frames.is_empty() || ir.bones.is_empty() {
        return None;
    }
    let (i, j, k) = span(frame, anim.frames.len().min(MAX_FRAMES))?;
    let post = layer(ir, seq) == Some(true);
    let a = stored(&ir.bones, anim, i, post)?;
    let b = stored(&ir.bones, anim, j, post)?;
    Some(a.into_iter().zip(b).map(|(a, b)| blend(a, b, k)).collect())
}
