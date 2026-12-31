// limits: allow fns -- one limb put in place, in steps
use glam::{DQuat, DVec3};

use super::Limb;
use crate::math::{arc, around, axis_angle, Rigid};

/// Puts the bones of a limb where its joints went, `whole` being the
/// turn of all of it, and the end as `end` says.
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
    let long = (own[last - 1], own[last]);
    let mut on = 0;
    for &m in &limb.members {
        if let Some(j) = limb.joints.iter().position(|&j| j == m) {
            on = j;
        }
        let shares = limb.twists.contains(&m);
        let near = shares.then(|| carrier(own, world[m].pos));
        let on = near.unwrap_or(on);
        let share = if shares && on == last - 1 { more } else { 0.0 };
        let share = axis_angle(line, share * part(long, world[m].pos));
        let turn = share * turns[on.min(last - 1)];
        let pos = at[on] + turn * (world[m].pos - own[on]);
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

/// The long bone something is on, whatever its parent is: bones that share
/// the turn of a forearm often hang on the upper arm. The last one at a
/// joint between two.
fn carrier(own: &[DVec3], pos: DVec3) -> usize {
    let off = |i: usize| {
        let (from, to) = (own[i], own[i + 1]);
        pos.distance(from.lerp(to, part((from, to), pos)))
    };
    let near = |a: usize, b: usize| if off(b) <= off(a) + 1e-3 { b } else { a };
    (0..own.len() - 1).reduce(near).unwrap_or(0)
}

/// How far along a long bone, 0 to 1.
fn part((from, to): (DVec3, DVec3), pos: DVec3) -> f64 {
    let line = to - from;
    let far = (pos - from).dot(line) / line.length_squared().max(1e-12);
    far.clamp(0.0, 1.0)
}
