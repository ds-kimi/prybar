use super::include::merge;
use crate::texture::Sources;
use prybar_mdl::ModelIr;
use std::collections::HashSet;

/// The names, in lower case, of the sequences [`merge`] would add.
pub fn names(ir: &ModelIr, sources: &Sources) -> HashSet<String> {
    if ir.include_models.is_empty() {
        return HashSet::new();
    }
    let mut all = ir.clone();
    merge(&mut all, sources);
    let added = all.sequences.iter().skip(ir.sequences.len());
    added.map(|s| s.name.to_ascii_lowercase()).collect()
}
