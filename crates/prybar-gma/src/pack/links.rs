use std::path::Path;

use crate::{Error, Result};

/// A link may point anywhere on disk, and a link named `x.lua` passes the
/// whitelist whatever it points to; packing a folder someone else made
/// must never upload the user's own files. So only links that stay inside
/// the addon folder are followed.
pub fn check_inside(root: &Path, path: &Path, rel: &str) -> Result<()> {
    let real = std::fs::canonicalize(path)?;
    match real.starts_with(root) {
        true => Ok(()),
        false => Err(Error::LinkOutside(rel.to_owned())),
    }
}
