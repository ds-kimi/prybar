// limits: allow fns -- one helper per step of a test, all shared by the test files next to it
use prybar_service::find::{find_in, FindReport, FindRequest, Hit};
use prybar_service::tools::Game;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// A game folder with `files` in it, each holding its own path.
pub fn game(files: &[&str]) -> (TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("garrysmod");
    write(&dir, &["gameinfo.txt"]);
    write(&dir, files);
    (tmp, dir)
}

pub fn write(dir: &Path, files: &[&str]) {
    for f in files {
        let at = dir.join(f);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, f).unwrap();
    }
}

/// `files` packed as `out`, a `.gma` or a `.vpk`.
pub fn pack(out: &Path, files: &[&str]) {
    let src = tempfile::tempdir().unwrap();
    write(src.path(), files);
    if out.extension().is_some_and(|e| e == "gma") {
        let about = r#"{"title":"t","type":"model"}"#;
        std::fs::write(src.path().join("addon.json"), about).unwrap();
    }
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    let req = prybar_service::ops::PackRequest {
        src: src.path().to_path_buf(),
        out: out.to_path_buf(),
        vpk_version: 2,
        chunk_size: None,
    };
    prybar_service::ops::pack(&req).unwrap();
}

pub fn find(dir: &Path, query: &str) -> FindReport {
    try_find(dir, query, None, 200).unwrap()
}

pub fn try_find(
    dir: &Path,
    query: &str,
    ext: Option<&str>,
    limit: usize,
) -> prybar_service::Result<FindReport> {
    let game = Game {
        name: "garrysmod".into(),
        game_dir: dir.to_path_buf(),
        studiomdl: None,
        hlmv: None,
        packer: None,
    };
    let req = FindRequest {
        game: game.name.clone(),
        query: query.into(),
        ext: ext.map(str::to_owned),
        limit,
    };
    find_in(&game, &req)
}

/// `origin path` of each hit, as listed.
pub fn seen(r: &FindReport) -> Vec<String> {
    let line = |h: &Hit| format!("{} {}", h.origin.name(), h.path);
    r.hits.iter().map(line).collect()
}
