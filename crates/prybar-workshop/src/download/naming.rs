use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use prybar_gma::Entry;

use crate::WorkshopError;

/// Makes `<base><ext>` under `out`, or `<base> (2)<ext>` and so on when
/// taken. `make` must fail on an existing path: checking first and making
/// later would let two runs share one folder.
pub fn claim(
    out: &Path,
    base: &str,
    ext: &str,
    make: impl Fn(&Path) -> std::io::Result<()>,
) -> Result<PathBuf, WorkshopError> {
    let mut path = out.join(format!("{base}{ext}"));
    let mut n = 1u32;
    while let Err(e) = make(&path) {
        if e.kind() != ErrorKind::AlreadyExists && !path.exists() {
            return Err(WorkshopError::io(&path, e));
        }
        n += 1;
        path = out.join(format!("{base} ({n}){ext}"));
    }
    Ok(path)
}

pub fn case_collisions(entries: &[Entry]) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for e in entries {
        *seen.entry(e.path.to_lowercase()).or_default() += 1;
    }
    let mut dup: Vec<String> = seen
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(p, _)| p)
        .collect();
    dup.sort();
    dup
}
