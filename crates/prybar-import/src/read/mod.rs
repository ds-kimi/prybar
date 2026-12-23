//! The container, the JSON and the binary data behind it. Everything
//! here is checked against the bytes that exist before it is used.

mod accessor;
mod component;
mod container;
mod dense;
mod json;
mod motion;
mod percent;
mod surface;
mod uri;

pub use accessor::Accessor;
pub use json::{Gltf, Mesh, Node, Primitive, Skin};
pub use motion::{Animation, Channel, Sampler as KeySampler};
pub use surface::{Image, Material, TextureRef};
pub use uri::{load, Files, NoFiles, MAX_BYTES};

use std::rc::Rc;

use prybar_gltf::convention::MAX_NAME;

use crate::report::ImportReport;
use crate::Error;

/// A parsed file with its buffers loaded.
pub struct Doc {
    pub gltf: Gltf,
    pub buffers: Vec<Rc<[u8]>>,
}

impl Doc {
    /// The bytes of buffer view `index`, if they are all there.
    pub fn view(&self, index: usize) -> Option<&[u8]> {
        let view = self.gltf.buffer_views.get(index)?;
        let end = view.byte_offset.checked_add(view.byte_length)?;
        self.buffers.get(view.buffer)?.get(view.byte_offset..end)
    }
}

/// Geometry in these is unreadable without a decoder.
const COMPRESSED: [&str; 3] = [
    "KHR_draco_mesh_compression",
    "EXT_meshopt_compression",
    "KHR_meshopt_compression",
];
/// Required extensions that change nothing the import reads, or that it
/// reads. `KHR_materials_*` is accepted as a family.
const HARMLESS: [&str; 3] = [
    "KHR_mesh_quantization",
    "KHR_texture_transform",
    "KHR_lights_punctual",
];

pub fn open(data: &[u8], files: &mut dyn Files, report: &mut ImportReport) -> Result<Doc, Error> {
    let (json, bin) = container::split(data)?;
    let gltf: Gltf = serde_json::from_slice(json)
        .map_err(|e| Error::invalid(format!("Not a valid glTF: {e}")))?;
    let names = gltf.nodes.iter().map(|n| &n.name);
    let names = names.chain(gltf.meshes.iter().map(|m| &m.name));
    let mut names = names.chain(gltf.materials.iter().map(|m| &m.name));
    if names.any(|n| n.len() > MAX_NAME) {
        let why = format!("A name in the file is over {MAX_NAME} bytes long");
        return Err(Error::Invalid(why));
    }
    let version = &gltf.asset.version;
    if !version.starts_with("2.") {
        let why = format!("glTF version {version:?} is not supported, export glTF 2.0");
        return Err(Error::Invalid(why));
    }
    for ext in &gltf.extensions_required {
        if COMPRESSED.contains(&ext.as_str()) {
            let why =
                format!("The meshes are compressed ({ext}): export again without compression");
            return Err(Error::Invalid(why));
        }
        if !HARMLESS.contains(&ext.as_str()) && !ext.starts_with("KHR_materials_") {
            report.warn(format!("The file needs {ext}, which prybar does not read"));
        }
    }
    let buffers = uri::buffers(&gltf, bin, files)?;
    Ok(Doc { gltf, buffers })
}
