use super::done::Bent;
use super::Limb;
use crate::bake::names::Space;
use crate::math::Rigid;

/// What a limb does at the time reached so far.
#[derive(Debug, Clone, Default)]
pub enum Now {
    /// Nothing but its own pose.
    #[default]
    Free,
    /// On its way to a goal, or there.
    Goes {
        goal: usize,
        /// Where the end is wanted, on what carries the goal.
        link: Rigid,
        /// Where it set out, on the same. `None`: from its own pose.
        start: Option<Rigid>,
        was: Bent,
    },
    /// On its way back to its own pose, from a place seen from the first bone
    /// as it is in that pose.
    Back { goal: usize, from: Rigid, was: Bent },
}

impl Now {
    /// What it does from `t` on. `world` is the pose at `t` before that,
    /// `root` the first bone as it is without the limb being bent, and
    /// `then` where the end was at the times its goals look back to.
    pub fn next(
        &self,
        limb: &Limb,
        (world, root, then): (&[Rigid], Rigid, &[Rigid]),
        t: f64,
    ) -> Now {
        let goal = limb.goals.iter().rposition(|g| g.start <= t);
        let Some(goal) = goal.filter(|&g| t < limb.goals[g].back) else {
            return Now::Free;
        };
        let (g, was) = (&limb.goals[goal], self.bent(limb, t));
        let here = g.seen(limb, world);
        match self {
            Now::Goes { goal: n, .. } if *n == goal && t < g.till => self.clone(),
            Now::Back { goal: n, .. } if *n == goal => self.clone(),
            Now::Goes { goal: n, .. } if *n == goal => Now::Back {
                goal,
                from: root.sees(world[limb.end()]),
                was,
            },
            _ if t >= g.till => g.left_at_once(goal, g.link(here, then[goal]), (world, root)),
            _ => Now::Goes {
                goal,
                link: g.link(here, then[goal]),
                start: (!matches!(self, Now::Free)).then_some(here),
                was,
            },
        }
    }

    /// The bone whose place it needs.
    pub fn on(&self, limb: &Limb) -> Option<usize> {
        match (self, limb) {
            (Now::Goes { goal, .. }, l) => match l.goals[*goal].to {
                Space::Bone(b) => Some(b),
                _ => None,
            },
            _ => None,
        }
    }
}
