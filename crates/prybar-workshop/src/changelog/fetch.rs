use std::path::Path;
use std::time::Duration;

use super::cache::{age, fetched, read};
use super::Change;
use crate::http::{Failure, Gate};

/// Changelog pages are a few tens of KB; this leaves room for long ones.
const MAX_PAGE: u64 = 2 << 20;
/// A day old is fresh enough for history that changes on each update.
const FRESH: Duration = Duration::from_secs(24 * 3600);
/// Steam rate-limits this page hard: one request at a time, app-wide.
static GATE: Gate = Gate::new(1);

/// The history and how old the copy is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    pub changes: Vec<Change>,
    /// Seconds since this copy was read from Steam.
    pub age: u64,
    /// Steam did not answer, so an older copy is shown.
    pub stale: bool,
}

/// The item's history, from the cache in `dir` when it is less than a
/// day old, else from its Workshop changelog page.
pub fn cached(item_id: u64, dir: &Path) -> Result<Log, Failure> {
    let url = format!("https://steamcommunity.com/sharedfiles/filedetails/changelog/{item_id}");
    cached_at(&url, &dir.join(format!("{item_id}.html")))
}

/// [`cached`] for any page and cache file. A failed fetch falls back to
/// an older cache, marked stale, before giving up.
pub fn cached_at(url: &str, file: &Path) -> Result<Log, Failure> {
    let fresh = age(file).is_some_and(|a| a < FRESH);
    if let Some(log) = fresh.then(|| read(file, false)).flatten() {
        return Ok(log);
    }
    match crate::http::get(url, MAX_PAGE, &GATE) {
        Ok(bytes) => Ok(fetched(&bytes, file)),
        Err(e) => read(file, true).ok_or(e),
    }
}
