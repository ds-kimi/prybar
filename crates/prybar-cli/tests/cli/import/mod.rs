//! `import` through the binary: every flag, on glTF our exporter writes
//! from synthetic models.

mod compile;
mod flags;
mod painted;
mod refused;

use assert_cmd::Command;
use prybar_mdl::ir::ModelIr;
use std::path::{Path, PathBuf};

/// `<dir>/<name>.glb` of `ir`, as a user exports it.
fn glb(dir: &Path, name: &str, ir: &ModelIr) -> PathBuf {
    let doc = prybar_gltf::export_with(ir, &Default::default(), &mut painted::Painted);
    let data = doc.glb();
    let file = dir.join(name).with_extension("glb");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, data.unwrap()).unwrap();
    file
}

/// `prybar import <file> -o <dir>/<out>`.
fn import(dir: &Path, file: &Path, out: &str) -> Command {
    let mut cmd = super::fixture::prybar(dir);
    cmd.arg("import").arg(file).arg("-o").arg(dir.join(out));
    cmd
}

/// The text of every file in `dir` that ends in `ending`, joined.
fn texts(dir: &Path, ending: &str) -> String {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with(ending))
        .collect();
    files.sort();
    let read = |p: &PathBuf| std::fs::read_to_string(p).unwrap();
    files.iter().map(read).collect()
}
