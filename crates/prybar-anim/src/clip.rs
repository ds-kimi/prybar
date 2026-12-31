use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;

use crate::math::Rigid;
use crate::rig::bones::place;
use crate::{Baked, MAX_BONES};

/// The frames of one animation, every bone in the model.
#[derive(Debug, Clone)]
pub struct Clip {
    pub fps: f64,
    pub looping: bool,
    pub(crate) world: Vec<Vec<Rigid>>,
}

impl Clip {
    /// Sequence `seq` of `ir`. `None` for a layer, which is no pose of its
    /// own, and for one without frames.
    pub fn of(ir: &ModelIr, seq: usize) -> Option<Self> {
        let anim = pose::animation(ir, seq)?;
        let count = anim.frames.len().min(pose::MAX_FRAMES);
        let fine = count > 0 && (1..=MAX_BONES).contains(&ir.bones.len());
        if !fine || pose::layer(ir, seq).is_some() {
            return None;
        }
        let frame = |f: usize| pose::frame(&ir.bones, anim, f, false).unwrap_or_default();
        Some(Self {
            fps: f64::from(pose::rate(anim)),
            looping: ir.sequences.get(seq)?.flags & 1 != 0,
            world: (0..count).map(|f| place(ir, &frame(f))).collect(),
        })
    }

    /// What a spec made on `ir`.
    pub fn baked(ir: &ModelIr, baked: &Baked) -> Self {
        Self {
            fps: baked.fps,
            looping: baked.looping,
            world: baked
                .frames
                .iter()
                .map(|f: &Vec<Pose>| place(ir, f))
                .collect(),
        }
    }

    pub fn seconds(&self) -> f64 {
        self.world.len().saturating_sub(1) as f64 / self.fps
    }

    /// Bone `i` seen from `on` (from the model without one) in each frame.
    pub(crate) fn seen(&self, i: usize, on: Option<usize>) -> Vec<Rigid> {
        let one = |f: &Vec<Rigid>| on.map_or(f[i], |on| f[on].sees(f[i]));
        self.world.iter().map(one).collect()
    }
}
