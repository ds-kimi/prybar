use super::make::add;
use super::{SequenceMade, SpecInput};
use crate::model::render::{film, games, pick, seq, written, Rendered};
use crate::model::{open, RenderOptions, RenderedFile};
use crate::texture::Sources;
use crate::Result;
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
}

/// Bakes `spec` on the model `like` and draws it to `out` as `o` asks.
/// Nothing else is written.
pub fn preview(spec: &SpecInput, like: &str, o: &RenderOptions, out: &Path) -> Result<Previewed> {
    let (r, mut made) = drawn(std::slice::from_ref(spec), like, o)?;
    let picture = written(r, o, out)?;
    let made = made.remove(0);
    Ok(Previewed { picture, made })
}

/// Bakes `specs` on the model `like` and draws what the last one makes, as
/// `o` asks. Writes nothing. `compare` is a sequence of the model as it is,
/// so the one being replaced can be named.
pub fn drawn(
    specs: &[SpecInput],
    like: &str,
    o: &RenderOptions,
) -> Result<(Rendered, Vec<SequenceMade>)> {
    Sources::check_override(o.with.as_deref())?;
    let mut old = open(like)?;
    let mut new = old.clone();
    let made = add(&mut new, like, specs)?;
    let last = made.last().map_or("", |m| m.name.as_str());
    let sources = Sources::for_model(like, &games()).with_override(o.with.as_deref());
    let other = (o.motion.compare.as_deref(), o.no_includes);
    let (other, notes) = seq::resolve(&mut old, other, &sources)?;
    let names = names(&old, other, last);
    let mut takes = Vec::new();
    if let Some(sequence) = other {
        let (ir, name) = (&old, names.0.as_str());
        takes.push(Take { ir, sequence, name });
    }
    if let Some(sequence) = pick::sequence(&new, Some(last))? {
        let (ir, name) = (&new, names.1.as_str());
        takes.push(Take { ir, sequence, name });
    }
    let mut r = film(like, &takes, o, &sources)?;
    r.report.notes.extend(notes);
    Ok((r, made))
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
