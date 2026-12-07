//! `$includemodel` sequences merged into the model that names them, the
//! way the engine builds its virtual model: bones are matched by name,
//! and a sequence name the model already has keeps the model's own.
//! Player models keep almost all their animations in shared included
//! files (`m_anm.mdl`, `f_anm.mdl`, `z_anm.mdl`), so without this they
//! export and render with only their own one or two sequences.

mod delta;
#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod limits_tests;
mod remap;
#[cfg(test)]
mod tests;

use prybar_mdl::ir::{ModelIr, Sequence};
use std::collections::{HashMap, HashSet};

/// What [`include`] did with one included model.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Merged {
    /// Sequences appended to the model.
    pub sequences: usize,
    /// Included sequences left out because the model has one of that
    /// name (the engine plays the model's).
    pub shadowed: usize,
    /// Bones of the model that the included one lacks; they keep their
    /// bind pose in every included sequence.
    pub unmatched_bones: usize,
    /// Sequences not added because the model ran out of animation
    /// indices (`i16`); counted from the first one left out.
    pub truncated: usize,
}

/// Appends the sequences of `inc` to `ir`, their frames moved onto the
/// bones of `ir` by name. Nothing is added when no bone name matches.
/// Stops when the animation count would pass what a sequence can index
/// (`i16`), counting the rest in [`Merged::truncated`]. Blend layers, IK
/// locks and pose parameter links are dropped: they index the included
/// model's tables, and nothing that plays them here reads them.
pub fn include(ir: &mut ModelIr, inc: &ModelIr) -> Merged {
    let map = remap::bone_map(&ir.bones, &inc.bones);
    let unmatched_bones = map.iter().filter(|m| m.is_none()).count();
    let mut out = Merged {
        unmatched_bones,
        ..Merged::default()
    };
    if unmatched_bones == map.len() {
        return out;
    }
    let lower = |s: &Sequence| s.name.to_ascii_lowercase();
    let mut names: HashSet<String> = ir.sequences.iter().map(lower).collect();
    let mut anims = HashMap::new();
    for (k, seq) in inc.sequences.iter().enumerate() {
        if !names.insert(lower(seq)) {
            out.shadowed += 1;
            continue;
        }
        let Some(s) = sequence(ir, inc, seq, &map, &mut anims) else {
            out.truncated = inc.sequences.len() - k;
            break;
        };
        ir.sequences.push(s);
        out.sequences += 1;
    }
    out
}

/// `seq` of `inc` rebuilt for `ir`. Only the first animation of its
/// blend grid is moved (once, `anims` maps old index to new): it is the
/// one the scene plays, and moving whole 3x3 grids of every bone would
/// cost nine times the memory. The grid keeps its size, every cell on
/// that animation, so the export still notes that the sequence blends.
/// An index that points to no animation stays `-1`. `None` when the
/// new index does not fit a sequence's `i16`.
fn sequence(
    ir: &mut ModelIr,
    inc: &ModelIr,
    seq: &Sequence,
    map: &[Option<usize>],
    anims: &mut HashMap<i16, i16>,
) -> Option<Sequence> {
    let first = seq.anims.first().copied().unwrap_or(-1);
    let src = usize::try_from(first)
        .ok()
        .and_then(|i| inc.animations.get(i));
    let n = match (anims.get(&first), src) {
        (Some(&n), _) => n,
        (None, None) => -1,
        (None, Some(a)) => {
            let n = i16::try_from(ir.animations.len()).ok()?;
            let post = post(seq, a);
            ir.animations
                .push(remap::animation(a, (&ir.bones, &inc.bones), map, post));
            anims.insert(first, n);
            n
        }
    };
    let mut s = seq.clone();
    s.anims = vec![n; seq.anims.len()];
    let weight = |m: &Option<usize>| m.and_then(|j| seq.bone_weights.get(j).copied());
    s.bone_weights = map.iter().map(|m| weight(m).unwrap_or(0.0)).collect();
    (s.auto_layers, s.ik_locks, s.param_index) = (Vec::new(), Vec::new(), [-1, -1]);
    Some(s)
}

/// Whether `seq` applies its delta rotations after the bind pose
/// (`STUDIO_POST`), read where `pose::layer` reads it.
fn post(seq: &Sequence, a: &prybar_mdl::ir::Animation) -> bool {
    const DELTA: i32 = 0x0004;
    const POST: i32 = 0x0010;
    let flags = if seq.flags & DELTA != 0 {
        seq.flags
    } else {
        a.flags
    };
    flags & POST != 0
}
