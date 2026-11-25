//! Sequences as glTF animations: one per sequence, a translation and a
//! rotation channel per bone, keyed at every stored frame and sampled
//! through `prybar-scene` so the export plays like the viewport.

mod track;

use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;

use crate::model::State;
use crate::Options;

/// `STUDIO_DELTA` on a sequence: it is layered on top of another.
const DELTA: i32 = 0x0004;

/// Sequences left out or changed, by reason, for the notes.
#[derive(Default)]
struct Skipped {
    delta: Vec<String>,
    missing: Vec<String>,
    blended: Vec<String>,
    moving: Vec<String>,
}

/// Pushes one animation per sequence onto `st.anims`. `bones[i]` is the
/// node of bone `i`. Delta sequences are left out unless
/// [`Options::all_sequences`]; sequences whose frames are in a `.ani`
/// that was not loaded are left out; each with a note.
pub fn build(ir: &ModelIr, opts: &Options, bones: &[usize], st: &mut State<'_>) {
    if opts.no_animations || bones.is_empty() {
        return;
    }
    let mut skipped = Skipped::default();
    let mut still = None;
    for (si, seq) in ir.sequences.iter().enumerate() {
        if !wanted(ir, si, opts, &mut skipped) {
            continue;
        }
        if st.buf.full() {
            st.notes.push(format!(
                "Skipped sequence {} and every later one: the export passed {} MiB",
                seq.name,
                crate::buffer::MAX_BIN >> 20
            ));
            break;
        }
        if let Some(a) = track::sequence(ir, si, bones, &mut st.buf, &mut still) {
            st.anims.push(a);
        }
    }
    notes(&skipped, &mut st.notes);
}

/// Whether sequence `si` is exported; files it under its reason when
/// it is left out or changed.
fn wanted(ir: &ModelIr, si: usize, opts: &Options, skipped: &mut Skipped) -> bool {
    let (Some(seq), Some(anim)) = (ir.sequences.get(si), pose::animation(ir, si)) else {
        return false;
    };
    let name = seq.name.clone();
    if (seq.flags & DELTA != 0 || pose::is_delta(anim)) && !opts.all_sequences {
        skipped.delta.push(name);
        return false;
    }
    if anim.frames.is_empty() {
        skipped.missing.push(name);
        return false;
    }
    if seq.anims.len() > 1 {
        skipped.blended.push(name.clone());
    }
    if !anim.movements.is_empty() {
        skipped.moving.push(name);
    }
    true
}

fn notes(s: &Skipped, out: &mut Vec<String>) {
    let lines = [
        (
            &s.delta,
            "delta (additive) sequences left out, use all sequences to keep them",
        ),
        (
            &s.missing,
            "sequences left out: their frames are in a .ani file that was not loaded",
        ),
        (
            &s.blended,
            "sequences blend several animations; only the first of each was exported",
        ),
        (
            &s.moving,
            "sequences have root motion, left out: they play in place",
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
