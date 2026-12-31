use super::ask;
use crate::model::model;
use serde_json::json;

/// Pieces, then the bones at rest, then moving: each with its picture.
#[tokio::test]
async fn a_thing_without_bones_gets_one() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let pieces = json!({ "model": mdl, "what": "pieces" });
    let (err, v, images) = ask("describe_rig", pieces).await;
    assert!(!err && images == 1 && v["pieces"][0]["id"] == 1, "{v}");
    let bones = json!({ "v": 1, "bones": [{ "name": "lid", "pivot": [0, 0, 1] }] });
    let args = json!({ "model": mdl, "bones": bones });
    let (err, v, images) = ask("animate_model", args).await;
    assert!(!err && images == 1, "{v}");
    assert_eq!(v["bones"]["added"][0]["name"], "lid");
    let gif = json!({ "model": mdl, "bones": bones, "preview": { "strip": 3 } });
    let (err, v, _) = ask("animate_model", gif).await;
    assert!(
        err && v["error"].as_str().unwrap().contains("do not move"),
        "{v}"
    );
    let open = json!({ "v": 1, "name": "open", "seconds": 1,
        "keys": [{ "t": 1, "bone": "lid", "move": [0, 0, 5] }] });
    let args = json!({ "model": mdl, "bones": bones, "specs": [open], "beats": true });
    let (err, v, images) = ask("animate_model", args).await;
    assert!(!err && images == 1, "{v}");
    assert_eq!(v["bones"]["added"][0]["name"], "lid");
    assert_eq!(v["beats"]["sequence"], "open");
    let bad = json!({ "v": 1, "bones": [{ "name": "a", "take": [{ "pieces": [99] }] }] });
    let args = json!({ "model": mdl, "bones": bad });
    let (err, v, _) = ask("animate_model", args).await;
    let why = v["error"].as_str().unwrap();
    assert!(err && why.contains("bones: bones[0].take[0]"), "{why}");
}
