use std::collections::HashMap;

use glam::DMat4;
use prybar_gltf::convention::{Names, Record, RecordedAttachment, ATTACHMENT};
use prybar_mdl::ir::Attachment;
use prybar_scene::pose::inverse_bind;

use super::bone::named;
use crate::body::Plain;
use crate::mesh::Context;
use crate::read::Node;
use crate::report::{some, ImportReport};
use crate::space::rigid;
use crate::Error;

const LOST: &str = "do not say which bone they follow; the first one is used. Give the empty a \
     custom property \"bone\" with the bone's name, or parent it to the bone";

/// Whether `node` stands for an attachment.
pub fn is_one(node: &Node) -> bool {
    node.mesh.is_none() && node.name.starts_with(ATTACHMENT)
}

/// An attachment, and whether its bone is only a guess.
pub struct Found {
    pub item: Attachment,
    pub lost: bool,
}

/// The attachments of the shown scene, the recorded ones first and in
/// their order: the engine knows them by number. One past what a model's
/// numbers hold is refused: it would be written as `inf`.
pub fn all(cx: &Context<'_>, record: Option<&Record>) -> Result<Vec<Found>, Error> {
    let gltf = &cx.doc.gltf;
    let recorded = record.map_or(&[][..], |r| &r.attachments);
    let name = |a: &RecordedAttachment| format!("{ATTACHMENT}{}", a.name);
    let raw = gltf.nodes.iter().map(|n| n.name.as_str());
    let plain = Plain::new(raw, recorded.iter().map(name).collect());
    let known: HashMap<&str, usize> = recorded.iter().map(|a| a.name.as_str()).zip(0..).collect();
    let (mut names, mut out) = (Names::default(), Vec::new());
    let shown = cx.tree.order[..cx.tree.shown].iter().copied();
    for i in shown.filter(|&i| is_one(&gltf.nodes[i])) {
        let name = &plain.name(&gltf.nodes[i].name)[ATTACHMENT.len()..];
        let place = known.get(name).copied();
        let mut found = one(cx, i, place.map(|p| &recorded[p]));
        let mut placed = found.item.local.iter().flatten();
        if !placed.all(|x| x.is_finite()) {
            let why = format!("Attachment {name:?} is too far away for Source");
            return Err(Error::Invalid(why));
        }
        found.item.name = names.unique(name, "attachment");
        out.push((place.unwrap_or(usize::MAX), found));
    }
    out.sort_by_key(|f| f.0);
    Ok(out.into_iter().map(|f| f.1).collect())
}

/// The attachments themselves, with a warning for those that follow a
/// guessed bone.
pub fn settle(found: Vec<Found>, report: &mut ImportReport) -> Vec<Attachment> {
    let lost: Vec<&str> = found
        .iter()
        .filter(|f| f.lost)
        .map(|f| f.item.name.as_str())
        .collect();
    if !lost.is_empty() {
        let (count, shown) = (lost.len(), some(&lost));
        report.warn(format!("{count} attachments ({shown}) {LOST}"));
    }
    found.into_iter().map(|f| f.item).collect()
}

/// Node `i` in the space of its bone; `known` is what the export recorded.
fn one(cx: &Context<'_>, i: usize, known: Option<&RecordedAttachment>) -> Found {
    let bones = &cx.skeleton.bones;
    let above = cx.joint[i].and_then(|j| cx.skeleton.of_node.get(&j));
    // Our export hangs them all from the armature: under a bone, someone
    // put it there.
    let bone = above.map(|&b| usize::from(b));
    let bone = bone.or_else(|| named(&cx.doc.gltf.nodes[i], known, bones));
    let world = cx.skeleton.unpose(cx.joint[i]) * cx.space * cx.tree.world[i];
    let world = rigid(&world).map(|(turn, at)| DMat4::from_rotation_translation(turn, at));
    let bind = bones.get(bone.unwrap_or(0));
    let bind = bind.map_or(DMat4::IDENTITY, |b| {
        inverse_bind(&b.pose_to_bone).as_dmat4()
    });
    let local = bind * world.unwrap_or_default();
    let row = |r: usize| local.row(r).as_vec4().to_array();
    Found {
        item: Attachment {
            bone: bone.unwrap_or(0) as i32,
            local: [row(0), row(1), row(2)],
            flags: known.map_or(0, |k| k.flags),
            ..Attachment::default()
        },
        // With one bone there is nothing to choose.
        lost: bone.is_none() && bones.len() > 1,
    }
}
