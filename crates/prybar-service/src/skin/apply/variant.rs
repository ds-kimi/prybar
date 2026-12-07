//! Variant mode: new `<name>_<suffix>` files beside the originals.

use super::{ApplyMode, ApplyOptions, Output};
use crate::skin::work::manifest::{Manifest, WorkTexture};
use crate::texture::vmt_set;
use crate::{Result, ServiceError};

/// The checked suffix in variant mode (`custom` by default), `None` in
/// replace mode. Lowercase letters, digits and `_` only: it becomes part
/// of engine paths, which are lowercase.
pub fn suffix(o: &ApplyOptions) -> Result<Option<String>> {
    if o.mode == ApplyMode::Replace {
        return Ok(None);
    }
    let s = o.suffix.as_deref().unwrap_or("custom").to_ascii_lowercase();
    let ok = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
    if s.is_empty() || s.len() > 32 || !s.chars().all(ok) {
        let why = format!("suffix {s:?}: use 1 to 32 of a-z, 0-9 and _");
        return Err(ServiceError::Usage(why));
    }
    Ok(Some(s))
}

/// `materials/a/b.vtf` -> `materials/a/b_<s>.vtf` (any extension).
pub fn renamed(path: &str, s: &str) -> String {
    match path.rsplit_once('.') {
        Some((stem, ext)) if !ext.contains('/') => format!("{stem}_{s}.{ext}"),
        _ => format!("{path}_{s}"),
    }
}

/// A copy of each material that names a rebuilt texture, with those
/// parameters pointed at the variant textures. Edited in place, so the
/// rest of the VMT stays as the original wrote it.
pub fn vmts(man: &Manifest, done: &[(WorkTexture, Output)], s: &str) -> Result<Vec<Output>> {
    let mut out = Vec::new();
    for m in &man.materials {
        let mut text = m.text.clone();
        let mut changed = false;
        for (t, _) in done {
            for u in t.uses.iter().filter(|u| u.material == m.name) {
                let new = renamed(&t.vtf, s);
                let name = new.strip_prefix("materials/").unwrap_or(&new);
                let name = name.strip_suffix(".vtf").unwrap_or(name);
                text = vmt_set(&text, &u.param, Some(name))
                    .map_err(|e| ServiceError::invalid(&m.vmt, e))?;
                changed = true;
            }
        }
        if changed {
            #[rustfmt::skip]
            out.push(Output { path: renamed(&m.vmt, s), bytes: text.into_bytes(), from: None, notes: Vec::new() });
        }
    }
    Ok(out)
}
