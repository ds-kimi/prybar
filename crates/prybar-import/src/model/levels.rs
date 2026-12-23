use prybar_gltf::switches;
use prybar_mdl::ir::ModelIr;

/// Gives every choice with LODs as many as the model has, its last one
/// repeated: `$lod` is for the whole model, and studiomdl would go back to
/// LOD 0. The last step, as all others compare what the file really has.
pub fn pad(ir: &mut ModelIr) {
    let switches = switches(ir);
    let models = ir.body_parts.iter_mut().flat_map(|p| &mut p.models);
    // Without LODs of its own a choice is LOD 0 all the way anyway.
    for model in models.filter(|m| m.lods.len() > 1) {
        for &switch_point in switches.iter().skip(model.lods.len()) {
            let mut lod = model.lods.last().cloned().unwrap_or_default();
            lod.switch_point = switch_point;
            model.lods.push(lod);
        }
    }
}
