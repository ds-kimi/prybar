//! Positions as numbers, without a picture: where things are, what is
//! at a spot of an exact view, how a point sits against the model, and
//! where its round openings are.

mod closest;
mod opening;
mod point;
mod probe;
mod run;
mod soup;

pub use opening::{Opening, Toward};
pub use point::{Nearest, Offset, PointReport};
pub use probe::{Hit, Probe, ProbeReport};
pub use run::measure;

use prybar_scene::mesh::Pick;
use serde::Serialize;

use crate::marker::{Focus, Kind, Mark, Marker};

/// What to measure. The pose is the bind pose or one frame of a
/// sequence, as for a render.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Measure {
    pub pick: Pick,
    pub sequence: Option<usize>,
    pub frame: f32,
    /// Positions of the model's own to list.
    pub show: Vec<Kind>,
    /// Points to check against the model.
    pub points: Vec<Mark>,
    /// Spots of exact views to look up.
    pub probes: Vec<Probe>,
    /// Look for round openings facing this way.
    pub openings: Option<Toward>,
    /// List the openings closest to this first.
    pub focus: Option<Focus>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Measured {
    /// Box around the posed vertices, Source units, Z up.
    pub bounds_min: [f32; 3],
    pub bounds_max: [f32; 3],
    pub sequence: Option<String>,
    pub frame: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<Marker>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<PointReport>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub probes: Vec<ProbeReport>,
    /// Candidates to check on a picture, not certainties.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub openings: Option<Vec<Opening>>,
    pub notes: Vec<String>,
}
