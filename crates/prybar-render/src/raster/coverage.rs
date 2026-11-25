use glam::Vec3;

use super::Corner;

/// What one covered pixel interpolates.
pub(super) struct Frag {
    pub z: f32,
    pub uv: [f32; 2],
    pub n: Vec3,
}

/// Barycentric weights at `p` of a triangle wound with positive area,
/// perspective-corrected for the attributes; `None` outside it or the
/// depth range. A pixel exactly on an edge belongs to one side only
/// (the edge pointing down, or left when flat), so two translucent
/// triangles sharing it do not blend twice there.
pub(super) fn frag(c: &[Corner; 3], p: (f32, f32)) -> Option<Frag> {
    let e = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| (edge(&c[a], &c[b], p), &c[a], &c[b]));
    let owns = |a: &Corner, b: &Corner| b.y - a.y > 0.0 || (b.y == a.y && b.x < a.x);
    if !e
        .iter()
        .all(|&(v, a, b)| v > 0.0 || (v == 0.0 && owns(a, b)))
    {
        return None;
    }
    let inv = 1.0 / (e[0].0 + e[1].0 + e[2].0);
    let w = [e[0].0 * inv, e[1].0 * inv, e[2].0 * inv];
    let z = w[0] * c[0].z + w[1] * c[1].z + w[2] * c[2].z;
    if !(0.0..=1.0).contains(&z) {
        return None;
    }
    let iw = w[0] * c[0].iw + w[1] * c[1].iw + w[2] * c[2].iw;
    let k = [0, 1, 2].map(|i| w[i] * c[i].iw / iw);
    let uv = [0, 1].map(|a| k[0] * c[0].uv[a] + k[1] * c[1].uv[a] + k[2] * c[2].uv[a]);
    let n = c[0].n * k[0] + c[1].n * k[1] + c[2].n * k[2];
    Some(Frag { z, uv, n })
}

/// Twice the signed area of (a, b, p). Always computed from the same
/// endpoint so `edge(a, b)` is exactly `-edge(b, a)` and two triangles
/// sharing an edge never both miss or both take a pixel on it.
pub(super) fn edge(a: &Corner, b: &Corner, p: (f32, f32)) -> f32 {
    let swap = a.x > b.x || (a.x == b.x && a.y > b.y);
    let (a, b) = if swap { (b, a) } else { (a, b) };
    let e = (b.x - a.x) * (p.1 - a.y) - (b.y - a.y) * (p.0 - a.x);
    if swap {
        -e
    } else {
        e
    }
}
