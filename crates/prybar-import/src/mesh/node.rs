use super::bucket::{self, Bucket};
use super::vertex::Placement;
use super::{primitive, Context};
use crate::read::{Doc, Mesh};
use crate::Error;

/// Sorts the primitives of `node`'s mesh into `buckets` by skin slot.
pub fn add(
    cx: &mut Context<'_>,
    node: usize,
    (level, levels): (usize, usize),
    buckets: &mut Vec<Bucket>,
) -> Result<(), Error> {
    let doc = cx.doc;
    let fail = |e: Error| e.of(&format!("Mesh {:?}", doc.gltf.nodes[node].name));
    let (id, mesh) = mesh(doc, node).map_err(fail)?;
    let place = placement(cx, node).map_err(fail)?;
    let keys = mesh.primitives.iter().map(|p| p.targets.len()).max();
    let flexes = cx.flexes.of(mesh, keys.unwrap_or(0)).map_err(fail)?;
    for (i, prim) in mesh.primitives.iter().enumerate() {
        if !primitive::solid(prim) {
            cx.report.warn("Loose points and edges were left out");
            continue;
        }
        let slot = cx.slots.of(prim, (id, i), cx.report);
        cx.slots_left()?;
        let bucket = bucket::of(buckets, slot, levels);
        let read = primitive::triangles(cx, (prim, &flexes), &place, bucket);
        bucket.lods[level].extend(read.map_err(fail)?);
    }
    Ok(())
}

/// Every triangle of `node`'s mesh, its vertices in `bucket`; materials
/// and shape keys are not looked at.
pub fn triangles(
    cx: &mut Context<'_>,
    node: usize,
    bucket: &mut Bucket,
) -> Result<Vec<[u32; 3]>, Error> {
    let doc = cx.doc;
    let fail = |e: Error| e.of(&format!("Mesh {:?}", doc.gltf.nodes[node].name));
    let place = placement(cx, node).map_err(fail)?;
    let mesh = mesh(doc, node).map_err(fail)?.1;
    let mut out = Vec::new();
    for prim in mesh.primitives.iter().filter(|p| primitive::solid(p)) {
        let read = primitive::triangles(cx, (prim, &[]), &place, bucket);
        out.extend(read.map_err(fail)?);
    }
    Ok(out)
}

/// The mesh of `node`, and its number.
fn mesh(doc: &Doc, node: usize) -> Result<(usize, &Mesh), Error> {
    let id = doc.gltf.nodes[node].mesh;
    let mesh = id.and_then(|m| Some((m, doc.gltf.meshes.get(m)?)));
    mesh.ok_or_else(|| Error::invalid("it does not exist"))
}

/// A skinned mesh goes where its skin says (glTF ignores its node); any
/// other follows the joint above it, or the first bone.
fn placement<'a>(cx: &Context<'a>, node: usize) -> Result<Placement<'a>, Error> {
    let skeleton = cx.skeleton;
    let above = cx.joint[node];
    let skin = cx.doc.gltf.nodes[node].skin;
    let skin = skin.map(|s| skeleton.skins.get(s));
    // Every skin is there unless they hold no joint at all.
    if skin.is_some_and(|s| s.is_none()) && !skeleton.skins.is_empty() {
        return Err(Error::invalid("its skin does not exist"));
    }
    let skin = skin.flatten();
    let own = cx.space * cx.tree.world[node];
    Ok(Placement {
        matrix: skin.map_or_else(|| skeleton.unpose(above) * own, |s| s.place),
        joints: skin.map(|s| &s.bones[..]),
        fallback: above
            .and_then(|a| skeleton.of_node.get(&a))
            .copied()
            .unwrap_or(0),
    })
}
