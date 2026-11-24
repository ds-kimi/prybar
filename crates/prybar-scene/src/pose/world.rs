use glam::{Mat4, Quat, Vec3};
use prybar_mdl::ir::{Bone, Pose};

use super::locals;

/// Bone-to-model matrices for one stored frame of an animation.
pub fn world(bones: &[Bone], frame: &[Pose]) -> Vec<Mat4> {
    compose(bones, &locals(bones, frame))
}

/// Bone-to-model matrices from parent-space poses. Only an earlier bone
/// counts as a parent, so a hostile parent chain cannot loop or index
/// out of range; a bone without a pose keeps its bind pose.
pub fn compose(bones: &[Bone], locals: &[Pose]) -> Vec<Mat4> {
    let mut out: Vec<Mat4> = Vec::with_capacity(bones.len());
    for (i, b) in bones.iter().enumerate() {
        let bind = Pose {
            position: b.position,
            quat: b.quat,
        };
        let local = local(locals.get(i).copied().unwrap_or(bind));
        out.push(parent(b, i).map_or(local, |p| out[p] * local));
    }
    out
}

/// The parent of bone `i`, only when it comes earlier in the list.
pub fn parent(b: &Bone, i: usize) -> Option<usize> {
    usize::try_from(b.parent).ok().filter(|&p| p < i)
}

fn local(p: Pose) -> Mat4 {
    let q = Quat::from_array(p.quat);
    let len = q.length_squared();
    // A huge finite quat overflows `len` and would normalize to zeros.
    let q = if q.is_finite() && len.is_finite() && len > 1e-8 {
        q.normalize()
    } else {
        Quat::IDENTITY
    };
    let t = Vec3::from_array(p.position);
    Mat4::from_rotation_translation(q, if t.is_finite() { t } else { Vec3::ZERO })
}
