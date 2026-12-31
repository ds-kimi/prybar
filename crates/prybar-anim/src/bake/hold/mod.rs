//! Who holds a bone, over time.

mod change;
mod order;
mod taken;

pub use change::Holds;
pub use taken::Taken;

use prybar_mdl::ir::Bone;
use prybar_scene::pose::parent;

use super::ease::eased;
use super::names::Space;
use crate::math::Rigid;
use crate::spec::{Ease, Keep};

/// A bone that something else than its base pose carries.
#[derive(Debug, Clone)]
pub struct Hold {
    pub by: Space,
    /// Where it was when it was taken, seen from what holds it.
    pub link: Rigid,
    /// Where the base had it then, seen from the same.
    pub was: Rigid,
    pub since: f64,
    pub keep: Keep,
    pub seat: Option<f64>,
}

impl Hold {
    /// Where bone `i` is at `t`, before its keys. `above` is its parent.
    pub fn carry(
        &self,
        i: usize,
        (above, bone): (Rigid, &Bone),
        (world, base): (&[Rigid], &[Rigid]),
        t: f64,
    ) -> Rigid {
        let holder = match self.by {
            Space::Model => Rigid::IDENTITY,
            Space::Parent => above,
            Space::Bone(b) => world[b],
        };
        let wanted = match self.keep {
            Keep::Offset => self.was,
            Keep::Motion => seen(self.by, (i, bone), base),
        };
        // What it did since it was taken, on top of where it was taken.
        let held = self.link.then(self.was.sees(wanted));
        let held = match self.seat {
            Some(s) if s > 0.0 => {
                let k = eased(Ease::InOut, ((t - self.since) / s).min(1.0));
                held.toward(wanted, k)
            }
            Some(_) => wanted,
            None => held,
        };
        holder.then(held)
    }
}

/// Bone `i` seen from what holds it, in one pose of the model.
pub fn seen(by: Space, (i, bone): (usize, &Bone), world: &[Rigid]) -> Rigid {
    let holder = match by {
        Space::Model => None,
        Space::Parent => parent(bone, i).map(|p| world[p]),
        Space::Bone(b) => Some(world[b]),
    };
    holder.unwrap_or(Rigid::IDENTITY).sees(world[i])
}
