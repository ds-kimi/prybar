use prybar_mdl::ir::{KvBlock, ModelIr, Physics};

use super::placed;
use crate::like::Bones;

/// `theirs` without the solids whose bone is gone; the rest numbered
/// again, as solids and joints name each other by number.
pub fn moved(theirs: &Physics, like: &ModelIr, bones: &Bones) -> Physics {
    let mut out = placed::plain(theirs, like);
    let keep: Vec<bool> = (0..out.solids.len())
        .map(|i| kept(theirs, i, like, bones))
        .collect();
    let before = |i: usize| keep[..i].iter().filter(|k| **k).count();
    let new = keep.iter().enumerate();
    let new: Vec<Option<usize>> = new.map(|(i, k)| k.then(|| before(i))).collect();
    let mut each = keep.iter();
    out.solids.retain(|_| each.next().copied().unwrap_or(true));
    for piece in out.solids.iter_mut().flat_map(|s| &mut s.pieces) {
        piece.bone = bones.own(piece.bone).unwrap_or(-1);
    }
    out.blocks.retain_mut(|b| renumber(b, &new));
    let left: Vec<String> = solids(&out)
        .filter_map(|b| b.get("name").map(str::to_lowercase))
        .collect();
    // `$rootbone` must be one of them; without it studiomdl picks.
    for block in &mut out.blocks {
        let known = |v: &str| left.contains(&v.to_lowercase());
        block.pairs.retain(|(k, v)| k != "rootname" || known(v));
    }
    out
}

fn solids(of: &Physics) -> impl Iterator<Item = &KvBlock> {
    of.blocks.iter().filter(|b| b.name == "solid")
}

/// Whether solid `i` still has its bone.
fn kept(theirs: &Physics, i: usize, like: &ModelIr, bones: &Bones) -> bool {
    let index = i.to_string();
    let name = solids(theirs).find(|b| b.get("index") == Some(&index));
    let name = name.and_then(|b| b.get("name"));
    let same = |n: &str| {
        let mut all = like.bones.iter();
        all.position(|b| b.name.eq_ignore_ascii_case(n))
    };
    // A solid no bone is known for stays: it may be the whole model's.
    let bone = name.and_then(same).and_then(|b| i32::try_from(b).ok());
    // One alone is stored in model space and needs none.
    theirs.solids.len() == 1 || bone.is_none_or(|b| bones.own(b).is_some())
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
