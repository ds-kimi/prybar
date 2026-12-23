//! `.blend` files through a real Blender. Skipped where there is none.

mod script;

use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;

use prybar_tools::blender::{export_glb, find, Exported};
use prybar_tools::ToolError;

/// Saves in `dir` the `.blend` that `python` builds (`bpy` is there, the
/// scene is empty), or `None` without Blender.
fn blend(dir: &Path, python: &str) -> Option<std::path::PathBuf> {
    let Ok(blender) = find() else {
        eprintln!("skip: no Blender (set PRYBAR_BLENDER)");
        return None;
    };
    let file = dir.join("-my model.blend");
    let save = "bpy.ops.wm.save_as_mainfile(filepath=sys.argv[-1])";
    let empty = "import bpy, sys\nbpy.ops.wm.read_factory_settings(use_empty=True)";
    let done = Command::new(blender)
        .args(["-b", "--factory-startup", "--python-exit-code", "3"])
        .args(["--python-expr", &format!("{empty}\n{python}\n{save}")])
        .arg("--")
        .arg(&file)
        .output()
        .unwrap();
    let log = String::from_utf8_lossy(&done.stdout);
    let err = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{log}{err}");
    Some(file)
}

fn export(blend: &Path) -> Result<Exported, ToolError> {
    export_glb(&find().unwrap(), blend, &AtomicBool::new(false))
}

/// The JSON of a GLB.
fn json(glb: &[u8]) -> serde_json::Value {
    assert_eq!(&glb[..4], b"glTF");
    let size = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&glb[20..20 + size]).unwrap()
}
