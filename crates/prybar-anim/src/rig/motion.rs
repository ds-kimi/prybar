use glam::DVec3;
use prybar_mdl::ir::ModelIr;
use serde::Serialize;

use super::{poses::Shown, short, BoneInfo, Role, Together};
use crate::math::{turned, Rigid};

/// What a bone does relative to what carries it, when all of it is
/// around one axis or along one: a hinge, a drawer, a slide.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Moves {
    pub bone: String,
    /// What carries it: its parent or what it follows. The model when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    /// Degrees around an axis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turn: Option<Way>,
    /// Units along an axis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slide: Option<Way>,
}

/// The axis is one of the bone's own, ready for a key.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Way {
    pub axis: [f64; 3],
    pub from: f64,
    pub to: f64,
    /// The sequence that goes furthest.
    pub sequence: String,
}

type Bones<'a> = (&'a [BoneInfo], &'a [Option<usize>]);

pub fn all(ir: &ModelIr, bones: Bones<'_>, follow: &[Together], shown: &Shown) -> Vec<Moves> {
    let (bones, parents) = bones;
    let find = |name: &String| bones.iter().position(|b| b.name == *name);
    let name = |k: usize| ir.sequences[shown.of[k]].name.clone();
    let one = |(i, bone): (usize, &BoneInfo)| {
        if matches!(bone.role, Some(Role::Twist | Role::Finger)) {
            return None;
        }
        let held = follow.iter().find(|f| f.bones.contains(&bone.name));
        let on = parents[i].or_else(|| held.and_then(|f| find(&f.to)));
        let seen = shown.seen(i, on);
        let start = *seen.first()?;
        let steps: Vec<Rigid> = seen.iter().map(|s| start.sees(*s)).collect();
        let turn = way(&steps, |s| turned(s.rot), 2.0, &name);
        let slide = way(&steps, slid, 0.05, &name);
        (turn.is_some() || slide.is_some()).then(|| Moves {
            bone: bone.name.clone(),
            on: on.map(|o| bones[o].name.clone()),
            turn,
            slide,
        })
    };
    bones.iter().enumerate().filter_map(one).collect()
}

fn slid(s: &Rigid) -> (DVec3, f64) {
    (s.pos.normalize_or_zero(), s.pos.length())
}

/// The one axis `steps` keep to, if they do. Those under a fifth of the
/// longest tell too little to count, as do all when it is under `least`.
fn way(
    steps: &[Rigid],
    read: fn(&Rigid) -> (DVec3, f64),
    least: f64,
    name: &dyn Fn(usize) -> String,
) -> Option<Way> {
    let steps: Vec<(DVec3, f64)> = steps.iter().map(read).collect();
    let (far, &(axis, most)) = steps
        .iter()
        .enumerate()
        .max_by(|a, b| a.1 .1.total_cmp(&b.1 .1))?;
    let along = |s: &(DVec3, f64)| s.0.dot(axis);
    let fits = |s: &&(DVec3, f64)| s.1 > most / 5.0;
    if most < least || steps.iter().filter(fits).any(|s| along(s).abs() < 0.98) {
        return None;
    }
    let amounts = steps.iter().map(|s| s.1 * along(s));
    let (from, to) = amounts.fold((0.0f64, 0.0f64), |(a, b), v| (a.min(v), b.max(v)));
    let round = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
    Some(Way {
        axis: short(axis),
        from: round(from),
        to: round(to),
        sequence: name(far),
    })
}
