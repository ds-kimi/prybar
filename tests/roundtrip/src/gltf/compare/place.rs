use super::{BONE_MOVE, TURN};
use crate::gltf::read::Joint;
use glam::DMat4;

pub fn attachment((name, a): &(String, DMat4), (_, b): &(String, DMat4)) -> Option<String> {
    let (moved, angle) = apart(a, b);
    let ok = moved < BONE_MOVE && angle < TURN;
    (!ok).then(|| format!("{name}: moved {moved:.5}, turned {angle:.5}"))
}

/// Inches and radians between two placements.
fn apart(a: &DMat4, b: &DMat4) -> (f64, f64) {
    let turned = |m: &DMat4| m.to_scale_rotation_translation().1.normalize();
    let moved = (a.w_axis - b.w_axis).length();
    (moved, turned(a).angle_between(turned(b)))
}

pub fn joint((a, b): (&Joint, &Joint)) -> Option<String> {
    let (moved, angle) = apart(&a.bind, &b.bind);
    let ok = a.parent == b.parent && moved < BONE_MOVE && angle < TURN;
    (!ok).then(|| {
        format!(
            "bone {}: parent {} -> {}, moved {moved:.5}, turned {angle:.5}",
            a.name, a.parent, b.parent
        )
    })
}
