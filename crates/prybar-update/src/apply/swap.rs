use crate::UpdateError;
use std::io;
use std::path::{Path, PathBuf};

/// Old copies still running from earlier updates that may lie around.
const MAX_ASIDE: usize = 16;

/// The running executable goes through `self_replace` (Windows cannot
/// overwrite a running file); any other path is a rename.
pub fn replace_binary(new: &Path, target: &Path) -> Result<(), UpdateError> {
    let current = std::env::current_exe()
        .ok()
        .and_then(|p| p.canonicalize().ok());
    let is_self = current.is_some() && current == target.canonicalize().ok();
    if is_self {
        self_replace::self_replace(new)?;
    } else {
        move_in(new, target)?;
    }
    Ok(())
}

/// Windows refuses to overwrite a program that runs (an agent keeps
/// `prybar-mcp` open for hours) but lets it be renamed, so the old file
/// steps aside; it comes back if the new one cannot take its place.
fn move_in(new: &Path, target: &Path) -> io::Result<()> {
    let aside = free_aside(target);
    let Err(refused) = std::fs::rename(new, target) else {
        return Ok(());
    };
    let Some(old) = aside else {
        return Err(refused);
    };
    if std::fs::rename(target, &old).is_err() {
        return Err(refused);
    }
    if let Err(e) = std::fs::rename(new, target) {
        let _ = std::fs::rename(&old, target);
        return Err(e);
    }
    let _ = std::fs::remove_file(&old);
    Ok(())
}

/// A free name next to `target`. Deletes what earlier updates left there
/// and could not delete while it still ran.
fn free_aside(target: &Path) -> Option<PathBuf> {
    let name = target.file_name()?.to_string_lossy().into_owned();
    let free: Vec<PathBuf> = (0..MAX_ASIDE)
        .map(|i| target.with_file_name(format!("{name}.old-update{i}")))
        .filter(|p| std::fs::remove_file(p).is_ok() || !p.exists())
        .collect();
    free.into_iter().next()
}
