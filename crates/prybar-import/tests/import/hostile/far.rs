use serde_json::{json, Value};

use super::refused;
use crate::support::File;

/// A joint past what a model's numbers hold would be written as `inf`.
#[test]
fn a_joint_out_of_range_is_refused() {
    let bound = ([0; 4], [1.0, 0.0, 0.0, 0.0]);
    let mut file = File::skinned(["root", "tip"], &[bound]);
    file.json["skins"][0]["inverseBindMatrices"] = Value::Null;
    file.json["nodes"][2]["translation"] = json!([0.0, 1e39, 0.0]);
    assert!(refused(&file).contains("\"tip\""));
}

/// The same of an attachment.
#[test]
fn an_attachment_out_of_range_is_refused() {
    let mut file = File::triangle();
    let empty = json!({ "name": "attachment:x", "translation": [0.0, 1e39, 0.0] });
    file.json["nodes"].as_array_mut().unwrap().push(empty);
    let last = file.json["nodes"].as_array().unwrap().len() - 1;
    let shown = file.json["scenes"][0]["nodes"].as_array_mut().unwrap();
    shown.push(last.into());
    assert!(refused(&file).contains("\"x\""));
}

/// A key a file can hold, 39 times as far in Source's inches.
#[test]
fn a_key_out_of_range_is_refused() {
    let mut file = File::skinned(["root", "tip"], &[([0; 4], [1.0, 0.0, 0.0, 0.0])]);
    let times = file.floats(&[0.0], "SCALAR");
    let keys = file.floats(&[0.0, 1e38, 0.0], "VEC3");
    file.json["animations"] = json!([{
        "name": "away",
        "samplers": [{ "input": times, "output": keys }],
        "channels": [{ "sampler": 0, "target": { "node": 2, "path": "translation" } }],
    }]);
    assert!(refused(&file).contains("\"away\""));
}
