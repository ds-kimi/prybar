use proptest::prelude::*;
use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose, Sequence};

use super::geometry::float;

fn pose() -> impl Strategy<Value = Pose> + Clone {
    (
        prop::array::uniform3(float()),
        prop::array::uniform4(float()),
    )
        .prop_map(|(position, quat)| Pose { position, quat })
}

fn bone() -> impl Strategy<Value = Bone> {
    (-3i32..6, pose(), prop::array::uniform4(float())).prop_map(|(parent, p, r)| Bone {
        parent,
        position: p.position,
        quat: p.quat,
        pose_to_bone: [r, r, r],
        ..Bone::default()
    })
}

/// Parents point anywhere (self, later, negative), sequences at missing
/// animations, frames are short or empty.
pub fn rig() -> impl Strategy<Value = ModelIr> {
    let anim = (
        float(),
        prop::collection::vec(prop::collection::vec(pose(), 0..5), 0..4),
    )
        .prop_map(|(fps, frames)| Animation {
            fps,
            frames,
            ..Animation::default()
        });
    let seq =
        (prop::collection::vec(-2i16..3, 0..2), any::<i32>()).prop_map(|(anims, flags)| Sequence {
            anims,
            flags,
            ..Sequence::default()
        });
    let lists = (
        prop::collection::vec(bone(), 0..5),
        prop::collection::vec(anim, 0..2),
        prop::collection::vec(seq, 0..2),
    );
    lists.prop_map(|(bones, animations, sequences)| ModelIr {
        bones,
        animations,
        sequences,
        ..ModelIr::default()
    })
}
