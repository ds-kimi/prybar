//! Skins: which materials each skin family draws, the textures behind
//! them pulled out as PNG for editing, and the edited PNGs built back
//! into VTF and VMT files in an addon-layout folder.
//!
//! One flow for the GUI, CLI and MCP: [`report`] to look, [`extract`]
//! into a work folder, edit the PNGs in any editor, [`status`] to check
//! them ([`replace`] and [`revert`] change one without an editor),
//! [`apply`] to build. [`Watch`] tells a viewer which PNGs changed
//! while it shows them.

mod apply;
mod edit;
mod report;
mod status;
#[cfg(test)]
mod tests;
mod uv;
mod watch;
mod work;

pub use apply::{apply, header_of, ApplyMode, ApplyOptions, ApplyReport, Built, Skip};
pub use edit::{replace, revert, EditReport};
pub use report::{report, AlphaRole, SkinMaterial, SkinReport, SkinTexture, User, VtfFacts};
pub use status::{status, work_manifest, FileStatus, Level, Problem, SkinStatus};
pub use uv::template as uv_template;
pub use watch::Watch;
pub use work::{
    extract, ExtractOptions, ExtractReport, ExtractedFile, FamilyFiles, Manifest, Use,
    WorkMaterial, WorkTexture, MANIFEST,
};

use crate::texture::Sources;
use crate::Result;
use prybar_mdl::ModelIr;
use std::path::PathBuf;

/// Where a skin's model is read and its materials searched.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SkinOptions {
    /// Game folders searched after the model's own tree; `None` uses the
    /// configured games.
    pub game_dirs: Option<Vec<PathBuf>>,
}

/// The parsed model and the same material search render and export use,
/// so the textures pulled out are the ones those show.
fn open(arg: &str, o: &SkinOptions) -> Result<(ModelIr, Sources)> {
    let ir = crate::model::open(arg)?;
    let dirs = o.game_dirs.clone().unwrap_or_else(game_dirs);
    Ok((ir, Sources::for_model(arg, &dirs)))
}

/// The configured games; none when the config cannot be read, which only
/// means fewer textures found.
fn game_dirs() -> Vec<PathBuf> {
    crate::tools::config_get()
        .map(|c| c.games.into_iter().map(|g| g.game_dir).collect())
        .unwrap_or_default()
}

/// The report of a model already parsed, searched in `sources`: the
/// viewer has both open and should not read every game VPK again.
pub fn report_for(ir: &ModelIr, sources: &Sources, model: &str) -> SkinReport {
    report::build(ir, sources, model)
}

/// [`extract`] for a model already parsed, searched in `sources`.
pub fn extract_for(
    ir: &ModelIr,
    sources: &Sources,
    model: &str,
    dir: &std::path::Path,
    o: &ExtractOptions,
) -> Result<ExtractReport> {
    work::extract_with(ir, sources, model, dir, o)
}
