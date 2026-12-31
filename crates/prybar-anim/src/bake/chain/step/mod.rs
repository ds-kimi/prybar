mod bend;

use glam::DVec3;

use super::Chain;
use bend::bends;

/// Rounds in which lengths are put right in each step.
const ROUNDS: usize = 24;
/// The fastest anything goes, in units per second.
const FASTEST: f64 = 4000.0;

/// What acts on the points of a chain in one step.
pub struct Acts<'a> {
    /// Where each would be by itself.
    pub own: &'a [DVec3],
    pub pins: &'a [(usize, DVec3)],
    pub long: &'a [f64],
    pub h: f64,
    /// Over the length of the step before.
    pub speed: f64,
    /// The part of its speed it loses in a second.
    pub drag: f64,
    /// Whether bones do not fold back on each other.
    pub firm: bool,
}

impl Chain {
    /// One step of `h` seconds: `at` goes on as it went since `before`.
    pub fn step(&self, at: &mut [DVec3], before: &mut [DVec3], acts: &Acts<'_>) {
        let h = acts.h;
        let keeps = 1.0 / (1.0 + acts.drag * h);
        let turn = std::f64::consts::TAU * self.spring;
        for i in 0..at.len() {
            // Softer toward the tip, which then comes last.
            let soft = 1.0 - 0.7 * i as f64 / acts.own.len() as f64;
            let back = (acts.own[i] - at[i]) * (turn * turn * soft);
            let pull = back - DVec3::Z * self.fall;
            let far = (at[i] - before[i]) * (acts.speed * keeps) + pull * (h * h);
            let far = far.clamp_length_max(FASTEST * h);
            before[i] = at[i];
            at[i] += far;
            if at[i].z < self.floor {
                at[i].z = self.floor;
                // Lies there instead of sliding on.
                before[i] = before[i].lerp(at[i], 0.5);
            }
        }
        for _ in 0..ROUNDS {
            put(at, acts.pins);
            if acts.firm {
                bends(at, acts);
            }
            lengths(at, acts);
            // Lengths and bends push into it.
            at.iter_mut().for_each(|p| p.z = p.z.max(self.floor));
        }
        put(at, acts.pins);
    }
}

fn put(at: &mut [DVec3], pins: &[(usize, DVec3)]) {
    pins.iter().for_each(|&(i, pos)| at[i] = pos);
}

/// Brings neighbors to the distance they have, from both ends in turn. A
/// pinned one does not give way.
fn lengths(at: &mut [DVec3], acts: &Acts<'_>) {
    let pinned = |i: usize| acts.pins.iter().any(|p| p.0 == i);
    let last = acts.long.len();
    for i in (0..last).chain((0..last).rev()) {
        let line = at[i + 1] - at[i];
        let off = line - line.normalize_or(DVec3::NEG_Z) * acts.long[i];
        let (a, b) = share(pinned(i), pinned(i + 1));
        at[i] += off * a;
        at[i + 1] -= off * b;
    }
}

/// How much of what is wrong between two points each of them makes good.
pub fn share(a: bool, b: bool) -> (f64, f64) {
    match (a, b) {
        (true, true) => (0.0, 0.0),
        (true, false) => (0.0, 1.0),
        (false, true) => (1.0, 0.0),
        _ => (0.5, 0.5),
    }
}
