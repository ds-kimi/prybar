use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;

use super::bones::place;
use crate::math::Rigid;
use crate::MAX_BONES;

/// Enough to see what goes with what, and cheap for a model with
/// hundreds of sequences.
const MOST: usize = 400;

/// The model in poses spread over all its sequences.
pub struct Shown {
    pub poses: Vec<Vec<Rigid>>,
    /// The sequence of each.
    pub of: Vec<usize>,
}

impl Shown {
    pub fn new(ir: &ModelIr) -> Self {
        let (mut poses, mut of) = (Vec::new(), Vec::new());
        // Layers are no poses of their own.
        let plays = |s: &usize| pose::layer(ir, *s).is_none() && !ir.bones.is_empty();
        let seqs = (0..ir.sequences.len()).filter(plays);
        let all = seqs.filter_map(|s| Some((s, pose::animation(ir, s)?.frames.len())));
        let all: Vec<(usize, usize)> = all.filter(|a| a.1 > 0).collect();
        let total: usize = all.iter().map(|a| a.1.min(pose::MAX_FRAMES)).sum();
        let step = total.div_ceil(MOST).max(1);
        let most = if ir.bones.len() > MAX_BONES { 0 } else { MOST };
        let mut before = 0usize;
        for (seq, count) in all {
            // One stride through all of them, or the last would get none.
            let count = count.min(pose::MAX_FRAMES);
            let first = before.next_multiple_of(step) - before;
            before += count;
            for frame in (first..count).step_by(step) {
                if poses.len() < most {
                    let locals = pose::sample(ir, seq, frame as f32);
                    poses.push(place(ir, &locals.unwrap_or_default()));
                    of.push(seq);
                }
            }
        }
        Shown { poses, of }
    }

    /// Bone `a` seen from bone `b` (from the model without one) in each.
    pub fn seen(&self, a: usize, b: Option<usize>) -> Vec<Rigid> {
        let one = |p: &Vec<Rigid>| b.map_or(p[a], |b| p[b].sees(p[a]));
        self.poses.iter().map(one).collect()
    }
}
