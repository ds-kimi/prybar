//! Who holds a bone, over time.

mod change;
mod order;
mod rows;
mod taken;

pub use change::Holds;
pub use taken::Taken;

use prybar_mdl::ir::Bone;
use prybar_scene::pose::parent;

use super::key::eased;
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
    /// Bone `i` as it is in `world` from `t` on, held as `f` says or let
    /// go when `None`: then it stays with its parent.
    pub fn new(
        f: Option<&Taken>,
        bone: (usize, &Bone),
        (world, base): (&[Rigid], &[Rigid]),
        t: f64,
    ) -> Hold {
        let by = f.map_or(Space::Parent, |f| f.by);
        Hold {
            by,
            link: seen(by, bone, world),
            was: seen(by, bone, base),
            since: t,
            keep: f.map_or(Keep::Offset, |f| f.keep),
            seat: f.and_then(|f| f.seat),
        }
    }

    /// Where bone `i` is at `t`, before its keys.
    pub fn carry(
        &self,
        i: usize,
        bone: &Bone,
        (world, base): (&[Rigid], &[Rigid]),
        t: f64,
    ) -> Rigid {
        let holder = holder(self.by, (i, bone), world);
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
    holder(by, (i, bone), world).sees(world[i])
}

pub fn holder(by: Space, (i, bone): (usize, &Bone), world: &[Rigid]) -> Rigid {
    let holder = match by {
        Space::Model => None,
        Space::Parent => parent(bone, i),
        Space::Bone(b) => Some(b),
    };
    holder.map_or(Rigid::IDENTITY, |h| world[h])
}
