use super::s;
use crate::fixture::{json, model, prybar};
use std::path::{Path, PathBuf};
use tempfile::tempdir;

/// A game configured as `gmod` with one model per kind of place.
fn game(tmp: &Path) -> PathBuf {
    let dir = tmp.join("game");
    model(&dir, "loose_drum");
    model(&dir.join("addons/x"), "addon_drum");
    let src = tmp.join("src");
    model(&src, "packed_drum");
    std::fs::write(src.join("addon.json"), r#"{"title":"t","type":"model"}"#).unwrap();
    for out in ["addons/y.gma", "pak_dir.vpk"] {
        let mut cmd = prybar(tmp);
        cmd.args(["pack", s(&src), "-o", s(&dir.join(out))]);
        json(cmd, 0);
    }
    configure(tmp, &dir);
    dir
}

fn configure(tmp: &Path, dir: &Path) {
    // Single quotes: a TOML literal, for the `\` of Windows paths.
    let toml = format!("[[games]]\nname = \"gmod\"\ngame_dir = '{}'\n", s(dir));
    std::fs::write(tmp.join("config.toml"), toml).unwrap();
}

#[test]
fn inspect_opens_what_find_returns() {
    let tmp = tempdir().unwrap();
    game(tmp.path());
    let mut cmd = prybar(tmp.path());
    cmd.args(["find", "DRUM", "-g", "GMod", "--ext", "mdl"]);
    let r = json(cmd, 0);
    let hits = r["hits"].as_array().unwrap();
    let origins: Vec<_> = hits.iter().map(|h| h["origin"].as_str().unwrap()).collect();
    let want = ["addon_folder", "game_folder", "game_vpk", "addon_gma"];
    assert_eq!(origins, want);
    assert_eq!(
        (r["total"].as_u64(), &r["truncated"]),
        (Some(4), &false.into())
    );
    assert_eq!(r["searched"]["addon_gma"], 1);
    for h in hits {
        let mut cmd = prybar(tmp.path());
        cmd.args(["inspect", h["ref"].as_str().unwrap()]);
        assert_eq!(json(cmd, 0)["version"], 49);
    }
    let out = prybar(tmp.path())
        .args(["find", "drum", "-g", "gmod", "--limit", "1"])
        .assert()
        .success();
    let text = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    assert!(
        text.contains("addon_drum") && text.contains("(truncated), 0 skipped"),
        "{text}"
    );
}

#[test]
fn exit_codes() {
    let tmp = tempdir().unwrap();
    let run = |args: &[&str], code| {
        let mut cmd = prybar(tmp.path());
        cmd.arg("find").args(args);
        json(cmd, code)
    };
    run(&["drum", "-g", "gmod"], 2);
    configure(tmp.path(), &tmp.path().join("uninstalled"));
    run(&["drum", "-g", "gmod"], 3);
    game(tmp.path());
    run(&["", "-g", "gmod"], 2);
    run(&["drum", "-g", "gmod", "--limit", "5001"], 2);
    assert_eq!(run(&["nothing", "-g", "gmod"], 0)["total"], 0);
}
