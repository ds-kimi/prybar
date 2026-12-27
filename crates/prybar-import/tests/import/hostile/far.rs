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
