use std::collections::HashMap;

use glam::DVec3;

use super::vertex::{Placement, Source};
use super::weld::Welder;
use super::Context;

/// `seen` maps the primitive's vertices to welded ones. Without normals
/// each face gives its own, so the vertices are not shared then.
pub fn triangle(
    cx: &mut Context<'_>,
    (source, place): (&Source<'_>, &Placement<'_>),
    at: [Option<usize>; 3],
    (to, seen): (&mut Welder, &mut HashMap<usize, u32>),
) -> Option<[u32; 3]> {
    let at = [at[0]?, at[1]?, at[2]?];
    let mut out = [0; 3];
    let mut flat = None;
    for (slot, i) in out.iter_mut().zip(at) {
        let known = seen.get(&i).filter(|_| source.normal.is_some() || to.apart);
        *slot = match known {
            Some(&v) => v,
            None => {
                let flat = match flat {
                    Some(n) => n,
                    None => *flat.insert(normal(source, place, at)?),
                };
                corner(cx, (source, place), (i, flat), (to, seen))?
            }
        };
    }
    Some(out)
}

/// Vertex `i` added to `to`, with the normal `flat` when it has none.
fn corner(
    cx: &mut Context<'_>,
    (source, place): (&Source<'_>, &Placement<'_>),
    (i, flat): (usize, DVec3),
    (to, seen): (&mut Welder, &mut HashMap<usize, u32>),
) -> Option<u32> {
    let counted = (cx.trimmed, cx.loose);
    let v = source.vertex(cx, i, (place, flat))?;
    let moves = source.moves(i, &v, place)?;
    let v = to.add(v, moves);
    if seen.insert(i, v).is_some() {
        // Read again for another face, it is still one vertex to report.
        (cx.trimmed, cx.loose) = counted;
    }
    Some(v)
}

/// The face's own normal; up for a face without area.
fn normal(source: &Source<'_>, place: &Placement<'_>, at: [usize; 3]) -> Option<DVec3> {
    let [a, b, c] = at.map(|i| source.point(i, place));
    let (a, b, c) = (a?, b?, c?);
    Some((b - a).cross(c - a).try_normalize().unwrap_or(DVec3::Z))
}
