//! Sequence playback state. Sampling and skinning live in
//! `prybar-scene`; this module only moves the playhead.

mod play;
#[cfg(test)]
mod tests;

pub use play::{Play, SPEEDS};
pub use prybar_scene::pose::{joints, skin, Clip};
