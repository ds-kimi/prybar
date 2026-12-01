//! A downloader for tests: scripted nodes, and install paths prepared on
//! disk by the test. Records every download it was asked for.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use super::{Fetch, FetchEvent, WorkshopNode};
use crate::WorkshopError;

#[derive(Default)]
pub struct MockFetch {
    pub nodes: Vec<WorkshopNode>,
    pub installed: HashMap<u64, PathBuf>,
    /// Ids whose download fails with this Steam message.
    pub fail: HashMap<u64, String>,
    /// Set to raise the cancel flag once this id has been downloaded.
    pub cancel_after: Option<u64>,
    pub downloads: Mutex<Vec<u64>>,
}

impl Fetch for MockFetch {
    fn query(&self, _app_id: u32, ids: &[u64]) -> Result<Vec<WorkshopNode>, WorkshopError> {
        let known = self.nodes.iter().filter(|n| ids.contains(&n.item_id));
        Ok(known.cloned().collect())
    }

    fn download(
        &self,
        _app_id: u32,
        nodes: &[WorkshopNode],
        _force: bool,
        on_event: &mut dyn FnMut(FetchEvent),
        cancel: &AtomicBool,
    ) -> Result<(), WorkshopError> {
        for node in nodes {
            self.step(node, on_event, cancel);
        }
        Ok(())
    }
}

impl MockFetch {
    fn step(&self, node: &WorkshopNode, on_event: &mut dyn FnMut(FetchEvent), cancel: &AtomicBool) {
        let item_id = node.item_id;
        if cancel.load(Ordering::Relaxed) {
            let result = Err(WorkshopError::Cancelled);
            return on_event(FetchEvent::Done { item_id, result });
        }
        if let Ok(mut all) = self.downloads.lock() {
            all.push(item_id);
        }
        let (done, total) = (100, 100);
        on_event(FetchEvent::Progress {
            item_id,
            done,
            total,
        });
        if self.cancel_after == Some(item_id) {
            cancel.store(true, Ordering::Relaxed);
        }
        let result = self.result(item_id);
        on_event(FetchEvent::Done { item_id, result });
    }

    fn result(&self, item_id: u64) -> Result<PathBuf, WorkshopError> {
        if let Some(why) = self.fail.get(&item_id) {
            return Err(WorkshopError::Steam(why.clone()));
        }
        let missing = || WorkshopError::Steam(format!("{item_id} not installed"));
        self.installed.get(&item_id).cloned().ok_or_else(missing)
    }
}
