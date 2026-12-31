//! Animations for Source models from a short written description.
//!
//! [`rig::describe`] tells what a model is made of: its bones, what they
//! probably are, the limbs, and which loose parts belong together. A
//! [`Spec`] says what should move and when; [`bake()`] turns it into one
//! pose per frame, and [`deliver()`] adds that to the model as a sequence.
//! Nothing here knows kinds of objects (weapon, door,
//! body): there are only bones, times and turns.
//!
//! Pure: no disk, no network. Specs and models are untrusted: everything
//! is checked and capped, nothing panics. The same input gives the same
//! frames on every system.

mod bake;
pub mod beats;
pub mod bones;
mod bvh;
pub mod check;
mod clip;
mod deliver;
mod error;
mod known;
mod limits;
mod math;
mod retarget;
pub mod rig;
pub mod spec;

pub use bake::{bake, Baked};
pub use bvh::{Bvh, Joint};
pub use clip::Clip;
pub use deliver::{deliver, Delivered};
pub use error::Error;
pub use known::Known;
pub use limits::{
    MAX_ANIMATIONS, MAX_BONES, MAX_BYTES, MAX_CHAIN, MAX_CHAINS, MAX_EVENTS, MAX_FOLLOWS, MAX_FPS,
    MAX_FRAMES, MAX_HANDS, MAX_JOINTS, MAX_KEYS, MAX_NAME, MAX_NAMES, MAX_NUMBER, MAX_PINS,
    MAX_REACHES, MAX_SECONDS, MAX_THROUGH,
};
pub use retarget::{takes_motion, Source};
pub use spec::Spec;
