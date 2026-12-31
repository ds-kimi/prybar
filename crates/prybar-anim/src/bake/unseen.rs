use prybar_mdl::ir::{ModelIr, SubModel};
use prybar_scene::pose::parent;

use super::key::Track;
use super::names::Names;
use crate::Spec;

/// Tells about keys on bones that move nothing: no part of the mesh hangs on
/// them, or only one that is not shown by default.
pub fn unseen(ir: &ModelIr, spec: &Spec, names: &Names<'_>, tracks: &[Track]) -> Vec<String> {
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let any = drives(ir, models);
    let first = drives(ir, ir.body_parts.iter().filter_map(|p| p.models.first()));
    if !any.contains(&true) {
        return Vec::new();
    }
    let used = used(ir, spec, names);
    let keyed = |i: &usize| !(tracks[*i].moves.is_empty() && tracks[*i].turns.is_empty());
    let dead = (0..ir.bones.len()).filter(|&i| keyed(&i) && !used[i] && !first[i]);
    dead.map(|i| {
        let name = &ir.bones[i].name;
        match any[i] {
            true => format!(
                "what hangs on {name:?} is not shown by default: another choice of a body group \
                 has it (see \"inspect\", and --bodygroup of a picture)"
            ),
            false => format!(
                "no part of the mesh hangs on {name:?}, so its keys move nothing that can be seen"
            ),
        }
    })
    .collect()
}

/// Whether each bone, or one below it, moves a vertex of `models`.
fn drives<'a>(ir: &ModelIr, models: impl Iterator<Item = &'a SubModel>) -> Vec<bool> {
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
fn up(ir: &ModelIr, mut out: Vec<bool>) -> Vec<bool> {
    for (i, b) in ir.bones.iter().enumerate().rev() {
        if let Some(p) = parent(b, i).filter(|_| out[i]) {
            out[p] = true;
        }
    }
    out
}

/// Bones that something else goes by: an attachment, or what the spec puts
/// on them.
fn used(ir: &ModelIr, spec: &Spec, names: &Names<'_>) -> Vec<bool> {
    let mut out = vec![false; ir.bones.len()];
    let placed = ir.attachments.iter().map(|a| usize::try_from(a.bone).ok());
    let follow = spec.follow.iter().map(|f| f.to.as_str());
    let reach = spec.reach.iter().filter_map(|r| r.to.as_deref());
    let pins = spec.chain.iter().flat_map(|c| c.pins.iter().flatten());
    let pins = pins.filter_map(|p| p.to.as_deref());
    let spaces = spec.keys.iter().filter_map(|k| k.space.as_deref());
    let named = follow.chain(reach).chain(pins).chain(spaces);
    let named = named.map(|n| names.bone("", n).ok());
    for i in placed.chain(named).flatten() {
        if let Some(o) = out.get_mut(i) {
            *o = true;
        }
    }
    up(ir, out)
}
