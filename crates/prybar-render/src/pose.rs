use glam::Mat4;
use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::Scene;
use prybar_scene::pose;

use crate::Options;

/// The vertices to draw: the bind pose, or the asked frame of the
/// sequence skinned on the CPU the way the viewport plays it. A sequence
/// without decoded frames is drawn in bind pose, with a note saying so.
pub fn posed(
    ir: &ModelIr,
    scene: &Scene,
    opts: &Options,
) -> Result<(Vec<f32>, Option<String>), String> {
    let Some(seq) = opts.sequence else {
        return Ok((scene.vertices.clone(), None));
    };
    let Some(s) = ir.sequences.get(seq) else {
        let n = ir.sequences.len();
        return Err(format!("Sequence {seq} does not exist; the model has {n}"));
    };
    let Some(locals) = pose::sample(ir, seq, opts.frame) else {
        let why = format!(
            "Sequence {} has no decoded frames (its data may be in a missing .ani file); drawn in bind pose",
            s.name
        );
        return Ok((scene.vertices.clone(), Some(why)));
    };
    let world = pose::compose(&ir.bones, &locals);
    let mats: Vec<Mat4> = world
        .iter()
        .zip(&ir.bones)
        .map(|(w, b)| *w * pose::inverse_bind(&b.pose_to_bone))
        .collect();
    let mut out = Vec::new();
    pose::skin(scene, &mats, &mut out);
    Ok((out, None))
}
