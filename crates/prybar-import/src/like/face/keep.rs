use std::collections::HashSet;

use prybar_mdl::ir::{Flex, SubModel};

use super::pairs::{near, pairs, NEAR};
use super::put::{drawn, put};
use super::shapes::{self, Shapes};
use crate::union::Union;

/// Puts `from`'s own flexes back into `own` for the shapes both have
/// alike, and gives their descs.
pub fn unchanged(own: &mut SubModel, from: &SubModel) -> HashSet<i32> {
    let flexes = || from.meshes.iter().flat_map(|m| &m.flexes);
    if flexes().next().is_none() {
        return HashSet::new();
    }
    let (mine, mut theirs) = (shapes::of(own), shapes::of(from));
    let drawn = drawn(from, own.lods.len());
    theirs.retain(|(_, vertex), _| drawn.contains(vertex));
    let twins = pairs((own, &mine), (from, &theirs));
    let edited = edited(&mine, &theirs, &twins);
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
        let alike = |t: &u32| near(&own.get(&(desc, *t)).copied().unwrap_or_default(), moved);
        if twins.is_empty() || !own.is_empty() && !twins.iter().all(alike) {
            out.insert(desc);
        }
        seen.extend(twins.iter().map(|&t| (desc, t)));
    }
    let big = |m: &[f32; 3]| m.iter().any(|c| c.abs() >= NEAR);
    let new = own.iter().filter(|(at, m)| big(m) && !seen.contains(*at));
    out.extend(new.map(|((desc, _), _)| *desc));
    out
}
