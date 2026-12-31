use super::{Folder, Marks};
use crate::model::{model_files, put};
use crate::{Result, ServiceError};
use prybar_import::{Import, Qc};
use std::path::Path;

/// The files studiomdl needs, not written yet.
pub struct Project {
    /// Name of the QC in `files`.
    pub qc: String,
    pub files: Vec<(String, Vec<u8>)>,
    /// The QC and what it includes, whatever their endings.
    pub(super) scripts: Vec<String>,
    /// Whether the QC is someone's, copied as it was.
    pub copied: bool,
}

/// `import` as a project of its own, or as the files `qc` names.
pub fn project(import: &mut Import, qc: Option<(Qc, Folder)>) -> Result<Project> {
    let copied = qc.is_some();
    let named = qc.as_ref().map(|q| q.0.scripts());
    let files = match qc {
        Some((qc, mut folder)) => qc.write(import, &mut folder),
        None => model_files(&import.ir, false),
    };
    // The QC to keep comes before those it includes.
    let is_qc = |f: &&(String, Vec<u8>)| f.0.to_lowercase().ends_with(".qc");
    let qc = files.iter().find(is_qc).map(|f| f.0.clone());
    let qc = qc.ok_or_else(|| ServiceError::invalid(&import.ir.name, "no QC was made"))?;
    Ok(Project {
        scripts: named.unwrap_or_else(|| vec![qc.clone()]),
        qc,
        files,
        copied,
    })
}

impl Project {
    /// The files people edit.
    fn edited(&self) -> impl Iterator<Item = &(String, Vec<u8>)> {
        self.files.iter().filter(|f| self.scripts.contains(&f.0))
    }

    /// An error when writing would lose a QC someone worked on.
    pub fn check(&self, marks: &Marks) -> Result<()> {
        let lost = |f: &&(String, Vec<u8>)| {
            marks
                .edited(&f.0, self.copied)
                .is_some_and(|old| old != f.1)
        };
        let Some((name, _)) = self.edited().find(lost) else {
            return Ok(());
        };
        Err(ServiceError::Usage(format!(
            "{name} in the output folder was changed by hand, or is not from an import: to keep \
             it, import with like set to that file; to replace it, use overwrite"
        )))
    }

    /// Writes everything into `dir`; returns the count.
    pub fn write(
        &self,
        marks: &Marks,
        (dir, overwrite): (&Path, bool),
        notes: &mut Vec<String>,
    ) -> Result<usize> {
        if !overwrite {
            self.check(marks)?;
        }
        for (name, data) in self.edited() {
            marks.note(name, data, self.copied)?;
        }
        put(&self.files, dir, notes)
    }
}
