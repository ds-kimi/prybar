//! Flag edits on an existing VTF, payload copied byte for byte, and the
//! small file helpers the encoder shares.

use super::flags::{names, FlagEdit};
use super::EncodeSettings;
use crate::{Result, ServiceError};
use prybar_vtf::Header;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct FlagsReport {
    pub file: PathBuf,
    pub out: PathBuf,
    pub before: u32,
    pub after: u32,
    pub before_names: Vec<String>,
    pub after_names: Vec<String>,
}

impl EncodeSettings {
    /// A `.vtf` input is only re-saved with new flags; any encode option
    /// with it is refused instead of silently dropped. `like` is whether
    /// a template was given too.
    pub fn flags_only(&self, like: bool) -> Result<()> {
        let given = [
            ("format", self.format.is_some()),
            ("version", self.version.is_some()),
            ("mips/no-mips", self.mips.is_some()),
            ("normal", self.normal.is_some()),
            ("resize", self.resize_pot),
            ("like", like),
        ];
        let used: Vec<&str> = given.iter().filter(|g| g.1).map(|g| g.0).collect();
        if used.is_empty() {
            return Ok(());
        }
        Err(ServiceError::Usage(format!(
            "a .vtf input is only re-saved with changed flags; {} {} an image: \
             decode the VTF to PNG and encode that",
            used.join(", "),
            if used.len() == 1 { "needs" } else { "need" }
        )))
    }
}

/// Applies `edit` to the flags of `file` and writes the result to `out`
/// (in place when `None`). Works on every VTF the reader opens,
/// including animated, cubemap and volume files; the envmap flag sets
/// the layout and cannot change.
pub fn edit_vtf_flags(file: &Path, edit: &FlagEdit, out: Option<&Path>) -> Result<FlagsReport> {
    let bytes = std::fs::read(file).map_err(|e| ServiceError::io(file, e))?;
    let shown = file.display().to_string();
    let before = Header::parse(&bytes)
        .map_err(|e| ServiceError::invalid(&shown, e))?
        .flags;
    let after = edit.apply(before)?;
    let edited =
        prybar_vtf::set_flags(&bytes, after).map_err(|e| ServiceError::invalid(&shown, e))?;
    let out = out.unwrap_or(file);
    write(out, &edited)?;
    Ok(FlagsReport {
        file: file.to_owned(),
        out: out.to_owned(),
        before,
        after,
        before_names: names(before),
        after_names: names(after),
    })
}

/// The header of the VTF file at `path`, as an encoding template.
pub fn read_header(path: &Path) -> Result<Header> {
    let bytes = std::fs::read(path).map_err(|e| ServiceError::io(path, e))?;
    Header::parse(&bytes).map_err(|e| ServiceError::invalid(path.display(), e))
}

/// Writes `bytes` to `out`, creating its folder.
pub fn write(out: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
    }
    std::fs::write(out, bytes).map_err(|e| ServiceError::io(out, e))
}
