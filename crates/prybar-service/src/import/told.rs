use super::jobs::Job;
use super::{ImportedModel, MaterialsReport};
use crate::{Result, ServiceError};
use prybar_import::Import;

/// The report of one model: what reading it, its materials and its
/// `files` project files had to say, with the QC called `qc`.
pub fn told(
    import: Import,
    (made, files): (MaterialsReport, usize),
    job: &Job,
    qc: &str,
) -> Result<ImportedModel> {
    let unsafe_name = || ServiceError::invalid(qc, "unsafe file name");
    let (mut report, ir) = (import.report, import.ir);
    report.notes.extend(ir.notes);
    report.warnings.extend(made.warnings);
    report.fixes.extend(made.fixes);
    Ok(ImportedModel {
        input: job.file.display().to_string(),
        out_dir: job.dir.clone(),
        qc: prybar_io::safe_join(&job.dir, qc).ok_or_else(unsafe_name)?,
        modelname: ir.name,
        files,
        warnings: report.warnings,
        fixes: report.fixes,
        notes: report.notes,
        skins: report.skins,
        limits: report.limits,
        materials: made.materials,
        textures: made.textures,
        compile: None,
    })
}
