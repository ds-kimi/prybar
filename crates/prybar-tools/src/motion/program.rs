use std::path::PathBuf;

use super::find::env;

/// The helper beside `prybar` and `prybar-mcp`.
pub const PROGRAM: &str = match cfg!(windows) {
    true => "prybar-motion.exe",
    false => "prybar-motion",
};

/// The helper: `PRYBAR_MOTION`, else the one beside this program. Never one
/// that a call names.
pub fn program() -> Option<PathBuf> {
    let beside = || Some(std::env::current_exe().ok()?.with_file_name(PROGRAM));
    env("PRYBAR_MOTION").or_else(beside).filter(|p| p.is_file())
}
