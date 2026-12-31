use crate::verify::sha256_file;
use crate::{net, Config, UpdateError};
use std::path::Path;
use std::time::Duration;

/// A file known in advance: its address, size and checksum are part of the
/// program, so nobody on the way can give another one.
#[derive(Debug, Clone, Copy)]
pub struct Pinned<'a> {
    pub url: &'a str,
    pub bytes: u64,
    /// 64 hex digits.
    pub sha256: &'a str,
}

/// Downloads `file` to `to`, which only changes once the checksum matches.
pub fn download_pinned(
    file: &Pinned,
    to: &Path,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<(), UpdateError> {
    let dir = to.parent().filter(|d| !d.as_os_str().is_empty());
    let dir = dir.unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let mut part = tempfile::NamedTempFile::new_in(dir)?;
    let mut cfg = Config::new(env!("CARGO_PKG_VERSION"));
    cfg.timeout = Duration::from_secs(20);
    net::fetch_to(&cfg, file.url, file.bytes, &mut part, progress)?;
    if hex::encode(sha256_file(part.path())?) != file.sha256 {
        let name = to.file_name().unwrap_or_default();
        return Err(UpdateError::BadChecksum(name.to_string_lossy().into()));
    }
    part.persist(to).map_err(|e| e.error)?;
    Ok(())
}
