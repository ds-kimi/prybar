//! A mesh named `collision`, `phys` or `*_phys` as the collision model.

mod pieces;
mod read;
mod solid;

pub use pieces::{flat, Triangle};
pub use read::{all, is_name};
pub use solid::{model, DEFAULT_MASS};
