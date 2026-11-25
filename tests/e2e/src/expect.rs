//! What a glTF export of a model must hold, computed from the parsed
//! MDL alone (not from the writer), so a writer bug cannot hide itself.

use prybar_mdl::ir::{ModelIr, SubModel};
use prybar_scene::pose;

/// Mirrors the writer's cap: descs past it move nothing.
const MAX_TARGETS: usize = 1024;

/// One body group choice: its name, index, LOD 0 triangles, targets.
pub type Choice = (String, usize, usize, usize);

/// Every body group choice of `ir`.
pub fn choices(ir: &ModelIr) -> Vec<Choice> {
    let mut out = Vec::new();
    for part in &ir.body_parts {
        for (i, m) in part.models.iter().enumerate() {
            out.push((part.name.clone(), i, triangles(m), targets(ir, m)));
        }
    }
    out
}

/// LOD 0 triangles whose corners all exist: the writer drops the rest.
fn triangles(m: &SubModel) -> usize {
    let lod = m.lods.first().map_or(&[][..], |l| &l.meshes[..]);
    let ok = |t: &&[u32; 3]| t.iter().all(|&i| (i as usize) < m.vertices.len());
    lod.iter()
        .map(|lm| lm.triangles.iter().filter(ok).count())
        .sum()
}

/// One target per flex desc when any flex of the choice moves a
/// vertex through a desc the model has.
fn targets(ir: &ModelIr, m: &SubModel) -> usize {
    let count = ir.flex_descs.len().min(MAX_TARGETS);
    let flexes = m.meshes.iter().flat_map(|mesh| &mesh.flexes);
    let used = flexes
        .filter(|f| !f.deltas.is_empty())
        .any(|f| usize::try_from(f.desc).is_ok_and(|d| d < count));
    if used {
        count
    } else {
        0
    }
}

/// `(sequence, frames)` of every sequence a default export keeps: not
/// delta, frames loaded; sorted like [`crate::glb::animations`].
pub fn animations(ir: &ModelIr) -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = (0..ir.sequences.len())
        .filter(|&si| pose::layer(ir, si).is_none())
        .filter_map(|si| {
            let anim = pose::animation(ir, si).filter(|a| !a.frames.is_empty())?;
            let frames = anim.frames.len().min(pose::MAX_FRAMES) as u64;
            Some((ir.sequences[si].name.clone(), frames))
        })
        .collect();
    out.sort();
    out
}
