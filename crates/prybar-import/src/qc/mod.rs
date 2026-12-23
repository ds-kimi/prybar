//! `--like <file.qc>`: the author's QC stays as it is, and the import is
//! written under the file names it already uses.
//!
//! This is no QC parser. It reads enough to know which SMD and VTA files
//! the QC names, and for what; everything else in it wins untouched.

mod load;
mod path;
mod put;
mod refs;
mod statement;
mod token;
mod words;

use std::collections::HashMap;

pub use load::Qc;
use refs::Ref;

use crate::read::Files;
use crate::Import;

/// A file to write: a path relative to the output folder, and its bytes.
pub type Output = (String, Vec<u8>);

impl Qc {
    /// Frames per second by sequence name, for [`crate::Options::rates`].
    pub fn rates(&self) -> HashMap<String, f32> {
        refs::rates(&self.statements)
    }

    /// Everything the QC needs: itself and its includes byte for byte,
    /// `import` under the names they use, and from `files` what the
    /// import does not have. What does not fit goes into the report. The
    /// model is left at the size of those files, before any `$scale`.
    pub fn write(self, import: &mut Import, files: &mut dyn Files) -> Vec<Output> {
        let mut warnings = self.warnings;
        refs::header(&self.statements, &mut import.ir);
        warnings.extend(refs::turned(&self.statements));
        match refs::scale(&self.statements) {
            1.0 => {}
            by => put::scale(&mut import.ir, 1.0 / by),
        }
        let refs: Vec<Ref> = refs::all(&self.statements);
        let mut out = put::Folder::new(self.files);
        put::all(import, &refs, (&mut out, files), &mut warnings);
        warnings.into_iter().for_each(|w| import.report.warn(w));
        out.done()
    }
}
