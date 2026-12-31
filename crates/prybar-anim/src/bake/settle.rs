// limits: allow fns -- one gap, measured, closed and told
use glam::{DQuat, DVec3};

use super::hold::{holder, seen, Holds};
use super::key::eased;
use super::local::on_parents;
use super::names::Space;
use super::plan::Plan;
use crate::math::{angle, slerp, Rigid};
use crate::spec::{Ease, End};

/// The part at the end in which what is left is made up for.
const LAST: f64 = 0.25;

/// What each bone lacks at the end, on what holds it, so a gun stays in
/// the hand that is brought back.
#[derive(Debug, Clone)]
pub struct Closing {
    gaps: Vec<(DVec3, DQuat)>,
    window: f64,
}

impl Closing {
    /// Compares the end with what the spec says it is: the base pose, or the
    /// first frame of a loop. Keys already go there; bones that were let go,
    /// or a base that does not end as it starts, may not.
    pub fn new(plan: &Plan<'_>, first: &[Rigid], end: &[Rigid], holds: &Holds) -> Option<Self> {
        let seconds = plan.length.seconds;
        let goal = match (plan.looping, plan.end) {
            (true, _) => first.to_vec(),
            (_, End::Base) => on_parents(plan.bones, &plan.base.at(seconds, seconds)),
            _ => return None,
        };
        let on = |i: usize, world: &[Rigid]| seen(by(holds, i), (i, &plan.bones[i]), world);
        let gaps: Vec<(DVec3, DQuat)> = (0..end.len())
            .map(|i| (on(i, &goal), on(i, end)))
            .map(|(g, e)| (g.pos - e.pos, (g.rot * e.rot.conjugate()).normalize()))
            .collect();
        let shut = |g: &(DVec3, DQuat)| g.0.length() < 1e-9 && angle(g.1) < 1e-6;
        let window = LAST.min(seconds / 4.0);
        (!gaps.iter().all(shut)).then_some(Closing { gaps, window })
    }

    /// Whether there is something to do at `t`.
    pub fn open(&self, t: f64, seconds: f64) -> bool {
        seconds - t < self.window
    }

    /// Makes up for it in bone `i` at `t`, when what holds it is in place.
    pub fn close(&self, model: (&Plan<'_>, &Holds), i: usize, world: &mut [Rigid], t: f64) {
        let (plan, holds) = model;
        let k = 1.0 - (plan.length.seconds - t) / self.window;
        if k <= 0.0 {
            return;
        }
        let k = eased(Ease::InOut, k);
        let holder = holder(by(holds, i), (i, &plan.bones[i]), world);
        let mut own = holder.sees(world[i]);
        own.pos += self.gaps[i].0 * k;
        own.rot = slerp(DQuat::IDENTITY, self.gaps[i].1, k) * own.rot;
        world[i] = holder.then(own);
    }

    /// Says so when it shows.
    pub fn told(&self, plan: &Plan<'_>) -> Option<String> {
        let offs = self.gaps.iter().map(|g| (g.0.length(), angle(g.1)));
        let (i, (units, deg)) = offs
            .enumerate()
            .max_by(|a, b| (a.1 .0 + a.1 .1).total_cmp(&(b.1 .0 + b.1 .1)))?;
        let (name, window) = (&plan.bones[i].name, self.window);
        (units > 0.01 || deg > 0.1).then(|| {
            format!(
                "{name:?} is {units:.2} units and {deg:.1} degrees off at the end, more than any \
                 other bone, and is brought back in the last {window:.2} s. Bring it there with \
                 keys, or with \"seat\" when it follows another bone"
            )
        })
    }
}

fn by(holds: &Holds, i: usize) -> Space {
    holds.now[i].as_ref().map_or(Space::Parent, |h| h.by)
}
