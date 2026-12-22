use super::phys_math::face_normal;
use prybar_mdl::ir::Vec3;
use std::collections::HashMap;

/// A piece as shared vertices.
pub struct IndexedPiece {
    pub points: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}

/// The welding of [`super::phys_piece`] for other formats: one vertex per position.
pub fn indexed_piece(tris: &[[Vec3; 3]]) -> IndexedPiece {
    let normals = vertex_normals(tris);
    let mut known = HashMap::new();
    let mut out = IndexedPiece {
        points: Vec::new(),
        normals: Vec::new(),
        triangles: Vec::new(),
    };
    for tri in tris {
        out.triangles.push(tri.map(|p| {
            *known.entry(key(&p)).or_insert_with(|| {
                out.points.push(p);
                let normal = normals.get(&key(&p)).copied();
                out.normals.push(normal.unwrap_or([0.0, 0.0, 1.0]));
                out.points.len() as u32 - 1
            })
        }));
    }
    out
}

/// One normal per position, averaged over the faces that meet there.
pub fn vertex_normals(tris: &[[Vec3; 3]]) -> HashMap<[i64; 3], Vec3> {
    let mut sums: HashMap<[i64; 3], Vec3> = HashMap::new();
    for tri in tris {
        let n = face_normal(tri);
        for p in tri {
            let e = sums.entry(key(p)).or_default();
            *e = [0, 1, 2].map(|c| e[c] + n[c]);
        }
    }
    for n in sums.values_mut() {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        *n = if len > 1e-12 {
            n.map(|c| c / len)
        } else {
            [0.0, 0.0, 1.0]
        };
    }
    sums
}

/// The text output rounds to 6 decimals, so positions equal on disk must
/// share a key.
pub fn key(p: &Vec3) -> [i64; 3] {
    p.map(|c| (f64::from(c) * 1e6).round() as i64)
}
