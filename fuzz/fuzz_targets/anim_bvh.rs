#![no_main]

use std::sync::{Arc, LazyLock};

use libfuzzer_sys::fuzz_target;
use prybar_anim::{bake, Bvh, Spec};
use prybar_mdl::ir::Bone;
use prybar_mdl::ModelIr;

/// Name, parent and place on it of a small body.
const BODY: [(&str, i32, [f32; 3]); 16] = [
    ("Pelvis", -1, [0.0, 0.0, 38.0]),
    ("Spine", 0, [0.0, 0.0, 20.0]),
    ("Neck", 1, [0.0, 0.0, 4.0]),
    ("Head", 2, [0.0, -2.0, 4.0]),
    ("L Clavicle", 1, [2.0, 0.0, 2.0]),
    ("L UpperArm", 4, [6.0, 0.0, 0.0]),
    ("L Forearm", 5, [7.0, 0.0, -9.0]),
    ("L Hand", 6, [7.0, 0.0, -9.0]),
    ("L ForeTwist", 5, [10.0, 0.0, -13.0]),
    ("L Thigh", 0, [4.0, 0.0, 0.0]),
    ("L Calf", 9, [0.0, 0.0, -17.0]),
    ("L Foot", 10, [0.0, 0.0, -17.0]),
    ("L Toe", 11, [0.0, -6.0, -3.0]),
    ("R Thigh", 0, [-4.0, 0.0, 0.0]),
    ("R Calf", 13, [0.0, 0.0, -17.0]),
    ("R Foot", 14, [0.0, 0.0, -17.0]),
];

static MODEL: LazyLock<ModelIr> = LazyLock::new(|| {
    let bone = |(name, parent, position): (&str, i32, [f32; 3])| Bone {
        name: name.into(),
        parent,
        position,
        quat: [0.0, 0.0, 0.0, 1.0],
        ..Bone::default()
    };
    ModelIr {
        bones: BODY.map(bone).into(),
        ..ModelIr::default()
    }
});

// Input: a BVH file, put on a body with two legs.
fuzz_target!(|data: &[u8]| {
    let Ok(clip) = Bvh::parse(data) else {
        return;
    };
    // Many frames only take time.
    if clip.frames() > 200 {
        return;
    }
    let json =
        br#"{"v": 1, "name": "a", "seconds": 1, "base": {"bvh": "a.bvh", "in_place": true}}"#;
    let mut spec = Spec::parse(json).unwrap();
    if let Some(base) = &mut spec.base {
        base.clip = Some(Arc::new(clip));
    }
    let Ok(baked) = bake(&MODEL, &spec) else {
        return;
    };
    for pose in baked.frames.iter().flatten() {
        assert!(pose
            .position
            .iter()
            .chain(&pose.quat)
            .all(|v| v.is_finite()));
    }
});
