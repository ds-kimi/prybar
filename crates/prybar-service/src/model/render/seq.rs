use super::{pick, RenderOptions};
use crate::model::include::merge;
use crate::texture::Sources;
use crate::Result;
use prybar_mdl::ir::ModelIr;

/// The sequence to draw. One the model lacks is looked for again after
/// merging its `$includemodel` files (unless `no_includes`), where a
/// player model keeps nearly all of them; the notes of that merge come
/// back for the report. Bind pose and own sequences skip the merge,
/// which would parse every included file for nothing.
pub fn resolve(
    ir: &mut ModelIr,
    o: &RenderOptions,
    sources: &Sources,
) -> Result<(Option<usize>, Vec<String>)> {
    let own = pick::sequence(ir, o.sequence.as_deref());
    if own.is_ok() || o.no_includes || ir.include_models.is_empty() {
        return own.map(|s| (s, Vec::new()));
    }
    let inc = merge(ir, sources);
    let s = pick::sequence(ir, o.sequence.as_deref())?;
    Ok((s, inc.notes))
}
