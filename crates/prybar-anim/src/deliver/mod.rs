//! A baked animation as a sequence of its model.

mod events;
mod lost;
mod put;
mod weights;

use prybar_mdl::ir::{ModelIr, Sequence};

use crate::{Baked, Error, Spec};

/// `STUDIOHDR_FLAGS_STATIC_PROP`: studiomdl drops all motion.
const STATIC_PROP: i32 = 0x10;
const LOOPING: i32 = 0x0001;
/// Offsets instead of poses, and how they are added.
const LAYER: i32 = 0x0004 | 0x0010;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Delivered {
    /// The name in the model: a replaced sequence keeps its own letters.
    pub name: String,
    /// The model had one of that name.
    pub replaced: bool,
    pub warnings: Vec<String>,
}

/// Adds `baked` to `ir`, over the sequence of the same name when there is
/// one. What the spec does not say (events, activity, fades) stays as
/// that has it, also when that is only in `all`, the model with the
/// sequences of its `$includemodel` files: the new one plays instead.
pub fn deliver(
    (ir, all): (&mut ModelIr, Option<&ModelIr>),
    spec: &Spec,
    baked: &Baked,
) -> Result<Delivered, Error> {
    let (old, mut seq, warnings) = start(ir, all, spec, baked);
    let anim = put::animation(ir, old, baked, &seq.name)?;
    (seq.anims, seq.group_size, seq.param_index) = (vec![anim], [1, 1], [-1, -1]);
    seq.flags = (seq.flags & !(LOOPING | LAYER)) | i32::from(baked.looping);
    said(&mut seq, spec, baked)?;
    if let Some(w) = weights::weights(&ir.bones, spec)? {
        seq.bone_weights = w;
    }
    let name = seq.name.clone();
    match old {
        Some(i) => ir.sequences[i] = seq,
        None => ir.sequences.push(seq),
    }
    Ok(Delivered {
        name,
        replaced: old.is_some(),
        warnings,
    })
}

/// The sequence to go on from, its place when the model itself has it, and
/// what of it is lost.
fn start(
    ir: &mut ModelIr,
    all: Option<&ModelIr>,
    spec: &Spec,
    baked: &Baked,
) -> (Option<usize>, Sequence, Vec<String>) {
    let same = |s: &Sequence| s.name.eq_ignore_ascii_case(&spec.name);
    let old = ir.sequences.iter().position(same);
    let mut warnings = Vec::new();
    let shared = all.and_then(|a| Some((a, a.sequences.iter().position(same)?)));
    let before = old.map(|i| (&*ir, i)).or(shared);
    let mut seq = before.map_or_else(|| fresh(&spec.name), |(m, i)| m.sequences[i].clone());
    if let Some((from, i)) = before {
        lost::lost((from, i), baked, spec, &mut warnings);
    }
    if old.is_none() && before.is_some() {
        warnings.push(format!(
            "{:?} is in an $includemodel file; this one plays instead",
            seq.name
        ));
    }
    if ir.flags & STATIC_PROP != 0 {
        ir.flags &= !STATIC_PROP;
        warnings.push("The model was a $staticprop, which cannot move: it no longer is".into());
    }
    seq.auto_layers.clear();
    (old, seq, warnings)
}

/// A sequence with studiomdl's defaults.
fn fresh(name: &str) -> Sequence {
    Sequence {
        name: name.into(),
        activity: -1,
        activity_weight: 1,
        fade_in: 0.2,
        fade_out: 0.2,
        ..Sequence::default()
    }
}

/// What the spec says of `seq` besides its frames.
fn said(seq: &mut Sequence, spec: &Spec, baked: &Baked) -> Result<(), Error> {
    if let Some(events) = &spec.events {
        seq.events = events::events(events, baked)?;
    }
    if let Some(a) = &spec.activity {
        (seq.activity_name, seq.activity) = (a.clone(), -1);
        // 0 is what one without an activity has: never picked.
        seq.activity_weight = seq.activity_weight.max(1);
    }
    seq.fade_in = spec.fade_in.map_or(seq.fade_in, |f| f as f32);
    seq.fade_out = spec.fade_out.map_or(seq.fade_out, |f| f as f32);
    Ok(())
}
