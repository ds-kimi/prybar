use std::collections::{HashMap, HashSet};

use prybar_mdl::ir::{Flex, SubModel, VertexDelta};

use super::shapes::{self, Shapes};
use super::twins::Twins;
use crate::union::Union;

/// Units a shape may be off and still be the same.
const NEAR: f32 = 0.02;

/// Puts `from`'s own flexes back into `own` for the shapes both have
/// alike, and gives their descs.
pub fn unchanged(own: &mut SubModel, from: &SubModel) -> HashSet<i32> {
    let flexes = || from.meshes.iter().flat_map(|m| &m.flexes);
    if flexes().next().is_none() {
        return HashSet::new();
    }
    let twins = Twins::new(&own.vertices);
    let twins: Vec<Vec<u32>> = from.vertices.iter().map(|v| twins.of(v)).collect();
    let edited = edited(&shapes::of(own), &shapes::of(from), &twins);
    let kept = apart(flexes(), &edited);
    for mesh in &mut own.meshes {
        mesh.flexes.retain(|f| !kept.contains(&f.desc));
    }
    for mesh in &from.meshes {
        for flex in mesh.flexes.iter().filter(|f| kept.contains(&f.desc)) {
            put(own, (flex, mesh.vertex_offset), &twins);
        }
    }
    kept
}

/// The descs of `flexes` that share none with an edited one: the two of
/// a stereo pair are one flex, so they go together.
fn apart<'a>(flexes: impl Iterator<Item = &'a Flex>, edited: &HashSet<i32>) -> HashSet<i32> {
    let mut groups = Union::new(crate::MAX_FLEXES);
    let known = |d: i32| {
        u32::try_from(d)
            .ok()
            .filter(|d| *d < crate::MAX_FLEXES as u32)
    };
    let mut all = Vec::new();
    for f in flexes {
        let partner = known(f.partner).filter(|p| *p > 0);
        if let (Some(a), Some(b)) = (known(f.desc), partner) {
            groups.join(a, b);
        }
        all.extend(known(f.desc).into_iter().chain(partner));
    }
    let bad = edited.iter().filter_map(|&d| known(d));
    let bad: HashSet<u32> = bad.map(|d| groups.of(d)).collect();
    all.retain(|&d| !bad.contains(&groups.of(d)));
    all.into_iter().map(|d| d as i32).collect()
}

/// The descs whose shape differs. A file without any shape key was
/// exported without them, which changes nothing.
fn edited(own: &Shapes, from: &Shapes, twins: &[Vec<u32>]) -> HashSet<i32> {
    let mut out = HashSet::new();
    let mut seen = HashSet::new();
    for (&(desc, vertex), moved) in from {
        let twins = twins.get(vertex as usize).map_or(&[][..], |t| t);
        let near = |t: &u32| {
            let mine = own.get(&(desc, *t)).copied().unwrap_or_default();
            mine.iter().zip(moved).all(|(a, b)| (a - b).abs() < NEAR)
        };
        if twins.is_empty() || !own.is_empty() && !twins.iter().all(near) {
            out.insert(desc);
        }
        seen.extend(twins.iter().map(|&t| (desc, t)));
    }
    let big = |m: &[f32; 3]| m.iter().any(|c| c.abs() >= NEAR);
    let new = own.iter().filter(|(at, m)| big(m) && !seen.contains(*at));
    out.extend(new.map(|((desc, _), _)| *desc));
    out
}

/// Adds `flex`, of a mesh that starts at vertex `offset`, to the meshes
/// of `own` that hold the same vertices.
fn put(own: &mut SubModel, (flex, offset): (&Flex, i32), twins: &[Vec<u32>]) {
    let base = usize::try_from(offset).unwrap_or(0);
    let mut moved: HashMap<u32, &VertexDelta> = HashMap::new();
    for d in &flex.deltas {
        let same = twins.get(base.saturating_add(d.index.into()));
        moved.extend(same.into_iter().flatten().map(|&t| (t, d)));
    }
    for mesh in &mut own.meshes {
        let first = mesh.vertex_offset as u32;
        let mine = moved.iter().filter_map(|(&t, &d)| {
            let index = t
                .checked_sub(first)
                .filter(|&i| i < mesh.vertex_count as u32)?;
            let index = u16::try_from(index).ok()?;
            Some(VertexDelta { index, ..d.clone() })
        });
        let mut deltas: Vec<VertexDelta> = mine.collect();
        if !deltas.is_empty() {
            deltas.sort_by_key(|d| d.index);
            mesh.flexes.push(Flex {
                deltas,
                ..flex.clone()
            });
            mesh.flex_count = mesh.flexes.len() as i32;
        }
    }
}
