//! Work file names and the UV template next to each base texture.

use super::files::Out;
use super::manifest::WorkTexture;
use super::png;
use crate::skin::uv;
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use std::collections::HashSet;
use std::path::Path;

/// `skin<f>/<material file name><suffix>.png`, where the suffix names
/// the parameter for maps other than the base texture. Characters a
/// file system may refuse become `_`; a name taken gets `_2`, `_3`, ...
pub fn name(taken: &mut HashSet<String>, f: usize, material: &str, param: &str) -> String {
    let last = material.rsplit(['/', '\\']).next().unwrap_or(material);
    let safe = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    let mut stem: String = last
        .chars()
        .map(|c| if safe(c) { c } else { '_' })
        .collect();
    if stem.trim_matches('.').is_empty() {
        stem = "material".into();
    }
    if param != "$basetexture" {
        stem = format!("{stem}_{}", param.trim_start_matches('$'));
    }
    let mut n = 1;
    loop {
        let tail = if n == 1 {
            String::new()
        } else {
            format!("_{n}")
        };
        let file = format!("skin{f}/{stem}{tail}.png");
        let uv = format!("skin{f}/{stem}{tail}_uv.png");
        if !taken.contains(&file.to_lowercase()) && !taken.contains(&uv.to_lowercase()) {
            taken.extend([file.to_lowercase(), uv.to_lowercase()]);
            return file;
        }
        n += 1;
    }
}

/// Draws and writes the UV template of material `index` at the size of
/// `w`, next to it; returns its work path.
pub fn template(
    out: &Out<'_>,
    ir: &ModelIr,
    families: &[Vec<usize>],
    index: usize,
    w: &WorkTexture,
) -> Result<String> {
    let file = format!("{}_uv.png", w.file.strip_suffix(".png").unwrap_or(&w.file));
    let (width, height) = (w.original.width, w.original.height);
    let img = uv::template(ir, families, index, width, height);
    save(out.dir, &file, &png::encode(&img)?)?;
    Ok(file)
}

/// Writes `bytes` to `dir/rel`, creating its folder.
pub fn save(dir: &Path, rel: &str, bytes: &[u8]) -> Result<()> {
    let path = dir.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ServiceError::io(parent, e))?;
    }
    std::fs::write(&path, bytes).map_err(|e| ServiceError::io(&path, e))
}
