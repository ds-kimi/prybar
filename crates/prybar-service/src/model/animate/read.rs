use crate::{Result, ServiceError};
use prybar_anim::{Spec, MAX_BYTES};
use std::io::Read;
use std::path::Path;

/// The spec at `path`, read no further than one may be long.
pub fn spec(path: &Path) -> Result<Spec> {
    let fail = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => ServiceError::NotFound(path.display().to_string()),
        _ => ServiceError::io(path, e),
    };
    let file = std::fs::File::open(path).map_err(fail)?;
    let mut json = Vec::new();
    let mut some = file.take(MAX_BYTES as u64 + 1);
    some.read_to_end(&mut json).map_err(fail)?;
    Spec::parse(&json).map_err(|e| ServiceError::invalid(path.display(), e))
}
