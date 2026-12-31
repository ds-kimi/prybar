//! Animations made from a written spec, on a model there is. What moves is
//! worked out by `prybar-anim`; what is read and written is here.

mod beside;
mod boned;
mod drawn;
mod generate;
mod input;
mod lines;
mod look;
mod lua;
mod made;
mod make;
mod parts;
mod preview;
mod shared;

pub use beside::Beside;
pub use drawn::drawn;
pub use generate::{
    generate, motion_ready, motion_setup, GenerateOptions, Generated, GeneratedClip, MotionSetup,
    Provider as MotionProvider,
};
pub use input::SpecInput;
pub use look::{beats, checked, Checked, Found, Told};
pub use made::{AnimateOptions, Animated, SequenceMade};
pub use make::make;
pub use parts::{parts, Parts};
pub use preview::{preview, Previewed, PREVIEW_CELLS};
pub use prybar_anim::beats::text as beats_text;
pub use prybar_anim::bones::Added as AddedBones;
pub use prybar_anim::check::Finding;
pub use prybar_anim::rig::Rig;
pub use prybar_anim::spec::SCHEMA as ANIMATE_SCHEMA;

use super::include;
use super::render::{games, pick};
use crate::texture::Sources;
use crate::Result;

/// What the model `arg` has to animate: bones, limbs, loose parts,
/// sequences. Its bones are placed as in `stand` (a sequence and a frame),
/// else in the bind pose. Sequences of its `$includemodel` files count
/// unless `no_includes`. With `bones` it has those too.
pub fn rig(
    (arg, bones): (&str, Option<&SpecInput>),
    stand: (Option<&str>, f32),
    no_includes: bool,
) -> Result<Rig> {
    let (mut ir, _) = boned::open_with(arg, bones)?;
    if !no_includes && !ir.include_models.is_empty() {
        include::merge(&mut ir, &Sources::for_model(arg, &games()));
    }
    let seq = pick::sequence(&ir, stand.0)?;
    Ok(prybar_anim::rig::describe(&ir, seq.map(|s| (s, stand.1))))
}
