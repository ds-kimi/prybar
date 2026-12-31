mod bind;
mod cause;

use bind::bind_world;
pub use cause::cause;
use glam::Mat4;
use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::Scene;
use prybar_scene::pose;

/// What to draw, and the frame it shows (`None` in bind pose).
pub struct Posed {
    pub vertices: Vec<f32>,
    pub note: Option<String>,
    pub frame: Option<f32>,
    /// Where each bone sits in that pose, bone space to model space.
    pub world: Vec<Mat4>,
}

/// The vertices to draw: the bind pose, or the asked frame of the
/// sequence skinned on the CPU the way the viewport plays it. A sequence
/// that cannot be sampled is drawn in bind pose, with a note saying why.
pub fn posed(
    ir: &ModelIr,
    scene: &Scene,
    (sequence, at): (Option<usize>, f32),
) -> Result<Posed, String> {
    let bind = |note| Posed {
        vertices: scene.vertices.clone(),
        note,
        frame: None,
        world: bind_world(ir),
    };
    let Some(seq) = sequence else {
        return Ok(bind(None));
    };
    let Some(s) = ir.sequences.get(seq) else {
        let n = ir.sequences.len();
        return Err(format!("Sequence {seq} does not exist; the model has {n}"));
    };
    let Some(locals) = pose::sample(ir, seq, at) else {
        return Ok(bind(Some(cannot(&s.name, cause(ir, seq)))));
    };
    let world = pose::compose(&ir.bones, &locals);
    Ok(Posed {
        vertices: skinned(ir, scene, &world),
        note: None,
        frame: Some(shown(ir, seq, at)),
        world,
    })
}

fn cannot(name: &str, why: &str) -> String {
    format!("Sequence {name} cannot pose the model: {why}; drawn in bind pose")
}

/// The frame `sample` clamps `at` to, so the one drawn.
fn shown(ir: &ModelIr, seq: usize, at: f32) -> f32 {
    let count = pose::animation(ir, seq).map_or(0, |a| a.frames.len().min(pose::MAX_FRAMES));
    at.clamp(0.0, count.saturating_sub(1) as f32)
}

/// The scene's bind vertices moved with their bones.
fn skinned(ir: &ModelIr, scene: &Scene, world: &[Mat4]) -> Vec<f32> {
    let mats: Vec<Mat4> = world
        .iter()
        .zip(&ir.bones)
        .map(|(w, b)| *w * pose::inverse_bind(&b.pose_to_bone))
        .collect();
    let mut vertices = Vec::new();
    pose::skin(scene, &mats, &mut vertices);
    vertices
}
