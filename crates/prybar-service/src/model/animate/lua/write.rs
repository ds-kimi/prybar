use super::fill::script;
use super::kind;
use super::stamp::{stamped, untouched};
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Writes one example per sequence of `names` to `<dir>/lua/`. One changed
/// by hand stays, with a note, unless `overwrite`.
pub fn write(
    ir: &ModelIr,
    names: &[&str],
    (dir, overwrite): (&Path, bool),
    notes: &mut Vec<String>,
) -> Result<Vec<PathBuf>> {
    let (mut written, mut taken) = (Vec::new(), HashSet::new());
    if names.is_empty() {
        notes.push("No Lua example: there is no sequence without a spec".into());
    }
    for seq in ir
        .sequences
        .iter()
        .filter(|s| names.contains(&s.name.as_str()))
    {
        let kind = kind(ir, seq);
        let (class, text) = script(ir, (seq, kind), &mut taken);
        let text = stamped(&text);
        let folder = dir.join("lua").join(kind.folder());
        let path = folder.join(format!("{class}.lua"));
        if !overwrite && changed(&path, &text) {
            let why = "differs from what would be written and was kept";
            notes.push(format!("{} {why}", path.display()));
            continue;
        }
        put(&folder, &path, &text)?;
        written.push(path);
    }
    Ok(written)
}

fn changed(path: &Path, text: &str) -> bool {
    std::fs::read(path).is_ok_and(|old| old != text.as_bytes() && !untouched(&old))
}

fn put(folder: &Path, path: &Path, text: &str) -> Result<()> {
    std::fs::create_dir_all(folder).map_err(|e| ServiceError::io(folder, e))?;
    std::fs::write(path, text).map_err(|e| ServiceError::io(path, e))
}
