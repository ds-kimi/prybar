use std::collections::HashMap;

use glam::DMat4;

use crate::read::{Accessor, Doc, Skin};
use crate::report::ImportReport;
use crate::space::rigid;
use crate::tree::Tree;
use crate::Error;

/// How far a joint's node may sit from its bind pose, in Source units
/// and radians. Blender alone moves some by 0.0115 and 0.0024.
const MOVE: f64 = 0.02;
const TURN: f64 = 4e-3;
const POSED: &str = "are not in their bind pose in the file; the bind pose is used";

/// Mesh space to Source space for `skin`, and the bind pose of each of
/// its joints (joint to Source) added to `binds`; the first skin to name
/// a joint decides. The bind pose comes from the inverse bind matrices:
/// the nodes may hold any frame of an animation.
pub fn skin(
    doc: &Doc,
    tree: &Tree,
    (skin, space): (&Skin, &DMat4),
    binds: &mut HashMap<usize, DMat4>,
    report: &mut ImportReport,
) -> Result<DMat4, Error> {
    let inverse = skin.inverse_bind_matrices;
    let inverse = inverse.map(|i| Accessor::open(doc, i, "MAT4"));
    let inverse = inverse.transpose()?;
    let bind = |k: usize| {
        let m = DMat4::from_cols_array(&inverse.as_ref()?.get(k)?).inverse();
        rigid(&m).map(|_| m)
    };
    let posed = skin.joints.iter().map(|&j| *space * tree.world[j]);
    let posed: Vec<DMat4> = posed.collect();
    let binding: Vec<Option<DMat4>> = (0..posed.len()).map(bind).collect();
    let place = choose([*space * above(tree, skin), *space], &binding, &posed);
    let mut off = 0;
    for ((&j, bind), now) in skin.joints.iter().zip(&binding).zip(&posed) {
        let bound = bind.map(|b| place * b);
        off += usize::from(!bound.is_some_and(|b| near(&b, now)));
        binds.entry(j).or_insert(bound.unwrap_or(*now));
    }
    if off > 0 {
        report.warn(format!("{off} bones {POSED}"));
    }
    Ok(place)
}

/// World matrix of what the skeleton hangs from: the armature.
fn above(tree: &Tree, skin: &Skin) -> DMat4 {
    let root = skin.joints.first().copied();
    let above = root.and_then(|j| tree.ancestors(j).find(|a| !skin.joints.contains(a)));
    above.map_or(DMat4::IDENTITY, |a| tree.world[a])
}

/// The mesh placement most joints agree with: what the armature or the
/// scene says when it explains as many as any joint does by itself, as
/// one bone's own matrix carries its rounding into every vertex.
fn choose(likely: [DMat4; 2], binding: &[Option<DMat4>], posed: &[DMat4]) -> DMat4 {
    let pairs = || binding.iter().zip(posed);
    let agree = |c: &DMat4| {
        let fits = |(b, now): &(&Option<DMat4>, &DMat4)| b.is_some_and(|b| near(&(*c * b), now));
        pairs().filter(fits).count()
    };
    let own = pairs().filter_map(|(b, now)| Some(*now * b.as_ref()?.inverse()));
    let (mut best, mut most) = (likely[0], agree(&likely[0]));
    for c in likely.into_iter().skip(1).chain(own) {
        let count = agree(&c);
        if count > most {
            (best, most) = (c, count);
        }
    }
    best
}

fn near(a: &DMat4, b: &DMat4) -> bool {
    let (Some((qa, ta)), Some((qb, tb))) = (rigid(a), rigid(b)) else {
        return false;
    };
    ta.distance(tb) < MOVE && qa.angle_between(qb) < TURN
}
