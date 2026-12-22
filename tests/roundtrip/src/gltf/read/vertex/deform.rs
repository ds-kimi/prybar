use super::super::file::Glb;
use glam::{DMat4, DVec3};
use serde_json::Value;

/// Moves smaller than this (inches) are float noise, not a shape.
const STILL: f64 = 1e-4;

/// Weights of vertex `i`, joints renumbered by `rank` since Blender
/// lists them in another order.
pub fn bones<'a>(
    glb: &Glb,
    attrs: &Value,
    rank: &'a [usize],
) -> Option<impl Fn(usize) -> Option<Vec<(usize, f64)>> + 'a> {
    let read = |key: &str| match attrs[key].is_null() {
        true => Some((Vec::new(), 4)),
        false => glb.numbers(&attrs[key]),
    };
    let ((joints, _), (weights, _)) = (read("JOINTS_0")?, read("WEIGHTS_0")?);
    Some(move |i: usize| {
        if joints.is_empty() {
            return Some(Vec::new());
        }
        let four = i * 4..i * 4 + 4;
        let (joints, weights) = (joints.get(four.clone())?, weights.get(four)?);
        let sum: f64 = weights.iter().sum();
        let mut out: Vec<(usize, f64)> = Vec::new();
        for (j, w) in joints.iter().zip(weights).filter(|(_, w)| **w > 0.0) {
            out.push((*rank.get(*j as usize)?, w / sum));
        }
        Some(out)
    })
}

/// Shape key moves of vertex `i`, in world inches.
pub fn shapes(
    glb: &Glb,
    prim: &Value,
    place: DMat4,
) -> Option<impl Fn(usize) -> Vec<(usize, DVec3)>> {
    let targets = prim["targets"].as_array().into_iter().flatten();
    let read = |t: &Value| glb.numbers(&t["POSITION"]).map(|(n, _)| n);
    let targets: Vec<Vec<f64>> = targets.map(read).collect::<Option<_>>()?;
    Some(move |i: usize| {
        let of = |t: &Vec<f64>| t.get(i * 3..i * 3 + 3).map(DVec3::from_slice);
        let moved = targets.iter().enumerate().filter_map(|(k, t)| {
            let by = place.transform_vector3(of(t)?);
            (by.length() > STILL).then_some((k, by))
        });
        moved.collect()
    })
}
