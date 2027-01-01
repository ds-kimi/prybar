//! Where compiled models go: the game, next to the QC, or a folder.

use super::s;
use crate::fixture::{json, prybar};
use std::path::Path;
use tempfile::tempdir;

/// Writes the model into the folder after `-game`, as studiomdl does;
/// `bad.qc` fails after that, `idle.qc` writes nothing.
const TOOL: &str = "for a; do qc=$a; done\n\
    [ -f \"$2/gameinfo.txt\" ] || { echo 'ERROR: no gameinfo'; exit 1; }\n\
    case $qc in *idle.qc) exit 0;; esac\n\
    mkdir -p \"$2/models/p\"\necho new > \"$2/models/p/x.mdl\"\necho new > \"$2/models/p/x.phy\"\n\
    echo \"writing $2/models/p/x.mdl:\"\n\
    case $qc in *bad.qc) echo 'ERROR: broken'; exit 1;; esac\n";

fn setup(tmp: &Path) {
    let game = tmp.join("game");
    std::fs::create_dir_all(game.join("models/p")).unwrap();
    std::fs::write(game.join("gameinfo.txt"), "GameInfo {}").unwrap();
    std::fs::write(game.join("models/p/x.mdl"), "old").unwrap();
    std::fs::write(tmp.join("studiomdl.sh"), TOOL).unwrap();
    let (dir, tool) = (s(&game), tmp.join("studiomdl.sh"));
    let cfg = format!(
        "[[games]]\nname = \"Test\"\ngame_dir = '{dir}'\nstudiomdl = '{}'\n",
        s(&tool)
    );
    std::fs::write(tmp.join("config.toml"), cfg).unwrap();
    std::fs::create_dir_all(tmp.join("src")).unwrap();
    for name in ["a.qc", "bad.qc", "idle.qc"] {
        std::fs::write(tmp.join("src").join(name), "").unwrap();
    }
}

fn run(tmp: &Path, qc: &str, extra: &[&str], code: i32) -> serde_json::Value {
    let mut cmd = prybar(tmp);
    cmd.env("PRYBAR_WINE", "/bin/sh");
    cmd.args(["compile", s(&tmp.join("src").join(qc)), "-g", "test"]);
    cmd.args(extra);
    json(cmd, code)
}

#[test]
fn models_go_where_asked_and_the_game_keeps_its_own() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    setup(dir);
    let (out, installed) = (dir.join("out"), dir.join("game/models/p/x.mdl"));
    let old = || std::fs::read_to_string(&installed).unwrap() == "old";
    run(dir, "bad.qc", &["-o", s(&out)], 6);
    let idle = run(dir, "idle.qc", &["-o", s(&out)], 6);
    assert_eq!(idle["errors"][0]["text"], "studiomdl wrote no model");
    assert!(!out.exists(), "a failed compile leaves nothing");
    let r = run(dir, "a.qc", &["-o", s(&out)], 0);
    let made = ["x.mdl", "x.phy"].map(|f| out.join("models/p").join(f));
    assert_eq!(r["outputs"], serde_json::json!(made));
    assert!(made.iter().all(|f| f.is_file()) && old());
    let r = run(dir, "a.q*", &["--beside-qc"], 0);
    let beside = dir.join("src/compiled/models/p/x.mdl");
    assert_eq!(r["items"][0]["outputs"][0], s(&beside));
    assert!(beside.is_file() && old());
    run(dir, "a.qc", &[], 0);
    assert!(!old(), "the game folder is the default");
}
