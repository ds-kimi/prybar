//! Workshop helpers the publish screen uses, exposed to the CLI and MCP:
//! description and preview checks, the searchable item list, an item's
//! stats and version history, and downloading items and collections.

mod check;
mod download;
mod history;
mod items;

pub use check::{check_bbcode, check_preview, BbcodeReport, PreviewReport};
pub use download::{download_exit, parse_ids, workshop_download};
pub use history::{workshop_item, ChangeEntry, ItemReport, StatPoint};
pub use items::{workshop_items, ItemQuery, ItemsReport};
pub use prybar_workshop::download::{DownloadProgress, DownloadReport, ItemOutcome, ItemStatus};

use std::path::PathBuf;

/// The config's folder, where the GUI also keeps stats snapshots and
/// changelog copies, so both front ends read and grow the same history.
pub fn data_dir() -> PathBuf {
    prybar_tools::config::config_path()
        .ok()
        .and_then(|p| Some(p.parent()?.to_path_buf()))
        .unwrap_or_else(|| std::env::temp_dir().join("prybar"))
}
