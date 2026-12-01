//! Download Workshop items and whole collections into a folder. Each item
//! lands in a new folder of its own, so nothing already on disk is ever
//! overwritten or moved.

mod extract;
mod locate;
mod naming;
mod outcome;
mod resolve;
mod run;
mod store;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use serde::Serialize;

use crate::backend::fetch::{fetcher, Fetch};
use crate::WorkshopError;

pub use resolve::MAX_ITEMS;

#[derive(Debug, Clone)]
pub struct DownloadOptions {
    pub app_id: u32,
    /// Item or collection ids, in the order to download.
    pub ids: Vec<u64>,
    pub out: PathBuf,
    /// Also write the addon's `.gma` next to its extracted folder.
    pub keep_gma: bool,
    /// Download again even when Steam's install is up to date.
    pub force: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemStatus {
    Ok,
    Failed,
    /// Private, removed, banned or not an item of this game.
    NotFound,
    Cancelled,
}

impl ItemStatus {
    fn of(e: &WorkshopError) -> Self {
        match e {
            WorkshopError::Cancelled => Self::Cancelled,
            _ => Self::Failed,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemOutcome {
    pub item_id: u64,
    pub title: String,
    pub status: ItemStatus,
    /// The extracted folder.
    pub path: Option<PathBuf>,
    pub gma: Option<PathBuf>,
    pub files: usize,
    /// Size Steam reports for the item's file.
    pub size: u64,
    /// Entries whose paths differ only by case: on Windows the last one
    /// written replaces the others.
    pub case_collisions: Vec<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CollectionInfo {
    pub item_id: u64,
    pub title: String,
    pub children: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DownloadReport {
    pub out: PathBuf,
    pub collections: Vec<CollectionInfo>,
    pub items: Vec<ItemOutcome>,
    pub downloaded: usize,
    pub failed: usize,
    pub cancelled: bool,
}

/// `stage` is `resolving`, then per item `queued`, `downloading`,
/// `extracting` and one of `done`, `failed`, `cancelled`. `done`/`total`
/// are bytes while downloading and 0 otherwise. Sent from several
/// threads, one call at a time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DownloadProgress {
    pub index: usize,
    pub count: usize,
    pub item_id: u64,
    pub title: String,
    pub stage: &'static str,
    pub done: u64,
    pub total: u64,
}

/// [`download_with`] on the real Steam backend.
pub fn download(
    opts: &DownloadOptions,
    progress: &mut (dyn FnMut(&DownloadProgress) + Send),
    cancel: &AtomicBool,
) -> Result<DownloadReport, WorkshopError> {
    download_with(fetcher(), opts, progress, cancel)
}

/// Expands collections, then fetches and extracts every item. One bad
/// item never stops the others; the report says what happened to each.
pub fn download_with(
    fetch: &dyn Fetch,
    opts: &DownloadOptions,
    progress: &mut (dyn FnMut(&DownloadProgress) + Send),
    cancel: &AtomicBool,
) -> Result<DownloadReport, WorkshopError> {
    run::run(fetch, opts, progress, cancel)
}
