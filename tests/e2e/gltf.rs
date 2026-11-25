//! glTF export of real game models, checked against the parsed MDL:
//! skeleton joints, LOD 0 triangles and morph targets of every body
//! group choice, and one animation per kept sequence with its frames.
//! Run with `PRYBAR_E2E_GAME_DIR=<.../GarrysMod/garrysmod> cargo test
//! -p prybar-e2e -- --ignored`; the Khronos validator and Blender side
//! is `scripts/verify/gltf_e2e.py`.

use prybar_e2e::{expect, glb, models};
use prybar_service::model::{export, open, ExportOptions};
use serde_json::Value;
use std::path::Path;

#[test]
#[ignore = "needs real game files: set PRYBAR_E2E_GAME_DIR"]
fn real_models_export_what_the_mdl_holds() {
    let Some(game) = std::env::var_os("PRYBAR_E2E_GAME_DIR") else {
        return;
    };
    let refs = models::refs(Path::new(&game));
    assert!(!refs.is_empty(), "no known package under {game:?}");
    let out = tempfile::tempdir().unwrap();
    let mut problems = Vec::new();
    for r in &refs {
        if let Err(e) = check(r, out.path()) {
            problems.push(format!("{r}: {e}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Exports `r` into `out` and compares the file with its MDL.
fn check(r: &str, out: &Path) -> Result<(), String> {
    let ir = open(r).map_err(|e| e.to_string())?;
    let opts = ExportOptions {
        out: out.to_path_buf(),
        flat: true,
        ..ExportOptions::default()
    };
    let report = export(&[r.to_owned()], &opts, &|_| {}).map_err(|e| e.to_string())?;
    let file = &report
        .models
        .first()
        .ok_or(format!("{:?}", report.failures))?
        .file;
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let doc = glb::json(&bytes).ok_or("not a glb")?;
    same(&ir, &doc)
}

/// Every difference between what `ir` asks for and `doc` holds.
fn same(ir: &prybar_mdl::ir::ModelIr, doc: &Value) -> Result<(), String> {
    let mut diffs = Vec::new();
    let joints = doc["skins"][0]["joints"].as_array().map_or(0, Vec::len);
    if joints != ir.bones.len() && !(joints == 0 && ir.bones.len() <= 1) {
        diffs.push(format!("joints {joints} != bones {}", ir.bones.len()));
    }
    for (part, i, tris, targets) in expect::choices(ir) {
        let got = glb::choice(doc, &part, i);
        if got != Some((tris, targets)) {
            diffs.push(format!("{part}/{i}: want ({tris}, {targets}), got {got:?}"));
        }
    }
    let (want, got) = (expect::animations(ir), glb::animations(doc));
    if want != got {
        diffs.push(format!("animations: want {want:?}\n got {got:?}"));
    }
    diffs.is_empty().then_some(()).ok_or(diffs.join("; "))
}
