use prybar_mdl::ir::{Lod, ModelIr, SubModel};

use super::{Part, Pick, Scene, MAX_TRIANGLES};

/// Appends one LOD's triangles (offset by `base`, the sub-model's first
/// vertex in the scene), one part per mesh with the skin's material.
pub fn add(
    scene: &mut Scene,
    ir: &ModelIr,
    (model, lod, base): (&SubModel, &Lod, u32),
    skin: usize,
) {
    let count = model.vertices.len();
    for (mi, lm) in lod.meshes.iter().enumerate() {
        let first = scene.indices.len() as u32;
        for t in &lm.triangles {
            if t.iter().all(|&i| (i as usize) < count) && scene.triangles() < MAX_TRIANGLES {
                scene.indices.extend(t.iter().map(|&i| base + i));
            }
        }
        let count = scene.indices.len() as u32 - first;
        if count > 0 {
            let material = material(ir, model, mi, skin);
            scene.parts.push(Part {
                first,
                count,
                material,
            });
        }
    }
}

/// Only the triangles and parts of one sub-model's LOD (`at` is
/// `(body part, sub-model)`), indexed like [`super::single`]'s vertices
/// but without copying them: for writers that share one vertex set
/// across LODs. Empty when the index is out of range.
pub fn single_indices(ir: &ModelIr, at: (usize, usize), pick: &Pick) -> Scene {
    let mut scene = Scene::default();
    let found = ir.body_parts.get(at.0).and_then(|p| p.models.get(at.1));
    if let Some(model) = found {
        if let Some(lod) = model.lods.get(pick.lod).or(model.lods.first()) {
            add(&mut scene, ir, (model, lod, 0), pick.skin);
        }
    }
    scene
}

/// The mesh's material slot, remapped by the skin family when it has one.
fn material(ir: &ModelIr, model: &SubModel, mesh: usize, skin: usize) -> usize {
    let slot = model
        .meshes
        .get(mesh)
        .map_or(0, |m| m.material.max(0) as usize);
    ir.skins
        .get(skin)
        .and_then(|row| row.get(slot))
        .map_or(slot, |&m| usize::from(m))
}
