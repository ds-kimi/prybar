use prybar_mdl::ir::{LodMesh, ModelIr, SubModel, Vertex};

use super::same::{near, same_bones};

/// Bones, body parts, choices, LODs, and every triangle corner by corner.
pub fn same(a: &ModelIr, b: &ModelIr) {
    same_bones(a, b);
    assert_eq!(a.body_parts.len(), b.body_parts.len());
    for (p, q) in a.body_parts.iter().zip(&b.body_parts) {
        let names = |m: &[SubModel]| m.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
        assert_eq!((&p.name, p.base), (&q.name, q.base));
        assert_eq!(names(&p.models), names(&q.models));
        for (x, y) in p.models.iter().zip(&q.models) {
            assert_eq!(x.lods.len(), y.lods.len(), "{}", x.name);
            for (lx, ly) in x.lods.iter().zip(&y.lods) {
                assert_eq!(lx.switch_point, ly.switch_point, "{}", x.name);
                assert_eq!(
                    corners(a, x, &lx.meshes).len(),
                    corners(b, y, &ly.meshes).len()
                );
                let pairs = corners(a, x, &lx.meshes).into_iter();
                for (v, w) in pairs.zip(corners(b, y, &ly.meshes)) {
                    corner(v, w);
                }
            }
        }
    }
}

fn corner((ma, a): (&str, &Vertex), (mb, b): (&str, &Vertex)) {
    assert_eq!(ma, mb);
    near("position", &a.position, &b.position);
    near("normal", &a.normal, &b.normal);
    near("uv", &a.uv, &b.uv);
    let real = a.weights.iter().filter(|w| w.1 > 0.0);
    let (bones, weights): (Vec<u8>, Vec<f32>) = real.copied().unzip();
    let (others, shares): (Vec<u8>, Vec<f32>) = b.weights.iter().copied().unzip();
    assert_eq!(bones, others);
    near("weights", &weights, &shares);
}

/// `(material, vertex)` of every triangle corner, in order.
fn corners<'a>(
    ir: &'a ModelIr,
    m: &'a SubModel,
    lods: &'a [LodMesh],
) -> Vec<(&'a str, &'a Vertex)> {
    let meshes = m.meshes.iter().zip(lods);
    let each = meshes.flat_map(|(mesh, lod)| {
        let name = ir.materials[mesh.material as usize].name.as_str();
        let corners = lod.triangles.iter().flatten();
        corners.map(move |&i| (name, &m.vertices[i as usize]))
    });
    each.collect()
}
