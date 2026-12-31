#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use prybar_anim::beats::{beats, text};
use prybar_anim::check::check;
use prybar_anim::{bake, Clip, Known, Spec, MAX_FRAMES};
use prybar_mdl::ir::Bone;
use prybar_mdl::ModelIr;
use prybar_testkit::models::animated;

static MODEL: LazyLock<ModelIr> = LazyLock::new(|| {
    let mut ir = animated();
    // A limb with a finger, for what bends and grips.
    for name in ["hand", "finger"] {
        let parent = ir.bones.len() as i32 - 1;
        let position = [4.0, 1.0, 0.0];
        ir.bones.push(Bone {
            name: name.into(),
            parent,
            position,
            quat: [0.0, 0.0, 0.0, 1.0],
            ..Bone::default()
        });
    }
    ir
});

// Input: the JSON of a spec, for a model with bones `root`, `arm`, `hand` and
// `finger` and a sequence `swing`.
fuzz_target!(|data: &[u8]| {
    let Ok(spec) = Spec::parse(data) else {
        return;
    };
    let Ok(baked) = bake(&MODEL, &spec) else {
        return;
    };
    assert!((2..=MAX_FRAMES).contains(&baked.frames.len()));
    for pose in baked.frames.iter().flatten() {
        assert!(pose.position.iter().chain(&pose.quat).all(|v| v.is_finite()));
    }
    let (known, clip) = (Known::new(&MODEL), Clip::baked(&MODEL, &baked));
    check(&known, &clip, None);
    text(&beats(&known, &clip, "made", &[]));
});
