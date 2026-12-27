use super::coverage::{cover, frag, Edge};
use super::{pixel, Band, Corner};
use crate::camera::Camera;
use crate::surface::Surface;

/// Fills one triangle; `blend` draws over without writing depth.
/// Returns whether any pixel was written.
pub(super) fn fill(t: &mut Band, cam: &Camera, mut c: [Corner; 3], how: (&Surface, bool)) -> bool {
    // Rows first: most triangles are in another band.
    let rows = t.color.len() / t.side.max(1);
    let Some((y0, y1)) = span(c.map(|k| k.y), (t.y0, rows)) else {
        return false;
    };
    let area = Edge::new(&c[0], &c[1]).at((c[2].x, c[2].y));
    if !(area.abs() > 1e-12 && area.is_finite()) {
        return false;
    }
    // One winding for every triangle, so the edge tests agree.
    if area < 0.0 {
        c.swap(1, 2);
    }
    let Some(x) = span(c.map(|k| k.x), (0, t.side)) else {
        return false;
    };
    let edges = [(1, 2), (2, 0), (0, 1)].map(|(a, b)| Edge::new(&c[a], &c[b]));
    let mut hit = false;
    for y in y0..=y1 {
        hit |= row(t, cam, (&c, &edges), how, (x, y));
    }
    hit
}

/// Fills columns `x0..=x1` of row `y`. The covered pixels of a row are
/// next to each other, so the first miss after a hit ends it.
fn row(
    t: &mut Band,
    cam: &Camera,
    (c, edges): (&[Corner; 3], &[Edge; 3]),
    how: (&Surface, bool),
    ((x0, x1), y): ((usize, usize), usize),
) -> bool {
    let (mut hit, mut inside) = (false, false);
    for x in x0..=x1 {
        match cover(edges, (x as f32 + 0.5, y as f32 + 0.5)) {
            Some(e) => {
                inside = true;
                hit |= put(t, cam, (c, e), how, (y - t.y0) * t.side + x);
            }
            None if inside => break,
            None => {}
        }
    }
    hit
}

/// Shades and writes covered pixel `i` of the band when the triangle is
/// nearer there than what was drawn.
fn put(
    t: &mut Band,
    cam: &Camera,
    (c, e): (&[Corner; 3], [f32; 3]),
    (s, blend): (&Surface, bool),
    i: usize,
) -> bool {
    let Some(f) = frag(c, e, t.depth[i]) else {
        return false;
    };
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
