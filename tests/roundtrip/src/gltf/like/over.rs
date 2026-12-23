use prybar_export::qc::{decompile_files, QcOptions};
use prybar_import::{Files, Import, Qc};
use prybar_mdl::ir::ModelIr;
use std::collections::HashMap;

struct Folder(HashMap<String, String>);

impl Files for Folder {
    fn read(&mut self, path: &str) -> Result<Vec<u8>, String> {
        let text = self.0.get(path).ok_or("no such file")?;
        Ok(text.clone().into_bytes())
    }
}

/// `back` written over the decompile of `ir`: every file again, the QC
/// untouched.
pub fn over(ir: &ModelIr, mut back: Import) -> Result<Vec<String>, String> {
    let files = decompile_files(ir, QcOptions::default());
    let mut folder = Folder(files.into_iter().map(|f| (f.name, f.text)).collect());
    let qc = folder.0.keys().find(|n| n.ends_with(".qc")).cloned();
    let qc = qc.ok_or("the decompile has no QC")?;
    let before = back.report.warnings.len();
    let read = Qc::read(&qc, &mut folder).map_err(|e| e.to_string())?;
    let out = read.write(&mut back, &mut folder);
    let mut diffs = Vec::new();
    if out.len() != folder.0.len() {
        diffs.push(format!(
            "--like {qc}: {} files of {}",
            out.len(),
            folder.0.len()
        ));
    }
    let text = out.iter().find(|f| f.0 == qc);
    if text.is_none_or(|f| f.1 != folder.0[&qc].as_bytes()) {
        diffs.push(format!("--like {qc}: the QC changed"));
    }
    let warned = back.report.warnings[before..].iter();
    // Expected: glTF has no eyelids, no ragdolls and no root motion.
    let expected = [
        "also holds eyelids",
        "ragdoll's collision",
        "stay as the files next to the QC",
    ];
    let known = |w: &&String| expected.iter().any(|e| w.contains(e));
    let warned = warned.filter(|w| !known(w));
    diffs.extend(warned.map(|w| format!("--like {qc}: {w}")));
    Ok(diffs)
}
