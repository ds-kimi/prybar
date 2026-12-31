use glam::{DQuat, DVec3};

use super::body::Body;
use super::rest::Rest;
use crate::math::arc;

/// Where a bone points on somebody who stands: to the side it is on, up, and
/// to the front. Then which of the three tells that a rest is none to stand
/// in, and from where to where it is fine.
type Usual = ([f64; 3], usize, [f64; 2]);

const NECK: Usual = ([0.0, 0.87, 0.49], 1, [0.7, 1.0]);
const CLAVICLE: Usual = ([0.92, 0.34, -0.14], 0, [0.5, 1.0]);
/// The toes are lower than the ankle, however little.
const FOOT: Usual = ([0.29, -0.42, 0.86], 1, [-0.8, -0.09]);

/// A bone, the joints that turn with it and which side it is on. An end
/// takes the turn of what is before it.
type Bone = ([Option<usize>; 2], Usual, Vec<usize>, DVec3);

/// Turns for the joints that no standing body has like that. The files of
/// SprongMotion and others trained on HumanML3D rest with the head in front
/// of the neck, the shoulders under the collar bones and level feet.
pub fn straight(rest: &Rest, body: &Body) -> Vec<(usize, DQuat)> {
    let front = rest.left.cross(rest.up);
    let turn = |(ends, (want, which, fine), all, side): Bone| {
        let [a, b] = [ends[0]?, ends[1]?].map(|j| rest.pose[j].pos);
        let axes = [side, rest.up, front];
        let now = (b - a).normalize_or_zero().dot(axes[which]);
        let want = axes[0] * want[0] + axes[1] * want[1] + axes[2] * want[2];
        let crooked = a.distance(b) > 1e-6 && !(fine[0]..=fine[1] + 1e-6).contains(&now);
        crooked.then(|| all.into_iter().map(move |j| (j, arc(b - a, want))))
    };
    let all = bones(rest, body).into_iter().filter_map(turn);
    all.flatten().collect()
}

fn bones(rest: &Rest, body: &Body) -> Vec<Bone> {
    let neck: Vec<usize> = body.neck.iter().copied().chain(body.head).collect();
    let ends = [body.neck.first().copied(), body.head];
    let mut out = vec![(ends, NECK, neck, rest.left)];
    let sides = [rest.left, -rest.left].into_iter();
    for (side, (arm, leg)) in sides.zip(body.arms.iter().zip(&body.legs)) {
        let ends = [arm.before, arm.joints.map(|j| j[0])];
        out.push((ends, CLAVICLE, arm.before.into_iter().collect(), side));
        let foot = [leg.joints.map(|j| j[2]), leg.toe];
        out.push((foot, FOOT, foot.into_iter().flatten().collect(), side));
    }
    out
}
