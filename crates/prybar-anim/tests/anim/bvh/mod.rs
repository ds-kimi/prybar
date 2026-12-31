//! Motion files on bodies.
mod broken;
mod ground;
mod known;
mod looks;
mod maps;
mod part;
mod people;
mod sprong;
mod write;

use std::sync::Arc;

use glam::{DQuat, DVec3, Vec3};
use prybar_anim::{bake, Baked, Bvh, Spec};
use prybar_mdl::ir::ModelIr;

use crate::limb::body::path;
use people::number;

/// The file `text` on `ir`, with `more` in the base and `rest` in the spec.
pub fn put(ir: &ModelIr, text: &str, more: &str, rest: &str) -> Result<Baked, String> {
    let json =
        format!("{{\"v\": 1, \"name\": \"clip\", \"base\": {{\"bvh\": \"a.bvh\"{more}}}{rest}}}");
    let mut spec = Spec::parse(json.as_bytes()).map_err(|e| e.to_string())?;
    let clip = Bvh::parse(text.as_bytes()).map_err(|e| e.to_string())?;
    spec.base.as_mut().unwrap().clip = Some(Arc::new(clip));
    bake(ir, &spec).map_err(|e| e.to_string())
}

/// Where the bone whose name ends so is in the model, in each frame.
pub fn way(ir: &ModelIr, b: &Baked, name: &str) -> Vec<Vec3> {
    let all = path(ir, b, number(ir, name));
    all.into_iter().map(|p| p.0).collect()
}

/// A turn of `deg` around `axis`.
pub fn turn(axis: DVec3, deg: f64) -> DQuat {
    DQuat::from_axis_angle(axis, deg.to_radians())
}

/// From one bone to another in frame `f`.
pub fn direction(ir: &ModelIr, b: &Baked, f: usize, ends: [&str; 2]) -> Vec3 {
    let [a, b] = ends.map(|n| way(ir, b, n)[f]);
    (b - a).normalize()
}
