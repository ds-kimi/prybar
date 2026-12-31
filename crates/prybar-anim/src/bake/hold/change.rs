use super::order::order;
use super::{Hold, Taken};
use crate::bake::chain::{Chain, Chains};
use crate::bake::finish::further;
use crate::bake::frames::place;
use crate::bake::local::on_parents;
use crate::bake::plan::Plan;
use crate::bake::reach::{Limb, Limbs};
use crate::Error;

/// Who holds each bone at the time reached so far.
pub struct Holds {
    pub now: Vec<Option<Hold>>,
    /// What each limb does.
    pub limbs: Limbs,
    /// Where each chain is.
    pub chains: Chains,
    /// The bones in the order to place them.
    pub order: Vec<usize>,
    /// The furthest each limb was off its goal, and when.
    pub missed: Vec<(f64, f64)>,
    /// Which `follow` entry each hold is.
    entry: Vec<Option<usize>>,
    /// Times at which that may change, the next one last.
    times: Vec<f64>,
}

impl Holds {
    /// What is held from the start sits on its holder as in the base, even
    /// when a key has the holder elsewhere at once.
    /// `after` is where chains were at the end of the round before.
    pub fn new(plan: &Plan<'_>, after: Option<Chains>) -> Result<Self, Error> {
        let mut times: Vec<f64> = plan.taken.iter().flat_map(|f| [f.from, f.till]).collect();
        times.extend(plan.limbs.iter().flat_map(Limb::times));
        times.extend(plan.chains.iter().flat_map(Chain::times));
        times.retain(|t| t.is_finite() && *t > 0.0);
        times.sort_by(|a, b| b.total_cmp(a));
        times.dedup();
        let base = on_parents(plan.bones, &plan.base.at(0.0, plan.length.seconds));
        let entry: Vec<_> = (0..plan.bones.len())
            .map(|i| active(plan, i, 0.0))
            .collect();
        let hold = |(i, e): (usize, &Option<usize>)| {
            let f = &plan.taken[(*e)?];
            Some(Hold::new(Some(f), (i, &plan.bones[i]), (&base, &base), 0.0))
        };
        let now: Vec<_> = entry.iter().enumerate().map(hold).collect();
        let limbs = Limbs::new(plan, &base);
        Ok(Holds {
            order: order(plan, (&now, &limbs.now), 0.0)?,
            limbs,
            missed: vec![(0.0, 0.0); plan.limbs.len()],
            chains: Chains::new(plan, after, &base),
            entry,
            now,
            times,
        })
    }

    /// Goes on to `t`, through every change up to it at its own time and
    /// not at the frame after it.
    pub fn advance(&mut self, plan: &Plan<'_>, t: f64) -> Result<(), Error> {
        while let Some(at) = self.times.pop_if(|at| *at <= t) {
            self.change(plan, at)?;
        }
        Ok(())
    }

    /// Bones change hands where they are, so nothing jumps.
    fn change(&mut self, plan: &Plan<'_>, t: f64) -> Result<(), Error> {
        let placed = place(plan, self, t);
        // A hand that lets go at once is at its goal at no other time.
        further(&mut self.missed, placed.missed.iter().copied(), t);
        let mut next = self.now.clone();
        for (i, bone) in plan.bones.iter().enumerate() {
            let entry = active(plan, i, t);
            if entry == self.entry[i] {
                continue;
            }
            self.entry[i] = entry;
            let f = entry.map(|e| &plan.taken[e]);
            let world = placed.taken(i, f.is_some());
            next[i] = Some(Hold::new(f, (i, bone), (&world, &placed.base), t));
        }
        self.now = next;
        self.limbs.change(plan, (&placed.world, &placed.own), t);
        // They go on from here, not from the frame before.
        self.chains.now = placed.chains;
        self.chains
            .change(&plan.chains, (&placed.world, &placed.own), t);
        self.order = order(plan, (&self.now, &self.limbs.now), t)?;
        Ok(())
    }
}

/// The `follow` entry that holds bone `i` at `t`.
fn active(plan: &Plan<'_>, i: usize, t: f64) -> Option<usize> {
    let here = |f: &Taken| f.from <= t && t < f.till && f.bones.contains(&i);
    plan.taken.iter().rposition(here)
}
