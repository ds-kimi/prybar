use glam::{Vec3, Vec4};
use prybar_scene::mesh::STRIDE;

use super::queue::Corner;
use crate::camera::Camera;

/// A vertex before it is divided by its distance.
#[derive(Clone, Copy)]
struct Ahead {
    c: Vec4,
    uv: [f32; 2],
    n: Vec3,
}

/// Every vertex in pixel space; `None` behind the camera or broken.
pub fn project(cam: &Camera, vertices: &[f32], side: u32) -> Vec<Option<Corner>> {
    let each = vertices.as_chunks::<STRIDE>().0.iter();
    each.map(|v| corner(ahead(cam, v)?, side)).collect()
}

/// What is left of a triangle with a corner behind the camera: a sleeve goes
/// past the eye, and its front part is seen.
pub fn cut(cam: &Camera, vertices: &[f32], tri: [u32; 3], side: u32) -> Vec<[Corner; 3]> {
    let all = vertices.as_chunks::<STRIDE>().0;
    let found = tri.map(|i| all.get(i as usize).and_then(|v| ahead(cam, v)));
    let [Some(a), Some(b), Some(c)] = found else {
        return Vec::new();
    };
    let mut left = Vec::with_capacity(4);
    for (a, b) in [(a, b), (b, c), (c, a)] {
        if a.c.z >= 0.0 {
            left.push(a);
        }
        // Depth 0 is where a picture starts.
        if (a.c.z >= 0.0) != (b.c.z >= 0.0) {
            let k = a.c.z / (a.c.z - b.c.z);
            let uv = [0, 1].map(|i| a.uv[i] + (b.uv[i] - a.uv[i]) * k);
            let (c, n) = (a.c.lerp(b.c, k), a.n.lerp(b.n, k));
            left.push(Ahead { c, uv, n });
        }
    }
    let left: Option<Vec<Corner>> = left.into_iter().map(|p| corner(p, side)).collect();
    let left = left.unwrap_or_default();
    let fan = |w: &[Corner]| [left[0], w[0], w[1]];
    left.get(1..)
        .map_or_else(Vec::new, |rest| rest.windows(2).map(fan).collect())
}

/// `None` for what the camera ignored when framing (see `camera::fit`): one
/// such vertex would streak its triangles across the picture.
fn ahead(cam: &Camera, v: &[f32; STRIDE]) -> Option<Ahead> {
    if !v[..3].iter().all(|p| p.is_finite() && p.abs() < 1e7) {
        return None;
    }
    let c = cam.view_proj * Vec4::new(v[0], v[1], v[2], 1.0);
    let n = Vec3::new(v[3], v[4], v[5]);
    c.is_finite().then_some(Ahead {
        c,
        uv: [v[6], v[7]],
        n: if n.is_finite() { n } else { Vec3::ZERO },
    })
}

fn corner(p: Ahead, side: u32) -> Option<Corner> {
    let (c, s) = (p.c, side as f32);
    if c.w <= 1e-6 {
        return None;
    }
    let iw = 1.0 / c.w;
    let (x, y, z) = (
        (c.x * iw * 0.5 + 0.5) * s,
        (0.5 - c.y * iw * 0.5) * s,
        c.z * iw,
    );
    let (uv, n) = (p.uv, p.n);
    let fine = [x, y, z].iter().all(|f| f.is_finite());
    fine.then_some(Corner { x, y, z, iw, uv, n })
}
