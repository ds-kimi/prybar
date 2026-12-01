use std::collections::HashMap;
use std::path::{Path, PathBuf};

use prybar_gma::Gma;

use crate::WorkshopError;

pub struct Stored {
    pub dir: PathBuf,
    pub gma: Option<PathBuf>,
    pub files: usize,
    pub case_collisions: Vec<String>,
}

/// Extracts into `<title>_<id>` under `out`, or `<title>_<id> (2)` when
/// that exists: a second run never touches the first one's files. A
/// failed extraction removes only the folder it just created.
pub fn store(
    gma: &Gma,
    title: &str,
    id: u64,
    out: &Path,
    keep_gma: bool,
) -> Result<Stored, WorkshopError> {
    let base = format!("{}_{id}", prybar_io::safe_name(title, "addon"));
    let dir = unique(out, &base, "");
    std::fs::create_dir_all(&dir).map_err(|e| WorkshopError::io(&dir, e))?;
    let files = prybar_gma::extract_all(gma, &dir).map_err(|e| {
        let _ = std::fs::remove_dir_all(&dir);
        WorkshopError::invalid("addon", e.to_string())
    })?;
    let mut gma_path = None;
    if keep_gma {
        let path = unique(out, &base, ".gma");
        std::fs::write(&path, gma.bytes()).map_err(|e| WorkshopError::io(&path, e))?;
        gma_path = Some(path);
    }
    Ok(Stored {
        dir,
        gma: gma_path,
        files,
        case_collisions: case_collisions(gma),
    })
}

fn unique(out: &Path, base: &str, ext: &str) -> PathBuf {
    let first = out.join(format!("{base}{ext}"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| out.join(format!("{base} ({n}){ext}")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

fn case_collisions(gma: &Gma) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for e in &gma.entries {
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
