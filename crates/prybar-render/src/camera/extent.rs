use glam::Vec3;
use prybar_scene::mesh::STRIDE;

use super::fit::{FOV_Y, MARGIN};
use super::Shot;

/// Adds to `out` the vertices that decide how [`super::fit`] frames
/// `vertices` from any of `shots`, so many poses of a large model can be
/// framed together without keeping them all.
pub fn extent(vertices: &[f32], shots: &[Shot], out: &mut Vec<f32>) {
    let mut dirs = vec![Vec3::X, Vec3::Y, Vec3::Z];
    dirs.extend(dirs.clone().iter().map(|d| -*d));
    shots.iter().for_each(|s| dirs.extend(deciding(s)));
    let mut best = vec![(f32::MIN, None); dirs.len()];
    for v in vertices.as_chunks::<STRIDE>().0 {
        let p = Vec3::from_slice(&v[..3]);
        // As `fit` and the bounds leave them out.
        if !p.is_finite() || p.abs().max_element() >= 1e7 {
            continue;
        }
        for (d, b) in dirs.iter().zip(&mut best) {
            let far = d.dot(p);
            if far > b.0 {
                *b = (far, Some(v));
            }
        }
    }
    let found = best.iter().filter_map(|b| b.1);
    found.for_each(|v| out.extend(v));
}

/// Every maximum `fit` takes is one along a direction: the sides, near
/// and far, and the four edges of the picture in perspective.
fn deciding(shot: &Shot) -> [Vec3; 10] {
    let [back, right, up] = shot.axes();
    let (r, u) = (right / slope(), up / slope());
    [
        back,
        -back,
        right,
        -right,
        up,
        -up,
        back + r,
        back - r,
        back + u,
        back - u,
    ]
}

/// How fast the picture widens with the distance, up to its margin.
pub fn slope() -> f32 {
    (FOV_Y * 0.5).tan() * MARGIN
}
