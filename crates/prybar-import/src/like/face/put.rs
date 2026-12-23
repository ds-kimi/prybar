use std::collections::{HashMap, HashSet};

use prybar_mdl::ir::{Flex, SubModel, VertexDelta};

/// The vertices that the first `lods` LODs of `model` use: an export may
/// leave the others out, and what only they use.
pub fn drawn(model: &SubModel, lods: usize) -> HashSet<u32> {
    let meshes = model.lods.iter().take(lods).flat_map(|l| &l.meshes);
    let corners = meshes.flat_map(|m| &m.triangles).flatten();
    corners.copied().collect()
}

/// Adds `flex`, of a mesh that starts at vertex `offset`, to the meshes
/// of `own` that hold the same vertices.
pub fn put(own: &mut SubModel, (flex, offset): (&Flex, i32), twins: &[Vec<u32>]) {
    let base = usize::try_from(offset).unwrap_or(0);
    let mut moved: HashMap<u32, &VertexDelta> = HashMap::new();
    for d in &flex.deltas {
        let same = twins.get(base.saturating_add(d.index.into()));
        moved.extend(same.into_iter().flatten().map(|&t| (t, d)));
    }
    for mesh in &mut own.meshes {
        let first = mesh.vertex_offset as u32;
        let mine = moved.iter().filter_map(|(&t, &d)| {
            let index = t
                .checked_sub(first)
                .filter(|&i| i < mesh.vertex_count as u32)?;
            let index = u16::try_from(index).ok()?;
            Some(VertexDelta { index, ..d.clone() })
        });
        let mut deltas: Vec<VertexDelta> = mine.collect();
        if !deltas.is_empty() {
            deltas.sort_by_key(|d| d.index);
            mesh.flexes.push(Flex {
                deltas,
                ..flex.clone()
            });
            mesh.flex_count = mesh.flexes.len() as i32;
        }
    }
}
