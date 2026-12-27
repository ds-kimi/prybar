use std::collections::HashSet;

use prybar_mdl::ir::{Mesh, ModelIr, SubModel};

use crate::limits::MAX_FLEX_FRAMES;

/// The shapes studiomdl counts: a stereo pair is one, an eyelid three, and
/// each flexfile adds its base. The flexes of a body part with several
/// choices are never written, so they do not count.
pub fn frames(ir: &ModelIr) -> usize {
    let alone = ir.body_parts.iter().filter(|p| p.models.len() == 1);
    let models = alone.flat_map(|p| &p.models);
    let counts = models.map(of_model).filter(|&n| n > 0);
    counts.map(|n| n + 1).sum()
}

/// Meshes of one model share a frame, as the VTA writer has it.
fn of_model(model: &SubModel) -> usize {
    let flexes = |m: &Mesh| -> Vec<_> {
        let key = |f: &prybar_mdl::ir::Flex| (f.desc, f.partner, f.targets.map(f32::to_bits));
        m.flexes.iter().map(key).collect()
    };
    let all: HashSet<_> = model.meshes.iter().flat_map(flexes).collect();
    all.len()
}

/// What to tell when `used` frames are more than studiomdl takes.
pub fn over(used: usize) -> Option<String> {
    (used > MAX_FLEX_FRAMES).then(|| {
        format!(
            "The shape keys take {used} flex frames, studiomdl stops at {MAX_FLEX_FRAMES}. Each \
             key counts once for every body part it is on, and each such part adds one: remove \
             or join some"
        )
    })
}
