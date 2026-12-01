use std::path::{Path, PathBuf};

use crate::{Error, Result};

/// A link may point anywhere on disk, and a link named `x.lua` passes the
/// whitelist whatever it points to; packing a folder someone else made
/// must never upload the user's own files. So only links that stay inside
/// the addon folder are followed. The resolved path is returned and is
/// what gets read, so swapping the link after the check changes nothing.
pub fn check_inside(root: &Path, path: &Path, rel: &str) -> Result<PathBuf> {
    let real = std::fs::canonicalize(path)?;
    match real.starts_with(root) {
        true => Ok(real),
        false => Err(Error::LinkOutside(rel.to_owned())),
    }
}

/// A link to nothing (left by a build or a checkout) holds no file, so
/// it is skipped as before links were followed; a link loop still fails.
pub fn is_dangling(e: &walkdir::Error) -> bool {
    let missing = e
        .io_error()
        .is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound);
    missing && e.loop_ancestor().is_none()
}
