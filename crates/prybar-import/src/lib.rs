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

mod body;
mod error;
mod limits;
mod material;
mod mesh;
mod model;
mod origin;
mod parts;
mod read;
mod report;
mod skeleton;
mod space;
mod tree;

pub use error::Error;
pub use limits::{MAX_BODY_PARTS, MAX_BONES, MAX_LODS, MAX_MATERIALS, MAX_VERTICES};
pub use material::{clean as clean_name, Look, Map, Picture};
pub use model::import;
pub use origin::Origin;
pub use read::{Files, NoFiles};
pub use report::{ImportReport, Usage};
pub use space::Up;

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
}

/// An imported model.
#[derive(Debug, Clone)]
pub struct Import {
    pub ir: ModelIr,
    /// How each of the model's materials looks, in the same order.
    pub materials: Vec<Look>,
    /// The images they use.
    pub images: Vec<Picture>,
    pub report: ImportReport,
    pub origin: Origin,
    /// What our own export stored in the file, when it is still there.
    pub record: Option<Record>,
}
