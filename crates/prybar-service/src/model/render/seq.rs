use super::{pick, RenderOptions};
use crate::model::include::merge;
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_mdl::ir::ModelIr;

/// The sequence to draw. One the model lacks is looked for again after
/// merging its `$includemodel` files (unless `no_includes`), where a
/// player model keeps nearly all of them; the notes of that merge come
/// back for the report, or into the error when it is still not found.
/// Bind pose, own sequences and indexes skip the merge, which would
/// parse every included file for nothing (an index stays one of the
/// model's own, as `inspect` counts them).
pub fn resolve(
    ir: &mut ModelIr,
    o: &RenderOptions,
    sources: &Sources,
) -> Result<(Option<usize>, Vec<String>)> {
    let own = pick::sequence(ir, o.sequence.as_deref());
    let number = o
        .sequence
        .as_deref()
        .is_some_and(|s| s.parse::<usize>().is_ok());
    if own.is_ok() || number || o.no_includes || ir.include_models.is_empty() {
        return own.map(|s| (s, Vec::new()));
    }
    let inc = merge(ir, sources);
    match pick::sequence(ir, o.sequence.as_deref()) {
        Ok(s) => Ok((s, inc.notes)),
        Err(e) if inc.notes.is_empty() => Err(e),
        Err(e) => Err(ServiceError::Usage(format!("{e} ({})", why(&inc.notes)))),
    }
}

/// The merge notes worth showing with a sequence that is still missing:
/// includes not found first, as they are the likely reason, and only a
/// few, as a long list would bury the miss.
fn why(notes: &[String]) -> String {
    let mut why: Vec<&str> = notes.iter().map(String::as_str).collect();
    why.sort_by_key(|n| !n.contains("not found"));
    let more = why.len().saturating_sub(3);
    why.truncate(3);
    match more {
        0 => why.join("; "),
        n => format!("{}; +{n} more", why.join("; ")),
    }
}
