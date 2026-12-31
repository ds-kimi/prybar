use prybar_mdl::ir::SubModel;
use std::collections::HashMap;

use super::drawn;

/// For every vertex one that stands for all it is connected with. Those in
/// the same place count as one: a texture seam has two.
pub fn roots(m: &SubModel) -> Vec<usize> {
    let mut first = HashMap::new();
    let place = |(i, v): (usize, &prybar_mdl::ir::Vertex)| {
        // Adding 0 makes -0 the same place as 0.
        *first
            .entry(v.position.map(|c| (c + 0.0).to_bits()))
            .or_insert(i)
    };
    let mut up: Vec<usize> = m.vertices.iter().enumerate().map(place).collect();
    for [a, b, c] in drawn(m, 0) {
        for other in [b, c] {
            let (x, y) = (root(&mut up, a), root(&mut up, other));
            // The lower one stays, so the order of triangles changes nothing.
            up[x.max(y)] = x.min(y);
        }
    }
    (0..up.len()).map(|i| root(&mut up, i)).collect()
}

fn root(up: &mut [usize], mut i: usize) -> usize {
    while up[i] != i {
        up[i] = up[up[i]];
        i = up[i];
    }
    i
}

/// The mesh that draws each vertex.
pub fn meshes(m: &SubModel) -> Vec<Option<usize>> {
    let mut out = vec![None; m.vertices.len()];
    for lod in &m.lods {
        for (i, g) in lod.meshes.iter().enumerate() {
            for &v in g.triangles.iter().flatten() {
                if let Some(o) = out.get_mut(v as usize) {
                    *o = Some(i);
                }
            }
        }
    }
    out
}
