use super::bucket::{self, Bucket};
use super::vertex::Placement;
use super::{primitive, Context};
use crate::Error;

/// Sorts the primitives of `node`'s mesh into `buckets` by skin slot.
pub fn add(
    cx: &mut Context<'_>,
    node: usize,
    (level, levels): (usize, usize),
    buckets: &mut Vec<Bucket>,
) -> Result<(), Error> {
    let doc = cx.doc;
    let item = &doc.gltf.nodes[node];
    let fail = |e: Error| match e {
        Error::Invalid(why) => Error::Invalid(format!("Mesh {:?}: {why}", item.name)),
        limit => limit,
    };
    let mesh = item.mesh.and_then(|m| Some((m, doc.gltf.meshes.get(m)?)));
    let (id, mesh) = mesh.ok_or_else(|| fail(Error::invalid("it does not exist")))?;
    let place = placement(cx, node).map_err(fail)?;
    for (i, prim) in mesh.primitives.iter().enumerate() {
        if !primitive::solid(prim) {
            cx.report.warn("Loose points and edges were left out");
            continue;
        }
        let slot = cx.slots.of(prim, (id, i), cx.report);
        cx.slots_left()?;
        let bucket = bucket::of(buckets, slot, levels);
        let read = primitive::triangles(cx, prim, &place, &mut bucket.vertices);
        bucket.lods[level].extend(read.map_err(fail)?);
    }
    Ok(())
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
