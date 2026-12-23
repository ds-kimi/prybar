use std::path::Path;

use prybar_service::import::{ImportedModel, Status};
use prybar_service::ExitCode;

use super::folder::{glb, options, run};

/// Imports the model of `dir` once, and adds a line to its QC and to its
/// first VMT, as people do.
fn worked_on(dir: &Path) -> (String, ImportedModel, [std::path::PathBuf; 2]) {
    let file = glb(dir, "crate");
    let model = run(&[&file], &options(dir)).models.remove(0);
    let vmt = model.out_dir.join(&model.materials[0].vmt);
    for file in [&model.qc, &vmt] {
        let text = std::fs::read_to_string(file).unwrap();
        std::fs::write(file, format!("// mine\n{text}")).unwrap();
    }
    let files = [model.qc.clone(), vmt];
    (file, model, files)
}

fn mine(file: &Path) -> bool {
    std::fs::read_to_string(file).unwrap().contains("// mine")
}

/// A second import never throws away what was done by hand, and says how
/// to go on.
#[test]
fn hand_made_changes_survive_the_next_import() {
    let dir = tempfile::tempdir().unwrap();
    let (file, model, [qc, vmt]) = worked_on(dir.path());
    let mut opts = options(dir.path());
    let report = run(&[&file], &opts);
    assert!(report.models.is_empty());
    let failure = &report.failures[0];
    assert_eq!(failure.code, ExitCode::Usage as u8);
    assert!(failure.error.contains("like"), "{}", failure.error);
    // With the QC to keep: the meshes and textures are written again.
    let smd = model.out_dir.join("a.smd");
    std::fs::write(&smd, "old").unwrap();
    std::fs::remove_file(&model.textures[0].file).unwrap();
    opts.like = Some(qc.display().to_string());
    for _ in 0..2 {
        let report = run(&[&file], &opts);
        let status: Vec<_> = report.models[0]
            .materials
            .iter()
            .map(|m| m.status)
            .collect();
        assert_eq!(status, [Status::Kept, Status::Written]);
        assert!(mine(&qc) && mine(&vmt));
    }
    assert!(std::fs::read_to_string(&smd).unwrap().contains("triangles"));
    assert!(model.textures[0].file.is_file());
    (opts.like, opts.overwrite) = (None, true);
    assert!(run(&[&file], &opts).failures.is_empty());
    assert!(!mine(&qc) && !mine(&vmt));
}

/// Keeping a QC does not make it prybar's, and what an import leaves out
/// stays known.
#[test]
fn later_imports_still_know_whose_files_are_whose() {
    let dir = tempfile::tempdir().unwrap();
    let (file, _, [qc, vmt]) = worked_on(dir.path());
    let mut opts = options(dir.path());
    opts.like = Some(qc.display().to_string());
    opts.no_materials = true;
    assert!(run(&[&file], &opts).failures.is_empty());
    // Another QC of that name is no reason to lose this one either.
    let other = dir.path().join(qc.file_name().unwrap());
    std::fs::write(&other, "$modelname x.mdl").unwrap();
    opts.like = Some(other.display().to_string());
    assert_eq!(run(&[&file], &opts).failures.len(), 1);
    (opts.like, opts.no_materials) = (None, false);
    assert_eq!(run(&[&file], &opts).failures.len(), 1);
    assert!(mine(&qc));
    std::fs::remove_file(&qc).unwrap();
    let report = run(&[&file], &opts);
    let status: Vec<_> = report.models[0]
        .materials
        .iter()
        .map(|m| m.status)
        .collect();
    assert_eq!(status, [Status::Kept, Status::Written]);
    assert!(mine(&vmt));
}
