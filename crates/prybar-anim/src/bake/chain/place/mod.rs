mod line;
mod rest;
mod turn;

use glam::DVec3;

use super::state::Moving;
use super::step::Acts;
use super::{Chain, Pin, Unfit};
use crate::math::Rigid;

/// Steps per second.
const STEPS: f64 = 240.0;
/// Units each point is moved aside before a chain comes to rest.
const LEAN: f64 = 0.01;

impl Chain {
    /// Moves the chain on to `t` and puts its bones, now in `world` as they
    /// are by themselves, where it is. Gives its new state.
    pub fn place(
        &self,
        (world, slip): (&mut [Rigid], &[DVec3]),
        (was, taken): (Option<&Moving>, &[Option<DVec3>]),
        t: f64,
    ) -> Moving {
        let mut next = self.next(world, taken, t);
        let line = self.line(&mut next.own, slip);
        let long: Vec<f64> = line.iter().map(|l| l.length()).collect();
        let rest = was.is_none().then(|| self.rest(&next, &long)).flatten();
        let mut now = was.cloned().unwrap_or_else(|| Moving {
            t: t - rest.map_or(0.0, |r| r.long),
            ..next.clone()
        });
        if rest.is_some() {
            // Made straight up it would stand on its end for ever.
            (0..now.at.len()).for_each(|i| now.at[i].x += LEAN * i as f64);
        }
        self.go(&mut now, &next, &long, rest.map(|r| r.drag));
        let (at, short) = self.exact(&now.at, &next.pins, &long);
        if was.is_none() {
            // Lengths put right later would count as speed.
            now.at = if rest.is_some() { now.at } else { at.clone() };
            now.before.clone_from(&now.at);
        }
        next.turn = Some(self.turn(world, &line, &at, now.turn));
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
            short: Unfit::default(),
            turn: None,
        }
    }

    /// Goes from `now` to the time of `next`; what holds it and where it
    /// would be by itself change evenly on the way. `calm` is its drag while
    /// it comes to rest.
    fn go(&self, now: &mut Moving, next: &Moving, long: &[f64], calm: Option<f64>) {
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
                drag: calm.unwrap_or(self.drag),
                // Limp at first: a loop could not come undone.
                firm: calm.is_none() || k > 0.6,
            };
            self.advance(now, &acts);
        }
    }

    /// One step. In a tiny one, up to a pin that starts just before a frame,
    /// putting lengths right would count as great speed: it keeps the old.
    fn advance(&self, now: &mut Moving, acts: &Acts<'_>) {
        let ways = now.at.iter().zip(&now.before).map(|(a, b)| *a - *b);
        let ways: Vec<DVec3> = ways.collect();
        self.step(&mut now.at, &mut now.before, acts);
        if acts.h > 0.4 / STEPS {
            now.h = acts.h;
            return;
        }
        let ends = now.before.iter_mut().zip(now.at.iter().zip(ways));
        ends.for_each(|(before, (at, way))| *before = *at - way);
    }
}
