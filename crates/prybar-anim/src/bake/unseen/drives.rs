use prybar_mdl::ir::{ModelIr, SubModel};
use prybar_scene::pose::parent;

/// Whether each bone, or one below it, moves a vertex of `models`.
pub fn drives<'a>(ir: &ModelIr, models: impl Iterator<Item = &'a SubModel>) -> Vec<bool> {
    let mut out = vec![false; ir.bones.len()];
    let weights = models.flat_map(|m| &m.vertices).flat_map(|v| &v.weights);
    for (bone, _) in weights.filter(|w| w.1 > 0.0) {
        if let Some(o) = out.get_mut(usize::from(*bone)) {
            *o = true;
        }
    }
    up(ir, out)
}

/// Passes what is true of a bone on to those above it.
pub fn up(ir: &ModelIr, mut out: Vec<bool>) -> Vec<bool> {
    for (i, b) in ir.bones.iter().enumerate().rev() {
        if let Some(p) = parent(b, i).filter(|_| out[i]) {
            out[p] = true;
        }
    }
    out
}
