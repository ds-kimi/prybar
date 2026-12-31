use std::path::PathBuf;

use crate::ToolError;

pub(super) fn env(name: &str) -> Option<PathBuf> {
    let set = std::env::var_os(name).filter(|v| !v.is_empty())?;
    // The helper runs in a folder of its own.
    std::path::absolute(set).ok()
}

/// Whether the user named the model file.
pub fn named() -> bool {
    env("PRYBAR_MOTION_MODEL").is_some()
}

/// Where the model file is or goes: `PRYBAR_MOTION_MODEL`, else `motion/`
/// beside the config.
pub fn model() -> Result<PathBuf, ToolError> {
    if let Some(path) = env("PRYBAR_MOTION_MODEL") {
        return Ok(path);
    }
    let config = std::path::absolute(crate::config::config_path()?);
    let config = config.map_err(|_| ToolError::NoConfigDir)?;
    Ok(config.with_file_name("motion").join(super::FILE))
}

/// Whether the model file is there. One the user named may be another.
pub fn installed() -> Result<bool, ToolError> {
    let file = std::fs::metadata(model()?).ok().filter(|m| m.is_file());
    Ok(file.is_some_and(|m| named() || m.len() == super::BYTES))
}
