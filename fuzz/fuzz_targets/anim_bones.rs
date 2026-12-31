#![no_main]

use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use prybar_anim::bones::{add, pieces, BonesSpec};
use prybar_anim::MAX_BONES;
use prybar_mdl::ModelIr;
use prybar_testkit::models::living;

static MODEL: LazyLock<ModelIr> = LazyLock::new(living);

// Input: the JSON of new bones, for a model with bones `root` and `arm`,
// two connected materials, layers, attachments and a collision of two parts.
fuzz_target!(|data: &[u8]| {
    let Ok(spec) = BonesSpec::parse(data) else {
        return;
    };
    let mut ir = MODEL.clone();
    if add(&mut ir, &spec).is_err() {
        return;
    }
    assert!(ir.bones.len() <= MAX_BONES);
    let count = ir.bones.len();
    for a in &ir.animations {
        assert!(a.frames.iter().all(|f| f.len() == count));
    }
    for v in ir
        .body_parts
        .iter()
        .flat_map(|p| &p.models)
        .flat_map(|m| &m.vertices)
    {
        assert!(v
            .weights
            .iter()
            .all(|w| usize::from(w.0) < count && w.1.is_finite()));
    }
    for b in &ir.bones {
        assert!(b.position.iter().chain(&b.quat).all(|c| c.is_finite()));
    }
    pieces(&ir, 10);
});
