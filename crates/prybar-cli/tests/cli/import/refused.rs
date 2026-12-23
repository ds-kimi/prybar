use super::{glb, import};
use crate::fixture::json;
use prybar_testkit::models::rig;

#[test]
fn bad_input_and_options_give_their_codes() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = glb(dir, "a", &rig());
    json(import(dir, &dir.join("none.glb"), "out"), 3);
    std::fs::write(dir.join("junk.glb"), "junk").unwrap();
    json(import(dir, &dir.join("junk.glb"), "out"), 4);
    std::fs::write(dir.join("a.txt"), "text").unwrap();
    json(import(dir, &dir.join("a.txt"), "out"), 4);
    for flags in [["--scale", "0"], ["--fps", "0"], ["--game", "nope"]] {
        let mut cmd = import(dir, &file, "out");
        cmd.args(flags);
        json(cmd, 2);
    }
    import(dir, &file, "out").arg("--compile").assert().code(2);
    let mut cmd = import(dir, &file, "out");
    cmd.arg("--like").arg(dir.join("none.mdl"));
    json(cmd, 3);
    assert!(!dir.join("out").exists());
    let mut cmd = import(dir, &file, "mixed");
    cmd.arg(dir.join("junk.glb"));
    let v = json(cmd, 7);
    assert_eq!(v["failures"][0]["code"], 4);
}

#[test]
fn a_blend_needs_a_working_blender() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = dir.join("a.blend");
    std::fs::write(&file, "BLENDER").unwrap();
    let mut cmd = import(dir, &file, "out");
    cmd.env("PRYBAR_BLENDER", dir.join("no-blender"));
    assert_eq!(json(cmd, 2)["failures"][0]["code"], 2);
}

#[cfg(unix)]
#[test]
fn a_blender_that_fails_is_a_tool_error() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = dir.join("a.blend");
    std::fs::write(&file, "BLENDER").unwrap();
    let mut cmd = import(dir, &file, "out");
    cmd.env("PRYBAR_BLENDER", "/usr/bin/false");
    json(cmd, 6);
}

#[test]
fn like_takes_a_model_or_keeps_a_qc() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let file = glb(dir, "a", &rig());
    let mdl = crate::fixture::model(dir, "orig");
    let mut cmd = import(dir, &file, "merged");
    cmd.arg("--like").arg(mdl);
    json(cmd, 0);
    let made = json(import(dir, &file, "made"), 0);
    let qc = made["models"][0]["qc"].as_str().unwrap();
    let text = std::fs::read_to_string(qc).unwrap();
    std::fs::write(qc, format!("// mine\n{text}")).unwrap();
    // Edited by hand: importing over it needs a word from the user.
    json(import(dir, &file, "made"), 2);
    let mut cmd = import(dir, &file, "kept");
    cmd.arg("--like").arg(qc);
    let v = json(cmd, 0);
    let copy = v["models"][0]["qc"].as_str().unwrap();
    assert!(std::fs::read_to_string(copy)
        .unwrap()
        .starts_with("// mine"));
}
