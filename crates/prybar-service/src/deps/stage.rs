use super::{Dep, DepOrigin};
use crate::ops::{pack, PackRequest};
use crate::package::Package;
use crate::{Result, ServiceError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Copies each file to `dir/<game path>`, opening each package once.
pub(super) fn copy(deps: &[&Dep], dir: &Path) -> Result<Vec<String>> {
    let mut open = HashMap::new();
    let mut out = Vec::with_capacity(deps.len());
    for d in deps {
        let bytes = read(d, &mut open)?;
        // Game paths are normalized: no `..`, no drive, no leading slash,
        // so the join stays under `dir`.
        let dest = dir.join(&d.path);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ServiceError::io(parent, e))?;
        }
        std::fs::write(&dest, bytes).map_err(|e| ServiceError::io(&dest, e))?;
        out.push(d.path.clone());
    }
    Ok(out)
}

fn read(d: &Dep, open: &mut HashMap<PathBuf, Package>) -> Result<Vec<u8>> {
    let gone = || ServiceError::NotFound(d.path.clone());
    let file = d.file.as_ref().ok_or_else(gone)?;
    if matches!(
        d.origin,
        DepOrigin::Loose | DepOrigin::GameFolder | DepOrigin::Override
    ) {
        return std::fs::read(file).map_err(|e| ServiceError::io(file, e));
    }
    if !open.contains_key(file) {
        open.insert(file.clone(), Package::open(file)?);
    }
    let pkg = open.get(file).ok_or_else(gone)?;
    pkg.read(&d.path)?.ok_or_else(gone)
}

/// Stages the files in a temporary folder and packs it into `out`; the
/// folder is removed whatever happens. `title` is set for a GMA, which
/// needs an `addon.json`; a VPK would pack that file as content.
pub(super) fn packed(deps: &[&Dep], out: &Path, title: Option<&str>) -> Result<Vec<String>> {
    if deps.is_empty() {
        let out = out.display();
        return Err(ServiceError::Usage(format!(
            "nothing to put in {out}: every file found is left out"
        )));
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let stage = std::env::temp_dir().join(format!("prybar-bundle-{}-{nanos}", std::process::id()));
    let result = copy(deps, &stage).and_then(|files| {
        if let Some(title) = title {
            std::fs::write(stage.join("addon.json"), addon_json(title))
                .map_err(|e| ServiceError::io(&stage, e))?;
        }
        if let Some(dir) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
        }
        let req = PackRequest {
            src: stage.clone(),
            out: out.to_path_buf(),
            vpk_version: 2,
            chunk_size: None,
        };
        pack(&req).map(|_| files)
    });
    _ = std::fs::remove_dir_all(&stage);
    result
}

/// gmad needs a title and a type; tags are left for the publish step.
fn addon_json(title: &str) -> String {
    serde_json::json!({ "title": title, "type": "model", "tags": [], "ignore": [] }).to_string()
}
