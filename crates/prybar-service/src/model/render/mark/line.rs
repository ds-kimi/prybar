use prybar_export::qc::attachment_line;
use prybar_mdl::ir::{Attachment, ModelIr};
use prybar_render::Marker;

/// Gives every marker that hangs from a bone the QC line that puts an
/// attachment there, with the flags of the one it replaces.
pub fn qc<'a>(ir: &ModelIr, markers: impl IntoIterator<Item = &'a mut Marker>) {
    for m in markers {
        let bone = ir
            .bones
            .iter()
            .position(|b| Some(&b.name) == m.bone.as_ref());
        let (Some(bone), Some(local)) = (bone, m.transform) else {
            continue;
        };
        let old = ir
            .attachments
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(&m.name));
        m.qc = Some(attachment_line(
            ir,
            &Attachment {
                name: m.name.clone(),
                bone: bone as i32,
                flags: old.map_or(0, |a| a.flags),
                local,
            },
        ));
    }
}
