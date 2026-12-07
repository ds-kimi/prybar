//! UV templates: the wireframe of the triangles that use a material,
//! drawn at the texture's size, so a painter sees where each texel
//! lands on the model.

use prybar_mdl::ir::{ModelIr, Vertex};
use prybar_vtf::{Image, MAX_SIDE};

/// UVs this far outside the 0-1 tile are broken data, not tiling.
const MAX_UV: f32 = 64.0;
const LINE: [u8; 4] = [255, 255, 255, 255];

/// Every LOD 0 triangle (all body group choices) that draws `material`
/// in some skin family, as white lines on transparent, `w` x `h`.
/// Tiled UVs wrap around the edges as the texture does.
/// Sides are clamped to 1..=8192.
pub fn template(ir: &ModelIr, families: &[Vec<usize>], material: usize, w: u32, h: u32) -> Image {
    let (w, h) = (w.clamp(1, MAX_SIDE), h.clamp(1, MAX_SIDE));
    let mut img = Image {
        width: w,
        height: h,
        rgba: vec![0; w as usize * h as usize * 4],
    };
    for model in ir.body_parts.iter().flat_map(|p| &p.models) {
        let Some(lod) = model.lods.first() else {
            continue;
        };
        for (mi, lm) in lod.meshes.iter().enumerate() {
            let slot = model
                .meshes
                .get(mi)
                .map_or(0, |m| m.material.max(0) as usize);
            if !uses(families, slot, material) {
                continue;
            }
            for t in &lm.triangles {
                triangle(&mut img, &model.vertices, t);
            }
        }
    }
    img
}

fn uses(families: &[Vec<usize>], slot: usize, material: usize) -> bool {
    let draws = |row: &Vec<usize>| row.get(slot).copied().unwrap_or(slot) == material;
    families.iter().any(draws)
}

/// The three edges, moved by whole tiles so the triangle starts in the
/// first one. Indices past the vertex list skip the triangle.
fn triangle(img: &mut Image, verts: &[Vertex], t: &[u32; 3]) {
    let Some(uv) = t
        .iter()
        .map(|&i| verts.get(i as usize).map(|v| v.uv))
        .collect::<Option<Vec<_>>>()
    else {
        return;
    };
    let ok = |c: f32| c.is_finite() && c.abs() <= MAX_UV;
    if !uv.iter().flatten().all(|&c| ok(c)) {
        return;
    }
    let shift = |k: usize| uv.iter().map(|p| p[k]).fold(f32::MAX, f32::min).floor();
    let (su, sv) = (shift(0), shift(1));
    let (w, h) = (img.width as f32, img.height as f32);
    let px = |p: [f32; 2]| [(p[0] - su) * w, (p[1] - sv) * h];
    for k in 0..3 {
        line(img, px(uv[k]), px(uv[(k + 1) % 3]));
    }
}

/// A one-pixel line; pixels past an edge wrap to the other side.
fn line(img: &mut Image, a: [f32; 2], b: [f32; 2]) {
    let (w, h) = (img.width as i64, img.height as i64);
    let steps = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).ceil();
    let steps = (steps as i64).clamp(1, 4 * (w + h));
    for s in 0..=steps {
        let f = s as f32 / steps as f32;
        let x = (a[0] + (b[0] - a[0]) * f).floor() as i64;
        let y = (a[1] + (b[1] - a[1]) * f).floor() as i64;
        let at = (y.rem_euclid(h) * w + x.rem_euclid(w)) as usize * 4;
        if let Some(px) = img.rgba.get_mut(at..at + 4) {
            px.copy_from_slice(&LINE);
        }
    }
}
