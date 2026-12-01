//! A Workshop download stand-in: no Steam, scripted outcomes.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use prybar_service::workshop::{DownloadProgress, DownloadReport, ItemOutcome, ItemStatus};

type Progress<'a> = &'a mut (dyn FnMut(&DownloadProgress) + Send);

/// Item 2 fails; every item is skipped once cancel is set.
pub(crate) fn download(
    _: u32,
    inputs: &[String],
    out: &Path,
    _: bool,
    _: bool,
    progress: Progress,
    cancel: &AtomicBool,
) -> Result<DownloadReport, String> {
    let ids = prybar_service::workshop::parse_ids(inputs).map_err(|e| e.to_string())?;
    let cancelled = cancel.load(Ordering::Relaxed);
    let items: Vec<ItemOutcome> = ids.iter().map(|&id| item(id, cancelled)).collect();
    for (index, i) in items.iter().enumerate() {
        for stage in ["queued", "downloading", "done"] {
            emit(progress, i, index, items.len(), stage);
        }
    }
    let count = |s| items.iter().filter(|i| i.status == s).count();
    let (downloaded, failed) = (count(ItemStatus::Ok), count(ItemStatus::Failed));
    let (out, collections) = (out.to_path_buf(), Vec::new());
    Ok(DownloadReport {
        out,
        collections,
        items,
        downloaded,
        failed,
        cancelled,
    })
}

fn emit(progress: Progress, i: &ItemOutcome, index: usize, count: usize, stage: &'static str) {
    let (item_id, title, done, total) = (i.item_id, i.title.clone(), 0, 0);
    progress(&DownloadProgress {
        index,
        count,
        item_id,
        title,
        stage,
        done,
        total,
    });
}

fn item(item_id: u64, cancelled: bool) -> ItemOutcome {
    let status = match (cancelled, item_id) {
        (true, _) => ItemStatus::Cancelled,
        (_, 2) => ItemStatus::Failed,
        _ => ItemStatus::Ok,
    };
    let error = (status == ItemStatus::Failed).then(|| "Access denied".to_string());
    let (title, path, gma, files, size) = (format!("Item {item_id}"), None, None, 1, 0);
    let case_collisions = Vec::new();
    ItemOutcome {
        item_id,
        title,
        status,
        path,
        gma,
        files,
        size,
        case_collisions,
        error,
    }
}
