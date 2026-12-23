//! glTF animations as bone poses, one per Source frame.

mod between;
mod channels;
mod clip;
mod part;
mod rig;
mod sampled;
mod shared;
mod store;
mod track;

pub use clip::{all, Clip};
pub use rig::Rig;
pub use shared::Shared;
pub use store::{animation, bind, sequence};

/// The rate of a clip nothing says the rate of.
pub const DEFAULT_FPS: f32 = 30.0;
