//! One broken clip for each check, on a pair of arms and on a body.

pub mod arms;
mod body;
mod feet;
mod fingers;
mod held;
mod joints;
mod long;
mod seam;
mod view;

use crate::model::{anim, bone, rest, sequence};
use prybar_anim::check::{check, Check};
use prybar_anim::{Clip, Known};
use prybar_mdl::ir::{Bone, ModelIr, Pose};
use prybar_scene::pose;

/// Bones as name, parent and place on it, without any turn.
pub fn bones(all: &[(&str, i32, [f32; 3])]) -> Vec<Bone> {
    let one = |b: &(&str, i32, [f32; 3])| bone(b.0, b.1, b.2, [0.0; 3]);
    all.iter().map(one).collect()
}

/// Adds a sequence of 31 frames at 30 a second: the rest pose as `to`
/// changes it, which gets the part that is done from 0 to 1.
pub fn add(ir: &mut ModelIr, name: &str, to: impl Fn(&mut Vec<Pose>, f32)) {
    let frame = |f: usize| {
        let mut p: Vec<Pose> = ir.bones.iter().map(rest).collect();
        to(&mut p, f as f32 / 30.0);
        pose::store(&ir.bones, &p, None)
    };
    let frames = (0..31).map(frame).collect();
    let at = i16::try_from(ir.animations.len()).unwrap();
    ir.sequences.push(sequence(name, at));
    ir.animations.push(anim(30.0, frames));
}

/// What is found in a new clip on `ir`, with its bones. `flags` 1 loops.
pub fn found(ir: &ModelIr, flags: i32, to: impl Fn(&mut Vec<Pose>, f32)) -> Vec<(Check, String)> {
    let mut with = ir.clone();
    add(&mut with, "broken", to);
    let last = with.sequences.len() - 1;
    with.sequences[last].flags = flags;
    let clip = Clip::of(&with, last).unwrap();
    let all = check(&Known::new(ir), &clip, None);
    all.into_iter().map(|f| (f.check, f.bone)).collect()
}
