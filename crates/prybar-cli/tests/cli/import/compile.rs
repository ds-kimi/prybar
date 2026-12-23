//! A shell script in the place of studiomdl: what the exit code says.
#![cfg(unix)]

use super::{glb, import};
use crate::fixture::json;
use crate::mdl_common::{build, geometry};
use prybar_testkit::models::rig;
use std::path::Path;

/// Writes the model for QCs below a `good` folder, fails for the others.
const SCRIPT: &str = "case \"$PWD\" in *good*) mkdir -p \"$2/models/test\"\n\
    cp \"$(dirname \"$0\")\"/box.* \"$2/models/test/\"\n\
    echo \"writing $2/models/test/box.mdl:\";;\n\
    *) echo 'ERROR: too bad';; esac\n";

fn setup(dir: &Path) {
    std::fs::create_dir_all(dir.join("game")).unwrap();
    std::fs::write(dir.join("box.mdl"), build()).unwrap();
    std::fs::write(dir.join("box.vvd"), geometry::vvd()).unwrap();
    std::fs::write(dir.join("studiomdl.sh"), SCRIPT).unwrap();
    let config = format!(
        "[[games]]\nname = \"test\"\ngame_dir = {:?}\nstudiomdl = {:?}\n",
        dir.join("game").display().to_string(),
        dir.join("studiomdl.sh").display().to_string()
    );
    std::fs::write(dir.join("config.toml"), config).unwrap();
    let mut ir = rig();
    ir.name = "test/box.mdl".into();
    glb(dir, "good", &ir);
    ir.name = "test/other.mdl".into();
    glb(dir, "bad", &ir);
}

#[test]
fn a_failed_compile_is_in_the_exit_code() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    setup(dir);
    let run = |file: &str, code: i32| {
        let mut cmd = import(dir, &dir.join(file), &format!("out-{code}"));
        cmd.args(["-g", "test", "--compile"]);
        cmd.env("PRYBAR_WINE", "/bin/sh");
        json(cmd, code)
    };
    let v = run("good.glb", 0);
    assert_eq!(v["models"][0]["compile"]["status"], "ok", "{v}");
    let v = run("bad.glb", 6);
    assert_eq!(v["models"][0]["compile"]["code"], 6);
    let v = run("*.glb", 7);
    assert_eq!(v["models"].as_array().unwrap().len(), 2);
}
