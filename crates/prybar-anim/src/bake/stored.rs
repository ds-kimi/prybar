use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;

use crate::math::Rigid;

/// Every bone at a fractional `frame`, one of the stored ones when it is
/// that but for the rounding of the time it came from. Blended here and
/// not by `pose::sample`, whose sine is not the same on every system.
pub fn read(ir: &ModelIr, seq: usize, frame: f64) -> Vec<Rigid> {
    let near = frame.round();
    let frame = if (frame - near).abs() < 1e-3 {
        near
    } else {
        frame
    };
    let stored = |i: f64| {
        let anim = pose::animation(ir, seq);
        let poses = anim.and_then(|a| pose::frame(&ir.bones, a, i as usize, false));
        poses.unwrap_or_default().into_iter().map(Rigid::from)
    };
    let last = pose::animation(ir, seq).map_or(0, |a| a.frames.len().saturating_sub(1));
    let from = frame.clamp(0.0, last as f64).floor();
    let to = (from + 1.0).min(last as f64);
    let k = (frame - from).clamp(0.0, 1.0);
    let pairs = stored(from).zip(stored(to));
    pairs
        .map(|(a, b)| if k == 0.0 { a } else { a.toward(b, k) })
        .collect()
}
