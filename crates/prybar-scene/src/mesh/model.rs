use prybar_mdl::ir::{ModelIr, SubModel};

use super::{Pick, Scene, Span};

/// Appends the picked LOD of one sub-model, one part per mesh.
/// `at` is `(body part, sub-model, model)`.
pub fn add(scene: &mut Scene, ir: &ModelIr, at: (usize, usize, &SubModel), pick: &Pick) {
    let (part, index, model) = at;
    let Some(lod) = model.lods.get(pick.lod).or(model.lods.first()) else {
        return;
    };
    let base = push_vertices(scene, model, (part, index));
    super::lod::add(scene, ir, (model, lod, base), pick.skin);
}

/// Returns the index of the first vertex pushed.
fn push_vertices(scene: &mut Scene, model: &SubModel, at: (usize, usize)) -> u32 {
    let base = (scene.vertices.len() / super::STRIDE) as u32;
    scene.spans.push(Span {
        part: at.0,
        model: at.1,
        base,
        count: model.vertices.len() as u32,
    });
    for v in &model.vertices {
        scene.vertices.extend(v.position.iter().chain(&v.normal));
        scene.vertices.extend(v.uv);
        let mut w = [(0, 0.0); 3];
        for (slot, &bw) in w.iter_mut().zip(&v.weights) {
            *slot = bw;
        }
        scene.weights.push(w);
    }
    base
}

/// Most LOD levels of any shown sub-model, at least one.
pub fn lods(ir: &ModelIr) -> usize {
    let each = ir.body_parts.iter().flat_map(|p| &p.models);
    each.map(|m| m.lods.len()).max().unwrap_or(0).max(1)
}
