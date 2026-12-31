use std::collections::BTreeSet;

use glam::{DQuat, DVec3};

use crate::check::{found, Check, Finding};
use crate::math::{angle, Rigid};
use crate::rig::{Limb, Role};
use crate::{Clip, Known};

/// Degrees a limb is bent before its direction means something.
const BENT: f64 = 20.0;
/// Degrees past the nearest pose of the model's own sequences.
const PAST: f64 = 75.0;
/// Other sequences needed to know what a joint can do.
const KNOWN: usize = 10;
/// Frames looked at.
const FRAMES: usize = 150;

/// The way a limb bends, seen from its upper bone, and how far.
fn hinge(world: &[Rigid], [upper, lower, end]: [usize; 3]) -> (DVec3, f64) {
    let a = (world[lower].pos - world[upper].pos).normalize_or_zero();
    let b = (world[end].pos - world[lower].pos).normalize_or_zero();
    let axis = a.cross(b);
    let bend = libm::atan2(axis.length(), a.dot(b)).to_degrees();
    (
        world[upper].rot.conjugate() * axis.normalize_or_zero(),
        bend,
    )
}

/// An elbow or knee that bends against the way it does in the model's own
/// sequences.
pub fn bend(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let one = |l: &Limb| {
        let i = [
            k.bone(&l.bones[0])?,
            k.bone(&l.bones[1])?,
            k.bone(&l.bones[2])?,
        ];
        let poses = k.shown.poses.iter().zip(&k.shown.of);
        let poses = poses.filter(|p| Some(*p.1) != own).map(|p| hinge(p.0, i));
        let bent: Vec<DVec3> = poses.filter(|h| h.1 > BENT).map(|h| h.0).collect();
        let usual = bent.iter().sum::<DVec3>() / bent.len().max(1) as f64;
        // One that bends every way in them has no wrong one.
        if usual.length() < 0.8 {
            return None;
        }
        let ways = clip.world.iter().map(|w| hinge(w, i)).enumerate();
        let wrong = ways.filter(|(_, h)| h.1 > BENT && h.0.dot(usual) < -0.3);
        let (f, h) = wrong.max_by(|a, b| a.1 .1.total_cmp(&b.1 .1))?;
        let hint = "bends the other way than in every sequence of the model: turn it back, or move the hand or foot instead";
        Some(found(
            (k, clip),
            Check::WrongBend,
            (i[1], f),
            (h.1, "degrees"),
            hint,
        ))
    };
    k.rig.limbs.iter().filter_map(one).collect()
}

/// A joint of a body turned further than ever in the model's own sequences.
pub fn range(k: &Known, clip: &Clip, own: Option<usize>) -> Vec<Finding> {
    let joint = |r: Role| !matches!(r, Role::Finger | Role::Twist | Role::Pelvis);
    let others: BTreeSet<_> = k.shown.of.iter().filter(|s| Some(**s) != own).collect();
    if others.len() < KNOWN {
        return Vec::new();
    }
    let step = clip.world.len().div_ceil(FRAMES).max(1);
    let one = |i: usize| {
        let on = k.parents[i].filter(|_| k.rig.bones[i].role.is_some_and(joint))?;
        let seen: Vec<DQuat> = k.own((i, Some(on)), own).iter().map(|r| r.rot).collect();
        let near = |r: &Rigid| {
            let best = seen
                .iter()
                .max_by(|a, b| a.dot(r.rot).abs().total_cmp(&b.dot(r.rot).abs()));
            best.map_or(0.0, |b| angle(b.conjugate() * r.rot))
        };
        let path = clip.seen(i, Some(on));
        let far = path
            .iter()
            .enumerate()
            .step_by(step)
            .map(|(f, r)| (f, near(r)));
        let (f, past) = far.max_by(|a, b| a.1.total_cmp(&b.1))?;
        let hint = "is turned this much further than in any sequence of the model";
        (past > PAST).then(|| found((k, clip), Check::PastRange, (i, f), (past, "degrees"), hint))
    };
    (0..k.parents.len()).filter_map(one).collect()
}
