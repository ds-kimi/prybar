//! glTF 2.0 reader: a model made or edited in Blender (or any other
//! exporter) as the [`ModelIr`] the SMD and QC writers read.
//!
//! It undoes what `prybar-gltf` writes, through the same
//! [`convention`](prybar_gltf::convention), and accepts files that never
//! saw prybar: node transforms are always applied, then glTF's Y up
//! meters become Source's Z up inches. Input is untrusted: every index
//! and accessor is checked, work is capped, nothing panics.
//!
//! Pure: the file's own bytes come in, other files it names are asked
//! for through [`Files`], and nothing is written.

mod anim;
mod attach;
mod body;
mod error;
mod flex;
mod like;
mod limits;
mod material;
mod mesh;
mod model;
mod origin;
mod parts;
mod physics;
mod qc;
mod read;
mod report;
mod skeleton;
mod space;
mod tree;
mod union;

pub use error::Error;
pub use limits::{
    MAX_BODY_PARTS, MAX_BONES, MAX_CONTROLLERS, MAX_FLEXES, MAX_LODS, MAX_MATERIALS, MAX_SEQUENCES,
    MAX_VERTICES,
};
pub use material::{clean as clean_name, Look, Map, Picture};
pub use model::import;
pub use origin::Origin;
pub use physics::DEFAULT_MASS;
pub use qc::{Output, Qc};
pub use read::{Files, NoFiles};
pub use report::{ImportReport, Usage};
pub use space::Up;

use std::collections::HashMap;
use std::sync::Arc;

use prybar_gltf::convention::Record;
use prybar_gltf::Units;
use prybar_mdl::ModelIr;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    /// Name of the file without extension: the model's name when neither
    /// `name` nor the file gives one.
    pub stem: String,
    /// `$modelname`, over the one an export recorded.
    pub name: Option<String>,
    /// Unit of the file, over the one an export recorded (else meters).
    pub units: Option<Units>,
    /// Extra scale, for files made at another size.
    pub scale: Option<f64>,
    pub up: Up,
    /// Frames per second of the animations, when neither the export nor
    /// `like` says.
    pub fps: Option<f32>,
    /// The same by sequence name in lower case, over `fps`: see
    /// [`Qc::rates`].
    pub rates: HashMap<String, f32>,
    /// A model to take what glTF cannot hold from.
    pub like: Option<Arc<ModelIr>>,
    /// `like` with the sequences of its `$includemodel` files after its
    /// own. An export that lost its record holds them like its own; they
    /// stay in those files.
    pub shared: Option<Arc<ModelIr>>,
}

/// An imported model.
#[derive(Debug, Clone)]
pub struct Import {
    pub ir: ModelIr,
    /// Its shape keys as the file names them, before the other model's
    /// names and those a rule can hold; for a QC to find its own.
    pub flex_names: Vec<String>,
    /// How each of the model's materials looks, in the same order.
    pub materials: Vec<Look>,
    /// The images they use.
    pub images: Vec<Picture>,
    pub report: ImportReport,
    /// Whether the only sequence is a bind pose made up because studiomdl
    /// wants one.
    pub made_idle: bool,
    pub origin: Origin,
    /// What our own export stored in the file, when it is still there.
    pub record: Option<Record>,
}
