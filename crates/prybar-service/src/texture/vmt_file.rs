//! VMT edits on a file: the in-place editor (`vmt::set`) applied in
//! order, with what each key held before and after.

use super::vmt::{self, Block};
use crate::{Result, ServiceError};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Set `key` to `value`, or remove it when `value` is `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VmtEdit {
    pub key: String,
    #[serde(default)]
    pub value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VmtChange {
    pub key: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VmtEditReport {
    pub file: PathBuf,
    pub out: PathBuf,
    pub changes: Vec<VmtChange>,
}

/// Applies `edits` to the VMT at `file` and writes it to `out` (in place
/// when `None`). Bytes outside the edited pairs are kept, so diffs stay
/// small and comments survive. Nothing is written when an edit fails.
pub fn edit_vmt_file(file: &Path, edits: &[VmtEdit], out: Option<&Path>) -> Result<VmtEditReport> {
    let bytes = std::fs::read(file).map_err(|e| ServiceError::io(file, e))?;
    let shown = file.display().to_string();
    let mut text = String::from_utf8(bytes)
        .map_err(|_| ServiceError::invalid(&shown, "VMT is not UTF-8 text"))?;
    let mut changes = Vec::new();
    for e in edits {
        let before = current(&text, &e.key);
        text = vmt::set(&text, &e.key, e.value.as_deref())
            .map_err(|m| ServiceError::invalid(&shown, m))?;
        let after = current(&text, &e.key);
        #[rustfmt::skip]
        changes.push(VmtChange { key: e.key.clone(), before, after });
    }
    let out = out.unwrap_or(file);
    super::encode::write_file(out, text.as_bytes())?;
    Ok(VmtEditReport {
        file: file.to_owned(),
        out: out.to_owned(),
        changes,
    })
}

/// The value the editor would edit: a patch's `replace`, then `insert`.
fn current(text: &str, key: &str) -> Option<String> {
    if !vmt::is_patch(text) {
        return vmt::value(text, key);
    }
    let named = |b| vmt::value_in(text, key, Block::Named(b));
    named("replace").or_else(|| named("insert"))
}
