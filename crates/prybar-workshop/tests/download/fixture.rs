use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use prybar_workshop::download::{download_with, DownloadOptions, DownloadReport};
use prybar_workshop::MockFetch;

/// A real GMA built from a one-file addon, as Steam would install it.
pub fn gma(dir: &Path, name: &str) -> PathBuf {
    let src = dir.join(format!("src_{name}"));
    let lua = src.join("lua/autorun");
    std::fs::create_dir_all(&lua).unwrap();
    std::fs::write(lua.join(format!("{name}.lua")), b"print(1)").unwrap();
    let json = format!(r#"{{"title":"{name}","type":"tool","tags":["fun"]}}"#);
    std::fs::write(src.join("addon.json"), json).unwrap();
    let out = dir.join(format!("{name}.gma"));
    prybar_gma::pack(&src, &out).unwrap();
    out
}

/// An install folder holding one GMA, like `workshop/content/4000/<id>`.
pub fn install(dir: &Path, id: u64) -> PathBuf {
    let folder = dir.join(format!("content/{id}"));
    std::fs::create_dir_all(&folder).unwrap();
    let file = gma(dir, &format!("item{id}"));
    std::fs::rename(file, folder.join("addon.gma")).unwrap();
    folder
}

pub fn run(fetch: &MockFetch, ids: &[u64], out: &Path) -> DownloadReport {
    let opts = DownloadOptions {
        app_id: 4000,
        ids: ids.to_vec(),
        out: out.to_path_buf(),
        keep_gma: false,
        force: false,
    };
    download_with(fetch, &opts, &mut |_| {}, &AtomicBool::new(false)).unwrap()
}
