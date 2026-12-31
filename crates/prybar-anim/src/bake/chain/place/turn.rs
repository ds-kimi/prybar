use glam::{DQuat, DVec3};

use crate::bake::chain::Chain;
use crate::math::{arc, Rigid};

impl Chain {
    /// Puts each bone at its point, turned along the row. `was` and what it
    /// gives is the turn of the first. `line` is what [`Chain::line`] says.
    pub fn turn(
        &self,
        world: &mut [Rigid],
        line: &[DVec3],
        at: &[DVec3],
        was: Option<DQuat>,
    ) -> DQuat {
        let first = first(line[0], at[1] - at[0], was);
        let mut turn = first;
        for (i, &b) in self.bones.iter().enumerate() {
            let more = arc(turn * line[i], at[i + 1] - at[i]);
            turn = (more * turn).normalize();
            world[b] = Rigid {
                pos: at[i],
                rot: (turn * world[b].rot).normalize(),
            };
        }
        first
    }
}

/// The shortest turn, but hanging opposite to its own pose any side is as
/// short: there it goes on from how it was turned, or it would spin.
fn first(own: DVec3, to: DVec3, was: Option<DQuat>) -> DQuat {
    let short = arc(own, to);
    let Some(was) = was else {
        return short;
    };
    let same = own.normalize_or_zero().dot(to.normalize_or_zero());
    let k = ((same + 0.98) / 0.48).clamp(0.0, 1.0);
    let on = (arc(was * own, to) * was).normalize();
    on.lerp(short, k * k * (3.0 - 2.0 * k)).normalize()
}
