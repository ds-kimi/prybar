use crate::client::{call, connect};
use crate::model::model;
use serde_json::json;

#[tokio::test]
async fn export_model_writes_glb_and_validates_arguments() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("out");
    let c = connect().await;
    let args = json!({ "inputs": [mdl], "out": out, "animations": false });
    let (err, v) = call(&c, "export_model", args).await;
    assert!(!err, "{v}");
    assert_eq!(
        (v["exported"].as_u64(), v["failed"].as_u64()),
        (Some(1), Some(0))
    );
    let glb = std::fs::read(out.join("a/a.glb")).unwrap();
    assert_eq!(&glb[..4], b"glTF");
    let args = json!({ "inputs": [mdl], "out": out, "physics": true });
    let (_, v) = call(&c, "export_model", args).await;
    let notes = v["models"][0]["notes"].to_string();
    assert!(notes.contains("No collision model"), "{notes}");
    let bad = json!({ "inputs": [mdl], "out": out, "format": "obj" });
    let (err, v) = call(&c, "export_model", bad).await;
    assert!(err && v["error"].as_str().unwrap().contains("format"));
    let (err, _) = call(&c, "export_model", json!({ "inputs": [], "out": out })).await;
    assert!(err);
}
