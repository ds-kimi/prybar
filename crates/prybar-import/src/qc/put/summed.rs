use std::collections::BTreeMap;

use prybar_mdl::ir::{Flex, Mesh, ModelIr, SubModel, VertexDelta};

use super::shapes::key;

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

/// The shape keys for a frame of `names`: both halves of a pair as our
/// export has them, or the whole one its author drew.
pub fn keys(ir: &ModelIr, names: &[String]) -> Vec<String> {
    let has = |k: &String| ir.flex_descs.iter().any(|d| key(d) == *k);
    let keys: Vec<String> = names.iter().map(|n| key(n)).collect();
    let whole = names.first().filter(|_| names.len() == 2);
    let whole = whole.and_then(|n| n.strip_suffix('R')).map(key);
    match whole {
        Some(whole) if !keys.iter().any(has) && has(&whole) => vec![whole],
        _ => keys,
    }
}
