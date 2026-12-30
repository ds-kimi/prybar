use glam::{Vec3, Vec4};
use prybar_scene::material::Alpha;
use prybar_scene::mesh::{Part, Scene, STRIDE};

use super::Mesh;
use crate::camera::Camera;
use crate::surface::{Surface, Surfaces};

/// One projected vertex: pixel position, depth 0 (near) to 1 (far),
/// `1 / w` for perspective-correct interpolation, and what is shaded.
#[derive(Debug, Clone, Copy)]
pub struct Corner {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub iw: f32,
    pub uv: [f32; 2],
    pub n: Vec3,
}

pub type Job<'a> = ([Corner; 3], &'a Surface);

/// Times over the picture the triangles' boxes may add up to. Large real
/// models reach about 2; a small file listing the same large triangle a
/// million times would keep every core busy without end.
const MAX_OVERDRAW: f32 = 4096.0;

/// What a material the lookup never saw is drawn with: the checker.
static BLANK: Surface = Surface {
    texture: None,
    alpha: Alpha::Opaque,
};

/// The triangles to fill, in drawing order: cut-out and opaque ones as
/// the parts list them, then translucent ones far to near, as the
/// engine sorts them. The second value is where the translucent start.
pub fn queue<'a>(
    cam: &Camera,
    mesh: Mesh,
    surfaces: &'a Surfaces,
    side: u32,
) -> (Vec<Job<'a>>, usize) {
    let corners = project(cam, mesh.vertices, side);
    let (mut solid, mut late) = (Vec::new(), Vec::new());
    for part in &mesh.scene.parts {
        let s = surfaces.by_material.get(&part.material).unwrap_or(&BLANK);
        for tri in triangles(mesh.scene, part) {
            let found = tri.map(|i| corners.get(i as usize).copied().flatten());
            let [Some(a), Some(b), Some(c)] = found else {
                continue;
            };
            if s.alpha == Alpha::Blend && s.texture.is_some() {
                let far = [a, b, c].map(|k| if cam.exact { k.z } else { 1.0 / k.iw });
                late.push((far[0] + far[1] + far[2], ([a, b, c], s)));
            } else {
                solid.push(([a, b, c], s));
            }
        }
    }
    late.sort_by(|x, y| y.0.total_cmp(&x.0));
    let first_late = solid.len();
    solid.extend(late.into_iter().map(|(_, job)| job));
    (solid, first_late)
}

/// Refuses triangles that would take too long to fill.
pub fn check(jobs: &[Job], side: u32) -> Result<(), String> {
    let size = |v: [f32; 3]| {
        let v = v.map(|c| c.clamp(0.0, side as f32));
        v[0].max(v[1]).max(v[2]) - v[0].min(v[1]).min(v[2]) + 1.0
    };
    let boxes = jobs
        .iter()
        .map(|(c, _)| size(c.map(|k| k.x)) * size(c.map(|k| k.y)));
    let times = boxes.map(f64::from).sum::<f64>() / f64::from(side).powi(2).max(1.0);
    if times > f64::from(MAX_OVERDRAW) {
        return Err(format!(
            "The model's triangles cover the picture {times:.0} times over; at most {MAX_OVERDRAW} are drawn"
        ));
    }
    Ok(())
}

/// The part's index triples, clipped to the index buffer.
fn triangles<'a>(scene: &'a Scene, part: &Part) -> impl Iterator<Item = [u32; 3]> + 'a {
    let first = (part.first as usize).min(scene.indices.len());
    let end = first
        .saturating_add(part.count as usize)
        .min(scene.indices.len());
    scene.indices[first..end].as_chunks::<3>().0.iter().copied()
}

/// Every vertex in pixel space; `None` behind the camera or broken.
fn project(cam: &Camera, vertices: &[f32], side: u32) -> Vec<Option<Corner>> {
    let s = side as f32;
    let each = vertices.as_chunks::<STRIDE>().0.iter();
    each.map(|v| {
        // The camera ignored these when framing (see `camera::fit`); one
        // such vertex would streak its triangles across the picture.
        if !v[..3].iter().all(|p| p.is_finite() && p.abs() < 1e7) {
            return None;
        }
        let c = cam.view_proj * Vec4::new(v[0], v[1], v[2], 1.0);
        if !(c.w > 1e-6 && c.is_finite()) {
            return None;
        }
        let iw = 1.0 / c.w;
        let (x, y, z) = (
            (c.x * iw * 0.5 + 0.5) * s,
            (0.5 - c.y * iw * 0.5) * s,
            c.z * iw,
        );
        let n = Vec3::new(v[3], v[4], v[5]);
        let n = if n.is_finite() { n } else { Vec3::ZERO };
        let uv = [v[6], v[7]];
        [x, y, z]
            .iter()
            .all(|f| f.is_finite())
            .then_some(Corner { x, y, z, iw, uv, n })
    })
    .collect()
}
