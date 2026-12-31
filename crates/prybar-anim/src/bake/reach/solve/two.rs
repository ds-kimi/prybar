use glam::DVec3;

use crate::math::across;

/// Under this sine a limb is as good as straight, and its small bend tells
/// little about where the elbow goes.
const STRAIGHT: f64 = 0.2;

/// Two bones from the origin toward `line`, which `own` already points
/// along. The elbow stays on the side it is on; `hinge`, as long as it
/// counts, says which when the limb is straight.
pub fn two(own: Vec<DVec3>, line: DVec3, hinge: DVec3) -> Vec<DVec3> {
    let (a, b) = (own[1].length(), own[1].distance(own[2]));
    let along = line.try_normalize().or(own[2].try_normalize());
    let along = along.unwrap_or(DVec3::X);
    let far = line.length().clamp((a - b).abs(), a + b).max(1e-9);
    let square = |v: DVec3| v - along * v.dot(along);
    let side = square(own[1]) / a.max(1e-9);
    let unsure = (1.0 - side.length() / STRAIGHT).max(0.0) * STRAIGHT;
    let usual = square(along.cross(hinge));
    let side = (side + usual * unsure)
        .try_normalize()
        .unwrap_or_else(|| across(along));
    let on = (a * a + far * far - b * b) / (2.0 * far);
    let on = on.clamp(-a, a);
    let off = (a * a - on * on).max(0.0).sqrt();
    vec![DVec3::ZERO, along * on + side * off, along * far]
}
