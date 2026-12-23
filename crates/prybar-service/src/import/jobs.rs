use super::{ImportOptions, ImportReport};
use crate::model::{failure, place, Placed};
use crate::source::files;
use crate::{ExitCode, Result, ServiceError};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// One file to import, and its project folder.
pub struct Job {
    pub file: PathBuf,
    /// Name of the file without extension.
    pub stem: String,
    pub dir: PathBuf,
}

/// What the import reads, by extension.
pub fn readable(name: &str) -> bool {
    let ext = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    let known = ["glb", "gltf", "blend"];
    known.iter().any(|k| ext.eq_ignore_ascii_case(k))
}

/// One job per file the arguments name. An argument that names nothing
/// lands in `failures`; a file named twice is a warning.
pub fn jobs(args: &[String], opts: &ImportOptions, report: &mut ImportReport) -> Result<Vec<Job>> {
    let mut placed = Placed {
        ending: Some(""),
        ..Placed::default()
    };
    let (mut done, mut out) = (HashSet::new(), Vec::new());
    for arg in args {
        let (found, root) = match named(arg, opts.recursive) {
            Ok(found) => found,
            Err(e) if e.exit_code() == ExitCode::Usage => return Err(e),
            Err(e) => {
                report.failures.push(failure(arg, &e));
                continue;
            }
        };
        let root = root.to_string_lossy();
        for file in found {
            let real = std::fs::canonicalize(&file).unwrap_or_else(|_| file.clone());
            if !done.insert(real) {
                let w = format!("{}: already imported in this run, skipped", file.display());
                report.warnings.push(w);
                continue;
            }
            out.push(job(file, &root, opts, &mut placed));
        }
    }
    report.warnings.append(&mut placed.warnings);
    Ok(out)
}

fn job(file: PathBuf, root: &str, opts: &ImportOptions, placed: &mut Placed) -> Job {
    let path = file.with_extension("").to_string_lossy().into_owned();
    let stem = path.rsplit(['/', '\\']).next().unwrap_or(&path).to_owned();
    let dir = place(&opts.out, opts.flat, (root, &path, &stem), placed);
    Job { file, stem, dir }
}

/// The files `arg` (a file, folder or wildcard) names, and the folder
/// they are under.
pub fn named(arg: &str, recursive: bool) -> Result<(Vec<PathBuf>, PathBuf)> {
    let (found, root) = files(Path::new(arg), recursive, &readable)?;
    if found.is_empty() {
        let what = format!("no .glb, .gltf or .blend matches {arg}");
        return Err(ServiceError::NotFound(what));
    }
    // A file named outright is not filtered.
    if !found[0].to_str().is_some_and(readable) {
        let what = "only .glb, .gltf and .blend files can be imported";
        return Err(ServiceError::invalid(arg, what));
    }
    Ok((found, root))
}
