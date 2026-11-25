use crate::client::connect;
use crate::model::model;
use serde_json::{json, Value};

async fn call(tool: &str, args: Value) -> rmcp::model::CallToolResult {
    let c = connect().await;
    let params = rmcp::model::CallToolRequestParams::new(tool.to_owned())
        .with_arguments(args.as_object().cloned().unwrap_or_default());
    c.call_tool(params).await.unwrap()
}

#[tokio::test]
async fn model_deps_lists_files_and_missing_materials() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let r = call("model_deps", json!({ "inputs": [mdl] })).await;
    assert_ne!(r.is_error, Some(true), "{r:?}");
    let v = r.structured_content.unwrap();
    assert!(v["files"].as_array().unwrap().iter().any(|f| f["path"]
        .as_str()
        .unwrap()
        .ends_with("a.vvd")
        && f["origin"] == "loose"));
    assert!(!v["missing"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn model_deps_checks_arguments() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    for bad in [
        json!({ "inputs": [] }),
        json!({ "inputs": ["a.mdl"] }),
        json!({ "inputs": [mdl], "game": "nope" }),
    ] {
        assert_eq!(call("model_deps", bad).await.is_error, Some(true));
    }
}

#[tokio::test]
async fn bundle_model_writes_and_guards_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("out");
    let r = call("bundle_model", json!({ "inputs": [mdl], "out": out })).await;
    assert_ne!(r.is_error, Some(true), "{r:?}");
    assert!(out.join("models/a.mdl").is_file());
    let again = json!({ "inputs": [mdl], "out": out });
    assert_eq!(call("bundle_model", again).await.is_error, Some(true));
    let ow = json!({ "inputs": [mdl], "out": out, "overwrite": true });
    assert_eq!(call("bundle_model", ow).await.is_error, Some(true));
    let ok = json!({ "inputs": [mdl], "out": out, "overwrite": true, "confirm": true });
    assert_ne!(call("bundle_model", ok).await.is_error, Some(true));
}
