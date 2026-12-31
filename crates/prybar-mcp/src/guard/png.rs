use super::absolute;
use prybar_service::{Result, ServiceError};
use std::path::PathBuf;

/// An output that gets PNG bytes. Another extension is refused: it would
/// be a broken file, and naming the input itself would destroy it.
pub fn png(field: &str, value: &str) -> Result<PathBuf> {
    let path = absolute(field, value)?;
    match path.extension() {
        Some(e) if !e.eq_ignore_ascii_case("png") => Err(ending(field, value, "png")),
        _ => Ok(path),
    }
}

/// An output that gets GIF bytes. Like the CLI, it must have the extension.
pub fn gif(field: &str, value: &str) -> Result<PathBuf> {
    let path = absolute(field, value)?;
    match path.extension() {
        Some(e) if e.eq_ignore_ascii_case("gif") => Ok(path),
        _ => Err(ending(field, value, "gif")),
    }
}

fn ending(field: &str, value: &str, ext: &str) -> ServiceError {
    ServiceError::Usage(format!("{field}: `{value}` must end in .{ext}"))
}
