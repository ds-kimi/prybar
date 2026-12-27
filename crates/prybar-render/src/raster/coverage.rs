use glam::Vec3;

use super::Corner;

/// What one covered pixel interpolates.
pub(super) struct Frag {
    pub z: f32,
    pub uv: [f32; 2],
    pub n: Vec3,
}

/// One side of a triangle, ready to be tested against many pixels.
/// Always computed from the same endpoint so the side seen from `a` to
/// `b` is exactly minus the one from `b` to `a`, and two triangles
/// sharing it never both miss or both take a pixel on it.
#[derive(Clone, Copy)]
pub(super) struct Edge {
    from: (f32, f32),
    step: (f32, f32),
    swap: bool,
    /// A pixel exactly on the edge belongs to one side only (the edge
    /// pointing down, or left when flat), so two translucent triangles
    /// sharing it do not blend twice there.
    owns: bool,
}

impl Edge {
    pub fn new(a: &Corner, b: &Corner) -> Self {
        let owns = b.y - a.y > 0.0 || (b.y == a.y && b.x < a.x);
        let swap = a.x > b.x || (a.x == b.x && a.y > b.y);
        let (a, b) = if swap { (b, a) } else { (a, b) };
        Self {
            from: (a.x, a.y),
            step: (b.x - a.x, b.y - a.y),
            swap,
            owns,
        }
    }

    /// Twice the signed area of the edge and `p`.
    pub fn at(&self, p: (f32, f32)) -> f32 {
        let e = self.step.0 * (p.1 - self.from.1) - self.step.1 * (p.0 - self.from.0);
        if self.swap {
            -e
        } else {
            e
        }
    }
}

/// The areas of `p` against the three edges, each opposite its corner;
/// `None` outside the triangle, wound with positive area.
pub(super) fn cover(edges: &[Edge; 3], p: (f32, f32)) -> Option<[f32; 3]> {
    let mut e = [0.0; 3];
    for (v, edge) in e.iter_mut().zip(edges) {
        *v = edge.at(p);
        if !(*v > 0.0 || (*v == 0.0 && edge.owns)) {
            return None;
        }
    }
    Some(e)
}

/// What a pixel with the areas `e` shows, perspective-corrected; `None`
/// outside the depth range or not nearer than `depth`.
pub(super) fn frag(c: &[Corner; 3], e: [f32; 3], depth: f32) -> Option<Frag> {
    let inv = 1.0 / (e[0] + e[1] + e[2]);
    let w = [e[0] * inv, e[1] * inv, e[2] * inv];
    let z = w[0] * c[0].z + w[1] * c[1].z + w[2] * c[2].z;
    if !(0.0..=1.0).contains(&z) || z >= depth {
        return None;
    }
    let iw = w[0] * c[0].iw + w[1] * c[1].iw + w[2] * c[2].iw;
    let k = [0, 1, 2].map(|i| w[i] * c[i].iw / iw);
    let uv = [0, 1].map(|a| k[0] * c[0].uv[a] + k[1] * c[1].uv[a] + k[2] * c[2].uv[a]);
    let n = c[0].n * k[0] + c[1].n * k[1] + c[2].n * k[2];
    Some(Frag { z, uv, n })
}
