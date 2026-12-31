use super::beside::Other;
use super::boned::{count, open_with};
use super::made::problems;
use super::make::add;
use super::{Animated, Beside, SpecInput};
use crate::model::render::{film, games, pick, seq, Rendered};
use crate::model::RenderOptions;
use crate::texture::{GltfTextures, Sources};
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use prybar_render::Take;

/// Bakes `specs` on the model `like` and draws what the last one makes, as
/// `o` asks, with the model of `beside` in the same picture. Writes nothing.
/// `compare` is a sequence of the model as it is, so the one being replaced
/// can be named. The picture alone fails when the model has nothing to draw:
/// what was made can still be checked.
pub fn drawn(
    specs: &[SpecInput],
    (like, bones): (&str, Option<&SpecInput>),
    (o, beside): (&RenderOptions, Option<&Beside>),
) -> Result<(Result<Rendered>, Animated)> {
    Sources::check_override(o.with.as_deref())?;
    let mut beside = other(o, beside)?;
    let (old, bones) = open_with(like, bones)?;
    let mut new = old.clone();
    let sequences = add(&mut new, (like, count(&bones)), specs)?;
    let mut made = Animated {
        notes: old.notes.clone(),
        problems: problems(&sequences),
        sequences,
        bones,
        ..Animated::default()
    };
    let last = made.sequences.last().map_or("", |m| m.name.as_str());
    let last = pick::sequence(&new, Some(last))?.unwrap_or(0);
    if let Some(b) = &mut beside {
        b.join(&mut new, last)?;
        made.problems.append(&mut b.problems);
    }
    match picture(like, (old, (&new, last)), o, beside.as_ref()) {
        Err(e) if !matches!(e, ServiceError::Invalid { .. }) => Err(e),
        r => Ok((r, made)),
    }
}

/// Sequence `last` of `new`, below the one of `old` to compare it with.
fn picture(
    like: &str,
    (mut old, (new, last)): (ModelIr, (&ModelIr, usize)),
    o: &RenderOptions,
    beside: Option<&Other>,
) -> Result<Rendered> {
    let sources = Sources::for_model(like, &games()).with_override(o.with.as_deref());
    let other = (o.motion.compare.as_deref(), o.no_includes);
    let (other, notes) = seq::resolve(&mut old, other, &sources)?;
    let names = names(&old, other, &new.sequences[last].name);
    let take = |(ir, sequence, name)| Take { ir, sequence, name };
    let other = other.map(|i| take((&old, i, &names.0)));
    let takes: Vec<Take> = (other.into_iter())
        .chain([take((new, last, &names.1))])
        .collect();
    let mut r = match beside {
        Some(b) => film(like, &takes, o, &mut b.textures(&sources)),
        None => film(like, &takes, o, &mut GltfTextures { sources: &sources }),
    }?;
    r.report.notes.extend(notes);
    Ok(r)
}

/// The other model, opened. The compared sequence moves the first alone, so
/// the two do not go together.
fn other(o: &RenderOptions, beside: Option<&Beside>) -> Result<Option<Other>> {
    if beside.is_some() && o.motion.compare.is_some() {
        let why = "compare shows the model alone: leave it out with another model";
        return Err(ServiceError::Usage(why.into()));
    }
    beside.map(Other::open).transpose()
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
