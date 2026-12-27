use std::path::{Path, PathBuf};

use prybar_gma::{pack, Gma};

fn addon(dir: &Path) -> PathBuf {
    let src = dir.join("a");
    let lua = src.join("lua/autorun");
    std::fs::create_dir_all(&lua).unwrap();
    std::fs::write(lua.join("a.lua"), b"print(1)").unwrap();
    let json = r#"{"title":"t","type":"tool","tags":["fun"]}"#;
    std::fs::write(src.join("addon.json"), json).unwrap();
    src
}

#[test]
fn a_failed_pack_keeps_the_previous_gma() {
    let tmp = tempfile::tempdir().unwrap();
    let src = addon(tmp.path());
    let out = tmp.path().join("a.gma");
    pack(&src, &out).unwrap();
    let before = std::fs::read(&out).unwrap();
    // The temporary file cannot be created where a folder already sits.
    std::fs::create_dir_all(tmp.path().join("a.gma.part")).unwrap();
    std::fs::write(src.join("lua/autorun/b.lua"), b"print(2)").unwrap();
    assert!(pack(&src, &out).is_err());
    assert_eq!(std::fs::read(&out).unwrap(), before);
}

/// Needs the right to create links; skipped where Windows refuses it.
#[test]
fn a_dangling_link_is_skipped() {
    let tmp = tempfile::tempdir().unwrap();
    let src = addon(tmp.path());
    let gone = tmp.path().join("gone.lua");
    let link = src.join("lua/autorun/dead.lua");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&gone, &link).is_ok();
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&gone, &link).is_ok();
    if !made {
        return;
    }
    let out = tmp.path().join("a.gma");
    assert_eq!(pack(&src, &out).unwrap(), 1);
    assert_eq!(Gma::open(&out).unwrap().entries.len(), 1);
}

/// The first pack leaves `a.gma` in the folder; the second must not take
/// it for content, which the whitelist would refuse.
#[test]
fn repacking_into_the_source_skips_the_output() {
    let tmp = tempfile::tempdir().unwrap();
    let src = addon(tmp.path());
    let out = src.join("a.gma");
    assert_eq!(pack(&src, &out).unwrap(), 1);
    assert_eq!(pack(&src, &out).unwrap(), 1);
}
