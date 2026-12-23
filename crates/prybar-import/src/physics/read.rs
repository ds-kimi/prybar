use std::collections::HashSet;

use super::pieces::{flat, split, Triangle};
use crate::body::numbered;
use crate::limits::MAX_VERTICES;
use crate::mesh::{self, Bucket, Context};
use crate::Error;

const THIN: &str = "parts of the collision mesh are flat and were left out: each must enclose a \
     volume";

/// Whether a mesh of that name is collision, not something to see.
pub fn is_name(name: &str) -> bool {
    let name = numbered(name).unwrap_or(name).to_ascii_lowercase();
    // `/` is a body group's: `body/car_phys` is a choice.
    !name.contains('/') && (name == "phys" || name == "collision" || name.ends_with("_phys"))
}

/// The convex pieces of every collision mesh of the shown scene, in model
/// space, and whether they follow more than one bone.
pub fn all(cx: &mut Context<'_>) -> Result<(Vec<Vec<Triangle>>, bool), Error> {
    // Weights only place a visible mesh.
    let counted = (cx.trimmed, cx.loose);
    let (mut out, mut bones) = (Vec::new(), HashSet::new());
    let (tree, doc) = (cx.tree, cx.doc);
    let hull = |&&i: &&usize| doc.gltf.nodes[i].mesh.is_some() && is_name(&doc.gltf.nodes[i].name);
    for &node in tree.order[..tree.shown].iter().filter(hull) {
        let mut bucket = Bucket::plain();
        let triangles = mesh::triangles(cx, node, &mut bucket)?;
        let vertices = &bucket.vertices.vertices;
        if vertices.len() > MAX_VERTICES {
            let why = format!("The collision mesh has over {MAX_VERTICES} vertices. Simplify it");
            return Err(Error::Limit(why));
        }
        let weights = vertices.iter().flat_map(|v| &v.weights);
        bones.extend(weights.map(|w| w.0));
        out.extend(split(vertices, &triangles));
    }
    (cx.trimmed, cx.loose) = counted;
    let count = out.len();
    out.retain(|p| !flat(p));
    if out.len() < count {
        cx.report.warn(format!("{} {THIN}", count - out.len()));
    }
    Ok((out, bones.len() > 1))
}
