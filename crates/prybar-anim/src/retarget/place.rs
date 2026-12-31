use glam::{DQuat, DVec3};

use super::legs::{bend, low, Track};
use super::work::Work;
use crate::math::{around, axis_angle, Rigid};

/// The model in frame `f`: `turns` for the bones that have one, the others
/// at rest on the bone above.
pub fn place(w: &Work, mut turns: Vec<Option<DQuat>>, track: &Track, f: usize) -> Vec<Rigid> {
    let mut world = w.ours.pose.clone();
    let pelvis = w.body.pelvis.unwrap_or_default();
    let turn = turns[pelvis].unwrap_or(world[pelvis].rot);
    let mut hips = Rigid {
        pos: track.hips[f] - turn * w.hips,
        rot: turn,
    };
    hips.pos.z -= low(w, hips, [track.feet[0][f], track.feet[1][f]]);
    // What is above the pelvis goes along, for it may carry the spine.
    for i in (0..world.len()).filter(|&i| w.fixed[i]) {
        world[i] = hips.then(w.ours.pose[pelvis].sees(w.ours.pose[i]));
    }
    down(w, &turns, &mut world);
    let front = turn * w.ours.pose[pelvis].rot.conjugate() * w.ours.left.cross(w.ours.up);
    for (l, path) in w.body.legs.iter().zip(&track.feet) {
        let Some([a, b, c]) = l.joints else { continue };
        let now = [world[a].rot, world[b].rot];
        let bent = bend([a, b, c].map(|i| world[i].pos), now, path[f], front);
        (turns[a], turns[b]) = (Some(bent[0]), Some(bent[1]));
    }
    down(w, &turns, &mut world);
    shared(w, &mut world);
    world
}

/// Every bone but the pelvis and what is above it, from the top down.
fn down(w: &Work, turns: &[Option<DQuat>], world: &mut [Rigid]) {
    for i in 0..world.len() {
        if let Some(p) = w.parents[i].filter(|_| !w.fixed[i]) {
            world[i] = world[p].then(w.ours.pose[p].sees(w.ours.pose[i]));
            world[i].rot = turns[i].unwrap_or(world[i].rot);
        }
    }
}

/// Bones that share the turn of a hand or a foot, and what hangs on them.
fn shared(w: &Work, world: &mut [Rigid]) {
    let rest = &w.ours.pose;
    let mut moved = vec![false; world.len()];
    // A joint may move one of them itself.
    for r in w.rides.iter().filter(|r| w.from[r.bone].is_none()) {
        let [on, last, end] = r.bones;
        let line: DVec3 = world[end].pos - world[last].pos;
        let own = world[last].rot * rest[last].sees(rest[end]).rot;
        let more = (world[end].rot * own.conjugate()).normalize();
        let turn = match r.share {
            0.0 => DQuat::IDENTITY,
            k => axis_angle(line, around(more, line.normalize_or_zero()) * k),
        };
        let at = world[on].then(rest[on].sees(rest[r.bone]));
        world[r.bone] = Rigid {
            pos: world[on].pos + turn * (at.pos - world[on].pos),
            rot: (turn * at.rot).normalize(),
        };
        moved[r.bone] = true;
    }
    for i in 0..world.len() {
        if let Some(p) = w.parents[i].filter(|&p| moved[p] && !moved[i] && w.from[i].is_none()) {
            world[i] = world[p].then(rest[p].sees(rest[i]));
            moved[i] = true;
        }
    }
}
