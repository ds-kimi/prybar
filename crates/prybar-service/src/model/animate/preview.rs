use super::read::{spec, Shared};
use super::SequenceMade;
use crate::model::render::{film, games, pick, seq, written};
use crate::model::{open, RenderOptions, RenderedFile};
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_anim::Known;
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

/// Bakes the spec at `path` on the model `like` and draws it to `out` as
/// `o` asks. Nothing else is written. `compare` is a
/// sequence of the model as it is, so the one being replaced can be named.
pub fn preview(path: &Path, like: &str, o: &RenderOptions, out: &Path) -> Result<Previewed> {
    Sources::check_override(o.with.as_deref())?;
    let mut old = open(like)?;
    let (mut new, spec) = (old.clone(), spec(path)?);
    let shared = Shared::new(&new, like, std::slice::from_ref(&spec));
    let known = shared.all.as_ref().unwrap_or(&new).clone();
    let made = shared.add(&mut new, &spec);
    let (baked, done) = made.map_err(|e| ServiceError::invalid(path.display(), e))?;
    let made = SequenceMade::new(&Known::new(&known), baked, done);
    let sources = Sources::for_model(like, &games()).with_override(o.with.as_deref());
    let other = (o.motion.compare.as_deref(), o.no_includes);
    let (other, notes) = seq::resolve(&mut old, other, &sources)?;
    let names = names(&old, other, &made.name);
    let mut takes = Vec::new();
    if let Some(sequence) = other {
        let (ir, name) = (&old, names.0.as_str());
        takes.push(Take { ir, sequence, name });
    }
    if let Some(sequence) = pick::sequence(&new, Some(&made.name))? {
        let (ir, name) = (&new, names.1.as_str());
        takes.push(Take { ir, sequence, name });
    }
    let mut r = film(like, &takes, o, &sources)?;
    r.report.notes.extend(notes);
    let picture = written(r, o, out)?;
    Ok(Previewed { picture, made })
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
