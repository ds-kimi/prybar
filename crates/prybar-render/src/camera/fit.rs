use glam::{Mat4, Vec3};
use prybar_scene::mesh::{Bounds, STRIDE};

use super::extent::slope;
use super::eye::eye;
use super::{Camera, Shot};
use crate::view::Angle;

/// Vertical field of view: narrow enough that models keep their
/// proportions, wide enough to still read as a perspective.
pub(super) const FOV_Y: f32 = 30.0 * std::f32::consts::PI / 180.0;
/// Share of the half-frame the farthest-out vertex may reach.
pub(super) const MARGIN: f32 = 0.92;
/// The same for exact views, which keep room for the ruler's numbers.
const EXACT_MARGIN: f32 = 0.8;

/// How far the vertices reach from the center, along the view's axes.
struct Reach {
    /// Camera distance that fits every vertex in perspective.
    dist: f32,
    /// Farthest sideways or up.
    half: f32,
    near: f32,
    far: f32,
}

/// Frames every finite vertex of `vertices` (scene layout) for a square
/// image; `None` when there is none. The camera backs off until each
/// vertex fits inside the margin, so long thin models fill the frame
/// instead of floating in their bounding sphere. A focus or span then
/// narrows the lens rather than moving closer, so the camera never ends
/// up inside the model.
pub fn fit(vertices: &[f32], shot: &Shot) -> Option<Camera> {
    let axes = shot.axes();
    let bounds = Bounds::of(vertices);
    let center = shot
        .focus
        .or(shot.middle)
        .unwrap_or(Vec3::from(bounds.center()));
    let r = reach(vertices, center, axes)?;
    if let Angle::Eye(fov) = shot.angle {
        return Some(eye(shot, fov));
    }
    let depth = (r.near - r.far).max(1e-3);
    let dist = r.dist.max(r.near + depth * 0.05).max(depth * 0.05);
    let near = match shot.slice {
        Some(s) => dist - s,
        None => (dist - r.near) * 0.5,
    };
    let near = near.max(dist * 1e-4);
    // Past the near side even when the cut leaves nothing behind it.
    let far = (dist - r.far + depth * 0.05).max(near * 1.001 + 1e-3);
    let exact = shot.angle.exact().is_some();
    let whole = match exact {
        true => (r.half * 2.0 / EXACT_MARGIN).max(1e-3),
        false => 2.0 * dist * (FOV_Y * 0.5).tan(),
    };
    let closer = shot.focus.map(|_| bounds.radius() * 0.5);
    let span = shot.span.or(closer).unwrap_or(whole);
    let proj = lens(exact, (span, whole), (near, far));
    Some(aimed(proj, (center, dist), axes, (exact, span)))
}

fn aimed(
    proj: Mat4,
    (center, dist): (Vec3, f32),
    [back, right, up]: [Vec3; 3],
    (exact, span): (bool, f32),
) -> Camera {
    let sky = if exact { up } else { Vec3::Z };
    Camera {
        view_proj: proj * Mat4::look_at_rh(center + back * dist, center, sky),
        light: (right * -0.45 + up * 0.6 + back * 0.65).normalize(),
        toward_eye: back,
        right,
        up,
        exact,
        center,
        span,
        seen: 1.0,
    }
}

/// `span` units across the picture; `whole` is what the usual field of
/// view would show.
fn lens(exact: bool, (span, whole): (f32, f32), (near, far): (f32, f32)) -> Mat4 {
    if exact {
        let h = span * 0.5;
        return Mat4::orthographic_rh(-h, h, -h, h, near, far);
    }
    let lens = Mat4::perspective_rh(FOV_Y, 1.0, near, far);
    match span == whole {
        true => lens,
        false => Mat4::from_scale(Vec3::new(whole / span, whole / span, 1.0)) * lens,
    }
}

fn reach(vertices: &[f32], center: Vec3, [back, right, up]: [Vec3; 3]) -> Option<Reach> {
    let slope = slope();
    let mut r = Reach {
        dist: f32::MIN,
        half: 0.0,
        near: f32::MIN,
        far: f32::MAX,
    };
    for v in vertices.as_chunks::<STRIDE>().0 {
        let p = Vec3::from_slice(&v[..3]);
        if !p.is_finite() || p.abs().max_element() >= 1e7 {
            continue;
        }
        let q = p - center;
        let (x, y, z) = (q.dot(right), q.dot(up), q.dot(back));
        let side = x.abs().max(y.abs());
        r.dist = r.dist.max(z + side / slope);
        r.half = r.half.max(side);
        (r.near, r.far) = (r.near.max(z), r.far.min(z));
    }
    (r.near >= r.far).then_some(r)
}
