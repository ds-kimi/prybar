use std::collections::HashMap;

use prybar_export::qc::{decompile_files, QcOptions};
use prybar_import::{Files, Import, Output, Qc};
use prybar_mdl::ir::ModelIr;

use super::whole;
use crate::support::read;

/// A folder in memory.
pub struct Folder(pub HashMap<String, String>);

impl Files for Folder {
    fn read(&mut self, path: &str) -> Result<Vec<u8>, String> {
        let text = self.0.get(path).ok_or("no such file")?;
        Ok(text.clone().into_bytes())
    }
}

/// `ir` as a decompile leaves it.
pub fn decompiled(ir: &ModelIr, split: bool) -> Folder {
    let files = decompile_files(ir, QcOptions { split });
    Folder(files.into_iter().map(|f| (f.name, f.text)).collect())
}

/// `ir`, exported and read back, written over `qc` in `folder`.
pub fn over(ir: &ModelIr, qc: &str, folder: &mut Folder) -> (Import, Vec<Output>) {
    let mut import = read(&whole(ir)).unwrap();
    let out = Qc::read(qc, folder).unwrap().write(&mut import, folder);
    (import, out)
}
