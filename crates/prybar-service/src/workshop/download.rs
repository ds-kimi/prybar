use std::path::Path;
use std::sync::atomic::AtomicBool;

use prybar_workshop::download::{DownloadOptions, DownloadProgress, DownloadReport};

use crate::tools::publish::workshop_error;
use crate::{ExitCode, Result, ServiceError};

/// Downloads items and collections, given as ids or Workshop page links,
/// into a new folder per item under `out`.
pub fn workshop_download(
    app_id: u32,
    inputs: &[String],
    out: &Path,
    keep_gma: bool,
    force: bool,
    progress: &mut (dyn FnMut(&DownloadProgress) + Send),
    cancel: &AtomicBool,
) -> Result<DownloadReport> {
    let opts = DownloadOptions {
        app_id,
        ids: parse_ids(inputs)?,
        out: out.to_path_buf(),
        keep_gma,
        force,
    };
    prybar_workshop::download::download(&opts, progress, cancel).map_err(workshop_error)
}

/// Accepts `123`, `123,456` and links such as
/// `https://steamcommunity.com/sharedfiles/filedetails/?id=123`, so a
/// collection URL pasted from the browser works as is.
pub fn parse_ids(inputs: &[String]) -> Result<Vec<u64>> {
    let mut ids = Vec::new();
    for part in inputs.iter().flat_map(|s| s.split([',', ' ', '\n'])) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        match one_id(part) {
            Some(id) => ids.push(id),
            None => {
                return Err(ServiceError::Usage(format!(
                    "not a Workshop id or link: `{part}`"
                )))
            }
        }
    }
    if ids.is_empty() {
        return Err(ServiceError::Usage(
            "give at least one Workshop id or link".into(),
        ));
    }
    Ok(ids)
}

/// A bare id, or the `id` query parameter of a link; `appid=` and other
/// keys ending in `id` are not it.
fn one_id(part: &str) -> Option<u64> {
    let value = match part.split_once('?') {
        Some((_, query)) => query.split('&').find_map(|kv| kv.strip_prefix("id="))?,
        None => part,
    };
    let value = value.split('#').next().unwrap_or(value);
    let id = value.parse::<u64>().ok()?;
    (id > 0 && value.bytes().all(|b| b.is_ascii_digit())).then_some(id)
}

/// 0 when every item landed, 7 when some did (or the run was
/// cancelled), 6 when none did.
pub fn download_exit(report: &DownloadReport) -> u8 {
    match (report.downloaded, report.failed) {
        (_, 0) if !report.cancelled => ExitCode::Ok as u8,
        (0, f) if f > 0 && !report.cancelled => ExitCode::Tool as u8,
        _ => ExitCode::Partial as u8,
    }
}
