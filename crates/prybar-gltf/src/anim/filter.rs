//! Which sequences are exported, and the notes on those left out or
//! changed.

use prybar_mdl::ir::{Animation, ModelIr, Sequence};
use prybar_scene::pose;

use crate::Options;

/// Bytes one bone spends per key: translation and rotation floats.
const KEY_BYTES: usize = 7 * 4;

/// Sequences left out or changed, by reason, for the notes.
#[derive(Default)]
pub struct Skipped {
    delta: Vec<String>,
    missing: Vec<String>,
    broken: Vec<String>,
    big: Vec<String>,
    long: Vec<String>,
    blended: Vec<String>,
    moving: Vec<String>,
}

/// Whether sequence `si` is exported with `bones` bones while `room`
/// bytes are left in the buffer; files it under its reason when it is
/// left out or changed. Checked before sampling: the sampled frames
/// take as much memory as the keys they become.
pub fn wanted(
    ir: &ModelIr,
    si: usize,
    (opts, bones, room): (&Options, usize, usize),
    skipped: &mut Skipped,
) -> bool {
    let Some(seq) = ir.sequences.get(si) else {
        return false;
    };
    let name = seq.name.clone();
    let Some(anim) = pose::animation(ir, si) else {
        skipped.broken.push(name);
        return false;
    };
    let keys = anim.frames.len().min(pose::MAX_FRAMES);
    let (list, keep) = if pose::is_delta(ir, si) && !opts.all_sequences {
        (&mut skipped.delta, false)
    } else if anim.frames.is_empty() {
        (&mut skipped.missing, false)
    } else if keys.saturating_mul(bones).saturating_mul(KEY_BYTES) > room {
        (&mut skipped.big, false)
    } else {
        changed(seq, anim, skipped);
        return true;
    };
    list.push(name);
    keep
}

/// Files an exported sequence under what the export changes about it.
fn changed(seq: &Sequence, anim: &Animation, skipped: &mut Skipped) {
    let name = || seq.name.clone();
    if anim.frames.len() > pose::MAX_FRAMES {
        skipped.long.push(name());
    }
    if seq.anims.len() > 1 {
        skipped.blended.push(name());
    }
    if !anim.movements.is_empty() {
        skipped.moving.push(name());
    }
}

pub fn notes(s: &Skipped, out: &mut Vec<String>) {
    let lines = [
        (
            &s.delta,
            "delta (additive) sequences left out, use all sequences to keep them",
        ),
        (
            &s.missing,
            "sequences left out: their frames are in a .ani file that was not loaded",
        ),
        (&s.broken, "sequences left out: they point to no animation"),
        (&s.big, "sequences left out: the export would pass 1024 MiB"),
        (&s.long, "sequences were cut to their first 4096 frames"),
        (
            &s.blended,
            "sequences blend several animations; only the first of each was exported",
        ),
        (
            &s.moving,
            "sequences have root motion, which was left out: they play in place",
        ),
    ];
    out.extend(
        lines
            .into_iter()
            .filter_map(|(names, what)| line(names, what)),
    );
}

/// `3 <what> (a, b, c)`, at most 5 names then `and N more`.
fn line(names: &[String], what: &str) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let shown: Vec<&str> = names.iter().take(5).map(String::as_str).collect();
    let more = names.len() - shown.len();
    let tail = if more > 0 {
        format!(" and {more} more")
    } else {
        String::new()
    };
    Some(format!(
        "{} {what} ({}{tail})",
        names.len(),
        shown.join(", ")
    ))
}
