//! Live update by polling: the GUI calls [`Watch::poll`] on a timer
//! (four times a second) and re-reads what it returns. No watcher crate,
//! and deterministic in tests: time only moves when `poll` is called.

use super::work::manifest;
use crate::Result;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Modification time and size: what an editor's save changes.
type Stamp = (Option<SystemTime>, u64);

#[derive(Debug, Clone)]
struct Watched {
    file: PathBuf,
    /// What the last poll saw; `None` while the file is missing.
    seen: Option<Stamp>,
    /// What was last reported (or found at the start).
    sent: Option<Stamp>,
}

/// The work files of one folder and what was last seen of each.
#[derive(Debug, Clone)]
pub struct Watch {
    files: Vec<Watched>,
}

impl Watch {
    /// Watches every PNG listed in `dir/skin.json`, as they are now.
    pub fn new(dir: &Path) -> Result<Watch> {
        let man = manifest::read(dir)?;
        Ok(Watch::files(
            man.textures.iter().map(|t| dir.join(&t.file)).collect(),
        ))
    }

    /// Watches `files`, as they are now.
    pub fn files(files: Vec<PathBuf>) -> Watch {
        let files = (files.into_iter())
            .map(|file| {
                let now = stamp(&file);
                Watched {
                    file,
                    seen: now,
                    sent: now,
                }
            })
            .collect();
        Watch { files }
    }

    /// Files that changed and then held still for one poll. Editors save
    /// in several writes, or write a temp file and rename it over: a
    /// file is reported once two polls in a row see the same new stamp,
    /// so it is never read half-written or while missing.
    pub fn poll(&mut self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for w in &mut self.files {
            let now = stamp(&w.file);
            if now != w.seen {
                w.seen = now;
            } else if now.is_some() && now != w.sent {
                w.sent = now;
                out.push(w.file.clone());
            }
        }
        out
    }
}

fn stamp(file: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(file).ok()?;
    Some((m.modified().ok(), m.len()))
}
