//! Creating links needs rights Windows does not always grant; each test
//! only checks behaviour where the link could be made.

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

fn link(target: &Path, link: &Path) -> bool {
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link).is_ok();
    #[cfg(windows)]
    return match target.is_dir() {
        true => std::os::windows::fs::symlink_dir(target, link).is_ok(),
        false => std::os::windows::fs::symlink_file(target, link).is_ok(),
    };
}

#[test]
fn a_link_inside_the_addon_is_followed() {
    let tmp = tempfile::tempdir().unwrap();
    let src = addon(tmp.path());
    let real = src.join("materials/real");
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("s.vmt"), b"x").unwrap();
    if !link(&real, &src.join("materials/shared")) {
        return;
    }
    let out = tmp.path().join("a.gma");
    pack(&src, &out).unwrap();
    let gma = Gma::open(&out).unwrap();
    assert!(gma
        .entries
        .iter()
        .any(|e| e.path == "materials/shared/s.vmt"));
}

#[test]
fn a_link_out_of_the_addon_fails_the_pack() {
    let tmp = tempfile::tempdir().unwrap();
    let src = addon(tmp.path());
    let secret = tmp.path().join("secret.txt");
    std::fs::write(&secret, b"key").unwrap();
    if !link(&secret, &src.join("lua/x.lua")) {
        return;
    }
    let out = tmp.path().join("a.gma");
    let err = pack(&src, &out).unwrap_err().to_string();
    assert!(err.contains("lua/x.lua"), "{err}");
    assert!(!out.exists());
}
