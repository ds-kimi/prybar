//! The Blender Python of `docs/agents/blender.md`, run as an agent would.

use std::path::Path;
use std::process::Command;

use prybar_service::import::ImportedModel;
use prybar_tools::blender;

use crate::folder::{glb, options, run};

/// Opened after the export again: the code must not touch a file that
/// holds work.
const AGAIN: &str = "try:
    exec(OPEN)
except RuntimeError as e:
    assert 'holds other work' in str(e)
else:
    raise SystemExit(4)
";

/// Open, edit and export, without the list's indent.
fn script(from: &str, to: &Path) -> String {
    let guide = include_str!("../../../../../docs/agents/blender.md").replace("\r\n", "\n");
    let block = |b: &str| {
        let lines = b.split("```").next().unwrap_or_default().lines();
        let flat: Vec<_> = lines.map(|l| l.strip_prefix("   ").unwrap_or(l)).collect();
        flat.join("\n") + "\n"
    };
    let blocks: Vec<String> = guide.split("```python\n").skip(1).map(block).collect();
    assert_eq!(blocks.len(), 3);
    let all = format!("{}OPEN = {:?}\n{AGAIN}", blocks.concat(), blocks[0]);
    // Python reads a backslash as an escape.
    all.replace("/abs/dir/crate/crate.glb", &from.replace('\\', "/"))
        .replace(
            "/abs/edited/crate.glb",
            &to.display().to_string().replace('\\', "/"),
        )
}

fn follow(program: &Path, from: &str, to: &Path) {
    let file = to.with_extension("py");
    std::fs::write(&file, script(from, to)).unwrap();
    let made = Command::new(program)
        .args(["-b", "--factory-startup", "--python-exit-code", "3"])
        .arg("--python")
        .arg(&file)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&made.stderr);
    assert!(made.status.success(), "{text}");
}

/// The files of `model` that hold points, and how far those reach along X.
fn widths(model: &ImportedModel) -> Vec<(String, f64)> {
    let wide = |name: &str| {
        let text = std::fs::read_to_string(model.out_dir.join(name)).unwrap();
        let points = text.split_once("triangles").map_or(&*text, |t| t.1).lines();
        let x = points.filter_map(|l| {
            let all: Result<Vec<f64>, _> = l.split_whitespace().map(str::parse).collect();
            all.ok().filter(|n| n.len() >= 7).map(|n| n[1].abs())
        });
        x.fold(0.0, f64::max)
    };
    let names = crate::folder::listed(&model.out_dir).into_iter();
    let held = names.filter(|n| n.ends_with(".vta") || n.ends_with(".smd"));
    held.map(|n| (n.clone(), wide(&n))).collect()
}

#[test]
fn the_code_of_the_guide_works() {
    let Ok(program) = blender::find() else {
        eprintln!("skip: no Blender (set PRYBAR_BLENDER)");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let (from, to) = (glb(dir.path(), "crate"), dir.path().join("edited.glb"));
    follow(&program, &from, &to);
    let report = run(&[&from, to.to_str().unwrap()], &options(dir.path()));
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    let [before, after] = &report.models[..] else {
        panic!("{} models", report.models.len());
    };
    assert_eq!(after.warnings, before.warnings);
    let names: Vec<_> = after.materials.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["skin_blue", "metal"]);
    let (was, now) = (widths(before), widths(after));
    assert_eq!(was.len(), now.len());
    for ((file, was), (other, now)) in was.iter().zip(&now) {
        assert_eq!(file, other);
        assert!((was * 1.1 - now).abs() < 1e-3, "{file}: {was} to {now}");
    }
}
