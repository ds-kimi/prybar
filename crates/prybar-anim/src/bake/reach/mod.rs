//! Limbs whose end goes to a place while the bones above it bend.
//!
//! The bones of a limb are first placed as if there was no reach; from
//! there they bend, so a limb bends the way it already does.

mod done;
mod find;
mod link;
mod now;
mod place;
mod short;
mod solve;
mod state;

pub use find::all;
pub use find::rides::rides;
pub use now::Now;
pub use short::short;
pub use solve::{many, two};
pub use state::Limbs;

use glam::{DQuat, DVec3};

use super::names::Space;
use crate::math::Rigid;
use crate::spec::Ease;

/// One limb and where its end goes over time.
#[derive(Debug, Clone)]
pub struct Limb {
    /// From the first that bends to the end.
    pub joints: Vec<usize>,
    /// All bones the limb places: the joints, what is between them, and
    /// those that share its turn. In order; parents come first.
    pub members: Vec<usize>,
    /// For each of them the joint it goes with, and how much of the turn of
    /// the end it shares.
    pub rides: Vec<(usize, f64)>,
    /// The axis it usually bends around, in the first bone's own axes.
    pub hinge: DVec3,
    /// In order of time.
    pub goals: Vec<Goal>,
}

#[derive(Debug, Clone)]
pub struct Goal {
    /// The entry in the spec.
    pub at: String,
    pub to: Space,
    /// From `to` to the attachment on it.
    pub on: Rigid,
    pub place: Place,
    /// Moved and turned from the place.
    pub by: DVec3,
    /// Axes of the end, and where on `to` they point.
    pub face: Vec<(DVec3, DVec3)>,
    pub turn: DQuat,
    pub point: DVec3,
    pub through: Vec<DVec3>,
    pub roll: f64,
    pub ease: Ease,
    /// Sets out, is there, has the bend it should, lets go, and is back.
    pub start: f64,
    pub from: f64,
    pub bent: f64,
    pub till: f64,
    pub back: f64,
}

#[derive(Debug, Clone, Copy)]
pub enum Place {
    /// Where the end is when it sets out.
    Here,
    At(DVec3),
    Like(Rigid),
    /// Where the end was at this time, on what carries the goal.
    Then(f64),
}

impl Limb {
    pub fn end(&self) -> usize {
        self.joints[self.joints.len() - 1]
    }

    /// All of it can be bent once this one is placed.
    pub fn last(&self) -> usize {
        self.members[self.members.len() - 1]
    }
}
