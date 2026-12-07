use prybar_service::deps::{Dep, DepsOptions, DepsReport};
use std::path::{Path, PathBuf};

pub fn opts(games: &[&Path]) -> DepsOptions {
    DepsOptions {
        recursive: false,
        game_dirs: Some(games.iter().map(|g| g.to_path_buf()).collect()),
        with: None,
    }
}

pub fn dep<'a>(r: &'a DepsReport, path: &str) -> &'a Dep {
    let found = r.files.iter().find(|d| d.path == path);
    found.unwrap_or_else(|| panic!("{path} not in {:#?}", r.files))
}

pub fn pack(src: &Path, out: &Path) {
    let req = prybar_service::ops::PackRequest {
        src: PathBuf::from(src),
        out: out.to_path_buf(),
        vpk_version: 2,
        chunk_size: None,
    };
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    prybar_service::ops::pack(&req).unwrap();
}

/// Dependencies of one model file or folder, searched with `games`.
pub fn run(model: &Path, games: &[&Path]) -> prybar_service::Result<DepsReport> {
    let arg = model.to_string_lossy().into_owned();
    prybar_service::deps::deps(&[arg], &opts(games))
}
