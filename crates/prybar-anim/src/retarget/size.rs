use glam::DVec3;

use super::body::{Body, Limb};
use crate::math::Rigid;

/// The middle between the hips.
pub fn hips(pose: &[Rigid], body: &Body) -> DVec3 {
    let hip = |l: &Limb| l.joints.map_or(DVec3::ZERO, |j| pose[j[0]].pos);
    (hip(&body.legs[0]) + hip(&body.legs[1])) / 2.0
}

/// How long the legs are, and how high the lower ankle is.
pub fn legs(pose: &[Rigid], body: &Body) -> (f64, f64) {
    let joints = body.legs.iter().filter_map(|l| l.joints);
    let (mut long, mut low) = (0.0, f64::MAX);
    for [a, b, c] in joints.map(|j| j.map(|i| pose[i].pos)) {
        long += (a.distance(b) + b.distance(c)) / 2.0;
        low = c.z.min(low);
    }
    (long, low)
}
