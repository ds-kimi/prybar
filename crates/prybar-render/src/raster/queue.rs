use glam::Vec3;
use prybar_scene::material::Alpha;
use prybar_scene::mesh::{Part, Scene};

use super::project::{cut, project};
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
            let blend = s.alpha == Alpha::Blend && s.texture.is_some();
            for tri in seen((cam, side), mesh.vertices, &corners, tri) {
                if !blend {
                    solid.push((tri, s));
                    continue;
                }
                let far = tri.map(|k| if cam.exact { k.z } else { 1.0 / k.iw });
                late.push((far[0] + far[1] + far[2], (tri, s)));
            }
        }
    }
    late.sort_by(|x, y| y.0.total_cmp(&x.0));
    let first_late = solid.len();
    solid.extend(late.into_iter().map(|(_, job)| job));
    (solid, first_late)
}

/// What there is to see of a triangle: all of it, unless it goes past the eye.
fn seen(
    (cam, side): (&Camera, u32),
    vertices: &[f32],
    corners: &[Option<Corner>],
    tri: [u32; 3],
) -> Vec<[Corner; 3]> {
    match tri.map(|i| corners.get(i as usize).copied().flatten()) {
        [Some(a), Some(b), Some(c)] => vec![[a, b, c]],
        _ => cut(cam, vertices, tri, side),
    }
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
