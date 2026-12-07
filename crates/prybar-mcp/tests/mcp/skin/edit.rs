use super::work::{extract, kind, paint, tree};
use crate::client::{call, connect};
use serde_json::json;

/// Replace makes the file changed, revert makes it the extract again;
/// both need `confirm`, replace needs an image, unknown actions are usage.
#[tokio::test]
async fn edit_skin_file_replaces_and_reverts() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let c = connect().await;
    let (work, png) = extract(&c, tmp.path(), &mdl).await;
    let file = png
        .strip_prefix(&work)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    let pic = tmp.path().join("pic.png");
    std::fs::copy(&png, &pic).unwrap();
    paint(&pic);
    let base = json!({ "dir": work, "file": file, "confirm": true });
    let with = |extra: serde_json::Value| {
        let mut v = base.clone();
        v.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        v
    };
    let (err, v) = call(
        &c,
        "edit_skin_file",
        with(json!({ "action": "replace", "image": pic })),
    )
    .await;
    assert!(!err && v["original"] == false, "{v}");
    let (_, s) = call(&c, "skin_status", json!({ "dir": work })).await;
    assert_eq!(s["changed"].as_array().unwrap().len(), 1);
    let (err, v) = call(&c, "edit_skin_file", with(json!({ "action": "revert" }))).await;
    assert!(!err && v["original"] == true, "{v}");
    for bad in [
        with(json!({ "action": "revert", "confirm": false })),
        with(json!({ "action": "replace" })),
        with(json!({ "action": "paint" })),
    ] {
        let (err, v) = call(&c, "edit_skin_file", bad).await;
        assert!((err, kind(&v)) == (true, "usage"), "{v}");
    }
}
