use glam::DVec3;
use prybar_mdl::ir::ModelIr;
use prybar_scene::pose::inverse_bind;

use super::{found, Check, Finding};
use crate::known::loose;
use crate::math::Rigid;
use crate::rig::Role;
use crate::{Clip, Known};

/// Units a finger may be deeper than in the model's own sequences.
const DEEPER: f64 = 0.6;

/// Lowest and highest corner.
type Block = (DVec3, DVec3);

/// The box around what moves with bone `i` alone, in its own space.
fn block(ir: &ModelIr, i: usize) -> Option<Block> {
    let to_bone = inverse_bind(&ir.bones.get(i)?.pose_to_bone);
    let models = ir.body_parts.iter().filter_map(|p| p.models.first());
    let mine = models.flat_map(|m| &m.vertices).filter(|v| {
        let own = |w: &&(_, f32)| usize::from(w.0) == i;
        v.weights.iter().filter(own).any(|w| w.1 > 0.5)
    });
    let at = mine.map(|v| to_bone.transform_point3(v.position.into()).as_dvec3());
    let at = at.filter(|p| p.is_finite());
    at.fold(None, |b: Option<Block>, p| {
        let (lo, hi) = b.unwrap_or((p, p));
        Some((lo.min(p), hi.max(p)))
    })
}

/// How far `p` is inside the block, 0 outside.
fn depth((lo, hi): Block, p: DVec3) -> f64 {
    (p - lo).min(hi - p).min_element().max(0.0)
}

/// Finger joints inside the block of what a hand can hold. Coarse: a block
/// is larger than what is in it, so only what is deeper than ever counts.
pub fn crossing(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let parts = loose(k).into_iter();
    let parts = parts.flat_map(|l| [vec![l.head], l.parts].concat());
    let one = |part: usize| {
        let b = block(k.ir, part);
        let name = &k.rig.bones[part].name;
        let hint = format!("is inside {name}, deeper than in any sequence of the model");
        let fingers = k.with_role(Role::Finger).into_iter();
        fingers.filter_map(move |i| {
            let inside = |r: &Rigid| b.map_or(0.0, |b| depth(b, r.pos));
            let seen = k.own((i, Some(part)), own);
            // Nothing to compare with: a box alone does not tell.
            seen.first()?;
            let usual = seen.iter().map(inside).fold(0.0, f64::max);
            let path = clip.seen(i, Some(part));
            let deep = path.iter().map(inside).enumerate();
            let (f, d) = deep.max_by(|a, b| a.1.total_cmp(&b.1))?;
            let what = (Check::Crossing, (i, f), (d, "units"));
            (d > usual + DEEPER).then(|| found((k, clip), what.0, what.1, what.2, hint.clone()))
        })
    };
    parts.flat_map(one).collect()
}
