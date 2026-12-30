use glam::Vec3;
use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{Scene, STRIDE};

/// One posed triangle.
pub struct Tri<'a> {
    pub p: [Vec3; 3],
    pub material: &'a str,
    /// The bone that moves its first corner most.
    pub bone: &'a str,
}

/// Every drawn triangle with usable positions.
pub struct Soup<'a> {
    pub tris: Vec<Tri<'a>>,
}

impl<'a> Soup<'a> {
    pub fn new(ir: &'a ModelIr, scene: &Scene, vertices: &[f32]) -> Self {
        let v = vertices.as_chunks::<STRIDE>().0;
        let at = |i: u32| {
            let p = Vec3::from_slice(&v.get(i as usize)?[..3]);
            (p.is_finite() && p.abs().max_element() < 1e7).then_some(p)
        };
        let mut tris = Vec::new();
        for part in &scene.parts {
            let material = ir.materials.get(part.material).map_or("", |m| &m.name);
            let from = (part.first as usize).min(scene.indices.len());
            let end = from
                .saturating_add(part.count as usize)
                .min(scene.indices.len());
            for t in scene.indices[from..end].as_chunks::<3>().0 {
                if let [Some(a), Some(b), Some(c)] = t.map(at) {
                    let bone = heaviest(ir, scene, t[0]);
                    tris.push(Tri {
                        p: [a, b, c],
                        material,
                        bone,
                    });
                }
            }
        }
        Self { tris }
    }

    /// Every crossing of the ray, in order, by its distance from `from`
    /// in multiples of `dir`. Two triangles sharing the edge it goes
    /// through both count.
    pub fn ray(&self, from: Vec3, dir: Vec3) -> Vec<(f32, &Tri<'a>)> {
        let hits = self
            .tris
            .iter()
            .filter_map(|t| Some((cross(t, from, dir)?, t)));
        let mut hits: Vec<_> = hits.collect();
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        hits
    }
}

fn heaviest<'a>(ir: &'a ModelIr, scene: &Scene, vertex: u32) -> &'a str {
    let w = scene
        .weights
        .get(vertex as usize)
        .copied()
        .unwrap_or_default();
    let most = w.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));
    let bone = most.and_then(|(b, _)| ir.bones.get(usize::from(b)));
    bone.map_or("", |b| &b.name)
}

/// Moller-Trumbore from both sides, a hair wider than the triangle so a
/// ray through a shared edge cannot slip between two.
fn cross(t: &Tri, from: Vec3, dir: Vec3) -> Option<f32> {
    let [a, b, c] = t.p;
    let (ab, ac) = (b - a, c - a);
    let q = dir.cross(ac);
    let det = ab.dot(q);
    // Relative to the triangle's own size: small ones count as well.
    if det.abs() <= 1e-7 * ab.length() * ac.length() * dir.length() {
        return None;
    }
    let s = from - a;
    let u = s.dot(q) / det;
    let r = s.cross(ab);
    let v = dir.dot(r) / det;
    let inside = u >= -1e-4 && v >= -1e-4 && u + v <= 1.0001;
    let at = ac.dot(r) / det;
    (inside && at.is_finite()).then_some(at)
}
