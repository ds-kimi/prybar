use glam::{Mat4, Quat, Vec3};
use prybar_mdl::ir::{Attachment, ModelIr};
use prybar_scene::pose;
use serde_json::{json, Value};

use super::{attachment_labels, State};
use crate::convention::{RecordedAttachment, ATTACHMENT, ATTACHMENT_BONE};
use crate::skeleton::{inverse_bind, Skeleton};

/// One empty per attachment, under the armature in model space. A model
/// without bones has nothing to attach to.
pub fn build(ir: &ModelIr, skel: Option<&Skeleton>, st: &mut State<'_>) {
    let Some(skel) = skel else {
        return;
    };
    let world = pose::compose(&ir.bones, &[]);
    let binds = ir.bones.iter().zip(&world);
    let binds: Vec<Mat4> = binds.map(|(b, w)| inverse_bind(b, w).inverse()).collect();
    for (a, name) in ir.attachments.iter().zip(attachment_labels(ir)) {
        let at = usize::try_from(a.bone).ok().and_then(|b| binds.get(b));
        let node = node(ir, (a, &name), at.copied().unwrap_or(Mat4::IDENTITY));
        st.nodes.push(node);
        let new = Value::from(st.nodes.len() - 1);
        if let Some(list) = st.nodes[skel.root]["children"].as_array_mut() {
            list.push(new);
        }
    }
}

fn node(ir: &ModelIr, (a, name): (&Attachment, &str), bind: Mat4) -> Value {
    let (_, turn, at) = (bind * pose::inverse_bind(&a.local)).to_scale_rotation_translation();
    // A flat or broken matrix has no rotation to give.
    let turn = match turn.length() {
        len if (0.9..1.1).contains(&len) => turn.normalize(),
        _ => Quat::IDENTITY,
    };
    let at = if at.is_finite() { at } else { Vec3::ZERO };
    json!({
        "name": format!("{ATTACHMENT}{name}"),
        "translation": at.to_array(),
        "rotation": turn.to_array(),
        "extras": { ATTACHMENT_BONE: bone(ir, a) },
    })
}

fn bone<'a>(ir: &'a ModelIr, a: &Attachment) -> &'a str {
    let bone = usize::try_from(a.bone).ok().and_then(|b| ir.bones.get(b));
    bone.map_or("", |b| &b.name)
}

pub fn record(ir: &ModelIr) -> Vec<RecordedAttachment> {
    let one = |(a, name): (&Attachment, String)| RecordedAttachment {
        name,
        bone: bone(ir, a).into(),
        flags: a.flags,
    };
    let all = ir.attachments.iter().zip(attachment_labels(ir));
    all.map(one).collect()
}
