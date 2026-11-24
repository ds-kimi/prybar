use glam::{Quat, Vec3};
use prybar_mdl::anim::root_to_smd;
use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose};

use super::parent;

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
/// clamped to the stored range and blended between the two nearest
/// frames. `None` when the sequence has no decoded frames (data in a
/// missing `.ani`) or the model no bones.
pub fn sample(ir: &ModelIr, seq: usize, frame: f32) -> Option<Vec<Pose>> {
    let frames = &animation(ir, seq)?.frames;
    if frames.is_empty() || ir.bones.is_empty() {
        return None;
    }
    let last = frames.len() - 1;
    let f = if frame.is_finite() { frame } else { 0.0 };
    let f = f.clamp(0.0, last as f32);
    let (i, k) = (f.floor() as usize, f.fract());
    let a = locals(&ir.bones, &frames[i.min(last)]);
    let b = locals(&ir.bones, &frames[(i + 1).min(last)]);
    Some(a.into_iter().zip(b).map(|(a, b)| blend(a, b, k)).collect())
}

/// Linear position, shortest-arc rotation; a broken quaternion falls back
/// to the other side so one bad key cannot poison the pose.
fn blend(a: Pose, b: Pose, k: f32) -> Pose {
    let (qa, qb) = (Quat::from_array(a.quat), Quat::from_array(b.quat));
    let ok = |q: Quat| q.is_finite() && q.length_squared() > 1e-8;
    let quat = match (ok(qa), ok(qb)) {
        (true, true) => qa.normalize().slerp(qb.normalize(), k),
        (true, false) => qa.normalize(),
        (false, true) => qb.normalize(),
        (false, false) => Quat::IDENTITY,
    };
    let (pa, pb) = (Vec3::from_array(a.position), Vec3::from_array(b.position));
    Pose {
        position: pa.lerp(pb, k).to_array(),
        quat: quat.to_array(),
    }
}
