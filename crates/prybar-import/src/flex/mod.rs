//! glTF morph targets as flexes, one mono flex per shape key.

mod count;
mod moves;
mod names;
mod spelled;
mod target;

pub use count::{frames, over};
pub use moves::{flexes, same, Move};
pub use names::Flexes;
pub use spelled::{key, matched, settle, Settled};
pub use target::Target;

use prybar_mdl::ir::SubModel;

use crate::limits::MAX_FLEX_FRAMES;
use crate::report::{some, ImportReport, Usage};

/// Whether any mesh of `model` has a flex.
pub fn flexed(model: &SubModel) -> bool {
    model.meshes.iter().any(|m| !m.flexes.is_empty())
}

/// The names of all flexes met.
pub fn names(flexes: &mut Flexes, report: &mut ImportReport) -> Vec<String> {
    renamed(&flexes.renamed, report);
    std::mem::take(&mut flexes.names)
}

/// Tells what [`settle`] found.
pub fn numbered(settled: &Settled, report: &mut ImportReport) {
    renamed(&settled.numbered, report);
    if settled.frames > 0 {
        report.limits.push(Usage {
            what: "flex frames",
            used: settled.frames,
            max: MAX_FLEX_FRAMES,
        });
    }
    over(settled.frames)
        .into_iter()
        .for_each(|w| report.warn(w));
}

/// Tells which shape keys got a number.
fn renamed(renamed: &[String], report: &mut ImportReport) {
    if !renamed.is_empty() {
        let (count, shown) = (renamed.len(), some(renamed));
        report.warn(format!(
            "{count} shape keys were numbered, as Source reads their names as one it has: {shown}"
        ));
    }
}
