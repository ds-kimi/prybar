use crate::{Result, ServiceError};
use std::path::{Path, PathBuf};

/// Writes `png` to `out`, creating parent folders.
pub fn save_png(out: &Path, png: &[u8]) -> Result<()> {
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
    }
    std::fs::write(out, png).map_err(|e| ServiceError::io(out, e))
}

/// Game folders from the user's config, searched after the model's tree.
pub(super) fn games() -> Vec<PathBuf> {
    crate::tools::config_get()
        .map(|c| c.games.into_iter().map(|g| g.game_dir).collect())
        .unwrap_or_default()
}
