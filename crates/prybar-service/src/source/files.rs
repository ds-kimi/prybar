use super::matches;
use super::wildcard::has_wildcard;
use crate::{Result, ServiceError};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// The files `path` names, sorted, and the folder they are relative to:
/// one file as it is, else those `wanted` takes by name in a folder or
/// among what a wildcard matches.
pub fn files(
    path: &Path,
    recursive: bool,
    wanted: &dyn Fn(&str) -> bool,
) -> Result<(Vec<PathBuf>, PathBuf)> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let parent = path.parent().unwrap_or(Path::new(""));
    let (root, pattern) = if has_wildcard(name) {
        let here = parent.as_os_str().is_empty();
        (if here { Path::new(".") } else { parent }, name)
    } else if path.is_dir() {
        (path, "*")
    } else if path.is_file() {
        return Ok((vec![path.to_path_buf()], parent.to_path_buf()));
    } else {
        return Err(ServiceError::NotFound(path.display().to_string()));
    };
    let depth = if recursive { usize::MAX } else { 1 };
    let wanted = |n: &str| matches(pattern, n) && wanted(n);
    Ok((walk(root, depth, &wanted), root.to_path_buf()))
}

fn walk(root: &Path, depth: usize, wanted: &dyn Fn(&str) -> bool) -> Vec<PathBuf> {
    let entries = WalkDir::new(root).max_depth(depth).into_iter();
    let mut found: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter(|e| e.file_name().to_str().is_some_and(wanted))
        .map(|e| e.into_path())
        .collect();
    found.sort();
    found
}
