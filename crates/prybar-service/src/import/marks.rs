// limits: allow fns -- one type; its fields are private to these steps
use crate::model::replace;
use crate::{Result, ServiceError};
use prybar_io::safe_join;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The report of an import, kept in its folder.
const FILE: &str = "import.json";
/// Goes before the hash of a QC the import only copied.
const COPY: &str = "copy:";
/// Versions remembered per file.
const VERSIONS: usize = 8;

type Hashes = BTreeMap<String, Vec<String>>;

/// What imports wrote into a folder that people edit by hand (QC, VMT),
/// so the next one can tell their work from its own. The default knows
/// no folder and keeps nothing.
#[derive(Debug, Clone, Default)]
pub struct Marks {
    dir: Option<PathBuf>,
    known: RefCell<Hashes>,
}

#[derive(Default, Serialize, Deserialize)]
struct Saved<T> {
    #[serde(flatten)]
    model: T,
    #[serde(default)]
    hashes: Hashes,
}

impl Marks {
    /// The marks earlier imports left in `dir`.
    pub fn read(dir: &Path) -> Self {
        let text = super::files::read(&dir.join(FILE)).unwrap_or_default();
        let saved = serde_json::from_slice::<Saved<serde::de::IgnoredAny>>(&text);
        Marks {
            dir: Some(dir.to_path_buf()),
            known: saved.map(|s| s.hashes).unwrap_or_default().into(),
        }
    }

    /// The file at `path` below the folder, when it is there and no
    /// import wrote it that way. One that an import only copied counts,
    /// unless `copies` are to be replaced as well.
    pub fn edited(&self, path: &str, copies: bool) -> Option<Vec<u8>> {
        let data = std::fs::read(safe_join(self.dir.as_ref()?, path)?).ok()?;
        let (hash, known) = (hash(&data), self.known.borrow());
        let ours = |k: &String| *k == hash || (copies && k.strip_prefix(COPY) == Some(&hash));
        let ours = known.get(path).is_some_and(|k| k.iter().any(ours));
        (!ours).then_some(data)
    }

    /// Remembers that `data` is about to be written to `path`. Before, as
    /// an import that stops half way must not make its own files look
    /// like someone's work.
    ///
    /// A `copy` that is there already may be the original itself.
    pub fn note(&self, path: &str, data: &[u8], copy: bool) -> Result<()> {
        let there = || Some(std::fs::read(safe_join(self.dir.as_ref()?, path)?).ok()? == data);
        if copy && there() == Some(true) {
            return Ok(());
        }
        let mark = format!("{}{}", if copy { COPY } else { "" }, hash(data));
        let mut known = self.known.borrow_mut();
        let all = known.entry(path.to_owned()).or_default();
        all.retain(|k| *k != mark);
        all.push(mark);
        let old = all.len().saturating_sub(VERSIONS);
        all.drain(..old);
        drop(known);
        self.save(())
    }

    /// Writes `import.json`, with the report of a finished `model`.
    pub fn save(&self, model: impl Serialize) -> Result<()> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        let file = dir.join(FILE);
        let hashes = self.known.borrow().clone();
        let text = serde_json::to_vec_pretty(&Saved { model, hashes });
        let text = text.map_err(|e| ServiceError::invalid(file.display(), e))?;
        std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
        replace(&file, &text)
    }
}

/// FNV-1a: nobody gains from forging it, and it never changes with the
/// Rust version.
fn hash(data: &[u8]) -> String {
    let mix = |h: u64, b: &u8| (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", data.iter().fold(0xcbf2_9ce4_8422_2325, mix))
}
