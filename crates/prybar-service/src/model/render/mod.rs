//! One model to a PNG, headless: the CPU renderer on the same material
//! search as the glTF export, so both show the same textures.

mod color;
mod pick;
mod save;
mod seq;

pub use color::background;
pub use save::save_png;

use crate::model::open;
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
use prybar_render::{Background, Options, Report};
use save::games;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct RenderOptions {
    /// Square image side in pixels (16 to 4096).
    pub size: u32,
    /// Degrees; 0 looks at the front of a Half-Life 2 character.
    pub yaw: f32,
    /// Degrees above the ground.
    pub pitch: f32,
    /// `<part>=<choice>`, each a name or an index.
    pub bodygroups: Vec<String>,
    pub skin: usize,
    pub lod: usize,
    /// Sequence name or index; bind pose when `None`.
    pub sequence: Option<String>,
    pub frame: f32,
    /// Views around the model (1 to 16) laid out as a contact sheet.
    pub grid: u32,
    /// Opaque RGBA background; transparent when `None`.
    pub background: Option<[u8; 4]>,
    /// Folder searched before the model's tree and the games (`--with`),
    /// to preview textures that are not packed yet.
    pub with: Option<PathBuf>,
    /// Do not look for `sequence` in the model's `$includemodel` files
    /// (`--no-includes`); by default a sequence the model lacks is.
    pub no_includes: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        let d = Options::default();
        Self {
            size: d.size,
            yaw: d.yaw,
            pitch: d.pitch,
            bodygroups: Vec::new(),
            skin: 0,
            lod: 0,
            sequence: None,
            frame: 0.0,
            grid: d.grid,
            background: None,
            with: None,
            no_includes: false,
        }
    }
}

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
    let (sequence, notes) = seq::resolve(&mut ir, o, &sources)?;
    let opts = Options {
        size: o.size,
        yaw: o.yaw,
        pitch: o.pitch,
        pick: pick::pick(&ir, &o.bodygroups, o.skin, o.lod)?,
        sequence,
        frame: o.frame,
        background: o
            .background
            .map_or(Background::Transparent, Background::Solid),
        grid: o.grid,
    };
    let mut tex = GltfTextures { sources: &sources };
    let mut r = prybar_render::render(&ir, &opts, &mut tex).map_err(|e| failure(arg, e))?;
    let png = r.image.png().map_err(|e| ServiceError::invalid(arg, e))?;
    r.report.notes.extend(notes);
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
fn failure(arg: &str, e: String) -> ServiceError {
    if e.contains("no meshes") || e.contains("no vertex") {
        ServiceError::invalid(arg, e)
    } else if e.contains("drawing thread") {
        ServiceError::Tool(e)
    } else {
        ServiceError::Usage(e)
    }
}
