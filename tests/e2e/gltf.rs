//! glTF export of real game models, checked against the parsed MDL:
//! skeleton joints, LOD 0 triangles and morph targets of every body
//! group choice, and one animation per kept sequence with its frames,
//! the sequences of `$includemodel` files included (read on their own
//! here, so the merge is not checked against itself).
//! Run with `PRYBAR_E2E_GAME_DIR=<.../GarrysMod/garrysmod> cargo test
//! -p prybar-e2e -- --ignored`; the Khronos validator and Blender side
//! is `scripts/verify/gltf_e2e.py`.

#[path = "gltf_include.rs"]
mod include;

use include::with_includes;
use prybar_e2e::{expect, glb, models};
use prybar_mdl::ir::ModelIr;
use prybar_service::model::{export, open, ExportOptions};
use serde_json::Value;
use std::path::Path;

#[test]
#[ignore = "needs real game files: set PRYBAR_E2E_GAME_DIR"]
fn real_models_export_what_the_mdl_holds() {
    let Some(game) = std::env::var_os("PRYBAR_E2E_GAME_DIR") else {
        eprintln!("PRYBAR_E2E_GAME_DIR is not set: nothing checked");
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
    let done = report
        .models
        .first()
        .ok_or(format!("{:?}", report.failures))?;
    let bytes = std::fs::read(&done.file).map_err(|e| e.to_string())?;
    let doc = glb::json(&bytes).ok_or("not a glb")?;
    same(&ir, &doc, &with_includes(r, &ir, done)?)
}

/// Every difference between what `ir` asks for and `doc` holds.
fn same(ir: &ModelIr, doc: &Value, anims: &[(String, u64)]) -> Result<(), String> {
    let mut diffs = Vec::new();
    let joints = doc["skins"][0]["joints"].as_array().map_or(0, Vec::len);
    if joints != ir.bones.len() {
        diffs.push(format!("joints {joints} != bones {}", ir.bones.len()));
    }
    let (want, got) = (expect::choices(ir), glb::choices(doc));
    if want != got {
        diffs.push(format!("body groups: want {want:?}\n got {got:?}"));
    }
    let (want, got) = (anims.to_vec(), glb::animations(doc));
    if want != got {
        let only = |a: &[(String, u64)], b: &[(String, u64)]| -> Vec<(String, u64)> {
            a.iter().filter(|x| !b.contains(x)).cloned().collect()
        };
        diffs.push(format!(
            "animations: {} wanted, {} written; only wanted {:?}; only written {:?}",
            want.len(),
            got.len(),
            only(&want, &got),
            only(&got, &want)
        ));
    }
    diffs.is_empty().then_some(()).ok_or(diffs.join("; "))
}
