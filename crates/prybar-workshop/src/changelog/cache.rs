use std::path::Path;
use std::time::{Duration, SystemTime};

use super::{parse, Log};

pub fn age(file: &Path) -> Option<Duration> {
    let when = std::fs::metadata(file).and_then(|m| m.modified()).ok()?;
    SystemTime::now().duration_since(when).ok()
}

/// The saved copy, when it holds any history.
pub fn read(file: &Path, stale: bool) -> Option<Log> {
    let bytes = std::fs::read(file).ok()?;
    let changes = parse(&String::from_utf8_lossy(&bytes));
    (!changes.is_empty()).then(|| Log {
        changes,
        age: age(file).map_or(0, |a| a.as_secs()),
        stale,
    })
}

/// A page just fetched. Steam also answers 200 with an error page; one
/// without any entry is not saved, so it neither replaces a good copy
/// nor hides the history for a day.
pub fn fetched(bytes: &[u8], file: &Path) -> Log {
    let changes = parse(&String::from_utf8_lossy(bytes));
    if changes.is_empty() {
        if let Some(old) = read(file, true) {
            return old;
        }
    } else {
        // Saving is a cache: a full disk must not hide the history.
        let _ = crate::save::save(file, bytes);
    }
    Log {
        changes,
        age: 0,
        stale: false,
    }
}
