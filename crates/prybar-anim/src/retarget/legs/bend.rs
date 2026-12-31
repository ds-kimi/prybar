use glam::{DQuat, DVec3};

use crate::bake::two;
use crate::math::arc;

/// The turns of thigh and calf that bring the ankle to `goal`. `joints` are
/// hip, knee and ankle, `turns` those of the bones as they are now. A knee
/// that is straight bends to the `front`.
pub fn bend(joints: [DVec3; 3], turns: [DQuat; 2], goal: DVec3, front: DVec3) -> [DQuat; 2] {
    let [hip, knee, ankle] = joints;
    let swing = arc(ankle - hip, goal - hip);
    let own = vec![DVec3::ZERO, swing * (knee - hip), swing * (ankle - hip)];
    let along = (goal - hip).normalize_or_zero();
    let at = two(
        own.clone(),
        goal - hip,
        front.cross(along).normalize_or_zero(),
    );
    let upper = arc(own[1], at[1]) * swing;
    let lower = arc(upper * (ankle - knee), at[2] - at[1]) * upper;
    [upper * turns[0], lower * turns[1]].map(DQuat::normalize)
}
