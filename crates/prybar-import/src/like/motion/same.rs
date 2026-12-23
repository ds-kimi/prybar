use glam::{Quat, Vec3};
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;

use crate::anim::Clip;

/// Units and radians a bone may be off and still stand the same. Blender
/// alone moves some by 0.0115 and 0.0024 in model space, and here the
/// parent's own drift adds to that.
const MOVE: f32 = 0.03;
const TURN: f32 = 8e-3;

/// Whether `clip` is what an export of sequence `seq` of `like` shows.
/// `bones` gives the bone of `like` for each of the file's; those `like`
/// lacks must stay as `rest` has them.
pub fn same(
    clip: &Clip,
    (like, seq): (&ModelIr, usize),
    (bones, rest): (&[Option<usize>], &[Pose]),
) -> bool {
    let Some(anim) = pose::animation(like, seq) else {
        return false;
    };
    let count = anim.frames.len().min(pose::MAX_FRAMES);
    if clip.frames.len() != count || (clip.fps / pose::rate(anim) - 1.0).abs() > 1e-2 {
        return false;
    }
    let post = pose::layer(like, seq) == Some(true);
    clip.frames.iter().enumerate().all(|(f, own)| {
        let theirs = pose::frame(&like.bones, anim, f, post).unwrap_or_default();
        let mut pairs = own.iter().zip(bones.iter().zip(rest));
        pairs.all(|(p, (j, rest))| {
            let q = j.map_or(Some(rest), |j| theirs.get(j));
            q.is_none_or(|q| near(p, q))
        })
    })
}

fn near(a: &Pose, b: &Pose) -> bool {
    let moved = Vec3::from_array(a.position).distance(Vec3::from_array(b.position));
    let (p, q) = (Quat::from_array(a.quat), Quat::from_array(b.quat));
    let (p, q) = (p.normalize(), q.normalize());
    // Not acos: it cannot tell apart small turns.
    let turned = 2.0 * (p - q).length().min((p + q).length());
    // A broken stored pose has no better version in the file.
    !(moved > MOVE || turned > TURN)
}
