use glam::{Mat4, Vec3};
use prybar_scene::mesh::{Bounds, STRIDE};

/// Vertical field of view: narrow enough that models keep their
/// proportions, wide enough to still read as a perspective.
const FOV_Y: f32 = 30.0 * std::f32::consts::PI / 180.0;
/// Share of the half-frame the farthest-out vertex may reach.
const MARGIN: f32 = 0.92;

/// One view: the projection and the directions shading needs.
#[derive(Debug, Clone, Copy)]
pub struct Camera {
    pub view_proj: Mat4,
    /// Unit vector toward the key light.
    pub light: Vec3,
    /// Unit vector from the model toward the camera.
    pub toward_eye: Vec3,
}

/// Unit vectors (toward the eye, right, up) of a camera at `yaw` and
/// `pitch` degrees. Yaw 0 sits on -X, where HL2 characters face; the
/// viewport's orbit uses the same turn, offset by half a circle.
fn axes(yaw: f32, pitch: f32) -> (Vec3, Vec3, Vec3) {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.clamp(-89.0, 89.0).to_radians().sin_cos();
    let back = Vec3::new(-cy * cp, -sy * cp, sp);
    let right = Vec3::Z.cross(back).normalize();
    (back, right, back.cross(right))
}

/// Frames every finite vertex of `vertices` (scene layout) for a square
/// image; `None` when there is none. The camera backs off until each
/// vertex fits inside the margin, so long thin models fill the frame
/// instead of floating in their bounding sphere.
pub fn fit(vertices: &[f32], yaw: f32, pitch: f32) -> Option<Camera> {
    let (back, right, up) = axes(yaw, pitch);
    let center = Vec3::from(Bounds::of(vertices).center());
    let slope = (FOV_Y * 0.5).tan() * MARGIN;
    let (mut dist, mut near_z, mut far_z) = (f32::MIN, f32::MIN, f32::MAX);
    for v in vertices.as_chunks::<STRIDE>().0 {
        let p = Vec3::from_slice(&v[..3]);
        if !p.is_finite() || p.abs().max_element() >= 1e7 {
            continue;
        }
        let q = p - center;
        let (x, y, z) = (q.dot(right), q.dot(up), q.dot(back));
        dist = dist.max(z + x.abs().max(y.abs()) / slope);
        (near_z, far_z) = (near_z.max(z), far_z.min(z));
    }
    if near_z < far_z {
        return None;
    }
    let depth = (near_z - far_z).max(1e-3);
    let dist = dist.max(near_z + depth * 0.05).max(depth * 0.05);
    let near = ((dist - near_z) * 0.5).max(dist * 1e-4);
    let far = dist - far_z + depth * 0.05;
    let view = Mat4::look_at_rh(center + back * dist, center, Vec3::Z);
    let light = (right * -0.45 + up * 0.6 + back * 0.65).normalize();
    Some(Camera {
        view_proj: Mat4::perspective_rh(FOV_Y, 1.0, near, far) * view,
        light,
        toward_eye: back,
    })
}
