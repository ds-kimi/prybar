//! The output folder: never a package, never a file apply did not make.

use super::plain::plain;
use super::{Built, Output};
use crate::skin::work::manifest::{BuiltFile, Manifest};
use crate::skin::work::png;
use crate::{Result, ServiceError};
use std::path::{Path, PathBuf};

/// `out` as an absolute folder, created when missing. A package path is
/// refused: apply writes loose files, `pack` makes the package.
pub fn out_folder(out: &Path) -> Result<PathBuf> {
    let ext = out.extension().map(|e| e.to_ascii_lowercase());
    let package = ext.is_some_and(|e| e == "vpk" || e == "gma");
    if package || out.is_file() {
        let why = format!(
            "{} is a file or package; apply writes an addon folder (pack it afterwards)",
            out.display()
        );
        return Err(ServiceError::Usage(why));
    }
    std::fs::create_dir_all(out).map_err(|e| ServiceError::io(out, e))?;
    let real = std::fs::canonicalize(out).map_err(|e| ServiceError::io(out, e))?;
    Ok(plain(&real))
}

/// Refuses when a target exists that apply did not write, or that was
/// changed since: someone else's file is never replaced without `force`.
pub fn check(out: &Path, man: &Manifest, outputs: &[Output], force: bool) -> Result<()> {
    if let Some(bad) = outputs.iter().find(|o| !inside(&o.path)) {
        let why = format!("target {} is not a path under materials/", bad.path);
        return Err(ServiceError::invalid("skin.json", why));
    }
    let ours = |f: &Path| {
        let now = std::fs::read(f).map(|b| png::hash(&b)).ok();
        man.built
            .iter()
            .any(|b| plain(&b.file) == f && now.as_ref() == Some(&b.hash))
    };
    let foreign: Vec<&str> = (outputs.iter())
        .filter(|o| {
            let f = out.join(&o.path);
            f.exists() && !ours(&f)
        })
        .map(|o| o.path.as_str())
        .collect();
    if force || foreign.is_empty() {
        return Ok(());
    }
    Err(ServiceError::Usage(format!(
        "{} already holds files apply did not write: {}; pass force to replace them",
        out.display(),
        foreign.join(", ")
    )))
}

/// Writes every output and records it in the manifest as ours.
pub fn write(out: &Path, man: &mut Manifest, outputs: Vec<Output>) -> Result<Vec<Built>> {
    let mut built = Vec::new();
    for o in outputs {
        let file = out.join(&o.path);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
        }
        std::fs::write(&file, &o.bytes).map_err(|e| ServiceError::io(&file, e))?;
        man.built.retain(|b| plain(&b.file) != file);
        let hash = png::hash(&o.bytes);
        man.built.push(BuiltFile {
            file: file.clone(),
            hash,
        });
        #[rustfmt::skip]
        built.push(Built { file, path: o.path, from: o.from, notes: o.notes });
    }
    Ok(built)
}

/// `skin.json` is a file anyone can edit: a target must stay a plain
/// relative path under `materials/` so nothing lands outside `out`.
fn inside(path: &str) -> bool {
    let mut segs = path.split(['/', '\\']);
    segs.next() == Some("materials")
        && segs.all(|s| !s.is_empty() && s != "." && s != ".." && !s.contains(':'))
}
