use glam::Mat4;
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::mesh::Scene;
use prybar_scene::pose;

use crate::Options;

/// What to draw, and the frame it shows (`None` in bind pose).
pub struct Posed {
    pub vertices: Vec<f32>,
    pub note: Option<String>,
    pub frame: Option<f32>,
}

/// The vertices to draw: the bind pose, or the asked frame of the
/// sequence skinned on the CPU the way the viewport plays it. A sequence
/// that cannot be sampled is drawn in bind pose, with a note saying why.
pub fn posed(ir: &ModelIr, scene: &Scene, opts: &Options) -> Result<Posed, String> {
    let bind = |note| Posed {
        vertices: scene.vertices.clone(),
        note,
        frame: None,
    };
    let Some(seq) = opts.sequence else {
        return Ok(bind(None));
    };
    let Some(s) = ir.sequences.get(seq) else {
        let n = ir.sequences.len();
        return Err(format!("Sequence {seq} does not exist; the model has {n}"));
    };
    let Some(locals) = pose::sample(ir, seq, opts.frame) else {
        let (name, why) = (&s.name, cause(ir, seq));
        return Ok(bind(Some(format!(
            "Sequence {name} cannot pose the model: {why}; drawn in bind pose"
        ))));
    };
    let vertices = skinned(ir, scene, &locals);
    // `sample` clamped the same way, so this is the frame shown.
    let count = pose::animation(ir, seq).map_or(0, |a| a.frames.len().min(pose::MAX_FRAMES));
    let frame = Some(opts.frame.clamp(0.0, count.saturating_sub(1) as f32));
    Ok(Posed {
        vertices,
        note: None,
        frame,
    })
}

/// The scene's bind vertices moved by parent-space bone poses.
fn skinned(ir: &ModelIr, scene: &Scene, locals: &[Pose]) -> Vec<f32> {
    let world = pose::compose(&ir.bones, locals);
    let mats: Vec<Mat4> = world
        .iter()
        .zip(&ir.bones)
        .map(|(w, b)| *w * pose::inverse_bind(&b.pose_to_bone))
        .collect();
    let mut vertices = Vec::new();
    pose::skin(scene, &mats, &mut vertices);
    vertices
}

/// Why sequence `seq` could not be sampled, for the note.
fn cause(ir: &ModelIr, seq: usize) -> &'static str {
    match pose::animation(ir, seq) {
        _ if ir.bones.is_empty() => "the model has no bones",
        None => "it names no animation",
        Some(a) if a.frames.is_empty() => {
            "its frames were not decoded (their data may be in a missing .ani file)"
        }
        Some(_) => "a frame could not be decoded",
    }
}
