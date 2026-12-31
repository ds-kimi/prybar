use super::{Goal, Limb, Now};
use crate::bake::key::eased;
use crate::spec::Ease;

/// How a limb bends, apart from where its end is.
#[derive(Debug, Clone, Copy, Default)]
pub struct Bent {
    /// Degrees around the line from its start to its end.
    pub roll: f64,
    /// How far it has left its own pose, 0 to 1.
    pub sure: f64,
}

impl Now {
    pub fn bent(&self, limb: &Limb, t: f64) -> Bent {
        let (was, to, k) = match self {
            Now::Free => return Bent::default(),
            Now::Goes { goal, was, .. } => {
                let g = &limb.goals[*goal];
                (was, g.there(), g.along(t, g.bent))
            }
            Now::Back { goal, was, .. } => (was, Bent::default(), limb.goals[*goal].left(t)),
        };
        Bent {
            roll: was.roll + (to.roll - was.roll) * k,
            sure: (was.sure + (to.sure - was.sure) * k).clamp(0.0, 1.0),
        }
    }
}

impl Goal {
    /// The bend it ends with.
    pub fn there(&self) -> Bent {
        Bent {
            roll: self.roll,
            sure: 1.0,
        }
    }

    /// How much of what is done at `end` is done.
    pub fn along(&self, t: f64, end: f64) -> f64 {
        if t >= end {
            return 1.0;
        }
        eased(self.ease, (t - self.start) / (end - self.start))
    }

    /// How much of the way back is done.
    pub fn left(&self, t: f64) -> f64 {
        if t >= self.back {
            return 1.0;
        }
        eased(Ease::InOut, (t - self.till) / (self.back - self.till))
    }
}
