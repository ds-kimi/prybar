//! Delta (additive) offsets of a bone that is a root on one side only.
//! Root offsets live in animation space (turned +90 degrees about Z, see
//! `prybar_mdl::anim::root_rest`), child offsets in parent space; the
//! scene adds them onto the bind pose in that space (`pose::frame`).

use glam::{Quat, Vec3};
use prybar_mdl::ir::Pose;

/// `d` moved into the other space: out of animation space when
/// `to_child`, into it otherwise. The position turns with the space. A
/// pre-applied rotation (`delta * bind`) is conjugated by the turn; a
/// post-applied one (`bind * delta`, `post`) sits after the bind pose in
/// bone space, which the turn does not touch.
pub fn turn(d: Pose, to_child: bool, post: bool) -> Pose {
    let deg: f32 = if to_child { -90.0 } else { 90.0 };
    let t = Quat::from_rotation_z(deg.to_radians());
    let position = (t * Vec3::from_array(d.position)).to_array();
    let quat = match post {
        true => d.quat,
        false => (t * Quat::from_array(d.quat) * t.conjugate()).to_array(),
    };
    Pose { position, quat }
}
