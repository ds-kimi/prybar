//! Workshop downloads, kept apart from [`super::Steam`] so publishing and
//! fetching other people's items can be mocked independently.

pub mod mock;
#[cfg(not(feature = "workshop"))]
mod off;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use crate::WorkshopError;

/// One id as Steam describes it. A collection lists its children; an
/// item has none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkshopNode {
    pub item_id: u64,
    pub title: String,
    pub collection: bool,
    pub children: Vec<u64>,
    /// Unix time of the last update, to spot a stale local install.
    pub time_updated: u32,
    /// Bytes Steam reports for the item's file; 0 for collections.
    pub size: u64,
}

#[derive(Debug)]
pub enum FetchEvent {
    Progress {
        item_id: u64,
        done: u64,
        total: u64,
    },
    /// Steam's install path (a folder holding a GMA, or a legacy `.bin`),
    /// or why this one item could not be fetched.
    Done {
        item_id: u64,
        result: Result<PathBuf, WorkshopError>,
    },
}

pub trait Fetch: Send + Sync {
    /// Details of the ids Steam knows; private or removed ids are left out.
    fn query(&self, app_id: u32, ids: &[u64]) -> Result<Vec<WorkshopNode>, WorkshopError>;
    /// Fetches every node, several at once, sending one `Done` per node as
    /// soon as it lands, so the caller can extract while others download.
    /// An install not older than `time_updated` is reused unless `force`.
    /// The returned error means the whole batch could not start.
    fn download(
        &self,
        app_id: u32,
        nodes: &[WorkshopNode],
        force: bool,
        on_event: &mut dyn FnMut(FetchEvent),
        cancel: &AtomicBool,
    ) -> Result<(), WorkshopError>;
}

/// The real downloader, or the one that says the feature is off.
pub fn fetcher() -> &'static dyn Fetch {
    #[cfg(feature = "workshop")]
    return &super::steam::SteamClient;
    #[cfg(not(feature = "workshop"))]
    return &crate::backend::off::Off;
}
