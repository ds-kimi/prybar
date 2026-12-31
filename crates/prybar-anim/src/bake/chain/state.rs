use glam::{DQuat, DVec3};

use super::{Chain, Unfit};
use crate::bake::plan::Plan;
use crate::math::Rigid;

/// Where a chain is, and where it was one step before.
#[derive(Debug, Clone, Default)]
pub struct Moving {
    /// One point per bone and one for the tip of the last.
    pub at: Vec<DVec3>,
    pub before: Vec<DVec3>,
    /// Where each bone would be by itself, and where the pins had theirs.
    pub own: Vec<DVec3>,
    pub pins: Vec<Option<DVec3>>,
    pub t: f64,
    /// Length of the last step.
    pub h: f64,
    /// Which of its pins do not fit it.
    pub short: Unfit,
    /// How its first bone is turned from its own pose.
    pub turn: Option<DQuat>,
}

/// All chains at the time reached so far.
#[derive(Debug, Clone, Default)]
pub struct Chains {
    /// `None` before the first frame.
    pub now: Vec<Option<Moving>>,
    /// Where each pin that holds took its bone, on what holds it, or
    /// how far from where it would be by itself. A pin that
    /// starts now does not pull on the way to now.
    pub taken: Vec<Vec<Option<DVec3>>>,
}

impl Chains {
    /// `after` is the end of the round before, for a loop.
    pub fn new(plan: &Plan<'_>, after: Option<Chains>, base: &[Rigid]) -> Self {
        let again = |m: Option<Moving>| m.map(|m| Moving { t: 0.0, ..m });
        let now = match after {
            Some(after) => after.now.into_iter().map(again).collect(),
            None => vec![None; plan.chains.len()],
        };
        let taken = plan.chains.iter().map(|c| vec![None; c.pins.len()]);
        let mut out = Chains {
            now,
            taken: taken.collect(),
        };
        out.change(&plan.chains, (base, base), 0.0);
        out
    }

    /// Notes which pins hold from `t` on, and where they take their bones.
    /// `own` is `world` with every chain as if it was stiff.
    pub fn change(&mut self, chains: &[Chain], (world, own): (&[Rigid], &[Rigid]), t: f64) {
        for (c, taken) in chains.iter().zip(&mut self.taken) {
            for (p, taken) in c.pins.iter().zip(taken) {
                let b = c.bones[p.on];
                let takes = || p.takes(world[b].pos, own[b].pos, world);
                *taken = p.holds(t).then(|| taken.unwrap_or_else(takes));
            }
        }
    }

    /// Moves the chain whose last bone `i` is on to `t`.
    pub fn place(
        &self,
        chains: &[Chain],
        i: usize,
        (world, slip): (&mut [Rigid], &[DVec3]),
        t: f64,
    ) -> Option<(usize, Moving)> {
        let c = chains.iter().position(|c| c.last() == Some(i))?;
        let was = (self.now[c].as_ref(), &*self.taken[c]);
        Some((c, chains[c].place((world, slip), was, t)))
    }
}
