use prybar_service::import::ImportOptions;
use prybar_service::ExitCode;

use super::folder::{glb, listed, options, run};

#[test]
fn a_whole_project_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let opts = options(dir.path());
    let report = run(&[&glb(dir.path(), "crate")], &opts);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let model = &report.models[0];
    assert_eq!(model.out_dir, out.join("crate"));
    assert_eq!(model.modelname, "test/living.mdl");
    insta::assert_snapshot!("files", listed(&model.out_dir).join("\n"));
    insta::assert_snapshot!("qc", std::fs::read_to_string(&model.qc).unwrap());
    let saved = std::fs::read(model.out_dir.join("import.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(saved["modelname"], "test/living.mdl");
}

#[test]
fn a_folder_keeps_its_tree_and_bad_files_do_not_stop_it() {
    let dir = tempfile::tempdir().unwrap();
    glb(dir.path(), "a/crate");
    glb(dir.path(), "b/crate");
    std::fs::write(dir.path().join("in/bad.gltf"), "{").unwrap();
    std::fs::write(dir.path().join("in/notes.txt"), "no model").unwrap();
    let mut opts = ImportOptions {
        out: dir.path().join("out"),
        recursive: true,
        no_materials: true,
        ..ImportOptions::default()
    };
    let input = dir.path().join("in").display().to_string();
    let report = run(&[&input], &opts);
    let dirs: Vec<_> = report.models.iter().map(|m| m.out_dir.clone()).collect();
    assert_eq!(dirs, ["a/crate", "b/crate"].map(|d| opts.out.join(d)));
    assert!(!dirs[0].join("materials").exists());
    assert_eq!(report.failures.len(), 1, "{:?}", report.failures);
    assert_eq!(report.failures[0].code, ExitCode::InvalidInput as u8);
    // Both hold the name of the one model they were exported from.
    assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
    opts.flat = true;
    opts.out = dir.path().join("flat");
    let report = run(&[&input], &opts);
    assert_eq!(report.models[1].out_dir, opts.out.join("crate_2"));
}

/// The name in the file is anybody's, and studiomdl writes there.
#[test]
fn a_file_cannot_name_a_model_outside_the_game() {
    let dir = tempfile::tempdir().unwrap();
    let mut ir = prybar_testkit::models::rig();
    ir.name = "..\\../../evil/x.mdl".into();
    let glb = prybar_gltf::export(&ir, &Default::default()).glb().unwrap();
    let file = dir.path().join("x.glb");
    std::fs::write(&file, glb).unwrap();
    let report = run(&[file.to_str().unwrap()], &options(dir.path()));
    let model = &report.models[0];
    assert_eq!(model.modelname, "evil/x.mdl");
    assert!(model.warnings.iter().any(|w| w.contains("outside models/")));
    let qc = std::fs::read_to_string(&model.qc).unwrap();
    assert!(qc.starts_with("$modelname \"evil/x.mdl\""), "{qc}");
}
