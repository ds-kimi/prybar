use std::path::{Path, PathBuf};

use super::installed::installed;
use crate::ToolError;

/// The Blender to run: `PRYBAR_BLENDER`, `blender` in the config, `PATH`,
/// then where its installers put it. One that is set and not there is an
/// error, so a typo never runs another version.
/// Always absolute, as Blender runs in a folder of its own.
pub fn find() -> Result<PathBuf, ToolError> {
    let env = std::env::var_os("PRYBAR_BLENDER").filter(|v| !v.is_empty());
    let set = match env {
        Some(path) => Some(("PRYBAR_BLENDER", PathBuf::from(path))),
        None => crate::config::load_default()?
            .blender
            .map(|path| ("`blender` in the config", path)),
    };
    if let Some((by, path)) = set {
        let bare = path.components().count() == 1;
        let found = match bare {
            true => on_path(&path),
            false => std::path::absolute(&path).ok().filter(|p| p.is_file()),
        };
        let gone = || ToolError::NoBlender(format!("{by} is {}, which is no file", path.display()));
        return found.ok_or_else(gone);
    }
    let found =
        on_path(Path::new("blender")).or_else(|| installed().into_iter().find(|p| p.is_file()));
    found.ok_or_else(|| ToolError::NoBlender("Blender was not found".into()))
}

fn on_path(name: &Path) -> Option<PathBuf> {
    let name = match cfg!(windows) && name.extension().is_none() {
        true => name.with_extension("exe"),
        false => name.to_path_buf(),
    };
    let dirs = std::env::var_os("PATH")?;
    // A relative one would run whatever lies in the current folder.
    let dirs = std::env::split_paths(&dirs).filter(|d| d.is_absolute());
    let mut files = dirs.map(|d| d.join(&name));
    files.find(|p| p.is_file())
}
