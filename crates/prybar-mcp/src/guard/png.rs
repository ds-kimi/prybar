use super::absolute;
use prybar_service::{Result, ServiceError};
use std::path::PathBuf;

/// An output that gets PNG bytes. Another extension is refused: it would
/// be a broken file, and naming the input itself would destroy it.
pub fn png(field: &str, value: &str) -> Result<PathBuf> {
    let path = absolute(field, value)?;
    match path.extension() {
        Some(e) if !e.eq_ignore_ascii_case("png") => Err(ServiceError::Usage(format!(
            "{field}: `{value}` must end in .png"
        ))),
        _ => Ok(path),
    }
}
