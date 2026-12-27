use std::path::{Path, PathBuf};

use prybar_gma::Entry;

use super::locate::{self, addon_error, Install};
use super::naming::{case_collisions, claim};
use super::outcome::outcome;
use super::{DownloadOptions, ItemOutcome, ItemStatus};
use crate::backend::fetch::WorkshopNode;
use crate::WorkshopError;

/// Opens and extracts one fetched item into its report row.
pub fn extract_item(node: &WorkshopNode, install: &Path, opts: &DownloadOptions) -> ItemOutcome {
    let stored = locate::open_install(install)
        .and_then(|found| store(&found, &node.title, node.item_id, &opts.out, opts.keep_gma));
    match stored {
        Ok(s) => ItemOutcome {
            path: Some(s.dir),
            gma: s.gma,
            files: s.files,
            case_collisions: s.case_collisions,
            ..outcome(node, ItemStatus::Ok, None)
        },
        Err(e) => outcome(node, ItemStatus::Failed, Some(e.to_string())),
    }
}

pub struct Stored {
    pub dir: PathBuf,
    pub gma: Option<PathBuf>,
    pub files: usize,
    pub case_collisions: Vec<String>,
}

/// Extracts into `<title>_<id>` under `out`, or `<title>_<id> (2)` when
/// that exists: a second run never touches the first one's files. On any
/// failure the folder and `.gma` this call created are removed, so a
/// failed item never leaves files the report does not mention.
pub fn store(
    install: &Install,
    title: &str,
    id: u64,
    out: &Path,
    keep_gma: bool,
) -> Result<Stored, WorkshopError> {
    let base = format!("{}_{id}", prybar_io::safe_name(title, "addon"));
    let dir = claim(out, &base, "", |p| std::fs::create_dir(p))?;
    let mut gma = None;
    let written = extract(install, &dir).and_then(|entries| {
        if keep_gma {
            let new = |p: &Path| std::fs::File::create_new(p).map(drop);
            keep(install, gma.insert(claim(out, &base, ".gma", new)?))?;
        }
        Ok(entries)
    });
    let entries = written.inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&dir);
        gma.as_deref().map(std::fs::remove_file);
    })?;
    Ok(Stored {
        dir,
        gma,
        files: entries.len(),
        case_collisions: case_collisions(&entries),
    })
}

fn extract(install: &Install, dir: &Path) -> Result<Vec<Entry>, WorkshopError> {
    match install {
        Install::Plain(file) => {
            prybar_gma::extract_file(file, dir).map_err(|e| addon_error(file, e))
        }
        Install::Legacy(gma) => {
            let done = prybar_gma::extract_all(gma, dir);
            done.map(|_| gma.entries.clone())
                .map_err(|e| addon_error(dir, e))
        }
    }
}

/// A plain addon is copied as Steam installed it, never read into memory.
fn keep(install: &Install, path: &Path) -> Result<(), WorkshopError> {
    let io = |e| WorkshopError::io(path, e);
    match install {
        Install::Plain(file) => std::fs::copy(file, path).map(drop).map_err(io),
        Install::Legacy(gma) => std::fs::write(path, gma.bytes()).map_err(io),
    }
}
