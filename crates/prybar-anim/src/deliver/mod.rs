//! A baked animation as a sequence of its model.

mod events;
mod lost;
mod put;

use prybar_mdl::ir::{ModelIr, Sequence};

use crate::{Baked, Error, Spec};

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
/// that has it.
pub fn deliver(ir: &mut ModelIr, spec: &Spec, baked: &Baked) -> Result<Delivered, Error> {
    let same = |s: &Sequence| s.name.eq_ignore_ascii_case(&spec.name);
    let old = ir.sequences.iter().position(same);
    let mut warnings = Vec::new();
    let mut seq = old.map_or_else(|| fresh(&spec.name), |i| ir.sequences[i].clone());
    if let Some(i) = old {
        lost::lost(ir, i, baked, spec.events.is_none(), &mut warnings);
    }
    let anim = put::animation(ir, old, baked, &seq.name)?;
    (seq.anims, seq.group_size, seq.param_index) = (vec![anim], [1, 1], [-1, -1]);
    seq.flags = (seq.flags & !(LOOPING | LAYER)) | i32::from(baked.looping);
    said(&mut seq, spec, baked)?;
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
    }
    seq.fade_in = spec.fade_in.map_or(seq.fade_in, |f| f as f32);
    seq.fade_out = spec.fade_out.map_or(seq.fade_out, |f| f as f32);
    Ok(())
}
