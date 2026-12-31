//! One model to a PNG, headless: the CPU renderer on the same material
//! search as the glTF export, so both show the same textures.

mod color;
pub(super) mod mark;
mod motion;
mod options;
pub(super) mod pick;
mod save;
pub(super) mod seq;

pub(super) use crate::model::open;
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
pub use color::background;
pub(super) use motion::film;
pub use motion::MotionOptions;
pub use options::{RenderOptions, BACKDROP};
use prybar_mdl::ir::ModelIr;
use prybar_render::{Report, Take};
pub(super) use save::games;
pub use save::{render_to, save_png, written};
use serde::Serialize;
use std::path::PathBuf;

/// The encoded picture and what went into it.
#[derive(Debug, Clone)]
pub struct Rendered {
    pub png: Vec<u8>,
    /// The GIF, when `motion.gif` asks for one.
    pub gif: Option<Vec<u8>>,
    pub report: Report,
}

#[derive(Debug, Clone, Serialize)]
pub struct RenderedFile {
    pub file: PathBuf,
    pub bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gif: Option<PathBuf>,
    pub report: Report,
}

/// Renders `arg` (a `.mdl` path or `<package>:<inner path>`). Missing
/// materials are drawn as a pink and black checker and listed in the
/// report; a bad option or a pick the model lacks is an error.
pub fn render(arg: &str, o: &RenderOptions) -> Result<Rendered> {
    Sources::check_override(o.with.as_deref())?;
    let mut ir = open(arg)?;
    let sources = Sources::for_model(arg, &games()).with_override(o.with.as_deref());
    let ask = (o.sequence.as_deref(), o.no_includes);
    let (sequence, mut notes) = seq::resolve(&mut ir, ask, &sources)?;
    let mut r = match o.motion.any() {
        true => {
            let other = (o.motion.compare.as_deref(), o.no_includes);
            let (other, more) = seq::resolve(&mut ir, other, &sources)?;
            notes.extend(more);
            let mut tex = GltfTextures { sources: &sources };
            film(arg, &takes(&ir, [other, sequence]), o, &mut tex)?
        }
        false => still(arg, &ir, (o, sequence), &sources)?,
    };
    r.report.notes.extend(notes);
    Ok(r)
}

/// The compared one first, so that it is the upper row.
fn takes(ir: &ModelIr, sequences: [Option<usize>; 2]) -> Vec<Take<'_>> {
    // Without the sequence itself there is nothing to compare with.
    let all = sequences.into_iter().filter(|_| sequences[1].is_some());
    let take = |i: usize| Take {
        ir,
        sequence: i,
        name: &ir.sequences[i].name,
    };
    all.flatten().map(take).collect()
}

pub(super) fn still(
    arg: &str,
    ir: &ModelIr,
    (o, sequence): (&RenderOptions, Option<usize>),
    sources: &Sources,
) -> Result<Rendered> {
    let opts = options::parsed(ir, o, sequence)?;
    let mut tex = GltfTextures { sources };
    let mut r = prybar_render::render(ir, &opts, &mut tex).map_err(|e| failure(arg, e))?;
    let png = r.image.png().map_err(|e| ServiceError::invalid(arg, e))?;
    mark::qc(ir, &mut r.report.markers);
    Ok(Rendered {
        png,
        gif: None,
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
