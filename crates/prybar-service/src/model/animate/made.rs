use super::SpecInput;
use crate::import::ImportedModel;
use prybar_anim::bones::Added;
use prybar_anim::check::{check, Finding};
use prybar_anim::{Baked, Clip, Delivered, Known, Source};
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
    /// Bones to add before anything else.
    pub bones: Option<SpecInput>,
    /// Only say what would come out.
    pub check: bool,
    /// Also write the model with its sequences as `.glb`, for Blender.
    pub glb: bool,
    /// Replace a QC changed by hand.
    pub overwrite: bool,
    /// Also write a Lua example per sequence to `<project>/lua/`.
    pub lua: bool,
}

/// What specs made of a model.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Animated {
    /// The bones added, and what to know about them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bones: Option<Added>,
    /// What to look at before the picture: every warning and check of
    /// `sequences` as a line. Empty when there is none.
    pub problems: Vec<String>,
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
    /// The Lua examples written.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub lua: Vec<PathBuf>,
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
    /// How a motion file was put on the model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    /// What is likely not meant.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// What looks wrong in the motion, measured against the model's own.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<Finding>,
    /// The sequence and its animation in the QC. Not for a picture.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub qc_lines: Vec<String>,
}

impl SequenceMade {
    /// `known` is the model before.
    pub fn new(known: &Known, baked: Baked, done: Delivered) -> Self {
        SequenceMade {
            checks: check(known, &Clip::baked(known.ir, &baked), None),
            name: done.name,
            replaced: done.replaced,
            seconds: (baked.seconds() * 1e3).round() / 1e3,
            fps: baked.fps,
            frames: baked.frames.len(),
            max_frames: prybar_anim::MAX_FRAMES,
            looping: baked.looping,
            source: baked.source,
            warnings: baked.warnings.into_iter().chain(done.warnings).collect(),
            qc_lines: Vec::new(),
        }
    }
}

/// Every warning and check as one line, for whoever only looks at the top.
pub fn problems(all: &[SequenceMade]) -> Vec<String> {
    let told = |m: &SequenceMade| {
        let checks = m.checks.iter().map(|c| {
            let (bone, t, amount, unit) = (&c.bone, c.t, c.amount, c.unit);
            format!("{bone} at {t:.2} s, {amount} {unit}: {}", c.hint)
        });
        let lines = m.warnings.iter().cloned().chain(checks);
        let line = |l: String| format!("{}: {l}", m.name);
        lines.map(line).collect::<Vec<_>>()
    };
    all.iter().flat_map(told).collect()
}
