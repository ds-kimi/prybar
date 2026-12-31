use glam::{DQuat, DVec3};

/// A turn of `deg` degrees around `axis`, counterclockwise when the axis
/// points at the viewer.
pub fn axis_angle(axis: DVec3, deg: f64) -> DQuat {
    let (sin, cos) = libm::sincos(deg.to_radians() / 2.0);
    let axis = axis.normalize_or_zero() * sin;
    DQuat::from_xyzw(axis.x, axis.y, axis.z, cos).normalize()
}

/// How far a turn goes, in degrees from 0 to 180.
pub fn angle(q: DQuat) -> f64 {
    2.0 * libm::atan2(q.xyz().length(), q.w.abs()).to_degrees()
}

/// The axis of a turn (zero for none) and its degrees, 0 to 180.
pub fn turned(q: DQuat) -> (DVec3, f64) {
    let sign = if q.w < 0.0 { -1.0 } else { 1.0 };
    ((q.xyz() * sign).normalize_or_zero(), angle(q))
}

/// `k` of the way from `a` to `b`, the short way. `k` may pass 1.
pub fn slerp(a: DQuat, b: DQuat, k: f64) -> DQuat {
    let (axis, deg) = turned(a.conjugate() * b);
    (a * axis_angle(axis, deg * k)).normalize()
}
