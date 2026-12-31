use super::{Goal, Limb, Now};
use crate::bake::key::eased;
use crate::spec::Ease;

impl Now {
    /// How far the middle of the limb is turned out at `t`.
    pub fn roll(&self, limb: &Limb, t: f64) -> f64 {
        match self {
            Now::Free => 0.0,
            Now::Goes { goal, roll, .. } => {
                let g = &limb.goals[*goal];
                roll + (g.roll - roll) * g.there(t)
            }
            Now::Back { goal, roll, .. } => roll * (1.0 - limb.goals[*goal].left(t)),
        }
    }
}

impl Goal {
    /// How much of the way there is done.
    pub fn there(&self, t: f64) -> f64 {
        if t >= self.from {
            return 1.0;
        }
        eased(self.ease, (t - self.start) / (self.from - self.start))
    }

    /// How much of the way back is done.
    pub fn left(&self, t: f64) -> f64 {
        if t >= self.back {
            return 1.0;
        }
        eased(Ease::InOut, (t - self.till) / (self.back - self.till))
    }
}
