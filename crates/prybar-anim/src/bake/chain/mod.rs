//! Rows of bones that hang and swing (Verlet, in fixed steps).
//!
//! In every frame the bones are first placed as if they were stiff: that is
//! the pose they spring back to and where a pin without a holder keeps
//! them. Then the row goes on from where it was in the frame before.

mod exact;
mod find;
mod pin;
mod place;
mod row;
mod slip;
mod state;
mod step;
mod taut;

pub use find::all;
pub use slip::slipped;
pub use state::{Chains, Moving};
pub use taut::{taut, tauter, Unfit};

use glam::DVec3;

use super::names::Space;
use crate::math::Rigid;

/// One row of bones.
#[derive(Debug, Clone)]
pub struct Chain {
    pub bones: Vec<usize>,
    pub pins: Vec<Pin>,
    /// Units per second, per second.
    pub fall: f64,
    /// Swings per second of the part next to its start; 0 for none.
    pub spring: f64,
    /// The part of its speed it loses in a second, over 1 for soon.
    pub drag: f64,
    pub floor: f64,
    pub rests: bool,
}

#[derive(Debug, Clone)]
pub struct Pin {
    /// Which bone of the row.
    pub on: usize,
    /// `None`: its own pose.
    pub to: Option<Space>,
    pub at: Option<DVec3>,
    pub from: f64,
    pub till: f64,
    pub blend: f64,
}

impl Chain {
    /// The bones it needs in place at `t`.
    pub fn needs(&self, t: f64) -> impl Iterator<Item = usize> + '_ {
        let now = self.pins.iter().filter(move |p| p.holds(t));
        now.filter_map(|p| match p.to {
            Some(Space::Bone(b)) => Some(b),
            _ => None,
        })
    }

    /// When a pin starts or ends.
    pub fn times(&self) -> impl Iterator<Item = f64> + '_ {
        self.pins.iter().flat_map(|p| [p.from, p.till])
    }

    pub fn last(&self) -> Option<usize> {
        self.bones.iter().copied().max()
    }
}

fn held(to: Space, world: &[Rigid]) -> Rigid {
    match to {
        Space::Bone(b) => world[b],
        _ => Rigid::IDENTITY,
    }
}
