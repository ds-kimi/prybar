use glam::{DQuat, DVec3};

use super::Limb;
use crate::math::{arc, around, axis_angle, Rigid};

/// Puts the bones of a limb where its joints went, `whole` being the
/// turn of all of it, and the end as `end` says. `own` is where they were.
pub fn follow(
    limb: &Limb,
    world: &mut [Rigid],
    (own, at, whole): (&[DVec3], &[DVec3], DQuat),
    end: DQuat,
) {
    let last = own.len() - 1;
    let turns = turns(own, at, whole);
    let line = at[last] - at[last - 1];
    let more = wrung(turns[last - 1] * world[limb.end()].rot, end, line);
    let joints: Vec<DVec3> = limb.joints.iter().map(|&j| world[j].pos).collect();
    for (&m, &(on, share)) in limb.members.iter().zip(&limb.rides) {
        let turn = axis_angle(line, more * share) * turns[on.min(last - 1)];
        let pos = at[on] + turn * (world[m].pos - joints[on]);
        let rot = (turn * world[m].rot).normalize();
        world[m] = Rigid { pos, rot };
    }
    (world[limb.end()].pos, world[limb.end()].rot) = (at[last], end);
}

/// What the end turns more than the bone before it, around that bone.
fn wrung(was: DQuat, end: DQuat, line: DVec3) -> f64 {
    around(
        (end * was.conjugate()).normalize(),
        line.normalize_or_zero(),
    )
}

/// The turn of each long bone, on top of that of the one before it.
///
/// Starts from `whole`, the turn of the limb as one piece, so an elbow bends
/// around the axis of the bone it always bends around.
fn turns(own: &[DVec3], at: &[DVec3], whole: DQuat) -> Vec<DQuat> {
    let mut out: Vec<DQuat> = Vec::with_capacity(own.len());
    for i in 0..own.len() - 1 {
        let before = out.last().copied().unwrap_or(whole);
        let more = arc(before * (own[i + 1] - own[i]), at[i + 1] - at[i]);
        out.push((more * before).normalize());
    }
    out
}
