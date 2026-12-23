use super::client::{call, connect};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// `<dir>/crate.glb` of the synthetic rig.
pub fn glb(dir: &Path) -> PathBuf {
    let ir = prybar_testkit::models::rig();
    let data = prybar_gltf::export(&ir, &Default::default()).glb();
    let file = dir.join("crate.glb");
    std::fs::write(&file, data.unwrap()).unwrap();
    file
}

#[tokio::test]
async fn import_model_writes_a_project() {
    let tmp = tempfile::tempdir().unwrap();
    let file = glb(tmp.path());
    let out = tmp.path().join("out");
    let c = connect().await;
    let args = json!({ "inputs": [file], "out": out, "name": "props/box.mdl",
        "units": "meters", "up": "y", "scale": 2.0, "fps": 24, "flat": true });
    let (err, v) = call(&c, "import_model", args).await;
    assert!(!err, "{v}");
    assert_eq!(
        (&v["imported"], &v["compile_failed"]),
        (&json!(1), &json!(0))
    );
    assert_eq!(v["models"][0]["modelname"], "props/box.mdl");
    assert!(out.join("crate/box.qc").is_file());
    assert_eq!(v["models"][0]["materials"].as_array().unwrap().len(), 2);
    let args = json!({ "inputs": [file], "out": tmp.path().join("bare"), "materials": false });
    let (_, v) = call(&c, "import_model", args).await;
    assert_eq!(v["models"][0]["materials"], json!([]), "{v}");
}

#[tokio::test]
async fn import_model_refuses_what_it_should() {
    let tmp = tempfile::tempdir().unwrap();
    let file = glb(tmp.path());
    let out = tmp.path().join("out");
    let c = connect().await;
    for (args, word) in refusals(&file, &out) {
        let (err, v) = call(&c, "import_model", args).await;
        assert!(err && v["kind"] == "usage", "{v}");
        assert!(v["error"].as_str().unwrap().contains(word), "{v}");
    }
    assert!(!out.exists());
    let args = json!({ "inputs": [file], "out": out, "overwrite": true, "confirm": true });
    let (err, v) = call(&c, "import_model", args).await;
    assert!(!err, "{v}");
}

/// Arguments that are a usage error, and a word of its message.
fn refusals(file: &Path, out: &Path) -> Vec<(Value, &'static str)> {
    let with = |key: &str, value: Value| {
        let mut args = json!({ "inputs": [file], "out": out });
        args[key] = value;
        args
    };
    vec![
        (with("inputs", json!([])), "64"),
        (with("inputs", json!(["a.glb"])), "absolute"),
        (with("out", json!("rel")), "absolute"),
        (with("like", json!("a.mdl")), "absolute"),
        (with("overwrite", json!(true)), "confirm"),
        (with("units", json!("feet")), "meters or source"),
        (with("up", json!("x")), "y or z"),
        (with("compile", json!(true)), "game"),
    ]
}
