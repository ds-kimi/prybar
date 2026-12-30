//! Positions worth marking on a picture or listing for an agent, all in
//! model space and in the pose drawn.

mod build;
mod find;
mod hitbox;
mod kind;
mod own;
mod parse;
mod skeleton;

pub use find::resolve;
pub use kind::Kind;
pub use parse::point;

use glam::Vec3;
use prybar_mdl::ir::Mat3x4;
use serde::Serialize;

use crate::view::Angle;

/// More would bury the picture and the report; a hostile file can claim
/// far more than any model has.
pub const MAX_MARKERS: usize = 512;

/// A point of the caller's own.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub name: String,
    pub position: [f32; 3],
    /// Bone to give the position relative to.
    pub bone: Option<String>,
    /// The way its forward axis points: a side of the model.
    pub aim: Option<Angle>,
}

/// What to center a view on.
#[derive(Debug, Clone, PartialEq)]
pub enum Focus {
    Point([f32; 3]),
    /// A mark, attachment, `origin` or bone.
    Named(String),
}

/// One position. Numbers are rounded to 1/10000 unit.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Marker {
    /// From 1; what the picture shows when there are too many names.
    pub id: usize,
    pub name: String,
    pub kind: Kind,
    /// Model space, Source units, Z up.
    pub position: [f32; 3],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bone: Option<String>,
    /// The position in the space of `bone`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local: Option<[f32; 3]>,
    /// Unit vectors of its own X (forward), Y (left) and Z (up).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axes: Option<[[f32; 3]; 3]>,
    /// Edge lengths of a box; `position` is its middle.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<[f32; 3]>,
    /// The QC line that puts an attachment here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qc: Option<String>,
    /// Full transform in the space of `bone`, for the QC line.
    #[serde(skip)]
    pub transform: Option<Mat3x4>,
    /// Corners of a box, bit 0 of the index for x, 1 for y, 2 for z.
    #[serde(skip)]
    pub(crate) corners: Option<[Vec3; 8]>,
    /// Where the line from the parent bone starts.
    #[serde(skip)]
    pub(crate) parent: Option<Vec3>,
}

/// Rounded for reading; a negated 0 would print as `-0.0`.
pub(crate) fn tidy(v: Vec3) -> [f32; 3] {
    v.to_array().map(|c| {
        let r = (f64::from(c) * 1e4).round() / 1e4;
        r as f32 + 0.0
    })
}
