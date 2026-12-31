use serde::Deserialize;

use super::{turns::turns, Axis};

/// Where one bone is at one time. Amounts count from the pose the bone
/// would have without keys, not from the key before.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub t: f64,
    pub bone: String,
    /// How it gets here from the key before.
    #[serde(default)]
    pub ease: Ease,
    #[serde(default, deserialize_with = "turns")]
    pub turn: Vec<Turn>,
    /// Units along the axes.
    #[serde(rename = "move")]
    pub by: Option<[f64; 3]>,
    /// A position instead of an amount, in the model unless `in` says
    /// another space.
    pub at: Option<[f64; 3]>,
    /// What gets to `at` instead of the bone itself, in its own axes: the
    /// tip of a blade.
    pub point: Option<[f64; 3]>,
    /// Places on the way from the key before to `at`, in the same axes.
    #[serde(default)]
    pub through: Vec<[f64; 3]>,
    /// Whose axes: `model`, `parent` or a bone. The bone's own when absent.
    #[serde(rename = "in")]
    pub space: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub axis: Axis,
    pub deg: f64,
}

/// A direction of a bone, and where that points.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Face {
    pub axis: Axis,
    pub to: Axis,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Ease {
    Linear,
    /// Starts slowly.
    In,
    /// Ends slowly.
    Out,
    #[default]
    InOut,
    /// Waits, then jumps.
    Hold,
    /// Fast, a little too far, and back.
    Snap,
}
