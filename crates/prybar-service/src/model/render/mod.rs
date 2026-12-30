//! One model to a PNG, headless: the CPU renderer on the same material
//! search as the glTF export, so both show the same textures.

mod color;
pub(super) mod mark;
mod options;
pub(super) mod pick;
mod save;
pub(super) mod seq;

pub(super) use crate::model::open;
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
pub use color::background;
pub use options::{RenderOptions, BACKDROP};
use prybar_render::Report;
pub(super) use save::games;
pub use save::save_png;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// The encoded picture and what went into it.
#[derive(Debug, Clone)]
pub struct Rendered {
    pub png: Vec<u8>,
    pub report: Report,
}

#[derive(Debug, Clone, Serialize)]
pub struct RenderedFile {
    pub file: PathBuf,
    pub bytes: u64,
    pub report: Report,
}

/// Renders `arg` (a `.mdl` path or `<package>:<inner path>`). Missing
/// materials are drawn as a pink and black checker and listed in the
/// report; a bad option or a pick the model lacks is an error.
pub fn render(arg: &str, o: &RenderOptions) -> Result<Rendered> {
    Sources::check_override(o.with.as_deref())?;
    let mut ir = open(arg)?;
    let sources = Sources::for_model(arg, &games()).with_override(o.with.as_deref());
    let (sequence, notes) =
        seq::resolve(&mut ir, (o.sequence.as_deref(), o.no_includes), &sources)?;
    let opts = options::parsed(&ir, o, sequence)?;
    let mut tex = GltfTextures { sources: &sources };
    let mut r = prybar_render::render(&ir, &opts, &mut tex).map_err(|e| failure(arg, e))?;
    let png = r.image.png().map_err(|e| ServiceError::invalid(arg, e))?;
    r.report.notes.extend(notes);
    mark::qc(&ir, &mut r.report.markers);
    Ok(Rendered {
        png,
        report: r.report,
    })
}

/// [`render`], written to `out` (parent folders are created).
pub fn render_to(arg: &str, o: &RenderOptions, out: &Path) -> Result<RenderedFile> {
    let r = render(arg, o)?;
    save_png(out, &r.png)?;
    Ok(RenderedFile {
        file: out.to_owned(),
        bytes: r.png.len() as u64,
        report: r.report,
    })
}

/// The renderer's errors are option and pick mistakes (usage) except
/// two: a model with nothing to draw (no meshes, or no vertex with a
/// usable position) is bad input, a stopped drawing thread is ours.
pub(super) fn failure(arg: &str, e: String) -> ServiceError {
    if e.contains("no meshes") || e.contains("no vertex") {
        ServiceError::invalid(arg, e)
    } else if e.contains("drawing thread") {
        ServiceError::Tool(e)
    } else {
        ServiceError::Usage(e)
    }
}
