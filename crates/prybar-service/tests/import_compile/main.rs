// limits: allow fns -- one test, which has the environment to itself
//! `compile` of an import, with a shell script in the place of studiomdl:
//! what prybar passes on and reports. Real compiles are the round-trip
//! harness's job. Alone in its binary, as it sets the environment.
#![cfg(unix)]

#[path = "../../../prybar-mdl/tests/common/mod.rs"]
mod mdl;

use std::path::Path;

use prybar_service::import::{import, ImportOptions, ImportReport, ImportedModel};
use prybar_service::model::{animate, AnimateOptions};
use prybar_service::tools::ItemStatus;

/// Prints what studiomdl does and copies a ready model into the game.
const GOOD: &str = "echo 'WARNING: a warning'\n\
    mkdir -p \"$2/models/test\"\ncp \"$(dirname \"$0\")\"/box.* \"$2/models/test/\"\n\
    echo \"writing $2/models/test/box.mdl:\"\n";
const BAD: &str = "echo 'ERROR: too bad'\n";
/// Ends well and writes nothing.
const IDLE: &str = "echo done\n";

fn setup(dir: &Path) {
    let game = dir.join("game");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(dir.join("box.mdl"), mdl::build()).unwrap();
    std::fs::write(dir.join("box.vvd"), mdl::geometry::vvd()).unwrap();
    let config = format!(
        "[[games]]\nname = \"test\"\ngame_dir = {:?}\nstudiomdl = {:?}\n",
        game.display().to_string(),
        dir.join("studiomdl.sh").display().to_string()
    );
    std::fs::write(dir.join("config.toml"), config).unwrap();
    std::env::set_var("PRYBAR_CONFIG", dir.join("config.toml"));
    std::env::set_var("PRYBAR_WINE", "/bin/sh");
    let mut ir = prybar_testkit::models::rig();
    ir.name = "test/box.mdl".into();
    let glb = prybar_gltf::export(&ir, &Default::default()).glb().unwrap();
    std::fs::write(dir.join("box.glb"), &glb).unwrap();
    std::fs::write(dir.join("again.glb"), &glb).unwrap();
}

fn compiled(dir: &Path, script: &str) -> ImportedModel {
    let mut report = all(dir, script, &["box.glb"]);
    report.models.remove(0)
}

fn all(dir: &Path, script: &str, files: &[&str]) -> ImportReport {
    std::fs::write(dir.join("studiomdl.sh"), script).unwrap();
    let opts = ImportOptions {
        out: dir.join("out"),
        game: Some("test".into()),
        compile: true,
        ..ImportOptions::default()
    };
    let inputs = files.iter().map(|f| dir.join(f).display().to_string());
    let report = import(&inputs.collect::<Vec<_>>(), &opts, &|_| ()).unwrap();
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    report
}

#[test]
fn a_compile_is_reported_with_what_is_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    setup(dir);
    let idle = compiled(dir, IDLE).compile.unwrap();
    assert_eq!(idle.item.status, ItemStatus::Failed);
    let why = idle.item.error.unwrap();
    assert!(why.contains("wrote no models/test/box.mdl"));
    let bad = compiled(dir, BAD).compile.unwrap();
    assert_eq!((bad.item.status, bad.item.code), (ItemStatus::Failed, 6));
    assert_eq!(bad.item.errors[0].text, "ERROR: too bad");
    assert!(bad.mdl.is_none());
    let model = compiled(dir, GOOD);
    let good = model.compile.as_ref().unwrap();
    assert_eq!(good.item.status, ItemStatus::Ok, "{good:?}");
    assert_eq!(good.item.warnings.len(), 1);
    assert_eq!(good.mdl, Some(dir.join("game/models/test/box.mdl")));
    let log = std::fs::read_to_string(good.log.as_ref().unwrap());
    assert!(log.unwrap().contains("a warning"));
    // The model the script copies has these missing on purpose.
    let missing = |path: &str| good.missing.iter().any(|m| m == path);
    assert!(missing("models/test/box.dx90.vtx"), "{:?}", good.missing);
    assert!(!missing("models/test/box.vvd"));
    let json = serde_json::to_value(&model).unwrap();
    assert_eq!(json["compile"]["status"], "ok");
    assert!(!uncopied(&model), "none written: {:?}", model.warnings);
    more(dir);
}

