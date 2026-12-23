use crate::{Result, ServiceError};
use prybar_export::qc::{decompile_files, QcOptions};
use prybar_mdl::ModelIr;
use std::path::Path;

/// Writes every decompiled file of `ir` under `dir`; returns the count.
/// Names come from the model, so each goes through `safe_join` and a
/// name that would escape `dir` is skipped with a note.
pub fn write_model(ir: &mut ModelIr, dir: &Path, split_qc: bool) -> Result<usize> {
    let files = model_files(ir, split_qc);
    put(&files, dir, &mut ir.notes)
}

/// Name and bytes of every decompiled file of `ir`.
pub(crate) fn model_files(ir: &ModelIr, split_qc: bool) -> Vec<(String, Vec<u8>)> {
    let text = decompile_files(ir, QcOptions { split: split_qc }).into_iter();
    let mut files: Vec<_> = text.map(|f| (f.name, f.text.into_bytes())).collect();
    files.extend(prybar_export::goldsrc::texture_files(ir));
    files
}

/// Writes `files` under `dir`, except those with a name that leaves it.
pub(crate) fn put(
    files: &[(String, Vec<u8>)],
    dir: &Path,
    notes: &mut Vec<String>,
) -> Result<usize> {
    std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
    let mut written = 0;
    for (name, bytes) in files {
        let Some(path) = prybar_io::safe_join(dir, name) else {
            notes.push(format!("skipped unsafe file name {name:?}"));
            continue;
        };
        written += 1;
        // Often the user's own QC, given to be kept: not worth the risk of
        // a write that stops half way.
        if std::fs::read(&path).is_ok_and(|old| old == *bytes) {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ServiceError::io(parent, e))?;
        }
        replace(&path, bytes)?;
    }
    Ok(written)
}

/// Writes `path` in one step: a full disk or a crash leaves the old file,
/// not half of the new one.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut new = path.as_os_str().to_owned();
    new.push(".new");
    let new = Path::new(&new);
    let done = std::fs::write(new, bytes).and_then(|()| std::fs::rename(new, path));
    done.map_err(|e| {
        let _ = std::fs::remove_file(new);
        ServiceError::io(path, e)
    })
}
