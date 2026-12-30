use glam::{DVec2, Vec3};

use super::solve::solve;

/// Fewer corners lie on some circle by chance too often.
const MIN_CORNERS: usize = 6;
/// Share of the radius a corner may be off the circle.
const MAX_ERROR: f64 = 0.08;
/// The same for how far one may be out of the plane.
const MAX_BUMP: f64 = 0.15;
/// Steepest lean, as a slope: 60 degrees.
const MAX_SLOPE: f64 = 1.74;

pub struct Circle {
    pub center: Vec3,
    pub radius: f32,
    pub error: f32,
    pub corners: usize,
    /// Degrees its plane leans away from facing `dir`.
    pub tilt: f32,
}

/// The circle through corners seen along `dir`, which may lie in a
/// plane at a slant to it: least squares (Kasa),
/// so an uneven spacing does not pull the center to one side. `None`
/// when they are not on one, or only on a part of it.
pub fn circle(points: &[Vec3], dir: Vec3) -> Option<Circle> {
    if points.len() < MIN_CORNERS {
        return None;
    }
    let (u, v) = dir.any_orthonormal_pair();
    let mid = points.iter().sum::<Vec3>() / points.len() as f32;
    let flat = points.iter().map(|p| *p - mid);
    let flat: Vec<DVec2> = flat
        .map(|q| DVec2::new(q.dot(u).into(), q.dot(v).into()))
        .collect();
    let pull = flat.iter().map(|p| *p * p.length_squared() * 0.5).sum();
    let c = solve(&flat, pull)?;
    let radius = flat.iter().map(|p| p.distance(c)).sum::<f64>() / flat.len() as f64;
    let off = flat.iter().map(|p| (p.distance(c) - radius).abs());
    let error = off.fold(0.0, f64::max);
    let slope = lean(
        &flat,
        points.iter().map(|p| f64::from((*p - mid).dot(dir))),
        radius,
    )?;
    let ok = radius.is_finite() && error <= radius * MAX_ERROR && around(&flat, c);
    ok.then(|| Circle {
        center: mid + u * c.x as f32 + v * c.y as f32 + dir * slope.dot(c) as f32,
        radius: radius as f32,
        error: error as f32,
        corners: points.len(),
        tilt: slope.length().atan().to_degrees() as f32,
    })
}

/// No gap between neighbours wider than a quarter turn and a bit.
fn around(flat: &[DVec2], c: DVec2) -> bool {
    let mut turns: Vec<f64> = flat.iter().map(|p| (*p - c).to_angle()).collect();
    turns.sort_by(f64::total_cmp);
    let wrap = turns.first().map(|a| a + std::f64::consts::TAU);
    let next = turns.iter().skip(1).copied().chain(wrap);
    turns.iter().zip(next).all(|(a, b)| b - a <= 1.75)
}

/// How much `high` rises along each direction of `flat`: the plane
/// through the corners. `None` when they are not in one.
fn lean(flat: &[DVec2], high: impl Iterator<Item = f64> + Clone, radius: f64) -> Option<DVec2> {
    let rise = flat.iter().zip(high.clone()).map(|(p, h)| *p * h).sum();
    let slope = solve(flat, rise)?;
    let bump = flat
        .iter()
        .zip(high)
        .map(|(p, h)| (h - slope.dot(*p)).abs());
    let flat = bump.fold(0.0, f64::max) <= radius * MAX_BUMP;
    (flat && slope.length() <= MAX_SLOPE).then_some(slope)
}
