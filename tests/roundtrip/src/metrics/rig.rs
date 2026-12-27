use prybar_mdl::ModelIr;
use std::collections::BTreeSet;

/// Sorted by name, since studiomdl numbers materials in its own order.
/// Families that change nothing still count: the row keeps its length.
pub fn skins(ir: &ModelIr) -> Vec<Vec<String>> {
    let meshes = ir.body_parts.iter().flat_map(|b| &b.models);
    let slots: BTreeSet<usize> = meshes
        .flat_map(|m| &m.meshes)
        .filter_map(|m| usize::try_from(m.material).ok())
        .collect();
    let name = |family: &Vec<u16>, slot: usize| {
        let i = family.get(slot).map(|&m| usize::from(m));
        let material = i.and_then(|i| ir.materials.get(i));
        material.map_or(String::new(), |m| {
            m.name.to_ascii_lowercase().replace('\\', "/")
        })
    };
    let row = |&slot: &usize| ir.skins.iter().map(|f| name(f, slot)).collect();
    let mut out: Vec<Vec<String>> = slots.iter().map(row).collect();
    out.sort();
    out.dedup();
    out
}

/// studiomdl keeps one of two that are the same (vortigaunt).
pub fn attachments(ir: &ModelIr) -> Vec<(String, String)> {
    let bone = |i: i32| usize::try_from(i).ok().and_then(|i| ir.bones.get(i));
    let named = |a: &prybar_mdl::ir::Attachment| {
        let on = bone(a.bone).map_or("", |b| &b.name);
        (a.name.to_ascii_lowercase(), on.to_ascii_lowercase())
    };
    let all: Vec<_> = ir.attachments.iter().map(named).collect();
    let first = |(i, a): &(usize, &(String, String))| !all[..*i].contains(a);
    let kept = all.iter().enumerate().filter(first);
    kept.map(|(_, a)| a.clone()).collect()
}

pub fn bind(ir: &ModelIr) -> Vec<[f32; 3]> {
    let at = |b: &prybar_mdl::ir::Bone| {
        let bone_to_model = prybar_scene::pose::inverse_bind(&b.pose_to_bone).inverse();
        bone_to_model.w_axis.truncate().to_array()
    };
    ir.bones.iter().map(at).collect()
}

pub fn sequences(ir: &ModelIr) -> Vec<(String, usize)> {
    let frames = |anims: &[i16]| {
        let first = anims.first().and_then(|&a| usize::try_from(a).ok());
        let anim = first.and_then(|a| ir.animations.get(a));
        anim.map_or(0, |a| a.frame_count)
    };
    let named = |s: &prybar_mdl::ir::Sequence| (s.name.to_ascii_lowercase(), frames(&s.anims));
    ir.sequences.iter().map(named).collect()
}
