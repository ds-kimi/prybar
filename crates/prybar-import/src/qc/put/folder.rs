// limits: allow fns -- one type; its files and their index change together
use std::collections::HashMap;

use crate::qc::refs::Ref;
use crate::qc::Output;
use crate::read::Files;

/// The files to write. Windows and macOS see `A.smd` and `a.smd` as one.
pub struct Folder {
    files: Vec<Output>,
    /// By lower case path; and who wrote it first.
    index: HashMap<String, (usize, String)>,
}

impl Folder {
    /// A folder that holds the QC files.
    pub fn new(files: Vec<Output>) -> Self {
        let named = files.iter().enumerate();
        let index = named.map(|(i, f)| (f.0.to_lowercase(), (i, "the QC".into())));
        Folder {
            index: index.collect(),
            files,
        }
    }

    /// Writes `text` for `to`. The first text for a file stays.
    pub fn write(&mut self, to: &Ref, text: String, warnings: &mut Vec<String>) {
        let known = |p: &&String| {
            let path = p.to_lowercase();
            path.ends_with(".smd") || path.ends_with(".vta")
        };
        let Some(path) = to.path.as_ref().filter(known) else {
            let what = format!("{}: {:?} cannot be written", to.at, to.said);
            warnings.push(format!("{what}: name an SMD or VTA in the QC's own folder"));
            return;
        };
        match self.index.get(&path.to_lowercase()) {
            None => self.add(path, text.into_bytes(), &to.at),
            Some((i, by)) if self.files[*i].1 != text.as_bytes() => {
                let what = format!("{}: {path} is already used by {by}", to.at);
                warnings.push(format!("{what} for something else, which was kept"));
            }
            Some(_) => {}
        }
    }

    /// Copies the file that is there already, and gives its path.
    pub fn keep(
        &mut self,
        to: &Ref,
        files: &mut dyn Files,
        warnings: &mut Vec<String>,
    ) -> Option<String> {
        let found = to.path.as_ref().and_then(|path| {
            if self.index.contains_key(&path.to_lowercase()) {
                return Some(None);
            }
            Some(Some((path, files.read(path).ok()?)))
        });
        let Some(found) = found else {
            let what = format!("{}: nothing in the file matches {:?}", to.at, to.said);
            warnings.push(format!("{what}, and it is not next to the QC either"));
            return None;
        };
        let (path, data) = found?;
        self.add(path, data, &to.at);
        Some(path.clone())
    }

    fn add(&mut self, path: &str, data: Vec<u8>, by: &str) {
        let at = (self.files.len(), by.to_owned());
        self.index.insert(path.to_lowercase(), at);
        self.files.push((path.into(), data));
    }

    pub fn done(self) -> Vec<Output> {
        self.files
    }
}
