use glam::{Quat, Vec3};
use prybar_mdl::anim::root_rest;
use prybar_mdl::ir::{Bone, Pose};

use super::parent;

/// The inverse of [`super::frame`]: parent-space `poses` (roots in model
/// space) as an animation stores them, roots in animation space. With
/// `delta` they become offsets from the bind pose, after it when `true`
/// (`STUDIO_POST`), else before it. A bone without a pose stays in its
/// bind pose.
pub fn store(bones: &[Bone], poses: &[Pose], delta: Option<bool>) -> Vec<Pose> {
    let one = |(i, b): (usize, &Bone)| {
        let rest = Pose {
            position: b.position,
            quat: b.quat,
        };
        let turn = |p: Pose| match parent(b, i) {
            None => root_rest(p.position, p.quat),
            Some(_) => p,
        };
        let pose = turn(poses.get(i).copied().unwrap_or(rest));
        delta.map_or(pose, |post| offset(turn(rest), pose, post))
    };
    bones.iter().enumerate().map(one).collect()
}

fn offset(rest: Pose, pose: Pose, post: bool) -> Pose {
    let undo = Quat::from_array(rest.quat).normalize().conjugate();
    let quat = Quat::from_array(pose.quat);
    let quat = if post { undo * quat } else { quat * undo };
    let moved = Vec3::from_array(pose.position) - Vec3::from_array(rest.position);
    Pose {
        position: moved.to_array(),
        quat: quat.to_array(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pose::{frame, tests::fixtures::rig};

    /// Plain, `predelta` and `delta` frames all come back as stored.
    #[test]
    fn storing_undoes_reading() {
        let mut ir = rig(0);
        ir.bones[0].quat = Quat::from_rotation_y(0.7).to_array();
        ir.bones[0].position = [1.0, 2.0, 3.0];
        ir.bones[1].quat = Quat::from_rotation_x(0.4).to_array();
        ir.animations[0].frames[1][1].quat = Quat::from_rotation_z(1.1).to_array();
        for (flags, delta) in [(0, None), (4, Some(false)), (4, Some(true))] {
            ir.animations[0].flags = flags;
            let post = delta == Some(true);
            for (i, stored) in ir.animations[0].frames.iter().enumerate() {
                let shown = frame(&ir.bones, &ir.animations[0], i, post).unwrap();
                let back = store(&ir.bones, &shown, delta);
                for (a, b) in stored.iter().zip(&back) {
                    let (p, q) = (Vec3::from_array(a.position), Vec3::from_array(b.position));
                    assert!(p.distance(q) < 1e-5, "{a:?} {b:?}");
                    let (p, q) = (Quat::from_array(a.quat), Quat::from_array(b.quat));
                    assert!(p.normalize().dot(q).abs() > 1.0 - 1e-6, "{a:?} {b:?}");
                }
            }
        }
    }
}
