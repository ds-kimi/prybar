use super::goal::held;
use super::{Goal, Limb, Place};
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
        roll: f64,
    },
    /// On its way back to its own pose, seen from above the limb.
    Back { goal: usize, from: Rigid, roll: f64 },
}

impl Now {
    /// What it does from `t` on. `world` is the pose at `t` before that,
    /// `above` what the limb hangs on, and `then` where the end was at the
    /// times its goals look back to.
    pub fn next(
        &self,
        limb: &Limb,
        (world, above, then): (&[Rigid], Rigid, &[Rigid]),
        t: f64,
    ) -> Now {
        let Some(goal) = limb.goals.iter().rposition(|g| g.start <= t) else {
            return Now::Free;
        };
        let (g, end) = (&limb.goals[goal], world[limb.end()]);
        let roll = self.roll(limb, t);
        match self {
            _ if t >= g.back => Now::Free,
            Now::Goes { goal: n, .. } if *n == goal && t < g.till => self.clone(),
            Now::Back { goal: n, .. } if *n == goal => self.clone(),
            _ if t >= g.till => Now::Back {
                goal,
                from: above.sees(end),
                roll,
            },
            _ => Now::Goes {
                goal,
                link: g.link(g.seen(limb, world), then[goal]),
                start: (!matches!(self, Now::Free)).then(|| g.seen(limb, world)),
                roll,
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

impl Goal {
    /// The end of its limb, seen from what carries the goal.
    pub fn seen(&self, limb: &Limb, world: &[Rigid]) -> Rigid {
        held(self.to, world).then(self.on).sees(world[limb.end()])
    }

    fn link(&self, here: Rigid, then: Rigid) -> Rigid {
        let place = match self.place {
            Place::Like(place) => place,
            Place::Then(_) => then,
            _ => here,
        };
        let rot = (self.turn * place.rot).normalize();
        let pos = match self.place {
            Place::At(v) => v - rot * self.point,
            _ => place.pos,
        };
        Rigid {
            pos: pos + self.by,
            rot,
        }
    }
}