/// The rest, in the environment the first compiles set up.
fn more(dir: &Path) {
    again(dir);
    new_materials(dir);
    animated(dir);
    no_game_left(dir);
}

/// Called with the game compiled once.
fn again(dir: &Path) {
    // The model of the last compile is still there, and is not this one's.
    let stale = compiled(dir, IDLE).compile.unwrap();
    assert_eq!((stale.item.status, stale.mdl), (ItemStatus::Failed, None));
    // Two of one name take turns: the script fails when they overlap.
    let turns = format!("mkdir \"$2/busy\" || exit 1\nsleep 0.2\n{GOOD}rmdir \"$2/busy\"\n");
    let both = all(dir, &turns, &["box.glb", "again.glb"]);
    assert_eq!(both.warnings.len(), 1, "{:?}", both.warnings);
    let ok = |m: &ImportedModel| m.compile.as_ref().unwrap().item.status == ItemStatus::Ok;
    assert!(both.models.iter().all(ok), "{:?}", both.models);
}

fn uncopied(model: &ImportedModel) -> bool {
    model.warnings.iter().any(|w| w.contains("copy "))
}

/// A file prybar did not export brings materials of its own, which
/// studiomdl does not put in the game.
fn new_materials(dir: &Path) {
    let mut glb = std::fs::read(dir.join("box.glb")).unwrap();
    // Hides our record, and the checker that stands for "had no texture".
    for key in [&b"\"prybar\""[..], b"\"baseColorTexture\""] {
        let ends = glb.len() - key.len();
        let at: Vec<_> = (0..ends).filter(|&i| glb[i..].starts_with(key)).collect();
        at.iter().for_each(|&i| glb[i + 1] = b'x');
    }
    std::fs::write(dir.join("foreign.glb"), glb).unwrap();
    let script = GOOD.replace("models/test/box.mdl:", "models/foreign.mdl:");
    let script = format!("{script}cp \"$2/models/test/box.mdl\" \"$2/models/foreign.mdl\"\n");
    let model = all(dir, &script, &["foreign.glb"]).models.remove(0);
    assert!(uncopied(&model), "{model:?}");
    // Edited by hand they are kept, and still not in the game.
    for m in &model.materials {
        std::fs::write(model.out_dir.join(&m.vmt), "VertexLitGeneric {}").unwrap();
    }
    let model = all(dir, &script, &["foreign.glb"]).models.remove(0);
    assert!(uncopied(&model), "{model:?}");
}

/// An animation made from a spec compiles the same way.
fn animated(dir: &Path) {
    let spec = dir.join("spec.json");
    let text = r#"{"v": 1, "name": "up", "seconds": 1, "keys": [{"t": 1, "bone": "root", "move": [0, 0, 1]}]}"#;
    std::fs::write(&spec, text).unwrap();
    let opts = AnimateOptions {
        like: dir.join("box.mdl").display().to_string(),
        out: Some(dir.join("animated")),
        game: Some("test".into()),
        ..AnimateOptions::default()
    };
    for (script, code) in [(BAD, 6), (GOOD, 0)] {
        std::fs::write(dir.join("studiomdl.sh"), script).unwrap();
        let project = animate(std::slice::from_ref(&spec), &opts, &|_| ())
            .unwrap()
            .project
            .unwrap();
        assert_eq!(project.compile.unwrap().item.code, code);
    }
}

/// The game goes away while the files are read: the projects are written
/// by then, so they are still reported, each with why it did not compile.
fn no_game_left(dir: &Path) {
    let opts = ImportOptions {
        out: dir.join("late"),
        game: Some("test".into()),
        compile: true,
        ..ImportOptions::default()
    };
    let gone = |_: &str| std::fs::write(dir.join("config.toml"), "").unwrap();
    let report = import(&[dir.join("box.glb").display().to_string()], &opts, &gone).unwrap();
    let model = &report.models[0];
    assert!(model.qc.is_file());
    let item = &model.compile.as_ref().unwrap().item;
    assert_eq!(item.status, ItemStatus::Failed);
    assert!(item.code != 0 && item.error.is_some(), "{item:?}");
}
