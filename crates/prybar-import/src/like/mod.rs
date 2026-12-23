//! What glTF cannot hold, taken from an existing model (`--like`).
//! Bones, attachments, materials and shapes are matched by name; what
//! names a bone the file no longer has is left out, with a warning.

mod bones;
mod boxes;
mod face;
mod header;
mod motion;
mod physics;
mod rig;
mod size;

pub use bones::Bones;
pub use face::merge as face;
pub use header::{layout, lods, merge as header};
pub use motion::{merge as motion, rate, same};
pub use physics::merge as physics;
pub use rig::{attachments, merge as rig};
pub use size::check as size;
