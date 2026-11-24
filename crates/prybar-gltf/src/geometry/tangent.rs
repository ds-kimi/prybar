//! TANGENT for normal-mapped primitives: glTF viewers would otherwise
//! make their own, and each makes a different one.

use glam::{Vec2, Vec3};

/// One unit tangent per vertex (xyz, w = bitangent sign), accumulated
/// from the UV gradients of the triangles using it. `lods` are index
/// lists, LOD 0 first: a later LOD only adds to vertices no earlier one
/// reached, so LOD 0's tangents do not change with the LODs exported.
/// `pos` and `nrm` are 3 floats per vertex, `uv` 2, `nrm` unit length.
pub fn all(pos: &[f32], nrm: &[f32], uv: &[f32], lods: &[Vec<u32>]) -> Vec<f32> {
    let n = nrm.len() / 3;
    let mut acc = vec![(Vec3::ZERO, Vec3::ZERO); n];
    let mut reached = vec![false; n];
    for tris in lods {
        accumulate((&mut acc, &mut reached), (pos, uv), tris);
    }
    let at = |i: usize| Vec3::new(nrm[i * 3], nrm[i * 3 + 1], nrm[i * 3 + 2]);
    acc.iter()
        .enumerate()
        .flat_map(|(i, &(t, b))| finish(at(i), t, b))
        .collect()
}

/// Adds each triangle's gradient to its vertices no earlier index list
/// reached (even with a zero gradient), then marks them reached.
fn accumulate(
    (acc, reached): (&mut [(Vec3, Vec3)], &mut [bool]),
    (pos, uv): (&[f32], &[f32]),
    tris: &[u32],
) {
    let open: Vec<bool> = reached.iter().map(|r| !r).collect();
    for tri in tris.as_chunks::<3>().0 {
        let ids = tri.map(|i| i as usize);
        if ids.iter().any(|&i| i >= acc.len()) {
            continue;
        }
        let (t, b) = gradient(pos, uv, ids);
        for i in ids.into_iter().filter(|&i| open[i]) {
            acc[i].0 += t;
            acc[i].1 += b;
            reached[i] = true;
        }
    }
}

/// The triangle's position change per unit of U (tangent) and of V
/// (bitangent). Zero for a triangle with no UV area.
fn gradient(pos: &[f32], uv: &[f32], [a, b, c]: [usize; 3]) -> (Vec3, Vec3) {
    let p = |i: usize| Vec3::new(pos[i * 3], pos[i * 3 + 1], pos[i * 3 + 2]);
    let t = |i: usize| Vec2::new(uv[i * 2], uv[i * 2 + 1]);
    let (e1, e2) = (p(b) - p(a), p(c) - p(a));
    let (d1, d2) = (t(b) - t(a), t(c) - t(a));
    let det = d1.perp_dot(d2);
    if !det.is_normal() {
        return (Vec3::ZERO, Vec3::ZERO);
    }
    let r = 1.0 / det;
    let tan = (e1 * d2.y - e2 * d1.y) * r;
    let bit = (e2 * d1.x - e1 * d2.x) * r;
    let ok = |v: Vec3| if v.is_finite() { v } else { Vec3::ZERO };
    (ok(tan), ok(bit))
}

/// Gram-Schmidt against the normal; a vertex without a usable tangent
/// gets any direction perpendicular to its normal, as glTF requires unit
/// length everywhere. glTF's bitangent, `cross(n, t) * w`, points up the
/// image (toward smaller v, OpenGL green), while `b` follows growing v,
/// so `w` is the sign that turns `cross(n, t)` against `b`.
fn finish(n: Vec3, t: Vec3, b: Vec3) -> [f32; 4] {
    let t = (t - n * n.dot(t))
        .try_normalize()
        .unwrap_or_else(|| n.any_orthonormal_vector());
    let w = if n.cross(t).dot(b) > 0.0 { -1.0 } else { 1.0 };
    [t.x, t.y, t.z, w]
}
