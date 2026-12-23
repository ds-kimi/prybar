mod placed;
mod shape;

use prybar_mdl::ir::{KvBlock, ModelIr, Physics};

use super::Bones;
use crate::report::ImportReport;

const RAGDOLL: &str =
    "The --like model is a ragdoll, which one collision mesh cannot replace: its \
     collision is used and the file's is not";

/// The collision of the other model. A mesh in the file replaces a single
/// solid, and keeps how heavy and damped that was.
pub fn merge(ir: &mut ModelIr, like: &ModelIr, bones: &Bones, report: &mut ImportReport) {
    let Some(theirs) = &like.physics else {
        return;
    };
    let ragdoll = theirs.solids.len() > 1;
    let same = shape::same(ir, like);
    match &mut ir.physics {
        Some(own) if !ragdoll && !same => own.blocks = blocks(theirs, own),
        own => {
            let kept = moved(theirs, like, bones);
            // The one left of a ragdoll is stored in its bone's space.
            if ragdoll && kept.solids.len() < 2 {
                report.warn("The --like ragdoll has under two solids left and was left out");
                return;
            }
            if own.is_some() && !same {
                report.warn(RAGDOLL);
            }
            *own = Some(kept);
        }
    }
}

/// The settings of `theirs`, for the shape of `own`.
fn blocks(theirs: &Physics, own: &Physics) -> Vec<KvBlock> {
    let mut blocks = theirs.blocks.clone();
    let concave = own.solids.iter().any(|s| s.pieces.len() > 1);
    for edit in blocks.iter_mut().filter(|b| b.name == "editparams") {
        edit.pairs.retain(|(k, _)| k != "concave");
        let value = i32::from(concave).to_string();
        edit.pairs.push(("concave".into(), value));
    }
    blocks
}

/// `theirs` without the solids whose bone is gone; the rest numbered
/// again, as solids and joints name each other by number.
fn moved(theirs: &Physics, like: &ModelIr, bones: &Bones) -> Physics {
    let solids: Vec<&KvBlock> = theirs.blocks.iter().filter(|b| b.name == "solid").collect();
    let kept = |i: usize| {
        let index = i.to_string();
        let name = solids.iter().find(|b| b.get("index") == Some(&index));
        let name = name.and_then(|b| b.get("name"));
        let same = |n: &str| {
            like.bones
                .iter()
                .position(|b| b.name.eq_ignore_ascii_case(n))
        };
        // A solid no bone is known for stays: it may be the whole model's.
        let bone = name.and_then(same).and_then(|b| i32::try_from(b).ok());
        // One alone is stored in model space and needs none.
        theirs.solids.len() == 1 || bone.is_none_or(|b| bones.own(b).is_some())
    };
    let mut out = placed::plain(theirs, like);
    let keep: Vec<bool> = (0..out.solids.len()).map(kept).collect();
    let before = |i: usize| keep[..i].iter().filter(|k| **k).count();
    let new = keep.iter().enumerate();
    let new: Vec<Option<usize>> = new.map(|(i, k)| k.then(|| before(i))).collect();
    let mut each = keep.iter();
    out.solids.retain(|_| each.next().copied().unwrap_or(true));
    for piece in out.solids.iter_mut().flat_map(|s| &mut s.pieces) {
        piece.bone = bones.own(piece.bone).unwrap_or(-1);
    }
    out.blocks.retain_mut(|b| renumber(b, &new));
    out
}

/// Whether every solid `block` names is still there.
fn renumber(block: &mut KvBlock, new: &[Option<usize>]) -> bool {
    let keys: &[&str] = match block.name.as_str() {
        "solid" => &["index"],
        "ragdollconstraint" => &["parent", "child"],
        _ => return true,
    };
    let named = block
        .pairs
        .iter_mut()
        .filter(|(k, _)| keys.contains(&k.as_str()));
    named.into_iter().all(|(_, value)| {
        let at: Option<usize> = value.trim().parse().ok();
        let to = at.and_then(|i| new.get(i).copied().flatten());
        to.map(|i| *value = i.to_string()).is_some()
    })
}
