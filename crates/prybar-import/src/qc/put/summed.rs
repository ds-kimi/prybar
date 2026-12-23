use std::collections::BTreeMap;

use prybar_mdl::ir::{Flex, Mesh, ModelIr, SubModel, VertexDelta};

use crate::flex::{key, matched};
use crate::qc::refs::{Ref, What};
use crate::Import;

/// Per mesh, the shapes `names` added up: the two halves of a pair are
/// one frame of a VTA.
pub fn summed(ir: &ModelIr, model: &SubModel, names: &[String]) -> Vec<Flex> {
    let wanted = |f: &&Flex| {
        let name = usize::try_from(f.desc).ok();
        let name = name.and_then(|d| ir.flex_descs.get(d));
        name.is_some_and(|n| names.contains(&key(n)))
    };
    let one = |mesh: &Mesh| {
        let mut sums: BTreeMap<u16, VertexDelta> = BTreeMap::new();
        for d in mesh.flexes.iter().filter(wanted).flat_map(|f| &f.deltas) {
            let sum = sums.entry(d.index).or_default();
            sum.index = d.index;
            for c in 0..3 {
                sum.position[c] += d.position[c];
                sum.normal[c] += d.normal[c];
            }
        }
        Flex {
            deltas: sums.into_values().collect(),
            ..Flex::default()
        }
    };
    model.meshes.iter().map(one).collect()
}

/// Calls the shape keys what the QC does, where it means the same.
pub fn adopt(import: &mut Import, refs: &[Ref]) {
    let frames = refs.iter().filter_map(|r| match &r.what {
        What::Shapes { frames, .. } => Some(frames),
        _ => None,
    });
    let mut theirs = Vec::new();
    for names in frames.flat_map(|f| f.values()) {
        theirs.extend(names.iter().cloned());
        theirs.extend(whole(names).map(str::to_owned));
    }
    let found = matched(&import.flex_names, &theirs);
    let own = import.flex_names.iter().zip(found);
    let named = own.map(|(own, at)| at.map_or(own, |i| &theirs[i]).clone());
    import.ir.flex_descs = named.collect();
}

/// What the author drew for the pair `names`.
fn whole(names: &[String]) -> Option<&str> {
    let first = names.first().filter(|_| names.len() == 2);
    first.and_then(|n| n.strip_suffix('R'))
}

/// The shape keys for a frame of `names`: both halves of a pair as our
/// export has them, or the whole one its author drew.
pub fn keys(ir: &ModelIr, names: &[String]) -> Vec<String> {
    let has = |k: &String| ir.flex_descs.iter().any(|d| key(d) == *k);
    let keys: Vec<String> = names.iter().map(|n| key(n)).collect();
    match whole(names).map(key) {
        Some(whole) if !keys.iter().any(has) && has(&whole) => vec![whole],
        _ => keys,
    }
}
