use prybar_mdl::ir::{AimAt, ProcBone};

use crate::like::Bones;

/// `proc` with its bones and `attachments` renumbered; `None` when one of
/// them is gone.
pub fn moved(
    proc: Option<&ProcBone>,
    bones: &Bones,
    attachments: &[Option<i32>],
) -> Option<ProcBone> {
    let parent = |a: &AimAt| bones.own(a.parent);
    Some(match proc? {
        ProcBone::QuatInterp { control, triggers } => ProcBone::QuatInterp {
            control: bones.own(*control)?,
            triggers: triggers.clone(),
        },
        ProcBone::AimAtBone(a) => ProcBone::AimAtBone(AimAt {
            parent: parent(a)?,
            aim: bones.own(a.aim)?,
            ..a.clone()
        }),
        ProcBone::AimAtAttachment(a) => ProcBone::AimAtAttachment(AimAt {
            parent: parent(a)?,
            aim: (*attachments.get(usize::try_from(a.aim).ok()?)?)?,
            ..a.clone()
        }),
        other => other.clone(),
    })
}
