use crate::import::ImportedModel;
use prybar_anim::{Baked, Delivered};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Default)]
pub struct AnimateOptions {
    /// The model to animate, as every command takes one.
    pub like: String,
    /// The project lands in `<out>/<model name>/`. Needed unless `check`.
    pub out: Option<PathBuf>,
    /// Configured game to compile for.
    pub game: Option<String>,
    /// Only say what would come out.
    pub check: bool,
    /// Also write the model with its sequences as `.glb`, for Blender.
    pub glb: bool,
    /// Replace a QC changed by hand.
    pub overwrite: bool,
}

/// What specs made of a model.
#[derive(Debug, Clone, Serialize)]
pub struct Animated {
    /// One per spec, in their order.
    pub sequences: Vec<SequenceMade>,
    /// What reading the model had to say.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The project, unless it was only a check.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<ImportedModel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub glb: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SequenceMade {
    pub name: String,
    /// The model had one of that name.
    pub replaced: bool,
    pub seconds: f64,
    pub fps: f64,
    pub frames: usize,
    pub max_frames: usize,
    #[serde(rename = "loop")]
    pub looping: bool,
    /// What is likely not meant.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// The sequence and its animation in the QC.
    pub qc_lines: Vec<String>,
}

impl SequenceMade {
    pub fn new(baked: Baked, done: Delivered) -> Self {
        SequenceMade {
            name: done.name,
            replaced: done.replaced,
            seconds: (baked.seconds() * 1e3).round() / 1e3,
            fps: baked.fps,
            frames: baked.frames.len(),
            max_frames: prybar_anim::MAX_FRAMES,
            looping: baked.looping,
            warnings: baked.warnings.into_iter().chain(done.warnings).collect(),
            qc_lines: Vec::new(),
        }
    }
}
