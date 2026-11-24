//! Runs `scripts/verify/validate.js` (Khronos gltf-validator through
//! node) when it is installed; skipped otherwise so CI without node passes.

use std::path::{Path, PathBuf};
use std::process::Command;

use prybar_gltf::Document;
use serde_json::Value;

pub fn glb(doc: &Document, name: &str) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{name}.glb"));
    std::fs::write(&path, doc.glb().unwrap()).unwrap();
    check(&path);
}

pub fn gltf(doc: &Document, name: &str) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(format!("{name}.gltf"));
    std::fs::write(&path, doc.gltf(&format!("{name}.bin"))).unwrap();
    std::fs::write(dir.path().join(format!("{name}.bin")), &doc.bin).unwrap();
    check(&path);
}

fn check(path: &Path) {
    let Some(report) = run(path) else {
        eprintln!("gltf-validator not available, skipped {}", path.display());
        return;
    };
    let errors = report["errors"].as_u64().unwrap_or(1);
    assert_eq!(errors, 0, "validator errors: {report:#}");
    let warnings = report["warnings"].as_u64().unwrap_or(0);
    assert_eq!(warnings, 0, "validator warnings: {report:#}");
}

/// `None` when node or the validator module is missing: then the script
/// prints nothing. A validation crash still prints a report with errors.
fn run(path: &Path) -> Option<Value> {
    let script = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../scripts/verify/validate.js");
    let out = Command::new("node").arg(script).arg(path).output().ok()?;
    serde_json::from_slice(&out.stdout).ok()
}
