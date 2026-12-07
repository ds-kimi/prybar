//! Changing one work PNG without an image editor: replace it with
//! another picture, or put the extracted original back.

use super::work::manifest::{self, WorkTexture};
use super::work::png;
use super::SkinOptions;
use crate::texture::{load_image, Sources};
use crate::{Result, ServiceError};
use serde::Serialize;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct EditReport {
    /// The work PNG that was written.
    pub file: PathBuf,
    pub vtf: String,
    pub width: u32,
    pub height: u32,
    /// The PNG now matches what extract wrote.
    pub original: bool,
}

/// Writes `image` (PNG, TGA, JPEG, BMP or VTF) as the work PNG `file`
/// (as listed in `skin.json`, e.g. `skin0/body.png`). Size problems are
/// left to `status`, as for a PNG saved by an editor.
pub fn replace(dir: &Path, file: &str, image: &Path) -> Result<EditReport> {
    let t = listed(dir, file)?;
    let img = load_image(image)?;
    let bytes = png::encode(&img)?;
    let original = png::hash(&bytes) == t.hash;
    save(dir, &t, &bytes)?;
    #[rustfmt::skip]
    return Ok(EditReport { file: dir.join(&t.file), vtf: t.vtf, width: img.width, height: img.height, original });
}

/// Writes the work PNG `file` again from the texture it was extracted
/// from, found the way extract found it.
pub fn revert(dir: &Path, file: &str, o: &SkinOptions) -> Result<EditReport> {
    let t = listed(dir, file)?;
    let model = manifest::read(dir)?.model;
    let dirs = o.game_dirs.clone().unwrap_or_else(super::game_dirs);
    let sources = Sources::for_model(&model, &dirs);
    let found = sources.read(&t.vtf)?;
    let found = found.ok_or_else(|| ServiceError::NotFound(format!("{} for {model}", t.vtf)))?;
    let vtf = prybar_vtf::Vtf::parse(found.bytes).map_err(|e| ServiceError::invalid(&t.vtf, e))?;
    let img = vtf
        .decode(0)
        .map_err(|e| ServiceError::invalid(&t.vtf, e))?;
    let bytes = png::encode(&img)?;
    let original = png::hash(&bytes) == t.hash;
    save(dir, &t, &bytes)?;
    #[rustfmt::skip]
    return Ok(EditReport { file: dir.join(&t.file), vtf: t.vtf, width: img.width, height: img.height, original });
}

/// The manifest entry of `file`; only listed files are ever written, so
/// a name cannot reach outside the work folder.
fn listed(dir: &Path, file: &str) -> Result<WorkTexture> {
    let man = manifest::read(dir)?;
    let norm = file.replace('\\', "/");
    let t = man.textures.into_iter().find(|t| t.file == norm);
    let t = t.ok_or_else(|| {
        ServiceError::NotFound(format!("{file} is not a work file of {}", dir.display()))
    })?;
    let inside = Path::new(&t.file)
        .components()
        .all(|c| matches!(c, Component::Normal(_)));
    match inside {
        true => Ok(t),
        false => Err(ServiceError::invalid(
            &t.file,
            "path leaves the work folder",
        )),
    }
}

/// Written beside and renamed over, so a viewer polling the file never
/// reads it half-written.
fn save(dir: &Path, t: &WorkTexture, bytes: &[u8]) -> Result<()> {
    let path = dir.join(&t.file);
    let tmp = path.with_extension("png.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| ServiceError::io(&tmp, e))?;
    std::fs::rename(&tmp, &path).map_err(|e| ServiceError::io(&path, e))
}
