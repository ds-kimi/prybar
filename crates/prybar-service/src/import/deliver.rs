use super::project::Project;
use super::{compile, ImportOptions, ImportedModel, Marks};
use crate::model::model_files;
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use std::path::Path;

/// Writes a model changed here, not read from a file, as an import would:
/// the same project folder, with the same care for a QC changed by hand.
pub(crate) fn deliver(
    mut ir: ModelIr,
    (input, dir): (&str, &Path),
    overwrite: bool,
) -> Result<ImportedModel> {
    let project = own(&ir)?;
    let marks = Marks::read(dir);
    let files = project.write(&marks, (dir, overwrite), &mut ir.notes)?;
    let qc = prybar_io::safe_join(dir, &project.qc);
    let model = ImportedModel {
        input: input.to_owned(),
        out_dir: dir.to_path_buf(),
        qc: qc.ok_or_else(|| ServiceError::invalid(&project.qc, "unsafe file name"))?,
        modelname: ir.name,
        files,
        warnings: Vec::new(),
        fixes: Vec::new(),
        notes: ir.notes,
        skins: Vec::new(),
        limits: Vec::new(),
        materials: Vec::new(),
        textures: Vec::new(),
        compile: None,
    };
    marks.save(&model)?;
    Ok(model)
}

/// Runs the studiomdl of `game` on `model`; how it went is told there.
pub(crate) fn compile(game: &str, model: &mut ImportedModel, progress: &(dyn Fn(&str) + Sync)) {
    let models = std::slice::from_mut(model);
    compile::all(game, &ImportOptions::default(), models, progress);
}

/// The files of a model that came from no file of its own.
fn own(ir: &ModelIr) -> Result<Project> {
    let files = model_files(ir, false);
    let qc = files.iter().find(|f| f.0.to_lowercase().ends_with(".qc"));
    let qc = qc.ok_or_else(|| ServiceError::invalid(&ir.name, "no QC was made"))?;
    let qc = qc.0.clone();
    Ok(Project {
        scripts: vec![qc.clone()],
        qc,
        files,
        copied: false,
    })
}
