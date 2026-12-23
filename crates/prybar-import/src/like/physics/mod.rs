mod moved;
mod placed;
mod shape;

use prybar_mdl::ir::{KvBlock, ModelIr, Physics};

use moved::moved;

use super::Bones;
use crate::report::ImportReport;

const RAGDOLL: &str =
    "The --like model is a ragdoll, which one collision mesh cannot replace: its \
     collision is used and the file's is not";

/// The collision of the other model. A mesh in the file replaces a single
/// solid, and keeps how heavy and damped that was.
pub fn merge(ir: &mut ModelIr, like: &ModelIr, bones: &Bones, report: &mut ImportReport) {
    let Some(theirs) = &like.physics else {
        return;
    };
    let ragdoll = theirs.solids.len() > 1;
    let same = shape::same(ir, like);
    match &mut ir.physics {
        Some(own) if !ragdoll && !same => own.blocks = blocks(theirs, own),
        own => {
            let kept = moved(theirs, like, bones);
            // The one left of a ragdoll is stored in its bone's space.
            if ragdoll && kept.solids.len() < 2 {
                report.warn("The --like ragdoll has under two solids left and was left out");
                return;
            }
            if own.is_some() && !same {
                report.warn(RAGDOLL);
            }
            *own = Some(kept);
        }
    }
}

/// The settings of `theirs`, for the shape of `own`.
fn blocks(theirs: &Physics, own: &Physics) -> Vec<KvBlock> {
    let mut blocks = theirs.blocks.clone();
    let concave = own.solids.iter().any(|s| s.pieces.len() > 1);
    for edit in blocks.iter_mut().filter(|b| b.name == "editparams") {
        edit.pairs.retain(|(k, _)| k != "concave");
        let value = i32::from(concave).to_string();
        edit.pairs.push(("concave".into(), value));
    }
    blocks
}
