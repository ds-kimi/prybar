//! Animations made from a written spec, on a model there is. What moves is
//! worked out by `prybar-anim`; what is read and written is here.

mod lines;
mod look;
mod made;
mod make;
mod preview;
mod read;
mod shared;

pub use look::{beats, checked, Checked, Found, Told};
pub use made::{AnimateOptions, Animated, SequenceMade};
pub use make::make;
pub use preview::{drawn, preview, Previewed, PREVIEW_CELLS};
pub use prybar_anim::beats::text as beats_text;
pub use prybar_anim::check::Finding;
pub use prybar_anim::rig::Rig;
pub use prybar_anim::spec::SCHEMA as ANIMATE_SCHEMA;
pub use read::SpecInput;

use super::render::{games, pick};
use super::{include, open};
use crate::texture::Sources;
use crate::Result;

/// What the model `arg` has to animate: bones, limbs, loose parts,
/// sequences. Its bones are placed as in `stand` (a sequence and a frame),
/// else in the bind pose. Sequences of its `$includemodel` files count
/// unless `no_includes`.
pub fn rig(arg: &str, stand: (Option<&str>, f32), no_includes: bool) -> Result<Rig> {
    let mut ir = open(arg)?;
    if !no_includes && !ir.include_models.is_empty() {
        include::merge(&mut ir, &Sources::for_model(arg, &games()));
    }
    let seq = pick::sequence(&ir, stand.0)?;
    Ok(prybar_anim::rig::describe(&ir, seq.map(|s| (s, stand.1))))
}
