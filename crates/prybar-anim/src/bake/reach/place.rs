use super::goal::held;
use super::solve::{bend, Want};
use super::{Goal, Limb, Now};
use crate::math::{along, Rigid};

impl Now {
    /// Bends a limb whose bones are in `world` as they are without it.
    /// Tells how far the end stays from its goal once it should be there.
    pub fn place(&self, limb: &Limb, world: &mut [Rigid], above: Rigid, t: f64) -> f64 {
        let own = world[limb.end()];
        let (end, sure) = match self {
            Now::Free => return 0.0,
            Now::Goes {
                goal, link, start, ..
            } => {
                let g = &limb.goals[*goal];
                let on = held(g.to, world).then(g.on);
                let k = g.there(t);
                let from = start.map_or(own, |s| on.then(s));
                let to = on.then(*link);
                let sure = if start.is_some() { 1.0 } else { k.min(1.0) };
                (g.way(on, (from, to), k), sure)
            }
            Now::Back { goal, from, .. } => {
                let k = limb.goals[*goal].left(t);
                (above.then(*from).toward(own, k), 1.0 - k)
            }
        };
        let roll = self.roll(limb, t);
        let off = bend(limb, world, &Want { end, sure, roll });
        match self {
            Now::Goes { goal, .. } if t >= limb.goals[*goal].from => off,
            // The straight way there may pass where it cannot be.
            _ => 0.0,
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
