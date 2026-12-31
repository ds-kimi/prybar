use prybar_anim::{bake, deliver, Spec};
use prybar_mdl::ir::ModelIr;

use crate::model::model;

fn weights(ir: &mut ModelIr, name: &str, given: &str) -> Result<Vec<f32>, String> {
    let json = format!("{{\"v\": 1, \"name\": \"{name}\", \"seconds\": 1{given}}}");
    let spec = Spec::parse(json.as_bytes()).map_err(|e| e.to_string())?;
    let baked = bake(ir, &spec).map_err(|e| e.to_string())?;
    let done = deliver((ir, None), &spec, &baked).map_err(|e| e.to_string())?;
    let warned = done.warnings.iter().any(|w| w.contains("only some bones"));
    assert!(!warned || given.is_empty(), "{:?}", done.warnings);
    let seq = ir.sequences.iter().find(|s| s.name == name).unwrap();
    Ok(seq.bone_weights.clone())
}

#[test]
fn a_bone_goes_with_the_one_above_and_the_rest_stays_free() {
    let given =
        ", \"names\": {\"arm\": \"L Forearm\"}, \"weights\": {\"shoulder\": 0.5, \"arm\": 1}";
    let got = weights(&mut model(), "new", given).unwrap();
    assert_eq!(got, [0.0, 0.0, 0.5, 1.0, 1.0]);
}

#[test]
fn without_them_the_old_ones_stay() {
    let mut ir = model();
    ir.sequences[1].bone_weights = vec![1.0, 1.0, 0.0, 0.0, 1.0];
    let old = ir.sequences[1].bone_weights.clone();
    assert_eq!(weights(&mut ir, "work", "").unwrap(), old);
    let given = ", \"weights\": {\"gun\": 1}";
    let new = weights(&mut ir, "work", given).unwrap();
    assert_eq!(new, [1.0, 0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn wrong_ones_are_named() {
    let bad = |given: &str| {
        let short = "\"names\": {\"arm\": \"L Forearm\"}";
        let given = format!(", {short}, \"weights\": {given}");
        weights(&mut model(), "new", &given).unwrap_err()
    };
    assert!(bad("{\"gun\": 1.5}").contains("weights.gun"));
    assert!(bad("{\"shouldr\": 1}").contains("shoulder"));
    assert!(bad("{\"arm\": 1, \"L Forearm\": 0}").contains("already"));
}
