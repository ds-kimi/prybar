//! Which nodes make which body group choice at which LOD.

mod collect;
mod lods;
mod order;
mod place;
mod plain;
mod roles;

pub use collect::collect;
pub use lods::distances;
pub use plain::{numbered, Plain};

use std::collections::BTreeMap;

pub struct Part {
    pub name: String,
    pub choices: Vec<Choice>,
}

pub struct Choice {
    pub name: String,
    /// Mesh nodes by LOD number. A level whose node has no mesh is there
    /// with an empty list; a blank choice has no level at all.
    pub levels: BTreeMap<usize, Vec<usize>>,
    /// Position among the choices, from a node's extras.
    at: Option<u64>,
}
