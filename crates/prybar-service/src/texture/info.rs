//! What a VTF file is made of, without decoding its pixels.

use super::flag_names;
use crate::{Result, ServiceError};
use prybar_vtf::Header;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Header facts of one VTF: what a replacement must match to behave
/// like it in game.
#[derive(Debug, Clone, Serialize)]
pub struct TextureInfo {
    pub file: PathBuf,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub version: String,
    pub flags: u32,
    pub flag_names: Vec<String>,
    pub mips: u8,
    /// Above 1 for animated textures, cubemaps and volumes: those can
    /// be re-flagged but never re-encoded.
    pub frames: u32,
    pub faces: u32,
    pub depth: u32,
    pub bytes: u64,
}

/// Reads the header of the VTF file `file`; a file that is not a VTF is
/// bad input (exit 4).
pub fn texture_info(file: &Path) -> Result<TextureInfo> {
    let bytes = std::fs::read(file).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => ServiceError::NotFound(file.display().to_string()),
        _ => ServiceError::io(file, e),
    })?;
    let h = Header::parse(&bytes).map_err(|e| ServiceError::invalid(file.display(), e))?;
    Ok(TextureInfo {
        file: file.to_owned(),
        width: h.width,
        height: h.height,
        format: prybar_vtf::format_name(h.format_id).to_owned(),
        version: format!("7.{}", h.minor),
        flags: h.flags,
        flag_names: flag_names(h.flags),
        mips: h.mips.max(1),
        frames: h.frames,
        faces: h.faces,
        depth: h.depth,
        bytes: bytes.len() as u64,
    })
}
