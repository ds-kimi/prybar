mod bones;
mod generate;
mod make;
mod pair;
mod preview;
mod rig;

use crate::client::connect;
use rmcp::model::{CallToolRequestParams, ContentBlock};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The root goes up and back.
pub fn nod(name: &str) -> Value {
    json!({ "v": 1, "name": name, "seconds": 1, "loop": true,
        "keys": [{ "t": 0.5, "bone": "root", "move": [0, 0, 5] }] })
}

/// A model of one bone and one sequence, and nothing to draw.
pub fn moving(dir: &Path) -> PathBuf {
    let mdl = dir.join("moving.mdl");
    std::fs::write(&mdl, crate::anim_fixture::build(false)).unwrap();
    mdl
}

/// Calls `tool`: `(is_error, answer, images)`.
pub async fn ask(tool: &str, args: Value) -> (bool, Value, usize) {
    let params = CallToolRequestParams::new(tool.to_owned())
        .with_arguments(args.as_object().cloned().unwrap_or_default());
    let r = connect().await.call_tool(params).await.unwrap();
    let image = |c: &&ContentBlock| matches!(c, ContentBlock::Image(_));
    let images = r.content.iter().filter(image).count();
    let answer = r.structured_content.unwrap_or_default();
    (r.is_error == Some(true), answer, images)
}
