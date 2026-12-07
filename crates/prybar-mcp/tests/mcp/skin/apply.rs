use super::work::{extract, kind, paint, tree};
use crate::client::{call, connect};
use serde_json::json;

#[tokio::test]
async fn list_extract_status_apply_and_preview_with_the_built_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let c = connect().await;
    let (_, v) = call(&c, "list_skins", json!({ "model": mdl })).await;
    assert_eq!(v["materials"][0]["textures"][0]["vtf"]["format"], "DXT1");
    let (work, png) = extract(&c, tmp.path(), &mdl).await;
    let (_, v) = call(&c, "skin_status", json!({ "dir": work })).await;
    assert_eq!(v["unchanged"], 1);
    paint(&png);
    let (_, v) = call(&c, "skin_status", json!({ "dir": work })).await;
    assert_eq!(v["changed"].as_array().unwrap().len(), 1);
    let out = tmp.path().join("built");
    let (err, v) = call(&c, "apply_skins", json!({ "dir": work, "out": out })).await;
    assert!(!err, "{v}");
    assert_eq!(v["built"][0]["path"], "materials/models/test/wood.vtf");
    let (_, d) = call(&c, "model_deps", json!({ "inputs": [mdl], "with": out })).await;
    let files = d["files"].as_array().unwrap();
    let wood = files
        .iter()
        .find(|f| f["path"].as_str().unwrap().ends_with("wood.vtf"));
    assert_eq!(wood.unwrap()["origin"], "override");
}

#[tokio::test]
async fn force_overwrite_need_confirm_and_bad_arguments_are_usage_errors() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let c = connect().await;
    let (work, _) = extract(&c, tmp.path(), &mdl).await;
    let out = tmp.path().join("built");
    for bad in [
        json!({ "dir": work, "out": out, "force": true }),
        json!({ "dir": work, "out": out, "mode": "sideways" }),
        json!({ "dir": "work", "out": out }),
    ] {
        let (err, v) = call(&c, "apply_skins", bad).await;
        assert!((err, kind(&v)) == (true, "usage"), "{v}");
    }
    let again = json!({ "model": mdl, "out": work, "overwrite": true });
    let (err, v) = call(&c, "extract_skins", again).await;
    assert!((err, kind(&v)) == (true, "usage"), "{v}");
}
