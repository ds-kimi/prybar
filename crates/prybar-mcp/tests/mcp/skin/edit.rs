use super::work::{extract, kind, paint, tree};
use crate::client::{call, connect};
use serde_json::{json, Value};

/// Replace makes the file changed, revert makes it the extract again;
/// both need `confirm`, replace needs an image, unknown actions are usage.
#[tokio::test]
async fn edit_skin_file_replaces_and_reverts() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let c = connect().await;
    let (work, png) = extract(&c, tmp.path(), &mdl).await;
    let file = png.strip_prefix(&work).unwrap().to_string_lossy();
    let pic = tmp.path().join("pic.png");
    std::fs::copy(&png, &pic).unwrap();
    paint(&pic);
    let base = json!({ "dir": work, "file": file, "confirm": true });
    let with = |extra| merged(&base, extra);
    let replace = with(json!({ "action": "replace", "image": pic }));
    let (err, v) = call(&c, "edit_skin_file", replace).await;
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

/// `base` with the keys of `extra` added or replaced.
fn merged(base: &Value, extra: Value) -> Value {
    let mut v = base.clone();
    if let (Some(o), Value::Object(e)) = (v.as_object_mut(), extra) {
        o.extend(e);
    }
    v
}
