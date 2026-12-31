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

/// All shapes one bone of a finger takes, in order of time.
#[derive(Debug, Clone)]
pub struct Finger {
    pub bone: usize,
    pub points: Vec<Formed>,
}

#[derive(Debug, Clone)]
pub struct Formed {
    pub t: f64,
    pub ease: Ease,
    pub amount: f64,
    /// Its turn on its parent; none for the base pose.
    pub turn: Option<DQuat>,
    /// How many bones it was asked for: one for a finger goes before one
    /// for the whole hand.
    pub of: usize,
}

impl Timed for Formed {
    fn when(&self) -> (f64, Ease) {
        (self.t, self.ease)
    }
}

impl Finger {
    /// Shapes it in `local`, bones on their parents. Only turns: its length
    /// is that of the base.
    pub fn shape(&self, local: &mut [Rigid], t: f64) {
        let Some((a, b, k)) = between(&self.points, t) else {
            return;
        };
        let own = local[self.bone].rot;
        let at = |f: &Formed| f.turn.map_or(own, |turn| slerp(own, turn, f.amount));
        local[self.bone].rot = slerp(at(a), at(b), k);
    }
}
