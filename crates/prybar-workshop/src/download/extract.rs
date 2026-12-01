use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use super::outcome::{outcome, tick};
use super::{store, DownloadOptions, DownloadProgress, ItemOutcome, ItemStatus};
use crate::backend::fetch::WorkshopNode;

pub type Progress<'a> = &'a mut (dyn FnMut(&DownloadProgress) + Send);

/// Shared by the Steam loop and the extraction threads: one outcome per
/// resolved item, and the caller's progress callback behind a lock.
pub struct Sink<'a> {
    pub items: &'a [WorkshopNode],
    pub slots: Mutex<Vec<Option<ItemOutcome>>>,
    pub progress: Mutex<Progress<'a>>,
}

impl Sink<'_> {
    pub fn emit(&self, i: usize, stage: &'static str, done: u64, total: u64) {
        let p = tick(done, total, &self.items[i], stage).at(i, self.items.len());
        if let Ok(mut progress) = self.progress.lock() {
            progress(&p);
        }
    }

    /// Records an item's final state and says so, so a screen can tick
    /// it off as soon as it lands rather than when the batch ends.
    pub fn finish(&self, i: usize, done: ItemOutcome) {
        let stage = match done.status {
            ItemStatus::Ok => "done",
            ItemStatus::Cancelled => "cancelled",
            _ => "failed",
        };
        if let Ok(mut all) = self.slots.lock() {
            if let Some(slot) = all.get_mut(i) {
                *slot = Some(done);
            }
        }
        self.emit(i, stage, 0, 0);
    }

    /// An item Steam never answered for is reported, not silently dropped.
    pub fn collect(self) -> Vec<ItemOutcome> {
        let all = self.slots.into_inner().unwrap_or_else(|e| e.into_inner());
        let never = || Some("Steam gave no result for this item".to_string());
        let failed = |node| outcome(node, ItemStatus::Failed, never());
        let rows = all.into_iter().zip(self.items);
        rows.map(|(slot, node)| slot.unwrap_or_else(|| failed(node)))
            .collect()
    }
}

/// Items still queued when Cancel is pressed are skipped, not extracted.
pub fn extract_loop(
    rx: &Mutex<Receiver<(usize, PathBuf)>>,
    opts: &DownloadOptions,
    sink: &Sink,
    cancel: &AtomicBool,
) {
    loop {
        // The lock is held only to take the next job, not while extracting.
        let job = match rx.lock() {
            Ok(rx) => rx.recv(),
            Err(_) => return,
        };
        let Ok((i, install)) = job else {
            return;
        };
        let node = &sink.items[i];
        if cancel.load(Ordering::Relaxed) {
            let why = Some("cancelled".to_string());
            sink.finish(i, outcome(node, ItemStatus::Cancelled, why));
            continue;
        }
        sink.finish(i, store::extract_item(node, &install, opts));
    }
}
