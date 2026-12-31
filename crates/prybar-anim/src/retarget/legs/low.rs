use glam::DVec3;

use crate::math::Rigid;
use crate::retarget::work::Work;

/// The most the hips give way, in lengths of the leg.
const MOST: f64 = 0.03;

/// How much lower the pelvis must be for straight legs to get to the feet.
/// Hips that bob a little would lift feet that stand off the ground. A leg
/// far off, as in a kick, stays short.
pub fn low(w: &Work, pelvis: Rigid, feet: [DVec3; 2]) -> f64 {
    let rest = &w.ours.pose;
    let on = rest[w.body.pelvis.unwrap_or_default()];
    let one = |(l, foot): (&crate::retarget::body::Limb, DVec3)| {
        let [a, b, c] = l.joints?;
        let hip = pelvis.then(on.sees(rest[a])).pos;
        let long = rest[a].pos.distance(rest[b].pos) + rest[b].pos.distance(rest[c].pos);
        let flat = (hip - foot).with_z(0.0).length_squared();
        let most = foot.z + (long * long - flat).max(0.0).sqrt();
        Some(hip.z - most)
    };
    let both = w.body.legs.iter().zip(feet).filter_map(one);
    both.fold(0.0, f64::max).min(MOST * w.long)
}
