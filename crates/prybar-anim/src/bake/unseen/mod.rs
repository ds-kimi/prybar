mod drives;

use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::parent;

use super::key::Track;
use super::names::Names;
use crate::rig::bones;
use crate::Spec;
use drives::{drives, up};

/// Tells about keys on bones that move nothing: no part of the mesh hangs on
/// them, or only one that is not shown by default. Not of parts of a body
/// without a mesh: the game puts the player's hands on those of a view model.
pub fn unseen(ir: &ModelIr, spec: &Spec, names: &Names<'_>, tracks: &[Track]) -> Vec<String> {
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let any = drives(ir, models);
    let first = drives(ir, ir.body_parts.iter().filter_map(|p| p.models.first()));
    if !any.contains(&true) {
        return Vec::new();
    }
    let used = used(ir, spec, names);
    let keyed = |i: &usize| !(tracks[*i].moves.is_empty() && tracks[*i].turns.is_empty());
    let parents: Vec<_> = ir
        .bones
        .iter()
        .enumerate()
        .map(|(i, b)| parent(b, i))
        .collect();
    let info = bones::all(ir, &parents, None);
    let worn = |i: usize| !any[i] && info[i].role.is_some();
    let dead = (0..ir.bones.len()).filter(|&i| keyed(&i) && !used[i] && !first[i] && !worn(i));
    dead.map(|i| said(&ir.bones[i].name, any[i])).collect()
}

fn said(name: &str, other: bool) -> String {
    match other {
        true => format!(
            "what hangs on {name:?} is not shown by default: another choice of a body group \
             has it (see \"inspect\", and --bodygroup of a picture)"
        ),
        false => format!(
            "no part of the mesh hangs on {name:?}, so its keys move nothing that can be seen"
        ),
    }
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
