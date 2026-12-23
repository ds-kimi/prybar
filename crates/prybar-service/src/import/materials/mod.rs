//! The `materials/` folder of an imported model: a VMT per material and
//! the VTFs they use.

mod picture;
mod surface;
mod textures;
mod vmt;

use std::path::{Path, PathBuf};

use prybar_import::Import;
use prybar_io::safe_join;
use serde::Serialize;

use super::Marks;
use crate::model::replace;
use crate::texture::Sources;
use crate::{Result, ServiceError};
use textures::Textures;

/// Where the files go, and what is already there for the game.
pub struct Target<'a> {
    /// `materials/` is made in it. Nothing is written anywhere else.
    pub out: &'a Path,
    /// Where the game finds materials: one that is there is kept.
    pub sources: &'a Sources,
    /// Write every material, also those the game has or people changed.
    pub overwrite: bool,
    /// What the last import into `out` wrote there.
    pub marks: &'a Marks,
}

impl Target<'_> {
    /// Writes a VMT to `path`; `false` when no file can have that name.
    fn write_vmt(&self, path: &str, data: &[u8]) -> Result<bool> {
        let Some(file) = safe_join(self.out, path) else {
            return Ok(false);
        };
        self.marks.note(path, data, false)?;
        let folder = file.parent().unwrap_or(self.out);
        std::fs::create_dir_all(folder).map_err(|e| ServiceError::io(folder, e))?;
        replace(&file, data)?;
        Ok(true)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Written,
    /// The game has it, or someone changed it in the output folder, with
    /// settings glTF cannot hold: left as it is.
    Kept,
    /// Neither the game nor the file has it.
    Missing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WrittenMaterial {
    pub name: String,
    pub status: Status,
    /// `materials/...vmt`.
    pub vmt: String,
    /// The folder or package a kept one is in, or was copied from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WrittenTexture {
    /// `materials/...vtf`.
    pub vtf: String,
    pub file: PathBuf,
    /// The image it was made from; `None` for a plain color.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub width: u32,
    pub height: u32,
    pub format: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct MaterialsReport {
    /// In the order of the model's materials.
    pub materials: Vec<WrittenMaterial>,
    pub textures: Vec<WrittenTexture>,
    pub warnings: Vec<String>,
    pub fixes: Vec<String>,
}

/// Writes the materials of `import` that the game does not have.
pub fn write_materials(import: &Import, to: &Target<'_>) -> Result<MaterialsReport> {
    let mut textures = Textures::new(import, to);
    let mut materials = Vec::new();
    for (material, look) in import.ir.materials.iter().zip(&import.materials) {
        materials.push(surface::write(&material.name, look, &mut textures)?);
    }
    Ok(MaterialsReport {
        materials,
        ..textures.report
    })
}
