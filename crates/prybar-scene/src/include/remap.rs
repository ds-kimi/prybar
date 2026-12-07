//! Animation frames moved from the included model's bones to the
//! including model's, matched by name.

use prybar_mdl::anim::{root_rest, root_to_smd};
use prybar_mdl::ir::{Animation, Bone, Pose};
use std::collections::HashMap;

use super::delta::turn;
use crate::pose::parent;

/// `STUDIO_DELTA`: frames are offsets, so a bone with no data gets the
/// identity offset instead of its bind pose.
const DELTA: i32 = 0x0004;
const NO_OFFSET: Pose = Pose {
    position: [0.0; 3],
    quat: [0.0, 0.0, 0.0, 1.0],
};

/// For each bone of `bones`, the index of the bone of `inc` with the
/// same name (ASCII case ignored, like the engine); the first wins when
/// a name repeats.
pub fn bone_map(bones: &[Bone], inc: &[Bone]) -> Vec<Option<usize>> {
    let each = inc.iter().enumerate().rev();
    let by: HashMap<String, usize> = each
        .map(|(j, b)| (b.name.to_ascii_lowercase(), j))
        .collect();
    let find = |b: &Bone| by.get(&b.name.to_ascii_lowercase()).copied();
    bones.iter().map(find).collect()
}

/// `a` with one pose per bone of `bones`; `post` is how the sequence
/// playing it applies delta rotations (see [`super::delta::turn`]). IK rules are dropped: they
/// index the included model's bones and chains.
pub fn animation(
    a: &Animation,
    bones: (&[Bone], &[Bone]),
    map: &[Option<usize>],
    post: bool,
) -> Animation {
    let delta = (a.flags & DELTA != 0, post);
    let frames = a.frames.iter().map(|f| frame(f, bones, map, delta));
    Animation {
        name: a.name.clone(),
        fps: a.fps,
        flags: a.flags,
        frame_count: a.frame_count,
        frames: frames.collect(),
        movements: a.movements.clone(),
        ik_rules: Vec::new(),
    }
}

/// One stored frame of the included model as a frame of the model.
/// Root bones are stored in animation space (turned about Z), so a bone
/// that is a root on one side only is turned in or out of it, offsets of
/// delta frames included.
fn frame(
    f: &[Pose],
    (bones, inc): (&[Bone], &[Bone]),
    map: &[Option<usize>],
    (delta, post): (bool, bool),
) -> Vec<Pose> {
    let each = bones.iter().enumerate();
    each.map(|(i, b)| {
        let root = parent(b, i).is_none();
        let src = map.get(i).copied().flatten();
        let Some((j, p)) = src.and_then(|j| Some((j, *f.get(j)?))) else {
            return rest(b, root, delta);
        };
        let was_root = inc.get(j).is_some_and(|c| parent(c, j).is_none());
        match (delta, was_root, root) {
            (false, true, false) => root_to_smd(p, ([0.0; 3], 0.0)),
            (false, false, true) => root_rest(p.position, p.quat),
            (true, true, false) => turn(p, true, post),
            (true, false, true) => turn(p, false, post),
            _ => p,
        }
    })
    .collect()
}

/// A bone the included frame does not cover: its bind pose, in
/// animation space for a root, or no offset in a delta frame.
fn rest(b: &Bone, root: bool, delta: bool) -> Pose {
    match (delta, root) {
        (true, _) => NO_OFFSET,
        (false, true) => root_rest(b.position, b.quat),
        (false, false) => Pose {
            position: b.position,
            quat: b.quat,
        },
    }
}
