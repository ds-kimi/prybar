//! `compile` of an import, with a shell script in the place of studiomdl:
//! what prybar passes on and reports. Real compiles are the round-trip
//! harness's job. Alone in its binary, as it sets the environment.
#![cfg(unix)]

#[path = "../../../prybar-mdl/tests/common/mod.rs"]
mod mdl;

use std::path::Path;

use prybar_service::import::{import, ImportOptions, ImportedModel};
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
    let glb = prybar_gltf::export(&prybar_testkit::models::rig(), &Default::default());
    std::fs::write(dir.join("box.glb"), glb.glb().unwrap()).unwrap();
}

fn compiled(dir: &Path, script: &str) -> ImportedModel {
    std::fs::write(dir.join("studiomdl.sh"), script).unwrap();
    let opts = ImportOptions {
        out: dir.join("out"),
        game: Some("test".into()),
        compile: true,
        name: Some("test/box".into()),
        ..ImportOptions::default()
    };
    let input = dir.join("box.glb").display().to_string();
    let mut report = import(&[input], &opts, &|_| ()).unwrap();
    assert!(report.failures.is_empty(), "{:?}", report.failures);
    report.models.remove(0)
}

#[test]
fn a_compile_is_reported_with_what_is_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    setup(dir);
    let idle = compiled(dir, IDLE).compile.unwrap();
    assert_eq!(idle.item.status, ItemStatus::Failed);
    assert!(idle
        .item
        .error
        .unwrap()
        .contains("wrote no models/test/box.mdl"));
    let bad = compiled(dir, BAD).compile.unwrap();
    assert_eq!((bad.item.status, bad.item.code), (ItemStatus::Failed, 6));
    assert_eq!(bad.item.errors[0].text, "ERROR: too bad");
    assert!(bad.mdl.is_none());
    let model = compiled(dir, GOOD);
    let good = model.compile.as_ref().unwrap();
    assert_eq!(good.item.status, ItemStatus::Ok, "{good:?}");
    assert_eq!(good.item.warnings.len(), 1);
    assert_eq!(good.mdl, Some(dir.join("game/models/test/box.mdl")));
    let log = std::fs::read_to_string(good.log.as_ref().unwrap()).unwrap();
    assert!(log.contains("a warning"));
    // The model the script copies has these missing on purpose.
    let missing = |path: &str| good.missing.iter().any(|m| m == path);
    assert!(missing("models/test/box.dx90.vtx"), "{:?}", good.missing);
    assert!(!missing("models/test/box.vvd"));
    let json = serde_json::to_value(&model).unwrap();
    assert_eq!(json["compile"]["status"], "ok");
}
