//! Sequence sampling on the CPU: parent-space bone poses for any frame,
//! bone matrices from them, and the bind vertices skinned by those.

mod blend;
mod clip;
#[cfg(test)]
mod fixtures;
mod frame;
mod sample;
#[cfg(test)]
mod sample_tests;
mod skin;
#[cfg(test)]
mod tests;
mod world;

pub use blend::{blend, span, MAX_FRAMES};
pub use clip::Clip;
pub use frame::{frame, is_delta, rate};
pub use sample::{animation, locals, sample};
pub use skin::{inverse_bind, joints, skin, skin_vertices};
pub use world::{compose, parent, world};
