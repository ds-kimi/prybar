use prybar_mdl::ir::{AimAt, ModelIr, ProcBone};

use crate::like::Bones;

/// `proc` with its bones and attachments renumbered; `None` when one of
/// them is gone.
pub fn moved(
    proc: Option<&ProcBone>,
    (ir, like): (&ModelIr, &ModelIr),
    bones: &Bones,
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
            aim: attachment((ir, like), a.aim)?,
            ..a.clone()
        }),
        other => other.clone(),
    })
}

fn attachment((ir, like): (&ModelIr, &ModelIr), i: i32) -> Option<i32> {
    let name = &like.attachments.get(usize::try_from(i).ok()?)?.name;
    let mut own = ir.attachments.iter();
    let at = own.position(|a| a.name.eq_ignore_ascii_case(name))?;
    i32::try_from(at).ok()
}
