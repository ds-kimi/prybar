use super::include::merge;
use crate::texture::Sources;
use prybar_mdl::ModelIr;
use std::sync::Arc;

/// `ir` with the sequences [`merge`] adds, and what it could not add.
/// `None` when it includes nothing.
pub fn shared(ir: &ModelIr, sources: &Sources) -> (Option<Arc<ModelIr>>, Vec<String>) {
    if ir.include_models.is_empty() {
        return (None, Vec::new());
    }
    let mut all = ir.clone();
    let notes = merge(&mut all, sources).notes;
    (Some(Arc::new(all)), notes)
}
