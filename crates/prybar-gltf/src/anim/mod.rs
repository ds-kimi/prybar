//! Sequences as glTF animations: one per sequence, a translation and a
//! rotation channel per bone, keyed at every stored frame and sampled
//! through `prybar-scene` so the export plays like the viewport.

mod filter;
mod track;

use prybar_mdl::ir::ModelIr;

use crate::buffer::{MAX_ACCESSORS, MAX_BIN};
use crate::model::State;
use crate::Options;
use filter::Skipped;

/// Pushes one animation per sequence onto `st.anims`. `bones[i]` is the
/// node of bone `i`. Delta sequences are left out unless
/// [`Options::all_sequences`]; sequences whose frames are in a `.ani`
/// that was not loaded, or that would take the export past
/// [`MAX_BIN`] or [`MAX_ACCESSORS`], are left out; each with a note.
pub fn build(ir: &ModelIr, opts: &Options, bones: &[usize], st: &mut State<'_>) {
    if opts.no_animations || bones.is_empty() {
        return;
    }
    let mut skipped = Skipped::default();
    for si in 0..ir.sequences.len() {
        let room = (
            MAX_BIN.saturating_sub(st.buf.bin.len()),
            MAX_ACCESSORS.saturating_sub(st.buf.accessors.len()),
        );
        if !filter::wanted(ir, si, (opts, bones.len(), room), &mut skipped) {
            continue;
        }
        if let Some(a) = track::sequence(ir, si, bones, &mut st.buf) {
            st.anims.push(a);
            st.sequences.push(si);
        }
    }
    filter::notes(&skipped, &mut st.notes);
}
