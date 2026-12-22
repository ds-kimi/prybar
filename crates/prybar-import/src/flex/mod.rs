//! glTF morph targets as flexes, one mono flex per shape key.

mod moves;
mod names;
mod target;

pub use moves::{flexes, same, Move};
pub use names::Flexes;
pub use target::Target;

use prybar_mdl::ir::SubModel;

/// Whether any mesh of `model` has a flex.
pub fn flexed(model: &SubModel) -> bool {
    model.meshes.iter().any(|m| !m.flexes.is_empty())
}
