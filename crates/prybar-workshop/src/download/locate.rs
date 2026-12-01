use std::path::{Path, PathBuf};

use prybar_gma::Gma;

use crate::WorkshopError;

/// Larger than any addon Steam accepts; it only stops a forged size.
const MAX_ADDON: u64 = 4 << 30;
/// Pre-2013 items were far smaller than this. Four extractors may each
/// hold one, so the cap bounds what a forged LZMA header can allocate.
const MAX_LEGACY: usize = 512 << 20;

/// Opens what Steam installed: a folder holding one GMA, or a legacy
/// `.bin` (plain or LZMA). Only a `.bin` may be compressed; a `.gma`
/// that is not plain GMA data is refused before any decoding.
pub fn open_install(install: &Path) -> Result<Gma, WorkshopError> {
    let (file, legacy) = match install.is_dir() {
        true => (find_gma(install)?, false),
        false => (install.to_path_buf(), true),
    };
    let len = std::fs::metadata(&file)
        .map_err(|e| WorkshopError::io(&file, e))?
        .len();
    if len > MAX_ADDON {
        return Err(WorkshopError::invalid("addon", "file over 4 GiB"));
    }
    let data = std::fs::read(&file).map_err(|e| WorkshopError::io(&file, e))?;
    if !legacy && !data.starts_with(b"GMAD") {
        return Err(addon_error(&file, prybar_gma::Error::BadMagic));
    }
    let cap = if legacy { MAX_LEGACY } else { data.len() };
    let bytes = prybar_gma::workshop_bytes(data, cap).map_err(|e| addon_error(&file, e))?;
    Gma::from_bytes(bytes).map_err(|e| addon_error(&file, e))
}

/// Steam keeps one addon per item folder; when an old update left a
/// second file behind, the newest one is the current version.
fn find_gma(dir: &Path) -> Result<PathBuf, WorkshopError> {
    let entries = std::fs::read_dir(dir).map_err(|e| WorkshopError::io(dir, e))?;
    let gmas = entries.filter_map(|e| e.ok()).filter(|e| {
        let path = e.path();
        let ext = path.extension().and_then(|x| x.to_str());
        path.is_file() && ext.is_some_and(|x| x.eq_ignore_ascii_case("gma"))
    });
    let newest = gmas.max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
    newest
        .map(|e| e.path())
        .ok_or_else(|| WorkshopError::invalid("addon", format!("no .gma in {}", dir.display())))
}

fn addon_error(file: &Path, e: prybar_gma::Error) -> WorkshopError {
    WorkshopError::invalid("addon", format!("{}: {e}", file.display()))
}
