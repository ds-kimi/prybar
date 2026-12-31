use glam::{DQuat, DVec3};

use super::state::Moving;
use super::step::Acts;
use super::{Chain, Pin};
use crate::math::{arc, Rigid};

/// Steps per second.
const STEPS: f64 = 240.0;
/// Seconds it hangs before the start, and how much sooner it is calm then.
const HANGS: f64 = 8.0;
const CALM: f64 = 4.0;

impl Chain {
    /// Moves the chain on to `t` and puts its bones, now in `world` as they
    /// are by themselves, where it is. Gives its new state.
    pub fn place(
        &self,
        world: &mut [Rigid],
        (was, taken): (Option<&Moving>, &[Option<DVec3>]),
        t: f64,
    ) -> Moving {
        let mut next = self.next(world, taken, t);
        let long: Vec<f64> = next.own.windows(2).map(|w| w[0].distance(w[1])).collect();
        let mut now = was.cloned().unwrap_or_else(|| Moving {
            t: if self.rests { t - HANGS } else { t },
            ..next.clone()
        });
        self.go(
            &mut now,
            &next,
            &long,
            if was.is_none() { CALM } else { 0.0 },
        );
        if was.is_none() {
            now.before.clone_from(&now.at);
        }
        let (at, short) = self.exact(&now.at, &next.pins, &long);
        self.turn(world, &next.own, &at);
        (next.at, next.before) = (now.at, now.before);
        (next.h, next.short) = (now.h, short);
        next
    }

    /// Its state at `t` as if it was stiff.
    fn next(&self, world: &[Rigid], taken: &[Option<DVec3>], t: f64) -> Moving {
        let mut own: Vec<DVec3> = self.bones.iter().map(|&b| world[b].pos).collect();
        own.push(own[own.len() - 1] * 2.0 - own[own.len() - 2]);
        let one = |(p, taken): (&Pin, &Option<DVec3>)| {
            let own = own[p.on];
            taken.map(|taken| p.wants(own, taken, world, t))
        };
        Moving {
            pins: self.pins.iter().zip(taken).map(one).collect(),
            at: own.clone(),
            before: own.clone(),
            own,
            t,
            h: 1.0,
            short: 0.0,
        }
    }

    /// Goes from `now` to the time of `next`; what holds it and where it
    /// would be by itself change evenly on the way.
    fn go(&self, now: &mut Moving, next: &Moving, long: &[f64], calm: f64) {
        let steps = ((next.t - now.t) * STEPS - 1e-6).ceil().max(0.0);
        let h = (next.t - now.t) / steps.max(1.0);
        for n in 1..=steps as usize {
            let k = n as f64 / steps;
            let pins = self.pins.iter().zip(now.pins.iter().zip(&next.pins));
            // One that starts here has no way behind it.
            let pins = pins.filter_map(|(p, (a, b))| Some((p.on, a.or(*b)?.lerp((*b)?, k))));
            let own = now.own.iter().zip(&next.own).map(|(a, b)| a.lerp(*b, k));
            let acts = Acts {
                own: &own.collect::<Vec<_>>(),
                pins: &pins.collect::<Vec<_>>(),
                long,
                h,
                speed: h / now.h,
                calm,
                // Limp at first: a loop could not come undone.
                firm: calm == 0.0 || k > 0.6,
            };
            self.step(&mut now.at, &mut now.before, &acts);
            now.h = h;
        }
    }

    /// Puts each bone at its point, turned along the row.
    fn turn(&self, world: &mut [Rigid], own: &[DVec3], at: &[DVec3]) {
        let mut turn = DQuat::IDENTITY;
        for (i, &b) in self.bones.iter().enumerate() {
            let more = arc(turn * (own[i + 1] - own[i]), at[i + 1] - at[i]);
            turn = (more * turn).normalize();
            world[b] = Rigid {
                pos: at[i],
                rot: (turn * world[b].rot).normalize(),
            };
        }
    }
}
