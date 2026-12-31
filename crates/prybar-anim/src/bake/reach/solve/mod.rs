//! Bends a limb so its end is where it is wanted. Lengths never change.

mod many;
mod turn;
mod two;

use glam::DVec3;

use super::Limb;
use crate::math::{arc, axis_angle, Rigid};

pub struct Want {
    pub end: Rigid,
    /// How far the limb has left its own pose, 0 to 1.
    pub sure: f64,
    /// Degrees to turn it around the line from its start to its end.
    pub roll: f64,
}

/// Bends `limb` in `world`. Gives how far the end stays off.
pub fn bend(limb: &Limb, world: &mut [Rigid], want: &Want) -> f64 {
    let own: Vec<DVec3> = limb.joints.iter().map(|&j| world[j].pos).collect();
    let (root, last) = (own[0], own.len() - 1);
    let line = want.end.pos - root;
    let swing = arc(own[last] - root, line);
    let from_root = own.iter().map(|p| swing * (*p - root)).collect();
    let hinge = swing * world[limb.joints[0]].rot * limb.hinge;
    let mut at: Vec<DVec3> = if last == 2 {
        two::two(from_root, line, hinge * want.sure)
    } else {
        many::many(from_root, line, hinge)
    };
    let around = axis_angle(at[last], want.roll);
    for p in &mut at {
        *p = root + around * *p;
    }
    turn::follow(limb, world, (&own, &at, around * swing), want.end.rot);
    at[last].distance(want.end.pos)
}
