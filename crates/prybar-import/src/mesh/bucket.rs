use prybar_mdl::ir::{Lod, LodMesh, Mesh, SubModel};

use super::weld::Welder;
use crate::flex::flexes;
use crate::limits::MAX_VERTICES;

/// One skin slot of a choice, across its LODs.
pub struct Bucket {
    pub slot: usize,
    pub vertices: Welder,
    /// Triangles per LOD.
    pub lods: Vec<Vec<[u32; 3]>>,
}

impl Bucket {
    /// For a mesh that is not drawn: no slot, no LOD, and vertices as the
    /// file joins them, which tells hulls apart where they touch.
    pub fn plain() -> Self {
        Bucket {
            slot: usize::MAX,
            vertices: Welder {
                apart: true,
                ..Welder::default()
            },
            lods: Vec::new(),
        }
    }
}

/// The bucket of `slot`, added on first use.
pub fn of(buckets: &mut Vec<Bucket>, slot: usize, levels: usize) -> &mut Bucket {
    let known = buckets.iter().position(|b| b.slot == slot);
    let at = known.unwrap_or_else(|| {
        buckets.push(Bucket {
            slot,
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
    let lod = |&switch_point| Lod {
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
        let place = (bucket.slot, base, id);
        model.meshes.push(mesh(place, &bucket.vertices)?);
        model.vertices.extend(bucket.vertices.vertices);
    }
    model.vertex_count = i32::try_from(model.vertices.len()).ok()?;
    (model.vertices.len() <= MAX_VERTICES).then_some(model)
}

/// Mesh `id` of a choice, whose vertices start at `base`.
fn mesh((slot, base, id): (usize, u32, usize), from: &Welder) -> Option<Mesh> {
    let flexes = flexes(&from.moves);
    Some(Mesh {
        material: i32::try_from(slot).ok()?,
        vertex_count: i32::try_from(from.vertices.len()).ok()?,
        vertex_offset: i32::try_from(base).ok()?,
        id: i32::try_from(id).ok()?,
        flex_count: i32::try_from(flexes.len()).ok()?,
        flexes,
        ..Mesh::default()
    })
}
