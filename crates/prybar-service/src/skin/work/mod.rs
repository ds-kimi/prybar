//! The work folder: one PNG per texture grouped by skin family, a UV
//! template per material, and `skin.json` saying where each PNG goes.

mod files;
pub(crate) mod manifest;
mod naming;
pub(crate) mod png;

pub use manifest::{FamilyFiles, Manifest, Use, WorkMaterial, WorkTexture, MANIFEST};

use super::report::build;
use super::{AlphaRole, SkinOptions};
use crate::source::ModelRef;
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractOptions {
    /// Bump maps and masks too, not only the base textures.
    pub all_maps: bool,
    /// Extract again into a work folder: edited PNGs are replaced.
    pub overwrite: bool,
    pub source: SkinOptions,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExtractReport {
    pub dir: PathBuf,
    pub manifest: PathBuf,
    pub model: String,
    pub families: Vec<FamilyFiles>,
    pub files: Vec<ExtractedFile>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ExtractedFile {
    pub file: PathBuf,
    pub vtf: String,
    pub uses: Vec<Use>,
    pub alpha_role: AlphaRole,
    pub width: u32,
    pub height: u32,
    pub uv_template: Option<PathBuf>,
}

/// Writes the work folder for `arg` into `dir` (created when missing).
/// A folder holding anything but an earlier extract is refused, and an
/// earlier extract is only replaced with `overwrite`.
pub fn extract(arg: &str, dir: &Path, o: &ExtractOptions) -> Result<ExtractReport> {
    let (ir, sources) = super::open(arg, &o.source)?;
    // Absolute, so revert finds the model from any working folder.
    extract_with(&ir, &sources, &ModelRef::absolute(arg), dir, o)
}

pub(crate) fn extract_with(
    ir: &ModelIr,
    sources: &Sources,
    model: &str,
    dir: &Path,
    o: &ExtractOptions,
) -> Result<ExtractReport> {
    prepare(dir, o.overwrite)?;
    // What an earlier apply wrote stays ours after extracting again,
    // or the next apply would call those files foreign. Only `built` is
    // read: an old format or a rejected texture path, which extract is
    // about to replace anyway, must not lose that list.
    let built = std::fs::read(dir.join(MANIFEST)).ok();
    let built = (built.and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()))
        .and_then(|v| serde_json::from_value(v.get("built")?.clone()).ok())
        .unwrap_or_default();
    let rep = build(ir, sources, model);
    let mut out = files::Out::new(dir, sources, o.all_maps, &rep);
    out.man.built = built;
    for f in 0..rep.families.len() {
        out.family(ir, &rep, f)?;
    }
    manifest::write(dir, &out.man)?;
    let mut notes = rep.notes.clone();
    notes.append(&mut out.notes);
    Ok(report(dir, out.man, notes))
}

fn prepare(dir: &Path, overwrite: bool) -> Result<()> {
    let has_manifest = dir.join(MANIFEST).is_file();
    let busy = std::fs::read_dir(dir).is_ok_and(|mut d| d.next().is_some());
    let shown = dir.display();
    let why = match (has_manifest, overwrite, busy) {
        (true, false, _) => format!(
            "{shown} is already a skin work folder; pass overwrite to extract again \
             (edited PNGs there are replaced)"
        ),
        (false, _, true) => format!("{shown} is not empty; extract into a new or empty folder"),
        _ => return std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e)),
    };
    Err(ServiceError::Usage(why))
}

fn report(dir: &Path, man: Manifest, notes: Vec<String>) -> ExtractReport {
    let files = (man.textures.iter())
        .map(|t| ExtractedFile {
            file: dir.join(&t.file),
            vtf: t.vtf.clone(),
            uses: t.uses.clone(),
            alpha_role: t.alpha_role,
            width: t.original.width,
            height: t.original.height,
            uv_template: t.uv_template.as_ref().map(|u| dir.join(u)),
        })
        .collect();
    ExtractReport {
        dir: dir.to_owned(),
        manifest: dir.join(MANIFEST),
        model: man.model,
        families: man.families,
        files,
        notes,
    }
}
