use prybar_gltf::weights::normalized;

use super::Context;
use crate::read::{Accessor, Doc, Primitive};
use crate::Error;

/// Source blends at most this many bones per vertex.
const MAX_INFLUENCES: usize = 3;
/// Exporters write four bones per set and few sets; more is hostile.
const MAX_SETS: usize = 8;
/// Weight that may go without telling: exporters leave crumbs.
const CRUMB: f32 = 1e-3;

/// The `JOINTS_n` / `WEIGHTS_n` pairs of a primitive.
pub fn sets<'a>(
    doc: &'a Doc,
    prim: &Primitive,
) -> Result<Vec<(Accessor<'a>, Accessor<'a>)>, Error> {
    let mut out = Vec::new();
    for n in 0..MAX_SETS {
        let of = |kind: &str| prim.attributes.get(&format!("{kind}_{n}")).copied();
        let (Some(joints), Some(weights)) = (of("JOINTS"), of("WEIGHTS")) else {
            break;
        };
        out.push((
            Accessor::open(doc, joints, "VEC4")?,
            Accessor::open(doc, weights, "VEC4")?,
        ));
    }
    Ok(out)
}

/// Bones and weights of vertex `i`: the three heaviest, their sum one.
/// `bones` maps the skin's joints. A vertex no bone holds follows
/// `fallback`. `None` when a joint or the vertex does not exist.
pub fn vertex(
    cx: &mut Context<'_>,
    sets: &[(Accessor<'_>, Accessor<'_>)],
    i: usize,
    (bones, fallback): (&[Option<u8>], u8),
) -> Option<Vec<(u8, f32)>> {
    let mut all = Vec::with_capacity(sets.len() * 4);
    for (joints, weights) in sets {
        let (joints, weights) = (joints.get(i)?, weights.get(i)?);
        for (&j, &w) in joints.iter().zip(&weights).take(4) {
            if w > 0.0 {
                let bone = bones.get(j as usize)?;
                all.extend(bone.map(|b| (b, w as f32)));
            }
        }
    }
    let count = cx.skeleton.bones.len();
    let whole = normalized(&all, count, all.len());
    if whole.is_empty() {
        cx.loose += 1;
        return Some(vec![(fallback, 1.0)]);
    }
    let lost: f32 = whole.iter().skip(MAX_INFLUENCES).map(|w| w.1).sum();
    cx.trimmed += usize::from(lost > CRUMB);
    Some(normalized(&whole, count, MAX_INFLUENCES))
}
