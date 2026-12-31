use glam::{DMat3, DQuat, DVec3};

use super::body::{Body, Limb};

type Axes = [[f64; 3]; 2];

/// The first two axes of a joint: of the neck, the head, and on the left the
/// clavicle, the hand and the foot. The rest is square.
const NECK: Axes = [[0.0, 0.96, 0.29], [0.0, -0.29, 0.96]];
const HEAD: Axes = [[0.0, 0.99, -0.12], [0.0, 0.12, 0.99]];
const CLAVICLE: Axes = [[0.94, 0.0, -0.35], [0.35, 0.0, 0.94]];
const ARM: Axes = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
const HAND: Axes = [[1.0, 0.0, 0.0], [0.0, -0.17, 0.99]];
const LEG: Axes = [[0.0, -1.0, 0.0], [0.0, 0.0, -1.0]];
const FOOT: Axes = [[0.0, -0.36, 0.93], [0.0, -0.93, -0.36]];
const SPINE: Axes = [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// How the joints of a T-pose are turned when the first axis of each runs
/// along its bone. X is left, y up and z forward. Kimodo and the BONES-SEED
/// files do so; with no turns at all everything lies in one line.
pub fn along_bones(body: &Body) -> Vec<(usize, DQuat)> {
    let mut all: Vec<(usize, Axes)> = Vec::new();
    all.extend(body.pelvis.iter().chain(&body.spine).map(|&j| (j, SPINE)));
    all.extend(body.neck.iter().map(|&j| (j, NECK)));
    all.extend(body.head.map(|j| (j, HEAD)));
    for (side, l) in body.arms.iter().enumerate() {
        // The first axis of the right arm is the same, not one away from
        // the body.
        let own = |a: Axes| if side == 0 { a } else { mirrored(a) };
        limb(&mut all, l, [CLAVICLE, ARM, HAND].map(own));
    }
    for (side, l) in body.legs.iter().enumerate() {
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let own = |a: Axes| a.map(|v| v.map(|c| c * sign));
        limb(&mut all, l, [LEG, LEG, FOOT].map(own));
    }
    all.into_iter().map(|(j, axes)| (j, turn(axes))).collect()
}

/// What comes before the long bones, those, and the end.
fn limb(all: &mut Vec<(usize, Axes)>, l: &Limb, [before, long, end]: [Axes; 3]) {
    all.extend(l.before.map(|j| (j, before)));
    if let Some([a, b, c]) = l.joints {
        all.extend([(a, long), (b, long), (c, end)]);
    }
    all.extend(l.toe.map(|j| (j, end)));
}

fn mirrored([[x, _, z], [a, b, c]]: Axes) -> Axes {
    [[x, 0.0, -z], [a, -b, -c]]
}

fn turn([x, y]: Axes) -> DQuat {
    let x = DVec3::from(x).normalize();
    let z = x.cross(DVec3::from(y)).normalize();
    DQuat::from_mat3(&DMat3::from_cols(x, z.cross(x), z)).normalize()
}
