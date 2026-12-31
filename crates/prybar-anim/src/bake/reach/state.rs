use super::{Limb, Now, Place};
use crate::bake::frames::above;
use crate::bake::plan::Plan;
use crate::math::Rigid;

/// What every limb does at the time reached so far.
pub struct Limbs {
    pub now: Vec<Now>,
    /// For each goal, where the end was at the time it looks back to.
    then: Vec<Vec<Rigid>>,
}

impl Limbs {
    /// At the start, from the base pose.
    pub fn new(plan: &Plan<'_>, base: &[Rigid]) -> Self {
        let none = |l: &Limb| vec![Rigid::IDENTITY; l.goals.len()];
        let mut limbs = Limbs {
            now: vec![Now::Free; plan.limbs.len()],
            then: plan.limbs.iter().map(none).collect(),
        };
        limbs.change(plan, base, 0.0);
        limbs
    }

    /// Goes through what changes at `t`. `world` is the pose until then.
    pub fn change(&mut self, plan: &Plan<'_>, world: &[Rigid], t: f64) {
        for (l, limb) in plan.limbs.iter().enumerate() {
            for (goal, then) in limb.goals.iter().zip(&mut self.then[l]) {
                if matches!(goal.place, Place::Then(at) if at == t) {
                    *then = goal.seen(limb, world);
                }
            }
            let above = above(plan, limb, world);
            self.now[l] = self.now[l].next(limb, (world, above, &self.then[l]), t);
        }
    }
}

impl Limb {
    /// When something about it changes.
    pub fn times(&self) -> impl Iterator<Item = f64> + '_ {
        self.goals.iter().flat_map(|g| {
            let then = match g.place {
                Place::Then(t) => t,
                _ => g.start,
            };
            [g.start, g.till, g.back, then]
        })
    }
}
