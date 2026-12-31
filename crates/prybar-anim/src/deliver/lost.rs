use prybar_mdl::ir::{Animation, ModelIr, Sequence};
use prybar_scene::pose;

use super::LAYER;
use crate::{Baked, Spec};

/// Tells what sequence `i` loses, or keeps in a way that may not fit.
pub fn lost((ir, i): (&ModelIr, usize), baked: &Baked, spec: &Spec, warnings: &mut Vec<String>) {
    let (seq, anim) = (&ir.sequences[i], pose::animation(ir, i));
    let mut warn = |when: bool, what: &str| {
        if when {
            warnings.push(format!("The old {:?} {what}", seq.name));
        }
    };
    let flags = seq.flags | anim.map_or(0, |a| a.flags);
    warn(
        flags & LAYER != 0,
        "was a layer added onto other poses; the new one is a pose of its own",
    );
    warn(
        !seq.auto_layers.is_empty(),
        "had other sequences layered on it; the new one has none",
    );
    warn(
        seq.anims.len() > 1,
        "blended several animations; the new one is a single one",
    );
    warn(
        anim.is_some_and(|a| !a.movements.is_empty()),
        "moved the whole model along; the new one stays in place",
    );
    warn(
        spec.weights.is_empty() && seq.bone_weights.contains(&0.0),
        "moves only some bones; the game leaves the others out of the new one too. Give \"weights\" to change that",
    );
    warn(spec.events.is_none() && moved(seq, anim, baked), EVENTS);
}

const EVENTS: &str =
    "had another length: its events stay at the same part of it. Give \"events\" to \
                      time them";

fn moved(seq: &Sequence, anim: Option<&Animation>, baked: &Baked) -> bool {
    let long = |a: &Animation| a.frames.len().saturating_sub(1) as f32 / pose::rate(a);
    let old = f64::from(anim.map_or(0.0, long));
    !seq.events.is_empty() && (old - baked.seconds()).abs() > 0.02
}
