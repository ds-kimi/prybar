//! Sequences: the other model's, except those the file changed.

mod merge;
mod remap;
mod room;
mod same;
mod told;
mod unused;

pub use merge::merge;
pub use same::same;

use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;

/// The rate the other model plays the sequence `name` at.
pub fn rate(like: &ModelIr, name: &str) -> Option<f32> {
    let mut all = like.sequences.iter();
    let at = all.position(|s| s.name.eq_ignore_ascii_case(name))?;
    pose::animation(like, at).map(pose::rate)
}
