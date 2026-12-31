//! The motion of a BVH file on another body: other names, other sizes,
//! another pose at rest.
//!
//! What a joint turns away from its rest, the bone it stands for turns away
//! from its own. Legs then bend a little so the feet are where the file has
//! them, in the size of the model.

mod body;
mod clip;
mod crooked;
mod legs;
mod pairs;
mod place;
mod rest;
mod seed;
mod size;
mod turns;
mod work;

pub(crate) use clip::{clip, Clip};
pub use pairs::takes_motion;

use serde::Serialize;

/// What became of the skeleton of a file.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Source {
    /// Which joint moves each bone. Two joints with `+`: something between.
    pub bones: std::collections::BTreeMap<String, String>,
    /// Bones of the body that no joint moves. They stay as in the bind pose
    /// on the bone above, as fingers do.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub still: Vec<String>,
    /// Joints that move nothing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unused: Vec<String>,
    /// How far the body goes over the ground from start to end, in units,
    /// and how fast on average. With `in_place` that is taken off.
    pub travel: f64,
    pub speed: f64,
}
