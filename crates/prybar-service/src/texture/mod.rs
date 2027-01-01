//! Finds a model's materials and their base textures, and decodes them.
//!
//! The engine searches the model's folder tree, the package it came from,
//! then every mounted game; previews follow the same order so what shows
//! is what the game would draw.

mod encode;
mod export;
mod gltf;
mod info;
mod iris;
mod lookup;
mod patch;
mod roots;
mod sources;
mod vmt;
mod vmt_file;

pub(crate) use encode::decode_image;
pub use encode::{
    edit_vtf_flags, encode_file, encode_image, flag_names, load_image, nearest_pot, resize_pot,
    write_file, EncodeReport, EncodeSettings, Encoded, FlagEdit, FlagsReport, FormatChoice,
};
pub use export::{export_file, export_image, export_material, TextureReport};
pub use gltf::GltfTextures;
pub use info::{texture_info, TextureInfo};
pub(crate) use lookup::find_vmt;
pub use lookup::{materials, MaterialReport};
pub(crate) use patch::{chain_with_paths, get as patch_get, Broken};
pub(crate) use roots::{file as file_in, game_vpks, tree_root};
pub use sources::{Found, Located, Place, Sources};
pub(crate) use vmt::truthy;
pub use vmt::{base_texture, set as vmt_set};
pub use vmt_file::{edit_vmt_file, VmtChange, VmtEdit, VmtEditReport};

use crate::{Result, ServiceError};

/// Decodes `vtf` at mip `level` and keeps the file facts for display.
#[derive(Debug, Clone)]
pub struct Texture {
    pub path: String,
    pub location: String,
    pub format: &'static str,
    pub mips: u8,
    pub image: prybar_vtf::Image,
}

/// Reads and decodes `materials/<name>.vtf` from the first source holding it.
pub fn texture(sources: &Sources, name: &str, level: u8) -> Result<Texture> {
    let path = format!("materials/{}.vtf", normalize(name));
    let found = sources
        .read(&path)?
        .ok_or_else(|| ServiceError::NotFound(path.clone()))?;
    let vtf = prybar_vtf::Vtf::parse(found.bytes).map_err(|e| ServiceError::invalid(&path, e))?;
    let level = level.min(vtf.header.mips.saturating_sub(1));
    let image = vtf
        .decode(level)
        .map_err(|e| ServiceError::invalid(&path, e))?;
    Ok(Texture {
        path,
        location: found.location,
        format: vtf.format_name(),
        mips: vtf.header.mips.max(1),
        image,
    })
}

/// Engine paths are case-insensitive with either slash; lookups use one form.
pub(crate) fn normalize(name: &str) -> String {
    let p = name.trim().replace('\\', "/").to_ascii_lowercase();
    // `$cdmaterials` ends with a slash and names are joined after it.
    // `..` pops a folder but never past the root, and drive letters are
    // dropped: names come from files and must not reach outside the
    // search roots.
    let mut parts: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            ".." => _ = parts.pop(),
            "" | "." => {}
            s if s.contains(':') => {}
            s => parts.push(s),
        }
    }
    let p = parts.join("/");
    let p = p.as_str();
    p.strip_suffix(".vtf")
        .or(p.strip_suffix(".vmt"))
        .unwrap_or(p)
        .to_owned()
}
