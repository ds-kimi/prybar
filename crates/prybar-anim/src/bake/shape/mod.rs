//! The fingers of a hand, always in a pose the model has itself.

mod curl;
mod find;
mod fingers;

pub use find::all;

use glam::DQuat;

use super::key::between;
use super::key::Timed;
use crate::math::{slerp, Rigid};
use crate::spec::Ease;

/// All shapes one hand takes, in order of time.
#[derive(Debug, Clone)]
pub struct Fingers {
    pub hand: usize,
    pub bones: Vec<usize>,
    pub points: Vec<Formed>,
}

#[derive(Debug, Clone)]
pub struct Formed {
    pub t: f64,
    pub ease: Ease,
    pub amount: f64,
    /// The turn of each bone on its parent; none for the base pose.
    pub turns: Option<Vec<DQuat>>,
}

impl Timed for Formed {
    fn when(&self) -> (f64, Ease) {
        (self.t, self.ease)
    }
}

impl Fingers {
    /// Shapes the fingers in `local`, bones on their parents. Only turns:
    /// their lengths are those of the base.
    pub fn shape(&self, local: &mut [Rigid], t: f64) {
        let Some((a, b, k)) = between(&self.points, t) else {
            return;
        };
        for (n, &i) in self.bones.iter().enumerate() {
            let own = local[i].rot;
            let at = |f: &Formed| match &f.turns {
                Some(turns) => slerp(own, turns[n], f.amount),
                None => own,
            };
            local[i].rot = slerp(at(a), at(b), k);
        }
    }
}
