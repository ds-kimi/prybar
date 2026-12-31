use super::solve::bend;
use super::{Goal, Limb, Now};
use crate::math::{along, Rigid};

impl Now {
    /// Bends a limb whose bones are in `world` as they are without it, and
    /// in `base` as long as they should be. Tells how far the end stays from
    /// its goal once it should be there.
    pub fn place(&self, limb: &Limb, world: &mut [Rigid], base: &[Rigid], t: f64) -> f64 {
        let (root, own) = (world[limb.joints[0]], world[limb.end()]);
        let (end, there) = match self {
            Now::Free => return 0.0,
            Now::Goes {
                goal, link, start, ..
            } => {
                let g = &limb.goals[*goal];
                let on = g.carrier(world);
                let from = start.map_or(own, |s| on.then(s));
                let to = on.then(*link);
                (g.way(on, (from, to), g.along(t, g.from)), t >= g.from)
            }
            Now::Back { goal, from, .. } => {
                let k = limb.goals[*goal].left(t);
                (root.then(*from).toward(own, k), false)
            }
        };
        let off = bend(limb, (world, base), end, self.bent(limb, t));
        // The straight way there may pass where it cannot be.
        if there {
            off
        } else {
            0.0
        }
    }
}

impl Goal {
    /// `k` of the way between two places, through the points given for it.
    /// `on` carries those.
    fn way(&self, on: Rigid, (from, to): (Rigid, Rigid), k: f64) -> Rigid {
        let straight = from.toward(to, k);
        if self.through.is_empty() {
            return straight;
        }
        let tip = |r: Rigid| r.pos + r.rot * self.point;
        let mut way = vec![tip(from)];
        way.extend(self.through.iter().map(|&v| on.pos + on.rot * v));
        way.push(tip(to));
        Rigid {
            pos: along(&way, k) - straight.rot * self.point,
            rot: straight.rot,
        }
    }
}
