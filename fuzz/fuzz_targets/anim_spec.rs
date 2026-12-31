#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use prybar_anim::beats::{beats, text};
use prybar_anim::check::check;
use prybar_anim::{bake, Clip, Known, Spec, MAX_FRAMES};
use prybar_mdl::ModelIr;
use prybar_testkit::models::animated;

static MODEL: LazyLock<ModelIr> = LazyLock::new(animated);

// Input: the JSON of a spec, for a model with bones `root` and `arm` and a
// sequence `swing`.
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
