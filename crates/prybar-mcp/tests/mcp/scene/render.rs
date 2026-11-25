use crate::client::connect;
use crate::model::model;
use rmcp::model::{CallToolRequestParams, ContentBlock};
use serde_json::{json, Value};

async fn raw(args: Value) -> rmcp::model::CallToolResult {
    let c = connect().await;
    let params = CallToolRequestParams::new("render_model".to_owned())
        .with_arguments(args.as_object().cloned().unwrap_or_default());
    c.call_tool(params).await.unwrap()
}

#[tokio::test]
async fn render_model_returns_the_image_inline_and_writes_the_file() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("a.png");
    let r = raw(json!({ "model": mdl, "out": out, "inline": true, "size": 64 })).await;
    assert_ne!(r.is_error, Some(true), "{r:?}");
    let image = r.content.iter().find_map(|c| match c {
        ContentBlock::Image(i) => Some(i),
        _ => None,
    });
    assert_eq!(image.expect("image content").mime_type, "image/png");
    let report = &r.structured_content.unwrap()["report"];
    assert_eq!(report["width"], 64);
    assert_eq!(&std::fs::read(&out).unwrap()[1..4], b"PNG");
}

#[tokio::test]
async fn render_model_without_inline_has_no_image_and_checks_arguments() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("b.png");
    let r = raw(json!({ "model": mdl, "out": out, "size": 64 })).await;
    assert!(r
        .content
        .iter()
        .all(|c| !matches!(c, ContentBlock::Image(_))));
    for bad in [
        json!({ "model": mdl }),
        json!({ "model": mdl, "inline": true, "size": 4096 }),
        json!({ "model": mdl, "out": out, "sequence": "nope" }),
        json!({ "model": "a.mdl", "out": out }),
    ] {
        assert_eq!(raw(bad).await.is_error, Some(true));
    }
}
