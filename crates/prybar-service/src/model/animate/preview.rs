use super::boned::{count, open_with};
use super::make::add;
use super::{Animated, SequenceMade, SpecInput};
use crate::model::render::{film, games, pick, seq, written, Rendered};
use crate::model::{RenderOptions, RenderedFile};
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_anim::bones::Added;
use prybar_mdl::ModelIr;
use prybar_render::Take;
use serde::Serialize;
use std::path::Path;

/// Cells when neither a strip nor a trail is asked for.
pub const PREVIEW_CELLS: u32 = 12;

/// The picture of a spec, and what it made.
#[derive(Debug, Clone, Serialize)]
pub struct Previewed {
    #[serde(flatten)]
    pub picture: RenderedFile,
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
    o: &RenderOptions,
    out: &Path,
) -> Result<Previewed> {
    let (r, mut made) = drawn(std::slice::from_ref(spec), like, o)?;
    let picture = written(r?, o, out)?;
    let (notes, bones) = (std::mem::take(&mut made.notes), made.bones.take());
    let made = made.sequences.remove(0);
    Ok(Previewed {
        picture,
        made,
        notes,
        bones,
    })
}

/// Bakes `specs` on the model `like` and draws what the last one makes, as
/// `o` asks. Writes nothing. `compare` is a sequence of the model as it is,
/// so the one being replaced can be named. The picture alone fails when the
/// model has nothing to draw: what was made can still be checked.
pub fn drawn(
    specs: &[SpecInput],
    (like, bones): (&str, Option<&SpecInput>),
    o: &RenderOptions,
) -> Result<(Result<Rendered>, Animated)> {
    Sources::check_override(o.with.as_deref())?;
    let (mut old, bones) = open_with(like, bones)?;
    let mut new = old.clone();
    let made = Animated {
        notes: old.notes.clone(),
        sequences: add(&mut new, (like, count(&bones)), specs)?,
        bones,
        project: None,
        glb: None,
    };
    let last = made.sequences.last().map_or("", |m| m.name.as_str());
    let sources = Sources::for_model(like, &games()).with_override(o.with.as_deref());
    let other = (o.motion.compare.as_deref(), o.no_includes);
    let (other, notes) = seq::resolve(&mut old, other, &sources)?;
    let names = names(&old, other, last);
    let new = (&new, pick::sequence(&new, Some(last))?);
    let takes = takes([(&old, other), new], [&names.0, &names.1]);
    let mut r = film(like, &takes, o, &sources);
    match &mut r {
        Ok(r) => r.report.notes.extend(notes),
        Err(ServiceError::Invalid { .. }) => {}
        Err(_) => return r.map(|r| (Ok(r), made)),
    }
    Ok((r, made))
}

fn takes<'a>(of: [(&'a ModelIr, Option<usize>); 2], names: [&'a str; 2]) -> Vec<Take<'a>> {
    let take = |((ir, sequence), name): ((&'a ModelIr, Option<usize>), &'a str)| {
        sequence.map(|sequence| Take { ir, sequence, name })
    };
    of.into_iter().zip(names).filter_map(take).collect()
}

/// What to call the compared sequence and the new one: told apart when they
/// have the same name.
fn names(old: &ModelIr, other: Option<usize>, new: &str) -> (String, String) {
    let old = other.map_or("", |i| old.sequences[i].name.as_str());
    match old == new {
        true => (format!("{old} (old)"), format!("{new} (new)")),
        false => (old.to_owned(), new.to_owned()),
    }
}
