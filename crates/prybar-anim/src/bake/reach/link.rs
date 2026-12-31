use super::find::held;
use super::{Goal, Limb, Now, Place};
use crate::math::{faced, Rigid};

impl Goal {
    /// The end of its limb, seen from what carries the goal.
    pub fn seen(&self, limb: &Limb, world: &[Rigid]) -> Rigid {
        self.carrier(world).sees(world[limb.end()])
    }

    pub fn carrier(&self, world: &[Rigid]) -> Rigid {
        held(self.to, world).then(self.on)
    }

    /// Where the end is wanted, on what carries the goal. `here` is where it
    /// is, `then` where it was at the time the goal looks back to.
    pub fn link(&self, here: Rigid, then: Rigid) -> Rigid {
        let place = match self.place {
            Place::Like(place) => place,
            Place::Then(_) => then,
            _ => here,
        };
        let rot = (self.turn * faced(place.rot, &self.face)).normalize();
        let pos = match self.place {
            Place::At(v) => v - rot * self.point,
            _ => place.pos,
        };
        Rigid {
            pos: pos + self.by,
            rot,
        }
    }

    /// It lets go when it sets out: it was there without a way to it.
    pub fn left_at_once(&self, goal: usize, link: Rigid, (world, root): (&[Rigid], Rigid)) -> Now {
        Now::Back {
            goal,
            from: root.sees(self.carrier(world).then(link)),
            was: self.there(),
        }
    }
}
