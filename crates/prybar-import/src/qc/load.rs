use std::sync::Arc;

use super::path::{inside, with_ending};
use super::statement::{split, Statement};
use super::token::Token;
use super::words::tokens;
use super::Output;
use crate::read::Files;
use crate::Error;

/// studiomdl's own depth is 8; a loop must stop somewhere.
const MAX_DEPTH: usize = 16;
/// Counted each time a file is included: a few that include each other
/// would else be read without end.
const MAX_INCLUDES: usize = 256;
const MAX_BYTES: usize = 8 << 20;

/// A QC and the files it includes.
pub struct Qc {
    pub(super) files: Vec<Output>,
    pub(super) statements: Vec<Statement>,
    pub(super) warnings: Vec<String>,
}

/// What reading has gathered so far.
#[derive(Default)]
struct Reader {
    files: Vec<Output>,
    words: Vec<Token>,
    warnings: Vec<String>,
    /// Files and bytes read, repeated ones too.
    count: usize,
    bytes: usize,
}

impl Qc {
    /// Reads `name` and what it includes from `files`, the folder the QC
    /// is in.
    pub fn read(name: &str, files: &mut dyn Files) -> Result<Self, Error> {
        let mut all = Reader::default();
        all.follow(name, files, 0)
            .map_err(|why| Error::Invalid(format!("Cannot read {name}: {why}")))?;
        Ok(Qc {
            files: all.files,
            statements: split(all.words),
            warnings: all.warnings,
        })
    }
}

impl Reader {
    /// Reads one file, and in place of each `$include`, in braces or not,
    /// the one it names.
    fn follow(&mut self, name: &str, files: &mut dyn Files, depth: usize) -> Result<(), String> {
        let data = files.read(name)?;
        self.count += 1;
        self.bytes = self.bytes.saturating_add(data.len());
        let words = tokens(&String::from_utf8_lossy(&data), &Arc::from(name));
        if self.files.iter().all(|f| f.0 != name) {
            self.files.push((name.into(), data));
        }
        let mut words = words.into_iter();
        while let Some(word) = words.next() {
            if !word.is("$include") {
                self.words.push(word);
                continue;
            }
            let path = words.next().map(|w| w.text).unwrap_or_default();
            if let Err(why) = self.include(&path, files, depth) {
                let what = format!("{}: $include {path:?} was not read", word.at());
                self.warnings.push(format!("{what}: {why}"));
            }
        }
        Ok(())
    }

    /// Taken from the folder of the main QC, `$pushd` or not.
    fn include(&mut self, path: &str, files: &mut dyn Files, depth: usize) -> Result<(), String> {
        if depth > MAX_DEPTH || self.count > MAX_INCLUDES || self.bytes > MAX_BYTES {
            return Err("it includes too many files".into());
        }
        let path = inside("", path).ok_or("it is outside the QC's folder")?;
        self.follow(&with_ending(path, "qci"), files, depth + 1)
    }
}
