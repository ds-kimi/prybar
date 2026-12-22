use prybar_mdl::ir::{ModelIr, Vec3};
use prybar_scene::{mesh, pose};
use serde_json::Value;

use super::{attach, collision, State};
use crate::convention::{Record, RecordedSequence, EXTRAS_KEY, MAX_COPIES, RECORD_VERSION};
use crate::Options;

/// Puts the data string on the armature, or on the first mesh nodes of a
/// model without bones: Blender keeps the extras of both.
pub fn attach(ir: &ModelIr, opts: &Options, root: Option<usize>, st: &mut State<'_>) {
    let text = record(ir, opts, st).to_text();
    let nodes = st.nodes.iter_mut().enumerate();
    let holders = nodes.filter(|(i, n)| match root {
        Some(root) => *i == root,
        None => n["mesh"].is_u64(),
    });
    // Not on every node: a hostile model with thousands of choices would
    // multiply a string that itself lists them all.
    for (_, node) in holders.take(MAX_COPIES) {
        node["extras"][EXTRAS_KEY] = Value::from(text.as_str());
    }
}

fn record(ir: &ModelIr, opts: &Options, st: &State<'_>) -> Record {
    let models = || ir.body_parts.iter().flat_map(|p| &p.models);
    // `$lod` is one command for the whole model, so any choice that has
    // the level knows its distance.
    let switch = |l: usize| models().find_map(|m| m.lods.get(l)).map(|l| l.switch_point);
    let levels = (0..mesh::lods(ir)).map(|l| switch(l).filter(|x| x.is_finite()).unwrap_or(0.0));
    // A file with LOD 0 only has no shadow LOD (negative distance) either:
    // the levels an artist adds are all ordinary ones.
    let kept = |d: &f32| opts.lods || *d >= 0.0;
    let point = |p: Vec3| Some(p).filter(|p| p.iter().all(|c| c.is_finite()));
    Record {
        v: RECORD_VERSION,
        units: opts.units,
        modelname: ir.name.clone(),
        material_dirs: ir.material_dirs.clone(),
        bones: ir.bones.iter().map(|b| b.name.clone()).collect(),
        body_parts: st.labels.clone(),
        lods: levels.filter(kept).collect(),
        surface_prop: ir.surface_prop.clone(),
        flags: ir.flags,
        illum_position: point(ir.illum_position),
        eye_position: point(ir.eye_position),
        sequences: sequences(ir, opts, &st.sequences),
        include_models: ir.include_models.iter().map(|m| m.path.clone()).collect(),
        attachments: attach::record(ir),
        mass: collision::mass(ir).filter(|_| opts.physics),
        materials: st.mats.paths.clone(),
    }
}

/// The exported sequences. Included ones sit after the model's own, in
/// the order of [`Options::included`].
fn sequences(ir: &ModelIr, opts: &Options, exported: &[usize]) -> Vec<RecordedSequence> {
    let merged: usize = opts.included.iter().map(|(_, n)| n).sum();
    let mut sources = vec![""; ir.sequences.len().saturating_sub(merged)];
    for (path, count) in &opts.included {
        let room = ir.sequences.len().saturating_sub(sources.len());
        sources.extend(std::iter::repeat_n(path.as_str(), (*count).min(room)));
    }
    let one = |&i: &usize| {
        let seq = ir.sequences.get(i)?;
        let anim = pose::animation(ir, i)?;
        Some(RecordedSequence {
            name: seq.name.clone(),
            fps: pose::rate(anim),
            frames: anim.frames.len().min(pose::MAX_FRAMES),
            flags: seq.flags,
            anim_flags: anim.flags,
            activity: seq.activity_name.clone(),
            activity_weight: seq.activity_weight,
            include: sources.get(i).copied().unwrap_or_default().into(),
        })
    };
    exported.iter().filter_map(one).collect()
}
