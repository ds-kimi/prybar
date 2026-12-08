use crate::{Error, Result};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Sorted so output is deterministic across filesystems. The files this
/// pack writes are left out: with `out` inside `src`, a second run would
/// otherwise pack the previous VPK into the new one.
pub(crate) fn collect(src: &Path, out: &Path, chunked: bool) -> Result<Vec<(String, PathBuf)>> {
    let out_dir = canon_parent(out);
    let out_name = out.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let mut files = Vec::new();
    for item in WalkDir::new(src).sort_by_file_name() {
        let item = item?;
        if !item.file_type().is_file() {
            continue;
        }
        let rel = item.path().strip_prefix(src).unwrap_or(item.path());
        let rel = rel.to_str().ok_or_else(|| Error::NonUtf8(rel.into()))?;
        let name = item.file_name().to_str().unwrap_or("");
        // The name test is first so only look-alikes pay for a canonicalize.
        if is_output(name, out_name, chunked) && canon_parent(item.path()) == out_dir {
            continue;
        }
        files.push((rel.replace('\\', "/"), item.path().to_path_buf()));
    }
    Ok(files)
}

/// Case is ignored because the usual hosts (Windows, macOS) fold it.
fn is_output(name: &str, out_name: &str, chunked: bool) -> bool {
    name.eq_ignore_ascii_case(out_name) || (chunked && numbered_sibling(name, out_name))
}

/// `pak_007.vpk` next to `pak_dir.vpk`: rewritten while packing, so
/// reading it as input would race with our own writes.
fn numbered_sibling(name: &str, out_name: &str) -> bool {
    let (name, out_name) = (name.to_ascii_lowercase(), out_name.to_ascii_lowercase());
    let Some(stem) = out_name.strip_suffix("_dir.vpk") else {
        return false;
    };
    let digits = name
        .strip_prefix(stem)
        .and_then(|rest| rest.strip_prefix('_'))
        .and_then(|rest| rest.strip_suffix(".vpk"));
    digits.is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

/// `None` when the folder does not exist yet, which then matches nothing.
fn canon_parent(path: &Path) -> Option<PathBuf> {
    let parent = path.parent().filter(|d| !d.as_os_str().is_empty());
    parent.unwrap_or(Path::new(".")).canonicalize().ok()
}
