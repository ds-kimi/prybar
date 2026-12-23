//! glTF morph targets as flexes, one mono flex per shape key.

mod moves;
mod names;
mod spelled;
mod target;

pub use moves::{flexes, same, Move};
pub use names::Flexes;
pub use spelled::{key, matched, settle};
pub use target::Target;

use prybar_mdl::ir::SubModel;

use crate::report::{some, ImportReport};

/// Whether any mesh of `model` has a flex.
pub fn flexed(model: &SubModel) -> bool {
    model.meshes.iter().any(|m| !m.flexes.is_empty())
}

/// The names of all flexes met.
pub fn names(flexes: &mut Flexes, report: &mut ImportReport) -> Vec<String> {
    numbered(&flexes.renamed, report);
    std::mem::take(&mut flexes.names)
}

/// Tells which shape keys got a number.
pub fn numbered(renamed: &[String], report: &mut ImportReport) {
    if !renamed.is_empty() {
        let (count, shown) = (renamed.len(), some(renamed));
        report.warn(format!(
            "{count} shape keys were numbered, as Source reads their names as one it has: {shown}"
        ));
    }
}
