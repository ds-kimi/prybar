use super::{DownloadProgress, ItemOutcome, ItemStatus};
use crate::backend::fetch::WorkshopNode;

pub fn outcome(node: &WorkshopNode, status: ItemStatus, error: Option<String>) -> ItemOutcome {
    ItemOutcome {
        item_id: node.item_id,
        title: node.title.clone(),
        status,
        path: None,
        gma: None,
        files: 0,
        size: node.size,
        case_collisions: Vec::new(),
        error,
    }
}

pub fn not_found(id: u64) -> ItemOutcome {
    let node = WorkshopNode {
        item_id: id,
        ..Default::default()
    };
    let why = "not found: private, removed, or not an item of this game";
    outcome(&node, ItemStatus::NotFound, Some(why.into()))
}

pub fn tick(done: u64, total: u64, node: &WorkshopNode, stage: &'static str) -> DownloadProgress {
    DownloadProgress {
        index: 0,
        count: 0,
        item_id: node.item_id,
        title: node.title.clone(),
        stage,
        done,
        total,
    }
}

impl DownloadProgress {
    pub(super) fn at(mut self, index: usize, count: usize) -> Self {
        (self.index, self.count) = (index, count);
        self
    }
}
