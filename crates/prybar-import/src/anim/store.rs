use prybar_gltf::convention::RecordedSequence;
use prybar_mdl::ir::{Animation, Bone, Pose, Sequence};
use prybar_scene::pose::{store, DELTA, POST};

use super::Clip;

/// The bind pose as a frame of a [`Clip`].
pub fn bind(bones: &[Bone]) -> Vec<Pose> {
    let pose = |b: &Bone| Pose {
        position: b.position,
        quat: b.quat,
    };
    bones.iter().map(pose).collect()
}

/// `clip` as an animation with the flags its record holds. Our export
/// shows a delta animation on the bind pose, which is taken off again.
pub fn animation(clip: &Clip, bones: &[Bone]) -> Animation {
    let known = clip.known.as_ref();
    let flags = known.map_or(0, |k| k.anim_flags);
    let post = known.map(|k| if k.flags & DELTA != 0 { k.flags } else { flags });
    let delta = (flags & DELTA != 0).then_some(post.unwrap_or(0) & POST != 0);
    let frames = clip.frames.iter().map(|f| store(bones, f, delta));
    Animation {
        name: clip.name.clone(),
        fps: clip.fps,
        flags,
        frame_count: clip.frames.len(),
        frames: frames.collect(),
        ..Animation::default()
    }
}

/// A sequence that plays animation `anim`, with studiomdl's defaults for
/// what no glTF holds.
pub fn sequence(name: &str, known: Option<&RecordedSequence>, anim: i16) -> Sequence {
    Sequence {
        name: name.into(),
        flags: known.map_or(0, |k| k.flags),
        activity: -1,
        activity_name: known.map_or_else(String::new, |k| k.activity.clone()),
        activity_weight: known.map_or(1, |k| k.activity_weight),
        group_size: [1, 1],
        anims: vec![anim],
        param_index: [-1, -1],
        fade_in: 0.2,
        fade_out: 0.2,
        ..Sequence::default()
    }
}
