use prybar_mdl::ir::{Lod, LodMesh, Mesh, SubModel};

use super::weld::Welder;
use crate::limits::MAX_VERTICES;

/// One material of a choice, across its LODs.
pub struct Bucket {
    pub material: usize,
    pub vertices: Welder,
    /// Triangles per LOD.
    pub lods: Vec<Vec<[u32; 3]>>,
}

/// The bucket of `material`, added on first use.
pub fn of(buckets: &mut Vec<Bucket>, material: usize, levels: usize) -> &mut Bucket {
    let known = buckets.iter().position(|b| b.material == material);
    let at = known.unwrap_or_else(|| {
        buckets.push(Bucket {
            material,
            vertices: Welder::default(),
            lods: vec![Vec::new(); levels],
        });
        buckets.len() - 1
    });
    &mut buckets[at]
}

/// The buckets as one vertex list, each mesh owning a run of it, as
/// flexes need. `None` when there are too many vertices.
pub fn finish(name: String, buckets: Vec<Bucket>, switches: &[f32]) -> Option<SubModel> {
    let lod = |&switch_point: &f32| Lod {
        switch_point,
        meshes: Vec::new(),
    };
    let mut model = SubModel {
        name,
        lods: switches.iter().map(lod).collect(),
        ..SubModel::default()
    };
    for (id, bucket) in buckets.into_iter().enumerate() {
        let base = model.vertices.len() as u32;
        for (lod, triangles) in model.lods.iter_mut().zip(bucket.lods) {
            let triangles = triangles.iter().map(|t| t.map(|i| base + i)).collect();
            lod.meshes.push(LodMesh { triangles });
        }
        model.meshes.push(Mesh {
            material: i32::try_from(bucket.material).ok()?,
            vertex_count: i32::try_from(bucket.vertices.vertices.len()).ok()?,
            vertex_offset: i32::try_from(base).ok()?,
            id: i32::try_from(id).ok()?,
            ..Mesh::default()
        });
        model.vertices.extend(bucket.vertices.vertices);
    }
    model.vertex_count = i32::try_from(model.vertices.len()).ok()?;
    (model.vertices.len() <= MAX_VERTICES).then_some(model)
}
