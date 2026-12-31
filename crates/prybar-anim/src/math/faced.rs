use glam::{DQuat, DVec3};

use super::{arc, axis_angle};

/// `rot` turned on until its axes point where they should: the first
/// exactly, by the shortest turn, the second by a turn around the first, as
/// near as that comes.
pub fn faced(rot: DQuat, axes: &[(DVec3, DVec3)]) -> DQuat {
    let Some(&(axis, to)) = axes.first() else {
        return rot;
    };
    let rot = (arc(rot * axis, to) * rot).normalize();
    let Some(&(second, near)) = axes.get(1) else {
        return rot;
    };
    let to = to.normalize_or_zero();
    let flat = |v: DVec3| v - to * v.dot(to);
    let (from, near) = (flat(rot * second), flat(near));
    let deg = libm::atan2(from.cross(near).dot(to), from.dot(near)).to_degrees();
    (axis_angle(to, deg) * rot).normalize()
}
