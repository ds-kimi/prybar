use std::collections::HashSet;

use super::CollectionInfo;
use crate::backend::fetch::{Fetch, WorkshopNode};
use crate::WorkshopError;

/// Bounds a hostile or runaway collection tree; far above any real one.
pub const MAX_ITEMS: usize = 10_000;
const MAX_DEPTH: usize = 8;

#[derive(Debug, Default)]
pub struct Resolved {
    pub items: Vec<WorkshopNode>,
    pub collections: Vec<CollectionInfo>,
    /// Ids Steam returned nothing for.
    pub missing: Vec<u64>,
}

/// Walks collections level by level, so nested ones work and a
/// collection that lists itself or a parent is visited only once.
pub fn resolve(fetch: &dyn Fetch, app_id: u32, ids: &[u64]) -> Result<Resolved, WorkshopError> {
    let mut seen = HashSet::new();
    let mut level: Vec<u64> = ids.iter().copied().filter(|id| seen.insert(*id)).collect();
    let mut out = Resolved::default();
    for _ in 0..MAX_DEPTH {
        if level.is_empty() {
            break;
        }
        let nodes = fetch.query(app_id, &level)?;
        let found: HashSet<u64> = nodes.iter().map(|n| n.item_id).collect();
        out.missing
            .extend(level.iter().filter(|id| !found.contains(id)));
        level = absorb(&mut out, nodes, &mut seen)?;
    }
    // Dropping the rest would report success with items missing.
    match level.is_empty() {
        true => Ok(out),
        false => Err(WorkshopError::invalid(
            "collection",
            format!("nested more than {MAX_DEPTH} levels deep"),
        )),
    }
}

/// Files items and collections, returning the children not seen yet.
fn absorb(
    out: &mut Resolved,
    nodes: Vec<WorkshopNode>,
    seen: &mut HashSet<u64>,
) -> Result<Vec<u64>, WorkshopError> {
    let mut next = Vec::new();
    for node in nodes {
        if !node.collection {
            out.items.push(node);
            continue;
        }
        next.extend(node.children.iter().copied().filter(|id| seen.insert(*id)));
        out.collections.push(CollectionInfo {
            item_id: node.item_id,
            title: node.title,
            children: node.children.len(),
        });
    }
    if seen.len() > MAX_ITEMS {
        return Err(WorkshopError::invalid(
            "collection",
            format!("more than {MAX_ITEMS} items"),
        ));
    }
    Ok(next)
}
