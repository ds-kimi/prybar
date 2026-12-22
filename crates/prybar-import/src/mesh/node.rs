use super::bucket::{self, Bucket};
use super::vertex::Placement;
use super::{primitive, Context};
use crate::Error;

/// Sorts the primitives of `node`'s mesh into `buckets` by material.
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
    let mesh = item.mesh.and_then(|m| doc.gltf.meshes.get(m));
    let mesh = mesh.ok_or_else(|| fail(Error::invalid("it does not exist")))?;
    let place = placement(cx, node).map_err(fail)?;
    for prim in &mesh.primitives {
        if !primitive::solid(prim) {
            cx.report.warn("Loose points and edges were left out");
            continue;
        }
        let material = cx.material(prim.material);
        let bucket = bucket::of(buckets, material, levels);
        let read = primitive::triangles(cx, prim, &place, &mut bucket.vertices);
        bucket.lods[level].extend(read.map_err(fail)?);
    }
    Ok(())
}

/// A skinned mesh goes where its skin says (glTF ignores its node); any
/// other follows the joint above it, or the first bone.
fn placement<'a>(cx: &Context<'a>, node: usize) -> Result<Placement<'a>, Error> {
    let skeleton = cx.skeleton;
    let mut above = cx.tree.ancestors(node);
    let above = above.find_map(|a| Some((a, *skeleton.of_node.get(&a)?)));
    let skin = cx.doc.gltf.nodes[node].skin;
    let skin = skin.map(|s| skeleton.skins.get(s));
    // Every skin is there unless they hold no joint at all.
    if skin.is_some_and(|s| s.is_none()) && !skeleton.skins.is_empty() {
        return Err(Error::invalid("its skin does not exist"));
    }
    let skin = skin.flatten();
    let own = cx.space * cx.tree.world[node];
    Ok(Placement {
        matrix: skin.map_or_else(|| skeleton.unpose(above.map(|a| a.0)) * own, |s| s.place),
        joints: skin.map(|s| &s.bones[..]),
        fallback: above.map_or(0, |a| a.1),
    })
}
