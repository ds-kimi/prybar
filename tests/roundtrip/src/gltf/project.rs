use super::like::EXPECTED;
use crate::compare::diff;
use crate::metrics::Metrics;
use crate::qc::{self, Tools};
use prybar_service::import::{import, ImportOptions, ImportedModel};
use prybar_service::model;
use std::path::Path;

/// Without the original model there is nothing to keep one from.
const RAGDOLL: &str = "collision mesh follows several bones";

/// `file`, an untouched copy of an export of `name`, through the import a
/// user runs: as a project of its own, then over the QC of that project.
/// With a studiomdl the first is compiled and compared with the original;
/// `told` says how that went, or why it did not run.
pub fn check(name: &str, file: &Path, told: &mut Option<String>) -> Result<Vec<String>, String> {
    let own = run(file, "project", name)?;
    let over = run(file, "project_qc", &own.qc.display().to_string())?;
    let known = |w: &&String| w.contains(RAGDOLL) || EXPECTED.iter().any(|e| w.contains(e));
    let warned = over.warnings.iter().filter(|w| !known(w));
    let warned = own.warnings.iter().chain(warned);
    let mut out: Vec<String> = warned.map(|w| format!("project: {w}")).collect();
    if own.files != over.files {
        out.push(format!("project: {} files, {}", own.files, over.files));
    }
    let same = |a: &Path, b: &Path| std::fs::read(a).ok() == std::fs::read(b).ok();
    if !same(&own.qc, &over.qc) {
        out.push("project: the QC to keep changed".into());
    }
    out.extend(blend(file, name, &own)?);
    out.extend(compiled(name, &own, told)?);
    Ok(out)
}

fn run(file: &Path, folder: &str, like: &str) -> Result<ImportedModel, String> {
    let opts = ImportOptions {
        out: file.with_file_name(folder),
        like: Some(like.to_owned()),
        ..ImportOptions::default()
    };
    let args = [file.display().to_string()];
    let report = import(&args, &opts, &|_| ()).map_err(|e| e.to_string())?;
    let failure = report.failures.first().map(|f| f.error.clone());
    let model = report.models.into_iter().next();
    model.ok_or_else(|| format!("{folder}: {}", failure.unwrap_or_default()))
}

fn compiled(
    name: &str,
    own: &ImportedModel,
    told: &mut Option<String>,
) -> Result<Vec<String>, String> {
    let root = prybar_tools::paths::gmod_dir();
    let tool = root.as_deref().map(qc::studiomdl).filter(|t| t.is_file());
    let (Some(root), Some(studiomdl)) = (root, tool) else {
        *told = Some("import NOT compiled: no studiomdl configured".into());
        return Ok(Vec::new());
    };
    let tools = Tools {
        studiomdl: &studiomdl,
        gameinfo: &root.join("garrysmod").join("gameinfo.txt"),
    };
    let before = model::open(name).map_err(|e| e.to_string())?;
    // Of its own each time: an older model must not pass for this one.
    let game = tempfile::tempdir().map_err(|e| e.to_string())?;
    Ok(
        match qc::compile(&own.qc, &own.modelname, game.path(), &tools) {
            Ok(after) => {
                *told = Some("import compiled and compared with the original".into());
                diff(&Metrics::of(&before), &Metrics::of(&after))
            }
            Err((stage, why)) => vec![format!("project {stage}: {why}")],
        },
    )
}

/// The scene of `file`, saved as a `.blend`: prybar's own export of it
/// must give the project `own`, file by file.
fn blend(file: &Path, name: &str, own: &ImportedModel) -> Result<Vec<String>, String> {
    let done = run(&file.with_extension("blend"), "project_blend", name)?;
    let told = done.notes.iter().chain(&done.warnings);
    let new = told.filter(|t| !own.notes.contains(t) && !own.warnings.contains(t));
    let mut out: Vec<String> = new.cloned().collect();
    for entry in std::fs::read_dir(&own.out_dir).map_err(|e| e.to_string())? {
        let file = entry.map_err(|e| e.to_string())?.path();
        let name = file.file_name().unwrap_or_default();
        let ours = file.extension().is_some_and(|e| e != "json" && e != "log");
        if ours && std::fs::read(&file).ok() != std::fs::read(done.out_dir.join(name)).ok() {
            out.push(format!("{} is not the same", name.to_string_lossy()));
        }
    }
    let tell = |what: String| format!("project of the .blend: {what}");
    Ok(out.into_iter().map(tell).collect())
}
