//! A spec on a model as one pose per frame.
//!
//! Every bone is where its base pose, its parent or the bone it follows
//! puts it, and its keys move it from there. Bones are placed in the
//! order they depend on each other, so a key on a gun carries what
//! follows it.

mod base;
mod chain;
mod finish;
mod frames;
mod hold;
mod key;
mod local;
mod names;
mod plan;
mod reach;
mod settle;
mod shape;
mod stored;

use glam::DQuat;
use prybar_mdl::ir::{ModelIr, Pose};

use crate::{math::Rigid, Error, Source, Spec, MAX_BONES};
pub(crate) use local::under_parents;
pub(crate) use names::Names;
use plan::Plan;
pub(crate) use reach::{rides, two};

/// An animation ready to be written, as a sequence of the model.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Baked {
    pub name: String,
    pub fps: f64,
    pub looping: bool,
    /// Every bone relative to its parent, roots in model space, as
    /// `prybar_scene::pose::store` takes them.
    pub frames: Vec<Vec<Pose>>,
    /// What is likely not meant, for whoever wrote the spec.
    pub warnings: Vec<String>,
    /// What became of the skeleton when the base is a BVH file.
    pub source: Option<Source>,
}

impl Baked {
    /// Seconds from the first frame to the last.
    pub fn seconds(&self) -> f64 {
        self.frames.len().saturating_sub(1) as f64 / self.fps
    }
}

pub fn bake(ir: &ModelIr, spec: &Spec) -> Result<Baked, Error> {
    if ir.bones.is_empty() {
        return Err(Error::Model("The model has no bones to move".into()));
    }
    if ir.bones.len() > MAX_BONES {
        let n = ir.bones.len();
        let why = format!("The model has {n} bones, at most {MAX_BONES} can be animated");
        return Err(Error::Model(why));
    }
    spec.check()?;
    let mut plan = Plan::new(ir, spec)?;
    let frames = finish::finished(&mut plan)?;
    let own = frames.iter().map(|f| under_parents(&ir.bones, f));
    let own: Vec<_> = own.collect();
    Ok(Baked {
        name: spec.name.clone(),
        fps: plan.length.fps,
        looping: spec.looping,
        frames: rounded(&own),
        warnings: plan.warnings,
        source: match plan.base {
            base::Base::Clip { clip, .. } => Some(clip.source),
            _ => None,
        },
    })
}

/// Rounded far below what a model file can hold, so the last digit, which
/// may differ between systems, does not reach a file. A turn keeps the
/// sign of the frame before: both signs are the same turn, but not to
/// whoever blends the two.
fn rounded(frames: &[Vec<Rigid>]) -> Vec<Vec<Pose>> {
    let mut last: Vec<DQuat> = frames
        .first()
        .map_or(Vec::new(), |f| f.iter().map(|r| r.rot).collect());
    // Adding zero turns -0 into 0.
    let round = |v: f64| ((v * 1e6).round() / 1e6 + 0.0) as f32;
    let one = |(r, last): (&Rigid, &mut DQuat)| {
        let quat = if last.dot(r.rot) < 0.0 { -r.rot } else { r.rot };
        *last = quat;
        Pose {
            position: r.pos.to_array().map(round),
            quat: quat.to_array().map(round),
        }
    };
    let each = frames.iter();
    each.map(|f| f.iter().zip(&mut last).map(one).collect())
        .collect()
}
