//! Sequence sampling on the CPU: parent-space bone poses for any frame,
//! bone matrices from them, and the bind vertices skinned by those.

mod blend;
mod clip;
mod frame;
mod sample;
mod skin;
mod store;
#[cfg(test)]
mod tests;
mod world;

pub use blend::{blend, span, MAX_FRAMES};
pub use clip::Clip;
pub use frame::{frame, layer, rate, DELTA, POST};
pub use sample::{animation, locals, sample};
pub use skin::{inverse_bind, joints, skin, skin_vertices};
pub use store::store;
pub use world::{compose, parent, world};
