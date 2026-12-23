//! A stand-in for the import that also "compiles".

use std::path::{Path, PathBuf};

use prybar_service::import::{
    inputs, Compiled, ImportOptions, ImportReport, ImportedModel, Status, WrittenMaterial,
};
use prybar_service::model::Failure;
use prybar_service::tools::{CompileItem, Game};
use prybar_tools::compile::CompileReport;

/// Imports every file but those named `bad`. With `compile`, one named
/// `error` fails; the others become the `sample.mdl` next to them.
pub(crate) fn import(
    _: Option<&Game>,
    args: &[String],
    opts: &ImportOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<ImportReport, String> {
    let (files, _) = inputs(&args[0], opts.recursive).map_err(|e| e.to_string())?;
    let mut report = ImportReport::default();
    for file in files {
        let input = file.display().to_string();
        progress(&input);
        if input.contains("bad") {
            let error = "not a glTF file".to_owned();
            report.failures.push(Failure {
                input,
                error,
                code: 4,
            });
            continue;
        }
        report.models.push(model(&file, opts));
    }
    Ok(report)
}

fn model(file: &Path, opts: &ImportOptions) -> ImportedModel {
    let text = |t: &str| vec![t.to_owned()];
    ImportedModel {
        input: file.display().to_string(),
        out_dir: opts.out.clone(),
        qc: opts.out.join("a.qc"),
        modelname: opts.name.clone().unwrap_or("props/a.mdl".into()),
        files: 3,
        warnings: text("no extras in the file"),
        fixes: text("2 vertices had 4 bones"),
        notes: text("idle made from the bind pose"),
        skins: Vec::new(),
        limits: Vec::new(),
        materials: vec![WrittenMaterial {
            name: "a".into(),
            status: Status::Written,
            vmt: "materials/a.vmt".into(),
            location: None,
        }],
        textures: Vec::new(),
        compile: opts.compile.then(|| compiled(file)),
    }
}

fn compiled(file: &Path) -> Compiled {
    let ok = !file.to_string_lossy().contains("error");
    let run = CompileReport {
        success: ok,
        exit_code: Some(i32::from(!ok)),
        errors: Vec::new(),
        warnings: Vec::new(),
        outputs: Vec::new(),
        log: String::new(),
    };
    Compiled {
        item: CompileItem::from_report("a.qc".into(), run, false),
        mdl: ok.then(|| file.with_file_name("sample.mdl")),
        log: Some(PathBuf::from("compile.log")),
        missing: Vec::new(),
    }
}
