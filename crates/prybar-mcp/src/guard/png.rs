use super::absolute;
use prybar_service::{Result, ServiceError};
use std::path::PathBuf;

/// An output that gets PNG bytes. Another extension is refused: it would
/// be a broken file, and naming the input itself would destroy it.
pub fn png(field: &str, value: &str) -> Result<PathBuf> {
    picture(field, value, "png")
}

/// The same for a file of the kind `ext`.
pub fn picture(field: &str, value: &str, ext: &str) -> Result<PathBuf> {
    let path = absolute(field, value)?;
    match path.extension() {
        Some(e) if !e.eq_ignore_ascii_case(ext) => Err(ServiceError::Usage(format!(
            "{field}: `{value}` must end in .{ext}"
        ))),
        _ => Ok(path),
    }
}
