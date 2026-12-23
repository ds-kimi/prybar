//! The Blender Python of `docs/agents/blender.md`, run as an agent would.

use std::path::Path;
use std::process::Command;

use prybar_tools::blender;

use super::folder::{glb, options, run};

/// The code blocks of the guide in order, without the list's indent.
fn code(guide: &str) -> String {
    let blocks = guide.split("```python\n").skip(1);
    let lines = blocks.flat_map(|b| b.split("```").next().unwrap_or_default().lines());
    let flat = lines.map(|l| l.strip_prefix("   ").unwrap_or(l));
    flat.collect::<Vec<_>>().join("\n")
}

/// Runs open, edit and export of the guide on `from`, giving `to`.
fn follow(program: &Path, from: &str, to: &Path) {
    let guide = include_str!("../../../../docs/agents/blender.md");
    let script = code(guide)
        .replace("/abs/dir/crate/crate.glb", from)
        .replace("/abs/edited/crate.glb", &to.display().to_string());
    let file = to.with_extension("py");
    std::fs::write(&file, script).unwrap();
    let made = Command::new(program)
        .args(["-b", "--factory-startup", "--python-exit-code", "3"])
        .arg("--python")
        .arg(&file)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&made.stderr);
    assert!(made.status.success(), "{text}");
}

#[test]
fn the_code_of_the_guide_works() {
    let Ok(program) = blender::find() else {
        eprintln!("skip: no Blender (set PRYBAR_BLENDER)");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join("edited.glb");
    follow(&program, &glb(dir.path(), "crate"), &to);
    let report = run(&[to.to_str().unwrap()], &options(dir.path()));
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let model = &report.models[0];
    assert_eq!(model.warnings, [""; 0]);
    let names: Vec<_> = model.materials.iter().map(|m| m.name.as_str()).collect();
    assert!(names.iter().any(|n| n.ends_with("_blue")), "{names:?}");
    let qc = std::fs::read_to_string(&model.qc).unwrap();
    for word in ["$lod", "$collisionmodel", "$attachment"] {
        assert!(qc.contains(word), "no {word} in {qc}");
    }
}
