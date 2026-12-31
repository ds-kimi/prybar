//! Clips from a text prompt, made on this machine, put on a model and
//! compared by the checks.

mod ask;
mod draw;
mod judge;
mod name;
mod report;
mod setup;
mod write;

pub use ask::GenerateOptions;
pub use report::{Generated, GeneratedClip};
pub use setup::{motion_ready, motion_setup, MotionSetup};

use crate::model::{failure, open};
use crate::{Result, ServiceError};
use prybar_anim::takes_motion;
use prybar_tools::motion;
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// Makes `o.seeds` clips of one prompt. With `o.like` each is put on that
/// model, checked and drawn, and the one with the fewest findings is first.
pub fn generate(o: &GenerateOptions, progress: &(dyn Fn(&str) + Sync)) -> Result<Generated> {
    ask::check(o)?;
    let (program, model) = setup::needed()?;
    // Before the work, not after: a mistyped model or folder.
    if let Some(like) = &o.like {
        takes_motion(&open(like)?).map_err(|e| ServiceError::invalid(like, e))?;
    }
    let mut out = Generated::new(o);
    write::free(o, &out)?;
    let asked = std::mem::take(&mut out.clips);
    for clip in asked {
        progress(&format!("making seed {}", clip.seed));
        // What stops one, such as a broken helper, stops the next too: keep
        // what there is.
        if let Err(e) = one(o, (&program, &model), &clip, &mut out) {
            out.failures
                .push(failure(&format!("seed {}", clip.seed), &e));
            break;
        }
        out.clips.push(clip);
    }
    if let Some(like) = &o.like {
        judge::judge(&mut out, like, progress);
    }
    Ok(out)
}

fn one(
    o: &GenerateOptions,
    (program, model): (&Path, &Path),
    clip: &GeneratedClip,
    out: &mut Generated,
) -> Result<()> {
    let ask = motion::Ask {
        prompt: &o.prompt,
        seconds: o.seconds,
        seed: clip.seed,
        path: &o.path,
    };
    let made = motion::run(program, model, &ask, &AtomicBool::new(false));
    let made = made.map_err(|e| ServiceError::Tool(e.to_string()))?;
    write::write(clip, &out.name, &made.bvh)?;
    out.model = made.model;
    out.unknown_words = made.unknown_words;
    Ok(())
}
