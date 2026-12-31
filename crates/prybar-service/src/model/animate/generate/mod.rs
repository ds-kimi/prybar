//! Clips from a text prompt, made on this machine, put on a model and
//! compared by the checks.

mod ask;
mod judge;
mod name;
mod report;
mod setup;
mod write;

pub use ask::GenerateOptions;
pub use report::{Generated, GeneratedClip};
pub use setup::{motion_ready, motion_setup, MotionSetup};

use crate::model::open;
use crate::{Result, ServiceError};
use prybar_tools::motion;
use std::sync::atomic::AtomicBool;

/// Makes `o.seeds` clips of one prompt. With `o.like` each is put on that
/// model, checked and drawn, and the one with the fewest findings is first.
pub fn generate(o: &GenerateOptions, progress: &(dyn Fn(&str) + Sync)) -> Result<Generated> {
    ask::check(o)?;
    let (program, model) = setup::needed()?;
    // Before the work, not after: a mistyped model or folder.
    o.like.as_deref().map(open).transpose()?;
    let mut out = Generated::new(o);
    write::free(o, &out)?;
    for clip in &mut out.clips {
        progress(&format!("making seed {}", clip.seed));
        let ask = motion::Ask {
            prompt: &o.prompt,
            seconds: o.seconds,
            seed: clip.seed,
            path: &o.path,
        };
        let made = motion::run(&program, &model, &ask, &AtomicBool::new(false));
        let made = made.map_err(|e| ServiceError::Tool(e.to_string()))?;
        write::write(clip, &out.name, &made.bvh)?;
        out.model = made.model;
        out.unknown_words = made.unknown_words;
    }
    if let Some(like) = &o.like {
        judge::judge(&mut out, like, progress)?;
    }
    Ok(out)
}
