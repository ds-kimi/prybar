use std::collections::HashSet;

use prybar_gltf::convention::Record;

use crate::limits::MAX_BONES;
use crate::read::{Doc, Node, Skin};
use crate::tree::Tree;
use crate::Error;

/// Blender's exporter adds this joint when a vertex has no weight.
const HELPER: &str = "neutral_bone";

pub const ADVICE: &str = "Remove control bones, or export deform bones only (Armature > \
     Deformation Bones Only).";

/// The skins that shown meshes use: a file may hold other scenes.
pub fn used(doc: &Doc, tree: &Tree) -> HashSet<usize> {
    let shown = tree.order[..tree.shown].iter().map(|&i| &doc.gltf.nodes[i]);
    let skinned = shown.filter(|n| n.mesh.is_some());
    skinned.filter_map(|n| n.skin).collect()
}

/// Every joint node of those skins once, in tree order, without the helper.
pub fn real(doc: &Doc, tree: &Tree, record: Option<&Record>) -> Result<Vec<usize>, Error> {
    let mut found = HashSet::new();
    let used = used(doc, tree);
    let skins = doc.gltf.skins.iter().enumerate();
    for (i, skin) in skins.filter(|(i, _)| used.contains(i)) {
        found.extend(own(doc, skin).map_err(|why| match why {
            Error::Invalid(why) => Error::Invalid(format!("Skin {i} {why}")),
            limit => limit,
        })?);
    }
    let joints: Vec<usize> = tree
        .order
        .iter()
        .copied()
        .filter(|i| found.contains(i))
        .collect();
    if joints.len() < found.len() {
        return Err(Error::invalid("A joint is its own ancestor"));
    }
    let recorded = record.is_some_and(|r| r.bones.iter().any(|b| b == HELPER));
    let helper = |n: &Node| !recorded && n.name == HELPER && n.children.is_empty();
    let real = joints.into_iter().filter(|&i| !helper(&doc.gltf.nodes[i]));
    Ok(real.collect())
}

fn own(doc: &Doc, skin: &Skin) -> Result<HashSet<usize>, Error> {
    let mut own = HashSet::new();
    for &j in &skin.joints {
        if j >= doc.gltf.nodes.len() {
            return Err(Error::Invalid(format!(
                "names node {j}, which does not exist"
            )));
        }
        if !own.insert(j) {
            return Err(Error::invalid("lists the same joint twice"));
        }
    }
    // Checked per skin: placing one compares its joints in pairs.
    if own.len() > MAX_BONES + 1 {
        return Err(Error::Limit(format!(
            "The skeleton has {} bones, Source allows {MAX_BONES}. {ADVICE}",
            own.len()
        )));
    }
    Ok(own)
}
