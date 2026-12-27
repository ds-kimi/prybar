use crate::Result;
use std::fs::File;
use std::path::{Path, PathBuf};

/// Files written under a `.part` name and renamed only once the whole
/// pack is ready. A numbered archive replaced earlier would no longer
/// match the old dir file, so a pack that fails half way would ruin the
/// previous one. What is not renamed is removed on drop.
#[derive(Default)]
pub(crate) struct Staged {
    pending: Vec<PathBuf>,
}

impl Staged {
    pub fn create(&mut self, path: &Path) -> Result<File> {
        let file = File::create(part(path))?;
        self.pending.push(path.to_path_buf());
        Ok(file)
    }

    /// Every writer must be closed: Windows does not rename open files.
    pub fn commit(mut self) -> Result<()> {
        while let Some(path) = self.pending.first() {
            std::fs::rename(part(path), path)?;
            self.pending.remove(0);
        }
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        for path in &self.pending {
            // Nothing more can be done about a leftover here.
            drop(std::fs::remove_file(part(path)));
        }
    }
}

fn part(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".part");
    PathBuf::from(name)
}
