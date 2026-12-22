use super::file::{at, Glb};
use glam::{DMat4, DQuat, DVec3};
use serde_json::Value;

/// World matrix of every node, in inches (Source's unit) so tolerances
/// read the same as everywhere else in prybar.
pub fn world(glb: &Glb) -> Vec<DMat4> {
    let nodes = glb.list("nodes");
    let mut out = vec![DMat4::IDENTITY; nodes.len()];
    let scale = DMat4::from_scale(DVec3::splat(1.0 / 0.0254));
    let mut todo: Vec<(usize, DMat4)> = roots(glb).into_iter().map(|r| (r, scale)).collect();
    // Each node has one parent, so more steps than nodes means a cycle.
    for _ in 0..nodes.len() {
        let Some((i, parent)) = todo.pop() else { break };
        let Some(node) = nodes.get(i) else { continue };
        out[i] = parent * local(node);
        let kids = node["children"].as_array().into_iter().flatten();
        todo.extend(kids.filter_map(at).map(|k| (k, out[i])));
    }
    out
}

/// Nodes of the first scene.
pub fn roots(glb: &Glb) -> Vec<usize> {
    let scene = &glb.json["scenes"][0]["nodes"];
    scene
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(at)
        .collect()
}

fn local(node: &Value) -> DMat4 {
    let get = |key: &str, i: usize, or: f64| node[key][i].as_f64().unwrap_or(or);
    let vec = |key: &str, or: f64| DVec3::new(get(key, 0, or), get(key, 1, or), get(key, 2, or));
    let r = |i: usize, or: f64| get("rotation", i, or);
    DMat4::from_scale_rotation_translation(
        vec("scale", 1.0),
        DQuat::from_xyzw(r(0, 0.0), r(1, 0.0), r(2, 0.0), r(3, 1.0)).normalize(),
        vec("translation", 0.0),
    )
}

pub fn name(v: &Value) -> String {
    v["name"].as_str().unwrap_or_default().to_owned()
}
