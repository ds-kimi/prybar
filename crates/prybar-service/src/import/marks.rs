use super::ImportedModel;
use crate::{Result, ServiceError};
use prybar_io::safe_join;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The report of an import, kept in its folder.
const FILE: &str = "import.json";

/// What an import wrote that people edit by hand (QC, VMT), so the next
/// one into the same folder can tell their work from its own.
#[derive(Debug, Clone, Default)]
pub struct Marks {
    dir: PathBuf,
    known: BTreeMap<String, String>,
}

#[derive(Serialize)]
struct Saved<'a> {
    #[serde(flatten)]
    model: &'a ImportedModel,
    hashes: BTreeMap<String, String>,
}

#[derive(Default, Deserialize)]
struct Hashes {
    #[serde(default)]
    hashes: BTreeMap<String, String>,
}

impl Marks {
    /// The marks of the last import into `dir`, if there was one.
    pub fn read(dir: &Path) -> Self {
        let text = super::files::read(&dir.join(FILE)).unwrap_or_default();
        let saved: Hashes = serde_json::from_slice(&text).unwrap_or_default();
        Marks {
            dir: dir.to_path_buf(),
            known: saved.hashes,
        }
    }

    /// The file at `path` below the folder, when it is there and not as
    /// an import left it.
    pub fn edited(&self, path: &str) -> Option<Vec<u8>> {
        let data = std::fs::read(safe_join(&self.dir, path)?).ok()?;
        (self.known.get(path) != Some(&hash(&data))).then_some(data)
    }
}

/// Writes `import.json` for `model`; `written` are the files to mark.
pub fn save(model: &ImportedModel, written: &[String]) -> Result<()> {
    let mark = |path: &String| {
        let data = std::fs::read(safe_join(&model.out_dir, path)?).ok()?;
        Some((path.clone(), hash(&data)))
    };
    let hashes = written.iter().filter_map(mark).collect();
    let file = model.out_dir.join(FILE);
    let text = serde_json::to_vec_pretty(&Saved { model, hashes });
    let text = text.map_err(|e| ServiceError::invalid(file.display(), e))?;
    std::fs::write(&file, text).map_err(|e| ServiceError::io(&file, e))
}

/// FNV-1a: nobody gains from forging it, and it never changes with the
/// Rust version.
fn hash(data: &[u8]) -> String {
    let mix = |h: u64, b: &u8| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", data.iter().fold(0xcbf2_9ce4_8422_2325, mix))
}
