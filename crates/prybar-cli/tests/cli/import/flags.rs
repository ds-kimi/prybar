// limits: allow fns -- one test per group of flags
use super::{glb, import, texts};
use crate::fixture::json;
use prybar_testkit::models::{animated, rig};
use std::path::Path;

#[test]
fn folders_are_mirrored_or_flattened_and_names_are_set() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    glb(dir, "in/sub/crate", &rig());
    let input = dir.join("in");
    json(import(dir, &input, "none"), 3);
    let mut cmd = import(dir, &input, "tree");
    cmd.arg("-r");
    let v = json(cmd, 0);
    assert!(v["models"][0]["qc"].as_str().unwrap().contains("sub"));
    let mut cmd = import(dir, &input, "flat");
    cmd.args(["--recursive", "--flat", "--name", "props/box.mdl"]);
    let v = json(cmd, 0);
    assert_eq!(v["models"][0]["modelname"], "props/box.mdl");
    assert!(dir.join("flat/crate/box.qc").is_file());
}

#[test]
fn units_up_and_scale_move_the_vertices() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = glb(dir, "crate", &rig());
    let smd = |out: &str, flags: &[&str]| {
        let mut cmd = import(dir, &file, out);
        json(
            {
                cmd.args(flags);
                cmd
            },
            0,
        );
        texts(&dir.join(out).join("crate"), ".smd")
    };
    let plain = smd("plain", &[]);
    assert_eq!(smd("same", &["--units", "meters", "--up", "y"]), plain);
    assert_ne!(smd("inches", &["--units", "source"]), plain);
    assert_ne!(smd("z", &["--up", "z"]), plain);
    assert_ne!(smd("big", &["--scale", "2"]), plain);
}

#[test]
fn fps_applies_to_a_file_that_records_none() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = glb(dir, "swing", &animated());
    // Same length, so the GLB stays whole: our record is no longer read.
    let mut data = std::fs::read(&file).unwrap();
    let key = b"\"prybar\"";
    while let Some(at) = data.windows(key.len()).position(|w| w == key) {
        data[at + 1] = b'x';
    }
    std::fs::write(&file, data).unwrap();
    let mut cmd = import(dir, &file, "out");
    cmd.args(["--fps", "12"]);
    let v = json(cmd, 0);
    let qc = std::fs::read_to_string(v["models"][0]["qc"].as_str().unwrap()).unwrap();
    assert!(qc.contains("fps 12"), "{qc}");
}

#[test]
fn a_game_keeps_its_materials_until_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = glb(dir, "crate", &rig());
    let v = json(import(dir, &file, "first"), 0);
    let vmt = v["models"][0]["materials"][0]["vmt"].as_str().unwrap();
    let game = dir.join("game");
    std::fs::create_dir_all(game.join(vmt).parent().unwrap()).unwrap();
    std::fs::write(game.join(vmt), "\"VertexLitGeneric\" {}").unwrap();
    configure(dir, &game);
    let status = |out: &str, flags: &[&str]| {
        let mut cmd = import(dir, &file, out);
        cmd.args(["-g", "test"]).args(flags);
        json(cmd, 0)["models"][0]["materials"][0]["status"].clone()
    };
    assert_eq!(status("kept", &[]), "kept");
    assert_eq!(status("over", &["--overwrite"]), "written");
    let mut cmd = import(dir, &file, "bare");
    cmd.arg("--no-materials");
    json(cmd, 0);
    assert!(!dir.join("bare/crate/materials").exists());
    let said = import(dir, &file, "text").args(["--game", "test"]).assert();
    let said = String::from_utf8_lossy(&said.success().get_output().stdout).into_owned();
    assert!(said.contains("--overwrite writes it"), "{said}");
}

fn configure(dir: &Path, game: &Path) {
    let config = format!(
        "[[games]]\nname = \"test\"\ngame_dir = {:?}\n",
        game.display().to_string()
    );
    std::fs::write(dir.join("config.toml"), config).unwrap();
}
