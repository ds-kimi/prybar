//! What only a real Blender can tell; skipped where there is none.

mod guide;

use std::path::{Path, PathBuf};
use std::process::Command;

use prybar_service::import::Status;
use prybar_tools::blender;

use crate::folder::{options, run};

/// The rigged model `scripts/verify/make_blend.py` builds, saved in `dir`
/// as a user would; `None` without Blender.
fn column(dir: &Path) -> Option<PathBuf> {
    let program = blender::find().ok()?;
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/verify/make_blend.py");
    let file = dir.join("column.blend");
    let made = Command::new(program)
        .args(["-b", "--factory-startup", "--python-exit-code", "3"])
        .arg("--python")
        .arg(script)
        .arg("--")
        .args([&file, &dir.join("other.glb")])
        .output();
    assert!(made.unwrap().status.success());
    Some(file)
}

#[test]
fn a_blend_file_becomes_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let Some(file) = column(dir.path()) else {
        eprintln!("skip: no Blender (set PRYBAR_BLENDER)");
        return;
    };
    let opts = options(dir.path());
    let report = run(&[file.to_str().unwrap()], &opts);
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let model = &report.models[0];
    assert_eq!(model.warnings, [""; 0]);
    assert_eq!(model.modelname, "column.mdl");
    assert!(model.materials.iter().all(|m| m.status == Status::Written));
    assert_eq!(model.materials.len(), 2);
    let qc = std::fs::read_to_string(&model.qc).unwrap();
    for word in ["\"bend\"", "bulge", "$collisionmodel", "fps 30"] {
        assert!(qc.contains(word), "no {word} in {qc}");
    }
    // 31 frames at the scene's own rate.
    let bend = std::fs::read_to_string(model.out_dir.join("bend.smd")).unwrap();
    assert_eq!(bend.matches("time ").count(), 31);
}
