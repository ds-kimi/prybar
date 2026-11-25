//! Which sequences are exported, and the notes on those left out or
//! changed.

use prybar_mdl::ir::{Animation, ModelIr, Sequence};
use prybar_scene::pose;

use crate::buffer::{MAX_ACCESSORS, MAX_BIN};
use crate::Options;

/// Bytes one bone spends per key: translation and rotation floats,
/// plus room for the 4-byte alignment of its two views.
const KEY_BYTES: usize = 7 * 4 + 8;
/// `STUDIO_FRAMEANIM`: frames stored per frame in sections, which the
/// decoder does not read yet.
const FRAME_ANIM: i32 = 0x0040;

/// Sequences left out or changed, by reason, for the notes.
#[derive(Default)]
pub struct Skipped {
    delta: Vec<String>,
    missing: Vec<String>,
    empty: Vec<String>,
    broken: Vec<String>,
    big: Vec<String>,
    long: Vec<String>,
    blended: Vec<String>,
    moving: Vec<String>,
}

/// Whether sequence `si` is exported with `bones` bones while `room`
/// bytes and accessors are left; files it under its reason when it is
/// left out or changed. Checked before sampling: the sampled frames
/// take as much memory as the keys they become. One more key than
/// stored covers the one-key constant channels.
pub fn wanted(
    ir: &ModelIr,
    si: usize,
    (opts, bones, room): (&Options, usize, (usize, usize)),
    skipped: &mut Skipped,
) -> bool {
    let Some(seq) = ir.sequences.get(si) else {
        return false;
    };
    let Some(anim) = pose::animation(ir, si) else {
        skipped.broken.push(seq.name.clone());
        return false;
    };
    let keys = anim.frames.len().min(pose::MAX_FRAMES) + 1;
    let list = if anim.frames.is_empty() && anim.frame_count > 0 && anim.flags & FRAME_ANIM == 0 {
        &mut skipped.missing
    } else if anim.frames.is_empty() {
        &mut skipped.empty
    } else if pose::layer(ir, si).is_some() && !opts.all_sequences {
        &mut skipped.delta
    } else if keys.saturating_mul(bones * KEY_BYTES + 4) > room.0 || bones * 4 + 2 > room.1 {
        &mut skipped.big
    } else {
        changed(seq, anim, skipped);
        return true;
    };
    list.push(seq.name.clone());
    false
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

/// Why the fixed-text lists of [`Skipped`] are noted.
const WHY: [&str; 6] = [
    "delta (additive) sequences left out, --all-sequences keeps them",
    "sequences left out: their frames are in a .ani file that was not loaded",
    "sequences left out: no frames, or frames in a layout prybar does not read yet",
    "sequences left out: they point to no animation",
    "sequences blend several animations; only the first of each was exported",
    "sequences have root motion, which was left out: they play in place",
];

pub fn notes(s: &Skipped, out: &mut Vec<String>) {
    let big = format!(
        "sequences left out: the export would pass {} MiB or {MAX_ACCESSORS} accessors",
        MAX_BIN >> 20
    );
    let long = format!(
        "sequences were cut to their first {} frames",
        pose::MAX_FRAMES
    );
    let lines = [
        (&s.delta, WHY[0]),
        (&s.missing, WHY[1]),
        (&s.empty, WHY[2]),
        (&s.broken, WHY[3]),
        (&s.big, &big),
        (&s.long, &long),
        (&s.blended, WHY[4]),
        (&s.moving, WHY[5]),
    ];
    for (names, what) in lines {
        out.extend(line(names, what));
    }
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
