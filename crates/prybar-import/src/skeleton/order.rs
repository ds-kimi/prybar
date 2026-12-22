use std::collections::{HashMap, HashSet};

use prybar_gltf::convention::Record;

use crate::read::Gltf;
use crate::tree::Tree;

/// Joint nodes in bone order: the recorded one, then new bones in tree
/// order, any bone moved behind its parent when an edit put it before.
/// `joints` is in tree order.
pub fn order(gltf: &Gltf, tree: &Tree, joints: &[usize], record: Option<&Record>) -> Vec<usize> {
    let mut by_name = HashMap::new();
    for &j in joints {
        by_name.entry(gltf.nodes[j].name.as_str()).or_insert(j);
    }
    let recorded = record.iter().flat_map(|r| &r.bones);
    let known = recorded.filter_map(|name| by_name.get(name.as_str()).copied());
    let real: HashSet<usize> = joints.iter().copied().collect();
    let (mut out, mut done) = (Vec::new(), HashSet::new());
    for j in known.chain(joints.iter().copied()) {
        // A hostile record may name one deep joint a million times.
        if done.contains(&j) {
            continue;
        }
        let above = tree.ancestors(j).filter(|a| real.contains(a));
        let mut chain: Vec<usize> = std::iter::once(j).chain(above).collect();
        chain.reverse();
        out.extend(chain.into_iter().filter(|&c| done.insert(c)));
    }
    out
}
