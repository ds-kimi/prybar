use super::order::order;
use super::{seen, Hold};
use crate::bake::frames::place;
use crate::bake::names::Space;
use crate::bake::plan::Plan;
use crate::spec::Keep;
use crate::Error;

/// Who holds each bone at the time reached so far.
pub struct Holds {
    pub now: Vec<Option<Hold>>,
    /// The bones in the order to place them.
    pub order: Vec<usize>,
    /// Which `follow` entry each hold is.
    entry: Vec<Option<usize>>,
    /// Times at which that may change, the next one last.
    times: Vec<f64>,
}

impl Holds {
    pub fn new(plan: &Plan<'_>) -> Result<Self, Error> {
        let mut times: Vec<f64> = plan.taken.iter().flat_map(|f| [f.from, f.till]).collect();
        times.retain(|t| t.is_finite());
        times.sort_by(|a, b| b.total_cmp(a));
        times.dedup();
        let now = vec![None; plan.bones.len()];
        Ok(Holds {
            order: order(plan, &now, 0.0)?,
            entry: vec![None; now.len()],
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
        let mut placed = None;
        let mut next = self.now.clone();
        for (i, bone) in plan.bones.iter().enumerate() {
            let here = |f: &super::Taken| f.from <= t && t < f.till && f.bones.contains(&i);
            let entry = plan.taken.iter().rposition(here);
            if entry == self.entry[i] {
                continue;
            }
            self.entry[i] = entry;
            let f = entry.map(|e| &plan.taken[e]);
            let by = f.map_or(Space::Parent, |f| f.by);
            let placed = placed.get_or_insert_with(|| place(plan, self, t));
            // Before its keys: they stay on top, whoever holds it.
            let mut world = placed.world.clone();
            world[i] = placed.carried[i];
            next[i] = Some(Hold {
                by,
                link: seen(by, (i, bone), &world),
                was: seen(by, (i, bone), &placed.base),
                since: t,
                keep: f.map_or(Keep::Offset, |f| f.keep),
                seat: f.and_then(|f| f.seat),
            });
        }
        self.now = next;
        self.order = order(plan, &self.now, t)?;
        Ok(())
    }
}
