mod errors;
mod hinge;
mod moving;
mod physics;
mod row;
mod things;

use glam::{Mat4, Vec3};
use prybar_anim::bones::{add, Added, BonesSpec};
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;

/// Adds the bones in `json`, the list only.
pub fn with(ir: &mut ModelIr, json: &str) -> Result<Added, String> {
    let json = format!("{{\"v\": 1, \"bones\": {json}}}");
    let spec = BonesSpec::parse(json.as_bytes()).map_err(|e| e.to_string())?;
    add(ir, &spec).map_err(|e| e.to_string())
}

/// Every vertex where `locals` puts it.
pub fn shown(ir: &ModelIr, locals: &[Pose]) -> Vec<Vec3> {
    let world = pose::compose(&ir.bones, locals);
    let mats = world.iter().zip(&ir.bones);
    let mats: Vec<Mat4> = mats
        .map(|(w, b)| *w * pose::inverse_bind(&b.pose_to_bone))
        .collect();
    let all = ir.body_parts[0].models[0].vertices.iter();
    all.map(|v| {
        let p = Vec3::from(v.position);
        let each = v.weights.iter();
        each.map(|w| mats[usize::from(w.0)].transform_point3(p) * w.1)
            .sum()
    })
    .collect()
}

/// The bind pose and every frame look alike in both.
pub fn same(a: &ModelIr, b: &ModelIr) {
    let all = |ir: &ModelIr| {
        let mut out = vec![shown(ir, &[])];
        for (n, anim) in ir.animations.iter().enumerate() {
            for f in 0..anim.frames.len() {
                let post = n == 2;
                out.push(shown(ir, &pose::frame(&ir.bones, anim, f, post).unwrap()));
            }
        }
        out
    };
    for (n, (a, b)) in all(a).iter().zip(all(b)).enumerate() {
        for (a, b) in a.iter().zip(b) {
            assert!(a.distance(b) < 1e-3, "{n}: {a} {b}");
        }
    }
}
