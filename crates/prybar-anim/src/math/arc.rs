use glam::{DQuat, DVec3};

/// The shortest turn from one direction to another.
pub fn arc(from: DVec3, to: DVec3) -> DQuat {
    let (a, b) = (from.normalize_or_zero(), to.normalize_or_zero());
    if a == DVec3::ZERO || b == DVec3::ZERO {
        return DQuat::IDENTITY;
    }
    let (w, v) = (1.0 + a.dot(b), a.cross(b));
    if w < 1e-9 {
        let v = across(a);
        return DQuat::from_xyzw(v.x, v.y, v.z, 0.0);
    }
    DQuat::from_xyzw(v.x, v.y, v.z, w).normalize()
}

/// Some direction square to `v`, always the same one.
pub fn across(v: DVec3) -> DVec3 {
    let a = v.abs();
    let other = if a.x <= a.y && a.x <= a.z {
        DVec3::X
    } else if a.y <= a.z {
        DVec3::Y
    } else {
        DVec3::Z
    };
    v.cross(other).try_normalize().unwrap_or(DVec3::X)
}

/// The part of a turn that goes around `axis`, in degrees from -180 to 180.
pub fn around(q: DQuat, axis: DVec3) -> f64 {
    let q = if q.w < 0.0 { -q } else { q };
    2.0 * libm::atan2(q.xyz().dot(axis), q.w).to_degrees()
}

/// From one direction to another, in degrees from 0 to 180.
pub fn between(a: DVec3, b: DVec3) -> f64 {
    libm::atan2(a.cross(b).length(), a.dot(b)).to_degrees()
}
