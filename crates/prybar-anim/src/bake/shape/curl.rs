use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use crate::math::{between, Rigid};
use crate::rig::poses::Shown;

/// The straightest and the most bent pose of `fingers` in all sequences,
/// in the model, and how many degrees a joint bends between the two.
pub fn ends(ir: &ModelIr, fingers: &[usize]) -> Option<([Vec<Rigid>; 2], f64)> {
    // Each joint that has a bone on both sides.
    let joints: Vec<[usize; 3]> = fingers
        .iter()
        .filter_map(|&tip| {
            let middle = parent(&ir.bones[tip], tip)?;
            let first = parent(&ir.bones[middle], middle)?;
            fingers.contains(&middle).then_some([first, middle, tip])
        })
        .collect();
    let curl = |pose: &Vec<Rigid>| {
        let bent = |[a, b, c]: &[usize; 3]| {
            let (a, b, c) = (pose[*a].pos, pose[*b].pos, pose[*c].pos);
            between(b - a, c - b)
        };
        joints.iter().map(bent).sum::<f64>() / joints.len().max(1) as f64
    };
    let shown = Shown::new(ir);
    let all = shown.poses.iter().map(|p| (p, curl(p)));
    let all: Vec<(&Vec<Rigid>, f64)> = all.collect();
    // The first of equals.
    let open = all.iter().reduce(|a, b| if b.1 < a.1 { b } else { a })?;
    let fist = all.iter().reduce(|a, b| if b.1 > a.1 { b } else { a })?;
    Some(([open.0.clone(), fist.0.clone()], fist.1 - open.1))
}
