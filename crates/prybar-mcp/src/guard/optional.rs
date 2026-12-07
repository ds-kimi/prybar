use super::absolute;
use prybar_service::Result;
use std::path::PathBuf;

/// An optional path argument: absent stays `None`, present must be
/// absolute and local.
pub fn optional_absolute(field: &str, value: Option<&str>) -> Result<Option<PathBuf>> {
    value.map(|v| absolute(field, v)).transpose()
}
