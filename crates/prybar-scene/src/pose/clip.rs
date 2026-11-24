use glam::Mat4;
use prybar_mdl::ir::{Bone, ModelIr, Pose};

use super::{animation, blend, compose, inverse_bind, locals, parent, span, MAX_FRAMES};

/// `STUDIO_LOOPING` on a sequence.
const LOOPING: i32 = 0x0001;

/// One sequence ready to play: parent-space poses for every frame,
/// blended and composed the same way as [`super::sample`] so the
/// viewport, export and render never disagree.
#[derive(Debug, Clone)]
pub struct Clip {
    pub fps: f32,
    pub looping: bool,
    frames: Vec<Vec<Pose>>,
    bones: Vec<Bone>,
    inverse: Vec<Mat4>,
    pub parents: Vec<Option<usize>>,
}

impl Clip {
    /// `None` when the sequence has no decoded frames (data in a missing
    /// `.ani`, or no bones), so the caller can say so instead of playing.
    pub fn new(ir: &ModelIr, seq: usize) -> Option<Self> {
        let s = ir.sequences.get(seq)?;
        let a = animation(ir, seq)?;
        if a.frames.is_empty() || ir.bones.is_empty() {
            return None;
        }
        let frames = a.frames.iter().take(MAX_FRAMES);
        let fps = if a.fps.is_finite() && a.fps > 0.0 {
            a.fps.min(240.0)
        } else {
            30.0
        };
        Some(Self {
            fps,
            looping: s.flags & LOOPING != 0,
            frames: frames.map(|f| locals(&ir.bones, f)).collect(),
            bones: ir.bones.clone(),
            inverse: ir
                .bones
                .iter()
                .map(|b| inverse_bind(&b.pose_to_bone))
                .collect(),
            parents: ir
                .bones
                .iter()
                .enumerate()
                .map(|(i, b)| parent(b, i))
                .collect(),
        })
    }

    /// Seconds from the first to the last frame; never zero.
    pub fn duration(&self) -> f32 {
        self.frames.len().saturating_sub(1).max(1) as f32 / self.fps
    }

    /// Bone-to-model matrices at `t` seconds, blended between the two
    /// nearest frames so slow motion stays smooth.
    pub fn at(&self, t: f32) -> Vec<Mat4> {
        let Some((i, j, k)) = span(t * self.fps, self.frames.len()) else {
            return compose(&self.bones, &[]);
        };
        let (a, b) = (&self.frames[i], &self.frames[j]);
        let poses: Vec<Pose> = a.iter().zip(b).map(|(a, b)| blend(*a, *b, k)).collect();
        compose(&self.bones, &poses)
    }

    /// Model-to-posed matrices: what each vertex weight applies.
    pub fn skinning(&self, world: &[Mat4]) -> Vec<Mat4> {
        world
            .iter()
            .zip(&self.inverse)
            .map(|(w, i)| *w * *i)
            .collect()
    }
}
