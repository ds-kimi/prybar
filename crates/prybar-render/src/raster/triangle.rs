use super::coverage::{edge, frag};
use super::{pixel, Band, Corner};
use crate::camera::Camera;
use crate::surface::Surface;

/// Fills one triangle; `blend` draws over without writing depth.
/// Returns whether any pixel was written.
pub(super) fn fill(t: &mut Band, cam: &Camera, mut c: [Corner; 3], how: (&Surface, bool)) -> bool {
    let area = edge(&c[0], &c[1], (c[2].x, c[2].y));
    if !(area.abs() > 1e-12 && area.is_finite()) {
        return false;
    }
    // One winding for every triangle, so the edge tests agree.
    if area < 0.0 {
        c.swap(1, 2);
    }
    let rows = t.color.len() / t.side.max(1);
    let x = span(c.map(|k| k.x), (0, t.side));
    let y = span(c.map(|k| k.y), (t.y0, rows));
    let (Some((x0, x1)), Some((y0, y1))) = (x, y) else {
        return false;
    };
    let mut hit = false;
    for y in y0..=y1 {
        for x in x0..=x1 {
            hit |= put(t, cam, &c, how, (x, y));
        }
    }
    hit
}

/// Shades and writes pixel `(x, y)` when the triangle covers it and is
/// nearer than what is there.
fn put(
    t: &mut Band,
    cam: &Camera,
    c: &[Corner; 3],
    (s, blend): (&Surface, bool),
    (x, y): (usize, usize),
) -> bool {
    let Some(f) = frag(c, (x as f32 + 0.5, y as f32 + 0.5)) else {
        return false;
    };
    let i = (y - t.y0) * t.side + x;
    if f.z >= t.depth[i] {
        return false;
    }
    let Some(px) = pixel::shade(cam, s, f.uv, f.n) else {
        return false;
    };
    if blend {
        if px[3] == 0 {
            return false;
        }
        pixel::over(&mut t.color[i], px);
    } else {
        (t.color[i], t.depth[i]) = (px, f.z);
    }
    true
}

/// Pixel rows or columns a triangle's coordinates touch within
/// `first..first + count`.
fn span(v: [f32; 3], (first, count): (usize, usize)) -> Option<(usize, usize)> {
    let lo = v[0].min(v[1]).min(v[2]).floor().max(first as f32);
    let hi = v[0]
        .max(v[1])
        .max(v[2])
        .ceil()
        .min((first + count) as f32 - 1.0);
    (count > 0 && lo <= hi).then_some((lo as usize, hi as usize))
}
