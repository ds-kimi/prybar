use glam::DVec3;

use crate::bake::chain::Chain;
use crate::math::Rigid;

impl Chain {
    /// From each bone to the next as `world` turns it, and on to the tip. A
    /// key that puts a bone somewhere tells where a pin has it, not how far
    /// it is from its neighbors: that is what `base` says.
    pub fn line(&self, world: &[Rigid], base: &[Rigid]) -> Vec<DVec3> {
        let one = |b: &[usize]| world[b[0]].rot * base[b[0]].sees(base[b[1]]).pos;
        let mut line: Vec<DVec3> = self.bones.windows(2).map(one).collect();
        line.extend(line.last().copied());
        line
    }
}
