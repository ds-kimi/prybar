use super::path::{inside, with_ending};
use super::token::{tokens, Token};
use super::Output;
use crate::read::Files;
use crate::Error;

/// studiomdl's own depth is 8; a loop must stop somewhere.
const MAX_DEPTH: usize = 16;
const MAX_FILES: usize = 256;
const MAX_BYTES: usize = 32 << 20;

/// One command of a QC with everything up to the next one.
pub struct Statement {
    /// Lower case, with its `$`.
    pub command: String,
    pub words: Vec<Token>,
    /// The file it is in, and the folder `$pushd` set.
    pub file: String,
    pub folder: String,
}

/// A QC and the files it includes.
pub struct Qc {
    pub(super) files: Vec<Output>,
    pub(super) statements: Vec<Statement>,
    pub(super) warnings: Vec<String>,
}

impl Qc {
    /// Reads `name` and what it includes from `files`, the folder the QC
    /// is in.
    pub fn read(name: &str, files: &mut dyn Files) -> Result<Self, Error> {
        let mut qc = Qc {
            files: Vec::new(),
            statements: Vec::new(),
            warnings: Vec::new(),
        };
        let read = qc.follow(name, (files, &mut Vec::new()), 0);
        read.map_err(|why| Error::Invalid(format!("Cannot read {name}: {why}")))?;
        Ok(qc)
    }

    /// Reads one file, and at each `$include` the one it names.
    fn follow(
        &mut self,
        name: &str,
        (files, folders): (&mut dyn Files, &mut Vec<String>),
        depth: usize,
    ) -> Result<(), String> {
        let data = files.read(name)?;
        let text = String::from_utf8_lossy(&data).into_owned();
        if self.files.iter().all(|f| f.0 != name) {
            self.files.push((name.into(), data));
        }
        for mut one in split(&text, name) {
            one.folder = folders.last().cloned().unwrap_or_default();
            let word = one.words.first().map(|w| w.text.clone());
            let word = word.unwrap_or_default();
            match one.command.as_str() {
                "$include" => {
                    let read = self.include(&word, (files, folders), depth);
                    let line = one.words.first().map_or(0, |w| w.line);
                    let what = format!("{name} line {line}: $include {word:?} was not read");
                    self.warnings
                        .extend(read.err().map(|why| format!("{what}: {why}")));
                }
                "$pushd" => folders.push(format!("{}/{word}", one.folder)),
                "$popd" => drop(folders.pop()),
                _ => self.statements.push(one),
            }
        }
        Ok(())
    }

    /// Taken from the folder of the main QC, `$pushd` or not.
    fn include(
        &mut self,
        path: &str,
        around: (&mut dyn Files, &mut Vec<String>),
        depth: usize,
    ) -> Result<(), String> {
        let total: usize = self.files.iter().map(|f| f.1.len()).sum();
        if depth > MAX_DEPTH || self.files.len() > MAX_FILES || total > MAX_BYTES {
            return Err("it includes too many files".into());
        }
        let path = inside("", path).ok_or("it is outside the QC's folder")?;
        self.follow(&with_ending(path, "qci"), around, depth + 1)
    }
}

/// The commands of one file. One starts at a bare `$word` outside every
/// brace.
fn split(text: &str, file: &str) -> Vec<Statement> {
    let mut out: Vec<Statement> = Vec::new();
    let mut depth = 0usize;
    for token in tokens(text) {
        let macro_name = token.text.len() > 1 && token.text.ends_with('$');
        if depth == 0 && !token.quoted && token.text.starts_with('$') && !macro_name {
            out.push(Statement {
                command: token.text.to_lowercase(),
                words: Vec::new(),
                file: file.into(),
                folder: String::new(),
            });
            continue;
        }
        if token.is("{") {
            depth += 1;
        } else if token.is("}") {
            depth = depth.saturating_sub(1);
        }
        if let Some(last) = out.last_mut() {
            last.words.push(token);
        }
    }
    out
}
