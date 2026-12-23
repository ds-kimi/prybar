use crate::{source, ServiceError};
use std::path::{Path, PathBuf};

/// The QC files the arguments name (files, folders, `dir/*.qc`
/// wildcards), sorted and deduplicated, plus one error per argument that
/// names nothing.
pub fn qc_files(args: &[String], recursive: bool) -> (Vec<PathBuf>, Vec<(String, ServiceError)>) {
    let (mut files, mut bad) = (Vec::new(), Vec::new());
    for arg in args {
        match one(Path::new(arg), recursive) {
            Ok(found) if found.is_empty() => {
                let e = ServiceError::NotFound(format!("no .qc matches {arg}"));
                bad.push((arg.clone(), e));
            }
            Ok(found) => files.extend(found),
            Err(e) => bad.push((arg.clone(), e)),
        }
    }
    files.sort();
    files.dedup();
    (files, bad)
}

/// `out/*` must not send the SMDs and VTAs next to the QC to studiomdl.
fn one(path: &Path, recursive: bool) -> Result<Vec<PathBuf>, ServiceError> {
    let qc = |name: &str| name.to_lowercase().ends_with(".qc");
    Ok(source::files(path, recursive, &qc)?.0)
}
