use super::order::order;
use super::{Hold, Taken};
use crate::bake::frames::{above, place};
use crate::bake::local::on_parents;
use crate::bake::plan::Plan;
use crate::bake::reach::Now;
use crate::Error;

/// Who holds each bone at the time reached so far.
pub struct Holds {
    pub now: Vec<Option<Hold>>,
    /// What each limb does.
    pub limbs: Vec<Now>,
    /// The bones in the order to place them.
    pub order: Vec<usize>,
    /// Which `follow` entry each hold is.
    entry: Vec<Option<usize>>,
    /// Times at which that may change, the next one last.
    times: Vec<f64>,
}

impl Holds {
    /// What is held from the start sits on its holder as in the base, even
    /// when a key has the holder elsewhere at once.
    pub fn new(plan: &Plan<'_>) -> Result<Self, Error> {
        let mut times: Vec<f64> = plan.taken.iter().flat_map(|f| [f.from, f.till]).collect();
        let goals = plan.limbs.iter().flat_map(|l| &l.goals);
        times.extend(goals.flat_map(|g| [g.start, g.till, g.back]));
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
        let limb = |l| Now::Free.next(l, (&base, above(plan, l, &base)), 0.0);
        let limbs: Vec<_> = plan.limbs.iter().map(limb).collect();
        Ok(Holds {
            order: order(plan, (&now, &limbs), 0.0)?,
            limbs,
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
        let mut next = self.now.clone();
        for (i, bone) in plan.bones.iter().enumerate() {
            let entry = active(plan, i, t);
            if entry == self.entry[i] {
                continue;
            }
            self.entry[i] = entry;
            // Before its keys: they stay on top, whoever holds it.
            let mut world = placed.world.clone();
            world[i] = placed.carried[i];
            let f = entry.map(|e| &plan.taken[e]);
            next[i] = Some(Hold::new(f, (i, bone), (&world, &placed.base), t));
        }
        self.now = next;
        for (limb, now) in plan.limbs.iter().zip(&mut self.limbs) {
            let above = above(plan, limb, &placed.world);
            *now = now.next(limb, (&placed.world, above), t);
        }
        self.order = order(plan, (&self.now, &self.limbs), t)?;
        Ok(())
    }
}

/// The `follow` entry that holds bone `i` at `t`.
fn active(plan: &Plan<'_>, i: usize, t: f64) -> Option<usize> {
    let here = |f: &Taken| f.from <= t && t < f.till && f.bones.contains(&i);
    plan.taken.iter().rposition(here)
}
