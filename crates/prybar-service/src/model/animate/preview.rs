use super::drawn::drawn;
use super::{Beside, SequenceMade, SpecInput};
use crate::model::render::written;
use crate::model::{RenderOptions, RenderedFile};
use crate::Result;
use prybar_anim::bones::Added;
use serde::Serialize;
use std::path::Path;

/// Cells when neither a strip nor a trail is asked for.
pub const PREVIEW_CELLS: u32 = 12;

/// The picture of a spec, and what it made.
#[derive(Debug, Clone, Serialize)]
pub struct Previewed {
    #[serde(flatten)]
    pub picture: RenderedFile,
    /// What to look at before the picture: every warning and check of
    /// `made` as a line. Empty when there is none.
    pub problems: Vec<String>,
    pub made: SequenceMade,
    /// What reading the model had to say.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bones: Option<Added>,
}

/// Bakes `spec` on the model `like`, with the bones added that come with it,
/// and draws it to `out` as `o` asks.
/// Nothing else is written.
pub fn preview(
    spec: &SpecInput,
    like: (&str, Option<&SpecInput>),
    (o, beside): (&RenderOptions, Option<&Beside>),
    out: &Path,
) -> Result<Previewed> {
    let (r, mut made) = drawn(std::slice::from_ref(spec), like, (o, beside))?;
    let picture = written(r?, o, out)?;
    let (notes, bones) = (std::mem::take(&mut made.notes), made.bones.take());
    let problems = std::mem::take(&mut made.problems);
    let made = made.sequences.remove(0);
    Ok(Previewed {
        picture,
        problems,
        made,
        notes,
        bones,
    })
}
