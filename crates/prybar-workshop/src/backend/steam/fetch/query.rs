use std::sync::mpsc::channel;

use steamworks::{FileType, PublishedFileId, QueryResults};

use super::super::wait::{init, wait};
use crate::backend::fetch::WorkshopNode;
use crate::WorkshopError;

/// Steam answers at most this many ids per details request.
const PER_QUERY: usize = 50;

pub fn query(app_id: u32, ids: &[u64]) -> Result<Vec<WorkshopNode>, WorkshopError> {
    let client = init(app_id)?;
    let mut all = Vec::new();
    for chunk in ids.chunks(PER_QUERY) {
        let list = chunk.iter().copied().map(PublishedFileId).collect();
        let query = client
            .ugc()
            .query_items(list)
            .map_err(|e| WorkshopError::Steam(e.to_string()))?
            .include_children(true);
        let (tx, rx) = channel();
        // QueryResults borrows Steam memory, so copy out inside the callback.
        query.fetch(move |res| {
            let _ = tx.send(res.map(|r| nodes(&r)));
        });
        let found = wait(&client, &rx, || {})?.map_err(|e| WorkshopError::Steam(e.to_string()))?;
        all.extend(found);
    }
    Ok(all)
}

/// Removed, private or banned ids come back with a failed result and
/// are dropped here, so the caller reports them as not found.
fn nodes(r: &QueryResults) -> Vec<WorkshopNode> {
    let rows = (0..r.returned_results()).filter_map(|i| Some((i, r.get(i)?)));
    rows.filter(|(_, q)| q.published_file_id.0 != 0 && !q.banned)
        .map(|(i, q)| {
            let collection = q.file_type == FileType::Collection;
            let children = match collection {
                true => r.get_children(i).unwrap_or_default(),
                false => Vec::new(),
            };
            WorkshopNode {
                item_id: q.published_file_id.0,
                title: q.title,
                collection,
                children: children.into_iter().map(|c| c.0).collect(),
                time_updated: q.time_updated,
                size: u64::from(q.file_size),
            }
        })
        .collect()
}
