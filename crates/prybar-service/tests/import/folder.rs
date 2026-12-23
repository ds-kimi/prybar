use std::path::{Path, PathBuf};

use prybar_gltf::{export_with, Options};
use prybar_service::import::{import, ImportOptions, ImportReport};

use super::support::Painted;

/// `living` as a user has it: `<dir>/in/<name>.glb`.
pub fn glb(dir: &Path, name: &str) -> String {
    let ir = prybar_testkit::models::living();
    let opts = Options {
        lods: true,
        physics: true,
        ..Options::default()
    };
    let doc = export_with(&ir, &opts, &mut Painted);
    let file = dir.join("in").join(name).with_extension("glb");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, doc.glb().unwrap()).unwrap();
    file.display().to_string()
}

pub fn run(args: &[&str], opts: &ImportOptions) -> ImportReport {
    let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    import(&args, opts, &|_| ()).unwrap()
}

/// Every file below `dir`, `/`-separated and sorted.
pub fn listed(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    let mut todo = vec![dir.to_path_buf()];
    while let Some(at) = todo.pop() {
        for entry in std::fs::read_dir(at).unwrap() {
            let path: PathBuf = entry.unwrap().path();
            match path.is_dir() {
                true => todo.push(path),
                false => out.push(path.strip_prefix(dir).unwrap().display().to_string()),
            }
        }
    }
    out.sort();
    out.into_iter().map(|p| p.replace('\\', "/")).collect()
}

/// Imports into `<dir>/out`.
pub fn options(dir: &Path) -> ImportOptions {
    ImportOptions {
        out: dir.join("out"),
        ..ImportOptions::default()
    }
}
