//! Bends a limb so its end is where it is wanted. Lengths never change.

mod many;
mod turn;
mod two;

pub use many::many;
pub use two::two;

use glam::DVec3;

use super::done::Bent;
use super::Limb;
use crate::math::{arc, axis_angle, Rigid};

/// Bends `limb` in `world` to have its end at `end`. Gives how far it
/// stays off.
pub fn bend(limb: &Limb, (world, base): (&mut [Rigid], &[Rigid]), end: Rigid, bent: Bent) -> f64 {
    let own = whole(limb, world, base, bent.sure);
    let (root, last) = (world[limb.joints[0]], own.len() - 1);
    let line = end.pos - root.pos;
    let swing = arc(own[last], line);
    let swung: Vec<DVec3> = own.iter().map(|p| swing * *p).collect();
    let hinge = swing * root.rot * limb.hinge;
    let mut at: Vec<DVec3> = if last == 2 {
        two(swung, line, hinge * bent.sure)
    } else {
        let long = swung.windows(2).map(|w| w[0].distance(w[1]));
        let long: Vec<f64> = long.collect();
        many(swung, &long, line, hinge)
    };
    let around = axis_angle(at[last], bent.roll);
    for p in &mut at {
        *p = root.pos + around * *p;
    }
    turn::follow(limb, world, (&own, &at, around * swing), end.rot);
    at[last].distance(end.pos)
}

/// The joints as they are, from the first one. Bones that keys or a holder
/// pulled off each other come together as in `base` while the limb leaves
/// its own pose: a hand that something else holds says nothing about the arm.
fn whole(limb: &Limb, world: &[Rigid], base: &[Rigid], sure: f64) -> Vec<DVec3> {
    let mut out = vec![DVec3::ZERO];
    for (n, w) in limb.joints.windows(2).enumerate() {
        let now = world[w[1]].pos - world[w[0]].pos;
        let usual = world[w[0]].rot * base[w[0]].sees(base[w[1]]).pos;
        out.push(out[n] + now.lerp(usual, sure));
    }
    out
}
