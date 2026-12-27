//! `skin.json`: what `extract` wrote and where each PNG goes back, read
//! again by `status`, `apply` and the change detector.

use super::super::{AlphaRole, VtfFacts};
use crate::{Result, ServiceError};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};

pub const MANIFEST: &str = "skin.json";
/// Layout version of `skin.json`; bumped when a field changes meaning.
pub const FORMAT: u32 = 1;
/// The largest VTF header kept as a template: 80 bytes plus a resource
/// table of at most 32 entries, with room to spare.
const MAX_HEADER: usize = 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    /// The model argument extract was given.
    pub model: String,
    pub families: Vec<FamilyFiles>,
    pub textures: Vec<WorkTexture>,
    pub materials: Vec<WorkMaterial>,
    /// Files `apply` wrote, with their content hash: only those may be
    /// replaced without `force`.
    #[serde(default)]
    pub built: Vec<BuiltFile>,
}

/// One skin family: its material per slot (as `$texturegroup` lists
/// them; empty for a slot past the table) and the PNGs of their
/// textures (a texture shared with an earlier family is listed again,
/// not written again).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FamilyFiles {
    pub index: usize,
    pub materials: Vec<String>,
    pub files: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkTexture {
    /// The PNG, relative to the work folder, `/`-separated.
    pub file: String,
    /// `materials/...vtf` it replaces.
    pub vtf: String,
    /// Every material naming it, and the parameter it is named by.
    pub uses: Vec<Use>,
    pub alpha_role: AlphaRole,
    pub original: VtfFacts,
    /// The original VTF header in hex: the "like" template on apply.
    pub header: String,
    /// FNV-1a 64 of the PNG file and of its alpha channel at extract.
    pub hash: String,
    pub alpha_hash: String,
    #[serde(default)]
    pub uv_template: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Use {
    pub material: String,
    pub param: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkMaterial {
    pub index: usize,
    pub name: String,
    /// `materials/...vmt` the model finds first.
    pub vmt: String,
    /// That VMT's text, copied for `variant` materials.
    pub text: String,
    pub families: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltFile {
    pub file: PathBuf,
    pub hash: String,
}

/// Reads `dir/skin.json`; a folder without one was never extracted.
/// Notepad and Windows PowerShell may have saved it with a byte order mark.
pub fn read(dir: &Path) -> Result<Manifest> {
    let path = dir.join(MANIFEST);
    let text = std::fs::read_to_string(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => {
            ServiceError::NotFound(format!("{} (run skin extract first)", path.display()))
        }
        _ => ServiceError::io(&path, e),
    })?;
    let text = text.trim_start_matches('\u{feff}');
    let m: Manifest =
        serde_json::from_str(text).map_err(|e| ServiceError::invalid(path.display(), e))?;
    if m.format != FORMAT {
        let why = format!("skin.json format {} (this build reads {FORMAT})", m.format);
        return Err(ServiceError::invalid(path.display(), why));
    }
    // A hand-edited skin.json must not make status or apply read (and
    // ship) a file outside the work folder.
    let outside = |f: &&String| {
        !Path::new(f)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
    };
    let mut files =
        (m.textures.iter()).flat_map(|t| std::iter::once(&t.file).chain(&t.uv_template));
    if let Some(bad) = files.find(outside) {
        let why = format!("{bad}: path leaves the work folder");
        return Err(ServiceError::invalid(path.display(), why));
    }
    Ok(m)
}

pub fn write(dir: &Path, m: &Manifest) -> Result<()> {
    let path = dir.join(MANIFEST);
    let text = serde_json::to_string_pretty(m).map_err(|e| ServiceError::invalid(MANIFEST, e))?;
    std::fs::write(&path, text).map_err(|e| ServiceError::io(&path, e))
}

/// The header bytes of a VTF as hex (its declared size, capped).
pub fn header_hex(vtf: &[u8]) -> String {
    let size = vtf.get(12..16).map_or(80, |b| {
        u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize
    });
    let end = size.clamp(80, MAX_HEADER).min(vtf.len());
    vtf[..end].iter().map(|b| format!("{b:02x}")).collect()
}

/// The header back from hex; `None` when the text is not hex.
pub fn header_bytes(hex: &str) -> Option<Vec<u8>> {
    let pairs = hex.as_bytes().chunks(2).take(MAX_HEADER);
    pairs
        .map(|p| {
            std::str::from_utf8(p)
                .ok()
                .and_then(|s| u8::from_str_radix(s, 16).ok())
        })
        .collect()
}
