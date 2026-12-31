// limits: allow fns -- one synthetic model and the few ways every test looks at it

use glam::{Mat4, Quat, Vec3};
use prybar_anim::{bake, Baked, Spec};
use prybar_mdl::ir::{Animation, Bone, ModelIr, Pose, Sequence};
use prybar_scene::pose;

/// A loose `gun` and its loose `mag`, and an arm: `shoulder`, `L Forearm`
/// and `L Hand`, all of them turned. `idle` stands still for 3 frames,
/// `work` moves everything for 11 frames at 20 fps, the mag along the gun.
pub fn model() -> ModelIr {
    let bones = vec![
        bone("gun", -1, [2.0, -10.0, 3.0], [0.1, 0.2, 0.3]),
        bone("mag", -1, [2.0, -9.0, 1.0], [0.1, 0.2, 0.3]),
        bone("shoulder", -1, [5.0, 4.0, 0.0], [0.4, 0.0, 1.0]),
        bone("L Forearm", 2, [10.0, 0.0, 0.0], [0.0, 0.0, 0.7]),
        bone("L Hand", 3, [9.0, 0.0, 0.0], [0.2, 0.1, 0.0]),
    ];
    let bind: Vec<Pose> = bones.iter().map(rest).collect();
    let work = |f: usize| {
        let mut p = bind.clone();
        let k = f as f32 / 10.0;
        p[1].position[2] -= 2.0 * k;
        for (i, p) in p.iter_mut().enumerate().skip(2) {
            let turn = Quat::from_rotation_z(k * i as f32 * 0.2);
            p.quat = (Quat::from_array(p.quat) * turn).to_array();
        }
        pose::store(&bones, &p, None)
    };
    let idle = vec![pose::store(&bones, &bind, None); 3];
    let animations = vec![anim(30.0, idle), anim(20.0, (0..11).map(work).collect())];
    ModelIr {
        animations,
        sequences: vec![sequence("idle", 0), sequence("work", 1)],
        bones,
        ..ModelIr::default()
    }
}

pub fn bone(name: &str, parent: i32, position: [f32; 3], [x, y, z]: [f32; 3]) -> Bone {
    Bone {
        name: name.into(),
        parent,
        position,
        quat: Quat::from_euler(glam::EulerRot::ZYX, z, y, x).to_array(),
        ..Bone::default()
    }
}

pub fn rest(b: &Bone) -> Pose {
    Pose {
        position: b.position,
        quat: b.quat,
    }
}

pub fn anim(fps: f32, frames: Vec<Vec<Pose>>) -> Animation {
    Animation {
        fps,
        frame_count: frames.len(),
        frames,
        ..Animation::default()
    }
}

pub fn sequence(name: &str, anim: i16) -> Sequence {
    Sequence {
        name: name.into(),
        anims: vec![anim],
        group_size: [1, 1],
        ..Sequence::default()
    }
}

/// The spec `body` (without its braces, version and name) on [`model`].
pub fn made(body: &str) -> Result<Baked, String> {
    let json = format!("{{\"v\": 1, \"name\": \"test\", {body}}}");
    let spec = Spec::parse(json.as_bytes()).map_err(|e| e.to_string())?;
    bake(&model(), &spec).map_err(|e| e.to_string())
}

/// Bone `i` in the model in frame `f`.
pub fn at(b: &Baked, f: usize, i: usize) -> (Vec3, Quat) {
    let world: Mat4 = pose::compose(&model().bones, &b.frames[f])[i];
    let (_, quat, pos) = world.to_scale_rotation_translation();
    (pos, quat)
}

pub fn near(a: (Vec3, Quat), b: (Vec3, Quat)) -> bool {
    a.0.distance(b.0) < 1e-3 && a.1.dot(b.1).abs() > 1.0 - 1e-6
}
