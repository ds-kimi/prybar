use prybar_mdl::ir::{Lod, SubModel};
use prybar_mdl::ModelIr;
use std::collections::HashSet;

/// Only materials a mesh points at: shipped models keep stale entries
/// in the table that a fresh studiomdl run drops. Lowercased and with
/// `/` because studiomdl may change both.
pub fn used_materials(ir: &ModelIr) -> Vec<String> {
    let mut used: Vec<String> = ir
        .body_parts
        .iter()
        .flat_map(|b| &b.models)
        .flat_map(|m| &m.meshes)
        .filter_map(|m| usize::try_from(m.material).ok())
        .filter_map(|i| ir.materials.get(i))
        .map(|m| m.name.to_ascii_lowercase().replace('\\', "/"))
        .collect();
    used.sort();
    used.dedup();
    used
}

/// Vertices each LOD draws, summed over LODs. The raw VVD count is not
/// comparable: old studiomdl builds left unreferenced vertices (12 of 354
/// in `props_c17/lampfixture01a`) and kept separate LOD copies of
/// vertices a current build shares (`eli`: same count per LOD, 7501 vs
/// 6851 over all LODs).
pub fn referenced(m: &SubModel) -> usize {
    if m.lods.is_empty() {
        return m.vertices.len();
    }
    let per_lod = |l: &Lod| {
        let tris = l.meshes.iter().flat_map(|t| &t.triangles);
        tris.flatten().collect::<HashSet<_>>().len()
    };
    m.lods.iter().map(per_lod).sum()
}

pub fn parts(ir: &ModelIr) -> Vec<(String, usize)> {
    let part = |b: &prybar_mdl::ir::BodyPart| (b.name.to_ascii_lowercase(), b.models.len());
    ir.body_parts.iter().map(part).collect()
}

pub fn lod_triangles(ir: &ModelIr) -> Vec<usize> {
    let mut out = Vec::new();
    for model in ir.body_parts.iter().flat_map(|b| &b.models) {
        for (i, lod) in model.lods.iter().enumerate() {
            if out.len() <= i {
                out.push(0);
            }
            out[i] += lod.meshes.iter().map(|m| m.triangles.len()).sum::<usize>();
        }
    }
    out
}
