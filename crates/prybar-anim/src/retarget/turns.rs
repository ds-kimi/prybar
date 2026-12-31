use glam::{DQuat, DVec3};

use super::pairs::From;
use super::work::Work;
use crate::math::{arc, axis_angle, slerp, Rigid};

/// Turns each bone of an arm or a leg at rest to where the file has it at
/// rest: a T-pose there, arms down here. The rest of the body stands the
/// same in both, however its joints are placed.
pub fn aligned(w: &Work) -> Vec<DQuat> {
    let mut out = vec![DQuat::IDENTITY; w.from.len()];
    let limbs = || w.body.arms.iter().chain(&w.body.legs);
    for i in 0..out.len() {
        let segment = limbs().find_map(|l| {
            let joints = l.joints?;
            let n = joints[..2].iter().position(|&j| j == i)?;
            Some((joints, n))
        });
        if w.body
            .legs
            .iter()
            .any(|l| l.joints.is_some_and(|j| j[2] == i))
        {
            continue;
        }
        // Through bones between them, a lower one goes on from the upper.
        let above = match segment {
            Some((joints, 1)) => out[joints[0]],
            _ => w.parents[i].map_or(DQuat::IDENTITY, |p| out[p]),
        };
        let more = segment.and_then(|(joints, n)| more(w, above, [joints[n], joints[n + 1]]));
        out[i] = more.map_or(above, |m| (m * above).normalize());
    }
    out
}

/// From where the bone between two joints points to where the file has it.
fn more(w: &Work, above: DQuat, ends: [usize; 2]) -> Option<DQuat> {
    let [a, b] = ends.map(|i| w.from[i].map(|f| f.main()));
    let theirs = w.theirs.pose[b?].pos - w.theirs.pose[a?].pos;
    let ours = w.ours.pose[ends[1]].pos - w.ours.pose[ends[0]].pos;
    Some(arc(above * ours, w.to * theirs))
}

/// How each bone is turned in the model when the joints are as in `pose`,
/// `spin` turning the whole motion.
pub fn turned(w: &Work, pose: &[Rigid], spin: DQuat) -> Vec<Option<DQuat>> {
    let away = |j: usize| (pose[j].rot * w.theirs.pose[j].rot.conjugate()).normalize();
    let between = |f: From| match f.k {
        0.0 => away(f.a),
        k => slerp(away(f.a), away(f.b), k),
    };
    let one = |(i, f): (usize, &Option<From>)| {
        let turn = w.to * spin * between((*f)?) * w.to.conjugate();
        Some((turn * w.align[i] * w.ours.pose[i].rot).normalize())
    };
    w.from.iter().enumerate().map(one).collect()
}

/// The turn around the upright that has the body face its front in `pose`.
/// Nothing when it lies.
pub fn facing(w: &Work, pose: &[Rigid]) -> DQuat {
    let (up, front) = (w.theirs.up, w.theirs.left.cross(w.theirs.up));
    let pelvis = w.body.pelvis.and_then(|p| w.from[p]).map(|f| f.main());
    let Some(p) = pelvis else {
        return DQuat::IDENTITY;
    };
    let now = pose[p].rot * w.theirs.pose[p].rot.conjugate() * front;
    let flat: DVec3 = now - up * now.dot(up);
    match flat.length() > 0.5 {
        // Not the shortest turn: from straight behind that may be a roll.
        true => {
            let angle = libm::atan2(flat.cross(front).dot(up), flat.dot(front));
            axis_angle(up, angle.to_degrees())
        }
        false => DQuat::IDENTITY,
    }
}
