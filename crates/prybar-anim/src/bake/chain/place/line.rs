use glam::DVec3;

use crate::bake::chain::Chain;

impl Chain {
    /// From each bone to the next, and on to the tip, where `own` has them. A
    /// key that puts a bone somewhere tells where a pin has it, not how far
    /// it is from its neighbors: `slip` is how far such keys took each bone.
    /// The tip in `own` is put where this has it.
    pub fn line(&self, own: &mut [DVec3], slip: &[DVec3]) -> Vec<DVec3> {
        let still = self.bones.iter().zip(&*own).map(|(&b, own)| *own - slip[b]);
        let still: Vec<DVec3> = still.collect();
        let mut line: Vec<DVec3> = still.windows(2).map(|w| w[1] - w[0]).collect();
        line.extend(line.last().copied());
        if let ([.., last, tip], Some(way)) = (own, line.last()) {
            *tip = *last + *way;
        }
        line
    }
}
